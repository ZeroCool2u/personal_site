//! Pure-Rust, zero-dependency `TLM3` selector inference engine.
//!
//! Shares the exact binary validation and floating-point arithmetic order of
//! `crates/tlm3_wasm/src/lib.rs`, with two Worker-oriented upgrades:
//! - `Model` holds immutable packed weights (`Send + Sync`), safe for `OnceLock`.
//! - `Workspace` holds the streaming KV cache sized to `MAX_PREFIX` (31 tokens) and reusable
//!   scratch buffers so hot-path inference performs zero per-token heap allocations.

const VOCAB: usize = 512;
const MAX_N_LINES: usize = 256;
const MAX_SEQ: usize = 64;
const MAX_PREFIX: usize = 31;
const CANON_K: usize = 4;
const ROPE_BASE: f32 = 10_000.0;
const NORM_EPS: f32 = 1e-5;

const TLM3_VERSION: u16 = 1;
const FLAG_CANON_A: u32 = 1 << 0;
const FLAG_RELU_SQ: u32 = 1 << 1;
const FLAG_QK_NORM: u32 = 1 << 2;
const FLAG_VAL_RESID: u32 = 1 << 3;
const FLAG_HEAD_GATE: u32 = 1 << 4;
const FLAG_CANON_C: u32 = 1 << 5;
const FLAG_SMEAR_GATE: u32 = 1 << 6;
const SUPPORTED_FLAGS: u32 = FLAG_CANON_A
    | FLAG_RELU_SQ
    | FLAG_QK_NORM
    | FLAG_VAL_RESID
    | FLAG_HEAD_GATE
    | FLAG_CANON_C
    | FLAG_SMEAR_GATE;

const ENC_INT8: u8 = 1;
const ENC_INT4: u8 = 2;

/// Metadata extracted from a validated `TLM3` checkpoint header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelInfo {
    pub d: usize,
    pub heads: usize,
    pub ffn: usize,
    pub n_phys: usize,
    pub visits: usize,
    pub flags: u32,
    pub enc: [u8; 3],
    pub params: usize,
    pub n_lines: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct QuantSpec {
    emb: u8,
    block: u8,
    sel: u8,
}

#[derive(Clone, Debug)]
struct Cfg {
    n_lines: usize,
    d: usize,
    h: usize,
    ffn: usize,
    n_phys: usize,
    schedule: Vec<usize>,
    flags: u32,
    canon_k: usize,
    qspec: QuantSpec,
}

impl Cfg {
    fn has(&self, flag: u32) -> bool {
        (self.flags & flag) != 0
    }

    fn head_dim(&self) -> usize {
        self.d / self.h
    }

    fn visits(&self) -> usize {
        self.schedule.len()
    }

    fn param_count(&self) -> usize {
        let mut per_layer = self.d + 4 * self.d * self.d + self.d + 2 * self.d * self.ffn;
        if self.has(FLAG_CANON_A) {
            per_layer += self.d * self.canon_k;
        }
        if self.has(FLAG_CANON_C) {
            per_layer += self.d * self.canon_k;
        }
        if self.has(FLAG_HEAD_GATE) {
            per_layer += self.h * self.d;
        }
        let mut total = VOCAB * self.d + self.n_phys * per_layer + self.d + self.n_lines * self.d;
        if self.has(FLAG_VAL_RESID) {
            total += 2 * self.visits();
        }
        if self.has(FLAG_SMEAR_GATE) {
            total += self.d;
        }
        total
    }

    fn info(&self) -> ModelInfo {
        ModelInfo {
            d: self.d,
            heads: self.h,
            ffn: self.ffn,
            n_phys: self.n_phys,
            visits: self.visits(),
            flags: self.flags,
            enc: [self.qspec.emb, self.qspec.block, self.qspec.sel],
            params: self.param_count(),
            n_lines: self.n_lines,
        }
    }
}

#[derive(Clone, Debug)]
struct PackedMat {
    rows: usize,
    cols: usize,
    enc: u8,
    scales: Vec<f32>,
    data: Vec<u8>,
}

impl PackedMat {
    fn dequant_row(&self, r: usize, dst: &mut [f32]) {
        let s = self.scales[r];
        match self.enc {
            ENC_INT8 => {
                let row = &self.data[r * self.cols..(r + 1) * self.cols];
                for (out, &code) in dst.iter_mut().zip(row) {
                    *out = f32::from(code.cast_signed()) * s;
                }
            }
            ENC_INT4 => {
                let stride = self.cols / 2;
                let row = &self.data[r * stride..(r + 1) * stride];
                for (pair, &byte) in dst.as_chunks_mut::<2>().0.iter_mut().zip(row) {
                    let lo = sign_extend_i4_unchecked(byte & 0x0f);
                    let hi = sign_extend_i4_unchecked(byte >> 4);
                    pair[0] = f32::from(lo) * s;
                    pair[1] = f32::from(hi) * s;
                }
            }
            _ => unreachable!("validated on load"),
        }
    }

    fn matvec(&self, x: &[f32], out: &mut [f32]) {
        let cols = self.cols;
        match self.enc {
            ENC_INT8 => {
                for (r, dst) in out.iter_mut().enumerate().take(self.rows) {
                    let s = self.scales[r];
                    let row = &self.data[r * cols..(r + 1) * cols];
                    let mut acc = 0.0f32;
                    for (&xi, &code) in x.iter().zip(row) {
                        acc += xi * (f32::from(code.cast_signed()) * s);
                    }
                    *dst = acc;
                }
            }
            ENC_INT4 => {
                let stride = cols / 2;
                for (r, dst) in out.iter_mut().enumerate().take(self.rows) {
                    let s = self.scales[r];
                    let row = &self.data[r * stride..(r + 1) * stride];
                    let mut acc = 0.0f32;
                    for (pair, &byte) in x.as_chunks::<2>().0.iter().zip(row) {
                        let lo = sign_extend_i4_unchecked(byte & 0x0f);
                        let hi = sign_extend_i4_unchecked(byte >> 4);
                        acc += pair[0] * (f32::from(lo) * s) + pair[1] * (f32::from(hi) * s);
                    }
                    *dst = acc;
                }
            }
            _ => unreachable!("validated on load"),
        }
    }
}

#[inline]
fn sign_extend_i4_unchecked(nibble: u8) -> i8 {
    if nibble >= 8 { nibble.cast_signed() - 16 } else { nibble.cast_signed() }
}

fn sign_extend_i4(nibble: u8) -> Result<i8, &'static str> {
    if nibble == 8 {
        return Err("forbidden -8 int4 code");
    }
    Ok(sign_extend_i4_unchecked(nibble))
}

#[derive(Clone, Debug)]
struct Layer {
    ln1: Vec<f32>,
    canon_a: Vec<f32>,
    wq: PackedMat,
    wk: PackedMat,
    wv: PackedMat,
    w_gate: Vec<f32>,
    wo: PackedMat,
    ln2: Vec<f32>,
    canon_c: Vec<f32>,
    w_up: PackedMat,
    w_down: PackedMat,
}

/// Immutable packed `TLM3` model weights (`Send + Sync`).
pub(crate) struct Model {
    cfg: Cfg,
    emb: PackedMat,
    smear_sig: Vec<f32>,
    v_mix_sig: Vec<f32>,
    x0_mix: Vec<f32>,
    layers: Vec<Layer>,
    ln_f: Vec<f32>,
    w_sel: PackedMat,
    rope_cos: Vec<f32>,
    rope_sin: Vec<f32>,
}

/// Reusable scratch and streaming KV-cache buffers for the selector forward pass.
pub struct Workspace {
    d: usize,
    ffn: usize,
    visits: usize,
    n_lines: usize,
    prev_emb: Vec<f32>,
    k_cache: Vec<Vec<f32>>,
    v_cache: Vec<Vec<f32>>,
    canon_a_hist: Vec<Vec<f32>>,
    canon_c_hist: Vec<Vec<f32>>,
    x_emb: Vec<f32>,
    x: Vec<f32>,
    x0_anchor: Vec<f32>,
    v0_anchor: Vec<f32>,
    xn: Vec<f32>,
    xc: Vec<f32>,
    q: Vec<f32>,
    k: Vec<f32>,
    v_raw: Vec<f32>,
    attn: Vec<f32>,
    proj: Vec<f32>,
    up: Vec<f32>,
    last_h: Vec<f32>,
    sel_logits: Vec<f32>,
}

impl Workspace {
    #[allow(clippy::similar_names, reason = "canon_a_hist and canon_c_hist match the TLM3 Canon-A/Canon-C spec names")]
    fn for_cfg(cfg: &Cfg) -> Self {
        let d = cfg.d;
        let visits = cfg.visits();
        let canon_a_hist = if cfg.has(FLAG_CANON_A) {
            (0..visits).map(|_| vec![0.0f32; CANON_K * d]).collect()
        } else {
            Vec::new()
        };
        let canon_c_hist = if cfg.has(FLAG_CANON_C) {
            (0..visits).map(|_| vec![0.0f32; CANON_K * d]).collect()
        } else {
            Vec::new()
        };
        Self {
            d,
            ffn: cfg.ffn,
            visits,
            n_lines: cfg.n_lines,
            prev_emb: vec![0.0; d],
            k_cache: (0..visits).map(|_| vec![0.0f32; MAX_PREFIX * d]).collect(),
            v_cache: (0..visits).map(|_| vec![0.0f32; MAX_PREFIX * d]).collect(),
            canon_a_hist,
            canon_c_hist,
            x_emb: vec![0.0; d],
            x: vec![0.0; d],
            x0_anchor: vec![0.0; d],
            v0_anchor: vec![0.0; d],
            xn: vec![0.0; d],
            xc: vec![0.0; d],
            q: vec![0.0; d],
            k: vec![0.0; d],
            v_raw: vec![0.0; d],
            attn: vec![0.0; d],
            proj: vec![0.0; d],
            up: vec![0.0; cfg.ffn],
            last_h: vec![0.0; d],
            sel_logits: vec![0.0; cfg.n_lines],
        }
    }

    fn matches(&self, cfg: &Cfg) -> bool {
        self.d == cfg.d
            && self.ffn == cfg.ffn
            && self.visits == cfg.visits()
            && self.n_lines == cfg.n_lines
            && self.canon_a_hist.is_empty() != cfg.has(FLAG_CANON_A)
            && self.canon_c_hist.is_empty() != cfg.has(FLAG_CANON_C)
    }

    fn reset(&mut self) {
        self.prev_emb.fill(0.0);
        for v in &mut self.canon_a_hist {
            v.fill(0.0);
        }
        for v in &mut self.canon_c_hist {
            v.fill(0.0);
        }
    }
}

struct Reader<'a>(&'a [u8]);
type ReadResult<T> = Result<T, &'static str>;

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> ReadResult<&'a [u8]> {
        let (out, rest) = self.0.split_at_checked(n).ok_or("truncated TLM3")?;
        self.0 = rest;
        Ok(out)
    }

    fn byte(&mut self) -> ReadResult<u8> {
        Ok(self.take(1)?[0])
    }

    fn u16_le(&mut self) -> ReadResult<u16> {
        let b: [u8; 2] = self.take(2)?.try_into().map_err(|_| "short u16")?;
        Ok(u16::from_le_bytes(b))
    }

    fn u32_le(&mut self) -> ReadResult<u32> {
        let b: [u8; 4] = self.take(4)?.try_into().map_err(|_| "short u32")?;
        Ok(u32::from_le_bytes(b))
    }

    fn scalar(&mut self) -> ReadResult<f32> {
        let raw = f32::from_bits(self.u32_le()?);
        raw.is_finite().then_some(raw).ok_or("nonfinite TLM3 float")
    }

    fn f32_vec(&mut self, len: usize) -> ReadResult<Vec<f32>> {
        let mut out = Vec::with_capacity(len);
        for _ in 0..len {
            out.push(self.scalar()?);
        }
        Ok(out)
    }

    fn packed_mat(&mut self, rows: usize, cols: usize, enc: u8) -> ReadResult<PackedMat> {
        let row_bytes = match enc {
            ENC_INT8 => cols,
            ENC_INT4 => {
                if !cols.is_multiple_of(2) {
                    return Err("odd int4 width");
                }
                cols / 2
            }
            _ => return Err("unsupported encoding"),
        };
        let mut scales = Vec::with_capacity(rows);
        let mut data = Vec::with_capacity(rows * row_bytes);
        for _ in 0..rows {
            let scale = self.scalar()?;
            if scale <= 0.0 {
                return Err("nonpositive TLM3 scale");
            }
            let max_code = if enc == ENC_INT8 { 127.0f32 } else { 7.0f32 };
            if !(scale * max_code).is_finite() {
                return Err("overflowing TLM3 scale");
            }
            scales.push(scale);
            let slice = self.take(row_bytes)?;
            match enc {
                ENC_INT8 => {
                    if slice.contains(&0x80) {
                        return Err("forbidden -128 int8 code");
                    }
                }
                ENC_INT4 => {
                    for &byte in slice {
                        let _ = sign_extend_i4(byte & 0x0f)?;
                        let _ = sign_extend_i4(byte >> 4)?;
                    }
                }
                _ => return Err("unsupported encoding"),
            }
            data.extend_from_slice(slice);
        }
        Ok(PackedMat { rows, cols, enc, scales, data })
    }
}

fn mat_payload_bytes(rows: usize, cols: usize, enc: u8) -> ReadResult<usize> {
    let row_data = match enc {
        ENC_INT8 => cols,
        ENC_INT4 => {
            if !cols.is_multiple_of(2) {
                return Err("odd int4 width");
            }
            cols / 2
        }
        _ => return Err("unsupported encoding"),
    };
    rows.checked_mul(4 + row_data).ok_or("payload overflow")
}

fn expected_payload(cfg: &Cfg) -> ReadResult<usize> {
    let d = cfg.d;
    let f = cfg.ffn;
    let q = cfg.qspec;
    let mut n = mat_payload_bytes(VOCAB, d, q.emb)?;
    if cfg.has(FLAG_SMEAR_GATE) {
        n += 4 * d;
    }
    if cfg.has(FLAG_VAL_RESID) {
        n += 8 * cfg.visits();
    }
    let mut per_layer = 8 * d;
    if cfg.has(FLAG_CANON_A) {
        per_layer += 4 * d * cfg.canon_k;
    }
    if cfg.has(FLAG_CANON_C) {
        per_layer += 4 * d * cfg.canon_k;
    }
    if cfg.has(FLAG_HEAD_GATE) {
        per_layer += 4 * cfg.h * d;
    }
    per_layer += 4 * mat_payload_bytes(d, d, q.block)?;
    per_layer += mat_payload_bytes(f, d, q.block)?;
    per_layer += mat_payload_bytes(d, f, q.block)?;
    n += cfg.n_phys * per_layer;
    n += 4 * d;
    n += mat_payload_bytes(cfg.n_lines, d, q.sel)?;
    Ok(n)
}

#[allow(clippy::cast_precision_loss, reason = "MAX_PREFIX and head_dim <= 64 fit f32")]
fn rope_tables(head_dim: usize) -> (Vec<f32>, Vec<f32>) {
    let half = head_dim / 2;
    let mut cos = vec![0.0; MAX_PREFIX * half];
    let mut sin = vec![0.0; MAX_PREFIX * half];
    for pos in 0..MAX_PREFIX {
        for i in 0..half {
            let theta = (pos as f32) / ROPE_BASE.powf((2 * i) as f32 / (head_dim as f32));
            cos[pos * half + i] = theta.cos();
            sin[pos * half + i] = theta.sin();
        }
    }
    (cos, sin)
}

#[inline]
fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

#[inline]
fn gelu(x: f32) -> f32 {
    const C: f32 = 0.797_884_6;
    let u = C * (x + 0.044_715 * x * x * x);
    0.5 * x * (1.0 + u.tanh())
}

#[inline]
fn relu_sq(x: f32) -> f32 {
    if x > 0.0 { x * x } else { 0.0 }
}

#[allow(clippy::cast_precision_loss, reason = "width <= 512 fits f32")]
fn rmsnorm(x: &[f32], g: &[f32], out: &mut [f32]) {
    let mut ss = 0.0f32;
    for &v in x {
        ss += v * v;
    }
    let inv = 1.0 / (ss / (x.len() as f32) + NORM_EPS).sqrt();
    for ((o, &xi), &gi) in out.iter_mut().zip(x).zip(g) {
        *o = xi * inv * gi;
    }
}

#[allow(clippy::cast_precision_loss, reason = "head_dim <= 128 fits f32")]
fn rmsnorm_nogain_in_place(v: &mut [f32]) {
    let mut ss = 0.0f32;
    for &x in v.iter() {
        ss += x * x;
    }
    let inv = 1.0 / (ss / (v.len() as f32) + NORM_EPS).sqrt();
    for x in v.iter_mut() {
        *x *= inv;
    }
}

fn apply_rope(v: &mut [f32], pos: usize, n_heads: usize, hd: usize, cos: &[f32], sin: &[f32]) {
    let half = hd / 2;
    let c = &cos[pos * half..(pos + 1) * half];
    let s = &sin[pos * half..(pos + 1) * half];
    for h in 0..n_heads {
        let base = h * hd;
        for i in 0..half {
            let x0 = v[base + i];
            let x1 = v[base + half + i];
            v[base + i] = x0 * c[i] - x1 * s[i];
            v[base + half + i] = x0 * s[i] + x1 * c[i];
        }
    }
}

fn canon_step(x: &[f32], w: &[f32], hist: &mut [f32], pos: usize, d: usize, k: usize, out: &mut [f32]) {
    let slot = pos % k;
    hist[slot * d..(slot + 1) * d].copy_from_slice(x);
    out.copy_from_slice(x);
    let max_j = k.min(pos + 1);
    for j in 0..max_j {
        let prev_slot = (pos + k - j) % k;
        let xr = &hist[prev_slot * d..(prev_slot + 1) * d];
        for c in 0..d {
            out[c] += w[c * k + j] * xr[c];
        }
    }
}

impl Model {
    #[allow(clippy::too_many_lines, clippy::similar_names, reason = "single linear strict binary decoder")]
    pub(crate) fn from_tlm3(bytes: &[u8]) -> ReadResult<Self> {
        let mut input = Reader(bytes);
        if input.take(4)? != b"TLM3" {
            return Err("bad TLM3 magic");
        }
        if input.u16_le()? != TLM3_VERSION {
            return Err("unsupported TLM3 version");
        }
        let flags = input.u32_le()?;
        if (flags & !SUPPORTED_FLAGS) != 0 {
            return Err("unsupported TLM3 feature flags");
        }
        let vocab = usize::from(input.u16_le()?);
        let max_seq = usize::from(input.u16_le()?);
        let n_lines = usize::from(input.u16_le()?);
        if vocab != VOCAB || max_seq != MAX_SEQ || n_lines == 0 || n_lines > MAX_N_LINES {
            return Err("unexpected vocab/seq/class dims");
        }
        let d = usize::from(input.u16_le()?);
        let h = usize::from(input.u16_le()?);
        let ffn = usize::from(input.u16_le()?);
        let n_phys = usize::from(input.u16_le()?);
        let n_visits = usize::from(input.u16_le()?);
        if d == 0 || h == 0 || ffn == 0 || n_phys == 0 || n_visits == 0 || !d.is_multiple_of(h) || !(d / h).is_multiple_of(2) {
            return Err("invalid geometry");
        }
        if d > 512 || ffn > 2048 || n_phys > 16 || n_visits > 16 {
            return Err("geometry exceeds safe bounds");
        }
        let canon_k = usize::from(input.byte()?);
        let needs_canon = (flags & (FLAG_CANON_A | FLAG_CANON_C)) != 0;
        if (needs_canon && canon_k != CANON_K) || (!needs_canon && canon_k != 0) {
            return Err("invalid canon_k for flags");
        }
        let rope_base = input.scalar()?;
        let norm_eps = input.scalar()?;
        if (rope_base - ROPE_BASE).abs() > 1e-3 || (norm_eps - NORM_EPS).abs() > 1e-9 {
            return Err("unsupported RoPE or norm convention");
        }
        let qspec = QuantSpec { emb: input.byte()?, block: input.byte()?, sel: input.byte()? };
        for enc in [qspec.emb, qspec.block, qspec.sel] {
            if enc != ENC_INT8 && enc != ENC_INT4 {
                return Err("unsupported encoding");
            }
        }
        if input.byte()? != 0 {
            return Err("nonzero reserved header byte");
        }
        let declared_payload = input.u32_le()? as usize;
        let sched_bytes = input.take(n_visits)?;
        let mut schedule = Vec::with_capacity(n_visits);
        for &s in sched_bytes {
            let idx = usize::from(s);
            if idx >= n_phys {
                return Err("schedule index out of range");
            }
            schedule.push(idx);
        }
        let cfg = Cfg { n_lines, d, h, ffn, n_phys, schedule, flags, canon_k, qspec };
        let expected = expected_payload(&cfg)?;
        if declared_payload != expected || input.0.len() != expected {
            return Err("payload length mismatch");
        }

        let emb = input.packed_mat(VOCAB, d, qspec.emb)?;
        let smear_sig = if cfg.has(FLAG_SMEAR_GATE) {
            input.f32_vec(d)?.into_iter().map(sigmoid).collect()
        } else {
            Vec::new()
        };
        let (v_mix_sig, x0_mix) = if cfg.has(FLAG_VAL_RESID) {
            let vm = input.f32_vec(n_visits)?.into_iter().map(sigmoid).collect();
            let xm = input.f32_vec(n_visits)?;
            (vm, xm)
        } else {
            (Vec::new(), Vec::new())
        };
        let mut layers = Vec::with_capacity(n_phys);
        for _ in 0..n_phys {
            let ln1 = input.f32_vec(d)?;
            let canon_a = if cfg.has(FLAG_CANON_A) { input.f32_vec(d * canon_k)? } else { Vec::new() };
            let wq = input.packed_mat(d, d, qspec.block)?;
            let wk = input.packed_mat(d, d, qspec.block)?;
            let wv = input.packed_mat(d, d, qspec.block)?;
            let w_gate = if cfg.has(FLAG_HEAD_GATE) { input.f32_vec(h * d)? } else { Vec::new() };
            let wo = input.packed_mat(d, d, qspec.block)?;
            let ln2 = input.f32_vec(d)?;
            let canon_c = if cfg.has(FLAG_CANON_C) { input.f32_vec(d * canon_k)? } else { Vec::new() };
            let w_up = input.packed_mat(ffn, d, qspec.block)?;
            let w_down = input.packed_mat(d, ffn, qspec.block)?;
            layers.push(Layer { ln1, canon_a, wq, wk, wv, w_gate, wo, ln2, canon_c, w_up, w_down });
        }
        let ln_f = input.f32_vec(d)?;
        let w_sel = input.packed_mat(n_lines, d, qspec.sel)?;
        if !input.0.is_empty() {
            return Err("trailing bytes in TLM3");
        }
        let (rope_cos, rope_sin) = rope_tables(cfg.head_dim());
        Ok(Self { cfg, emb, smear_sig, v_mix_sig, x0_mix, layers, ln_f, w_sel, rope_cos, rope_sin })
    }

    pub(crate) fn info(&self) -> ModelInfo {
        self.cfg.info()
    }

    pub(crate) fn workspace(&self) -> Workspace {
        Workspace::for_cfg(&self.cfg)
    }

    #[allow(
        clippy::cast_precision_loss,
        clippy::too_many_lines,
        clippy::many_single_char_names,
        reason = "exact streaming transformer forward pass matching tlm3_wasm"
    )]
    pub(crate) fn score_prefix<'w>(&self, prefix: &[u16], ws: &'w mut Workspace) -> ReadResult<&'w [f32]> {
        if !ws.matches(&self.cfg) {
            return Err("workspace geometry does not match model");
        }
        if prefix.is_empty() || prefix.len() > MAX_PREFIX || prefix[0] != 1 || prefix[prefix.len() - 1] != 5 {
            return Err("invalid prompt prefix");
        }
        ws.reset();

        let d = self.cfg.d;
        let h = self.cfg.h;
        let hd = self.cfg.head_dim();
        let inv_sqrt_hd = 1.0 / (hd as f32).sqrt();
        let has_canon_a = self.cfg.has(FLAG_CANON_A);
        let has_canon_c = self.cfg.has(FLAG_CANON_C);
        let has_relu_sq = self.cfg.has(FLAG_RELU_SQ);
        let has_qk_norm = self.cfg.has(FLAG_QK_NORM);
        let has_val_resid = self.cfg.has(FLAG_VAL_RESID);
        let has_head_gate = self.cfg.has(FLAG_HEAD_GATE);
        let has_smear = self.cfg.has(FLAG_SMEAR_GATE);
        let mut scores = [0.0f32; MAX_PREFIX];

        for (pos, &tok_u16) in prefix.iter().enumerate() {
            let tok = usize::from(tok_u16);
            if tok >= VOCAB {
                return Err("token id out of range");
            }
            self.emb.dequant_row(tok, &mut ws.x_emb);
            ws.x.copy_from_slice(&ws.x_emb);
            if has_smear {
                if pos > 0 {
                    for c in 0..d {
                        ws.x[c] += self.smear_sig[c] * ws.prev_emb[c];
                    }
                }
                ws.prev_emb.copy_from_slice(&ws.x_emb);
            }
            ws.x0_anchor.copy_from_slice(&ws.x);

            for visit in 0..self.cfg.visits() {
                let phys = self.cfg.schedule[visit];
                let layer = &self.layers[phys];
                if has_val_resid && visit > 0 {
                    let s = self.x0_mix[visit];
                    for i in 0..d {
                        ws.x[i] += s * ws.x0_anchor[i];
                    }
                }
                rmsnorm(&ws.x, &layer.ln1, &mut ws.xn);
                let attn_in: &[f32] = if has_canon_a {
                    canon_step(&ws.xn, &layer.canon_a, &mut ws.canon_a_hist[visit], pos, d, self.cfg.canon_k, &mut ws.xc);
                    &ws.xc
                } else {
                    &ws.xn
                };
                layer.wq.matvec(attn_in, &mut ws.q);
                layer.wk.matvec(attn_in, &mut ws.k);
                layer.wv.matvec(attn_in, &mut ws.v_raw);
                apply_rope(&mut ws.q, pos, h, hd, &self.rope_cos, &self.rope_sin);
                apply_rope(&mut ws.k, pos, h, hd, &self.rope_cos, &self.rope_sin);
                if has_qk_norm {
                    for head in 0..h {
                        let off = head * hd;
                        rmsnorm_nogain_in_place(&mut ws.q[off..off + hd]);
                        rmsnorm_nogain_in_place(&mut ws.k[off..off + hd]);
                    }
                }
                if has_val_resid && visit == 0 {
                    ws.v0_anchor.copy_from_slice(&ws.v_raw);
                }
                let v_slot = &mut ws.v_cache[visit][pos * d..(pos + 1) * d];
                if has_val_resid && visit > 0 {
                    let a = self.v_mix_sig[visit];
                    for i in 0..d {
                        v_slot[i] = (1.0 - a) * ws.v_raw[i] + a * ws.v0_anchor[i];
                    }
                } else {
                    v_slot.copy_from_slice(&ws.v_raw);
                }
                ws.k_cache[visit][pos * d..(pos + 1) * d].copy_from_slice(&ws.k);

                ws.attn.fill(0.0);
                let kc = &ws.k_cache[visit];
                let vc = &ws.v_cache[visit];
                for head in 0..h {
                    let off = head * hd;
                    let qh = &ws.q[off..off + hd];
                    let mut mx = f32::NEG_INFINITY;
                    for (s, sc_slot) in scores.iter_mut().enumerate().take(pos + 1) {
                        let kh = &kc[s * d + off..s * d + off + hd];
                        let mut dot = 0.0f32;
                        for i in 0..hd {
                            dot += qh[i] * kh[i];
                        }
                        let sc = dot * inv_sqrt_hd;
                        *sc_slot = sc;
                        if sc > mx {
                            mx = sc;
                        }
                    }
                    let mut sm = 0.0f32;
                    for sc in &mut scores[..=pos] {
                        *sc = (*sc - mx).exp();
                        sm += *sc;
                    }
                    let inv_s = 1.0 / sm;
                    let out_h = &mut ws.attn[off..off + hd];
                    for (s, &sc) in scores[..=pos].iter().enumerate() {
                        let p = sc * inv_s;
                        let vh = &vc[s * d + off..s * d + off + hd];
                        for i in 0..hd {
                            out_h[i] += p * vh[i];
                        }
                    }
                    if has_head_gate {
                        let wg = &layer.w_gate[head * d..(head + 1) * d];
                        let mut g_logit = 0.0f32;
                        for i in 0..d {
                            g_logit += attn_in[i] * wg[i];
                        }
                        let gs = sigmoid(g_logit);
                        for v in out_h.iter_mut() {
                            *v *= gs;
                        }
                    }
                }
                layer.wo.matvec(&ws.attn, &mut ws.proj);
                for i in 0..d {
                    ws.x[i] += ws.proj[i];
                }

                rmsnorm(&ws.x, &layer.ln2, &mut ws.xn);
                let mlp_in: &[f32] = if has_canon_c {
                    canon_step(&ws.xn, &layer.canon_c, &mut ws.canon_c_hist[visit], pos, d, self.cfg.canon_k, &mut ws.xc);
                    &ws.xc
                } else {
                    &ws.xn
                };
                layer.w_up.matvec(mlp_in, &mut ws.up);
                if has_relu_sq {
                    for u in &mut ws.up {
                        *u = relu_sq(*u);
                    }
                } else {
                    for u in &mut ws.up {
                        *u = gelu(*u);
                    }
                }
                layer.w_down.matvec(&ws.up, &mut ws.proj);
                for i in 0..d {
                    ws.x[i] += ws.proj[i];
                }
            }
            rmsnorm(&ws.x, &self.ln_f, &mut ws.last_h);
        }

        self.w_sel.matvec(&ws.last_h, &mut ws.sel_logits);
        Ok(&ws.sel_logits)
    }
}

/// Rank selector logits identically to `export/receiver/model.js::softmaxRanked`.
pub(crate) fn rank_logits(logits: &[f32], limit: usize) -> Vec<(usize, f32, f64)> {
    let mut rows: Vec<(usize, f32)> = logits.iter().copied().enumerate().collect();
    // JS treats -0.0 and +0.0 as a tie (`b.logit - a.logit === 0`), breaking ties by ascending ID.
    // Fall back to total_cmp for non-finite values so sort_by always sees a strict total order.
    rows.sort_by(|a, b| {
        b.1.partial_cmp(&a.1).unwrap_or_else(|| b.1.total_cmp(&a.1)).then_with(|| a.0.cmp(&b.0))
    });
    let top = f64::from(rows[0].1);
    let mut z = 0.0f64;
    for &(_, logit) in &rows {
        z += (f64::from(logit) - top).exp();
    }
    let keep = limit.clamp(1, rows.len());
    rows.into_iter()
        .take(keep)
        .map(|(id, logit)| {
            let prob = (f64::from(logit) - top).exp() / z;
            (id, logit, prob)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::rank_logits;

    #[test]
    fn signed_zero_and_equal_logits_break_ties_by_ascending_id() {
        let zeros = rank_logits(&[-0.0, 0.0], 2);
        assert_eq!([zeros[0].0, zeros[1].0], [0, 1]);
        let tied = rank_logits(&[2.0, -9.0, 2.0, 1.0, 1.0, 1.0], 3);
        assert_eq!(tied.iter().map(|r| r.0).collect::<Vec<_>>(), [0, 2, 3]);
    }
}
