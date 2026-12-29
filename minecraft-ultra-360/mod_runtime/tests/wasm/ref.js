// Referência: o mesmo mod.wasm no V8 (node ref.js mod.wasm)
const mod = new WebAssembly.Module(require('fs').readFileSync(process.argv[2])), imp = {};
for (const i of WebAssembly.Module.imports(mod)) (imp[i.module] ??= {})[i.name] = () => { throw Error('import chamado: ' + i.name); };
const e = new WebAssembly.Instance(mod, imp).exports;
console.log('layout ' + BigInt.asUintN(64, e.horizon_layout()).toString(16).padStart(16, '0'));
e.horizon_in(0);
const r = BigInt.asUintN(64, e.horizon_hook(0xFFFFFF04 | 0)), p = Number(r >> 32n), n = Number(r & 0xFFFFFFFFn);
let f = 2166136261; for (const b of new Uint8Array(e.memory.buffer, p, n)) f = Math.imul(f ^ b, 16777619) >>> 0;
console.log(`calls ${n} bytes fnv ${f.toString(16).padStart(8, '0')} memoria ${e.memory.buffer.byteLength >> 10} KiB`);
