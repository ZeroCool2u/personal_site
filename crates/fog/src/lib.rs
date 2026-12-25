//! Dry-ice fog, as a grid of cells.
//!
//! Carbon dioxide straight off dry ice is cold and heavier than air, so its fog behaves more
//! like a liquid than like smoke: it falls, lands on whatever is below, runs along it, spills
//! off the end, and finds a level on the floor. This is that and nothing more. Each cell
//! holds an amount of fog; every step the fog in a cell goes down if it can, otherwise
//! sideways and down, otherwise it levels with its neighbours; and a little of it warms up
//! and is gone.
//!
//! The same code runs under `cargo nextest run` and, compiled to WebAssembly, in the browser. It
//! allocates nothing and has no dependencies.
#![cfg_attr(target_arch = "wasm32", no_std)]

const WIDTH: u16 = 144;
const HEIGHT: u16 = 90;
pub const W: usize = WIDTH as usize;
pub const H: usize = HEIGHT as usize;

// Clamp in integer space before indexing, even for a negative JS coordinate.
fn edge(value: i32, limit: usize) -> usize {
    usize::try_from(value).unwrap_or(0).min(limit)
}

#[expect(clippy::cast_precision_loss, reason = "a cell or cell count is at most 144 × 90")]
fn cells(n: usize) -> f32 {
    debug_assert!(n <= N);
    n as f32
}

// Deliberately use the containing cell, including the cell at the far edge.
#[expect(clippy::cast_sign_loss, clippy::cast_possible_truncation, reason = "floor after clamping to a nonnegative grid edge")]
fn bounds(center: f32, radius: f32, limit: usize) -> (usize, usize) {
    let bound = |v: f32| v.clamp(0.0, cells(limit)) as usize;
    (bound(center - radius), (bound(center + radius) + 1).min(limit))
}

const N: usize = W * H;
/// What one cell holds when it is full.
const FULL: f32 = 1.0;
/// The share of fog that survives one step. At 30 steps/s a wisp has a half-life of about 26 seconds.
const KEEP: f32 = 0.9991;

pub struct Sim {
    pub fog: [f32; N],
    pub solid: [u8; N],
    pub rgba: [u8; N * 4],
    seed: u32,
    clock: u16,
    tint: [u8; 3],
    /// The most opaque the fog may be drawn, so that words over it stay readable.
    ceiling: f32,
}

impl Sim {
    #[must_use]
    #[expect(clippy::large_stack_arrays, reason = "the no_std Wasm module keeps one fixed grid in static storage and has no allocator")]
    pub const fn new() -> Sim {
        // All zeros, so that the compiled module does not carry a hundred kilobytes of
        // empty grid around with it. The seed and the ceiling are set on first use.
        Sim { fog: [0.0; N], solid: [0; N], rgba: [0; N * 4], seed: 0, clock: 0, tint: [0; 3], ceiling: 0.0 }
    }

    fn coin(&mut self) -> bool {
        // xorshift: which way the fog tries first should not be the same every time.
        if self.seed == 0 {
            self.seed = 0x2545_f491;
        }
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed & 1 == 0
    }

    pub fn tint(&mut self, r: u8, g: u8, b: u8, ceiling: f32) {
        self.tint = [r, g, b];
        self.ceiling = ceiling.clamp(0.0, 1.0);
    }

    pub fn clear_solids(&mut self) {
        self.solid = [0; N];
    }

    /// Make a rectangle of cells solid. Fog that was inside it is pushed out of existence,
    /// which is what a wall does to fog that it lands on.
    pub fn block(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let (x0, x1) = (edge(x0, W), edge(x1, W));
        let (y0, y1) = (edge(y0, H), edge(y1, H));
        for y in y0..y1 {
            for x in x0..x1 {
                self.solid[y * W + x] = 1;
                self.fog[y * W + x] = 0.0;
            }
        }
    }

    /// Let `amount` of fog out along a row, from `x0` up to `x1`.
    pub fn emit(&mut self, amount: f32, x0: i32, x1: i32, y: i32) {
        let y = edge(y, H - 1);
        let (x0, x1) = (edge(x0, W), edge(x1, W));
        if x1 <= x0 || !amount.is_finite() || amount <= 0.0 {
            return;
        }
        let open = (x0..x1).filter(|x| self.solid[y * W + x] == 0).count();
        if open == 0 {
            return;
        }
        let each = amount / cells(open);
        for x in x0..x1 {
            if self.solid[y * W + x] == 0 {
                self.fog[y * W + x] += each;
            }
        }
    }

    /// Move `share` of what `from` can give into `to`, as far as `to` has room.
    fn pour(&mut self, from: usize, to: usize, share: f32) {
        if self.solid[to] != 0 {
            return;
        }
        let room = FULL - self.fog[to];
        if room <= 0.0 {
            return;
        }
        let moved = (self.fog[from] * share).min(room);
        self.fog[from] -= moved;
        self.fog[to] += moved;
    }

    /// One step of the fog: fall, spill, level, fade. It falls one cell a step, which at
    /// thirty steps a second is the unhurried way cold gas comes down.
    pub fn step(&mut self) {
        self.flow();
        for cell in &mut self.fog {
            *cell *= KEEP;
            if *cell < 0.0005 {
                *cell = 0.0;
            }
        }
    }

    fn flow(&mut self) {
        for y in (0..H).rev() {
            let leftward = self.coin();
            for k in 0..W {
                let x = if leftward { W - 1 - k } else { k };
                let i = y * W + x;
                if self.solid[i] != 0 || self.fog[i] < 0.0005 {
                    continue;
                }
                if y + 1 < H {
                    // Cold gas comes down lazily and never quite straight: now and then
                    // some of it slips to one side on the way, which is what makes a plume.
                    if self.coin() && self.coin() {
                        let side = if self.coin() { x.checked_sub(1) } else { (x + 1 < W).then_some(x + 1) };
                        if let Some(sx) = side {
                            self.pour(i, (y + 1) * W + sx, 0.35);
                        }
                    }
                    self.pour(i, i + W, 0.6);
                }
                if self.fog[i] < 0.0005 {
                    continue;
                }
                // What could not fall goes sideways: down a step if there is one, and
                // otherwise it levels with the cell beside it.
                let first_left = self.coin();
                for side in 0..2 {
                    let left = (side == 0) == first_left;
                    if (left && x == 0) || (!left && x == W - 1) {
                        continue;
                    }
                    let j = if left { i - 1 } else { i + 1 };
                    if self.solid[j] != 0 {
                        continue;
                    }
                    if y + 1 < H && self.solid[j + W] == 0 && self.fog[j + W] < FULL {
                        self.pour(i, j + W, 0.5);
                    } else if self.fog[i] > self.fog[j] {
                        let moved = (self.fog[i] - self.fog[j]) * 0.25;
                        self.fog[i] -= moved;
                        self.fog[j] += moved;
                    }
                    // A heavy gas does not heap up. It also evens out with cells a little
                    // further along, as long as nothing solid is in the way.
                    for reach in 2..=4usize {
                        if (left && x < reach) || (!left && x + reach >= W) {
                            break;
                        }
                        let far = if left { i - reach } else { i + reach };
                        if self.solid[far] != 0 {
                            break;
                        }
                        if self.fog[i] > self.fog[far] {
                            let moved = (self.fog[i] - self.fog[far]) * 0.12;
                            self.fog[i] -= moved;
                            self.fog[far] += moved;
                        }
                    }
                }
                // A cell holds only so much. What is over goes up, so a pool gets deeper
                // instead of denser, and the row above is dealt with next.
                if self.fog[i] > FULL && y > 0 && self.solid[i - W] == 0 {
                    self.fog[i - W] += self.fog[i] - FULL;
                    self.fog[i] = FULL;
                }
            }
        }
    }

    /// Push fog away from a point, as a hand or a pointer moving through it would.
    pub fn part(&mut self, px: f32, py: f32, radius: f32) {
        if !px.is_finite() || !py.is_finite() || !radius.is_finite() || radius <= 0.0 {
            return;
        }
        let (x0, x1) = bounds(px, radius, W);
        let (y0, y1) = bounds(py, radius, H);
        for y in y0..y1 {
            for x in x0..x1 {
                let (dx, dy) = (cells(x) + 0.5 - px, cells(y) + 0.5 - py);
                if dx * dx + dy * dy > radius * radius {
                    continue;
                }
                let i = y * W + x;
                if self.solid[i] != 0 || self.fog[i] <= 0.0 {
                    continue;
                }
                let nx = if dx < 0.0 { x.checked_sub(1) } else { (x + 1 < W).then_some(x + 1) };
                let ny = if dy < 0.0 { y.checked_sub(1) } else { (y + 1 < H).then_some(y + 1) };
                // Sideways first: pushed fog rolls away. It is shoved whether or not there is
                // room, and whatever is over piles up on the next step.
                let to = match (nx, ny) {
                    (Some(nx), _) => y * W + nx,
                    (None, Some(ny)) => ny * W + x,
                    (None, None) => continue,
                };
                if self.solid[to] == 0 {
                    let moved = self.fog[i] * 0.6;
                    self.fog[i] -= moved;
                    self.fog[to] += moved;
                }
            }
        }
    }

    /// Initialise an already cold floor without replaying up to 1,800 frames in
    /// the browser. Walls are still dry and a new pellet still has to fall.
    pub fn prime(&mut self, depth: f32) {
        if !depth.is_finite() {
            return;
        }
        let d = depth.clamp(0., cells(H));
        for y in (0..H).rev() {
            let fill = (d - cells(H - 1 - y)).clamp(0., 1.);
            if fill == 0. {
                break;
            }
            for x in 0..W {
                let i = y * W + x;
                if self.solid[i] == 0 {
                    self.fog[i] = fill;
                }
            }
        }
    }

    /// How much fog there is in all.
    #[must_use]
    pub fn total(&self) -> f32 {
        self.fog.iter().sum()
    }

    /// How much fog there is around a cell: itself and its four neighbours, so that the
    /// edge of a cloud is soft instead of a staircase.
    fn around(&self, x: usize, y: usize) -> f32 {
        let at = |x: usize, y: usize| self.fog[y * W + x].min(FULL);
        let mut sum = 2.0 * at(x, y);
        sum += if x > 0 { at(x - 1, y) } else { at(x, y) };
        sum += if x + 1 < W { at(x + 1, y) } else { at(x, y) };
        sum += if y > 0 { at(x, y - 1) } else { 0.0 };
        sum += if y + 1 < H { at(x, y + 1) } else { at(x, y) };
        sum / 6.0
    }

    /// Draw the fog into `rgba`: one colour, more opaque where there is more of it, and
    /// billowing, because fog is never the same thickness twice. The top of a pool rolls.
    pub fn draw(&mut self) {
        // 2,500 frames advance the four wave phases by 30, 12, 48 and 15 whole cycles.
        self.clock = (self.clock + 1) % 2500;
        let t = f32::from(self.clock) * 0.012;
        let ceiling = if self.ceiling == 0.0 { 0.8 } else { self.ceiling };
        for y in 0..H {
            for x in 0..W {
                let i = y * W + x;
                let a = self.around(x, y);
                let (fx, fy) = (cells(x), cells(y));
                // Slow swells of two sizes drifting opposite ways.
                let billow =
                    0.55 + 0.30 * wave(fx * 0.045 + t, fy * 0.09 - t * 0.4) + 0.15 * wave(fx * 0.13 - t * 1.6, fy * 0.21 + t * 0.5);
                // A little fog should already be visible, so the curve is lifted at the bottom.
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "truncate opacity in 0..=1 to an unsigned pixel channel"
                )]
                let alpha = (a * (2.0 - a) * billow * ceiling * 255.0) as u8;
                self.rgba[i * 4] = self.tint[0];
                self.rgba[i * 4 + 1] = self.tint[1];
                self.rgba[i * 4 + 2] = self.tint[2];
                self.rgba[i * 4 + 3] = alpha;
            }
        }
    }
}

/// A smooth swell between 0 and 1 over two directions, made without a sine table: each
/// direction is a triangle wave rounded off, and the two are multiplied.
fn wave(u: f32, v: f32) -> f32 {
    fn hump(p: f32) -> f32 {
        let f = p % 1.0;
        let f = if f < 0.0 { f + 1.0 } else { f };
        let tri = if f < 0.5 { f * 2.0 } else { 2.0 - f * 2.0 };
        tri * tri * (3.0 - 2.0 * tri)
    }
    hump(u) * hump(v)
}

impl Default for Sim {
    fn default() -> Self {
        Sim::new()
    }
}

/// What the browser calls. There is one fog per page, kept in the module's own memory.
#[cfg(target_arch = "wasm32")]
mod browser {
    use super::Sim;
    use core::ptr::addr_of_mut;

    static mut SIM: Sim = Sim::new();

    fn sim() -> &'static mut Sim {
        // The browser calls these one at a time, from one thread.
        unsafe { &mut *addr_of_mut!(SIM) }
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn fog_width() -> u32 {
        u32::from(super::WIDTH)
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn fog_height() -> u32 {
        u32::from(super::HEIGHT)
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn fog_pixels() -> *const u8 {
        sim().rgba.as_ptr()
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn fog_tint(r: u32, g: u32, b: u32, ceiling: f32) {
        let channel = |value| u8::try_from(value).unwrap_or(u8::MAX);
        sim().tint(channel(r), channel(g), channel(b), ceiling);
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn fog_clear_solids() {
        sim().clear_solids();
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn fog_block(x0: i32, y0: i32, x1: i32, y1: i32) {
        sim().block(x0, y0, x1, y1);
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn fog_emit(amount: f32, x0: i32, x1: i32, y: i32) {
        sim().emit(amount, x0, x1, y);
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn fog_part(x: f32, y: f32, radius: f32) {
        sim().part(x, y, radius);
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn fog_step() -> f32 {
        let s = sim();
        s.step();
        s.draw();
        s.total()
    }

    // Density is the single interface to the new atmospheric renderer. Keep
    // fog_step/fog_pixels for clients with a cached copy of the previous script.
    #[unsafe(no_mangle)]
    pub extern "C" fn fog_density() -> *const f32 {
        sim().fog.as_ptr()
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn fog_prime(depth: f32) {
        sim().prime(depth);
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn fog_advance() {
        sim().step();
    }

    #[panic_handler]
    fn panic(_: &core::panic::PanicInfo) -> ! {
        core::arch::wasm32::unreachable()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sim() -> Box<Sim> {
        Box::new(Sim::new())
    }

    #[test]
    fn seeding_is_bounded_fractional_and_respects_walls() {
        let mut s = sim();
        s.block(1, 0, 2, i32::from(HEIGHT));
        s.prime(3.25);
        assert_eq!(s.total(), cells(W - 1) * 3.25);
        s.prime(1_000.);
        assert_eq!(s.total(), cells((W - 1) * H));
    }

    #[test]
    fn a_clipped_emitter_never_invents_an_edge_source() {
        let mut s = sim();
        s.emit(1., -20, 0, 0);
        s.emit(1., i32::from(WIDTH), i32::MAX, 0);
        s.emit(1., -1, -1, 0);
        s.emit(f32::INFINITY, 0, 2, 0);
        assert_eq!(s.total(), 0.);
        s.emit(2., -1, 2, 0);
        assert_eq!(s.fog[..2], [1., 1.]);
    }

    #[test]
    fn an_invalid_pointer_or_seed_cannot_poison_the_grid() {
        let mut s = sim();
        s.emit(1., 0, 1, 0);
        for bad in [f32::MIN, f32::MAX, f32::NAN, f32::INFINITY] {
            s.part(bad, bad, 4.);
        }
        s.part(0., 0., f32::NAN);
        s.prime(f32::NAN);
        assert_eq!(s.total(), 1.);
        assert_eq!(s.fog[0], 1.);
    }

    fn row_total(s: &Sim, y: usize) -> f32 {
        (0..W).map(|x| s.fog[y * W + x]).sum()
    }

    #[test]
    fn fog_falls_and_lies_on_the_floor() {
        let mut s = sim();
        s.emit(20.0, 60, 80, 5);
        for _ in 0..400 {
            s.step();
        }
        let floor: f32 = (H - 3..H).map(|y| row_total(&s, y)).sum();
        assert!(floor > 0.9 * s.total(), "nearly all of it should be on the floor: {floor} of {}", s.total());
        assert!(row_total(&s, 5) < 0.01, "none of it stays where it was let out");
    }

    #[test]
    fn it_runs_along_the_floor_and_thins_as_it_goes() {
        let mut s = sim();
        for _ in 0..3000 {
            s.emit(0.15, 70, 74, 10);
            s.step();
        }
        let floor = |x: usize| (H - 6..H).map(|y| s.fog[y * W + x]).sum::<f32>();
        assert!(floor(72) > floor(40) && floor(40) > floor(8), "thickest where it lands: {} {} {}", floor(72), floor(40), floor(8));
        assert!(floor(40) > 0.05 && floor(104) > 0.05, "and it reaches well out to both sides: {} {}", floor(40), floor(104));
        assert!((floor(40) - floor(104)).abs() < 0.5 * floor(40).max(floor(104)), "about evenly: {} {}", floor(40), floor(104));
    }

    #[test]
    fn a_pool_gets_deeper_not_denser() {
        let mut s = sim();
        // A narrow well, four cells wide, with thirty cells' worth of fog let into it.
        s.block(60, 40, 70, i32::from(HEIGHT));
        s.block(74, 40, 84, i32::from(HEIGHT));
        s.emit(30.0, 70, 74, i32::from(HEIGHT) - 1);
        for _ in 0..40 {
            s.step();
        }
        assert!(s.fog.iter().all(|f| *f <= FULL * 1.001), "no cell holds more than it can");
        let filled = (40..H).filter(|y| s.fog[y * W + 71] > 0.9).count();
        assert!((6..=8).contains(&filled), "thirty cells' worth in a well four wide stands about seven deep: {filled}");
    }

    #[test]
    fn it_lands_on_a_ledge_and_spills_off_both_ends() {
        let mut s = sim();
        s.block(50, 40, 90, 44);
        for _ in 0..600 {
            s.emit(0.2, 65, 75, 10);
            s.step();
        }
        assert!((50..90).all(|x| (40..44).all(|y| s.fog[y * W + x] == 0.0)), "no fog inside the ledge");
        assert!(row_total(&s, 39) > 0.5, "fog lies on top of the ledge");
        let below_left: f32 = (60..H).map(|y| (30..50).map(|x| s.fog[y * W + x]).sum::<f32>()).sum();
        let below_right: f32 = (60..H).map(|y| (90..110).map(|x| s.fog[y * W + x]).sum::<f32>()).sum();
        assert!(below_left > 1.0 && below_right > 1.0, "it has spilled off both ends: {below_left} {below_right}");
        let under: f32 = (44..60).map(|y| (55..85).map(|x| s.fog[y * W + x]).sum::<f32>()).sum();
        assert!(under < 0.05 * s.total(), "and almost none is directly underneath");
    }

    #[test]
    fn nothing_is_made_and_a_little_is_lost() {
        let mut s = sim();
        s.emit(50.0, 10, 130, 20);
        let before = s.total();
        s.step();
        let after = s.total();
        assert!(after <= before && after > before * 0.99, "{before} -> {after}");
        for _ in 0..20_000 {
            s.step();
        }
        assert!(s.total() < 0.01 * before, "left alone, it clears: {}", s.total());
    }

    #[test]
    fn a_pointer_parts_it() {
        let mut s = sim();
        s.emit(140.0, 0, i32::from(WIDTH), i32::from(HEIGHT) - 1);
        for _ in 0..50 {
            s.step();
        }
        let at = |s: &Sim| s.fog[(H - 1) * W + 72];
        let before = at(&s);
        s.part(72.5, cells(H) - 0.5, 4.0);
        assert!(at(&s) < before * 0.6, "{before} -> {}", at(&s));
    }

    #[test]
    fn it_is_drawn_in_one_colour_and_never_past_its_ceiling() {
        let mut s = sim();
        s.tint(10, 20, 30, 0.5);
        s.emit(500.0, 0, i32::from(WIDTH), i32::from(HEIGHT) - 1);
        s.draw();
        let i = ((H - 1) * W + 3) * 4;
        assert_eq!(&s.rgba[i..i + 3], &[10, 20, 30]);
        assert!(s.rgba[i + 3] <= 128 && s.rgba[i + 3] > 60, "{}", s.rgba[i + 3]);
        assert!((0..40).all(|k| (0.0..=1.0).contains(&wave(cells(k) * 0.37 - 5.0, cells(k) * 0.11))));
        assert_eq!(s.rgba[3], 0, "clear air is clear");
    }
}
