// Avatar 3D procedural "Claude" — Fase 1.
// Y up, +Z frente do personagem, unidades em metros (altura ~1.70).
// Paleta: amostrada por median-cut da ficha "Três Vistas" (arredondada). Olho âmbar = estimativa visual (// FILL se quiser amostra exata).
import * as THREE from 'three';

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

/* ------------------------------------------------------------------ geometria */
// loft elíptico: rings de baixo para cima {y,rx,rz,cz,cx,color}; ângulo a=0 é a frente (+Z), u=0.5.
function loft(rings, seg = 48, { bust = 0, pleat = null } = {}) {
  const pos = [], uv = [], colors = [], idx = [];
  const n = rings.length;
  rings.forEach((r, j) => {
    const c = col(r.color || '#ffffff');
    for (let i = 0; i <= seg; i++) {
      const a = -Math.PI + (i / seg) * Math.PI * 2;
      let rx = r.rx, rz = r.rz;
      if (pleat) { const f = (i / seg) * pleat.n; const z = Math.abs((f - Math.floor(f)) - 0.5) * 2; const k = 1 - (r.pd || 0) * z; rx *= k; rz *= k; }
      let x = (r.cx || 0) + rx * Math.sin(a), y = r.y, z = (r.cz || 0) + rz * Math.cos(a);
      if (bust && z > 0) { const g = Math.exp(-Math.pow((Math.abs(x) - 0.074) / 0.046, 2)) * Math.exp(-Math.pow((y - 1.255) / 0.045, 2)); z += bust * g; y -= bust * 0.18 * g; }
      pos.push(x, y, z); uv.push(i / seg, r.v !== undefined ? r.v : j / (n - 1)); colors.push(c.r, c.g, c.b);
    }
  });
  for (let j = 0; j < n - 1; j++) for (let i = 0; i < seg; i++) {
    const a = j * (seg + 1) + i, b = a + 1, c = a + seg + 1, d = c + 1; idx.push(a, b, c, b, d, c);
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.setAttribute('uv', new THREE.Float32BufferAttribute(uv, 2));
  g.setAttribute('color', new THREE.Float32BufferAttribute(colors, 3)); g.setIndex(idx); g.computeVertexNormals(); return g;
}
// tubo ao longo de pontos com raios e cor por amostra
function tube(points, radii, { n = 60, seg = 18, colorFn = null, rz = 1 } = {}) {
  const curve = new THREE.CatmullRomCurve3(points.map((p) => new V3(...p)), false, 'centripetal');
  const pos = [], colors = [], uv = [], idx = [];
  const ref = new V3(0, 0, 1);
  for (let k = 0; k <= n; k++) {
    const t = k / n, p = curve.getPoint(t), T = curve.getTangent(t);
    const f = t * (radii.length - 1), i0 = Math.min(Math.floor(f), radii.length - 2), r = lerp(radii[i0], radii[i0 + 1], sstep(0, 1, f - i0));
    let N = new V3().crossVectors(T, ref); if (N.lengthSq() < 1e-4) N.set(1, 0, 0); N.normalize(); const B = new V3().crossVectors(T, N).normalize();
    const c = col(colorFn ? colorFn(p, t) : '#ffffff');
    for (let i = 0; i <= seg; i++) { const a = (i / seg) * Math.PI * 2; const q = p.clone().addScaledVector(N, Math.cos(a) * r).addScaledVector(B, Math.sin(a) * r * rz); pos.push(q.x, q.y, q.z); colors.push(c.r, c.g, c.b); uv.push(i / seg, t); }
  }
  for (let k = 0; k < n; k++) for (let i = 0; i < seg; i++) { const a = k * (seg + 1) + i, b = a + 1, c = a + seg + 1, d = c + 1; idx.push(a, b, c, b, d, c); }
  const g = new THREE.BufferGeometry();
  g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.setAttribute('color', new THREE.Float32BufferAttribute(colors, 3)); g.setAttribute('uv', new THREE.Float32BufferAttribute(uv, 2)); g.setIndex(idx);
  g.computeVertexNormals();
  // garante normais para fora
  const P = g.attributes.position, Nn = g.attributes.normal; const c0 = curve.getPoint(0.5); const m = Math.floor(n / 2) * (seg + 1);
  const out = new V3(P.getX(m) - c0.x, P.getY(m) - curve.getPoint(0.5).y, P.getZ(m) - c0.z); const nv = new V3(Nn.getX(m), Nn.getY(m), Nn.getZ(m));
  if (out.lengthSq() > 0 && nv.dot(out) < 0) { const ix = g.index.array; for (let i = 0; i < ix.length; i += 3) { const t = ix[i + 1]; ix[i + 1] = ix[i + 2]; ix[i + 2] = t; } g.computeVertexNormals(); }
  return g;
}
const V3 = THREE.Vector3;

// deformação cabeça: esfera unitária -> formato anime (queixo afinado)
function headDeform(v) {
  const t = Math.max(0, -v.y);
  v.x *= 1 - 0.2 * Math.pow(t, 1.6); v.z *= 1 - 0.06 * t; v.y *= 1 + 0.02 * t; return v;
}
const HEAD = { c: new V3(0, 1.565, 0.005), r: new V3(0.108, 0.104, 0.100) };
function headSurface(theta, phi, s = 1) { // theta polar (0 topo), phi azimute (0 frente +Z)
  const v = new V3(Math.sin(theta) * Math.sin(phi), Math.cos(theta), Math.sin(theta) * Math.cos(phi)); headDeform(v);
  return new V3(HEAD.c.x + v.x * HEAD.r.x * s, HEAD.c.y + v.y * HEAD.r.y * s, HEAD.c.z + v.z * HEAD.r.z * s);
}

/* ------------------------------------------------------------------ texturas */
function canvasTex(w, h, draw) { const c = document.createElement('canvas'); c.width = w; c.height = h; const ctx = c.getContext('2d'); draw(ctx, w, h); const t = new THREE.CanvasTexture(c); t.colorSpace = THREE.SRGBColorSpace; t.anisotropy = 8; return t; }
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
function skirtTexture() { // v: 0 bainha .. 1 cós, faixa y .79..1.06
  return canvasTex(2048, 256, (ctx, w, h) => {
    ctx.fillStyle = PALETTE.black; ctx.fillRect(0, 0, w, h);
    const band = (y0, y1) => { ctx.fillStyle = PALETTE.orange; ctx.fillRect(0, h - y1 * h, w, (y1 - y0) * h); };
    band(0.00, 0.045); band(0.085, 0.125);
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
    ctx.strokeStyle = '#3A1608'; ctx.lineCap = 'round'; ctx.lineWidth = 20 + Math.max(0, bA) * 8;
    ctx.beginPath(); ctx.moveTo(inner, by + dy); ctx.quadraticCurveTo(lerp(inner, outer, 0.5), by - P.browCurve * 28, outer, by - dy * 0.7 + 8); ctx.stroke();
    // lágrima
    if (P.tear > 0.1) {
      ctx.fillStyle = `rgba(140,210,255,${0.85 * P.tear})`; const tx = cx + side * 40, ty = cy + 96;
      ctx.beginPath(); ctx.moveTo(tx, ty); ctx.bezierCurveTo(tx + 26, ty + 80, tx + 20, ty + 150, tx, ty + 190); ctx.bezierCurveTo(tx - 26, ty + 150, tx - 22, ty + 80, tx, ty); ctx.fill();
      ctx.fillStyle = 'rgba(255,255,255,0.8)'; ctx.beginPath(); ctx.arc(tx - 6, ty + 120, 6, 0, 7); ctx.fill();
    }
  }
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

/* ------------------------------------------------------------------ cabelo */
const BACK = [[1.70, 0, 0, 0], [1.665, .068, .062, 0], [1.62, .112, .104, 0], [1.565, .124, .116, 0], [1.50, .14, .124, -.015], [1.44, .175, .135, -.06], [1.36, .215, .14, -.095], [1.25, .255, .14, -.10], [1.10, .285, .145, -.095], [.95, .295, .155, -.085], [.85, .29, .155, -.08]];
function backShell(y) { for (let i = 0; i < BACK.length - 1; i++) { const a = BACK[i], b = BACK[i + 1]; if (y <= a[0] && y >= b[0]) { const t = (a[0] - y) / (a[0] - b[0]); return [lerp(a[1], b[1], t), lerp(a[2], b[2], t), lerp(a[3], b[3], t)]; } } return y > 1.7 ? [0, 0, 0] : [BACK.at(-1)[1], BACK.at(-1)[2], BACK.at(-1)[3]]; }

export function buildStrands(rng) {
  const S = [], K = 28;
  const prof = (r0, tt) => r0 * (0.55 + 0.45 * sstep(0, 0.2, tt)) * (1 - 0.92 * Math.pow(tt, 2.6));
  const add = (o) => {
    const pts = [], norms = [], rA = [], rB = []; const side = Math.sign(Math.sin(o.phi0)) || 1;
    for (let k = 0; k < K; k++) {
      const tt = k / (K - 1); const y = o.yRoot - o.L * Math.pow(tt, 0.92);
      const lat = o.lat * Math.sin(Math.PI * 2 * o.freq * tt + o.ph) * Math.pow(tt, 0.7);
      const out = o.rad * Math.sin(Math.PI * 2 * o.freq * tt + o.ph + 1.4) * Math.pow(tt, 0.8) + o.layer + (o.flare || 0) * Math.pow(tt, 3);
      let x, z, nx, nz;
      if (o.cls === 'B') {
        const [rx, rz, zc] = backShell(y); const ph = o.phi0 + lat / Math.max(rx, 0.1); nx = Math.sin(ph); nz = Math.cos(ph);
        x = rx * nx + nx * out; z = rz * nz + zc + nz * out;
      } else if (o.cls === 'F') {
        const [rx, rz, zc] = backShell(Math.max(y, 1.5)); const hx = rx * Math.sin(o.phi0), hz = rz * Math.cos(o.phi0) + zc;
        const w = sstep(1.50, 1.36, y); const fx = clamp(0.115 + (1.5 - y) * 0.5, 0.115, 0.245), fz = clamp(0.075 + (1.5 - y) * 0.5, 0.075, 0.17);
        nx = side * 0.75; nz = 0.65; x = lerp(hx, side * fx, w) + side * lat * 0.5 + nx * out; z = lerp(hz, fz, w) + lat * 0.3 + nz * out;
      } else {
        const ph = o.phi0 + lat / 0.1; const rr = 1.09; const th = Math.acos(clamp((y - HEAD.c.y) / (HEAD.r.y * rr), -1, 1));
        const q = headSurface(th, ph, rr); nx = Math.sin(ph); nz = Math.cos(ph); x = q.x + nx * out; z = q.z + nz * out;
      }
      pts.push(new V3(x, y, z)); norms.push(new V3(nx, 0.12, nz).normalize()); const r = prof(o.r0, tt); rA.push(r * 1.15); rB.push(r * 0.6);
    }
    S.push({ cls: o.cls, pts, norms, rA, rB, colorIdx: o.colorIdx });
  };
  const nB = 10, span = Math.PI - 1.2, step = span / (nB - 1);
  const layers = [{ out: 0.0, ph: 0, y0: 1.60 }, { out: 0.024, ph: 1 / 3, y0: 1.54 }, { out: -0.02, ph: 2 / 3, y0: 1.54 }];
  layers.forEach((ly, li) => { for (const side of [-1, 1]) for (let i = 0; i < nB; i++) {
    const phi0 = side * (1.2 + step * (i + ly.ph)); if (Math.abs(phi0) > Math.PI - 0.02) continue;
    const end = 0.97 + 0.07 * Math.sin(i * 1.3 + li * 2 + (side > 0 ? 1.7 : 0)) + 0.025 * i / nB;
    add({ cls: 'B', phi0, yRoot: ly.y0 + 0.01 * Math.sin(i * 2.1), L: ly.y0 - end, r0: 0.047 + 0.005 * Math.sin(i * 1.9), lat: 0.038 + 0.01 * Math.sin(i), rad: 0.024, ph: phi0 * 0.35 + li * 0.9, freq: 1.55 + 0.1 * Math.sin(i * 0.7), layer: ly.out, flare: 0.02, colorIdx: (i + li + (i % 4 === 2 ? 1 : 0) + (side > 0 ? 1 : 0)) % 2 });
  } });
  for (const side of [-1, 1]) for (let i = 0; i < 4; i++) {
    const yRoot = 1.62 - 0.012 * i; add({ cls: 'F', phi0: side * (1.3 + 0.075 * i), yRoot, L: yRoot - (1.04 + 0.07 * Math.sin(i * 1.7 + (side > 0 ? 1 : 0))), r0: 0.036 - 0.003 * i, lat: 0.03, rad: 0.02, ph: i * 0.9 + (side > 0 ? 2 : 0), freq: 1.5, layer: i * 0.004, flare: 0.015, colorIdx: (i + (side > 0 ? 1 : 0)) % 2 });
  }
  for (let i = 0; i < 11; i++) { const f = i / 10, c = Math.abs(f - 0.5) * 2; // franja: centro curto, laterais longas
    add({ cls: 'N', phi0: (f - 0.5) * 1.7, yRoot: 1.672, L: 0.05 + 0.075 * c * c + 0.006 * (i % 2), r0: 0.027, lat: (f - 0.5) * 0.04, rad: 0.006, ph: i * 0.8, freq: 0.8, layer: (i % 3) * 0.004, flare: 0.012 * c, colorIdx: (i + (i % 4 === 1 ? 1 : 0)) % 2 }); }
  return S;
}

/* ------------------------------------------------------------------ montagem */
export function createAvatar({ canvas, alpha = true, antialias = true, pixelRatio = 1 } = {}) {
  const renderer = new THREE.WebGLRenderer({ canvas, alpha, antialias, preserveDrawingBuffer: true });
  renderer.setPixelRatio(pixelRatio); renderer.setClearColor(0x000000, 0);
  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(24, 1, 0.05, 50);
  scene.add(new THREE.HemisphereLight(0xfff0e6, 0x5a2a18, 1.5));
  const key = new THREE.DirectionalLight(0xffffff, 2.3); key.position.set(1.4, 2.4, 2.6); scene.add(key);
  const fill = new THREE.DirectionalLight(0xffc8a8, 0.9); fill.position.set(-2, 1.2, 1.5); scene.add(fill);
  const rim = new THREE.DirectionalLight(0xff7a30, 1.6); rim.position.set(-1.2, 2, -2.5); scene.add(rim);

  const root = new THREE.Group(); scene.add(root);
  const mSkin = toon({ color: PALETTE.skin }), mBlack = toon({ color: PALETTE.black }), mOrange = toon({ color: PALETTE.orange }), mVC = toon({ vertexColors: true });
  const skinStep = (g, c) => { const arr = g.attributes.color; const k = col(c); for (let i = 0; i < arr.count; i++) arr.setXYZ(i, k.r, k.g, k.b); arr.needsUpdate = true; return g; };

  // pelve + tronco (grupos próprios para balanço)
  const pelvis = new THREE.Group(); root.add(pelvis);
  const torso = new THREE.Group(); torso.position.set(0, 1.07, 0); root.add(torso); // pivô na cintura
  const tOff = new THREE.Group(); tOff.position.set(0, -1.07, 0); torso.add(tOff);
  const gPelvis = skinStep(loft([{ y: .84, rx: .165, rz: .115 }, { y: .92, rx: .215, rz: .142, cz: -.014 }, { y: .98, rx: .196, rz: .128, cz: -.008 }, { y: 1.04, rx: .136, rz: .095 }], 48), PALETTE.skin);
  pelvis.add(withOutline(new THREE.Mesh(gPelvis, mVC), 0.002));
  const gTorso = loft([{ y: 1.04, rx: .136, rz: .095 }, { y: 1.10, rx: .113, rz: .084 }, { y: 1.16, rx: .132, rz: .092 }, { y: 1.22, rx: .158, rz: .105 }, { y: 1.28, rx: .168, rz: .11 }, { y: 1.33, rx: .176, rz: .10, cz: -.005 }, { y: 1.37, rx: .18, rz: .085, cz: -.01 }, { y: 1.40, rx: .125, rz: .07, cz: -.01 }, { y: 1.43, rx: .052, rz: .052 }, { y: 1.49, rx: .046, rz: .046 }].map((r) => ({ ...r, color: PALETTE.skin })), 48, { bust: .055 });
  tOff.add(withOutline(new THREE.Mesh(gTorso, mVC), 0.002));
  const topTex = topTexture();
  const gTop = loft([{ y: 1.125, rx: .134, rz: .097 }, { y: 1.18, rx: .146, rz: .104 }, { y: 1.24, rx: .169, rz: .117 }, { y: 1.30, rx: .177, rz: .119 }, { y: 1.34, rx: .183, rz: .11, cz: -.005 }, { y: 1.37, rx: .139, rz: .092, cz: -.01 }, { y: 1.405, rx: .08, rz: .074, cz: -.008 }, { y: 1.44, rx: .062, rz: .062 }].map((r, j, a) => ({ ...r, v: (r.y - 1.125) / (1.44 - 1.125) })), 64, { bust: .07 });
  tOff.add(withOutline(new THREE.Mesh(gTop, toon({ map: topTex, side: THREE.DoubleSide })), 0.0022));
  // cinto
  const belt = new THREE.Mesh(loft([{ y: 1.036, rx: .141, rz: .101 }, { y: 1.084, rx: .141, rz: .101 }].map((r) => ({ ...r, color: PALETTE.black })), 48), toon({ vertexColors: true, side: THREE.DoubleSide })); tOff.add(withOutline(belt, 0.0015));
  const buckleO = new THREE.Mesh(new THREE.BoxGeometry(.052, .05, .01), mOrange); buckleO.position.set(0, 1.06, .104); tOff.add(buckleO);
  const buckleI = new THREE.Mesh(new THREE.BoxGeometry(.03, .028, .012), mBlack); buckleI.position.set(0, 1.06, .106); tOff.add(buckleI);

  // saia plissada dinâmica
  const skirtRingsDef = [[.79, .272, .212, 0.05], [.80, .270, .21, .05], [.83, .246, .198, .048], [.88, .232, .188, .042], [.95, .255, .2, .03], [1.01, .212, .162, .012], [1.06, .146, .108, 0]];
  const skirtGeo = loft(skirtRingsDef.map(([y, rx, rz, pd]) => ({ y, rx, rz, cz: -.006, pd, v: (y - .79) / (1.06 - .79) })), 96, { pleat: { n: 32 } });
  const skirtRest = Float32Array.from(skirtGeo.attributes.position.array); const SN = skirtGeo.attributes.position.count;
  const skirt = new THREE.Mesh(skirtGeo, toon({ map: skirtTexture(), side: THREE.DoubleSide })); skirt.frustumCulled = false; root.add(withOutline(skirt, 0.0016));
  const skirtOff = new Float32Array(SN * 3), skirtVel = new Float32Array(SN * 3);

  // pernas / meias / tênis
  const legYs = [.98, .90, .82, .74, .64, .54, .46, .37, .27, .17, .09, .06];
  const legR = [.104, .108, .106, .100, .090, .075, .066, .064, .051, .041, .037, .036];
  const legX = (y) => lerp(.07, .092, sstep(.05, 1.0, y)); const legZ = (y) => .012 * Math.sin(Math.PI * clamp((y - .1) / .8, 0, 1)) - .004 * sstep(.5, .3, y) * 0;
  const mkLeg = (s) => {
    const pts = legYs.map((y) => [s * legX(y), y, legZ(y)]);
    const skinG = tube(pts, legR.map((r) => r - .003), { n: 70, seg: 20, colorFn: () => PALETTE.skin });
    const g = new THREE.Group(); g.add(withOutline(new THREE.Mesh(skinG, mVC), 0.0018));
    const sockIdx = legYs.findIndex((y) => y <= .76);
    const sy = [.76, ...legYs.slice(sockIdx)]; const sp = sy.map((y) => [s * legX(y), y, legZ(y)]); const sr = sy.map((y) => { const i = legYs.findIndex((v) => v <= y); const i0 = Math.max(0, i - 1); const t = (legYs[i0] - y) / (legYs[i0] - legYs[Math.max(i, 1)] || 1); return lerp(legR[i0], legR[Math.max(i, 1)], clamp(t, 0, 1)) + .004; });
    const stripes = [[.76, .752, 0], [.752, .738, 1], [.738, .730, 0], [.730, .718, 1]];
    const sockG = tube(sp, sr, { n: 150, seg: 20, colorFn: (p) => { for (const [a, b, o] of stripes) if (p.y <= a && p.y > b) return o ? PALETTE.orange : PALETTE.black; return PALETTE.black; } });
    const sock = new THREE.Mesh(sockG, toon({ vertexColors: true })); g.add(withOutline(sock, 0.0018));
    const star = new THREE.Mesh(new THREE.PlaneGeometry(.05, .05), new THREE.MeshBasicMaterial({ map: starTex(PALETTE.orange), transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -2 }));
    star.position.set(s * (legX(.6) - .012), .6, legZ(.6) + .1); star.rotation.y = -s * .12; g.add(star);
    // tênis
    const shoe = new THREE.Group(); shoe.position.set(s * legX(.06), 0, legZ(.06));
    const sole = new THREE.Mesh(new THREE.CapsuleGeometry(.05, .15, 8, 20), toon({ color: PALETTE.sole })); sole.rotation.x = Math.PI / 2; sole.scale.set(1.0, 1, .42); sole.position.set(0, .02, .05); shoe.add(withOutline(sole, .0016));
    const up = new THREE.Mesh(new THREE.SphereGeometry(1, 24, 18), mBlack); up.scale.set(.05, .045, .115); up.position.set(0, .06, .055); shoe.add(withOutline(up, .0018));
    const cap = new THREE.Mesh(new THREE.SphereGeometry(1, 20, 14, 0, Math.PI * 2, 0, Math.PI * .62), mOrange); cap.scale.set(.049, .04, .06); cap.position.set(0, .05, .105); shoe.add(withOutline(cap, .0016));
    const collar = new THREE.Mesh(new THREE.CylinderGeometry(.049, .054, .075, 24, 1, true), toon({ color: PALETTE.black, side: THREE.DoubleSide })); collar.position.set(0, .105, -.004); shoe.add(withOutline(collar, .0016));
    const rimO = new THREE.Mesh(new THREE.CylinderGeometry(.0505, .0495, .018, 24, 1, true), toon({ color: PALETTE.orange, side: THREE.DoubleSide })); rimO.position.set(0, .146, -.004); shoe.add(rimO);
    const tongue = new THREE.Mesh(new THREE.BoxGeometry(.05, .07, .012), mOrange); tongue.position.set(0, .12, .048); tongue.rotation.x = -.35; shoe.add(tongue);
    for (let i = 0; i < 3; i++) { const l = new THREE.Mesh(new THREE.CylinderGeometry(.0028, .0028, .056, 6), mOrange); l.rotation.z = Math.PI / 2; l.position.set(0, .088 + i * .02, .074 - i * .006); shoe.add(l); }
    const ss = new THREE.Mesh(new THREE.PlaneGeometry(.032, .032), new THREE.MeshBasicMaterial({ map: starTex('#1D1210'), transparent: true })); ss.position.set(s * .0508, .075, .07); ss.rotation.y = s * Math.PI / 2; shoe.add(ss);
    g.add(shoe); return g;
  };
  root.add(mkLeg(-1), mkLeg(1));

  // braços
  const mkArm = (s) => {
    const pts = [[s * .185, 1.345, -.004], [s * .212, 1.24, -.012], [s * .228, 1.13, .0], [s * .236, 1.03, .02], [s * .24, .945, .03]];
    const g = new THREE.Group(); const arm = new THREE.Mesh(tube(pts, [.048, .042, .036, .031, .026], { n: 50, seg: 16, colorFn: () => PALETTE.skin }), mVC); g.add(withOutline(arm, .0016));
    const sh = new THREE.Mesh(new THREE.SphereGeometry(.046, 20, 14), mSkin); sh.position.set(s * .186, 1.34, -.004); g.add(sh);
    const hand = new THREE.Group(); hand.position.set(s * .243, .905, .036); hand.rotation.set(.15, 0, s * .06);
    const palm = new THREE.Mesh(new THREE.SphereGeometry(.026, 16, 12), mSkin); palm.scale.set(.85, 1.1, .5); hand.add(withOutline(palm, .0012));
    [[-.017, .062, -.05], [-.006, .069, -.02], [.006, .066, .01], [.017, .056, .04]].forEach(([x, l, r]) => { const f = new THREE.Mesh(new THREE.CapsuleGeometry(.0072, l, 4, 8), mSkin); f.position.set(x * s, -.04 - l * .38, .004); f.rotation.set(0, 0, r * s); hand.add(f); });
    const th = new THREE.Mesh(new THREE.CapsuleGeometry(.0078, .04, 4, 8), mSkin); th.position.set(-s * .026, -.016, .012); th.rotation.set(0, 0, s * .6); hand.add(th);
    g.add(hand); return g;
  };
  tOff.add(mkArm(-1), mkArm(1));

  // cabeça
  const headG = new THREE.Group(); headG.position.set(0, 1.472, 0); headG.scale.setScalar(1.12); tOff.add(headG); const headOff = new THREE.Group(); headOff.position.set(0, -1.46, 0); headG.add(headOff);
  const hg = new THREE.SphereGeometry(1, 56, 40); { const p = hg.attributes.position; const v = new V3(); for (let i = 0; i < p.count; i++) { v.fromBufferAttribute(p, i); headDeform(v); p.setXYZ(i, v.x, v.y, v.z); } hg.computeVertexNormals(); }
  const head = new THREE.Mesh(hg, toon({ color: PALETTE.skin })); head.position.copy(HEAD.c); head.scale.copy(HEAD.r); headOff.add(withOutline(head, 0.02)); // outline em espaço unitário
  head.userData.outline.material.uniforms.t.value = 0.02;
  // orelhas
  for (const s of [-1, 1]) { const e = new THREE.Mesh(new THREE.SphereGeometry(1, 12, 10), mSkin); e.scale.set(.012, .026, .018); e.position.set(s * .098, 1.555, .002); headOff.add(e); }
  // face
  const fg = new THREE.SphereGeometry(1, 64, 48, Math.PI / 2 - 1.15, 2.3, 0.3 * Math.PI, 0.62 * Math.PI); { const p = fg.attributes.position; const v = new V3(); for (let i = 0; i < p.count; i++) { v.fromBufferAttribute(p, i); headDeform(v); p.setXYZ(i, v.x, v.y, v.z); } fg.computeVertexNormals(); }
  const faceCanvas = document.createElement('canvas'); faceCanvas.width = faceCanvas.height = 1024; const fctx = faceCanvas.getContext('2d');
  const faceTex = new THREE.CanvasTexture(faceCanvas); faceTex.colorSpace = THREE.SRGBColorSpace; faceTex.anisotropy = 8;
  const face = new THREE.Mesh(fg, new THREE.MeshBasicMaterial({ map: faceTex, transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -4, polygonOffsetUnits: -4 }));
  face.position.copy(HEAD.c); face.scale.copy(HEAD.r).multiplyScalar(1.006); headOff.add(face);
  // presilha asterisco (laranja)
  { const n = headSurface(0.42 * Math.PI, 0.78, 1.0); const grp = new THREE.Group(); grp.position.copy(n); grp.position.x += .004; grp.position.y += .003;
    const dir = n.clone().sub(HEAD.c).normalize(); grp.lookAt(n.clone().add(dir)); const cl = new THREE.Mesh(new THREE.PlaneGeometry(.062, .062), new THREE.MeshBasicMaterial({ map: starTex(PALETTE.orange), transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -6 })); cl.position.z = .0125; grp.add(cl);
    const base = new THREE.Mesh(new THREE.CircleGeometry(.021, 16), toon({ color: PALETTE.orangeShade })); base.position.z = .011; grp.add(base); headOff.add(grp); }

  // cabelo — capa
  const capG = new THREE.SphereGeometry(1, 64, 48); { const p = capG.attributes.position, idx = capG.index.array, keep = [], v = new V3(), cols = new Float32Array(p.count * 3); const c0 = col(PALETTE.black), c1 = col(PALETTE.orange);
    for (let i = 0; i < p.count; i++) { v.fromBufferAttribute(p, i); const raw = v.clone(); headDeform(v); p.setXYZ(i, v.x * 1.07, v.y * 1.065, v.z * 1.07 - 0.0); const ph = Math.atan2(raw.x, raw.z); const k = (Math.floor(ph * 9 / Math.PI + Math.sin(raw.y * 5) * .6) & 1) ? c1 : c0; cols[i * 3] = k.r; cols[i * 3 + 1] = k.g; cols[i * 3 + 2] = k.b; }
    for (let i = 0; i < idx.length; i += 3) { const a = idx[i], b = idx[i + 1], c = idx[i + 2]; let ny = 0, nz = 0; for (const q of [a, b, c]) { ny += p.getY(q) / 3; nz += p.getZ(q) / 3; } const front = nz > 0.0 && ny < 0.68 * 1.065 * 1; const nape = ny < -0.35; if (front || nape) continue; keep.push(a, b, c); }
    capG.setIndex(keep); capG.setAttribute('color', new THREE.BufferAttribute(cols, 3)); capG.computeVertexNormals(); }
  const cap = new THREE.Mesh(capG, toon({ vertexColors: true, side: THREE.DoubleSide })); cap.position.copy(HEAD.c); cap.scale.copy(HEAD.r); headOff.add(cap);

  // cabelo — mechas físicas em tubos achatados (mundo)
  const strands = buildStrands(mulberry(11)); const K = strands[0].pts.length; const SEG = 10;
  const COS = Array.from({ length: SEG + 1 }, (_, q) => Math.cos(q / SEG * Math.PI * 2)), SIN = Array.from({ length: SEG + 1 }, (_, q) => Math.sin(q / SEG * Math.PI * 2));
  const hairPos = [], hairCol = [], hairIdx = []; let vcount = 0; const cO = col(PALETTE.orange), cOh = col(PALETTE.orangeHi), cOs = col(PALETTE.orangeShade), cB = col(PALETTE.black), cBh = col(PALETTE.blackHi);
  for (const s of strands) {
    s.base = vcount; s.rest = s.pts.map((p) => p.clone()); s.off = s.pts.map(() => new V3()); s.vel = s.pts.map(() => new V3());
    for (let k = 0; k < K; k++) { const tt = k / (K - 1); const hi = Math.exp(-Math.pow((tt - 0.28) / 0.1, 2)) * 0.6; const base = s.colorIdx ? cB : cO, hc = s.colorIdx ? cBh : cOh;
      const c = base.clone().lerp(hc, hi).lerp(s.colorIdx ? cB : cOs, tt > .7 ? (tt - .7) * 0.9 : 0); for (let q = 0; q <= SEG; q++) { hairPos.push(0, 0, 0); hairCol.push(c.r, c.g, c.b); } vcount += SEG + 1; }
    for (let k = 0; k < K - 1; k++) for (let q = 0; q < SEG; q++) { const a = s.base + k * (SEG + 1) + q, b = a + 1, c = a + SEG + 1, d = c + 1; hairIdx.push(a, c, b, b, c, d); }
  }
  const hairGeo = new THREE.BufferGeometry(); hairGeo.setAttribute('position', new THREE.Float32BufferAttribute(hairPos, 3)); hairGeo.setAttribute('color', new THREE.Float32BufferAttribute(hairCol, 3)); hairGeo.setIndex(hairIdx);
  hairGeo.setAttribute('normal', new THREE.Float32BufferAttribute(new Float32Array(hairPos.length), 3));
  const hair = new THREE.Mesh(hairGeo, toon({ vertexColors: true })); hair.frustumCulled = false; root.add(withOutline(hair, 0.0016));

  /* ---------------- estado / animação ---------------- */
  const state = { cur: { ...FACE_DEFAULT, ...EXPRESSIONS.neutro }, tgt: { ...FACE_DEFAULT, ...EXPRESSIONS.neutro }, viseme: null, visW: 0, time: 0, autoBlink: true, blinkT: 3, idle: true, speak: 0 };
  const _T = new V3(), _n = new V3(), _sd = new V3(), _nn = new V3(); const qH = new THREE.Quaternion(), qT = new THREE.Quaternion(), _p = new V3(), _s = new V3(); const mTorso = new THREE.Matrix4(), mHead = new THREE.Matrix4(), mPelvis = new THREE.Matrix4();
  const tmp = new V3(), tmp2 = new V3(), q = new THREE.Quaternion(), e = new THREE.Euler();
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
    const t = state.time, c = state.cur;
    const sway = state.idle ? Math.sin(t * 1.1) : 0, sway2 = state.idle ? Math.sin(t * 0.7 + 1) : 0, br = state.idle ? Math.sin(t * 1.9) : 0;
    pelvis.position.x = sway * .006; pelvis.rotation.y = sway2 * .03; pelvis.rotation.z = sway * .012;
    torso.rotation.set(br * .006 + 0.0, sway2 * -.03 + c.yaw * 0.25, -sway * .012 + c.tilt * 0.25); torso.scale.set(1, 1 + br * .003, 1 + br * .004);
    headG.rotation.set(Math.sin(t * .9) * .015 * (state.idle ? 1 : 0), c.yaw * 0.9 + sway2 * .03, c.tilt + Math.sin(t * .8) * .01 * (state.idle ? 1 : 0));
    root.updateMatrixWorld(true);
  }

  const stiffTip = 70, damp = 8;
  function stepPhysics(dt) {
    dt = Math.min(dt, 1 / 30);
    // matrizes de referência
    mTorso.copy(tOff.matrixWorld).multiply(new THREE.Matrix4()); // tOff.matrixWorld = torso*offset(-1.07)
    mHead.copy(headOff.matrixWorld); mPelvis.copy(pelvis.matrixWorld);
    // o hair rest está em coordenadas "de modelo" (pose neutra): tOff/headOff têm offset embutido
        const wind = state.idle ? Math.sin(state.time * 0.9) * 0.12 : 0;
    const posA = hairGeo.attributes.position; const P = posA.array; const NA = hairGeo.attributes.normal; const NN = NA.array;
    for (const s of strands) {
      for (let k = 0; k < K; k++) {
        const r = s.rest[k]; const wH = k < 2 ? 1 : sstep(1.40, 1.49, r.y); // acima do pescoço acompanha cabeça
        tmp.copy(r).applyMatrix4(mHead); tmp2.copy(r).applyMatrix4(mTorso); tmp.lerp(tmp2, 1 - wH); // alvo no mundo
        if (k === 0) { s.off[0].set(0, 0, 0); s.pts[0].copy(tmp); s.vel[0].set(0, 0, 0); continue; }
        const tt = k / (K - 1), kk = lerp(stiffTip, 14, tt) * (s.cls === 'N' ? 5 : 1), prevOff = s.off[k - 1];
        // posição atual = alvo + off; spring puxa off -> 0 ; acoplamento com o anterior
        const off = s.off[k], vel = s.vel[k];
        const tgtPrev = s.pts[k]; // posição anterior (guardada como mundo)
        // movimento do alvo (inércia): off acumula -delta do alvo
        const dTgt = tmp.clone().sub(s.lastTgt?.[k] || tmp); (s.lastTgt ||= [])[k] = tmp.clone();
        off.addScaledVector(dTgt, -1);
        const acc = off.clone().multiplyScalar(-kk).addScaledVector(vel, -damp).addScaledVector(prevOff.clone().sub(off), 12);
        acc.y -= 1.2 * tt; acc.x += wind * tt * 2;
        vel.addScaledVector(acc, dt); off.addScaledVector(vel, dt);
        off.clampLength(0, 0.22 * tt + 0.01);
        s.pts[k].copy(tmp).add(off);
      }
      // tubo achatado
      for (let k = 0; k < K; k++) {
        const pa = s.pts[Math.max(0, k - 1)], pb = s.pts[Math.min(K - 1, k + 1)]; _T.copy(pb).sub(pa).normalize();
        _n.copy(s.norms[k]).transformDirection(k < 2 || s.rest[k].y > 1.5 ? mHead : mTorso);
        _sd.crossVectors(_T, _n); if (_sd.lengthSq() < 1e-6) _sd.set(1, 0, 0); _sd.normalize(); _nn.crossVectors(_sd, _T).normalize();
        const p = s.pts[k], ra = s.rA[k], rb = s.rB[k];
        for (let q = 0; q <= SEG; q++) {
          const c = COS[q], sn = SIN[q], i = (s.base + k * (SEG + 1) + q) * 3;
          P[i] = p.x + ra * c * _sd.x + rb * sn * _nn.x; P[i + 1] = p.y + ra * c * _sd.y + rb * sn * _nn.y; P[i + 2] = p.z + ra * c * _sd.z + rb * sn * _nn.z;
          const nx = c * rb * _sd.x + sn * ra * _nn.x, ny = c * rb * _sd.y + sn * ra * _nn.y, nz = c * rb * _sd.z + sn * ra * _nn.z, m = 1 / Math.hypot(nx, ny, nz);
          NN[i] = nx * m; NN[i + 1] = ny * m; NN[i + 2] = nz * m;
        }
      }
    }
    posA.needsUpdate = true; NA.needsUpdate = true;
    // saia
    const sp = skirtGeo.attributes.position; const sa = sp.array; mPelvis.copy(pelvis.matrixWorld);
    for (let i = 0; i < SN; i++) {
      const rx = skirtRest[i * 3], ry = skirtRest[i * 3 + 1], rz = skirtRest[i * 3 + 2]; const wgt = 1 - sstep(.8, 1.0, ry);
      tmp.set(rx, ry, rz).applyMatrix4(mPelvis);
      const o = i * 3; const px = tmp.x + skirtOff[o], py = tmp.y + skirtOff[o + 1], pz = tmp.z + skirtOff[o + 2];
      const last = (skirtLast ||= new Float32Array(SN * 3)); if (!skirtInit) { last[o] = tmp.x; last[o + 1] = tmp.y; last[o + 2] = tmp.z; }
      skirtOff[o] -= (tmp.x - last[o]); skirtOff[o + 1] -= (tmp.y - last[o + 1]); skirtOff[o + 2] -= (tmp.z - last[o + 2]); last[o] = tmp.x; last[o + 1] = tmp.y; last[o + 2] = tmp.z;
      for (let a = 0; a < 3; a++) { const f = -(60 - 40 * wgt) * skirtOff[o + a] - 6.5 * skirtVel[o + a]; skirtVel[o + a] += f * dt; skirtOff[o + a] += skirtVel[o + a] * dt; }
      skirtOff[o + 1] = Math.min(skirtOff[o + 1], 0.01);
      const lim = 0.05 * wgt; const m = Math.hypot(skirtOff[o], skirtOff[o + 1], skirtOff[o + 2]); if (m > lim) { const k2 = lim / m; skirtOff[o] *= k2; skirtOff[o + 1] *= k2; skirtOff[o + 2] *= k2; }
      sa[o] = tmp.x + skirtOff[o] * wgt; sa[o + 1] = tmp.y + skirtOff[o + 1] * wgt; sa[o + 2] = tmp.z + skirtOff[o + 2] * wgt;
    }
    skirtInit = true; sp.needsUpdate = true; skirtGeo.computeVertexNormals();
  }
  let skirtLast = null, skirtInit = false;

  function step(dt = 1 / 60) { state.time += dt; stepFace(dt); applyPose(); stepPhysics(dt); redrawFace(); }
  function advance(n = 1, dt = 1 / 60) { for (let i = 0; i < n; i++) step(dt); }

  const VIEWS = {
    front: { t: [0, .86, 0], d: 4.7, az: 0, el: 0.02, fov: 24 }, back: { t: [0, .86, 0], d: 4.7, az: Math.PI, el: 0.02, fov: 24 },
    side: { t: [0, .86, 0], d: 4.7, az: Math.PI / 2, el: 0.02, fov: 24 }, threeq: { t: [0, .86, 0], d: 4.7, az: .62, el: .06, fov: 24 },
    bust: { t: [0, 1.32, 0], d: 2.2, az: 0, el: .02, fov: 24 }, face: { t: [0, 1.555, .05], d: 1.08, az: 0, el: .0, fov: 22 }, face34: { t: [0, 1.555, .05], d: 1.08, az: .5, el: .03, fov: 22 },
    legs: { t: [0, .38, 0], d: 2.4, az: .4, el: .02, fov: 24 },
  };
  function setView(name, o = {}) { const v = { ...(VIEWS[name] || VIEWS.front), ...o }; camera.fov = v.fov; camera.updateProjectionMatrix(); const t = new V3(...v.t); camera.position.set(t.x + Math.sin(v.az) * v.d * Math.cos(v.el), t.y + Math.sin(v.el) * v.d, t.z + Math.cos(v.az) * v.d * Math.cos(v.el)); camera.lookAt(t); }
  function resize(w, h) { renderer.setSize(w, h, false); camera.aspect = w / h; camera.updateProjectionMatrix(); }
  function render() { renderer.render(scene, camera); }
  setView('front'); applyPose(); redrawFace();

  return { THREE, scene, camera, renderer, root, state, setExpression, setViseme, setView, resize, render, step, advance, expressions: Object.keys(EXPRESSIONS), visemes: Object.keys(VISEMES), VIEWS,
    strands, setAutoBlink: (b) => { state.autoBlink = b; }, setIdle: (b) => { state.idle = b; }, getFace: effectiveFace };
}
