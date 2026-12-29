//! Desenha o mundo: guarda as malhas na memória da GPU, refaz as que mudaram e manda só o que a câmera vê.
use crate::{blocos::Tinta, cena::CANTOS, gpu::{self, FUNDO_SOME, MISTURA, Quadro, RECORTE, Z, Z_GRAVA}, gui::{T_BLOCOS, Vert, cor}, jogo::{Jogo, textura_racha}, malha::{Perto, Saida}, mat4::{Visao, gira, olhar, perspectiva, vezes, aplica}, mundo::BlockPos, reserva::Reserva, tex};
use alloc::{collections::BTreeMap, vec::Vec};
#[derive(Clone, Copy, Default)]
struct Pedaco { p: u32, n: u32 }
#[derive(Clone, Copy, Default)]
struct Pedacos { solido: Pedaco, recorte: Pedaco, miolo: Pedaco, agua: Pedaco }
impl Pedacos { fn todos(self) -> [Pedaco; 4] { [self.solido, self.recorte, self.miolo, self.agua] } }
pub struct Cenario { base: *mut u8, pub reserva: Reserva, malhas: BTreeMap<(i32, i32), [Pedacos; 16]>, perto: Perto, saida: Saida, soltos: Vec<Vert>, pub refeitas: u32, pub vistas: u32, pub cheio: bool }
/// Até onde se desenha o miolo das copas, em blocos.
const MIOLO: f32 = 56.0;
/// Brilho padrão do Java recente (0 escuro, 1 claro).
const BRILHO: f32 = 0.5;
const TAM: u32 = 48 << 20;
impl Cenario {
    pub fn novo() -> Option<Self> { let base = gpu::memoria(TAM); (!base.is_null()).then(|| Self { base, reserva: Reserva::nova(TAM), malhas: BTreeMap::new(), perto: Perto::novo(), saida: Saida::default(), soltos: Vec::new(), refeitas: 0, vistas: 0, cheio: false }) }
    fn solta(&mut self, p: Pedaco) { if p.n > 0 { self.reserva.solta(p.p, p.n * 16); } }
    pub fn esquece(&mut self, c: (i32, i32)) { if let Some(v) = self.malhas.remove(&c) { for p in v { for p in p.todos() { self.solta(p); } } } }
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
    pub fn desenha(&mut self, q: &mut Quadro, j: &Jogo, parcial: f32, fov: f32) {
        let olho = j.jogador.olho(parcial); let (forca, ceu) = j.ceu(parcial); let longe = j.raio as f32 * 16.0;
        let giro = olhar(j.jogador.yaw, j.jogador.pitch); let m = vezes(&perspectiva(fov, 16.0 / 9.0, 0.05, longe * 1.5 + 64.0), &giro); let v = Visao::nova(&m); q.matriz(&m);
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
        q.ps(0, &[[0.0; 4]]); self.mira(q, j, olho);
        for (_, x, z, y, o) in vis.iter().rev() { let p = self.malhas[&(*x, *z)][*y].agua; if p.n > 0 { lugar(q, o); q.cru(unsafe { self.base.add(p.p as usize) }, p.n, Z | Z_GRAVA | FUNDO_SOME | MISTURA, T_BLOCOS); } }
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
fn vert(p: [f32; 3], t: u16, uv: [f32; 2], c: u32) -> Vert { let k = 1.0 / 512.0; Vert { p, uv: [(f32::from(t % 32) * 16.0 + uv[0] * 16.0) * k, (f32::from(t / 32) * 16.0 + uv[1] * 16.0) * k], c: cor(c) } }
/// Cor de um bloco no menu, para os que são pintados pelo bioma.
pub fn cor_item(t: Tinta) -> u32 { match t { Tinta::Nao => !0, Tinta::Grama => 0xFF91_BD59, Tinta::Folha => 0xFF77_AB2F, Tinta::Agua => 0xFF3F_76E4 } }
