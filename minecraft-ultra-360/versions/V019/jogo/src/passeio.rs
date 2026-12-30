//! Passeio de inspeção: põe cada item colocável no chão, em fileira, com a mesma função que o jogador usa, e para a três blocos dele.
//! Só existe nos testes e no XEX compilado com ULTRA_PASSEIO; o de entrega não tem isto.
use crate::{blocos::*, itens::Pilha, jogo::{Comandos, Jogo}, mundo::BlockPos};
use alloc::{format, string::String, vec::Vec};
/// Quantos por fileira, blocos entre vizinhos e entre fileiras.
const COLUNAS: usize = 24; const PASSO: i32 = 4; const FILEIRA: i32 = 12;
/// Onde se apoia o que não aceita grama, na ordem em que se tenta: grama, terra arada, areia, areia das almas, água, parede e teto.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Apoio { Chao(Estado), Agua, Parede, Teto }
pub const APOIOS: [Apoio; 7] = [Apoio::Chao(e(GRAMA, 0)), Apoio::Chao(e(60, 7)), Apoio::Chao(e(AREIA, 0)), Apoio::Chao(e(88, 0)), Apoio::Parede, Apoio::Agua, Apoio::Teto];
#[derive(Default)]
pub struct Passeio { pub lista: Vec<Pilha>, pub n: usize, espera: u32, origem: Option<BlockPos>, diz: Option<String> }
/// Tudo que a criativa tem e que não é ferramenta, ovo nem comida: quem não puser nada no chão é pulado depois.
pub fn lista(j: &mut Jogo) -> Vec<Pilha> { j.posse.cat.monta(&j.posse.itens, &j.mundo.reg); let mut v: Vec<Pilha> = Vec::new(); for a in (0..crate::criativo::abas()).filter(|a| *a != crate::criativo::BUSCA) { j.posse.cat.vai(a); for i in j.posse.cat.itens() { if i.id != 383 && !v.iter().any(|q| (q.id, q.dano) == (i.id, i.dano)) { v.push(*i); } } } v }
/// Põe `i` na vaga da estação `c`. Devolve o que apareceu e onde.
pub fn poe(j: &mut Jogo, i: Pilha, c: BlockPos) -> Option<(Apoio, Vec<(BlockPos, Estado)>)> {
    let nada = Comandos::default(); j.criativo = true; j.jogador.voando = true;
    for a in APOIOS {
        for z in -4..=5 { for x in -3..=3 { for y in 0..8 { j.mundo.poe(c.mais([x, y, z]), 0); } j.mundo.poe(c.mais([x, -1, z]), e(GRAMA, 0)); j.mundo.poe(c.mais([x, -2, z]), e(TERRA, 0)); } }
        let mut mira = [0.0, 0.0, 0.0]; match a { Apoio::Chao(b) => { j.mundo.poe(c.mais([0, -1, 0]), b); if b != e(GRAMA, 0) { j.mundo.poe(c.mais([1, -1, 0]), e(AGUA, 0)); } } Apoio::Agua => { j.mundo.poe(c.mais([0, -1, 0]), e(AGUA, 0)); mira[1] = -0.2; } Apoio::Parede => { for y in 0..2 { j.mundo.poe(c.mais([0, y, 1]), e(PEDRA, 0)); } mira = [0.0, 0.5, 0.49]; } Apoio::Teto => { j.mundo.poe(c.mais([0, 2, 0]), e(PEDRA, 0)); mira = [0.0, 2.0, 0.0]; } }
        j.jogador.pos = [f64::from(c.x) + 0.5, f64::from(c.y), f64::from(c.z) - 2.5]; if a == Apoio::Teto { j.jogador.pos[2] += 1.8; j.jogador.pos[1] -= 0.0; } j.jogador.antes = j.jogador.pos; j.jogador.vel = [0.0; 3]; j.jogador.yaw = 0.0; let h = f64::from(c.z) + 0.5 + mira[2] - j.jogador.pos[2]; j.jogador.pitch = libm::atan2(1.62 - mira[1], h).to_degrees() as f32;
        j.posse.inv[0] = i; let antes: Vec<Estado> = volta(c).map(|p| j.mundo.bloco(p)).collect(); j.tick(&nada, 0); j.jogador.vel = [0.0; 3]; j.tick(&Comandos { usar: true, ..nada }, 0); j.posse.inv[0] = Pilha::default(); if j.posse.janela.is_some() { j.posse.fecha(); } j.tick(&nada, 0);
        let v: Vec<(BlockPos, Estado)> = volta(c).zip(antes).filter_map(|(p, a)| { let b = j.mundo.bloco(p); (b != a && b != 0 && !(p.y < c.y && matches!(id(b), TERRA | GRAMA | 60))).then_some((p, b)) }).collect();
        if !v.is_empty() { return Some((a, v)); }
    } None
}
fn volta(c: BlockPos) -> impl Iterator<Item = BlockPos> { (-2..6).flat_map(move |y| (-3..=3).flat_map(move |z| (-3..=3).map(move |x| c.mais([x, y, z])))) }
impl Passeio {
    /// Chamado a cada quadro com o mundo pronto. Devolve uma linha quando para diante do próximo.
    pub fn quadro(&mut self, j: &mut Jogo) -> Option<String> {
        if self.origem.is_none() { self.lista = lista(j); self.n = j.jogador.yaw as usize * 5; let p = j.jogador.pos.map(crate::mundo::floor_i32); self.origem = Some(BlockPos { x: p[0], y: p[1], z: p[2] }); j.bichos.clear(); j.nascem = false; }
        j.bichos.clear(); j.soltos.clear(); j.tempo = 6000; if self.diz.is_some() { if !j.entorno_pronto(1) { return None; } self.espera = 8; return self.diz.take(); } self.espera = self.espera.saturating_sub(1); if self.espera > 0 { return None; } let o = self.origem?;
        while let Some(i) = self.lista.get(self.n).copied() {
            let n = self.n; let (f, k) = (n / COLUNAS, n % COLUNAS); let k = if f % 2 == 0 { k } else { COLUNAS - 1 - k }; let c = o.mais([k as i32 * PASSO, 0, f as i32 * FILEIRA]); if !j.mundo.carregado(c.mais([5, 0, 6])) || !j.mundo.carregado(c.mais([-5, 0, -6])) { j.jogador.pos = [f64::from(c.x), f64::from(c.y), f64::from(c.z)]; j.jogador.antes = j.jogador.pos; return None; }
            self.n += 1; let Some((a, v)) = poe(j, i, c) else { continue }; let q = v[0]; let h = f64::from(q.0.y - c.y) + 0.45;
            if a == Apoio::Teto { j.jogador.pos[2] -= 1.8; j.jogador.antes = j.jogador.pos; } j.jogador.pitch = libm::atan2(1.62 - h, 3.0).to_degrees() as f32; j.posse.inv[4] = i; self.diz = Some(format!("passeio {n} {}:{} {} | {a:?} | {:?}", i.id, i.dano, j.posse.itens.nome(i, &j.mundo.reg), v.iter().map(|q| (id(q.1), meta(q.1))).collect::<Vec<_>>())); return None;
        } None
    }
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn po_linha_e_plantas_viram_bloco() { let mut j = plano(); j.nascem = false; let c = BlockPos { x: 8, y: 4, z: 8 }; for (i, b) in [(331, FIO), (287, 132), (391, 141), (392, 142), (457, 606), (295, TRIGO), (NENUFAR, NENUFAR), (65, 65)] { let v = poe(&mut j, crate::itens::p(i, 0, 1), c).unwrap_or_else(|| panic!("{i} não foi para o chão")).1; assert_eq!(id(v[0].1), b); } }
    use crate::{jogo::testes::plano, malha::{Perto, Saida}};
    /// `FNAF=pacote SAI=arquivo`: põe cada item e escreve as medidas do que apareceu, da caixa de bater e da de mirar.
    #[test]
    #[ignore]
    fn mede_todos() {
        if let Ok(f) = std::env::var("FNAF") { let d = std::fs::read(f).unwrap(); let (m, ..) = crate::fnaf::abre(&d).unwrap(); crate::mobs::guarda(crate::mobs::de_teste(|_, _| {})); crate::fnaf::guarda(m); }
        let mut j = plano(); j.nascem = false; let c = BlockPos { x: 8, y: 4, z: 8 }; let l = lista(&mut j); let mut t = String::new(); let mut perto = Perto::novo();
        for i in l {
            let nome = j.posse.itens.nome(i, &j.mundo.reg); let Some((a, v)) = poe(&mut j, i, c) else { t += &format!("- {}:{} {nome}\n", i.id, i.dano); continue }; let g = &mut j.mundo;
            for y in 0..4 { for z in 0..16 { for x in 0..16 { g.poe(BlockPos { x, y, z }, 0); } } } let fica: Vec<BlockPos> = v.iter().map(|q| q.0).collect(); for p in volta(c).collect::<Vec<_>>() { if !fica.contains(&p) { g.poe(p, 0); } } for q in &v { g.poe(q.0, q.1); }
            let mut s = Saida::default(); let mut m = [9e9f32, 9e9, 9e9, -9e9, -9e9, -9e9]; for y in 0..2 { if perto.copia(g, 0, y + 4, 0) { s = Saida::default(); perto.monta(&g.reg, BlockPos { x: 0, y: y * 16, z: 0 }, &mut s); for q in [&s.solido, &s.recorte, &s.agua, &s.vidro, &s.modelos].into_iter().flatten() { let p = [q.yx & 0xFFFF, q.yx >> 16, q.luz_z & 0xFFFF].map(|v| f32::from(v as u16 as i16) / 256.0); let p = [p[0], p[1] + y as f32 * 16.0, p[2]]; for i in 0..3 { m[i] = m[i].min(p[i]); m[i + 3] = m[i + 3].max(p[i]); } } } }
            let caixa = |bate: bool| { let mut k = [9e9f32, 9e9, 9e9, -9e9, -9e9, -9e9]; for (p, b) in &v { if bate && !g.reg.solido(*b) { continue; } g.reg.medidas(*b, bate, &|d| g.bloco(p.mais(d)), &mut |a, z| for i in 0..3 { let o = [p.x, p.y, p.z][i] as f32; k[i] = k[i].min(o + f32::from(a[i]) / 16.0); k[i + 3] = k[i + 3].max(o + f32::from(z[i]) / 16.0); }); } k };
            let r = |k: [f32; 6]| if k[0] > 1e9 { "nada".into() } else { format!("{:.1} {:.1} {:.1} {:.1} {:.1} {:.1}", (k[0] - 8.0) * 16.0, (k[1] - 4.0) * 16.0, (k[2] - 8.0) * 16.0, (k[3] - 8.0) * 16.0, (k[4] - 4.0) * 16.0, (k[5] - 8.0) * 16.0) };
            t += &format!("{}:{} {nome} | {a:?} | {} | {} | {} | {}\n", i.id, i.dano, v.iter().map(|q| format!("{}:{}@{},{},{}", id(q.1), meta(q.1), q.0.x - 8, q.0.y - 4, q.0.z - 8)).collect::<Vec<_>>().join(" "), r(m), r(caixa(false)), r(caixa(true)));
        }
        std::fs::write(std::env::var("SAI").unwrap(), t).unwrap();
    }
}
