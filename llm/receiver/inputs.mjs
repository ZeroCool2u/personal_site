// Plain v2. Visitor input never supplies delimiters or state tokens.
// Contraction expansions mirror build_vocab_v2.py.
const contractions = new Map(Object.entries(
{
  "don't": "do not",
  "doesn't": "does not",
  "didn't": "did not",
  "can't": "can not",
  "cannot": "can not",
  "won't": "will not",
  "isn't": "is not",
  "aren't": "are not",
  "wasn't": "was not",
  "weren't": "were not",
  "haven't": "have not",
  "hasn't": "has not",
  "shouldn't": "should not",
  "wouldn't": "would not",
  "couldn't": "could not",
  "it's": "it is",
  "that's": "that is",
  "there's": "there is",
  "what's": "what is",
  "who's": "who is",
  "where's": "where is",
  "we're": "we are",
  "you're": "you are",
  "they're": "they are",
  "we've": "we have",
  "you've": "you have",
  "i've": "i have",
  "i'll": "i will",
  "we'll": "we will",
  "you'll": "you will",
  "i'm": "i am",
  "let's": "let us"
}
));
const suffixes = [
  ['ies','y'], ['es',''], ['s',''], ['ied','y'], ['ed',''], ['ed','e'],
  ['ing',''], ['ing','e'], ['er',''], ['er','e'], ['ly','']
];
const axes = [
  ['<LAMP_OFF>', '<LAMP_ON>', '<LAMP_X>'],
  ['<FOG_CLEAR>', '<FOG_LOW>', '<FOG_HEAVY>'],
  ['<SOAP_OFF>', '<SOAP_ON>'],
  ['<CLK_STOCK>', '<CLK_WARM>', '<CLK_HOT>']
];

function check(ok, what) {
  if (!ok) throw new Error('Receiver input: ' + what);
}

export function makeInputs(vocab, aliases) {
  const words = vocab.tokens;
  const ids = new Map(words.map((w,i) => [w,i]));
  const special = ['<PAD>', '<BOS>', '<EOS>', '<SEP>', '<PROMPT>', '<REPLY>', '<UNK>'];
  check(vocab.version === 2 && ids.size === 512 && words.length === ids.size, 'vocabulary');
  check(special.every((w,i) => words[i] === w), 'special IDs');
  check(axes.flat().every((w,i) => ids.get(w) === 16+i && vocab.state_tokens[w] === 16+i), 'state IDs');
  const alias = new Map(Object.entries(aliases));
  const lookup = w => ids.get(w) ?? ids.get(alias.get(w));
  function resolve(word) {
    const hit = lookup(word);
    if (hit !== undefined) return hit;
    for (const [suffix, ending] of suffixes) {
      if (word.length <= suffix.length + 2 || !word.endsWith(suffix)) continue;
      const stem = word.slice(0,-suffix.length) + ending;
      const id = lookup(stem);
      if (id !== undefined) return id;
      if (['ed','ing','er'].includes(suffix) && stem.length >= 3 &&
          stem[stem.length-1] === stem[stem.length-2]) {
        const undoubled = lookup(stem.slice(0,-1));
        if (undoubled !== undefined) return undoubled;
      }
    }
    return 6;
  }

  function tokenize(input, limit = 64) {
    const text = String(input).replace(/’/g, "'").toLowerCase()
      .replace(/\b[a-z]+(?:'[a-z]+)?\b/g, word => contractions.get(word) ?? word);
    const seq = [];
    for (const [token] of text.matchAll(/[<>/.,?!:\n]|[a-z]+|[0-9]+/g)) {
      const id = resolve(token);
      seq.push(id >= 7 && (id < 16 || id >= 27) ? id : 6);
      if (seq.length === limit) break;
    }
    return seq;
  }

  function encodePrompt(input, state) {
    check(Array.isArray(state) && state.length === 4 &&
      axes.every((axis,i) => axis.includes(state[i])), 'missing or invalid state');
    check(state[1] !== '<FOG_CLEAR>' || state[2] === '<SOAP_OFF>', 'soap in clear air');
    // Reserve 33 of 64 positions for the reply, including its EOS.
    return [1, ...state.map(s => ids.get(s)), 4, ...tokenize(input.trim(), 24), 5];
  }

  function validateVoices(table, synth) {
    const calls = table.utterances;
    check(table.version === 2 && table.source_status === 'signed_off' && table.count === 121 && calls.length === table.count, 'call table');
    check(synth.version === 2 && synth.tokens.length === 512 &&
      synth.tokens.every((entry,id) => entry.token === words[id]), 'synthesis order');
    const meanings = new Set();
    for (const [i,call] of calls.entries()) {
      check(call.id === i && /^theboard_[0-9]+\.wav$/.test(call.file) &&
        (!i || call.file > calls[i-1].file), 'call order');
      const label = tokenize(call.meaning);
      check(label.length && !label.includes(6) && label.length === call.token_ids.length &&
        label.every((id,j) => id === call.token_ids[j]), 'caption mismatch');
      meanings.add(call.meaning);
    }
    check(meanings.size === calls.length, 'duplicate caption');
  }
  return { tokenize, encodePrompt, validateVoices };
}
