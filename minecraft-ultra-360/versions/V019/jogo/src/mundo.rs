//! Chunks 16x384x16, de y -64 a 319, em seções de 16 de altura, com luz do céu e dos blocos. Só o que o jogador mudou é salvo; o resto a semente refaz.
use crate::blocos::{DIR, Estado, Registro, id, meta};
use alloc::{boxed::Box, collections::{BTreeMap, BTreeSet, VecDeque}, vec::Vec};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockPos { pub x: i32, pub y: i32, pub z: i32 }
impl BlockPos { pub fn mais(self, d: [i32; 3]) -> Self { Self { x: self.x + d[0], y: self.y + d[1], z: self.z + d[2] } } }
/// Fundo e teto do mundo, como no Minecraft recente, e quantas seções de 16 cabem entre eles.
pub const FUNDO: i32 = -64; pub const TETO: i32 = 320; pub const SECOES: usize = 24;
/// Todas as seções marcadas para refazer, e nenhum bit além delas: um que sobre nunca é apagado e o chunk parece sempre por fazer.
pub const TODAS: u32 = (1 << SECOES) - 1;
/// Número da seção de uma altura. Abaixo do fundo dá um número enorme, que não existe.
pub const fn secao(y: i32) -> usize { ((y - FUNDO) >> 4) as usize }
/// Posição de um bloco dentro do chunk, num número só, e de volta: x, y, z.
pub const fn chave(x: i32, y: i32, z: i32) -> u32 { ((y - FUNDO) << 8 | (z & 15) << 4 | (x & 15)) as u32 }
pub const fn de_chave(p: u32) -> [i32; 3] { [(p & 15) as i32, (p >> 8) as i32 + FUNDO, (p >> 4 & 15) as i32] }
/// `Mth.floor`, como em `jmath.rs` do Horizon.
pub fn floor_i32(v: f64) -> i32 { let t = v as i32; t.saturating_sub(i32::from(v < f64::from(t))) }
pub struct Secao { pub b: [Estado; 4096], /// céu nos 4 bits de baixo, blocos nos de cima
    pub luz: [u8; 4096], pub cheios: u16 }
impl Secao { fn nova() -> Box<Self> { let mut b: Box<Self> = unsafe { Box::new_zeroed().assume_init() }; b.luz = [15; 4096]; b } }
pub struct Chunk { pub x: i32, pub z: i32, /// Sem buracos: acima da última é tudo ar com sol.
    pub s: Vec<Box<Secao>>, pub bioma: [u8; 256], pub iluminado: bool, /// Uma marca por seção cuja malha precisa ser refeita
    pub sujo: u32, /// Seções cuja malha está sendo feita em outra linha
    pub fazendo: u32, /// A luz de dentro já está pronta: falta só costurar com os vizinhos
    pub meia: bool, /// Geradores de criaturas que nasceram com o mundo
    pub gaiolas: Vec<[i32; 3]> }
pub const fn indice(x: i32, y: i32, z: i32) -> usize { ((y & 15) << 8 | (z & 15) << 4 | (x & 15)) as usize }
impl Chunk {
    pub fn novo(x: i32, z: i32) -> Self { Self { x, z, s: Vec::new(), bioma: [0; 256], iluminado: false, sujo: TODAS, fazendo: 0, meia: false, gaiolas: Vec::new() } }
    pub fn bloco(&self, x: i32, y: i32, z: i32) -> Estado { self.s.get(secao(y)).map_or(0, |s| s.b[indice(x, y, z)]) }
    pub fn poe(&mut self, x: i32, y: i32, z: i32, e: Estado) {
        if !(FUNDO..TETO).contains(&y) { return; }
        let n = secao(y);
        if self.s.len() <= n { if e == 0 { return; } while self.s.len() <= n { self.s.push(Secao::nova()); } }
        let s = &mut self.s[n]; let v = &mut s.b[indice(x, y, z)];
        s.cheios = s.cheios + u16::from(e != 0) - u16::from(*v != 0); *v = e;
    }
    /// Camadas inteiras de um bloco só, de `a` até antes de `b`, num chunk ainda vazio.
    pub fn enche(&mut self, a: i32, b: i32, e: Estado) { for y in a..b { let n = secao(y); while self.s.len() <= n { self.s.push(Secao::nova()); } let s = &mut self.s[n]; let i = ((y & 15) << 8) as usize; s.b[i..i + 256].fill(e); s.cheios += 256; } }
    pub fn luz(&self, x: i32, y: i32, z: i32) -> u8 { if y < FUNDO { return 0; } self.s.get(secao(y)).map_or(15, |s| s.luz[indice(x, y, z)]) }
    /// Primeira altura acima do bloco mais alto.
    pub fn topo(&self, x: i32, z: i32) -> i32 { (FUNDO..self.ceu()).rev().find(|y| self.bloco(x, *y, z) != 0).map_or(FUNDO, |y| y + 1) }
    /// Altura em que acabam as seções guardadas.
    pub fn ceu(&self) -> i32 { FUNDO + self.s.len() as i32 * 16 }
}
const LADO: i32 = 32;
pub struct Mundo {
    pub reg: Registro, /// Caixas dos botes vazios: dá para ficar em cima deles
    pub barcos: Vec<[f64; 6]>, pub semente: i64, chunks: Vec<Option<Box<Chunk>>>,
    /// Por chunk: posição (`chave`) e estado.
    /// Regiões de 8x8 chunks que mudaram desde a última gravação, e as que já têm arquivo
    pub sujas: BTreeSet<(i32, i32)>, pub gravadas: BTreeSet<(i32, i32)>,
    pub mudancas: BTreeMap<(i32, i32), BTreeMap<u32, Estado>>,
    fila: VecDeque<(BlockPos, u8)>,
    /// Blocos que mudaram e avisam os vizinhos no próximo tick, com o que havia antes.
    pub avisos: Vec<(BlockPos, Estado)>, /// Avisam os vizinhos sem ter mudado
    pub toques: Vec<BlockPos>, /// Número guardado por bloco: força do comparador, nota, trava
    pub dados: BTreeMap<BlockPos, u8>,
    /// Blocos dos mods que passam da própria célula: a busca por célula não os acharia.
    largos: BTreeSet<BlockPos>,
}
impl Mundo {
    pub fn novo(semente: i64) -> Self { Self { reg: Registro::novo(), barcos: Vec::new(), semente, chunks: (0..LADO * LADO).map(|_| None).collect(), mudancas: BTreeMap::new(), sujas: BTreeSet::new(), gravadas: BTreeSet::new(), fila: VecDeque::new(), avisos: Vec::new(), toques: Vec::new(), dados: BTreeMap::new(), largos: BTreeSet::new() } }
    fn vaga(x: i32, z: i32) -> usize { ((z & (LADO - 1)) * LADO + (x & (LADO - 1))) as usize }
    pub fn chunk(&self, x: i32, z: i32) -> Option<&Chunk> { self.chunks[Self::vaga(x, z)].as_deref().filter(|c| c.x == x && c.z == z) }
    pub fn chunk_mut(&mut self, x: i32, z: i32) -> Option<&mut Chunk> { self.chunks[Self::vaga(x, z)].as_deref_mut().filter(|c| c.x == x && c.z == z) }
    pub fn todos(&self) -> impl Iterator<Item = &Chunk> { self.chunks.iter().filter_map(|c| c.as_deref()) }
    /// Guarda um chunk recém-gerado, já com as mudanças do jogador e o sol direto.
    pub fn recebe(&mut self, mut c: Box<Chunk>) {
        if let Some(m) = self.mudancas.get(&(c.x, c.z)) { for (p, e) in m { let [x, y, z] = de_chave(*p); c.poe(x, y, z, *e); if self.reg.de(*e).forma == crate::blocos::Forma::Outra && crate::fnaf::largo(*e) { self.largos.insert(BlockPos { x: c.x * 16 + x, y, z: c.z * 16 + z }); } } }
        let n = c.ceu();
        for z in 0..16 { for x in 0..16 {
            let mut l = 15u8;
            for y in (FUNDO..n).rev() { let i = indice(x, y, z); let s = &mut c.s[secao(y)]; let o = self.reg.opaco(s.b[i]); l = l.saturating_sub(o); s.luz[i] = l; }
        } }
        let v = Self::vaga(c.x, c.z); self.chunks[v] = Some(c);
    }
    /// Prepara um chunk sem vizinhos: mudanças do jogador, sol e luz de dentro. É o que as linhas de trabalho fazem.
    pub fn sozinho(&mut self, c: Box<Chunk>) -> Box<Chunk> { let (x, z) = (c.x, c.z); self.recebe(c); self.ilumina(x, z); self.largos.clear(); let mut c = self.chunks[Self::vaga(x, z)].take().unwrap(); c.iluminado = false; c.meia = true; c.sujo = TODAS; c }
    /// Guarda um chunk que veio de `sozinho`.
    pub fn aceita(&mut self, c: Box<Chunk>) {
        if let Some(m) = self.mudancas.get(&(c.x, c.z)) { for (p, e) in m { let [x, y, z] = de_chave(*p); if self.reg.de(*e).forma == crate::blocos::Forma::Outra && crate::fnaf::largo(*e) { self.largos.insert(BlockPos { x: c.x * 16 + x, y, z: c.z * 16 + z }); } } }
        let v = Self::vaga(c.x, c.z); self.chunks[v] = Some(c);
    }
    /// Passa a luz entre um chunk pronto por dentro e os quatro que encostam nele.
    fn costura(&mut self, cx: i32, cz: i32) {
        let mut l: [Vec<BlockPos>; 2] = Default::default(); let Some(c) = self.chunk(cx, cz) else { return };
        for v in &DIR[2..] {
            let Some(d) = self.chunk(cx + v[0], cz + v[2]) else { continue }; let n = c.s.len().max(d.s.len());
            for s in 0..n { let (a, b) = (c.s.get(s), d.s.get(s)); for k in 0..256 {
                let (y, i) = (k >> 4, k & 15); let (p, q) = match (v[0], v[2]) { (-1, _) => ([0, i], [15, i]), (1, _) => ([15, i], [0, i]), (_, -1) => ([i, 0], [i, 15]), _ => ([i, 15], [i, 0]) }; let f = |s: Option<&Box<Secao>>, p: [usize; 2]| s.map_or((0, 15), |s| { let k = y << 8 | p[1] << 4 | p[0]; (s.b[k], s.luz[k]) });
                let (a, b) = (f(a, p), f(b, q)); if a.1 == b.1 { continue; } let onde = |x: i32, z: i32, p: [usize; 2]| BlockPos { x: x * 16 + p[0] as i32, y: FUNDO + (s * 16 + y) as i32, z: z * 16 + p[1] as i32 };
                for (e, l) in l.iter_mut().enumerate() { let (m, w) = (a.1 >> (e * 4) & 15, b.1 >> (e * 4) & 15); if m > w + 1 && self.reg.opaco(b.0) < 15 { l.push(onde(cx, cz, p)); } else if w > m + 1 && d.iluminado && self.reg.opaco(a.0) < 15 { l.push(onde(cx + v[0], cz + v[2], q)); } }
            } }
        }
        for (e, l) in l.into_iter().enumerate() { for p in l { self.fila.push_back((p, 0)); } self.espalha(e == 0); }
    }
    pub fn solta(&mut self, x: i32, z: i32) -> Option<Box<Chunk>> { self.chunk(x, z)?; self.largos.retain(|p| (p.x >> 4, p.z >> 4) != (x, z)); self.chunks[Self::vaga(x, z)].take() }
    pub fn vizinhos(&self, x: i32, z: i32, f: impl Fn(&Chunk) -> bool) -> bool { (-1..=1).all(|j| (-1..=1).all(|i| self.chunk(x + i, z + j).is_some_and(&f))) }

    pub fn bloco(&self, p: BlockPos) -> Estado { self.chunk(p.x >> 4, p.z >> 4).map_or(0, |c| c.bloco(p.x & 15, p.y, p.z & 15)) }
    pub fn carregado(&self, p: BlockPos) -> bool { self.chunk(p.x >> 4, p.z >> 4).is_some() }
    pub fn luz(&self, p: BlockPos) -> u8 { self.chunk(p.x >> 4, p.z >> 4).map_or(15, |c| c.luz(p.x & 15, p.y, p.z & 15)) }
    fn canal(&self, p: BlockPos, ceu: bool) -> u8 { let l = self.luz(p); if ceu { l & 15 } else { l >> 4 } }
    fn poe_luz(&mut self, p: BlockPos, ceu: bool, v: u8) {
        let Some(c) = self.chunk_mut(p.x >> 4, p.z >> 4) else { return };
        let Some(s) = c.s.get_mut(secao(p.y)) else { return };
        let l = &mut s.luz[indice(p.x, p.y, p.z)]; *l = if ceu { *l & 0xF0 | v } else { *l & 15 | v << 4 };
        self.suja(p);
    }
    /// Refaz a malha da seção e das vizinhas que encostam no bloco.
    fn suja(&mut self, p: BlockPos) {
        let e = |v: i32| (if v & 15 == 0 { -1 } else { 0 })..=(if v & 15 == 15 { 1 } else { 0 });
        for j in e(p.z) { for i in e(p.x) { for k in e(p.y) { let n = (p.y - FUNDO >> 4) + k; if (0..SECOES as i32).contains(&n) && let Some(c) = self.chunk_mut((p.x >> 4) + i, (p.z >> 4) + j) { c.sujo |= 1 << n; } } } }
    }
    fn dentro(&self, p: BlockPos) -> bool { p.y >= FUNDO && self.chunk(p.x >> 4, p.z >> 4).is_some_and(|c| p.y < c.ceu()) }
    fn espalha(&mut self, ceu: bool) {
        while let Some((p, _)) = self.fila.pop_front() {
            let l = self.canal(p, ceu); if l <= 1 { continue; }
            for (d, v) in DIR.iter().enumerate() {
                let q = p.mais(*v); if !self.dentro(q) { continue; }
                let o = self.reg.opaco(self.bloco(q));
                let n = if ceu && d == 0 && l == 15 && o == 0 { 15 } else { l.saturating_sub(o.max(1)) };
                if n > self.canal(q, ceu) { self.poe_luz(q, ceu, n); self.fila.push_back((q, 0)); }
            }
        }
    }
    fn apaga(&mut self, p: BlockPos, ceu: bool) {
        let mut fica = Vec::new(); let l = self.canal(p, ceu); self.poe_luz(p, ceu, 0); self.fila.push_back((p, l));
        while let Some((p, l)) = self.fila.pop_front() {
            for (d, v) in DIR.iter().enumerate() {
                let q = p.mais(*v); if !self.dentro(q) { if ceu && l > 0 { fica.push(q); } continue; }
                let n = self.canal(q, ceu); if n == 0 { continue; }
                if n < l || ceu && d == 0 && l == 15 && n == 15 { self.poe_luz(q, ceu, 0); self.fila.push_back((q, n)); if !ceu { let f = self.reg.luz(self.bloco(q)); if f > 0 { self.poe_luz(q, false, f); fica.push(q); } } } else { fica.push(q); }
            }
        }
        for p in fica { self.fila.push_back((p, 0)); }
        self.espalha(ceu);
    }
    /// Espalha a luz de um chunk novo. Precisa dos oito vizinhos gerados.
    pub fn ilumina(&mut self, cx: i32, cz: i32) {
        let Some(c) = self.chunk(cx, cz) else { return }; if c.meia { self.costura(cx, cz); if let Some(c) = self.chunk_mut(cx, cz) { c.iluminado = true; c.meia = false; } return; }
        let n = c.ceu(); let (mut sol, mut fogo) = (Vec::new(), Vec::new());
        for y in FUNDO..n { for z in 0..16 { for x in 0..16 {
            let l = c.luz(x, y, z) & 15; let p = BlockPos { x: cx * 16 + x, y, z: cz * 16 + z };
            if self.reg.luz(c.bloco(x, y, z)) > 0 { fogo.push(p); }
            if l < 2 { continue; }
            // só interessa quem tem ao lado um lugar mais escuro que deixe a luz passar
            for v in &DIR[2..] {
                let (i, j) = (x + v[0], z + v[2]);
                let (b, m) = if (0..16).contains(&i) && (0..16).contains(&j) { (c.bloco(i, y, j), c.luz(i, y, j)) } else { let q = p.mais(*v); (self.bloco(q), self.luz(q)) };
                if (m & 15) + 1 < l && self.reg.opaco(b) < 15 { sol.push(p); break; }
            }
        } } }
        for p in sol { self.fila.push_back((p, 0)); }
        self.espalha(true);
        for p in fogo { let l = self.reg.luz(self.bloco(p)); if l > self.canal(p, false) { self.poe_luz(p, false, l); } self.fila.push_back((p, 0)); }
        self.espalha(false);
        if let Some(c) = self.chunk_mut(cx, cz) { c.iluminado = true; }
    }
    /// Troca um bloco: guarda para salvar, refaz a luz e marca a malha.
    pub fn poe(&mut self, p: BlockPos, e: Estado) -> bool {
        let velho = self.bloco(p); if velho == e || !(FUNDO..TETO).contains(&p.y) { return false; } if !self.carregado(p) { return false; }
        if crate::fnaf::largo(e) { self.largos.insert(p); } else if !self.largos.is_empty() { self.largos.remove(&p); }
        let Some(c) = self.chunk_mut(p.x >> 4, p.z >> 4) else { return false };
        let antes = c.s.len(); c.poe(p.x & 15, p.y, p.z & 15, e);
        if c.s.len() > antes { c.sujo = TODAS; }
        self.sujas.insert((p.x >> 7, p.z >> 7)); self.mudancas.entry((p.x >> 4, p.z >> 4)).or_default().insert(chave(p.x, p.y, p.z), e);
        self.suja(p);
        let (a, b) = (self.reg.opaco(velho), self.reg.opaco(e)); let (f, g) = (self.reg.luz(velho), self.reg.luz(e));
        if a != b { self.apaga(p, true); }
        if a != b || f != g { self.apaga(p, false); if g > 0 { self.poe_luz(p, false, g); self.fila.push_back((p, 0)); self.espalha(false); } }
        self.avisos.push((p, velho)); if id(velho) != id(e) && !self.dados.is_empty() { self.dados.remove(&p); }
        true
    }
    /// Avisa os vizinhos como se o bloco tivesse mudado.
    /// O bloco ainda é o que a semente pôs.
    pub fn intocado(&self, p: BlockPos) -> bool { self.mudancas.get(&(p.x >> 4, p.z >> 4)).is_none_or(|m| !m.contains_key(&chave(p.x & 15, p.y, p.z & 15))) }
    /// Guarda no save um bloco do jeito que está.
    pub fn fixa(&mut self, p: BlockPos) { let e = self.bloco(p); self.mudancas.entry((p.x >> 4, p.z >> 4)).or_default().insert(chave(p.x & 15, p.y, p.z & 15), e); self.sujas.insert((p.x >> 7, p.z >> 7)); }
    pub fn toca(&mut self, p: BlockPos, _b: Estado) { self.toques.push(p); }
    /// Caixas sólidas que encostam na área, em blocos.
    pub fn solidos(&self, min: [f64; 3], max: [f64; 3], v: &mut Vec<[f64; 6]>) {
        for c in &self.barcos { if (0..3).all(|i| c[i] < max[i] && c[i + 3] > min[i]) { v.push(*c); } }
        let (a, b) = (min.map(floor_i32), max.map(floor_i32));
        for y in a[1] - 1..=b[1] { for z in a[2]..=b[2] { for x in a[0]..=b[0] {
            let p = BlockPos { x, y, z };
            if !self.carregado(p) { v.push([x as f64, y as f64, z as f64, x as f64 + 1.0, y as f64 + 1.0, z as f64 + 1.0]); continue; } // fora do que já foi gerado ninguém passa
            let e = self.bloco(p); if e == 0 || !self.reg.solido(e) { continue; }
            let cerca = matches!(self.reg.de(e).forma, crate::blocos::Forma::Cerca | crate::blocos::Forma::Muro | crate::blocos::Forma::Portao);
            self.reg.medidas(e, true, &|d| self.bloco(p.mais(d)), &mut |i, j| {
                let k = |b: i32, v: i16| f64::from(b) + f64::from(v) / 16.0;
                let mut c = [k(x, i[0]), k(y, i[1]), k(z, i[2]), k(x, j[0]), k(y, j[1]), k(z, j[2])];
                if cerca { c[4] = y as f64 + 1.5; }
                if (0..3).all(|n| c[n] < max[n] && c[n + 3] > min[n]) { v.push(c); }
            });
        } } }
        for p in &self.largos {
            let o = [p.x, p.y, p.z]; if (0..3).any(|i| o[i] < a[i] - 6 || o[i] > b[i] + 6) || p.x >= a[0] && p.x <= b[0] && p.y >= a[1] - 1 && p.y <= b[1] && p.z >= a[2] && p.z <= b[2] { continue; }
            for [i, j] in crate::fnaf::caixas(self.bloco(*p)).map_or(&[][..], |c| &c.1) { let c: [f64; 6] = core::array::from_fn(|n| f64::from(o[n % 3]) + f64::from(if n < 3 { i[n] } else { j[n - 3] }) / 16.0); if (0..3).all(|n| c[n] < max[n] && c[n + 3] > min[n]) { v.push(c); } }
        }
    }
    /// Primeiro bloco no caminho do olhar: posição, face e ponto.
    pub fn mira(&self, o: [f64; 3], d: [f64; 3], alcance: f64) -> Option<(BlockPos, usize, [f64; 3])> { self.mira_em(o, d, alcance, false) }
    /// Com `fonte`, água e lava paradas também contam (balde).
    pub fn mira_em(&self, o: [f64; 3], d: [f64; 3], alcance: f64, fonte: bool) -> Option<(BlockPos, usize, [f64; 3])> {
        let mut p = o.map(floor_i32); let passo = d.map(|v| if v > 0.0 { 1 } else { -1 });
        let inv: [f64; 3] = d.map(|v| if v.abs() < 1e-12 { f64::INFINITY } else { 1.0 / v.abs() });
        let mut t: [f64; 3] = core::array::from_fn(|i| if inv[i].is_infinite() { f64::INFINITY } else { (if d[i] > 0.0 { f64::from(p[i]) + 1.0 - o[i] } else { o[i] - f64::from(p[i]) }) * inv[i] });
        // onde o olhar entra numa caixa do bloco `p`: distância e face
        let testa = |p: [i32; 3], i: [i16; 3], j: [i16; 3], melhor: &mut Option<(f64, usize)>| {
            let (mut ini, mut fim, mut face) = (f64::NEG_INFINITY, f64::INFINITY, 0);
            for k in 0..3 {
                let (a, c) = (f64::from(p[k]) + f64::from(i[k]) / 16.0 - o[k], f64::from(p[k]) + f64::from(j[k]) / 16.0 - o[k]);
                if d[k].abs() < 1e-12 { if a > 0.0 || c < 0.0 { return; } continue; }
                let (mut u, mut v) = (a / d[k], c / d[k]); if u > v { core::mem::swap(&mut u, &mut v); }
                if u > ini { ini = u; face = [4, 0, 2][k] + usize::from(d[k] < 0.0); } fim = fim.min(v);
            }
            if ini <= fim && fim >= 0.0 && ini <= alcance && melhor.is_none_or(|m| ini < m.0) { *melhor = Some((ini.max(0.0), face)); }
        };
        let fecha = |b: BlockPos, (t, f): (f64, usize)| Some((b, f, core::array::from_fn(|i| o[i] + d[i] * t)));
        let mut largo: Option<(BlockPos, (f64, usize))> = None;
        for q in &self.largos { let q3 = [q.x, q.y, q.z]; if (0..3).any(|i| (q3[i] - p[i]).abs() > 12) { continue; } let mut m = largo.map(|l| l.1); if let Some(c) = crate::fnaf::caixas(self.bloco(*q)) { testa(q3, c.0[0], c.0[1], &mut m); } if m != largo.map(|l| l.1) && let Some(m) = m { largo = Some((*q, m)); } }
        loop {
            let b = BlockPos { x: p[0], y: p[1], z: p[2] }; let e = self.bloco(b);
            if e != 0 {
                let mut melhor: Option<(f64, usize)> = None;
                if fonte && meta(e) == 0 && matches!(id(e), 8..=11) { testa(p, [0; 3], [16; 3], &mut melhor); } else { self.reg.medidas(e, false, &|d| self.bloco(b.mais(d)), &mut |i, j| testa(p, i, j, &mut melhor)); }
                if let Some(m) = melhor { return match largo { Some((q, l)) if l.0 < m.0 => fecha(q, l), _ => fecha(b, m) }; }
            }
            let k = if t[0] < t[1] && t[0] < t[2] { 0 } else if t[1] < t[2] { 1 } else { 2 };
            if t[k] > alcance || largo.is_some_and(|l| t[k] > l.1.0) { return largo.and_then(|(q, l)| fecha(q, l)); }
            p[k] += passo[k]; t[k] += inv[k];
        }
    }
}
#[cfg(test)]
mod testes {
    use super::*; use crate::blocos::*;
    pub fn plano(alt: i32) -> Mundo {
        let mut m = Mundo::novo(0);
        for z in -2..=2 { for x in -2..=2 { let mut c = Box::new(Chunk::novo(x, z)); for y in 0..alt { for k in 0..256 { c.poe(k & 15, y, k >> 4, e(PEDRA, 0)); } } m.recebe(c); } }
        for z in -1..=1 { for x in -1..=1 { m.ilumina(x, z); } } m
    }
    fn p(x: i32, y: i32, z: i32) -> BlockPos { BlockPos { x, y, z } }
    #[test]
    fn luz_da_tocha_entra_sai_e_atravessa_chunks() {
        let mut m = plano(20);
        for x in 8..=24 { m.poe(p(x, 10, 5), 0); } // túnel que passa de um chunk para outro
        assert_eq!(m.luz(p(12, 10, 5)), 0, "sem sol no túnel");
        m.poe(p(12, 10, 5), e(TOCHA, 5));
        for x in 8..=24 { assert_eq!(i32::from(m.luz(p(x, 10, 5)) >> 4), 14 - (x - 12).abs(), "{x}"); }
        m.poe(p(12, 10, 5), 0);
        for x in 8..=24 { assert_eq!(m.luz(p(x, 10, 5)), 0, "{x}"); }
    }
    #[test]
    fn sol_desce_pelo_buraco_e_some_ao_tapar() {
        let mut m = plano(20);
        for y in 5..20 { m.poe(p(3, y, 3), 0); } m.poe(p(4, 5, 3), 0);
        assert_eq!((m.luz(p(3, 5, 3)), m.luz(p(4, 5, 3))), (15, 14));
        m.poe(p(3, 19, 3), e(PEDRA, 0));
        assert_eq!((m.luz(p(3, 5, 3)), m.luz(p(4, 5, 3)), m.luz(p(3, 18, 3))), (0, 0, 0));
        m.poe(p(3, 19, 3), 0); assert_eq!(m.luz(p(3, 5, 3)), 15);
    }
    #[test]
    fn bloco_acima_da_ultima_secao_faz_sombra() {
        let mut m = plano(16); for z in 0..16 { for x in 0..16 { m.poe(p(x, 40, z), e(PEDRA, 0)); } }
        let l = m.luz(p(8, 39, 8)); assert!(l < 15 && l > 0, "{l}"); assert_eq!(m.luz(p(8, 41, 8)), 15);
    }
    #[test]
    fn mudancas_voltam_quando_o_chunk_volta() {
        let mut m = plano(4); m.poe(p(-1, 3, -1), e(LA, 14)); m.solta(-1, -1); assert_eq!(m.bloco(p(-1, 3, -1)), 0);
        m.recebe(Box::new(Chunk::novo(-1, -1))); assert_eq!(m.bloco(p(-1, 3, -1)), e(LA, 14));
    }
    #[test]
    fn mira_acha_face_e_respeita_laje() {
        let mut m = plano(4); m.poe(p(5, 4, 5), e(LAJE, 0));
        let (b, f, q) = m.mira([5.5, 8.0, 5.5], [0.0, -1.0, 0.0], 6.0).unwrap(); assert_eq!((b, f), (p(5, 4, 5), 1)); assert!((q[1] - 4.5).abs() < 1e-9);
        assert_eq!(m.mira([0.5, 4.75, 5.5], [1.0, 0.0, 0.0], 9.0), None, "passa por cima da laje");
        let (b, f, _) = m.mira([0.5, 4.25, 5.5], [1.0, 0.0, 0.0], 9.0).unwrap(); assert_eq!((b, f), (p(5, 4, 5), 4));
    }
}
