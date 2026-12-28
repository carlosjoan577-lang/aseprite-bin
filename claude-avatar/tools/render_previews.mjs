// Renderiza preview_personagem/*.png via Chromium headless (playwright). Uso: node tools/render_previews.mjs
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url); const { chromium } = require('playwright');
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..'); const out = path.join(root, 'preview_personagem'); fs.mkdirSync(out, { recursive: true });
const mime = { '.html': 'text/html', '.js': 'text/javascript', '.png': 'image/png', '.json': 'application/json', '.glb': 'model/gltf-binary' };
const srv = http.createServer((req, res) => { const f = path.join(root, decodeURIComponent(req.url.split('?')[0]).replace(/^\/$/, '/viewer.html')); if (!f.startsWith(root) || !fs.existsSync(f)) { res.writeHead(404); return res.end(); } res.writeHead(200, { 'content-type': mime[path.extname(f)] || 'application/octet-stream' }); fs.createReadStream(f).pipe(res); });
await new Promise((r) => srv.listen(0, '127.0.0.1', r)); const port = srv.address().port;
const browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist', '--no-sandbox'] });
const only = process.argv.slice(2);
async function shot(name, { w = 900, h = 1400, view = 'front', expr = 'neutro', visem = null, settle = 150, dpr = 1 } = {}) {
  if (only.length && !only.includes(name)) return;
  const page = await browser.newPage({ viewport: { width: w, height: h }, deviceScaleFactor: dpr });
  page.on('console', (m) => { if (m.type() === 'error') console.log('[console.error]', m.text()); }); page.on('pageerror', (e) => console.log('[pageerror]', e.message));
  await page.goto(`http://127.0.0.1:${port}/viewer.html?manual=1&view=${view}&expr=${expr}`); await page.waitForFunction('window.ready === true', null, { timeout: 30000 });
  await page.evaluate(([e, v, s]) => { const a = window.avatar; a.setAutoBlink(false); a.setExpression(e, true); a.setViseme(v, 1); a.advance(s); a.render(); }, [expr, visem, settle]);
  await page.screenshot({ path: path.join(out, name + '.png') }); await page.close(); console.log('ok', name);
}
await shot('01_frente', { view: 'front' }); await shot('02_tres_quartos', { view: 'threeq' }); await shot('03_perfil', { view: 'side' }); await shot('04_costas', { view: 'back' });
await shot('05_busto', { view: 'bust', w: 1000, h: 1000 }); await shot('06_pernas', { view: 'legs', w: 1000, h: 1000 });
const EX = ['confiante', 'feliz_empolgada', 'irritada', 'chateada_magoada', 'preocupada_protetora', 'curiosa_intrometida', 'entediada', 'envergonhada_corada'];
await shot('07_rosto_neutro', { view: 'face', w: 800, h: 800 });
for (const e of EX) await shot('expr_' + e, { view: 'face', expr: e, w: 700, h: 700 });
for (const v of ['A', 'E', 'I', 'O', 'U']) await shot('visema_' + v, { view: 'face', visem: v, w: 500, h: 500 });
await browser.close(); srv.close();
