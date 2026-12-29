//! Desenha o mundo: guarda as malhas na memória da GPU, refaz as que mudaram e manda só o que a câmera vê.
use crate::{bichos::Tipo, cena::CANTOS, corpo::{self, Pose}, gpu::{self, FUNDO_SOME, MISTURA, Quadro, RECORTE, Z, Z_GRAVA}, gui::{T_BLOCOS, Vert, cor}, itens::{NADA, Pilha}, jogo::{Jogo, textura_racha}, malha::{Perto, Saida}, mat4::{Mat4, Visao, aplica, escala, gira, move_por, olhar, perspectiva, vezes, direcao}, menu::T_BICHOS, modelo::{self, Mascara}, mundo::BlockPos, reserva::Reserva, tex};
use alloc::{collections::BTreeMap, vec::Vec};
#[derive(Clone, Copy, Default)]
struct Pedaco { p: u32, n: u32 }
#[derive(Clone, Copy, Default)]
struct Pedacos { solido: Pedaco, recorte: Pedaco, miolo: Pedaco, agua: Pedaco }
impl Pedacos { fn todos(self) -> [Pedaco; 4] { [self.solido, self.recorte, self.miolo, self.agua] } }
pub struct Cenario { base: *mut u8, pub reserva: Reserva, malhas: BTreeMap<(i32, i32), [Pedacos; 16]>, perto: Perto, saida: Saida, soltos: Vec<Vert>, pub refeitas: u32, pub vistas: u32, pub cheio: bool, nuvens: Vec<u8>, mascara: Mascara, troca: (Pilha, f32), corpos: Vec<Vert>, claros: Vec<Vert> }
/// Até onde se desenha o miolo das copas, em blocos.
const MIOLO: f32 = 56.0;
/// Brilho padrão do Java recente (0 escuro, 1 claro).
const BRILHO: f32 = 0.5;
/// Memória das malhas: pede a maior e, se o console não tiver, fica com a menor.
const TAM: [u32; 3] = [96 << 20, 72 << 20, 48 << 20];
impl Cenario {
    pub fn novo(nuvens: Vec<u8>, mascara: Mascara) -> Option<Self> { let (tam, base) = TAM.into_iter().map(|t| (t, gpu::memoria(t))).find(|m| !m.1.is_null())?; Some(Self { base, reserva: Reserva::nova(tam), malhas: BTreeMap::new(), perto: Perto::novo(), saida: Saida::default(), soltos: Vec::new(), refeitas: 0, vistas: 0, cheio: false, nuvens, mascara, troca: (NADA, 1.0), corpos: Vec::new(), claros: Vec::new() }) }
    fn solta(&mut self, p: Pedaco) { if p.n > 0 { self.reserva.solta(p.p, p.n * 16); } }
    pub fn esquece(&mut self, c: (i32, i32)) { if let Some(v) = self.malhas.remove(&c) { for p in v { for p in p.todos() { self.solta(p); } } } }
    /// Joga fora todas as malhas, para trocar de mundo.
    pub fn limpa(&mut self) { let v: Vec<(i32, i32)> = self.malhas.keys().copied().collect(); for c in v { self.esquece(c); } self.refeitas = 0; self.vistas = 0; self.cheio = false; self.troca = (NADA, 1.0); }
    fn guarda(&mut self, qual: usize) -> Pedaco {
        let v = [&self.saida.solido, &self.saida.recorte, &self.saida.miolo, &self.saida.agua][qual]; if v.is_empty() { return Pedaco::default(); }
        let Some(p) = self.reserva.pega(v.len() as u32 * 16) else { self.cheio = true; return Pedaco::default() };
        unsafe { core::ptr::copy_nonoverlapping(v.as_ptr().cast(), self.base.add(p as usize), v.len() * 16); } Pedaco { p, n: v.len() as u32 }
    }
    /// Refaz malhas, das mais perto para as mais longe, enquanto `tem_tempo`. Verdadeiro se não sobrou nenhuma.
    pub fn atualiza(&mut self, j: &mut Jogo, tem_tempo: &mut impl FnMut() -> bool) -> bool {
        for c in core::mem::take(&mut j.sumiram) { self.esquece(c); }
        let (cx, cz) = j.chunk_atual(); let mut l: Vec<(i32, i32, i32)> = j.mundo.todos().filter(|c| c.sujo != 0 && c.iluminado).map(|c| ((c.x - cx) * (c.x - cx) + (c.z - cz) * (c.z - cz), c.x, c.z)).filter(|c| c.0 <= j.raio * j.raio + 2).collect(); l.sort_unstable();
        for (_, x, z) in l {
            if !j.mundo.vizinhos(x, z, |c| c.iluminado) { continue; }
            for y in 0..16 {
                let Some(c) = j.mundo.chunk_mut(x, z) else { break }; if c.sujo & 1 << y == 0 { continue; } c.sujo &= !(1 << y);
                let velho = self.malhas.get(&(x, z)).map_or(Pedacos::default(), |m| m[y as usize]); let mut novo = Pedacos::default();
                if self.perto.copia(&j.mundo, x, y, z) { self.perto.monta(&j.mundo, BlockPos { x: x * 16, y: y * 16, z: z * 16 }, &mut self.saida); novo = Pedacos { solido: self.guarda(0), recorte: self.guarda(1), miolo: self.guarda(2), agua: self.guarda(3) }; self.refeitas += 1; }
                for p in velho.todos() { self.solta(p); } self.malhas.entry((x, z)).or_default()[y as usize] = novo;
                if !tem_tempo() { return false; }
            }
        }
        true
    }
    pub fn desenha(&mut self, q: &mut Quadro, j: &Jogo, parcial: f32, mao: Option<usize>, fov: f32, visao: u8, pele: u8) {
        let (mut yaw, mut pitch) = (j.jogador.yaw, j.jogador.pitch); if visao == 2 { yaw += 180.0; pitch = -pitch; } let mut olho = j.jogador.olho(parcial); if visao > 0 { olho = recua(j, olho, direcao(yaw, pitch)); } let (forca, ceu) = j.ceu(parcial); let longe = j.raio as f32 * 16.0;
        let giro = olhar(yaw, pitch); let m = vezes(&perspectiva(fov, 16.0 / 9.0, 0.05, longe * 1.5 + 64.0), &giro); let v = Visao::nova(&m); q.matriz(&m);
        let submerso = matches!(crate::blocos::id(j.mundo.bloco(BlockPos { x: crate::mundo::floor_i32(olho[0]), y: crate::mundo::floor_i32(olho[1]), z: crate::mundo::floor_i32(olho[2]) })), 8 | 9);
        let (ini, fim, c) = if submerso { (0.0, 24.0, 0xFF10_2A66) } else { (longe * 0.6, longe * 0.98, ceu) }; let f = [16, 8, 0].map(|s| (c >> s & 255) as f32 / 255.0);
        // sol e lua, sem névoa e atrás de tudo
        q.vs(6, &[[0.0, 1.0, 0.0, 0.0], [forca, 0.04, 1.0, BRILHO], [4.0, -3.0, 0.0, 1.0]]); q.ps(0, &[[0.0; 4], [f[0], f[1], f[2], 0.0]]);
        if !submerso {
            self.soltos.clear(); let a = (j.tempo as f32 + parcial) / 24000.0 * core::f32::consts::TAU;
            for (t, k) in [(tex::SOL, 0.0), (tex::LUA, core::f32::consts::PI)] { let g = gira(2, a + k); for (x, y) in [(-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0), (1.0, 1.0)] { let p = aplica(&g, [60.0, y * 18.0, x * 18.0]); self.soltos.push(vert([p[0], p[1], p[2]], t, [(x + 1.0) / 2.0, (1.0 - y) / 2.0], !0)); } }
            q.geral(&self.soltos, MISTURA, T_BLOCOS);
        }
        let k = 1.0 / (ini - fim); q.vs(6, &[[k, -k * fim, 0.0, 1.0]]);
        let mut vis: Vec<(f32, i32, i32, usize, [f32; 3])> = Vec::new();
        for ((x, z), s) in &self.malhas { for (y, p) in s.iter().enumerate() {
            if p.todos().iter().all(|p| p.n == 0) { continue; }
            let o = [(f64::from(x * 16) - olho[0]) as f32, (y as f64 * 16.0 - olho[1]) as f32, (f64::from(z * 16) - olho[2]) as f32]; let c = o.map(|v| v + 8.0); let h = c[0] * c[0] + c[2] * c[2];
            if h < (longe + 12.0) * (longe + 12.0) && v.ve(o, o.map(|v| v + 16.0)) { vis.push((h + c[1] * c[1], *x, *z, y, o)); }
        } }
        vis.sort_unstable_by(|a, b| a.0.total_cmp(&b.0)); self.vistas = vis.len() as u32;
        let lugar = |q: &mut Quadro, o: &[f32; 3]| q.vs(4, &[[o[0], o[1], o[2], 0.0], [1.0 / 256.0, 1.0 / 4096.0, 1.0 / 4096.0, 0.0]]);
        for (_, x, z, y, o) in &vis { let p = self.malhas[&(*x, *z)][*y].solido; if p.n > 0 { lugar(q, o); q.cru(unsafe { self.base.add(p.p as usize) }, p.n, Z | Z_GRAVA | FUNDO_SOME, T_BLOCOS); } }
        q.ps(0, &[[0.4, 0.0, 0.0, 0.0]]);
        for (d, x, z, y, o) in &vis {
            let s = self.malhas[&(*x, *z)][*y]; let v = [s.recorte, if *d < MIOLO * MIOLO { s.miolo } else { Pedaco::default() }]; if v[0].n + v[1].n == 0 { continue; } lugar(q, o);
            for p in v { if p.n > 0 { q.cru(unsafe { self.base.add(p.p as usize) }, p.n, Z | Z_GRAVA | FUNDO_SOME | RECORTE, T_BLOCOS); } }
        }
        q.ps(0, &[[0.0; 4]]); self.mira(q, j, olho); self.soltos(q, j, olho, parcial); self.corpos(q, j, olho, parcial, &giro, (visao > 0 && mao.is_some()).then(|| (mao.unwrap_or(0), pele)));
        for (_, x, z, y, o) in vis.iter().rev() { let p = self.malhas[&(*x, *z)][*y].agua; if p.n > 0 { lugar(q, o); q.cru(unsafe { self.base.add(p.p as usize) }, p.n, Z | Z_GRAVA | FUNDO_SOME | MISTURA, T_BLOCOS); } }
        if !submerso { self.nuvens(q, j, olho, parcial, forca, ceu); }
        q.vs(6, &[[0.0, 1.0, 0.0, 0.0]]); if let Some(m) = mao.filter(|_| visao == 0) { self.mao(q, j, m, parcial, fov, forca, pele); }
    }
    /// Itens no chão: giram e sobem e descem.
    fn soltos(&mut self, q: &mut Quadro, j: &Jogo, olho: [f64; 3], parcial: f32) {
        let mut v = core::mem::take(&mut self.soltos); v.clear(); let forca = j.ceu(parcial).0;
        for s in &j.soltos {
            let d: [f32; 3] = core::array::from_fn(|i| (s.antes[i] + (s.pos[i] - s.antes[i]) * f64::from(parcial) - olho[i]) as f32); if d.iter().map(|v| v * v).sum::<f32>() > 32.0 * 32.0 || v.len() > 40_000 { continue; }
            let t = s.idade as f32 + parcial; let sobe = libm::sinf(t / 10.0) * 0.1 + 0.1; let chato = modelo::plano(&j.mundo.reg, s.i); let k = if chato { 0.5 } else { 0.25 };
            let q = s.pos.map(crate::mundo::floor_i32); let c = modelo::clarao(j.mundo.luz(BlockPos { x: q[0], y: q[1], z: q[2] }), forca);
            for n in 0..(match s.i.n { 0..=1 => 1, 2..=16 => 2, 17..=32 => 3, 33..=48 => 4, _ => 5 }) { let e = n as f32; let m = vezes(&move_por([d[0], d[1] + sobe + if chato { 0.0 } else { 0.05 }, d[2]]), &vezes(&gira(1, t / 20.0), &vezes(&move_por(if chato { [0.0, 0.0, e * 0.08] } else { [e * 0.05, e * 0.04, e * 0.05] }), &vezes(&escala([k; 3]), &move_por([-0.5, 0.0, -0.5]))))); modelo::item(&j.mundo.reg, &j.posse.itens, &self.mascara, s.i, &m, c, &mut v); }
        }
        if !v.is_empty() { q.ps(0, &[[0.4, 0.0, 0.0, 0.0]]); q.geral(&v, Z | Z_GRAVA | FUNDO_SOME | RECORTE, T_BLOCOS); q.ps(0, &[[0.0; 4]]); } self.soltos = v;
    }
    /// Criaturas, jogador em terceira pessoa, flechas, TNT acesa e partículas.
    fn corpos(&mut self, q: &mut Quadro, j: &Jogo, olho: [f64; 3], parcial: f32, giro: &Mat4, eu: Option<(usize, u8)>) {
        let (mut v, mut w, mut z) = (core::mem::take(&mut self.corpos), core::mem::take(&mut self.soltos), core::mem::take(&mut self.claros)); v.clear(); w.clear(); z.clear(); let forca = j.ceu(parcial).0; let reg = &j.mundo.reg;
        let longe = |p: [f32; 3], d: f32| p.iter().map(|v| v * v).sum::<f32>() > d * d; let onde = |a: [f64; 3], p: [f64; 3]| -> [f32; 3] { core::array::from_fn(|i| (a[i] + (p[i] - a[i]) * f64::from(parcial) - olho[i]) as f32) };
        let luz = |p: [f64; 3]| { let q = p.map(crate::mundo::floor_i32); modelo::clarao(j.mundo.luz(BlockPos { x: q[0], y: q[1], z: q[2] }), forca) };
        // brilho branco por cima: a mesma malha, um fio mais perto da câmera
        let clareia = |v: &[Vert], z: &mut Vec<Vert>, a: u32| z.extend(v.iter().map(|k| Vert { p: k.p.map(|x| x * 0.998), ..vert([0.0; 3], tex::BRANCO, [0.5, 0.5], a << 24 | 0xFF_FFFF) }));
        for b in &j.bichos {
            let p = onde(b.antes, b.pos); if longe(p, 64.0) || v.len() > 50_000 || aplica(giro, p)[2] > 4.0 { continue; } let c = luz([b.pos[0], b.pos[1] + b.tamanho().1 * 0.8, b.pos[2]]); let ini = v.len(); let m = corpo::bicho(b, p, parcial, c, &mut v);
            if b.pavio > 0 && b.pavio / 4 % 2 == 1 { clareia(&v[ini..], &mut z, 0x80); } if b.tipo == Tipo::Esqueleto && b.vida > 0.0 { modelo::item(reg, &j.posse.itens, &self.mascara, crate::itens::p(261, 0, 1), &corpo::na_mao(&m, true, true), c, &mut w); }
            if b.fogo > 0 { let (l, a) = b.tamanho(); fogo(p, l as f32 * 0.8, a as f32, giro, &mut w); }
        }
        if let Some((mao, pele)) = eu && !j.vida.morto {
            let g = &j.jogador; let p = onde(g.antes, g.pos); let (tronco, pescoco, passo, forca) = g.postura(parcial); let i = j.posse.inv[mao]; let c = luz(g.olho(1.0));
            let pose = Pose { anda: passo, quanto: forca, cabeca: [pescoco, g.pitch], tempo: j.tempo_total as f32 + parcial, golpe: if j.golpe >= 6 { 0.0 } else { (f32::from(j.golpe) + parcial) / 6.0 }, agachado: g.agachado, segura: !i.vazia(), mira: false, armadura: j.posse.armadura, pele };
            let m = corpo::jogador(&pose, &move_por(p), tronco, c, !0, &mut v); if !i.vazia() { modelo::item(reg, &j.posse.itens, &self.mascara, i, &corpo::na_mao(&m, modelo::plano(reg, i), matches!(j.posse.itens.uso(i), crate::itens::Uso::Ferr(..)) || i.id == 261), c, &mut w); }
        }
        for f in &j.flechas {
            let p = onde(f.antes, f.pos); if longe(p, 64.0) { continue; } let c = luz(f.pos); let n = f.dir.map(|v| v as f32); let yaw = libm::atan2f(n[0], n[2]); let m = vezes(&move_por(p), &vezes(&gira(1, yaw), &gira(0, -libm::asinf(n[1].clamp(-1.0, 1.0)))));
            for (a, b, k) in [([-0.03, -0.03, -0.8], [0.03, 0.03, -0.12], 0xFF8A_6A3C), ([-0.05, -0.05, -0.12], [0.05, 0.05, 0.0], 0xFFD0_D0D0), ([-0.12, -0.015, -0.85], [0.12, 0.015, -0.6], 0xFFF0_F0F0), ([-0.015, -0.12, -0.85], [0.015, 0.12, -0.6], 0xFFF0_F0F0)] { barra(&m, a, b, modelo::escurece(k, c), &mut w); }
        }
        for t in &j.pavios {
            let p = onde(t.antes, t.pos); if longe(p, 64.0) { continue; } let f = 1.0 - (t.resta as f32 - parcial + 1.0) / 10.0; let k = if f > 0.0 { let f = f.min(1.0); 1.0 + f * f * f * f * 0.3 } else { 1.0 }; let ini = w.len();
            modelo::bloco(reg, crate::blocos::e(crate::blocos::TNT, 0), &vezes(&move_por([p[0], p[1] + 0.49 * k, p[2]]), &vezes(&escala([k * 0.98; 3]), &move_por([-0.5; 3]))), luz([t.pos[0], t.pos[1] + 0.5, t.pos[2]]), &mut w); if t.resta / 5 % 2 == 0 { clareia(&w[ini..], &mut z, 0x90); }
        }
        let (d, c) = ([giro[0][0], giro[0][1], giro[0][2]], [giro[1][0], giro[1][1], giro[1][2]]);
        for t in &j.partes {
            let p = onde(t.antes, t.pos); if longe(p, 32.0) || w.len() > 60_000 { continue; } let k = t.tam * 0.5; let (u, l) = if t.uv[0] == 255 { ([0.0; 2], 1.0) } else { (t.uv.map(|v| f32::from(v) / 16.0), 0.25) }; let cor_ = if t.uv[0] == 255 { t.cor } else { modelo::escurece(t.cor, luz(t.pos)) };
            for (x, y) in [(-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0), (1.0, 1.0)] { w.push(vert(core::array::from_fn(|i| p[i] + (d[i] * x + c[i] * y) * k), t.tex, [u[0] + (x + 1.0) / 2.0 * l, u[1] + (1.0 - y) / 2.0 * l], cor_)); }
        }
        q.ps(0, &[[0.4, 0.0, 0.0, 0.0]]); if !v.is_empty() { q.geral(&v, Z | Z_GRAVA | FUNDO_SOME | RECORTE, T_BICHOS); } if !w.is_empty() { q.geral(&w, Z | Z_GRAVA | RECORTE, T_BLOCOS); } q.ps(0, &[[0.0; 4]]); if !z.is_empty() { q.geral(&z, Z | FUNDO_SOME | MISTURA, T_BLOCOS); }
        self.corpos = v; self.soltos = w; self.claros = z;
    }
    /// Camada de nuvens a 128 blocos, 12 por ponto do desenho, 4 de altura.
    fn nuvens(&mut self, q: &mut Quadro, j: &Jogo, olho: [f64; 3], parcial: f32, forca: f32, ceu: u32) {
        const R: i32 = 15; let x = olho[0] + (f64::from(j.tempo_total) + f64::from(parcial)) * 0.03; let z = olho[2] + 4.0; let (cx, cz) = (crate::mundo::floor_i32(x / 12.0), crate::mundo::floor_i32(z / 12.0)); let o = [(f64::from(cx) * 12.0 - x) as f32, (128.0 - olho[1]) as f32, (f64::from(cz) * 12.0 - z) as f32];
        let n = &self.nuvens; let tem = |x: i32, z: i32| { let (x, z) = ((x & 255) as usize, (z & 255) as usize); n[z * 32 + x / 8] >> (7 - x % 8) & 1 != 0 }; let v = &mut self.soltos; v.clear(); let luz = 0.1 + 0.9 * ((forca - 0.2) / 0.8);
        for k in -R..=R { for i in -R..=R { if i * i + k * k > R * R || !tem(cx + i, cz + k) { continue; } let p = [o[0] + i as f32 * 12.0, o[1], o[2] + k as f32 * 12.0];
            for (f, c) in CANTOS.iter().enumerate() { let (dx, dz) = [(0, 0), (0, 0), (0, -1), (0, 1), (-1, 0), (1, 0)][f]; if f > 1 && tem(cx + i + dx, cz + k + dz) || f == 0 && o[1] + 4.0 < 0.0 || f == 1 && o[1] > 0.0 { continue; } let s = (luz * [0.7, 1.0, 0.8, 0.8, 0.9, 0.9][f] * 255.0) as u32; for q in c { v.push(vert([p[0] + q[0] as f32 * 12.0, p[1] + q[1] as f32 * 4.0, p[2] + q[2] as f32 * 12.0], tex::BRANCO, [0.5, 0.5], 0xCC00_0000 | s << 16 | s << 8 | s)); } }
        } }
        let f = [16, 8, 0].map(|s| (ceu >> s & 255) as f32 / 255.0); let k = 1.0 / (100.0 - 180.0); q.vs(6, &[[k, -k * 180.0, 0.0, 1.0]]); q.ps(0, &[[0.0; 4], [f[0], f[1], f[2], 0.0]]); q.geral(v, Z | Z_GRAVA | FUNDO_SOME | MISTURA, T_BLOCOS);
    }
    /// O item na mão direita, com o balanço da 1.12.2. Fica numa fatia bem próxima da profundidade para não entrar na parede.
    fn mao(&mut self, q: &mut Quadro, j: &Jogo, mao: usize, parcial: f32, fov: f32, forca: f32, pele: u8) {
        use core::f32::consts::PI; let i = j.posse.inv[mao]; if j.vida.morto { return; }
        if i.id != self.troca.0.id { self.troca.1 -= 0.12; if self.troca.1 <= 0.0 { self.troca.0 = i; } } else { self.troca.1 = (self.troca.1 + 0.12).min(1.0); } let (i, sobe) = (if self.troca.0.vazia() { NADA } else { self.troca.0 }, self.troca.1);
        let g = if j.golpe >= 6 { 0.0 } else { ((f32::from(j.golpe) + parcial) / 6.0).min(1.0) }; let (r, s1, s2) = (libm::sqrtf(g), libm::sinf(g * g * PI), libm::sinf(libm::sqrtf(g) * PI)); let gr = |e, a: f32| gira(e, a.to_radians());
        let andou = -(j.jogador.andou as f32) * 0.6 * PI; let b = if j.jogador.no_chao { (j.jogador.vel[0].abs().max(j.jogador.vel[2].abs()) as f32 * 0.6).min(0.1) } else { 0.0 }; let balanco = move_por([libm::sinf(andou) * b * 0.5, -(libm::cosf(andou) * b).abs(), 0.0]);
        let come = if j.comendo > 0 { let t = j.comendo as f32 + parcial; vezes(&move_por([-0.35, -0.1 + (libm::cosf(t / 4.0 * PI) * 0.1).abs(), 0.0]), &gr(1, 40.0)) } else { crate::mat4::UM };
        let mut slot = T_BLOCOS; let v = &mut self.soltos; v.clear(); let o = j.jogador.olho(1.0).map(crate::mundo::floor_i32); let c = modelo::clarao(j.mundo.luz(BlockPos { x: o[0], y: o[1], z: o[2] }), forca);
        let base = vezes(&balanco, &vezes(&come, &move_por([-0.4 * libm::sinf(r * PI), 0.2 * libm::sinf(r * PI * 2.0), -0.2 * libm::sinf(g * PI)]))); let vira = |m: Mat4, l: &[Mat4]| l.iter().fold(m, |a, b| vezes(&a, b));
        if i.vazia() {
            let m = vira(base, &[move_por([0.64, -0.6 - 0.6 * (1.0 - sobe), -0.72]), gr(1, 45.0 + s2 * 70.0), gr(2, -s1 * 20.0), move_por([-1.0, 3.6, 3.5]), gr(2, 120.0), gr(0, 200.0), gr(1, -135.0), move_por([5.6, 0.0, 0.0]), escala([1.0 / 16.0; 3])]);
            corpo::braco_solto(pele, &m, c, v); slot = T_BICHOS;
        } else {
            let m = vira(base, &[move_por([0.56, -0.52 - 0.6 * (1.0 - sobe), -0.72]), gr(1, 45.0 - s1 * 20.0), gr(2, -s2 * 20.0), gr(0, -s2 * 80.0), gr(1, -45.0)]);
            let m = if modelo::plano(&j.mundo.reg, i) { vira(m, &[move_por([1.13 / 16.0, 3.2 / 16.0, 1.13 / 16.0]), gr(1, -90.0), gr(2, 25.0), escala([0.68; 3]), move_por([-0.5; 3])]) } else { vira(m, &[gr(1, modelo::giro_mao(i)), escala([0.4; 3]), move_por([-0.5; 3])]) };
            modelo::item(&j.mundo.reg, &j.posse.itens, &self.mascara, i, &m, c, v);
        }
        let mut p = perspectiva(fov.min(70.0), 16.0 / 9.0, 0.05, 8.0); for k in &mut p[2] { *k *= 0.05; } q.matriz(&p); q.ps(0, &[[0.4, 0.0, 0.0, 0.0]]); q.geral(v, Z | Z_GRAVA | FUNDO_SOME | RECORTE, slot); q.ps(0, &[[0.0; 4]]);
    }
    /// Contorno do bloco mirado e as rachaduras.
    fn mira(&mut self, q: &mut Quadro, j: &Jogo, olho: [f64; 3]) {
        let Some((p, _, _)) = j.alvo else { return }; let e = j.mundo.bloco(p); let o = [p.x, p.y, p.z]; let s = &mut self.soltos; s.clear();
        let r: [f32; 3] = core::array::from_fn(|i| (f64::from(o[i]) - olho[i]) as f32); let racha = j.quebra.filter(|q| q.0 == p).map(|q| textura_racha(q.1));
        j.mundo.reg.caixas(e, j.mundo.outra_metade(p, e), &mut |a, b| {
            let (a, b) = (a.map(|v| f32::from(v) / 16.0 - 0.002), b.map(|v| f32::from(v) / 16.0 + 0.002));
            for (f, c) in CANTOS.iter().enumerate() {
                let w = c.map(|c| core::array::from_fn::<f32, 3, _>(|i| r[i] + if c[i] == 0 { a[i] } else { b[i] }));
                if let Some(t) = racha { for (n, uv) in [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]].into_iter().enumerate() { s.push(vert(w[n], t, uv, !0)); } }
                let _ = f; let m: [f32; 3] = core::array::from_fn(|i| (w[0][i] + w[2][i]) / 2.0);
                for n in 0..4 { let (u, v) = (w[n], w[(n + 1) % 4]); let d = |x: [f32; 3]| core::array::from_fn::<f32, 3, _>(|i| x[i] + (m[i] - x[i]) * 0.018); for x in [u, v, d(v), d(u)] { s.push(vert(x, tex::BRANCO, [0.5, 0.5], 0x9000_0000)); } }
            }
        });
        q.geral(s, Z | MISTURA, T_BLOCOS);
    }
}
/// Câmera até 4 blocos para trás, sem entrar em parede.
fn recua(j: &Jogo, o: [f64; 3], d: [f32; 3]) -> [f64; 3] { let mut v = Vec::new(); let mut bom = o; for k in 1..=40 { let p: [f64; 3] = core::array::from_fn(|i| o[i] - f64::from(d[i]) * f64::from(k) * 0.1); v.clear(); j.mundo.solidos(p.map(|x| x - 0.12), p.map(|x| x + 0.12), &mut v); if !v.is_empty() { break; } bom = p; } bom }
fn barra(m: &Mat4, a: [f32; 3], b: [f32; 3], c: u32, v: &mut Vec<Vert>) { for (f, q) in CANTOS.iter().enumerate() { for k in q { let p = aplica(m, core::array::from_fn(|i| if k[i] == 0 { a[i] } else { b[i] })); v.push(vert([p[0], p[1], p[2]], tex::BRANCO, [0.5, 0.5], modelo::escurece(c, crate::cena::SOMBRA[f].max(0.6)))); } } }
/// Chamas em volta de quem queima, viradas para a câmera.
fn fogo(p: [f32; 3], l: f32, a: f32, giro: &Mat4, v: &mut Vec<Vert>) { let d = [giro[0][0], giro[0][2]]; let n = libm::ceilf(a / (l * 2.2)).max(1.0); let k = a / n * 1.4; for i in 0..n as i32 { let y = p[1] + i as f32 * a / n; for (x, h) in [(-1.0, 1.0), (-1.0, 0.0), (1.0, 0.0), (1.0, 1.0)] { v.push(vert([p[0] * 0.95 + d[0] * x * l, y + h * k, p[2] * 0.95 + d[1] * x * l], tex::FOGO, [(x + 1.0) / 2.0, 1.0 - h], !0)); } } }
fn vert(p: [f32; 3], t: u16, uv: [f32; 2], c: u32) -> Vert { let k = 1.0 / 512.0; Vert { p, uv: [(f32::from(t % 32) * 16.0 + uv[0] * 16.0) * k, (f32::from(t / 32) * 16.0 + uv[1] * 16.0) * k], c: cor(c) } }
