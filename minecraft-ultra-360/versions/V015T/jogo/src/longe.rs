//! Terreno distante: depois dos chunks de verdade, o relevo em peças de 2, 4 e 8 blocos, com a cor média de cada bloco. É a ideia do Distant Horizons, escrita para este motor.
//! Cada peça tem 32 casas de lado: 64, 128 ou 256 blocos. Tudo sai da semente e do que o jogador mudou; não depende de o chunk ter sido visitado.
use crate::{blocos::*, cena::{CANTOS, SOMBRA, VertMundo}, gerador::{self, Coluna, Gerador, MAR}, jogo::Jogo, mundo::Mundo, reserva::Reserva, tex, video::Video};
use alloc::{collections::{BTreeMap, BTreeSet}, vec, vec::Vec};
/// Nível (0 a 2) e posição, em peças daquele nível.
pub type Chave = (u8, i32, i32);
const N: usize = 32; const M: usize = N + 2;
/// Lado de uma peça em chunks.
pub fn lado(n: u8) -> i32 { 4 << n }
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Casa { /// Altura da face de cima, em 1/16 de bloco
    h: i16, cor: u32, /// Cor dos lados perto do topo e mais embaixo
    lado: [u32; 2], /// Copa: de onde até onde; zero é sem árvore
    copa: [i16; 2], folha: u32 }
/// Cor média de cada figura do atlas.
pub struct Cores(Vec<u32>);
impl Cores {
    pub fn nova(atlas: &[u32]) -> Self {
        Self((0..tex::TOTAL).map(|t| { let t = usize::from(t); let (mut s, mut p) = ([0u32; 3], 0); for i in 0..256 { let c = atlas[(t / 32 * 16 + i / 16) * 512 + t % 32 * 16 + i % 16]; if c >> 24 < 128 { continue; } p += 1; for (k, s) in s.iter_mut().enumerate() { *s += c >> (16 - k * 8) & 255; } } let p = p.max(1); 0xFF00_0000 | (s[0] / p) << 16 | (s[1] / p) << 8 | s[2] / p }).collect())
    }
    fn de(&self, t: u16) -> u32 { self.0.get(usize::from(t)).copied().unwrap_or(!0) }
}
fn vezes(a: u32, b: u32) -> u32 { let f = |s: u32| (a >> s & 255) * (b >> s & 255) / 255; 0xFF00_0000 | f(16) << 16 | f(8) << 8 | f(0) }
fn escala(a: u32, k: f32) -> u32 { let f = |s: u32| (((a >> s & 255) as f32 * k) as u32).min(255); 0xFF00_0000 | f(16) << 16 | f(8) << 8 | f(0) }
fn mistura(a: u32, b: u32, k: f32) -> u32 { let f = |s: u32| { let (a, b) = ((a >> s & 255) as f32, (b >> s & 255) as f32); (a + (b - a) * k) as u32 }; 0xFF00_0000 | f(16) << 16 | f(8) << 8 | f(0) }
fn tinta(r: &Registro, e: Estado, b: u8) -> u32 { let t = gerador::bioma(b); match r.de(e).tinta { Tinta::Grama => t.1 | 0xFF00_0000, Tinta::Folha => t.2 | 0xFF00_0000, Tinta::Agua => t.3 | 0xFF00_0000, _ => !0 } }
/// Folha, altura e raio da copa de cada árvore, e se ela afina para cima.
fn arvore(t: u8) -> (Estado, i32, i32, bool) {
    match t { gerador::ABETO | gerador::PINHEIRO => (e(FOLHAS, 1), 8, 2, true), gerador::ABETO_GIGANTE => (e(FOLHAS, 1), 20, 3, true), gerador::BETULA => (e(FOLHAS, 2), 7, 2, false), gerador::BETULA_ALTA => (e(FOLHAS, 2), 10, 2, false), gerador::DA_SELVA => (e(FOLHAS, 3), 8, 2, false), gerador::SELVA_GIGANTE => (e(FOLHAS, 3), 21, 4, false), gerador::MOITA => (e(FOLHAS, 3), 2, 2, false), gerador::ACACIA => (e(161, 0), 7, 3, false), gerador::ESCURO => (e(161, 1), 7, 3, false), gerador::CEREJEIRA => (e(CEREJA_FOLHAS, 0), 8, 4, false), gerador::CARVALHO_GRANDE => (e(FOLHAS, 0), 9, 3, false), gerador::DO_BREJO => (e(FOLHAS, 0), 7, 3, false), _ => (e(FOLHAS, 0), 6, 2, false) }
}
/// Quanto do chão as copas cobrem nas peças grossas, em %, e a árvore que manda no bioma.
fn mata(b: u8) -> (u32, u8) {
    use gerador::*; match b { FLORESTA => (62, CARVALHO), BETULAS => (58, BETULA), BETULAS_ALTAS => (58, BETULA_ALTA), FLORIDA => (40, CARVALHO), ESCURA => (92, ESCURO), TAIGA | TAIGA_NEVADA | ARVOREDO => (48, ABETO), TAIGA_ANTIGA => (62, ABETO_GIGANTE), SELVA => (88, SELVA_GIGANTE), SELVA_RALA => (16, DA_SELVA), SAVANA | SAVANA_ALTA => (12, ACACIA), SAVANA_VENTO => (12, ACACIA), CEREJEIRAS => (55, CEREJEIRA), PANTANO => (18, DO_BREJO), VENTANIA_FLORESTA => (18, ABETO), ARIDO_MATA => (18, CARVALHO), _ => (0, CARVALHO) }
}
/// Uma peça em construção: primeiro mede, um pedaço por vez, e no fim vira vértices.
struct Obra { k: Chave, soma: u32, passo: usize, casas: Vec<Casa>, cols: Vec<Coluna> }
#[derive(Default)]
struct Saida { v: Vec<VertMundo>, /// Nas peças de 2 blocos, onde começa cada um dos 16 chunks
    cortes: [u32; 17], y: [f32; 2] }
impl Obra {
    fn nova(k: Chave, soma: u32) -> Self { Self { k, soma, passo: 0, casas: vec![Casa::default(); M * M], cols: vec![Coluna { alt: 0, bioma: 0 }; M * M] } }
    fn origem(&self) -> (i32, i32) { let l = lado(self.k.0) * 16; (self.k.1 * l, self.k.2 * l) }
    fn casa(&self) -> i32 { 2 << self.k.0 }
    /// Mede um chunk ou uma linha. Verdadeiro quando já dá para montar.
    fn mede(&mut self, g: &Gerador) -> bool {
        let (ox, oz) = self.origem(); let c = self.casa(); let p = self.passo; self.passo += 1;
        if self.k.0 > 0 { let z = p as i32 - 1; for x in 0..M { self.cols[p * M + x] = g.ponto(ox + (x as i32 - 1) * c, oz + z * c); } return self.passo == M; }
        if p < 16 { let (i, j) = (p % 4, p / 4); let q = g.esboco((ox >> 4) + i as i32, (oz >> 4) + j as i32); for z in 0..8 { for x in 0..8 { self.cols[(j * 8 + z + 1) * M + i * 8 + x + 1] = q.cols[z * 32 + x * 2]; } } return false; }
        // a beirada de fora: pontos a cada 4 blocos, e o do meio pela média
        let f = p - 16; let mut antes = None; for i in (0..=N).step_by(2) { let a = i as i32 * 2; let (x, z) = [(a, -4), (a, 64), (-4, a), (64, a)][f]; let q = g.ponto(ox + x, oz + z); let mut poe = |i: usize, q: Coluna| if i < N { let (x, z) = [(i + 1, 0), (i + 1, M - 1), (0, i + 1), (M - 1, i + 1)][f]; self.cols[z * M + x] = q; }; if let Some(b) = antes { let b: Coluna = b; poe(i - 1, Coluna { alt: (b.alt + q.alt) / 2, bioma: b.bioma }); } poe(i, q); antes = Some(q); }
        f == 3
    }
    /// Cores, água, neve, copas e o que o jogador mudou.
    fn pinta(&mut self, m: &Mundo, g: &Gerador, cores: &Cores) {
        let (ox, oz) = self.origem(); let c = self.casa(); let r = &m.reg; let de = |b: Estado, f: usize, bi: u8| vezes(cores.de(r.de(b).tex[f]), tinta(r, b, bi));
        for z in 0..M { for x in 0..M {
            let i = z * M + x; let k = self.cols[i]; let (px, pz) = (ox + (x as i32 - 1) * c, oz + (z as i32 - 1) * c); let viz = |x: usize, z: usize| self.cols[z.min(M - 1) * M + x.min(M - 1)].alt; let ingreme = (viz(x + 1, z) - viz(x.max(1) - 1, z)).abs().max((viz(x, z + 1) - viz(x, z.max(1) - 1)).abs()) >= 2 * c;
            let (b, neve) = g.casca(px, pz, k, ingreme); let mut casa = Casa { h: (self.degrau(k.alt + 1) * 16) as i16, ..Default::default() };
            let terra = matches!(id(b), GRAMA | TERRA); let lados = |b: Estado, topo: u32| { let q = de(b, 2, k.bioma); if terra { [mistura(cores.de(r.de(e(TERRA, 0)).tex[2]), topo, 0.55), cores.de(r.de(e(PEDRA, 0)).tex[2])] } else if id(b) == AREIA { [q, cores.de(r.de(e(if meta(b) == 1 { 179 } else { ARENITO }, 0)).tex[2])] } else if matches!(id(b), BLOCO_NEVE | CASCALHO) { [q, cores.de(r.de(e(PEDRA, 0)).tex[2])] } else { [q, q] } };
            casa.cor = de(b, 1, k.bioma); casa.lado = lados(b, casa.cor); if neve && k.alt >= MAR { let n = cores.de(r.de(e(BLOCO_NEVE, 0)).tex[1]); casa.cor = n; casa.h += 2; casa.lado[0] = mistura(casa.lado[0], n, 0.4); }
            if k.alt < MAR { // a água de perto deixa ver o fundo; aqui ela já sai misturada com ele
                let gelada = matches!(k.bioma, gerador::RIO_GELADO | gerador::OCEANO_GELADO | gerador::NEVADO | gerador::TAIGA_NEVADA | gerador::PRAIA_NEVADA | gerador::ENCOSTA | gerador::ARVOREDO); casa.h = (MAR * 16 + if gelada { 16 } else { 14 }) as i16;
                casa.cor = if gelada { cores.de(r.de(e(GELO, 0)).tex[1]) } else { let a = vezes(cores.de(r.de(e(AGUA, 0)).tex[1]), gerador::bioma(k.bioma).3 | 0xFF00_0000); let luz = 0.8f32.max(1.0 - (MAR - k.alt) as f32 * 0.03) - 0.25; mistura(escala(casa.cor, luz), a, (0.68 + (MAR - k.alt) as f32 * 0.02).min(0.92)) }; casa.lado = [casa.cor; 2];
            } else if self.k.0 > 0 { let (cem, t) = mata(k.bioma); let q = g.acaso(px >> (3 + self.k.0), pz >> (3 + self.k.0)); if q % 100 < cem { let (f, alt, _, _) = arvore(t); let base = casa.h; let alt = (alt - i32::from(q >> 9 & 3 == 0)) * 16; casa.copa = [base, base + alt as i16]; casa.folha = if k.bioma == gerador::TAIGA_NEVADA || k.bioma == gerador::ARVOREDO { mistura(self.folha(r, cores, f, k.bioma), 0xFFFF_FFFF, 0.35) } else { self.folha(r, cores, f, k.bioma) }; } }
            self.casas[i] = casa;
        } }
        let l = lado(self.k.0); let (cx, cz) = (ox >> 4, oz >> 4);
        if self.k.0 == 0 { for j in 0..4 { for i in 0..4 { g.copas(cx + i, cz + j, &mut |x, z, alt, t| {
            let (f, a, raio, fino) = arvore(t); let base = ((alt + 1) * 16) as i16; let (mx, mz) = (x - ox, z - oz); for q in (mz - raio) >> 1..=(mz + raio) >> 1 { for p in (mx - raio) >> 1..=(mx + raio) >> 1 {
                if !(0..N as i32).contains(&p) || !(0..N as i32).contains(&q) { continue; } let (dx, dz) = (p * 2 + 1 - mx, q * 2 + 1 - mz); let d = dx * dx + dz * dz; if d > raio * raio + 1 { continue; } let n = (q as usize + 1) * M + p as usize + 1;
                let baixa = if fino { libm::sqrtf(d as f32) as i32 * a / 5 } else { i32::from(raio > 2 && d * 2 > raio * raio) }; let topo = base + ((a - baixa).max(2) * 16) as i16; let bi = self.cols[n].bioma; if self.casas[n].copa[1] < topo { let folha = self.folha(r, cores, f, bi); self.casas[n].copa = [base + (a.min(9) * 16 / 3) as i16, topo]; self.casas[n].folha = if gerador::neva(bi).is_some_and(|h| alt >= h) { mistura(folha, !0, 0.35) } else { folha }; }
            } }
        }); } } }
        // construções e buracos: em cada casa vale a coluna mais alta que o jogador deixou
        let v = |b: Estado| r.tapa(b) || matches!(r.de(b).forma, Forma::Laje | Forma::Escada | Forma::Liquido) || gerador::eh_folha(b);
        for j in 0..l { for i in 0..l {
            let Some(muda) = m.mudancas.get(&(cx + i, cz + j)) else { continue }; let onde = |p: u16| { let (x, z) = (i * 16 + i32::from(p & 15), j * 16 + i32::from(p >> 4 & 15)); ((z / c + 1) as usize * M + (x / c + 1) as usize, x % c == 0 && z % c == 0) };
            for (p, b) in muda { let (n, certa) = onde(*p); let y = i32::from(p >> 8); let q = &mut self.casas[n]; let cava = !v(*b); if cava && y > self.cols[n].alt && (y - self.cols[n].alt) * 16 < i32::from(q.copa[1]) { q.copa = [0; 2]; }
                if cava && certa && y == self.cols[n].alt { let mut y = y; while y > 1 && muda.get(&((y as u16) << 8 | p & 255)).is_some_and(|b| !v(*b)) { y -= 1; } self.cols[n].alt = y; q.h = ((y + 1) * 16) as i16; let t = r.de(e(if y > 55 { TERRA } else { PEDRA }, 0)).tex[1]; q.cor = cores.de(t); } }
            for (p, b) in muda { let (n, _) = onde(*p); let alto = (i32::from(p >> 8) + 1) * 16; if v(*b) && alto > i32::from(self.casas[n].h) { let bi = self.cols[n].bioma; let topo = de(*b, 1, bi); let q = &mut self.casas[n]; q.h = alto as i16; q.cor = topo; q.lado = [de(*b, 2, bi); 2]; if q.copa[1] <= q.h { q.copa = [0; 2]; } } }
        } }
    }
    /// Nas peças grossas o relevo sobe de 2 em 2 ou de 4 em 4: menos paredes. A beira da água fica no lugar.
    fn degrau(&self, h: i32) -> i32 { let q = 1 << self.k.0; let m = MAR + 1; if h <= m { h } else { m + ((h - m + q / 2) / q * q).max(1) } }
    fn folha(&self, r: &Registro, cores: &Cores, f: Estado, b: u8) -> u32 { let t = match f { x if x == e(FOLHAS, 1) => 0xFF61_9961, x if x == e(FOLHAS, 2) => 0xFF80_A755, _ => tinta(r, f, b) }; escala(vezes(cores.de(r.de(f).tex[1]), t), 0.86) }
    fn monta(&self) -> Saida {
        let mut s = Saida { y: [f32::MAX, 0.0], ..Default::default() }; for q in &self.casas { s.y[0] = s.y[0].min(f32::from(q.h) / 16.0); s.y[1] = s.y[1].max(f32::from(q.h.max(q.copa[1])) / 16.0); } s.y[0] -= 24.0;
        if self.k.0 > 0 { self.parte([0, 0], N, &mut s.v); return s; } for i in 0..16 { s.cortes[i] = s.v.len() as u32; self.parte([i % 4 * 8, i / 4 * 8], 8, &mut s.v); } s.cortes[16] = s.v.len() as u32; s
    }
    /// Um quadrado de casas. Faces iguais e vizinhas viram uma só.
    fn parte(&self, [x0, z0]: [usize; 2], n: usize, v: &mut Vec<VertMundo>) {
        let c = self.casa() * 16; let casa = |x: i32, z: i32| &self.casas[((z + 1) * M as i32 + x + 1) as usize]; let (x0, z0, n) = (x0 as i32, z0 as i32, n as i32);
        let mut caixa = |f: usize, a: [i32; 3], b: [i32; 3], cor: u32| { let cor = escala(cor, SOMBRA[f]); for q in CANTOS[f] { v.push(VertMundo::novo(core::array::from_fn(|i| if q[i] == 0 { a[i] } else { b[i] }), BRANCO, [0, 255], cor)); } };
        // de cima: o chão, menos o que as copas em volta tapam, e as copas
        for copa in [false, true] {
            let topo = |x: i32, z: i32| -> Option<(i16, u32)> { let q = casa(x, z); if copa { (q.copa[1] > 0).then_some((q.copa[1], q.folha)) } else { let some = self.k.0 > 0 && q.copa[1] > 0 && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|d| casa(x + d.0, z + d.1).copa[1] > q.h); (!some).then_some((q.h, q.cor)) } };
            let mut feito = [0u32; N]; for z in 0..n { let mut x = 0; while x < n { if feito[z as usize] >> x & 1 != 0 { x += 1; continue; } let Some(t) = topo(x0 + x, z0 + z) else { x += 1; continue }; let livre = |f: &[u32; N], x: i32, z: i32| f[z as usize] >> x & 1 == 0 && topo(x0 + x, z0 + z) == Some(t); let mut l = 1; while x + l < n && livre(&feito, x + l, z) { l += 1; } let mut a = 1; while z + a < n && (x..x + l).all(|x| livre(&feito, x, z + a)) { a += 1; }
                for z in z..z + a { feito[z as usize] |= (((1u64 << l) - 1) as u32) << x; } let h = i32::from(t.0); caixa(1, [(x0 + x) * c, h - 1, (z0 + z) * c], [(x0 + x + l) * c, h, (z0 + z + a) * c], t.1); x += l; } }
        }
        // dos lados, uma direção por vez, correndo ao longo da parede
        for (f, (dx, dz)) in [(2, (0, -1)), (3, (0, 1)), (4, (-1, 0)), (5, (1, 0))] { for fila in 0..n {
            let mut abertas: [Option<(i32, i32, i32, u32)>; 3] = [None; 3]; let mut fecha = |q: (i32, i32, i32, u32), ate: i32| { let (de, y0, y1, cor) = q; let (a, b) = if dx == 0 { ([(x0 + de) * c, y0, (z0 + fila) * c], [(x0 + ate) * c, y1, (z0 + fila + 1) * c]) } else { ([(x0 + fila) * c, y0, (z0 + de) * c], [(x0 + fila + 1) * c, y1, (z0 + ate) * c]) }; caixa(f, a, b, cor); };
            for i in 0..=n {
                let mut novas = [None; 3]; if i < n { let (x, z) = if dx == 0 { (x0 + i, z0 + fila) } else { (x0 + fila, z0 + i) }; let (q, w) = (casa(x, z), casa(x + dx, z + dz)); let fora = !(0..N as i32).contains(&(x + dx)) || !(0..N as i32).contains(&(z + dz));
                    // na beirada da peça a parede desce um pouco mais, para não abrir fresta com a peça ao lado
                    let (h, mut ate) = (i32::from(q.h), i32::from(w.h)); if fora { ate = ate.min(h) - c; } if ate < h { let meio = if h - ate <= 80 { ate } else { h - 48 }; novas[0] = Some((meio, h, q.lado[0])); if ate < meio { novas[1] = Some((ate, meio, q.lado[1])); } }
                    // a água dos chunks de verdade é transparente: sem esta parede, por baixo da distante se via o céu
                    if self.k.0 == 0 && h == MAR * 16 + 14 && fila == if dx + dz < 0 { 0 } else { n - 1 } { novas[0] = Some((h - 384, h, escala(q.lado[0], 0.8))); novas[1] = None; }
                    if q.copa[1] > 0 { let (a, b) = (i32::from(q.copa[0]), i32::from(q.copa[1])); let a = if !fora && w.copa[1] > 0 && i32::from(w.copa[0]) <= a + 16 { a.max(i32::from(w.copa[1])) } else { a }; if a < b { novas[2] = Some((a, b, q.folha)); } } }
                for k in 0..3 { match (abertas[k], novas[k]) { (Some(a), Some(b)) if (a.1, a.2, a.3) == b => {} (a, b) => { if let Some(a) = a { fecha(a, i); } abertas[k] = b.map(|b| (i, b.0, b.1, b.2)); } } }
            }
        } }
    }
}
/// O meio de uma casa toda branca do atlas, nas unidades de `VertMundo`.
const BRANCO: [i32; 2] = [(tex::BRANCO as i32 % 32 * 16 + 8) * 8, (tex::BRANCO as i32 / 32 * 16 + 8) * 8];
struct Peca { p: u32, n: u32, cortes: [u32; 17], y: [f32; 2], soma: u32, nasceu: u32 }
/// Onde estão as peças e o que falta fazer.
pub struct Longe { base: *mut u8, pub reserva: Reserva, cores: Cores, pecas: BTreeMap<Chave, Peca>, quer: BTreeSet<Chave>, fila: Vec<Chave>, somas: BTreeMap<Chave, u32>, obra: Option<Obra>, centro: Option<[i32; 5]>, pub cheio: bool, pub feitas: u32 }
/// Um desenho: onde começa, quantos vértices, deslocamento e quanto falta para surgir.
pub struct Traco { pub p: u32, pub n: u32, pub o: [f32; 3], pub surge: f32 }
impl Longe {
    pub fn novo(base: *mut u8, total: u32, cores: Cores) -> Self { Self { base, reserva: Reserva::nova(total), cores, pecas: BTreeMap::new(), quer: BTreeSet::new(), fila: Vec::new(), somas: BTreeMap::new(), obra: None, centro: None, cheio: false, feitas: 0 } }
    pub fn base(&self) -> *mut u8 { self.base }
    /// Esquece tudo, para trocar de mundo ou desligar.
    pub fn limpa(&mut self) { for (_, p) in core::mem::take(&mut self.pecas) { if p.n > 0 { self.reserva.solta(p.p, p.n * 16); } } self.quer.clear(); self.fila.clear(); self.obra = None; self.centro = None; self.cheio = false; }
    fn planeja(&mut self, j: &Jogo, [cx, cz, raio, alcance, detalhe]: [i32; 5]) {
        // distância em chunks até o ponto mais perto da peça
        let dist = |k: Chave| { let l = lado(k.0); let f = |c: i32, k: i32| (k * l - c).max(c - (k * l + l - 1)).max(0); let (x, z) = (f(cx, k.1), f(cz, k.2)); x * x + z * z };
        let fino = (raio + 3).max([10, 16, 24][detalhe as usize]); let medio = (fino + 4).max([20, 32, 48][detalhe as usize]); self.quer.clear(); self.cheio = false; let mut pilha: Vec<Chave> = Vec::new(); let r = alcance / 16 + 1; let (rx, rz) = (cx.div_euclid(16), cz.div_euclid(16)); for z in rz - r..=rz + r { for x in rx - r..=rx + r { pilha.push((2, x, z)); } }
        while let Some(k) = pilha.pop() { let d = dist(k); if d >= alcance * alcance { continue; } let limite = [0, fino, medio][usize::from(k.0)]; if k.0 > 0 && d < limite * limite { for i in 0..4 { pilha.push((k.0 - 1, k.1 * 2 + (i & 1), k.2 * 2 + (i >> 1))); } }
            // toda dentro dos chunks de verdade: não há o que mostrar
            else { let l = lado(k.0); let f = |c: i32, k: i32| (k * l + l - c).abs().max((c - k * l).abs()); let (x, z) = (f(cx, k.1), f(cz, k.2)); if x * x + z * z > (raio - 2) * (raio - 2) { self.quer.insert(k); } } }
        self.somas.clear(); for ((x, z), m) in &j.mundo.mudancas { let k = (0..3u8).map(|n| (n, x.div_euclid(lado(n)), z.div_euclid(lado(n)))).find(|k| self.quer.contains(k)); if let Some(k) = k { *self.somas.entry(k).or_default() += m.len() as u32; } }
        self.fila = self.quer.iter().copied().filter(|k| self.pecas.get(k).is_none_or(|p| p.soma != self.somas.get(k).copied().unwrap_or(0))).collect(); self.fila.sort_unstable_by_key(|k| core::cmp::Reverse(dist(*k))); if self.obra.as_ref().is_some_and(|o| !self.quer.contains(&o.k)) { self.obra = None; } self.varre();
    }
    fn dentro(a: Chave, b: Chave) -> bool { a.0 >= b.0 && b.1 >> (a.0 - b.0) == a.1 && b.2 >> (a.0 - b.0) == a.2 }
    /// Solta peças antigas quando as novas que ficam no lugar delas já existem.
    fn varre(&mut self) { let fora: Vec<Chave> = self.pecas.keys().copied().filter(|k| !self.quer.contains(k) && !self.fila.iter().any(|q| !self.pecas.contains_key(q) && (Self::dentro(*k, *q) || Self::dentro(*q, *k)))).collect(); for k in fora { if let Some(p) = self.pecas.remove(&k) && p.n > 0 { self.reserva.solta(p.p, p.n * 16); } } }
    /// Trabalha enquanto houver tempo. Verdadeiro quando não falta nada.
    pub fn passo(&mut self, j: &Jogo, vd: &Video, tem: &mut impl FnMut() -> bool) -> bool {
        self.reserva.vira_quadro(); let (cx, cz) = j.chunk_atual(); let c = [cx, cz, j.raio, i32::from(vd.longe), i32::from(vd.detalhe.min(2))]; if self.centro != Some(c) { self.centro = Some(c); self.planeja(j, c); }
        while tem() && !self.cheio {
            if self.obra.is_none() { let Some(k) = self.fila.pop() else { return true }; self.obra = Some(Obra::nova(k, self.somas.get(&k).copied().unwrap_or(0))); }
            let Some(o) = &mut self.obra else { break }; if !o.mede(&j.ger) { continue; } let mut o = self.obra.take().unwrap(); o.pinta(&j.mundo, &j.ger, &self.cores); let s = o.monta(); let n = s.v.len() as u32;
            let p = if n == 0 { 0 } else if let Some(p) = self.reserva.pega(n * 16) { p } else { self.cheio = true; break }; if n > 0 { unsafe { core::ptr::copy_nonoverlapping(s.v.as_ptr().cast(), self.base.add(p as usize), n as usize * 16); } }
            let velha = self.pecas.insert(o.k, Peca { p, n, cortes: s.cortes, y: s.y, soma: o.soma, nasceu: crate::brilho::hora() }); if let Some(v) = velha { if v.n > 0 { self.reserva.solta(v.p, v.n * 16); } if let Some(p) = self.pecas.get_mut(&o.k) { p.nasceu = v.nasceu; } } self.feitas += 1; self.varre();
        }
        false
    }
    fn traca(&self, k: Chave, p: &Peca, olho: [f64; 3], ve: &impl Fn([f32; 3], [f32; 3]) -> bool, perto: &impl Fn(i32, i32) -> bool, raio: i32, f: &mut impl FnMut(Traco)) {
        let l = lado(k.0); let (cx, cz) = (k.1 * l, k.2 * l); let o = [(f64::from(cx * 16) - olho[0]) as f32, -olho[1] as f32, (f64::from(cz * 16) - olho[2]) as f32]; let t = (l * 16) as f32; if p.n == 0 || !ve([o[0], o[1] + p.y[0], o[2]], [o[0] + t, o[1] + p.y[1], o[2] + t]) { return; }
        let surge = (1.0 - crate::brilho::hora().wrapping_sub(p.nasceu) as f32 / 900.0).clamp(0.0, 1.0); let m = |v: f32| v.max(-v - t).max(0.0); let (dx, dz) = (m(o[0]), m(o[2])); let r = (raio as f32 + 2.0) * 16.0; if k.0 > 0 || dx * dx + dz * dz > r * r { f(Traco { p: p.p, n: p.n, o, surge }); return; }
        // perto da divisa: só os chunks que ainda não têm malha de verdade; os da beirada vão também, dois blocos abaixo, para tapar frestas
        let tipo = |i: usize| { let (x, z) = (cx + i as i32 % 4, cz + i as i32 / 4); if !perto(x, z) { 1 } else if (-1..=1).any(|j| (-1..=1).any(|i| !perto(x + i, z + j))) { 2 } else { 0 } };
        let mut i = 0; while i < 16 { let t = tipo(i); let mut a = i + 1; while a < 16 && tipo(a) == t { a += 1; } let (de, ate) = (p.cortes[i], p.cortes[a]); if t > 0 && ate > de { f(Traco { p: p.p + de * 16, n: ate - de, o: if t == 2 { [o[0], o[1] - 2.0, o[2]] } else { o }, surge }); } i = a; }
    }
    /// Entrega o que desenhar. Onde a peça certa ainda não ficou pronta, valem as antigas que cobrem o lugar.
    pub fn tracos(&self, olho: [f64; 3], ve: impl Fn([f32; 3], [f32; 3]) -> bool, perto: impl Fn(i32, i32) -> bool, raio: i32, f: &mut impl FnMut(Traco)) {
        let mut raizes: Vec<Chave> = self.quer.iter().chain(self.pecas.keys()).map(|k| (2, k.1 >> (2 - k.0), k.2 >> (2 - k.0))).collect(); raizes.sort_unstable(); raizes.dedup(); let mut pilha = raizes;
        while let Some(k) = pilha.pop() {
            let tem = self.pecas.get(&k); let filhos = |v: &mut Vec<Chave>| if k.0 > 0 { for i in 0..4 { v.push((k.0 - 1, k.1 * 2 + (i & 1), k.2 * 2 + (i >> 1))); } };
            match tem { Some(p) if self.quer.contains(&k) || self.fila.iter().chain(self.obra.iter().map(|o| &o.k)).any(|q| q.0 < k.0 && Self::dentro(k, *q) && !self.pecas.contains_key(q)) => self.traca(k, p, olho, &ve, &perto, raio, f), _ => filhos(&mut pilha) }
        }
    }
}
#[cfg(test)]
mod testes {
    use super::*;
    fn tudo(d: u8, longe: u8) -> (Jogo, Longe, Vec<u8>) {
        let mut j = Jogo::novo(360); j.raio = 4; let mut m = vec![0u8; 24 << 20]; let mut l = Longe::novo(m.as_mut_ptr(), 24 << 20, Cores::nova(&vec![!0; 512 * tex::ALTO])); let vd = Video { longe, detalhe: d, ..Default::default() }; j.jogador.pos = [40.0, 80.0, -30.0]; while !l.passo(&j, &vd, &mut || true) { if l.cheio { break; } } (j, l, m)
    }
    /// Cada chunk do alcance é coberto uma vez, e o miolo fica com os chunks de verdade.
    #[test]
    fn cobre_tudo_uma_vez() {
        for (d, longe) in [(0, 32), (1, 32), (2, 24)] { let (mut j, mut l, _m) = tudo(d, longe); let conta = |l: &Longe| { let mut c: BTreeMap<(i32, i32), u32> = BTreeMap::new(); for k in l.pecas.keys() { let t = lado(k.0); for z in 0..t { for x in 0..t { *c.entry((k.1 * t + x, k.2 * t + z)).or_default() += 1; } } } c }; let c = conta(&l); let r = i32::from(longe); assert!(c.values().all(|v| *v == 1)); let (cx, cz) = j.chunk_atual();
            for z in -r + 1..r { for x in -r + 1..r { let q = x * x + z * z; if q > j.raio * j.raio && q < (r - 1) * (r - 1) { assert!(c.contains_key(&(cx + x, cz + z)), "{x} {z}"); } } }
            // andar troca as peças sem deixar sobra, e no meio da troca o que era visto continua coberto
            j.jogador.pos[0] += 200.0; let vd = Video { longe, detalhe: d, ..Default::default() }; let mut n = 0; while !l.passo(&j, &vd, &mut || { n += 1; n % 4 != 0 }) {} assert!(conta(&l).values().all(|v| *v == 1)); let mut t = 0; l.tracos([240.0, 80.0, -30.0], |_, _| true, |_, _| false, 4, &mut |q| t += q.n); assert_eq!(t, l.pecas.values().map(|p| p.n).sum::<u32>()); }
    }
    #[test]
    fn mostra_o_que_o_jogador_construiu() {
        let (mut j, mut l, m) = tudo(1, 24); let alto = |l: &Longe, m: &[u8], k: Chave| { let p = &l.pecas[&k]; (0..p.n as usize).map(|i| i16::from_ne_bytes([m[p.p as usize + i * 16 + if cfg!(target_endian = "little") { 2 } else { 0 }], m[p.p as usize + i * 16 + if cfg!(target_endian = "little") { 3 } else { 1 }]])).max().unwrap() };
        let k = *l.quer.iter().find(|k| k.0 == 0).unwrap(); let antes = alto(&l, &m, k); let torre = 240u16; j.mundo.mudancas.entry((k.1 * 4 + 1, k.2 * 4 + 1)).or_default().insert(torre << 8 | 0x44, e(PEDRA, 0)); l.centro = None; let vd = Video { longe: 24, detalhe: 1, ..Default::default() }; while !l.passo(&j, &vd, &mut || true) {} assert!(antes < 3000); assert_eq!(alto(&l, &m, k), 241 * 16);
    }
    /// `cargo test medidas_do_longe -- --ignored --nocapture`
    #[test] #[ignore]
    fn medidas_do_longe() { for (d, longe) in [(0, 32), (1, 32), (2, 32), (1, 64), (2, 64)] { let t = std::time::Instant::now(); let (_, l, _m) = tudo(d, longe); std::println!("detalhe {d}, {longe} chunks, cheio {}: {} pecas, {} vertices, {} KiB, {:?}", l.cheio, l.pecas.len(), l.pecas.values().map(|p| p.n).sum::<u32>(), l.reserva.usado / 1024, t.elapsed()); } }
}
