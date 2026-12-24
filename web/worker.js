// One generator per worker. A job names the settings it needs; they are read again only when they change.
const enc = new TextEncoder(), dec = new TextDecoder();
let module, x, loaded = -1;

const put = bytes => { const at = x.room(bytes.length); new Uint8Array(x.memory.buffer).set(bytes, at); };
const take = n => new Uint8Array(x.memory.buffer, x.out(), n).slice();

const ops = {
  presets: () => take(x.presets()),
  facts: () => take(x.facts()),
  shot: a => take(x.shot(...a)),
  frame: a => take(x.frame(...a)),
  cell: a => take(x.cell(...a)),
  info: a => take(x.info(...a)),
  png: (a, bytes) => { put(bytes); return take(x.png(...a)); },
};

onmessage = async ({ data: { id, wasm, op, args = [], key, files, bytes } }) => {
  if (wasm) { module = wasm; return; }
  try {
    if (!x) { x = (await WebAssembly.instantiate(module, {})).exports; loaded = -1; }
    if (files && key !== loaded) {
      const [path, element] = files.map(t => enc.encode(t));
      const both = new Uint8Array(path.length + element.length);
      both.set(path); both.set(element, path.length);
      put(both);
      loaded = -1;
      const bad = x.load(path.length);
      if (bad) throw new Error(dec.decode(take(bad)));
      loaded = key;
    }
    const out = ops[op](args, bytes);
    postMessage({ id, out }, [out.buffer]);
  } catch (e) {
    if (e instanceof WebAssembly.RuntimeError) x = null; // a stopped program cannot be used again
    postMessage({ id, error: String(e.message || e) });
  }
};
