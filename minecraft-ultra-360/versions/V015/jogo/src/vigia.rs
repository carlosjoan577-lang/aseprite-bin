//! Câmeras de segurança do FNaF Universe. No mod original o tablet e a câmera são só enfeite: a classe do tablet é vazia e o bloco não faz nada ao clicar.
//! A função daqui é nossa: o tablet mostra o que cada câmera colocada vê, com a estática que veio nas texturas do mod.
use crate::{blocos::id, fnaf::{self, BLOCOS, ITENS}, hud::{A, K, L, Tela}, jogo::Jogo, mundo::BlockPos};
use alloc::{format, vec::Vec};
use core::sync::atomic::{AtomicBool, Ordering};
pub const CAMERA: u16 = BLOCOS + 9; pub const TABLET: u16 = ITENS;
/// Textura da estática: três quadros de 512x288, um embaixo do outro, brancos com a claridade no alfa.
pub const T_ESTATICA: i32 = 9; pub const FOLHA: [u32; 2] = [512, 1024]; pub static TEM_ESTATICA: AtomicBool = AtomicBool::new(false);
/// O que o tablet mostra: as câmeras do mundo, qual está na tela e desde que tick.
pub struct Vigia { pub cameras: Vec<BlockPos>, pub i: usize, pub desde: u32 }
/// A lente do modelo aponta 70 graus para fora da vertical: vê para a frente e um pouco para baixo. E a câmera gira devagar para os lados.
const INCLINA: f32 = 19.6; const VARRE: f32 = 16.0;
impl Jogo {
    /// Abre na câmera pedida ou na mais perto do jogador.
    pub fn abre_vigia(&mut self, qual: Option<BlockPos>) -> bool {
        if fnaf::fnaf().is_none() { return false; } let mut v = Vec::new();
        for ((x, z), m) in &self.mundo.mudancas { for (p, e) in m { if id(*e) == CAMERA { v.push(BlockPos { x: x * 16 + i32::from(p & 15), y: i32::from(p >> 8), z: z * 16 + i32::from(p >> 4 & 15) }); } } }
        let o = self.jogador.pos; let d = |p: &BlockPos| { let q = [f64::from(p.x) - o[0], f64::from(p.y) - o[1], f64::from(p.z) - o[2]]; q[0] * q[0] + q[1] * q[1] + q[2] * q[2] };
        let i = v.iter().enumerate().filter(|(_, p)| qual.is_none_or(|q| q == **p)).min_by(|a, b| d(a.1).total_cmp(&d(b.1))).map_or(0, |v| v.0); self.vigia = Some(Vigia { cameras: v, i, desde: self.tempo_total }); self.sons.push(crate::som::Pedido { nome: "clique".into(), pos: None, vol: 0.4, tom: 1.4 }); true
    }
    pub fn troca_camera(&mut self, d: i32) { let t = self.tempo_total; if let Some(v) = &mut self.vigia && v.cameras.len() > 1 { let n = v.cameras.len() as i32; v.i = (v.i as i32 + d).rem_euclid(n) as usize; v.desde = t; self.sons.push(crate::som::Pedido { nome: "clique".into(), pos: None, vol: 0.4, tom: 1.4 }); } }
    /// Câmera na tela, se ela ainda existe e o lugar dela está carregado.
    fn no_ar(&self) -> Option<(BlockPos, u16)> { let v = self.vigia.as_ref()?; let p = *v.cameras.get(v.i)?; let (cx, cz) = self.chunk_atual(); let (x, z) = ((p.x >> 4) - cx, (p.z >> 4) - cz); let b = self.mundo.bloco(p); (x * x + z * z < self.raio * self.raio && id(b) == CAMERA).then_some((p, b)) }
    /// Direção e lugar de onde a câmera vê.
    pub fn vista_da_camera(&self, parcial: f32) -> Option<(f32, f32, [f64; 3])> {
        let (p, b) = self.no_ar()?; let t = (self.tempo_total as f32 + parcial) % 400.0 / 400.0; let vai = (libm::sinf(t * core::f32::consts::TAU) * 1.6).clamp(-1.0, 1.0); let frente = f32::from(b & 3) * 90.0; let f = crate::mat4::direcao(frente, 0.0);
        Some((frente + vai * VARRE, INCLINA, [f64::from(p.x) + 0.5 + f64::from(f[0]) * 0.16, f64::from(p.y) + 0.5, f64::from(p.z) + 0.5 + f64::from(f[2]) * 0.16]))
    }
}
/// A tela do tablet por cima da imagem.
pub fn desenha(t: &mut Tela, j: &Jogo, ms: i64) {
    let Some(v) = &j.vigia else { return }; let ar = j.no_ar(); let idade = j.tempo_total.wrapping_sub(v.desde); let (l, a) = (L + 1.0, A);
    if ar.is_none() { t.cheio(0.0, 0.0, l, a, 0xFF08_0A08); } else { t.cheio(0.0, 0.0, l, a, 0x2010_3018); }
    // estática forte ao trocar de câmera ou sem sinal, e um fio dela sempre
    let forca = if ar.is_none() { 190 } else if idade < 8 { 220 - idade * 22 } else { 26 }; let n = (ms / 60 % 3) as f32; let e = (ms / 60 * 137 % 97) as f32 / 97.0 * 0.2;
    if TEM_ESTATICA.load(Ordering::Relaxed) { let (v0, v1) = ((n * 288.0 + 1.0) / 1024.0, (n * 288.0 + 287.0) / 1024.0); t.g.imagem(T_ESTATICA, [0.0, 0.0, L * K, A * K], [e, v0, e + 0.8, v1], forca << 24 | 0xFF_FFFF); }
    // a faixa clara que desce, como nas telas do jogo
    let y = (ms % 5200) as f32 / 5200.0 * (a + 30.0) - 20.0; t.cheio(0.0, y, l, 12.0, 0x0CFF_FFFF); t.cheio(0.0, y + 12.0, l, 1.0, 0x18FF_FFFF); for y in 0..60 { t.cheio(0.0, y as f32 * 4.0, l, 1.0, 0x1000_0000); }
    let c = 0xFFFFFF; for (x, y) in [(10.0, 10.0), (L - 34.0, 10.0), (10.0, A - 35.0), (L - 34.0, A - 35.0)] { let (dx, dy) = (if x > 99.0 { 23.0 } else { 0.0 }, if y > 99.0 { 23.0 } else { 0.0 }); t.cheio(x, y + dy, 24.0, 1.0, 0xC0FF_FFFF); t.cheio(x + dx, y, 1.0, 24.0, 0xC0FF_FFFF); }
    if v.cameras.is_empty() { t.meio(L / 2.0, A / 2.0 - 12.0, c, "NENHUMA CÂMERA"); t.meio(L / 2.0, A / 2.0 + 2.0, 0xA0A0A0, "Coloque uma Câmera de Segurança no mundo."); } else {
        t.maior(20.0, 18.0, c, &format!("CAM {:02}", v.i + 1), 2.0); let p = v.cameras[v.i]; t.sombra(20.0, 38.0, 0xB0B0B0, &format!("{} {} {}", p.x, p.y, p.z)); if ar.is_none() { t.meio(L / 2.0, A / 2.0 - 10.0, c, "SEM SINAL"); t.meio(L / 2.0, A / 2.0 + 4.0, 0xA0A0A0, if id(j.mundo.bloco(p)) != CAMERA && j.mundo.carregado(p) { "A câmera foi tirada." } else { "A câmera está longe demais." }); }
        else if ms / 700 % 2 == 0 { t.cheio(L - 50.0, 20.0, 6.0, 6.0, 0xFFE0_2020); } if ar.is_some() { t.sombra(L - 40.0, 19.0, c, "REC"); }
        let k = v.cameras.len().min(12); let ini = (v.i / 12) * 12; for n in 0..k.min(v.cameras.len() - ini) { let x = L / 2.0 - k as f32 * 11.0 + n as f32 * 22.0; let eu = ini + n == v.i; t.cheio(x, A - 52.0, 19.0, 14.0, if eu { 0xD060_8020 } else { 0xA030_3030 }); t.cheio(x, A - 52.0, 19.0, 1.0, 0xC0FF_FFFF); t.meio(x + 9.5, A - 49.0, c, &format!("{:02}", ini + n + 1)); }
    }
    crate::menu::ajuda(t, &[("<", 0xFF50_5050, "LB e RB: trocar câmera"), ("B", 0xFFB0_2A20, "Guardar o tablet")]);
}
#[cfg(test)]
mod testes {
    use super::*; use crate::blocos::e;
    #[test]
    fn tablet_mostra_as_cameras_colocadas() {
        crate::mobs::guarda(crate::mobs::de_teste(|_, _| {})); fnaf::guarda(fnaf::de_teste()); let mut g = crate::jogo::testes::plano(); let o = g.jogador.pos.map(crate::mundo::floor_i32); let p = |x: i32| BlockPos { x: o[0] + x, y: o[1] + 2, z: o[2] }; assert!(g.abre_vigia(None)); assert!(g.vista_da_camera(0.0).is_none(), "sem câmera não há imagem");
        g.mundo.poe(p(1), e(CAMERA, 0)); g.mundo.poe(p(4), e(CAMERA, 1)); g.abre_vigia(None); let v = g.vista_da_camera(0.0).unwrap(); assert!((v.2[0] - f64::from(p(1).x) - 0.5).abs() < 1e-6 && v.2[2] > f64::from(p(1).z) + 0.6, "a da direção 0 olha para o sul, à frente do bloco");
        g.troca_camera(1); assert!((g.vista_da_camera(0.0).unwrap().0 - 90.0).abs() < 17.0); g.mundo.poe(p(4), 0); assert!(g.vista_da_camera(0.0).is_none(), "câmera tirada perde o sinal"); g.troca_camera(1); assert!(g.vista_da_camera(0.0).is_some()); assert!(g.abre_vigia(Some(p(1)))); assert_eq!(g.vigia.as_ref().unwrap().cameras.len(), 1);
    }
}
