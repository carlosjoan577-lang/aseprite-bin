//! Transforma uma seção em vértices: só as faces que aparecem, com luz suave e sombra nos cantos.
use crate::{blocos::*, cena::{CANTOS, SOMBRA, UV, VertMundo}, gerador::{self, bioma}, mundo::{BlockPos, Mundo}, tex};
use alloc::{boxed::Box, vec, vec::Vec};
/// Quanto do bloco o líquido enche sozinho: oito nonos na fonte e na queda.
pub fn altura_liquido(e: Estado) -> f32 { let e = liquido(e); if meta(e) & 8 != 0 { 8.0 / 9.0 } else { (8.0 - f32::from(meta(e) & 7)) / 9.0 } }
/// Vizinhança de 18x18x18 copiada antes, para a malha não procurar chunk a cada bloco.
pub struct Perto { b: Box<[Estado]>, l: Box<[u8]>, cor: [[u32; 4]; 256], /// Biomas da seção e de duas colunas em volta
    bi: [u8; 400] }
const fn k(x: i32, y: i32, z: i32) -> usize { ((y + 1) * 324 + (z + 1) * 18 + x + 1) as usize }
/// `recorte` é o que tem furos (folhas, plantas, portas); `agua` é desenhado depois, misturado.
#[derive(Default)]
pub struct Saida { pub solido: Vec<VertMundo>, pub recorte: Vec<VertMundo>, /// Faces entre duas folhas: só fazem falta de perto
    pub miolo: Vec<VertMundo>, pub agua: Vec<VertMundo>, /// Vidro colorido e gelo, por cima da água
    pub vidro: Vec<VertMundo>, /// Blocos dos mods, na folha deles
    pub modelos: Vec<VertMundo> }
fn vezes(c: u32, k: f32) -> u32 { let f = |s: u32| ((c >> s & 255) as f32 * k) as u32 & 255; 0xFF00_0000 | f(16) << 16 | f(8) << 8 | f(0) }
impl Perto {
    pub fn novo() -> Self { Self { b: vec![0; 5832].into(), l: vec![0; 5832].into(), cor: [[0; 4]; 256], bi: [0; 400] } }
    /// Por lado da seção, os lados a que se chega por dentro dela sem atravessar bloco cheio. Nem toda seção escondida atrás de pedra precisa ser desenhada.
    pub fn passagens(&self, r: &Registro) -> [u8; 6] {
        let mut m = [0u16; 256]; let mut n = 0; for y in 0..16 { for z in 0..16 { let q = k(0, y, z); let l = (0..16).fold(0u16, |l, x| l | u16::from(r.tapa(self.b[q + x])) << x); n += l.count_ones(); m[(y * 16 + z) as usize] = l; } }
        if n < 256 { return [63; 6]; } let mut sai = [0u8; 6]; if n == 4096 { return sai; } let mut pilha: Vec<u16> = Vec::with_capacity(512);
        for i in 0..4096u16 {
            let (x, z, y) = (i & 15, i >> 4 & 15, i >> 8); if !(x == 0 || x == 15 || z == 0 || z == 15 || y == 0 || y == 15) || m[usize::from(i >> 4)] >> x & 1 != 0 { continue; }
            let mut lados = 0u8; m[usize::from(i >> 4)] |= 1 << x; pilha.push(i);
            while let Some(p) = pilha.pop() { for (f, (eixo, fim)) in [(8, 0), (8, 15), (4, 0), (4, 15), (0, 0), (0, 15u16)].into_iter().enumerate() {
                if p >> eixo & 15 == fim { lados |= 1 << f; continue; } let q = if fim == 0 { p - (1 << eixo) } else { p + (1 << eixo) }; let l = &mut m[usize::from(q >> 4)]; if *l >> (q & 15) & 1 == 0 { *l |= 1 << (q & 15); pilha.push(q); }
            } }
            for (f, s) in sai.iter_mut().enumerate() { if lados >> f & 1 != 0 { *s |= lados; } }
        }
        sai
    }
    /// Falso se a seção está vazia e não há o que desenhar.
    pub fn copia(&mut self, m: &Mundo, cx: i32, cy: i32, cz: i32) -> bool {
        let Some(c) = m.chunk(cx, cz) else { return false };
        if c.s.get(cy as usize).is_none_or(|s| s.cheios == 0) { return false; }
        for j in -1..=1 { for i in -1..=1 {
            let c = m.chunk(cx + i, cz + j); let f = |v: i32| match v { -1 => 15..16, 0 => 0..16, _ => 0..1 }; let n = f(i).len(); let x0 = f(i).start;
            for y in -1..17 { let h = cy * 16 + y; let s = c.and_then(|c| c.s.get(usize::try_from(h >> 4).ok()?)); let vazia = if h < 0 && c.is_some() { 0 } else { 15 }; for z in f(j) {
                let q = k(x0 + i * 16, y, z + j * 16); let (b, l) = (&mut self.b[q..q + n], &mut self.l[q..q + n]);
                if let Some(s) = s { let i = crate::mundo::indice(x0, h, z); b.copy_from_slice(&s.b[i..i + n]); l.copy_from_slice(&s.luz[i..i + n]); } else { b.fill(0); l.fill(vazia); }
            } }
            let f = |v: i32| match v { -1 => 14..16, 0 => 0..16, _ => 0..2 }; for z in f(j) { for x in f(i) { self.bi[((z + j * 16 + 2) * 20 + x + i * 16 + 2) as usize] = c.map_or(1, |c| c.bioma[(z * 16 + x) as usize]); } }
        } }
        true
    }
    /// Cor do bioma em cada coluna: média de 5x5.
    fn mede_cores(&mut self) {
        let tres = |b: u8| { let t = bioma(b); let mut v = [0u32; 9]; for (n, c) in [t.1, t.2, t.3].into_iter().enumerate() { for i in 0..3 { v[n * 3 + i] = c >> (16 - i * 8) & 255; } } v }; let junta = |s: &[u32; 9], n: u32| -> [u32; 4] { let c = |i: usize| 0xFF00_0000 | (s[i] / n) << 16 | (s[i + 1] / n) << 8 | s[i + 2] / n; [c(0), c(3), c(6), 0] };
        if self.bi.iter().all(|b| *b == self.bi[0]) { self.cor = [junta(&tres(self.bi[0]), 1); 256]; return; }
        let mut linhas = [[[0u32; 9]; 16]; 20]; for (z, l) in linhas.iter_mut().enumerate() { let v: [[u32; 9]; 20] = core::array::from_fn(|x| tres(self.bi[z * 20 + x])); for (x, l) in l.iter_mut().enumerate() { for q in &v[x..x + 5] { for i in 0..9 { l[i] += q[i]; } } } }
        for z in 0..16 { for x in 0..16 { let mut s = [0u32; 9]; for l in &linhas[z..z + 5] { for i in 0..9 { s[i] += l[x][i]; } } self.cor[z * 16 + x] = junta(&s, 25); } }
    }
    /// A folha tem algum lado sem folha nem bloco cheio. No fundo da copa ninguém vê as faces, e elas são a maior parte.
    fn a_mostra(&self, r: &Registro, [x, y, z]: [i32; 3]) -> bool { DIR.iter().any(|d| { let q = [x + d[0], y + d[1], z + d[2]]; q.iter().any(|v| !(-1..17).contains(v)) || { let o = self.b[k(q[0], q[1], q[2])]; !gerador::eh_folha(o) && !r.tapa(o) } }) }
    fn tinta(&self, r: &Registro, e: Estado, x: i32, z: i32) -> u32 {
        let c = &self.cor[(z * 16 + x) as usize];
        match r.de(e).tinta { Tinta::Nao => !0, Tinta::Talo => { let m = u32::from(meta(e) & 7); 0xFF00_0000 | (m * 32) << 16 | (255 - m * 8) << 8 | m * 4 } Tinta::Fio => crate::formas::cor_fio(meta(e)), Tinta::Grama => if id(e) == ALTA && !matches!(meta(e) & 7, 2 | 3) { !0 } else { c[0] }, Tinta::Agua => c[2], Tinta::Folha => if id(e) == NENUFAR { 0xFF20_8030 } else if id(e) == FOLHAS { match meta(e) & 3 { 1 => 0xFF61_9961, 2 => 0xFF80_A755, _ => c[1] } } else { c[1] } }
    }
    pub fn monta(&mut self, r: &Registro, origem: BlockPos, s: &mut Saida) {
        s.solido.clear(); s.recorte.clear(); s.miolo.clear(); s.agua.clear(); s.vidro.clear(); s.modelos.clear(); self.mede_cores();
        for y in 0..16 { for z in 0..16 { for x in 0..16 {
            let e = self.b[k(x, y, z)]; if e == 0 { continue; }
            let b = r.de(e); let p = [x, y, z];
            if planta_do_mar(id(e)) { self.liquido(r, &mut s.agua, p, crate::blocos::e(AGUA, 0)); }
            match b.forma {
                Forma::Ar => {}
                Forma::Cubo => {
                    let t = self.tinta(r, e, x, z);
                    let folha = crate::gerador::eh_folha(e); // entre folhas a face aparece: atrás de um furo tem outra folha, não o vazio
                    for (f, d) in DIR.iter().enumerate() {
                        let o = self.b[k(x + d[0], y + d[1], z + d[2])]; if r.tapa(o) || id(o) == id(e) && b.opaco < 15 && !folha { continue; }
                        if folha && gerador::eh_folha(o) && !self.a_mostra(r, [x + d[0], y + d[1], z + d[2]]) { continue; }
                        let v = if b.transparente { &mut s.vidro } else if folha && crate::gerador::eh_folha(o) { &mut s.miolo } else if b.opaco < 15 { &mut s.recorte } else { &mut s.solido };
                        let grama = b.tinta == Tinta::Grama;
                        if grama && f > 1 && id(self.b[k(x, y + 1, z)]) == NEVE { self.face(r, v, p, f, tex::GRAMA_NEVE, !0); continue; }
                        let g = r.giro(e); self.face_girada(r, v, p, f, r.textura(e, f), if grama && f != 1 { !0 } else { t }, if g == (0, 0) { None } else { Some(crate::formas::cubo_girado(g, f).1) }); if folha { let n = v.len(); for w in &mut v[n - 4..] { w.vira(crate::cena::BALANCA); } }
                        if grama && f > 1 { self.face(r, &mut s.recorte, p, f, tex::GRAMA_FRANJA, t); }
                    }
                }
                Forma::Cruz | Forma::Plantacao => {
                    let (t, l, c) = (r.textura(e, 2), self.l[k(x, y, z)], self.tinta(r, e, x, z)); let mut cs = [[0.0f32; 4]; 4]; let n;
                    if b.forma == Forma::Cruz {
                        // cada planta sai um pouco do centro, sempre do mesmo jeito no mesmo lugar
                        let h = ((origem.x + x).wrapping_mul(3_129_871) ^ (origem.z + z).wrapping_mul(116_129_781)) as u32; let h = h.wrapping_mul(h).wrapping_mul(42_317_861).wrapping_add(h.wrapping_mul(11)); let (i, j) = if !matches!(id(e), CAPIM | ALTA | FLOR | DENTE | ARBUSTO | 609 | 610) { (0.0, 0.0) } else { (((h >> 16 & 15) as f32 / 15.0 - 0.5) * 4.0, ((h >> 24 & 15) as f32 / 15.0 - 0.5) * 4.0) };
                        cs[0] = [1.0 + i, 1.0 + j, 15.0 + i, 15.0 + j]; cs[1] = [1.0 + i, 15.0 + j, 15.0 + i, 1.0 + j]; n = 2;
                    } else { cs = [[4.0, 0.0, 4.0, 16.0], [12.0, 0.0, 12.0, 16.0], [0.0, 4.0, 16.0, 4.0], [0.0, 12.0, 16.0, 12.0]]; n = 4; }
                    for q in &cs[..n] { for lado in [[0, 1], [1, 0]] {
                        let ponta = |i: usize| (q[i * 2], q[i * 2 + 1]); let (a, z_) = (ponta(lado[0]), ponta(lado[1]));
                        self.quad(&mut s.recorte, p, [[a.0, 16.0, a.1], [a.0, 0.0, a.1], [z_.0, 0.0, z_.1], [z_.0, 16.0, z_.1]], [0, 0, 16, 16], t, [l; 4], [c; 4]);
                        // o pé da planta fica preso no chão; a parte de cima das altas balança inteira
                        if b.forma == Forma::Plantacao || matches!(id(e), CAPIM | FLOR | DENTE | ARBUSTO | 609 | 610) || id(e) == ALTA { let n = s.recorte.len(); let solta = id(e) == ALTA && meta(e) & 8 != 0; for (i, w) in s.recorte[n - 4..].iter_mut().enumerate() { w.vira(if solta || i % 3 == 0 { crate::cena::BALANCA } else { crate::cena::PARADA }); } }
                    } }
                }
                Forma::Espeto => {
                    // duas folhas em xis ao longo da direção; as pontiagudas têm um desenho para cada sentido
                    let (t, l) = (r.textura(e, 2), self.l[k(x, y, z)]); let reto = pontudo(id(e)); let d = if reto { 1 } else { aponta(e) }; let (i, j, w) = [(1, 0, 2), (2, 0, 1), (0, 2, 1)][d / 2];
                    for q in [[1.0f32, 1.0, 15.0, 15.0], [1.0, 15.0, 15.0, 1.0]] { for lado in [[0, 1], [1, 0]] {
                        let ponta = |n: usize, h: f32| { let mut v = [0.0; 3]; v[j] = q[n * 2]; v[w] = q[n * 2 + 1]; v[i] = if d & 1 != 0 { h } else { 16.0 - h }; v }; let (a, b) = (lado[0], lado[1]);
                        self.quad(&mut s.recorte, p, [ponta(a, 16.0), ponta(a, 0.0), ponta(b, 0.0), ponta(b, 16.0)], [0, 0, 16, 16], t, [l; 4], [!0; 4]);
                    } }
                }
                Forma::Liquido => self.liquido(r, if b.transparente { &mut s.agua } else { &mut s.solido }, p, e),
                Forma::Tocha => {
                    let l = self.l[k(x, y, z)]; let (i, j, y0) = match meta(e) { 1 => (-1.0, 0.0, 3.0), 2 => (1.0, 0.0, 3.0), 3 => (0.0, -1.0, 3.0), 4 => (0.0, 1.0, 3.0), _ => (0.0, 0.0, 0.0f32) };
                    let q = |x: f32, y: f32, z: f32| { let t = 7.0 - y * 0.35; [x + i * t, y + y0, z + j * t] };
                    for (f, c) in CANTOS.iter().enumerate().skip(1) { let v: [[f32; 3]; 4] = core::array::from_fn(|n| q(7.0 + c[n][0] as f32 * 2.0, c[n][1] as f32 * 10.0, 7.0 + c[n][2] as f32 * 2.0)); self.quad(&mut s.recorte, p, v, if f == 1 { [7, 6, 9, 8] } else { [7, 6, 9, 16] }, r.textura(e, f), [l; 4], [vezes(!0, if f == 1 { 1.0 } else { 0.9 }); 4]); }
                }
                Forma::Chao => { let l = self.l[k(x, y, z)]; let c = self.tinta(r, e, x, z); let h = if id(e) == NENUFAR { 0.25 } else { 1.0 }; for (f, h) in [(1, h), (0, h - 0.02)] { let v = CANTOS[f].map(|c| [c[0] as f32 * 16.0, h, c[2] as f32 * 16.0]); self.quad(&mut s.recorte, p, v, [0, 0, 16, 16], r.textura(e, f), [l; 4], [c; 4]); } }
                Forma::EscadaMao => { let (l, f) = (self.l[k(x, y, z)], [0, 0, 2, 3, 4, 5, 0, 0][(meta(e) & 7) as usize]); let c = CANTOS[f]; let v = c.map(|c| core::array::from_fn(|i| if i == [1, 1, 2, 2, 0, 0][f] { if f % 2 == 0 { 15.2 } else { 0.8 } } else { c[i] as f32 * 16.0 })); self.quad(&mut s.recorte, p, v, [0, 0, 16, 16], r.textura(e, f), [l; 4], [vezes(!0, SOMBRA[f]); 4]); }
                Forma::Outra => if let Some(k_) = crate::fnaf::movel_de(e) {
                    let l = self.l[k(x, y, z)]; for (w, uv, c) in k_.viradas(usize::from(meta(e))) { let c = vezes(!0, c); for n in 0..4 { s.modelos.push(VertMundo::novo(core::array::from_fn(|i| p[i] * 256 + (w[n][i] * 16.0) as i32), uv[n].map(|v| (v * 8.0) as i32), [(l >> 4) * 17, (l & 15) * 17], c)); } }
                }
                f => {
                    let olha = |d: [i32; 3]| self.b[k(x + d[0], y + d[1], z + d[2])]; let l0 = self.l[k(x, y, z)]; let vidro = matches!(id(e), 160 | 165 | 562); let furado = !matches!(f, Forma::Laje | Forma::Escada | Forma::Bau | Forma::Arada | Forma::Camada | Forma::Cerca | Forma::Muro | Forma::Portao | Forma::Placa | Forma::Botao | Forma::Tapete | Forma::Pistao | Forma::Cabeca | Forma::Bigorna | Forma::Azaleia | Forma::Gota | Forma::Pepino);
                    let claro = matches!(f, Forma::Fogo | Forma::Fio | Forma::Trilho);
                    for q in r.modelo(e, &olha) { let l = if q.beira { let d = DIR[q.f]; let n = k(x + d[0], y + d[1], z + d[2]); if r.tapa(self.b[n]) { continue; } let l = self.l[n]; (l & 15).max(l0 & 15) | (l & 0xF0).max(l0 & 0xF0) } else { l0 }; let c = if claro { q.cor } else { vezes(q.cor, SOMBRA[q.f]) };
                        self.quad_f(if vidro { &mut s.vidro } else if furado { &mut s.recorte } else { &mut s.solido }, p, q.v, q.uv, q.t, l, c); }
                }
            }
        } } }
        for v in [&mut s.solido, &mut s.recorte, &mut s.miolo] { crate::cena::marca_faces(v); }
    }
    fn luz4(&self, r: &Registro, c: [i32; 3], a: [i32; 3], b: [i32; 3]) -> (u8, f32) {
        let q = |x: [i32; 3]| k(x[0], x[1], x[2]); let mais = |a: [i32; 3], b: [i32; 3]| core::array::from_fn::<i32, 3, _>(|i| a[i] + b[i]);
        let l0 = self.l[q(c)]; let ve = |p: [i32; 3]| { let i = q(p); (if r.tapa(self.b[i]) { l0 } else { self.l[i] }, r.escurece(self.b[i])) };
        let (l1, o1) = ve(mais(c, a)); let (l2, o2) = ve(mais(c, b)); let fechado = |a| r.tapa(self.b[q(mais(c, a))]); let (l3, o3) = if fechado(a) && fechado(b) { (l0, true) } else { ve(mais(mais(c, a), b)) };
        let soma = |s: u32| ([l0, l1, l2, l3].iter().map(|l| u32::from(l >> s & 15)).sum::<u32>() * 255 / 60) as u8;
        // luz em 4 bits por canal com fração: devolve só o índice; a cor fina vai no vértice
        ((soma(0) / 17) | (soma(4) / 17) << 4, 1.0 - 0.2 * f32::from(u8::from(o1) + u8::from(o2) + u8::from(o3) + u8::from(r.escurece(self.b[q(c)]))))
    }
    fn face(&self, r: &Registro, v: &mut Vec<VertMundo>, p: [i32; 3], f: usize, t: u16, cor: u32) { self.face_girada(r, v, p, f, t, cor, None); }
    #[allow(clippy::too_many_arguments)]
    fn face_girada(&self, r: &Registro, v: &mut Vec<VertMundo>, p: [i32; 3], f: usize, t: u16, cor: u32, giro: Option<[[i32; 2]; 4]>) {
        let d = DIR[f]; let c = [p[0] + d[0], p[1] + d[1], p[2] + d[2]]; let eixo = [1, 1, 2, 2, 0, 0][f]; let mut l = [0u8; 4]; let mut o = [0.0f32; 4];
        for (n, q) in CANTOS[f].iter().enumerate() {
            let mut a = [0; 3]; let mut b = [0; 3]; let (i, j) = ((eixo + 1) % 3, (eixo + 2) % 3); a[i] = q[i] * 2 - 1; b[j] = q[j] * 2 - 1;
            (l[n], o[n]) = self.luz4(r, c, a, b);
        }
        let mut w = CANTOS[f].map(|c| c.map(|v| v as f32 * 16.0)); let mut cs = o.map(|o| vezes(cor, o * SOMBRA[f])); let mut uv = giro.unwrap_or(UV);
        // vira a diagonal para a sombra do canto não riscar o quadrado
        if o[0] + o[2] < o[1] + o[3] { w.rotate_left(1); l.rotate_left(1); cs.rotate_left(1); uv.rotate_left(1); }
        self.quad_uv(v, p, w, uv.map(|u| u.map(|v| v * 16)), t, l, cs);
    }
    /// Água e lava com as contas do `LiquidBlockRenderer` do Java: altura média em cada canto, corrente de 32x32 girada para onde corre e lados vistos dos dois lados.
    fn liquido(&self, r: &Registro, v: &mut Vec<VertMundo>, p: [i32; 3], e: Estado) {
        let quente = matches!(id(e), LAVA | LAVA_CORRE); let igual = |a: Estado| if quente { matches!(id(a), LAVA | LAVA_CORRE) } else { agua(a) }; let [x, y, z] = p; let em = |i: i32, j: i32, q: i32| self.b[k(x + i, y + j, z + q)]; let lava = matches!(id(e), LAVA | LAVA_CORRE);
        let alto = |i: i32, j: i32| { let q = em(i, 0, j); if igual(q) { if igual(em(i, 1, j)) { 1.0 } else { altura_liquido(q) } } else if r.solido(q) { -1.0 } else { 0.0f32 } };
        let meu = alto(0, 0); let lado = |i: i32, j: i32| alto(i, j);
        let canto = |i: i32, j: i32| {
            let (i, j) = (i * 2 - 1, j * 2 - 1); let (a, b) = (lado(i, 0), lado(0, j)); if meu >= 1.0 || a >= 1.0 || b >= 1.0 { return 16.0; }
            let (mut s, mut n) = (0.0f32, 0.0f32); let mut soma = |h: f32| if h >= 0.8 { s += h * 10.0; n += 10.0; } else if h >= 0.0 { s += h; n += 1.0; };
            if a > 0.0 || b > 0.0 { let d = lado(i, j); if d >= 1.0 { return 16.0; } soma(d); } soma(meu); soma(a); soma(b); s / n * 16.0
        };
        let h = [[canto(0, 0), canto(0, 1)], [canto(1, 0), canto(1, 1)]]; let (la, lc) = (self.l[k(x, y, z)], self.l[k(x, y + 1, z)]); let l = (la & 15).max(lc & 15) | (la & 0xF0).max(lc & 0xF0);
        let mut fluxo = [0.0f32; 2]; let nivel = |a: Estado| if !igual(a) { None } else { Some({ let a = liquido(a); if meta(a) & 8 != 0 { 0.0 } else { f32::from(meta(a) & 7) } }) }; let nv = nivel(e).unwrap_or(0.0); for d in &DIR[2..] { let v = em(d[0], 0, d[2]); let n = match nivel(v) { Some(n) => n - nv, None if !r.solido(v) => match nivel(em(d[0], -1, d[2])) { Some(n) => n - (nv - 8.0), None => 0.0 }, None => 0.0 }; fluxo[0] += d[0] as f32 * n; fluxo[1] += d[2] as f32 * n; } let c = self.tinta(r, e, x, z);
        let (parada, corre) = if lava { (tex::LAVA, tex::LAVA_CORRE_0) } else { (tex::AGUA, tex::AGUA_CORRE_0) }; let anda = fluxo != [0.0, 0.0];
        for (f, d) in DIR.iter().enumerate() {
            let q = em(d[0], d[1], d[2]); if igual(q) || f != 1 && r.tapa(q) || f == 1 && r.tapa(q) && h.iter().flatten().all(|h| *h >= 16.0) { continue; }
            let w = CANTOS[f].map(|c| [c[0] as f32 * 16.0, if c[1] == 0 { 0.0 } else { h[c[0] as usize][c[2] as usize] }, c[2] as f32 * 16.0]);
            // folha, vidro e gelo ao lado: a água encosta lisa, sem a espuma da corrente
            let liso = f > 1 && !lava && (r.de(q).forma == Forma::Cubo && !r.tapa(q));
            let uv: [[f32; 2]; 4] = if f > 1 { core::array::from_fn(|n| [UV[n][0] as f32 * 16.0, 16.0 - w[n][1]]) } else if f == 1 && anda { let a = libm::atan2f(fluxo[1], fluxo[0]) - core::f32::consts::FRAC_PI_2; let (se, co) = (libm::sinf(a) * 8.0, libm::cosf(a) * 8.0); w.map(|w| { let (i, j) = (w[0] / 8.0 - 1.0, w[2] / 8.0 - 1.0); [16.0 + i * co + j * se, 16.0 - i * se + j * co] }) } else { UV.map(|u| u.map(|v| v as f32 * 16.0)) };
            let t = if liso { tex::AGUA_LADO } else if f > 1 || f == 1 && anda { corre } else { parada }; let c = vezes(c, SOMBRA[f]); self.quad_f(v, p, w, uv, t, l, c);
            // por baixo da superfície só onde dá para ver de lá, como no Java
            let costas = if f == 1 { (-1..2).any(|i| (-1..2).any(|j| { let q = em(i, 1, j); !igual(q) && !r.tapa(q) })) } else { f > 1 && !liso };
            if costas { let (mut w, mut uv) = (w, uv); w.reverse(); uv.reverse(); self.quad_f(v, p, w, uv, t, l, c); }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn quad_f(&self, v: &mut Vec<VertMundo>, p: [i32; 3], w: [[f32; 3]; 4], uv: [[f32; 2]; 4], t: u16, l: u8, c: u32) { let (tx, ty) = (f32::from(t % 32) * 16.0, f32::from(t / 32) * 16.0); for n in 0..4 { v.push(VertMundo::novo(core::array::from_fn(|i| p[i] * 256 + (w[n][i] * 16.0) as i32), [((tx + uv[n][0]) * 8.0) as i32, ((ty + uv[n][1]) * 8.0) as i32], [(l >> 4) * 17, (l & 15) * 17], c)); } }
    fn quad(&self, v: &mut Vec<VertMundo>, p: [i32; 3], w: [[f32; 3]; 4], uv: [i32; 4], t: u16, l: [u8; 4], c: [u32; 4]) { self.quad_uv(v, p, w, UV.map(|u| [uv[u[0] as usize * 2], uv[u[1] as usize * 2 + 1]]), t, l, c); }
    #[allow(clippy::too_many_arguments)]
    fn quad_uv(&self, v: &mut Vec<VertMundo>, p: [i32; 3], w: [[f32; 3]; 4], uv: [[i32; 2]; 4], t: u16, l: [u8; 4], c: [u32; 4]) {
        let (tx, ty) = (i32::from(t % 32) * 16, i32::from(t / 32) * 16);
        for n in 0..4 { v.push(VertMundo::novo(core::array::from_fn(|i| p[i] * 256 + (w[n][i] * 16.0) as i32), [(tx + uv[n][0]) * 8, (ty + uv[n][1]) * 8], [(l[n] >> 4) * 17, (l[n] & 15) * 17], c[n])); }
    }
}
#[cfg(test)]
mod testes {
    use super::*; use crate::{gerador::Gerador, mundo::Chunk};
    fn vazio() -> Mundo { let mut m = Mundo::novo(1); for z in -1..=1 { for x in -1..=1 { m.recebe(Box::new(Chunk::novo(x, z))); } } m }
    fn faz(m: &Mundo, y: i32) -> Saida { let (mut p, mut s) = (Perto::novo(), Saida::default()); if p.copia(m, 0, y + 4, 0) { p.monta(&m.reg, BlockPos { x: 0, y: y * 16, z: 0 }, &mut s); } s }
    #[test]
    fn so_faces_visiveis() {
        let mut m = vazio(); let p = |x, y, z| BlockPos { x, y, z };
        m.poe(p(5, 5, 5), e(PEDRA, 0)); assert_eq!(faz(&m, 0).solido.len(), 24);
        m.poe(p(6, 5, 5), e(PEDRA, 0)); assert_eq!(faz(&m, 0).solido.len(), 40);
        for z in 4..7 { for y in 4..7 { for x in 4..7 { m.poe(p(x, y, z), e(PEDRA, 0)); } } } m.poe(p(7, 5, 5), 0); assert_eq!(faz(&m, 0).solido.len(), 54 * 4);
        m.poe(p(0, 9, 0), e(AGUA, 0)); m.poe(p(1, 9, 0), e(AGUA, 0)); assert_eq!(faz(&m, 0).agua.len(), (10 + 2 + 6) * 4);
    }
    #[test]
    fn folha_encostada_em_folha_desenha_as_duas_faces() {
        let mut m = vazio(); for x in 5..7 { m.poe(BlockPos { x, y: 5, z: 5 }, e(FOLHAS, 0)); m.poe(BlockPos { x, y: 9, z: 5 }, e(VIDRO, 0)); }
        let s = faz(&m, 0); assert_eq!((s.recorte.len(), s.miolo.len()), ((10 + 10) * 4, 2 * 4));
    }
    #[test]
    fn miolo_da_copa_nao_gasta_faces() { let mut m = vazio(); for y in 4..11 { for z in 4..11 { for x in 4..11 { m.poe(BlockPos { x, y, z }, e(FOLHAS, 0)); } } } let s = faz(&m, 0); assert_eq!(s.recorte.len(), 6 * 49 * 4); assert!(s.miolo.len() < 6 * 6 * 49 * 4 * 6 / 10, "{}", s.miolo.len()); assert!(s.miolo.len() > 6 * 49 * 4); }
    #[test]
    fn tronco_dentro_da_copa_fica_escuro() {
        // a mesma regra do Java: folha faz sombra em volta e na face que ela encosta; vidro não faz
        let menor = |b: Estado| { let mut m = vazio(); for z in 4..7 { for y in 4..7 { for x in 4..7 { m.poe(BlockPos { x, y, z }, b); } } } m.poe(BlockPos { x: 5, y: 5, z: 5 }, e(TRONCO, 2)); let s = faz(&m, 0); let v: Vec<u32> = s.solido.iter().map(|v| v.c & 255).collect(); (v.len(), *v.iter().min().unwrap(), *v.iter().max().unwrap()) };
        assert_eq!(menor(e(FOLHAS, 2)), (24, 25, 50)); assert_eq!(menor(e(VIDRO, 0)), (24, 127, 255));
    }
    #[test]
    fn canto_escurece_e_formas_cabem_no_bloco() {
        let mut m = vazio(); for z in 0..16 { for x in 0..16 { m.poe(BlockPos { x, y: 3, z }, e(PEDRA, 0)); } } let claro = |s: &Saida| s.solido.iter().map(|v| v.c & 255).max().unwrap(); assert_eq!(claro(&faz(&m, 0)), 255);
        m.poe(BlockPos { x: 5, y: 4, z: 5 }, e(PEDRA, 0)); assert!(faz(&m, 0).solido.iter().any(|v| v.c & 255 == 204));
        for b in 0..m.reg.blocos.len() as u16 { for v in 0..16 { m.mudancas.clear(); let mut c = Chunk::novo(0, 0); c.poe(8, 8, 8, e(b, v)); m.recebe(Box::new(c)); let s = faz(&m, 0); for w in s.solido.iter().chain(&s.agua).chain(&s.vidro).chain(&s.recorte).chain(&s.miolo) { let y = (w.yx >> 16) as i16 / 16; assert!((8 * 16 - 1..=9 * 16 + if matches!(b, FOGO | 891) { 7 } else { 0 }).contains(&i32::from(y)), "{b} {v} {y}"); } } }
    }
    #[test]
    fn tamanho_real() {
        let g = Gerador::novo(360); let mut m = Mundo::novo(360); for z in -5..=5 { for x in -5..=5 { m.recebe(g.gera(x, z)); } } for z in -4..=4 { for x in -4..=4 { m.ilumina(x, z); } }
        let (mut p, mut s, mut n, mut maior, mut a) = (Perto::novo(), Saida::default(), 0, 0, 0);
        for z in -3..=3 { for x in -3..=3 { for y in 0..24 { if p.copia(&m, x, y, z) { p.monta(&m.reg, BlockPos { x: x * 16, y: y * 16 + crate::mundo::FUNDO, z: z * 16 }, &mut s); n += s.solido.len() + s.recorte.len() + s.miolo.len(); a += s.agua.len(); maior = maior.max(s.solido.len()); } } } }
        std::println!("por chunk: {} KiB, água {} KiB; maior seção {} faces", n * 16 / 49 / 1024, a * 16 / 49 / 1024, maior / 4); assert!(maior < 65532 && n > 0);
    }
}
