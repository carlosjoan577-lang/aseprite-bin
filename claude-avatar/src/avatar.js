// Avatar 3D "Claude" — Fase 1 v3: malha modelada no Blender (assets/claude_avatar.glb) + rosto/roupas dinâmicos em Three.js.
// Y up, +Z frente do personagem, unidades em metros (altura ~1.72).
// Paleta: amostrada por median-cut da ficha "Três Vistas" (arredondada). Olho âmbar = estimativa visual (// FILL se quiser amostra exata).
import * as THREE from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
const V3 = THREE.Vector3;

export const PALETTE = {
  orange: '#FC5A0C', orangeHi: '#FD7A2E', orangeShade: '#D23602', orangeDeep: '#AB2A02',
  black: '#1D1210', blackHi: '#3C2622',
  skin: '#FDD0C0', skinShade: '#F8AA89',
  eyeTop: '#8A3A08', eyeMid: '#E9961E', eyeLow: '#FFD36A',
  blush: '#FF5A5A', outline: '#2A120A', white: '#FFFFFF', sole: '#F4F1EE',
};

const mulberry = (a) => () => { a |= 0; a = (a + 0x6D2B79F5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const lerp = (a, b, t) => a + (b - a) * t;
const clamp = (x, a, b) => Math.max(a, Math.min(b, x));
const sstep = (a, b, x) => { const t = clamp((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };
const col = (hex) => new THREE.Color(hex);

/* ------------------------------------------------------------------ materiais */
function gradientMap() {
  const d = new Uint8Array([70, 70, 70, 255, 150, 150, 150, 255, 215, 215, 215, 255, 255, 255, 255, 255]);
  const t = new THREE.DataTexture(d, 4, 1, THREE.RGBAFormat); t.minFilter = t.magFilter = THREE.NearestFilter; t.needsUpdate = true; return t;
}
const GRAD = gradientMap();
const toon = (o) => new THREE.MeshToonMaterial({ gradientMap: GRAD, ...o });
const outlineMat = (t = 0.0022) => new THREE.ShaderMaterial({
  uniforms: { t: { value: t }, c: { value: col(PALETTE.outline) } },
  vertexShader: 'uniform float t; void main(){ gl_Position = projectionMatrix*modelViewMatrix*vec4(position+normalize(normal)*t,1.0); }',
  fragmentShader: 'uniform vec3 c; void main(){ gl_FragColor = vec4(c,1.0); }', side: THREE.BackSide,
});
function withOutline(mesh, t) { const o = new THREE.Mesh(mesh.geometry, outlineMat(t)); o.frustumCulled = false; mesh.add(o); mesh.userData.outline = o; return mesh; }

/* ------------------------------------------------------------------ texturas */
function canvasTex(w, h, draw) { const c = document.createElement('canvas'); c.width = w; c.height = h; const ctx = c.getContext('2d'); draw(ctx, w, h); const t = new THREE.CanvasTexture(c); t.colorSpace = THREE.SRGBColorSpace; t.anisotropy = 8; t.flipY = false; return t; }
function asterisk(ctx, x, y, r, color, spokes = 8, lw = null, sx = 1) {
  ctx.save(); ctx.translate(x, y); ctx.scale(sx, 1); ctx.strokeStyle = color; ctx.lineCap = 'round'; ctx.lineWidth = lw || r * 0.30;
  for (let i = 0; i < spokes; i++) { const a = (i / spokes) * Math.PI; ctx.beginPath(); ctx.moveTo(-Math.sin(a) * r, -Math.cos(a) * r); ctx.lineTo(Math.sin(a) * r, Math.cos(a) * r); ctx.stroke(); }
  ctx.restore();
}
const starTex = (color) => canvasTex(128, 128, (ctx) => asterisk(ctx, 64, 64, 52, color, 8, 9));

function topTexture() {
  return canvasTex(1024, 512, (ctx, w, h) => {
    const g = ctx.createLinearGradient(0, 0, 0, h); g.addColorStop(0, PALETTE.orangeHi); g.addColorStop(0.5, PALETTE.orange); g.addColorStop(1, PALETTE.orangeShade); ctx.fillStyle = g; ctx.fillRect(0, 0, w, h);
    asterisk(ctx, 512, 262, 64, '#fff', 8, 11, 35 / 64);
    ctx.save(); ctx.translate(512, 372); ctx.font = '600 46px Georgia, "Times New Roman", serif'; ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
    const tw = ctx.measureText('Claude').width; ctx.scale(92 / tw, 1); ctx.fillStyle = '#fff'; ctx.fillText('Claude', 0, 0); ctx.restore();
  });
}
function legTexture() { // u: 0..1 em volta da perna (frente = .25, costas = .75); v = 1 - altura (m)
  return canvasTex(1024, 2048, (ctx, w, h) => {
    const y = (hm) => (1 - hm) * h, TOP = 0.585;
    ctx.fillStyle = PALETTE.skin; ctx.fillRect(0, 0, w, h);
    const sk = ctx.createLinearGradient(0, y(1.0), 0, y(TOP)); sk.addColorStop(0, '#FFD9CB'); sk.addColorStop(1, PALETTE.skin); ctx.fillStyle = sk; ctx.fillRect(0, 0, w, y(TOP));
    ctx.fillStyle = PALETTE.black; ctx.fillRect(0, y(TOP), w, h - y(TOP));
    ctx.fillStyle = PALETTE.orange; ctx.fillRect(0, y(TOP - 0.012), w, y(TOP - 0.040) - y(TOP - 0.012)); ctx.fillRect(0, y(TOP - 0.056), w, y(TOP - 0.074) - y(TOP - 0.056));
    for (const u of [0, 0.25, 0.5, 1]) asterisk(ctx, u * w, y(0.47), 86, PALETTE.orange, 8, 20, 0.62);
    for (const u of [0.25, 0.5, 1]) asterisk(ctx, u * w, y(0.30), 52, PALETTE.orange, 8, 12, 0.62);
  });
}
function skirtTexture() { // v: 0 bainha .. 1 cós, faixa y .79..1.06
  return canvasTex(2048, 256, (ctx, w, h) => {
    ctx.fillStyle = PALETTE.black; ctx.fillRect(0, 0, w, h);
    const band = (y0, y1) => { ctx.fillStyle = PALETTE.orange; ctx.fillRect(0, h - y1 * h, w, (y1 - y0) * h); };
    band(0.00, 0.052); band(0.096, 0.148);
    asterisk(ctx, w * 0.425, h * (1 - 0.3), 21, PALETTE.orange, 8, 4, 1.5);
  });
}

/* ------------------------------------------------------------------ rosto (canvas) */
export const EXPRESSIONS = {
  neutro:               { browY: 0, browAng: 0.05, browCurve: 0.3, eyeOpen: 1, eyeSmile: 0, pupil: 1, mouthW: 38, mouthOpen: 0, mouthCurve: 0.25, blush: 0.08, tilt: 0, yaw: 0 },
  // CONFIANTE: sorriso provocador de lado, sobrancelha levantada
  confiante:            { browY: -6, browAng: 0.16, browCurve: 0.2, browYR: -16, eyeOpen: 0.82, eyeSmile: 0, pupil: 0.95, mouthW: 46, mouthOpen: 0.18, mouthCurve: 0.85, mouthTilt: 0.8, teeth: 1, blush: 0.12, tilt: 0.05, yaw: -0.08 },
  // FELIZ_EMPOLGADA
  feliz_empolgada:      { browY: -16, browAng: -0.08, browCurve: 0.5, eyeOpen: 1, eyeSmile: 0.0, pupil: 1.15, sparkle: 1, mouthW: 56, mouthOpen: 0.85, mouthCurve: 1, teeth: 1, tongue: 1, blush: 0.35, tilt: -0.04, yaw: 0 },
  // IRRITADA / brava_corada
  irritada:             { browY: 6, browAng: 0.62, browCurve: -0.1, eyeOpen: 0.78, eyeSmile: 0, pupil: 0.7, mouthW: 50, mouthOpen: 0.38, mouthCurve: -0.55, teeth: 1, grit: 1, blush: 0.85, vein: 1, tilt: 0.02, yaw: 0 },
  // CHATEADA_MAGOADA
  chateada_magoada:     { browY: -4, browAng: -0.42, browCurve: 0.45, eyeOpen: 0.9, eyeSmile: 0, pupil: 1.2, wet: 1, mouthW: 34, mouthOpen: 0.1, mouthCurve: -0.75, wobble: 1, blush: 0.35, tear: 1, tilt: 0.06, yaw: 0.06, look: [0, 14] },
  // PREOCUPADA_PROTETORA
  preocupada_protetora: { browY: -14, browAng: -0.34, browCurve: 0.35, eyeOpen: 1, eyeSmile: 0, pupil: 1.05, wet: 0.5, mouthW: 30, mouthOpen: 0.12, mouthCurve: -0.3, blush: 0.12, sweat: 1, tilt: 0.07, yaw: 0 },
  // CURIOSA_INTROMETIDA
  curiosa_intrometida:  { browY: -8, browAng: 0.0, browCurve: 0.5, browYR: -24, browAngR: -0.25, eyeOpen: 1.0, eyeSmile: 0, pupil: 1.2, sparkle: 0.5, mouthW: 20, mouthOpen: 0.32, mouthCurve: 0.2, blush: 0.1, tilt: 0.14, yaw: -0.12, look: [-16, -6] },
  // ENTEDIADA
  entediada:            { browY: 8, browAng: 0.12, browCurve: -0.15, eyeOpen: 0.42, eyeSmile: 0, pupil: 0.85, mouthW: 30, mouthOpen: 0, mouthCurve: -0.12, blush: 0, tilt: -0.07, yaw: 0.1, look: [18, 4] },
  // ENVERGONHADA_CORADA
  envergonhada_corada:  { browY: -6, browAng: -0.3, browCurve: 0.4, eyeOpen: 0.72, eyeSmile: 0, pupil: 0.95, wet: 0.7, mouthW: 30, mouthOpen: 0.22, mouthCurve: -0.1, wobble: 1, blush: 1, sweat: 1, tilt: 0.1, yaw: 0.2, look: [-26, 12], steam: 1 },
};
export const VISEMES = { // sobrepõem boca (LipSync)
  A: { mouthOpen: 1.0, mouthW: 42, mouthCurve: 0.15, teeth: 0.6, tongue: 0.6 },
  E: { mouthOpen: 0.45, mouthW: 56, mouthCurve: 0.1, teeth: 1, tongue: 0 },
  I: { mouthOpen: 0.22, mouthW: 58, mouthCurve: 0.2, teeth: 1, tongue: 0 },
  O: { mouthOpen: 0.8, mouthW: 22, mouthCurve: 0, teeth: 0, tongue: 0.5 },
  U: { mouthOpen: 0.38, mouthW: 16, mouthCurve: 0, teeth: 0, tongue: 0 },
};
const FACE_DEFAULT = { browY: 0, browYR: null, browAng: 0, browAngR: null, browCurve: 0.3, eyeOpen: 1, eyeSmile: 0, pupil: 1, sparkle: 0, wet: 0, look: [0, 0], mouthW: 38, mouthOpen: 0, mouthCurve: 0.2, mouthTilt: 0, teeth: 0, tongue: 0, grit: 0, wobble: 0, blush: 0, tear: 0, sweat: 0, vein: 0, steam: 0, tilt: 0, yaw: 0, blink: 0, winkL: 0, winkR: 0 };

function drawFace(ctx, P, W = 1024, H = 1024) {
  ctx.clearRect(0, 0, W, H);
  const eyeY = 432, ex = 172, inkc = '#2A120A';
  const blushPos = [[512 - ex - 6, eyeY + 138], [512 + ex + 6, eyeY + 138]];
  // blush
  if (P.blush > 0.02) for (const [bx, by] of blushPos) {
    const g = ctx.createRadialGradient(bx, by, 4, bx, by, 96); g.addColorStop(0, `rgba(255,70,80,${0.62 * P.blush})`); g.addColorStop(1, 'rgba(255,70,80,0)');
    ctx.save(); ctx.translate(bx, by); ctx.scale(1, 0.46); ctx.translate(-bx, -by); ctx.fillStyle = g; ctx.beginPath(); ctx.arc(bx, by, 96, 0, 7); ctx.fill(); ctx.restore();
    if (P.blush > 0.6) { ctx.strokeStyle = `rgba(255,90,95,${0.8 * P.blush})`; ctx.lineWidth = 5; ctx.lineCap = 'round'; for (let i = -1; i <= 1; i++) { ctx.beginPath(); ctx.moveTo(bx + i * 26 - 10, by + 16); ctx.lineTo(bx + i * 26 + 8, by - 16); ctx.stroke(); } }
  }
  // olhos
  for (const side of [-1, 1]) {
    const cx = 512 + side * ex, cy = eyeY;
    const wink = side < 0 ? P.winkL : P.winkR;
    const open = clamp(P.eyeOpen * (1 - Math.max(P.blink, wink)), 0, 1.1);
    const smile = P.eyeSmile;
    const rx = 92, ry = 124;
    if (smile > 0.5 || open < 0.06) { // olho fechado / ^ ^
      ctx.strokeStyle = inkc; ctx.lineWidth = 15; ctx.lineCap = 'round'; ctx.beginPath();
      const up = smile > 0.5 ? -46 : 10; ctx.moveTo(cx - 72, cy + 24); ctx.quadraticCurveTo(cx, cy + 24 + up * 2, cx + 72, cy + 24); ctx.stroke();
    } else {
      const bottom = cy + ry * 0.82, top = bottom - 2 * ry * 0.82 * Math.min(open, 1), ccy = (top + bottom) / 2, cry = (bottom - top) / 2;
      ctx.save(); ctx.beginPath(); ctx.ellipse(cx, ccy, rx, cry, 0, 0, 7); ctx.clip();
      ctx.fillStyle = '#FFF4EE'; ctx.fillRect(cx - 90, top - 10, 180, cry * 2 + 20);
      const ix = cx + (P.look[0] || 0) * 0.6 + side * 0, iy = ccy + 6 + (P.look[1] || 0) * 0.6, ir = 66 * (0.92 + 0.08 * P.pupil);
      const g = ctx.createLinearGradient(0, iy - ir, 0, iy + ir); g.addColorStop(0, PALETTE.eyeTop); g.addColorStop(0.45, PALETTE.eyeMid); g.addColorStop(1, PALETTE.eyeLow);
      ctx.fillStyle = g; ctx.beginPath(); ctx.ellipse(ix, iy, ir * 0.86, ir * 1.12, 0, 0, 7); ctx.fill();
      ctx.strokeStyle = '#5A1E06'; ctx.lineWidth = 6; ctx.stroke();
      ctx.fillStyle = '#1A0A06'; ctx.beginPath(); ctx.ellipse(ix, iy + 2, 27 * P.pupil, 38 * P.pupil, 0, 0, 7); ctx.fill();
      ctx.fillStyle = '#fff'; ctx.beginPath(); ctx.arc(ix - 20, iy - 28, 17, 0, 7); ctx.fill(); ctx.beginPath(); ctx.arc(ix + 24, iy + 28, 8, 0, 7); ctx.fill();
      if (P.sparkle > 0.1) { ctx.fillStyle = '#fff'; asterisk(ctx, ix + 22, iy - 8, 15 * P.sparkle, '#fff', 4, 5); ctx.fillStyle = '#fff'; }
      if (P.wet > 0.1) { ctx.fillStyle = `rgba(160,220,255,${0.45 * P.wet})`; ctx.beginPath(); ctx.ellipse(cx, bottom - 12, rx, 20, 0, 0, 7); ctx.fill(); ctx.fillStyle = `rgba(255,255,255,${0.85 * P.wet})`; ctx.beginPath(); ctx.arc(ix + 3, iy + 12, 12, 0, 7); ctx.fill(); }
      const sh = ctx.createLinearGradient(0, top, 0, top + 60); sh.addColorStop(0, 'rgba(40,12,4,0.55)'); sh.addColorStop(1, 'rgba(40,12,4,0)'); ctx.fillStyle = sh; ctx.fillRect(cx - 90, top, 180, 60);
      ctx.restore();
      // cílios superiores + asa
      ctx.strokeStyle = inkc; ctx.lineCap = 'round'; ctx.lineWidth = 17; ctx.beginPath(); ctx.ellipse(cx, ccy, rx + 2, cry + 2, 0, Math.PI * 1.04, Math.PI * 1.96); ctx.stroke();
      ctx.lineWidth = 11; ctx.beginPath(); ctx.moveTo(cx + side * (rx - 4), top + cry * 0.45); ctx.quadraticCurveTo(cx + side * (rx + 24), top + cry * 0.3, cx + side * (rx + 36), top + cry * 0.05); ctx.stroke();
      ctx.lineWidth = 4; ctx.beginPath(); ctx.ellipse(cx, ccy, rx, cry, 0, Math.PI * 0.12, Math.PI * 0.88); ctx.stroke();
    }
    // sobrancelha
    const bY = side < 0 ? P.browY : (P.browYR ?? P.browY), bA = side < 0 ? P.browAng : (P.browAngR ?? P.browAng);
    const by = cy - 172 + bY, inner = cx - side * 56, outer = cx + side * 80, dy = Math.sin(bA) * 62;
    ctx.strokeStyle = '#3A1608'; ctx.lineCap = 'round'; ctx.lineWidth = 28 + Math.max(0, bA) * 8;
    ctx.beginPath(); ctx.moveTo(inner, by + dy); ctx.quadraticCurveTo(lerp(inner, outer, 0.5), by - P.browCurve * 28, outer, by - dy * 0.7 + 8); ctx.stroke();
    // lágrima
    if (P.tear > 0.1) {
      ctx.fillStyle = `rgba(140,210,255,${0.85 * P.tear})`; const tx = cx + side * 40, ty = cy + 96;
      ctx.beginPath(); ctx.moveTo(tx, ty); ctx.bezierCurveTo(tx + 26, ty + 80, tx + 20, ty + 150, tx, ty + 190); ctx.bezierCurveTo(tx - 26, ty + 150, tx - 22, ty + 80, tx, ty); ctx.fill();
      ctx.fillStyle = 'rgba(255,255,255,0.8)'; ctx.beginPath(); ctx.arc(tx - 6, ty + 120, 6, 0, 7); ctx.fill();
    }
  }
  // sardas
  ctx.fillStyle = 'rgba(190,95,70,0.55)'; for (const [fx, fy] of [[330,560],[360,585],[392,556],[420,590],[694,560],[664,585],[632,556],[604,590],[350,612],[674,612]]) { ctx.beginPath(); ctx.arc(fx, fy, 5, 0, 7); ctx.fill(); }
  // nariz
  ctx.strokeStyle = 'rgba(190,100,80,0.8)'; ctx.lineWidth = 5; ctx.lineCap = 'round'; ctx.beginPath(); ctx.moveTo(508, 600); ctx.quadraticCurveTo(512, 612, 520, 606); ctx.stroke();
  // boca
  const mx = 512, my = 690, w = P.mouthW * 1.3, o = P.mouthOpen, c = P.mouthCurve, tl = P.mouthTilt;
  const wob = P.wobble ? Math.sin(performance.now() / 70) * 3 : 0;
  const cl = [mx - w, my - c * 22 + tl * 14 + wob], cr = [mx + w, my - c * 22 - tl * 18 - wob];
  if (o < 0.1) {
    ctx.strokeStyle = '#8A2A1C'; ctx.lineWidth = 9; ctx.lineCap = 'round'; ctx.beginPath(); ctx.moveTo(...cl); ctx.quadraticCurveTo(mx, my + c * 30 + (P.wobble ? 6 : 0), ...cr); ctx.stroke();
    if (tl > 0.3) { ctx.beginPath(); ctx.moveTo(cr[0], cr[1]); ctx.lineTo(cr[0] + 10, cr[1] - 12); ctx.stroke(); }
  } else {
    const hh = o * 78;
    ctx.save(); ctx.beginPath(); ctx.moveTo(...cl); ctx.quadraticCurveTo(mx, my - c * 6 - 8, ...cr); ctx.quadraticCurveTo(mx, my + hh * 1.9 + c * 10, ...cl); ctx.closePath();
    ctx.fillStyle = '#7A1620'; ctx.fill(); ctx.clip();
    if (P.tongue > 0.1) { ctx.fillStyle = '#FF8A94'; ctx.beginPath(); ctx.ellipse(mx, my + hh * 1.5, w * 0.55, hh * 0.55, 0, 0, 7); ctx.fill(); }
    if (P.teeth > 0.1) { ctx.fillStyle = '#fff'; ctx.fillRect(mx - w, my - 16, w * 2, 16 + hh * 0.42 * P.teeth); if (P.grit) { ctx.fillStyle = '#fff'; ctx.fillRect(mx - w, my - 16, w * 2, 70); ctx.strokeStyle = '#B8808A'; ctx.lineWidth = 3; for (let i = -3; i <= 3; i++) { ctx.beginPath(); ctx.moveTo(mx + i * w / 3.4, my - 16); ctx.lineTo(mx + i * w / 3.4, my + 50); ctx.stroke(); } } }
    ctx.restore();
    ctx.strokeStyle = '#8A2A1C'; ctx.lineWidth = 8; ctx.lineCap = 'round'; ctx.beginPath(); ctx.moveTo(...cl); ctx.quadraticCurveTo(mx, my - c * 6 - 8, ...cr); ctx.quadraticCurveTo(mx, my + hh * 1.9 + c * 10, ...cl); ctx.stroke();
  }
  // marca de raiva
  if (P.vein > 0.1) {
    const vx = 790, vy = 250; ctx.strokeStyle = '#E8141C'; ctx.lineWidth = 11; ctx.lineCap = 'round';
    for (const [a, b] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) { ctx.beginPath(); ctx.moveTo(vx + a * 14, vy + b * 14); ctx.quadraticCurveTo(vx + a * 14, vy + b * 36, vx + a * 40, vy + b * 36); ctx.stroke(); }
  }
  if (P.sweat > 0.1) { const sx = 700, sy = 260; ctx.fillStyle = 'rgba(140,210,255,0.9)'; ctx.beginPath(); ctx.moveTo(sx, sy); ctx.bezierCurveTo(sx + 44, sy + 70, sx + 36, sy + 120, sx, sy + 120); ctx.bezierCurveTo(sx - 36, sy + 120, sx - 44, sy + 70, sx, sy); ctx.fill(); ctx.fillStyle = 'rgba(255,255,255,.8)'; ctx.beginPath(); ctx.arc(sx - 10, sy + 86, 8, 0, 7); ctx.fill(); }
  if (P.steam > 0.1) { ctx.strokeStyle = 'rgba(255,255,255,.75)'; ctx.lineWidth = 8; ctx.lineCap = 'round'; for (const sx of [300, 340]) { ctx.beginPath(); ctx.moveTo(sx, 300); ctx.bezierCurveTo(sx - 20, 270, sx + 20, 240, sx, 210); ctx.stroke(); } }
}


/* ------------------------------------------------------------------ montagem */
const smoothstep = sstep;
export async function createAvatar({ canvas, alpha = true, antialias = true, pixelRatio = 1, glb = './assets/claude_avatar.glb' } = {}) {
  const renderer = new THREE.WebGLRenderer({ canvas, alpha, antialias, preserveDrawingBuffer: true });
  renderer.setPixelRatio(pixelRatio); renderer.setClearColor(0x000000, 0);
  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(24, 1, 0.05, 50);
  scene.add(new THREE.HemisphereLight(0xfff0e6, 0x5a2a18, 1.5));
  const key = new THREE.DirectionalLight(0xffffff, 2.3); key.position.set(1.4, 2.4, 2.6); scene.add(key);
  const fill = new THREE.DirectionalLight(0xffc8a8, 0.9); fill.position.set(-2, 1.2, 1.5); scene.add(fill);
  const rim = new THREE.DirectionalLight(0xff7a30, 1.6); rim.position.set(-1.2, 2, -2.5); scene.add(rim);

  const root = new THREE.Group(); scene.add(root);
  const torsoG = new THREE.Group(); torsoG.position.set(0, 1.07, 0); root.add(torsoG);
  const headG = new THREE.Group(); headG.position.set(0, 0.40, 0); torsoG.add(headG); // pescoço em y=1.47
  const gltf = await new GLTFLoader().loadAsync(glb);
  const model = gltf.scene; root.add(model); root.updateMatrixWorld(true);
  const drop = []; model.traverse((o) => { if (o.isLight || o.isCamera) drop.push(o); }); drop.forEach((o) => o.parent.remove(o));

  // materiais
  const topTex = topTexture(), skirtTex = skirtTexture(), legTex = legTexture(); legTex.wrapS = THREE.RepeatWrapping;
  const faceCanvas = document.createElement('canvas'); faceCanvas.width = faceCanvas.height = 1024; const fctx = faceCanvas.getContext('2d');
  const faceTex = new THREE.CanvasTexture(faceCanvas); faceTex.colorSpace = THREE.SRGBColorSpace; faceTex.anisotropy = 8; faceTex.flipY = false;
  const THIN = new Set(['belt', 'shoe_collar_L', 'shoe_collar_R', 'shoe_rim_L', 'shoe_rim_R', 'top', 'skirt']);
  const locks = [], skirtRef = {}; const parts = { head: [], torso: [], world: [] };
  const isHeadPart = (n) => n === 'head' || n === 'face' || n.startsWith('ear_') || n.startsWith('hair_');
  const isTorsoPart = (n) => n === 'torso' || n === 'top' || n === 'belt' || n.startsWith('buckle_') || n.startsWith('arm_') || n.startsWith('hand_');
  for (const node of [...model.children]) {
    const name = node.name; const meshes = []; node.traverse((o) => { if (o.isMesh) meshes.push(o); });
    for (const m of meshes) {
      const gm = m.material; let mat;
      if (name === 'face') mat = new THREE.MeshBasicMaterial({ map: faceTex, transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -4, polygonOffsetUnits: -4 });
      else if (name === 'top') mat = toon({ map: topTex, side: THREE.DoubleSide });
      else if (name === 'skirt') mat = toon({ map: skirtTex, side: THREE.DoubleSide });
      else if (name === 'leg_R' || name === 'leg_L') mat = toon({ map: legTex });
      else mat = toon({ color: gm.color.clone(), side: THIN.has(name) ? THREE.DoubleSide : THREE.FrontSide });
      m.material = mat; m.frustumCulled = false;
      if (name !== 'face' && name !== 'hair_cap' && !name.startsWith('shoe_')) withOutline(m, name.startsWith('hair_') ? 0.0014 : name === 'head' ? 0.0016 : name.startsWith('shoe_') || name.startsWith('hand_') ? 0.0011 : 0.0018);
    }
    if (isHeadPart(name)) { headG.attach(node); parts.head.push(node); } else if (isTorsoPart(name)) { torsoG.attach(node); parts.torso.push(node); } else { parts.world.push(node); }
    const lk = /^hair_\d{3}_/.test(name);
    if (lk) { const m = meshes[0]; const pos = m.geometry.attributes.position; const rest = Float32Array.from(pos.array), w = new Float32Array(pos.count); let md = 1e-6; for (let i = 0; i < pos.count; i++) md = Math.max(md, -rest[i * 3 + 1]);
      for (let i = 0; i < pos.count; i++) w[i] = Math.pow(clamp(-rest[i * 3 + 1] / md, 0, 1), 1.7);
      locks.push({ node, m, pos, rest, w, off: new V3(), vel: new V3(), prev: new V3(), init: false, ph: Math.random() * 6.28 }); }
    if (name === 'skirt') { const pos = meshes[0].geometry.attributes.position; skirtRef.pos = pos; skirtRef.rest = Float32Array.from(pos.array); skirtRef.off = new Float32Array(pos.count * 3); skirtRef.vel = new Float32Array(pos.count * 3); skirtRef.last = null; skirtRef.n = pos.count; }
  }
  root.updateMatrixWorld(true);

  /* ---------------- estado / animação ---------------- */
  const state = { cur: { ...FACE_DEFAULT, ...EXPRESSIONS.neutro }, tgt: { ...FACE_DEFAULT, ...EXPRESSIONS.neutro }, viseme: null, visW: 0, time: 0, autoBlink: true, blinkT: 3, idle: true };
  const NUM = ['browY', 'browAng', 'browCurve', 'eyeOpen', 'eyeSmile', 'pupil', 'sparkle', 'wet', 'mouthW', 'mouthOpen', 'mouthCurve', 'mouthTilt', 'teeth', 'tongue', 'grit', 'wobble', 'blush', 'tear', 'sweat', 'vein', 'steam', 'tilt', 'yaw'];
  function setExpression(name, immediate = false) { const ex = EXPRESSIONS[name === 'brava_corada' ? 'irritada' : name]; if (!ex) throw new Error('expressão desconhecida: ' + name); state.tgt = { ...FACE_DEFAULT, ...ex }; state.name = name; if (immediate) state.cur = { ...state.tgt, look: [...state.tgt.look] }; }
  function setViseme(v, w = 1) { state.viseme = v && VISEMES[v] ? v : null; state.visW = state.viseme ? w : 0; }
  function stepFace(dt) {
    const c = state.cur, t = state.tgt, k = 1 - Math.exp(-dt * 12);
    for (const n of NUM) c[n] = lerp(c[n], t[n] ?? 0, k);
    for (const n of ['browYR', 'browAngR']) c[n] = t[n] == null ? null : (c[n] == null ? t[n] : lerp(c[n], t[n], k));
    c.look = [lerp(c.look[0], t.look[0], k), lerp(c.look[1], t.look[1], k)];
    if (state.autoBlink) { state.blinkT -= dt; if (state.blinkT < 0) { state.blinkT = 2.5 + Math.random() * 3.5; state.blinkPh = 0.16; } }
    if (state.blinkPh > 0) { state.blinkPh -= dt; c.blink = Math.sin(clamp(state.blinkPh / 0.16, 0, 1) * Math.PI); } else c.blink = 0;
  }
  function effectiveFace() { const f = { ...state.cur }; if (state.viseme && state.visW > 0) { const V = VISEMES[state.viseme], w = state.visW; for (const n of Object.keys(V)) f[n] = lerp(f[n] ?? 0, V[n], w); f.mouthTilt = lerp(f.mouthTilt || 0, 0, w); f.grit = 0; f.wobble = 0; } return f; }
  function redrawFace() { drawFace(fctx, effectiveFace()); faceTex.needsUpdate = true; }
  function applyPose() {
    const t = state.time, c = state.cur, on = state.idle ? 1 : 0;
    const sway = Math.sin(t * 1.1) * on, sway2 = Math.sin(t * 0.7 + 1) * on, br = Math.sin(t * 1.9) * on;
    root.position.x = sway * .006; root.rotation.y = sway2 * .03; root.rotation.z = sway * .008;
    torsoG.rotation.set(br * .006, -sway2 * .02 + c.yaw * 0.25, c.tilt * 0.25); torsoG.scale.set(1, 1 + br * .003, 1 + br * .004);
    headG.rotation.set(Math.sin(t * .9) * .015 * on, c.yaw * 0.9 + sway2 * .03, c.tilt + Math.sin(t * .8) * .01 * on);
    root.updateMatrixWorld(true);
  }
  const _w = new V3(), _d = new V3(), _l = new V3(), _q = new THREE.Quaternion(), _m = new THREE.Matrix4(), _p = new V3();
  function stepPhysics(dt) {
    dt = Math.min(dt, 1 / 30); const wind = state.idle ? Math.sin(state.time * 0.8) * 0.004 : 0;
    headG.getWorldQuaternion(_q).invert();
    for (const L of locks) {
      L.node.getWorldPosition(_w); if (!L.init) { L.prev.copy(_w); L.init = true; }
      _d.copy(_w).sub(L.prev); L.prev.copy(_w); L.off.addScaledVector(_d, -1.0);
      const k = 55, c = 6.5; _l.copy(L.off).multiplyScalar(-k).addScaledVector(L.vel, -c); L.vel.addScaledVector(_l, dt); L.off.addScaledVector(L.vel, dt); L.off.clampLength(0, 0.14);
      _l.copy(L.off); _l.x += wind * Math.sin(L.ph + state.time * 1.3); _l.applyQuaternion(_q);
      const P = L.pos.array, R = L.rest, W = L.w; for (let i = 0, n = W.length; i < n; i++) { const w = W[i]; P[i * 3] = R[i * 3] + _l.x * w; P[i * 3 + 1] = R[i * 3 + 1] + _l.y * w; P[i * 3 + 2] = R[i * 3 + 2] + _l.z * w; }
      L.pos.needsUpdate = true;
    }
    if (skirtRef.pos) {
      const S = skirtRef, P = S.pos.array; _m.copy(root.matrixWorld); if (!S.last) { S.last = new Float32Array(S.n * 3); }
      for (let i = 0; i < S.n; i++) {
        const rx = S.rest[i * 3], ry = S.rest[i * 3 + 1], rz = S.rest[i * 3 + 2]; const wg = 1 - sstep(0.89, 1.05, ry); _p.set(rx, ry, rz).applyMatrix4(_m); const o = i * 3;
        if (!S.init) { S.last[o] = _p.x; S.last[o + 1] = _p.y; S.last[o + 2] = _p.z; }
        S.off[o] -= _p.x - S.last[o]; S.off[o + 1] -= _p.y - S.last[o + 1]; S.off[o + 2] -= _p.z - S.last[o + 2]; S.last[o] = _p.x; S.last[o + 1] = _p.y; S.last[o + 2] = _p.z;
        for (let a = 0; a < 3; a++) { const f = -(60 - 40 * wg) * S.off[o + a] - 6.5 * S.vel[o + a]; S.vel[o + a] += f * dt; S.off[o + a] += S.vel[o + a] * dt; }
        S.off[o + 1] = Math.min(S.off[o + 1], 0.01);
        { const rl = Math.hypot(rx, rz) || 1, ux = rx / rl, uz = rz / rl, inw = -(S.off[o] * ux + S.off[o + 2] * uz); if (inw > 0.005) { const e = (inw - 0.005) * wg; S.off[o] += e * ux; S.off[o + 2] += e * uz; if (S.vel[o] * ux + S.vel[o + 2] * uz < 0) { S.vel[o] *= 0.3; S.vel[o + 2] *= 0.3; } } }
        const lim = 0.05 * wg, m = Math.hypot(S.off[o], S.off[o + 1], S.off[o + 2]); if (m > lim) { const k2 = lim / m; S.off[o] *= k2; S.off[o + 1] *= k2; S.off[o + 2] *= k2; }
        P[o] = rx + S.off[o] * wg; P[o + 1] = ry + S.off[o + 1] * wg; P[o + 2] = rz + S.off[o + 2] * wg;
      }
      S.init = true; S.pos.needsUpdate = true;
    }
  }
  function step(dt = 1 / 60) { state.time += dt; stepFace(dt); applyPose(); stepPhysics(dt); redrawFace(); }
  function advance(n = 1, dt = 1 / 60) { for (let i = 0; i < n; i++) step(dt); }

  const VIEWS = {
    front: { t: [0, .86, 0], d: 4.7, az: 0, el: 0.02, fov: 24 }, back: { t: [0, .86, 0], d: 4.7, az: Math.PI, el: 0.02, fov: 24 },
    side: { t: [0, .86, 0], d: 4.7, az: Math.PI / 2, el: 0.02, fov: 24 }, threeq: { t: [0, .86, 0], d: 4.7, az: .62, el: .06, fov: 24 },
    bust: { t: [0, 1.32, 0], d: 2.3, az: 0, el: .02, fov: 24 }, face: { t: [0, 1.57, .04], d: 1.12, az: 0, el: .0, fov: 22 }, face34: { t: [0, 1.57, .04], d: 1.12, az: .5, el: .03, fov: 22 },
    legs: { t: [0, .38, 0], d: 2.4, az: .4, el: .02, fov: 24 },
  };
  function setView(name, o = {}) { const v = { ...(VIEWS[name] || VIEWS.front), ...o }; camera.fov = v.fov; camera.updateProjectionMatrix(); const t = new V3(...v.t); camera.position.set(t.x + Math.sin(v.az) * v.d * Math.cos(v.el), t.y + Math.sin(v.el) * v.d, t.z + Math.cos(v.az) * v.d * Math.cos(v.el)); camera.lookAt(t); }
  function resize(w, h) { renderer.setSize(w, h, false); camera.aspect = w / h; camera.updateProjectionMatrix(); }
  function render() { renderer.render(scene, camera); }
  setView('front'); applyPose(); redrawFace();
  return { THREE, scene, camera, renderer, root, state, setExpression, setViseme, setView, resize, render, step, advance, expressions: Object.keys(EXPRESSIONS), visemes: Object.keys(VISEMES), VIEWS,
    setAutoBlink: (b) => { state.autoBlink = b; }, setIdle: (b) => { state.idle = b; }, getFace: effectiveFace, locks };
}
