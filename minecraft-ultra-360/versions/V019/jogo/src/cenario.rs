//! Desenha o mundo: guarda as malhas na memória da GPU, refaz as que mudaram e manda só o que a câmera vê.
use crate::{coisas::{self, T_COISAS}, brilho, cena::CANTOS, fnaf::{CRIATURAS, T_FNAF, fnaf}, corpo::{self, Jeito, Pose}, luz::{self, Paleta}, gpu::{self, AGUA, SOMBRA, DOBRA, FUNDO_SOME, MISTURA, SOMA, Quadro, RECORTE, SEM_COR, Z, Z_GRAVA}, gui::{T_BLOCOS, Vert, cor}, itens::{NADA, Pilha}, jogo::{Jogo, textura_racha}, malha::{Perto, Saida}, mat4::{Mat4, Visao, aplica, escala, gira, move_por, olhar, perspectiva, vezes, direcao}, menu::T_BICHOS, oficina::{Feito, Tarefa}, morro::{Area, Morro}, modelo::{self, Mascara}, mundo::{BlockPos, FUNDO, SECOES}, reserva::Reserva, tex, video::Video};
use alloc::{boxed::Box, collections::BTreeMap, vec::Vec};
#[derive(Clone, Copy, Default)]
struct Pedaco { p: u32, n: u32 }
#[derive(Clone, Copy, Default)]
struct Pedacos { solido: Pedaco, recorte: Pedaco, miolo: Pedaco, agua: Pedaco, vidro: Pedaco, modelos: Pedaco }
impl Pedacos { fn todos(self) -> [Pedaco; 6] { [self.solido, self.recorte, self.miolo, self.agua, self.vidro, self.modelos] } }
/// As malhas de um chunk, por onde se vê através de cada seção e quando ele apareceu.
struct Coluna { x: i32, z: i32, p: [Pedacos; SECOES], v: [[u8; 6]; SECOES], nasceu: u32, /// Todas as seções já têm malha: a coluna aparece inteira, e só então o terreno distante sai do lugar dela
    pronta: bool, /// Até que seção, contando de baixo do chão, não se vê através da coluna
    cheia: i32, /// Seções no escuro que ninguém viu ainda: sem malha, e nada se vê através delas
    adia: u32, /// Seções no escuro, com malha ou sem
    escura: u32 }
struct Visto { d: f32, o: [f32; 3], s: Pedacos, surge: f32 }
/// Colunas guardadas por posição módulo 32, como os chunks do mundo.
const LADO: i32 = 32;
fn vaga(x: i32, z: i32) -> usize { ((z & (LADO - 1)) * LADO + (x & (LADO - 1))) as usize }
/// O que a busca de seções visíveis anota de cada uma: quadro em que foi vista, por onde se entrou e para onde já se andou.
#[derive(Clone, Copy, Default)]
struct No { quadro: u32, veio: u8, foi: u8 }
pub struct Cenario { /// Multiplica o alcance de criaturas e itens
    alcance: f32, cores: Option<crate::longe::Cores>, /// Terreno distante, com a memória dele; só existe depois de ligado
    pub longe: Option<Box<crate::longe::Longe>>, base: *mut u8, pub reserva: Reserva, malhas: Vec<Option<Box<Coluna>>>, nos: Vec<No>, fila: Vec<(i32, i32, i32)>, vis: Vec<Visto>, alto: i32, perto: Perto, saida: Saida, soltos: Vec<Vert>, coisas: Vec<Vert>, tampas: Vec<Vert>, pub refeitas: u32, pub vistas: u32, pub cheio: bool, /// Seções adiadas que a câmera alcançou
    pedidas: Vec<(i32, i32, i32)>, nuvens: Vec<u8>, mascara: Mascara, troca: [(Pilha, f32); 2], morro: Morro, pub escondidas: u32, sol: Sol, estrelas: Vec<[f32; 3]>, corpos: Vec<Vert>, claros: Vec<Vert>, animas: BTreeMap<u32, crate::mobs::Anima>, quadro: u32, mobs: [Vec<Vert>; 2], mods: [Vec<Vert>; 2], brilhos: Vec<Vert>, /// Colunas de chuva em volta da câmera: lugar, telhado, o que cai e o tick em que se olhou
    colunas: Vec<([i32; 3], crate::clima::Cai, u32)> }
/// O que os shaders guardam de um quadro para outro.
#[derive(Default)]
struct Sol { /// 0 ainda não pediu a memória, 1 pronto, 2 não coube
    estado: u8, /// Onde está o meio do mapa de sombra, a luz com que ele foi feito, quando, e com quantas malhas
    meio: [f64; 3], luz: [f32; 3], quando: u32, malhas: u32, refeitas: u32 }
const T_SOMBRA: i32 = 16; const T_ONDAS: i32 = 17; const T_TELA: i32 = 18;
/// A seção de y 32 a 47: dali para cima, uma pilha de seções fechadas tapa a vista de quem está na superfície.
const PE: usize = 6;
/// Até onde se desenha o miolo das copas, em blocos.
const MIOLO: f32 = 56.0;
/// Memória das malhas: pede a maior e, se o console não tiver, fica com a menor.
const TAM: [u32; 3] = [96 << 20, 72 << 20, 48 << 20];
impl Cenario {
    pub fn novo(nuvens: Vec<u8>, mascara: Mascara) -> Option<Self> { let (tam, base) = TAM.into_iter().map(|t| (t, gpu::memoria(t))).find(|m| !m.1.is_null())?; Some(Self { alcance: 1.0, cores: None, longe: None, base, reserva: Reserva::nova(tam), coisas: Vec::new(), tampas: Vec::new(), malhas: (0..LADO * LADO).map(|_| None).collect(), nos: alloc::vec![No::default(); (LADO * LADO) as usize * SECOES], fila: Vec::new(), vis: Vec::new(), alto: 0, perto: Perto::novo(), saida: Saida::default(), soltos: Vec::new(), refeitas: 0, vistas: 0, cheio: false, pedidas: Vec::new(), nuvens, mascara, troca: [(NADA, 1.0); 2], morro: Morro::novo(), escondidas: 0, sol: Sol::default(), estrelas: estrelas(), corpos: Vec::new(), claros: Vec::new(), animas: BTreeMap::new(), quadro: 0, mobs: [Vec::new(), Vec::new()], mods: [Vec::new(), Vec::new()], brilhos: Vec::new(), colunas: alloc::vec![([i32::MIN; 3], crate::clima::Cai::Nada, 0); 1024] }) }
    pub fn longe_cores(&mut self, c: crate::longe::Cores) { self.cores = Some(c); }
    /// Liga ou desliga o terreno distante. Falso se não há memória. Depois de reservada, a memória fica para a próxima vez.
    pub fn liga_longe(&mut self, quer: bool) -> bool {
        if !quer { if let Some(l) = &mut self.longe { l.limpa(); } return false; }
        if self.longe.is_none() && let Some(c) = self.cores.take() { match [24 << 20, 16 << 20, 10 << 20].into_iter().map(|t| (t, gpu::memoria(t))).find(|m| !m.1.is_null()) { Some((t, b)) => self.longe = Some(Box::new(crate::longe::Longe::novo(b, t, c))), None => self.cores = Some(c) } }
        self.longe.is_some()
    }
    /// Uma figura de mod numa célula do atlas, para os itens na mão.
    pub fn figura(&mut self, t: u16, px: &[u32]) { self.mascara.poe(t, px); }
    fn solta(&mut self, p: Pedaco) { if p.n > 0 { self.reserva.solta(p.p, p.n * 16); } }
    pub fn esquece(&mut self, c: (i32, i32)) { if let Some(v) = self.malhas[vaga(c.0, c.1)].take_if(|m| (m.x, m.z) == c) { for p in v.p { for p in p.todos() { self.solta(p); } } } }
    /// Joga fora todas as malhas, para trocar de mundo.
    pub fn limpa(&mut self) { let v: Vec<(i32, i32)> = self.malhas.iter().flatten().map(|m| (m.x, m.z)).collect(); self.alto = 0; if let Some(l) = &mut self.longe { l.limpa(); } for c in v { self.esquece(c); } self.refeitas = 0; self.vistas = 0; self.cheio = false; self.troca = [(NADA, 1.0); 2]; }
    fn guarda(&mut self, qual: usize) -> Pedaco {
        let v = [&self.saida.solido, &self.saida.recorte, &self.saida.miolo, &self.saida.agua, &self.saida.vidro, &self.saida.modelos][qual]; if v.is_empty() { return Pedaco::default(); }
        let Some(p) = self.reserva.pega(v.len() as u32 * 16) else { self.cheio = true; return Pedaco::default() };
        unsafe { core::ptr::copy_nonoverlapping(v.as_ptr().cast(), self.base.add(p as usize), v.len() * 16); } Pedaco { p, n: v.len() as u32 }
    }
    /// Refaz malhas, das mais perto para as mais longe, enquanto `tem_tempo`. Verdadeiro se não sobrou nenhuma.
    pub fn atualiza(&mut self, j: &mut Jogo, tem_tempo: &mut impl FnMut() -> bool) -> bool {
        for c in core::mem::take(&mut j.sumiram) { self.esquece(c); } self.colhe(j); for m in self.malhas.iter_mut().flatten() { if !m.pronta && j.mundo.chunk(m.x, m.z).is_some_and(|c| c.sujo | c.fazendo == 0) { m.pronta = true; m.nasceu = brilho::hora(); } } if !self.atende(j, tem_tempo) { return false; }
        let (cx, cz) = j.chunk_atual(); let mut l: Vec<(i32, i32, i32)> = j.mundo.todos().filter(|c| c.sujo != 0 && c.iluminado).map(|c| ((c.x - cx) * (c.x - cx) + (c.z - cz) * (c.z - cz), c.x, c.z)).filter(|c| c.0 <= j.raio * j.raio + 2).collect(); l.sort_unstable();
        for (_, x, z) in l {
            if !j.mundo.vizinhos(x, z, |c| c.iluminado) { continue; }
            for y in 0..SECOES as i32 {
                if self.lotada(j) { return false; } let Some(c) = j.mundo.chunk_mut(x, z) else { break }; if c.sujo & !c.fazendo & 1 << y == 0 { continue; } c.sujo &= !(1 << y); let escura = c.s.get(y as usize).is_some_and(|s| s.cheios > 0 && s.luz.iter().all(|l| l & 15 == 0));
                if self.malhas[vaga(x, z)].as_ref().is_some_and(|m| (m.x, m.z) != (x, z)) { let m = self.malhas[vaga(x, z)].as_ref().map(|m| (m.x, m.z)); if let Some(m) = m { self.esquece(m); } }
                let c = self.malhas[vaga(x, z)].get_or_insert_with(|| Box::new(Coluna { x, z, p: [Pedacos::default(); SECOES], v: [[63; 6]; SECOES], nasceu: brilho::hora(), pronta: false, cheia: 0, adia: !0, escura: 0 }));
                if escura { c.escura |= 1 << y; if c.adia & 1 << y != 0 { continue; } } else { c.escura &= !(1 << y); }
                self.monta(j, x, y, z); if !tem_tempo() { return false; }
            }
        }
        j.oficina.as_ref().is_none_or(|o| o.andando(1) == 0)
    }
    /// Não cabe outro pedido de malha agora.
    fn lotada(&self, j: &Jogo) -> bool { j.oficina.as_ref().is_some_and(|o| !o.cabe(1)) }
    /// Guarda as malhas que as linhas de trabalho terminaram.
    fn colhe(&mut self, j: &mut Jogo) {
        let Some(of) = j.oficina.clone() else { return }; while let Some(Feito::Malha { s: (x, y, z), abre, perto, saida }) = of.recebe(1) {
            let velha = core::mem::replace(&mut self.saida, *saida); if let Some(c) = j.mundo.chunk_mut(x, z) { c.fazendo &= !(1 << y); if self.malhas[vaga(x, z)].as_ref().is_some_and(|m| (m.x, m.z) == (x, z)) { let p = self.guarda_tudo(y); self.troca_secao(x, y, z, p, abre); } } let usada = core::mem::replace(&mut self.saida, velha); of.devolve(perto, Box::new(usada));
        }
    }
    /// Monta as seções escuras que a câmera alcançou ou que cercam o jogador, e devolve a memória das que ninguém vê há tempo.
    fn atende(&mut self, j: &mut Jogo, tem_tempo: &mut impl FnMut() -> bool) -> bool {
        let q = j.jogador.pos.map(crate::mundo::floor_i32); let (cx, cy, cz) = (q[0] >> 4, (q[1] + 1 - FUNDO) >> 4, q[2] >> 4); let mut l: Vec<(i32, i32, i32)> = Vec::new();
        for y in cy - 1..=cy + 1 { for z in cz - 1..=cz + 1 { for x in cx - 1..=cx + 1 { l.push((x, y, z)); } } } l.sort_unstable_by_key(|p| (p.0 - cx).abs() + (p.1 - cy).abs() + (p.2 - cz).abs()); l.append(&mut self.pedidas);
        for (x, y, z) in l { if self.lotada(j) { return false; } if !(0..SECOES as i32).contains(&y) || j.mundo.chunk(x, z).is_some_and(|c| c.fazendo & 1 << y != 0) || !self.malhas[vaga(x, z)].as_ref().is_some_and(|c| (c.x, c.z) == (x, z) && c.adia & c.escura & 1 << y != 0) || !j.mundo.vizinhos(x, z, |c| c.iluminado) { continue; } self.monta(j, x, y, z); if !tem_tempo() { return false; } }
        // com três quartos da memória em uso, cada quadro solta as escuras mais esquecidas de algumas colunas
        if self.reserva.usado / 3 > self.reserva.total / 4 || self.cheio { let v0 = self.quadro as usize * 16 % self.malhas.len(); for v in v0..(v0 + 16).min(self.malhas.len()) { for y in 0..SECOES { let velho = self.quadro.wrapping_sub(self.nos[v * SECOES + y].quadro) > 300; let Some(c) = &mut self.malhas[v] else { break }; if !velho || c.escura & !c.adia & 1 << y == 0 || (c.x - cx).abs().max((c.z - cz).abs()) < 2 { continue; } c.adia |= 1 << y; let p = core::mem::take(&mut c.p[y]); for p in p.todos() { self.solta(p); } } } }
        true
    }
    /// Para o registro: seções escuras à espera e se faltou memória.
    pub fn espera(&self) -> (usize, bool) { (self.pedidas.len(), self.cheio) }
    fn guarda_tudo(&mut self, y: i32) -> Pedacos { self.refeitas += 1; self.alto = self.alto.max(y); Pedacos { solido: self.guarda(0), recorte: self.guarda(1), miolo: self.guarda(2), agua: self.guarda(3), vidro: self.guarda(4), modelos: self.guarda(5) } }
    fn monta(&mut self, j: &mut Jogo, x: i32, y: i32, z: i32) {
                let (mut novo, mut abre) = (Pedacos::default(), [63; 6]);
                if let Some(of) = &j.oficina { let (mut perto, saida) = of.espaco(); if perto.copia(&j.mundo, x, y, z) { let c = j.jogador.pos.map(crate::mundo::floor_i32); let ja = (c[0] >> 4) - x == 0 && (c[2] >> 4) - z == 0; of.pede(Tarefa::Malha { s: (x, y, z), perto, saida }, ja); if let Some(c) = j.mundo.chunk_mut(x, z) { c.fazendo |= 1 << y; } return; } of.devolve(perto, saida); }
                else if self.perto.copia(&j.mundo, x, y, z) { abre = self.perto.passagens(&j.mundo.reg); self.perto.monta(&j.mundo.reg, BlockPos { x: x * 16, y: y * 16 + FUNDO, z: z * 16 }, &mut self.saida); novo = self.guarda_tudo(y); }
                self.troca_secao(x, y, z, novo, abre);
    }
    fn troca_secao(&mut self, x: i32, y: i32, z: i32, novo: Pedacos, abre: [u8; 6]) {
                let Some(c) = &mut self.malhas[vaga(x, z)] else { return }; c.v[y as usize] = abre; c.adia &= !(1 << y); let velha = core::mem::replace(&mut c.p[y as usize], novo);
                // conta a partir de dois terços do caminho até o mar: as cavernas fundas não atrapalham quem olha de fora
                let mut n = PE; while n < SECOES && c.v[n].iter().enumerate().all(|(f, l)| l & !(1 << f) == 0) { n += 1; } c.cheia = n as i32;
                for p in velha.todos() { self.solta(p); }
    }
    pub fn desenha(&mut self, q: &mut Quadro, j: &Jogo, parcial: f32, mao: Option<usize>, fov: f32, visao: u8, pele: u8, vd: &Video) {
        // a neblina fecha onde o terreno distante acaba de verdade
        let mut vd = *vd; if let Some(l) = &self.longe { vd.longe = vd.longe.min(l.ate.clamp(16, 255) as u8); } let vd = &vd;
        // pelas câmeras de segurança o jogador aparece inteiro, como em terceira pessoa
        let (visao, fov) = if j.vista_da_camera(parcial).is_some() { (1, 62.0) } else { (visao, fov) }; self.alcance = f32::from(vd.entidades) / 100.0; let (yaw, pitch, olho) = camera(j, parcial, visao);
        // numa grade de 1/1024 de bloco as posições das seções cabem inteiras em f32, e as bordas de duas vizinhas caem no mesmo ponto, sem fresta
        let olho = olho.map(|v| libm::floor(v * 1024.0 + 0.5) / 1024.0); let (forca, _) = j.ceu(parcial); let longe = j.raio as f32 * 16.0;
        let paleta = (vd.shaders && self.prepara_sol()).then(|| luz::paleta((j.tempo as f32 + parcial) % 24000.0, j.clima.quanto(parcial).0, j.dias % 8, f32::from(vd.brilho) / 100.0)); if let Some(p) = &paleta { self.sombras(q, olho, p); }
        let giro = olhar(yaw, pitch); let m = vezes(&perspectiva(fov, 16.0 / 9.0, 0.05, (longe.max(if vd.ver_longe { f32::from(vd.longe) * 16.0 } else { 0.0 }) * 1.5 + 64.0).max(320.0)), &giro); let v = Visao::nova(&m); q.matriz(&m);
        let Nevoa { dentro, ini, fim, cor: c } = nevoa(j, olho, parcial, [yaw, pitch], vd); let submerso = dentro != Meio::Ar; let paleta = paleta.as_ref(); let c = paleta.filter(|_| !submerso).map_or(c, |p| luz::argb(luz::revela(p.em({ let d = direcao(yaw, 0.0); [d[0], 0.0, d[2]] })))); let ceu = c; let f = [16, 8, 0].map(|s| (c >> s & 255) as f32 / 255.0);
        // sol e lua, sem névoa e atrás de tudo
        q.vs(6, &[[0.0, 1.0, 0.0, 0.0], [forca, 0.04, 1.0, f32::from(vd.brilho) / 100.0], [4.0, -3.0, 0.0, 1.0]]); q.ps(0, &[[0.0; 4], [f[0], f[1], f[2], 0.0]]);
        let limpo = 1.0 - j.clima.quanto(parcial).0; if !submerso {
            self.soltos.clear(); let a = (j.tempo as f32 + parcial) / 24000.0 * core::f32::consts::TAU;
            // o céu do Java é um disco 16 blocos acima da câmera que some na névoa: azul em cima, da cor dela no horizonte
            let topo = paleta.map_or(crate::mat4::UM, |_| luz::pende()); if let Some(p) = paleta { self.ceu_dos_shaders(p); q.geral(&self.soltos, 0, T_BLOCOS); self.soltos.clear(); self.clarao_do_sol(p); q.geral(&self.soltos, SOMA, T_BLOCOS); self.soltos.clear(); }
            else if vd.ceu { const H: [f32; 10] = [0.0, 4.0, 7.0, 10.0, 14.0, 19.0, 27.0, 40.0, 60.0, 90.0]; let z = j.ceu(parcial).1; let mistura = |g: f32| { let k = (16.0 / (libm::sinf(g.to_radians()).max(1e-3) * longe.min(192.0))).min(1.0); [16, 8, 0].into_iter().fold(0xFF00_0000u32, |t, s| { let (a, b) = ((z >> s & 255) as f32, (c >> s & 255) as f32); t | ((a + (b - a) * k) as u32) << s }) };
                let em = |g: f32, i: i32, c: u32| { let (g, w) = (g.to_radians(), i as f32 / 24.0 * core::f32::consts::TAU); vert([libm::cosf(g) * libm::cosf(w) * 80.0, libm::sinf(g) * 80.0, libm::cosf(g) * libm::sinf(w) * 80.0], tex::BRANCO, [0.5, 0.5], c) };
                for n in 1..H.len() { let (p, q) = (mistura(H[n - 1]), mistura(H[n])); for i in 0..24 { self.soltos.extend([em(H[n - 1], i, p), em(H[n], i, q), em(H[n], i + 1, q), em(H[n - 1], i + 1, p)]); } } q.geral(&self.soltos, 0, T_BLOCOS); self.soltos.clear(); }
            // clarão do nascer e do pôr do sol: um disco que sobe do horizonte para o lado do sol
            let h = libm::sinf(a); let lado = if libm::cosf(a) >= 0.0 { 1.0 } else { -1.0 }; if paleta.is_none() && h.abs() < 0.4 { let f = h / 0.4 * 0.5 + 0.5; let t = 1.0 - (1.0 - libm::sinf(f * core::f32::consts::PI)) * 0.99; let t = t * t; let k = |v: f32| (v * 255.0) as u32; let c = k(f * 0.3 + 0.7) << 16 | k(f * f * 0.7 + 0.2) << 8 | 51; let anel = |i: i32| { let g = i as f32 / 16.0 * core::f32::consts::TAU; vert([lado * libm::cosf(g) * 72.0, libm::cosf(g) * 24.0 * t, libm::sinf(g) * 72.0], tex::BRANCO, [0.5, 0.5], c) }; let meio = vert([lado * 60.0, 0.0, 0.0], tex::BRANCO, [0.5, 0.5], k(t) << 24 | c); for i in 0..16 { self.soltos.extend([meio, anel(i), anel(i + 1), anel(i + 1)]); } q.geral(&self.soltos, MISTURA, T_BLOCOS); self.soltos.clear(); }
            let luzes = (1.0 - (h * 2.0 + 0.25)).clamp(0.0, 1.0); let luzes = luzes * luzes * 0.5 * limpo; if luzes > 0.01 { let g = vezes(&topo, &gira(2, a)); let c = ((luzes * 255.0) as u32) << 24 | 0xFF_FFFF; for p in &self.estrelas { let p = aplica(&g, *p); self.soltos.push(vert([p[0], p[1], p[2]], tex::BRANCO, [0.5, 0.5], c)); } }
            // sol e lua em quatro pedaços de 16 pontos, somados ao céu
            for (t, k, tam) in [(tex::SOL_0, 0.0, 18.0f32), (tex::LUA0_0 + 4 * (j.dias % 8) as u16, core::f32::consts::PI, 12.0)] { let g = vezes(&topo, &gira(2, a + k)); let sol = k == 0.0; for i in 0..4u16 { for (x, y) in [(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)] { let (u, w) = (f32::from(i % 2) + x - 1.0, f32::from(i / 2) + y - 1.0); let p = aplica(&g, [60.0, if sol { w } else { -w } * tam, if sol { u } else { -u } * tam]); let e = |v: f32| 0.002 + v * 0.996; self.soltos.push(vert([p[0], p[1], p[2]], t + i, [e(x), e(y)], ((limpo * 255.0) as u32) << 24 | 0xFF_FFFF)); } } }
            q.geral(&self.soltos, MISTURA | SOMA, T_BLOCOS);
        }
        let k = 1.0 / (ini - fim); let nevoa = [k, -k * fim, if paleta.is_some() && !submerso { -0.0029 * (1.0 + 5.0 * (1.0 - limpo)) } else { 0.0 }, 1.0]; q.vs(6, &[nevoa]); if let Some(p) = paleta { self.liga_luz(q, j, olho, parcial, p, &m, forca, submerso.then_some(f)); }
        self.acha(j, olho, longe, &v, vd.suave && !vd.ver_longe, vd.ver_longe && !submerso); let tracos = self.esconde(j, olho, longe, &v, vd.ver_longe && !submerso); let vis = core::mem::take(&mut self.vis); self.vistas = vis.len() as u32; let base = self.base; let mut surgia = false;
        let mut lugar = |q: &mut Quadro, w: &Visto, uv: [f32; 3]| { let o = w.o; q.vs(4, &[[o[0], o[1], o[2], if uv[2] == 0.0 { crate::cena::PARADA as f32 } else { 0.0 }], [1.0 / 256.0, uv[0], uv[1], uv[2]]]); if w.surge > 0.0 || surgia { surgia = w.surge > 0.0; q.vs(6, &[[nevoa[0], nevoa[1] - w.surge, nevoa[2], 1.0]]); } }; let uv = [1.0 / 4096.0, 1.0 / (tex::ALTO * 8) as f32, 1.0 / 8192.0];
        let cru = |q: &mut Quadro, p: Pedaco, e: u32, t: i32| if p.n > 0 { q.cru(unsafe { base.add(p.p as usize) }, p.n, e, t); };
        for w in &vis { if w.s.solido.n > 0 { lugar(q, w, uv); cru(q, w.s.solido, Z | Z_GRAVA | FUNDO_SOME, T_BLOCOS); } }
        q.ps(0, &[[0.4, 0.0, 0.0, 0.0]]);
        for w in &vis { let m = if w.d < MIOLO * MIOLO && vd.folhas { w.s.miolo } else { Pedaco::default() }; if w.s.recorte.n + m.n == 0 { continue; } lugar(q, w, uv); for p in [w.s.recorte, m] { cru(q, p, Z | Z_GRAVA | FUNDO_SOME | RECORTE, T_BLOCOS); } }
        let mut aguas: Vec<crate::longe::Traco> = Vec::new();
        // o terreno distante, onde não há malha de verdade; quem tapa mais já foi desenhado
        if let Some(l) = self.longe.as_ref().filter(|_| vd.ver_longe && !submerso) {
            q.ps(0, &[[0.0; 4]]); for t in tracos { if t.agua { aguas.push(t); continue; } q.vs(4, &[[t.o[0], t.o[1], t.o[2], 0.0], [1.0 / 16.0, uv[0], uv[1], uv[2]]]); q.vs(6, &[[nevoa[0], nevoa[1] - t.surge, nevoa[2], 1.0]]); q.cru(unsafe { l.base().add(t.p as usize) }, t.n, Z | Z_GRAVA | FUNDO_SOME, T_BLOCOS); } q.vs(6, &[nevoa]); q.ps(0, &[[0.4, 0.0, 0.0, 0.0]]);
        }
        if let Some(f) = fnaf() { for w in &vis { if w.s.modelos.n > 0 { lugar(q, w, [1.0 / (f.folha[0] * 8.0), 1.0 / (f.folha[1] * 8.0), 0.0]); cru(q, w.s.modelos, Z | Z_GRAVA | FUNDO_SOME | RECORTE, T_FNAF); } } }
        q.vs(6, &[nevoa]); q.ps(0, &[[0.0; 4]]); self.mira(q, j, olho); self.soltos(q, j, olho, parcial); self.corpos(q, j, olho, parcial, &giro, (visao > 0 && mao.is_some()).then(|| (mao.unwrap_or(0), pele)));
        // com os shaders a água lê a tela pronta: o que está atrás dela, torto, e o reflexo da paisagem
        let espelho = paleta.is_some() && !submerso && (!aguas.is_empty() || vis.iter().any(|w| w.s.agua.n > 0)); if espelho { q.copia_cena(T_TELA); if let Some(p) = paleta { self.liga_agua(q, j, olho, p, &m); } }
        // a água distante é um plano só, sem nada dela por trás
        if let Some(l) = self.longe.as_ref().filter(|_| !aguas.is_empty()) { aguas.sort_unstable_by(|a, b| { let d = |t: &crate::longe::Traco| t.o[0] * t.o[0] + t.o[2] * t.o[2]; d(b).total_cmp(&d(a)) }); for t in &aguas { q.vs(4, &[[t.o[0], t.o[1], t.o[2], 0.0], [1.0 / 16.0, uv[0], uv[1], uv[2]]]); q.vs(6, &[[nevoa[0], nevoa[1] - t.surge, nevoa[2], 1.0]]); q.cru(unsafe { l.base().add(t.p as usize) }, t.n, if espelho { Z | Z_GRAVA | FUNDO_SOME | AGUA } else { Z | Z_GRAVA | FUNDO_SOME | MISTURA }, T_BLOCOS); } q.vs(6, &[nevoa]); }
        // primeiro só a profundidade da água, depois a cor: uma face dela nunca aparece através da outra, e o fundo continua à vista
        if espelho { for w in &vis { if w.s.agua.n > 0 { lugar(q, w, uv); cru(q, w.s.agua, Z | Z_GRAVA | FUNDO_SOME | AGUA, T_BLOCOS); } } }
        for e in if submerso { &[Z | Z_GRAVA | FUNDO_SOME | MISTURA][..] } else { &[Z | Z_GRAVA | FUNDO_SOME | SEM_COR, Z | Z_GRAVA | FUNDO_SOME | MISTURA] } { for w in vis.iter().rev() { for (n, p) in [w.s.agua, w.s.vidro].into_iter().enumerate() { if p.n > 0 && !(n == 0 && espelho) && (n == 0 || e & SEM_COR == 0) { lugar(q, w, uv); cru(q, p, *e, T_BLOCOS); } } } }
        self.vis = vis; q.vs(6, &[nevoa]);
        if !submerso && vd.nuvens { self.nuvens(q, j, olho, parcial, forca, ceu); }
        if j.clima.chuva[1] > 0.0 || !j.clima.raios.is_empty() { q.vs(6, &[nevoa]); q.ps(0, &[[0.0; 4], [f[0], f[1], f[2], 0.0]]); self.tempo(q, j, olho, parcial, forca, vd.entidades >= 100, submerso); }
        q.vs(6, &[[0.0, 1.0, 0.0, 0.0]]); if let Some(m) = mao.filter(|_| visao == 0) { self.mao(q, j, m, parcial, if vd.balanco { fov } else { -fov }, forca, pele); }
    }
    /// Os shaders foram pedidos e a memória deles não coube.
    pub fn sem_sol(&self) -> bool { self.sol.estado == 2 }
    /// Quantas vezes o mapa de sombra já foi feito.
    pub fn sombras_feitas(&self) -> u32 { self.sol.refeitas }
    /// Pede a memória dos shaders na primeira vez, e só no quadro seguinte desenha nela. Falso se não coube: o jogo segue sem eles.
    fn prepara_sol(&mut self) -> bool {
        if self.sol.estado == 0 { let ok = gpu::alvo(T_SOMBRA, luz::LADO, luz::LADO) && gpu::alvo(T_TELA, 1280, 720) && gpu::textura(T_ONDAS, 128, 128, 1, &luz::ondas(128)); self.sol.estado = if ok { 1 } else { 2 }; return false; } self.sol.estado == 1
    }
    /// O brilho das criaturas e itens já vem escurecido; aqui vai a cor da hora e o que falta de claridade.
    fn cor_solta(p: &Paleta, forca: f32) -> [f32; 3] { let t = luz::revela(core::array::from_fn(|i| p.ceu[i] + p.direta[i] * p.forca * 0.55)); let k = modelo::clarao(15, forca).max(0.05); t.map(|v| (v / k).min(1.35)) }
    /// Refaz o mapa de sombra se o sol andou, se o jogador saiu do meio ou se o mundo mudou.
    fn sombras(&mut self, q: &mut Quadro, olho: [f64; 3], p: &Paleta) {
        let hora = brilho::hora(); let s = &self.sol; let passou = hora.wrapping_sub(s.quando); let saiu = (0..3).map(|i| (olho[i] - s.meio[i]) * (olho[i] - s.meio[i])).sum::<f64>(); let girou = luz::ponto(s.luz, p.luz) < 0.999_96; let mudou = s.malhas != self.refeitas;
        if !(s.refeitas == 0 || saiu > 1024.0 || s.refeitas < 4 && passou > 150 || passou > 200 && (saiu > 100.0 || girou && passou > 1000 || mudou && passou > 700)) { return; }
        let m = luz::do_sol(p.luz); let v = Visao::nova(&m); let olho = olho.map(libm::round); self.sol = Sol { estado: 1, meio: olho, luz: p.luz, quando: hora, malhas: self.refeitas, refeitas: self.sol.refeitas + 1 }; let (malhas, base) = (&self.malhas, self.base);
        q.sombra(luz::LADO, T_SOMBRA, |q| {
            q.matriz(&m); q.vs(8, &[[4.0, -3.0, 0.0, 1.0]]); q.ps(3, &[[1.0 / luz::LADO as f32, luz::LADO as f32, 255.0, 0.5]]); q.ps(6, &[[1.0, 1.0 / 255.0, 0.0, 0.0]]); let mut l: Vec<([f32; 3], &Pedacos)> = Vec::with_capacity(256);
            for c in malhas.iter().flatten() { let (x, z) = ((f64::from(c.x * 16) - olho[0]) as f32, (f64::from(c.z * 16) - olho[2]) as f32); if (x + 8.0).abs().max((z + 8.0).abs()) > luz::RAIO * 1.6 { continue; } for (y, p) in c.p.iter().enumerate() { if c.escura >> y & 1 != 0 || p.solido.n + p.recorte.n + p.modelos.n == 0 { continue; } let o = [x, (f64::from(y as i32 * 16 + FUNDO) - olho[1]) as f32, z]; if v.ve(o, o.map(|v| v + 16.0)) { l.push((o, p)); } } }
            for corte in [0.0, 0.4] { q.ps(0, &[[corte, 0.0, 0.0, 0.0]]); for (o, p) in &l { let p = if corte == 0.0 { p.solido } else { p.recorte }; if p.n == 0 { continue; } q.vs(4, &[[o[0], o[1], o[2], 0.0], [1.0 / 256.0, 1.0 / 4096.0, 1.0 / (tex::ALTO * 8) as f32, 1.0 / 8192.0]]); q.cru(unsafe { base.add(p.p as usize) }, p.n, Z | Z_GRAVA | if corte > 0.0 { RECORTE } else { 0 } | SOMBRA, T_BLOCOS); } }
            if let Some(f) = fnaf() { for (o, p) in &l { if p.modelos.n > 0 { q.vs(4, &[[o[0], o[1], o[2], 0.0], [1.0 / 256.0, 1.0 / (f.folha[0] * 8.0), 1.0 / (f.folha[1] * 8.0), 0.0]]); q.cru(unsafe { base.add(p.modelos.p as usize) }, p.modelos.n, Z | Z_GRAVA | RECORTE | SOMBRA, T_FNAF); } } }
        });
    }
    /// Passa para os shaders as cores da hora, o mapa de sombra e o vento.
    #[allow(clippy::too_many_arguments)]
    fn liga_luz(&mut self, q: &mut Quadro, j: &Jogo, olho: [f64; 3], parcial: f32, p: &Paleta, m: &Mat4, forca: f32, nevoa: Option<[f32; 3]>) {
        let _ = m; let l4 = |c: [f32; 3], w: f32| [c[0], c[1], c[2], w]; let sol = p.faces(); let k = luz::CLAREZA; let dois = |v: &[f32; 8]| [[v[0], v[1], v[2], v[3]], [v[4], v[5], v[6], v[7]]]; let [s0, s1] = dois(&sol); let [k0, k1] = dois(&k);
        // o mapa foi feito em volta de outro ponto: leva a diferença na última coluna
        let g = luz::do_sol(self.sol.luz); let d: [f32; 3] = core::array::from_fn(|i| (olho[i] - self.sol.meio[i]) as f32); let linha = |r: [f32; 4], k: f32, s: f32| [r[0] * k, r[1] * k, r[2] * k, (luz::ponto([r[0], r[1], r[2]], d) + r[3]) * k + s];
        let t = (f64::from(j.tempo_total) + f64::from(parcial)) / 20.0 * core::f64::consts::PI; let v = (olho[0] - olho[1], olho[2] - olho[0]); let fase = |a: f64, b: f64| { let r = (a * t + b) / core::f64::consts::TAU + 0.5; (r - libm::floor(r)) as f32 };
        let (baixo, soma) = match nevoa { Some(f) => (f, [0.0; 3]), None => (p.longe, p.soma()) }; let forte = 0.035 * (1.0 + j.clima.quanto(parcial).0 * 0.6);
        q.vs(9, &[[0.0, 1.0, 2.0, 3.0], s0, s1, k0, k1, l4(p.ceu, 0.0), l4(p.minima, 0.0), l4(p.tocha, 0.0), linha(g[0], 0.5, 0.5), linha(g[1], -0.5, 0.5), linha(g[2], 1.0, 0.0), l4(baixo, 0.0), l4(soma, 0.0), l4(p.sol, 0.1), [fase(0.8, v.0), fase(1.25, v.1), fase(1.4, v.0), fase(1.45, v.1)], [1.0 / core::f32::consts::TAU, core::f32::consts::TAU, -core::f32::consts::PI, 0.5], [0.125, -(luz::RAIO - 10.0) * 0.125, 0.0, forte]]); q.vs(29, &dois(&luz::folgas(self.sol.luz).map(|v| v / luz::FUNDURA)));
        let u = 1.0 / luz::LADO as f32; q.ps(2, &[l4(p.direta, 0.0), [u, luz::LADO as f32, 255.0, 0.5], luz::CURVA, [u * 0.5, u * 0.5, u * 1.5, u * 1.5], [1.0, 1.0 / 255.0, 0.0, 0.0]]); q.ps(23, &[l4(Self::cor_solta(p, forca), 1.0)]);
        q.textura_em(2, T_SOMBRA, 0); q.luz = true;
    }
    /// A água dos shaders, com a tela já copiada.
    fn liga_agua(&mut self, q: &mut Quadro, j: &Jogo, olho: [f64; 3], p: &Paleta, m: &Mat4) {
        let volta = |v: f64, n: f64| (v - libm::floor(v / n) * n) as f32; let t = volta(f64::from(brilho::hora()) / 1000.0 * 0.04, 32.0); let l4 = |c: [f32; 3], w: f32| [c[0], c[1], c[2], w]; let limpo = 1.0 - j.clima.quanto(1.0).0;
        q.vs(26, &[[volta(olho[0], 160.0), volta(olho[2], 160.0), volta(olho[1], 160.0), 0.2], l4(p.direta, 0.0), [0.05, 0.15, 0.21, 0.0]]);
        // da posição para o ponto da tela: x e y de 0 a 1, ainda por dividir por w
        let u = core::array::from_fn(|i| 0.5 * m[0][i] + 0.5 * m[3][i]); let v = core::array::from_fn(|i| 0.5 * m[3][i] - 0.5 * m[1][i]); let baixo: [f32; 3] = core::array::from_fn(|i| p.longe[i] + p.soma()[i] * 0.2);
        q.ps(7, &[[0.1, 0.03125, 0.125, 76.0], [t, -t, 0.0, 0.0], l4(baixo, 0.0), l4(p.alto, 0.0), u, v, m[3], l4(p.luz, 0.0), l4(if p.sol[1] > 0.0 { p.sol_na_agua } else { p.sol_na_agua.map(|v| v * 0.5) }, limpo), [0.66, 1.0, 1.2, -1.43], [0.9, 0.05, -2.0, 1.0], [0.4, 0.075, 10.0, -1.0], [0.05, 1.33, 0.8, 50.0], [0.95, 1.0, 1.0, 0.5], [-0.23, -0.01, 0.26, 1e-4], [400.0, -399.4, 0.0, 0.0]]);
        q.textura_em(2, T_SOMBRA, 0); q.textura_em(3, T_ONDAS, 3); q.textura_em(4, T_TELA, 5);
    }
    /// O céu inteiro, em anéis: horizonte, meio e alto, com o lado do sol mais claro.
    fn ceu_dos_shaders(&mut self, p: &Paleta) {
        const H: [f32; 12] = [-30.0, -4.0, 0.0, 3.0, 7.0, 12.0, 18.0, 26.0, 36.0, 50.0, 68.0, 90.0]; const L: usize = 24; let mut antes: Vec<([f32; 3], u32)> = Vec::new();
        for g in H { let g = g.to_radians(); let anel: Vec<([f32; 3], u32)> = (0..=L).map(|i| { let w = i as f32 / L as f32 * core::f32::consts::TAU; let d = [libm::cosf(g) * libm::cosf(w), libm::sinf(g), libm::cosf(g) * libm::sinf(w)]; (d.map(|v| v * 80.0), luz::argb(luz::revela(p.em(d)))) }).collect();
            if !antes.is_empty() { for i in 0..L { for (q, c) in [antes[i], anel[i], anel[i + 1], antes[i + 1]] { self.soltos.push(vert(q, tex::BRANCO, [0.5, 0.5], c)); } } } antes = anel; }
    }
    /// Discos somados em volta do sol, cada vez mais fracos.
    fn clarao_do_sol(&mut self, p: &Paleta) {
        const R: [f32; 9] = [0.0, 2.0, 4.0, 6.5, 9.5, 13.0, 18.0, 25.0, 36.0]; let s = p.sol; let n = libm::sqrtf(s[0] * s[0] + s[2] * s[2]).max(1e-4); let x = [-s[2] / n, 0.0, s[0] / n]; let y = [s[1] * x[2], s[2] * x[0] - s[0] * x[2], -s[1] * x[0]]; let mut antes: Vec<([f32; 3], u32)> = Vec::new();
        for g in R { let k = libm::powf(1.0 - g / 90.0, 25.0) - libm::powf(1.0 - R[8] / 90.0, 25.0); let c = luz::argb(p.clarao.map(|v| v * k * 0.9)); let g = g.to_radians(); let anel: Vec<([f32; 3], u32)> = (0..=20).map(|i| { let w = i as f32 / 20.0 * core::f32::consts::TAU; let (a, b) = (libm::sinf(g) * libm::cosf(w), libm::sinf(g) * libm::sinf(w)); (core::array::from_fn(|i| (s[i] * libm::cosf(g) + x[i] * a + y[i] * b) * 80.0), c) }).collect();
            if !antes.is_empty() { for i in 0..20 { for (q, c) in [antes[i], anel[i], anel[i + 1], antes[i + 1]] { self.soltos.push(vert(q, tex::BRANCO, [0.5, 0.5], c)); } } } antes = anel; }
    }
    /// Seções que a câmera pode ver, das mais perto para as mais longe. Sai da seção da câmera e só passa de uma para outra por onde não há parede, como no Java: cavernas e o subsolo ficam de fora.
    fn acha(&mut self, j: &Jogo, olho: [f64; 3], longe: f32, v: &Visao, suave: bool, inteiras: bool) {
        let mut vis = core::mem::take(&mut self.vis); vis.clear(); self.pedidas.clear(); let q = olho.map(crate::mundo::floor_i32); let (cx, cy, cz) = (q[0] >> 4, (q[1] - FUNDO) >> 4, q[2] >> 4); let r = j.raio + 1; let hora = brilho::hora(); let alto = (self.alto.max(cy) + 1).min(SECOES as i32 - 1);
        let o = |x: i32, y: i32, z: i32| [(f64::from(x * 16) - olho[0]) as f32, (f64::from(y * 16 + FUNDO) - olho[1]) as f32, (f64::from(z * 16) - olho[2]) as f32];
        let mut poe = |c: &Coluna, y: i32, o: [f32; 3]| { if inteiras && !c.pronta { return; } let s = c.p[y as usize]; if s.todos().iter().all(|p| p.n == 0) { return; } let m = o.map(|v| v + 8.0); let h = m[0] * m[0] + m[2] * m[2]; let f = if s.modelos.n > 0 { 5.0 } else { 0.0 }; if h < (longe + 12.0) * (longe + 12.0) && v.ve(o.map(|v| v - f), o.map(|v| v + 16.0 + f)) { vis.push(Visto { d: h + m[1] * m[1], o, s, surge: if suave { 1.0 - hora.wrapping_sub(c.nasceu) as f32 / 700.0 } else { 0.0 } .clamp(0.0, 1.0) }); } };
        if !(0..SECOES as i32).contains(&cy) || j.mundo.reg.tapa(j.mundo.bloco(BlockPos { x: q[0], y: q[1], z: q[2] })) { for c in self.malhas.iter().flatten() { for y in 0..=alto { poe(c, y, o(c.x, y, c.z)); } } }
        else {
            self.quadro = self.quadro.wrapping_add(1).max(1); let quadro = self.quadro; let n = |x, y, z| vaga(x, z) * SECOES + y as usize; self.nos[n(cx, cy, cz)] = No { quadro, veio: 0, foi: 0 }; self.fila.clear(); self.fila.push((cx, cy, cz)); let mut i = 0;
            while let Some(&(x, y, z)) = self.fila.get(i) {
                i += 1; let no = self.nos[n(x, y, z)]; let c = self.malhas[vaga(x, z)].as_ref().filter(|c| (c.x, c.z) == (x, z)); if let Some(c) = c { poe(c, y, o(x, y, z)); } let mut abre = c.map_or([63; 6], |c| c.v[y as usize]); if c.is_some_and(|c| c.adia & c.escura & 1 << y != 0) { if self.pedidas.len() < 256 { self.pedidas.push((x, y, z)); } abre = [0; 6]; }
                // para onde dá para ir a partir dos lados por onde se entrou
                let sai = if no.veio == 0 { 63 } else { (0..6).filter(|d| no.veio >> d & 1 != 0).fold(0, |m, d| m | abre[d ^ 1]) };
                for (d, k) in crate::blocos::DIR.iter().enumerate() {
                    if sai >> d & 1 == 0 || no.foi >> (d ^ 1) & 1 != 0 { continue; } let (a, b, e) = (x + k[0], y + k[1], z + k[2]); if !(0..=alto).contains(&b) || (a - cx) * (a - cx) + (e - cz) * (e - cz) > r * r + 1 { continue; }
                    let w = &mut self.nos[n(a, b, e)]; if w.quadro == quadro { w.veio |= 1 << d; continue; } let p = o(a, b, e); if !v.ve(p, p.map(|v| v + 16.0)) { continue; } *w = No { quadro, veio: 1 << d, foi: no.foi | 1 << d }; self.fila.push((a, b, e));
                }
            }
        }
        vis.sort_unstable_by(|a, b| a.d.total_cmp(&b.d)); self.vis = vis;
    }
    /// Tira do desenho o que está atrás dos morros e devolve o que mostrar do terreno distante, do mais perto para o mais longe.
    fn esconde(&mut self, j: &Jogo, olho: [f64; 3], longe: f32, v: &Visao, ver_longe: bool) -> Vec<crate::longe::Traco> {
        let malhas = &self.malhas; let r = j.raio + 1; let (cx, cz) = (crate::mundo::floor_i32(olho[0]) >> 4, crate::mundo::floor_i32(olho[2]) >> 4); let mut tracos: Vec<crate::longe::Traco> = Vec::new(); let mut l: Vec<(f32, u16, u16, Area, f32)> = Vec::with_capacity(512);
        // três tipos na mesma fila, por distância: 0 morro, 1 seção, 2 peça distante
        for c in malhas.iter().flatten().filter(|c| c.pronta) { let h = (f64::from(c.cheia * 16 + FUNDO) - olho[1]) as f32; if h < 2.0 { continue; } let a = Area::nova((f64::from(c.x * 16) - olho[0]) as f32, (f64::from(c.z * 16) - olho[2]) as f32, 16.0); l.push((a.dist()[1], 0, 0, a, h)); }
        if let Some(d) = self.longe.as_ref().filter(|_| ver_longe) {
            let perto = |x: i32, z: i32| { let (dx, dz) = ((f64::from(x * 16 + 8) - olho[0]) as f32, (f64::from(z * 16 + 8) - olho[2]) as f32); dx * dx + dz * dz < (longe + 12.0) * (longe + 12.0) && (x - cx) * (x - cx) + (z - cz) * (z - cz) <= r * r + 1 && malhas[vaga(x, z)].as_ref().is_some_and(|m| (m.x, m.z) == (x, z) && m.pronta) };
            d.tracos(olho, |a, b| v.ve(a, b), &perto, j.raio, &mut |t| tracos.push(t)); d.morros(olho, &perto, &mut |p, lado, h| { let a = Area::nova(p[0], p[1], lado); l.push((a.dist()[1], 0, 0, a, h)); });
        }
        // abaixo do pé dos morros pode haver caverna: o que está lá, ou é visto de lá, não se tira
        let pe = (f64::from(PE as i32 * 16 + FUNDO) - olho[1]) as f32; self.escondidas = 0; if l.is_empty() || pe > 0.0 { tracos.sort_by(|a, b| { let d = |t: &crate::longe::Traco| Area::nova(t.o[0], t.o[2], t.lado).dist()[0]; d(a).total_cmp(&d(b)) }); return tracos; }
        for (i, w) in self.vis.iter().enumerate() { let a = Area::nova(w.o[0], w.o[2], 16.0); l.push((a.dist()[0], 1, i as u16, a, w.o[1] + 17.0)); } for (i, t) in tracos.iter().enumerate() { let a = Area::nova(t.o[0], t.o[2], t.lado); l.push((a.dist()[0], 2, i as u16, a, t.topo + t.o[1] + 1.0)); }
        l.sort_unstable_by(|a, b| a.0.total_cmp(&b.0)); self.morro = Morro::novo(); let mut fica = alloc::vec![true; self.vis.len()]; let mut novos = Vec::with_capacity(tracos.len());
        for (_, tipo, i, a, h) in &l { if *tipo == 0 { self.morro.poe(a, *h); } else if *h > pe + 16.0 && self.morro.tapa(a, *h) { self.escondidas += 1; if *tipo == 1 { fica[usize::from(*i)] = false; } } else if *tipo == 2 { novos.push(tracos[usize::from(*i)]); } }
        let mut n = 0; self.vis.retain(|_| { n += 1; fica[n - 1] }); novos
    }
    /// Itens no chão: giram e sobem e descem.
    fn soltos(&mut self, q: &mut Quadro, j: &Jogo, olho: [f64; 3], parcial: f32) {
        let mut v = core::mem::take(&mut self.soltos); v.clear(); let forca = j.ceu(parcial).0;
        for s in &j.soltos {
            let d: [f32; 3] = core::array::from_fn(|i| (s.antes[i] + (s.pos[i] - s.antes[i]) * f64::from(parcial) - olho[i]) as f32); if d.iter().map(|v| v * v).sum::<f32>() > 1024.0 * self.alcance * self.alcance || v.len() > 40_000 { continue; }
            let t = s.idade as f32 + parcial; let sobe = libm::sinf(t / 10.0) * 0.1 + 0.1; let chato = modelo::plano(&j.mundo.reg, s.i); let k = if chato { 0.5 } else { 0.25 };
            let q = s.pos.map(crate::mundo::floor_i32); let c = modelo::clarao(j.mundo.luz(BlockPos { x: q[0], y: q[1], z: q[2] }), forca);
            for n in 0..(match s.i.n { 0..=1 => 1, 2..=16 => 2, 17..=32 => 3, 33..=48 => 4, _ => 5 }) { let e = n as f32; let m = vezes(&move_por([d[0], d[1] + sobe + if chato { 0.0 } else { 0.05 }, d[2]]), &vezes(&gira(1, t / 20.0), &vezes(&move_por(if chato { [0.0, 0.0, e * 0.08] } else { [e * 0.05, e * 0.04, e * 0.05] }), &vezes(&escala([k; 3]), &move_por([-0.5, 0.0, -0.5]))))); if s.i.id == crate::extras::ESCUDO { coisas::escudo(&vezes(&move_por([d[0], d[1] + sobe, d[2] + e * 0.05]), &gira(1, t / 20.0)), coisas::Modo::Chao, false, c, &mut self.coisas); continue; } modelo::item(&j.mundo.reg, &j.posse.itens, &self.mascara, s.i, &m, c, &mut v); if chato && brilho::tem(s.i) { brilho::no_mundo(s.i, modelo::figura(&j.mundo.reg, &j.posse.itens, s.i).0, &m, &mut self.brilhos); } }
        }
        if !v.is_empty() { q.ps(0, &[[0.4, 0.0, 0.0, 0.0]]); q.geral(&v, Z | Z_GRAVA | FUNDO_SOME | RECORTE, T_BLOCOS); q.ps(0, &[[0.0; 4]]); } if !self.brilhos.is_empty() { q.geral(&self.brilhos, Z | MISTURA | SOMA | FUNDO_SOME, T_BLOCOS); self.brilhos.clear(); } self.soltos = v;
    }
    /// Criaturas, jogador em terceira pessoa, flechas, TNT acesa e partículas.
    fn corpos(&mut self, q: &mut Quadro, j: &Jogo, olho: [f64; 3], parcial: f32, giro: &Mat4, eu: Option<(usize, u8)>) {
        let (mut v, mut w, mut z) = (core::mem::take(&mut self.corpos), core::mem::take(&mut self.soltos), core::mem::take(&mut self.claros)); v.clear(); w.clear(); z.clear(); let forca = j.ceu(parcial).0; let reg = &j.mundo.reg;
        let al = self.alcance; let longe = |p: [f32; 3], d: f32| p.iter().map(|v| v * v).sum::<f32>() > d * d * al * al; let onde = |a: [f64; 3], p: [f64; 3]| -> [f32; 3] { core::array::from_fn(|i| (a[i] + (p[i] - a[i]) * f64::from(parcial) - olho[i]) as f32) };
        let luz = |p: [f64; 3]| { let q = p.map(crate::mundo::floor_i32); modelo::clarao(j.mundo.luz(BlockPos { x: q[0], y: q[1], z: q[2] }), forca) };
        let mut bolas: Vec<([f32; 3], u16, f32)> = Vec::new();
        // brilho branco por cima: a mesma malha, um fio mais perto da câmera
        let clareia = |v: &[Vert], z: &mut Vec<Vert>, a: u32| z.extend(v.iter().map(|k| Vert { p: k.p.map(|x| x * 0.998), ..vert([0.0; 3], tex::BRANCO, [0.5, 0.5], a << 24 | 0xFF_FFFF) }));
        let [mut mv, mut mc] = core::mem::take(&mut self.mobs); mv.clear(); mc.clear(); let [mut nv, mut nc] = core::mem::take(&mut self.mods); nv.clear(); nc.clear(); self.quadro = self.quadro.wrapping_add(1); let agora = self.quadro;
        for b in &j.bichos {
            let p = onde(b.antes, b.pos); if longe(p, 64.0) || v.len() + mv.len() > 50_000 || nv.len() > 80_000 || aplica(giro, p)[2] > 4.0 { continue; } let c = luz([b.pos[0], b.pos[1] + b.tamanho().1 * 0.8, b.pos[2]]); let ini = v.len(); let m = if crate::ia::com_modelo(b) { let a = self.animas.entry(b.x.id).or_default(); a.visto = agora; crate::ia::desenha(b, a, b.x.id != 0 && b.x.id == j.ia.montado, p, parcial, c, libm::sqrtf(p.iter().map(|v| v * v).sum()) / 24.0, if b.tipo.0 < CRIATURAS { &mut mv } else { &mut nv }, if b.tipo.0 < CRIATURAS { &mut mc } else { &mut nc }) } else { Some(corpo::bicho(b, p, parcial, c, &mut v)) };
            if b.pavio > 0 && b.pavio / 4 % 2 == 1 { clareia(&v[ini..], &mut z, 0x80); } if let (Some(i), Some(m)) = (b.segura(), m) { modelo::item(reg, &j.posse.itens, &self.mascara, i, &corpo::na_mao(&m, if i.id == 261 { Jeito::Arco } else { Jeito::Ferramenta }, false), c, &mut w); }
            if b.fogo > 0 && b.vida > 0.0 { let (l, a) = b.tamanho(); fogo(p, l as f32, a as f32, giro, &mut w); }
        }
        if agora % 256 == 0 { self.animas.retain(|_, a| agora.wrapping_sub(a.visto) < 256); }
        if let Some((mao, pele)) = eu && !j.vida.morto {
            let g = &j.jogador; let p = onde(g.antes, g.pos); let (tronco, pescoco, passo, forca) = g.postura(parcial); let i = j.posse.inv[mao]; let c = luz(g.olho(1.0));
            let pose = Pose { anda: passo, quanto: forca, cabeca: [pescoco, g.pitch], tempo: j.tempo_total as f32 + parcial, golpe: if j.golpe >= 6 { 0.0 } else { (f32::from(j.golpe) + parcial) / 6.0 }, agachado: g.curvado() && g.deita[1] == 0.0, sentado: j.ia.montado != 0, segura: !i.vazia(), mira: j.quadro_arco().is_some(), armadura: j.posse.armadura, pele, nado: if j.dorme > 0 { 0.0 } else { g.deita[0] + (g.deita[1] - g.deita[0]) * parcial } };
            let deita = if j.dorme > 0 { -1.0 } else { g.deita[0] + (g.deita[1] - g.deita[0]) * parcial }; let onde_ = if deita == 0.0 { move_por(p) } else { vezes(&move_por(p), &corpo::deitado(if j.dorme > 0 { g.yaw } else { tronco }, deita, g.nadando)) }; let tronco = if j.dorme > 0 { g.yaw } else { tronco }; let m = corpo::jogador(&pose, &onde_, tronco, c, !0, &mut v); if j.vida.fogo > 0 { fogo(p, 0.6, 1.8, giro, &mut w); }
            for (e, i) in [i, j.posse.segunda].into_iter().enumerate() { if i.vazia() { continue; } if i.id == crate::extras::ESCUDO { let firme = j.escudo && j.esquerda == (e == 1); coisas::escudo(&corpo::na_mao(&m[e], Jeito::Mao, e == 1), if firme { coisas::Modo::CorpoFirme } else { coisas::Modo::Corpo }, e == 1, c, &mut self.coisas); continue; } let jeito = if i.id == 261 { Jeito::Arco } else if !modelo::plano(reg, i) { Jeito::Bloco } else if matches!(j.posse.itens.uso(i), crate::itens::Uso::Ferr(..) | crate::itens::Uso::Enxada(_)) || i.id == 280 { Jeito::Ferramenta } else { Jeito::Item }; let m = corpo::na_mao(&m[e], jeito, e == 1); match j.quadro_arco().filter(|_| i.id == 261 && j.esquerda == (e == 1)) { Some(t) => self.mascara.item(t, !0, &m, c, &mut w), None => modelo::item(reg, &j.posse.itens, &self.mascara, i, &m, c, &mut w) } }
        }
        for b in &j.botes { let p = onde(b.antes, b.pos); if longe(p, 64.0) || aplica(giro, p)[2] > 4.0 { continue; } coisas::bote(b, p, parcial, luz([b.pos[0], b.pos[1] + 0.6, b.pos[2]]), &mut self.coisas); coisas::tampa(b, p, parcial, &mut self.tampas); }
        for f in &j.flechas {
            let p = onde(f.antes, f.pos); if longe(p, 64.0) { continue; } let c = luz(f.pos); let n = f.dir.map(|v| v as f32); let l = libm::sqrtf(n.iter().map(|v| v * v).sum::<f32>()).max(1e-4);
            if f.i != 262 { bolas.push((p, j.posse.itens.textura(crate::itens::p(f.i, 0, 1)), c)); continue; } corpo::flecha(&vezes(&move_por(p), &vezes(&gira(1, libm::atan2f(n[0], n[2])), &gira(0, -libm::asinf((n[1] / l).clamp(-1.0, 1.0))))), c, &mut v);
        }
        for o in &j.orbes { let p = onde(o.antes, o.pos); if longe(p, 32.0) || w.len() > 60_000 { continue; } let (d, c) = ([giro[0][0], giro[0][1], giro[0][2]], [giro[1][0], giro[1][1], giro[1][2]]); let t = (o.idade as f32 + parcial) / 2.0; let r = ((libm::sinf(t) + 1.0) * 127.0) as u32; let b = ((libm::sinf(t + 4.188_79) + 1.0) * 0.1 * 255.0) as u32; let cor_ = 0xFF00_0000 | r << 16 | 0xFF00 | b;
            for (x, y) in [(-0.5, 0.75), (-0.5, -0.25), (0.5, -0.25), (0.5, 0.75)] { w.push(vert(core::array::from_fn(|i| p[i] + (d[i] * x + c[i] * y) * 0.3 + if i == 1 { 0.1 } else { 0.0 }), tex::ORBE_0 + o.desenho(), [x + 0.5, 0.75 - y], cor_)); } }
        for t in &j.caindo { let p = onde(t.antes, t.pos); if longe(p, 64.0) { continue; } modelo::bloco(reg, t.e, &move_por([p[0] - 0.5, p[1], p[2] - 0.5]), luz([t.pos[0], t.pos[1] + 0.5, t.pos[2]]), &mut w); }
        // blocos empurrados por pistão, no meio do caminho
        for t in &j.moveis {
            use crate::blocos::{DIR, e, id, meta}; let q = [t.p.x, t.p.y, t.p.z].map(f64::from); let p = onde(q, q); if longe(p, 64.0) { continue; } let c = [0usize, 1, 2, 3, 4, 5].into_iter().map(|d| luz([q[0] + 0.5 + f64::from(DIR[d][0]), q[1] + 0.5 + f64::from(DIR[d][1]), q[2] + 0.5 + f64::from(DIR[d][2])])).fold(0.0, f32::max); let anda = |d: usize, k: f32| move_por(core::array::from_fn(|i| p[i] + DIR[d][i] as f32 * k));
            if !t.parado { modelo::bloco(reg, t.e, &anda(t.d, t.falta(parcial)), c, &mut w); continue; }
            modelo::bloco(reg, t.e | 8, &move_por(p), c, &mut w); let f = (meta(t.e) & 7) as usize; modelo::bloco(reg, e(34, f as u16 | if id(t.e) == 29 { 8 } else { 0 }), &anda(f, 1.0 - ((f32::from(t.t) - 1.0 + parcial).max(0.0) * 0.5).min(1.0)), c, &mut w);
        }
        for t in &j.pavios {
            let p = onde(t.antes, t.pos); if longe(p, 64.0) { continue; } let f = 1.0 - (t.resta as f32 - parcial + 1.0) / 10.0; let k = if f > 0.0 { let f = f.min(1.0); 1.0 + f * f * f * f * 0.3 } else { 1.0 }; let ini = w.len();
            modelo::bloco(reg, crate::blocos::e(crate::blocos::TNT, 0), &vezes(&move_por([p[0], p[1] + 0.49 * k, p[2]]), &vezes(&escala([k * 0.98; 3]), &move_por([-0.5; 3]))), luz([t.pos[0], t.pos[1] + 0.5, t.pos[2]]), &mut w); if t.resta / 5 % 2 == 0 { clareia(&w[ini..], &mut z, 0x90); }
        }
        let (d, c) = ([giro[0][0], giro[0][1], giro[0][2]], [giro[1][0], giro[1][1], giro[1][2]]);
        for (p, t, k) in bolas { for (x, y) in [(-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0), (1.0, 1.0)] { w.push(vert(core::array::from_fn(|i| p[i] + (d[i] * x + c[i] * y) * 0.25), t, [(x + 1.0) / 2.0, (1.0 - y) / 2.0], modelo::escurece(!0, k))); } }
        for t in &j.partes {
            let p = onde(t.antes, t.pos); if longe(p, 32.0) || w.len() > 60_000 { continue; } let (cel, o, l) = t.arte.lugar(t.idade, t.vida); let k = t.tamanho(parcial); let cor_ = if t.brilha { t.cor } else { modelo::escurece(t.cor, luz(t.pos)) };
            for (x, y) in [(-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0), (1.0, 1.0)] { w.push(vert(core::array::from_fn(|i| p[i] + (d[i] * x + c[i] * y) * k), cel, [o[0] + (x + 1.0) / 2.0 * l, o[1] + (1.0 - y) / 2.0 * l], cor_)); }
        }
        q.ps(0, &[[0.4, 0.0, 0.0, 0.0]]); if !v.is_empty() { q.geral(&v, Z | Z_GRAVA | FUNDO_SOME | RECORTE, T_BICHOS); } if !w.is_empty() { q.geral(&w, Z | Z_GRAVA | RECORTE, T_BLOCOS); } q.ps(0, &[[0.0; 4]]); if !z.is_empty() { q.geral(&z, Z | FUNDO_SOME | MISTURA, T_BLOCOS); }
        if !self.coisas.is_empty() { q.ps(0, &[[0.4, 0.0, 0.0, 0.0]]); q.geral(&self.coisas, Z | Z_GRAVA | FUNDO_SOME | RECORTE, T_COISAS); q.ps(0, &[[0.0; 4]]); self.coisas.clear(); } if !self.tampas.is_empty() { q.geral(&self.tampas, Z | Z_GRAVA | FUNDO_SOME | SEM_COR, T_COISAS); self.tampas.clear(); }
        for (a, b, t) in [(&mv, &mc, crate::menu::T_MOBS), (&nv, &nc, T_FNAF)] { if !a.is_empty() { q.ps(0, &[[0.4, 0.0, 0.0, 0.0]]); q.geral(a, Z | Z_GRAVA | FUNDO_SOME | RECORTE, t); q.ps(0, &[[0.0; 4]]); } if !b.is_empty() { q.geral(b, Z | FUNDO_SOME | MISTURA, t); } }
        self.corpos = v; self.soltos = w; self.claros = z; self.mobs = [mv, mc]; self.mods = [nv, nc];
    }
    /// Chuva e neve em colunas viradas para a câmera, e os raios. As contas são as do Java: cada coluna cai no seu passo e a neve balança.
    #[allow(clippy::too_many_arguments)]
    fn tempo(&mut self, q: &mut Quadro, j: &Jogo, olho: [f64; 3], parcial: f32, forca: f32, muitas: bool, submerso: bool) {
        use crate::clima::{Cai, T_CHUVA, T_NEVE, cai, telhado}; let cheia = j.clima.quanto(parcial).0; let agora = j.tempo_total as u32; let r: i32 = if muitas { 10 } else { 6 }; let o = olho.map(crate::mundo::floor_i32); let rf = r as f32; let (mut a, mut b) = (core::mem::take(&mut self.soltos), core::mem::take(&mut self.claros)); a.clear(); b.clear();
        if cheia > 0.0 && !submerso { for z in o[2] - r..=o[2] + r { for x in o[0] - r..=o[0] + r {
            // o telhado de cada coluna vale por alguns ticks: olhar todas a cada quadro sairia caro
            let c = &mut self.colunas[((z & 31) * 32 + (x & 31)) as usize]; if c.0[0] != x || c.0[1] != z || agora.wrapping_sub(c.2) > 16 + (x as u32 ^ z as u32) % 16 { *c = ([x, z, telhado(&j.mundo, x, z)], Cai::Nada, agora); let y = c.0[2].max(o[1]); c.1 = cai(&j.mundo, BlockPos { x, y, z }); }
            let (teto, tipo) = (c.0[2], c.1); let (y0, y1) = ((o[1] - r).max(teto), (o[1] + r).max(teto)); if tipo == Cai::Nada || y0 >= y1 { continue; } let (dx, dz) = ((f64::from(x) + 0.5 - olho[0]) as f32, (f64::from(z) + 0.5 - olho[2]) as f32); let d2 = dx * dx + dz * dz; if d2 > rf * rf { continue; }
            let grao = (x.wrapping_mul(x).wrapping_mul(3121).wrapping_add(x.wrapping_mul(45_238_971)) ^ z.wrapping_mul(z).wrapping_mul(418_711).wrapping_add(z.wrapping_mul(13761))) as u32; let sorte = |k: u32| (grao.wrapping_mul(0x9E37_79B9).wrapping_add(k.wrapping_mul(0x85EB_CA6B)) >> 8 & 0xFFFF) as f32 / 65536.0;
            let l = libm::sqrtf(d2).max(1e-3); let (vx, vz) = (-dz / l * 0.5, dx / l * 0.5); let luz = modelo::clarao(j.mundo.luz(BlockPos { x, y: teto.max(o[1]), z }), forca); let perto = d2 / (rf * rf);
            let (u, w, alfa, luz, v) = if tipo == Cai::Chuva { (0.0, -((agora.wrapping_add(grao) & 31) as f32 + parcial) / 32.0 * (3.0 + sorte(1)), (1.0 - perto) * 0.5 + 0.5, luz, &mut a) } else { let t = agora as f32 % 100_000.0 + parcial; (sorte(2) + t * 0.01 * (sorte(3) - 0.5) * 0.6, -((agora & 511) as f32 + parcial) / 512.0 + sorte(4) + t * (sorte(5) - 0.5) * 0.001, (1.0 - perto) * 0.3 + 0.5, (luz * 3.0 + 1.0) / 4.0, &mut b) };
            let cor_ = modelo::escurece(((alfa * cheia * 255.0) as u32) << 24 | 0xFF_FFFF, luz); let (b0, b1) = ((f64::from(y0) - olho[1]) as f32, (f64::from(y1) - olho[1]) as f32); let w = libm::fmodf(w, 1.0); let base = (y0 & 3) as f32 * 0.25; let alto = (y1 - y0) as f32 * 0.25;
            for (s, y, t) in [(-1.0, b1, base), (1.0, b1, base), (1.0, b0, base + alto), (-1.0, b0, base + alto)] { v.push(Vert { p: [dx + vx * s, y, dz + vz * s], uv: [(s + 1.0) * 0.5 + u, t + w], c: cor(cor_) }); }
        } } }
        for (v, t) in [(&a, T_CHUVA), (&b, T_NEVE)] { if !v.is_empty() { q.geral(v, Z | MISTURA, t); } }
        // raio: um tronco de oito degraus de 16 blocos, em quatro camadas somadas à tela, e dois galhos
        a.clear(); for r in &j.clima.raios { let base: [f32; 3] = core::array::from_fn(|i| (r.pos[i] - olho[i]) as f32); let mut s = r.semente ^ u32::from(r.resta / 3).wrapping_mul(0x9E37_79B9); let mut n = |k: u32| { s ^= s << 13; s ^= s >> 17; s ^= s << 5; (s >> 4) % k }; let mut x = [[0.0f32; 2]; 9]; for i in (0..8).rev() { x[8 - i] = [x[7 - i][0] + n(11) as f32 - 5.0, x[7 - i][1] + n(11) as f32 - 5.0]; }
            let mut galhos = alloc::vec![(x, 0usize, 8usize)]; for k in [5usize, 6] { let mut g = x; for i in (0..k).rev() { g[i] = [g[i + 1][0] + n(31) as f32 - 15.0, g[i + 1][1] + n(31) as f32 - 15.0]; } galhos.push((g, k - 3, k)); }
            for camada in 0..4 { let grosso = 0.1 + camada as f32 * 0.2; for (g, de, ate) in &galhos { for i in *de..*ate { let (p, k) = (g[i], g[i + 1]); let (e0, e1) = (grosso * (1.0 + i as f32 * 0.1), grosso * (1.1 + i as f32 * 0.1)); for (c0, c1) in [([-1.0, -1.0], [1.0, -1.0]), ([1.0, -1.0], [1.0, 1.0]), ([1.0, 1.0], [-1.0, 1.0]), ([-1.0, 1.0], [-1.0, -1.0])] { let v = |p: [f32; 2], c: [f32; 2], e: f32, y: usize| vert([base[0] + p[0] + c[0] * e, base[1] + y as f32 * 16.0, base[2] + p[1] + c[1] * e], tex::BRANCO, [0.5, 0.5], 0x4C73_7380); a.extend([v(p, c0, e0, i), v(p, c1, e0, i), v(k, c1, e1, i + 1), v(k, c0, e1, i + 1)]); } } } }
        }
        if !a.is_empty() { q.vs(6, &[[0.0, 1.0, 0.0, 0.0]]); q.geral(&a, Z | MISTURA | SOMA, T_BLOCOS); } self.soltos = a; self.claros = b;
    }
    /// Camada de nuvens a 192 blocos, 12 por ponto do desenho, 4 de altura.
    fn nuvens(&mut self, q: &mut Quadro, j: &Jogo, olho: [f64; 3], parcial: f32, forca: f32, ceu: u32) {
        const R: i32 = 24; let x = olho[0] + (f64::from(j.tempo_total) + f64::from(parcial)) * 0.03; let z = olho[2] + 4.0; let (cx, cz) = (crate::mundo::floor_i32(x / 12.0), crate::mundo::floor_i32(z / 12.0)); let o = [(f64::from(cx) * 12.0 - x) as f32, (192.0 - olho[1]) as f32, (f64::from(cz) * 12.0 - z) as f32];
        let n = &self.nuvens; let tem = |x: i32, z: i32| { let (x, z) = ((x & 255) as usize, (z & 255) as usize); n[z * 32 + x / 8] >> (7 - x % 8) & 1 != 0 }; let v = &mut self.soltos; v.clear(); let (chuva, trovao) = j.clima.quanto(parcial); let luz = (0.1 + 0.9 * ((forca - 0.2) / 0.8)) * (1.0 - 0.38 * chuva) * (1.0 - 0.5 * trovao);
        for k in -R..=R { for i in -R..=R { if i * i + k * k > R * R || !tem(cx + i, cz + k) { continue; } let p = [o[0] + i as f32 * 12.0, o[1], o[2] + k as f32 * 12.0];
            for (f, c) in CANTOS.iter().enumerate() { let (dx, dz) = [(0, 0), (0, 0), (0, -1), (0, 1), (-1, 0), (1, 0)][f]; if f > 1 && tem(cx + i + dx, cz + k + dz) || f == 0 && o[1] + 4.0 < 0.0 || f == 1 && o[1] > 0.0 { continue; } let s = (luz * [0.7, 1.0, 0.8, 0.8, 0.9, 0.9][f] * 255.0) as u32; for q in c { v.push(vert([p[0] + q[0] as f32 * 12.0, p[1] + q[1] as f32 * 4.0, p[2] + q[2] as f32 * 12.0], tex::BRANCO, [0.5, 0.5], 0xCC00_0000 | s << 16 | s << 8 | s)); } }
        } }
        let f = [16, 8, 0].map(|s| (ceu >> s & 255) as f32 / 255.0); let k = 1.0 / (190.0 - 290.0); q.vs(6, &[[k, -k * 290.0, 0.0, 1.0]]); q.ps(0, &[[0.0; 4], [f[0], f[1], f[2], 0.0]]); q.geral(v, Z | Z_GRAVA | FUNDO_SOME | MISTURA, T_BLOCOS);
    }
    /// Os itens das duas mãos, com as contas da 1.12.2. Ficam numa fatia bem próxima da profundidade para não entrar na parede.
    fn mao(&mut self, q: &mut Quadro, j: &Jogo, mao: usize, parcial: f32, fov: f32, forca: f32, pele: u8) {
        if j.vida.morto { return; }
        for e in 0..2 { let i = if e == 0 { j.posse.inv[mao] } else { j.posse.segunda }; let t = &mut self.troca[e]; if i.id != t.0.id { t.1 -= 0.12; if t.1 <= 0.0 { t.0 = i; } } else { t.0 = i; t.1 = (t.1 + 0.12).min(1.0); } }
        // com o arco puxado a outra mão some
        for e in 0..2 { if j.quadro_arco().is_some() && j.esquerda != (e == 1) { continue; } self.uma_mao(q, j, e, parcial, fov, forca, pele); }
        if j.vida.fogo > 0 { let v = &mut self.soltos; v.clear(); for i in 0..2 { let s = i as f32 * 2.0 - 1.0; let m = vezes(&move_por([-s * 0.24, -0.3, 0.0]), &gira(1, (s * 10.0).to_radians())); for (x, y) in [(-0.5, 0.5), (-0.5, -0.5), (0.5, -0.5), (0.5, 0.5)] { let p = aplica(&m, [x, y, -0.5]); v.push(vert([p[0], p[1], p[2]], tex::FOGO_1, [x + 0.5, 0.5 - y], 0xE6FF_FFFF)); } } let mut p = perspectiva(70.0, 16.0 / 9.0, 0.05, 8.0); for k in &mut p[2] { *k *= 0.05; } q.matriz(&p); q.geral(v, MISTURA, T_BLOCOS); }
    }
    #[allow(clippy::too_many_arguments)]
    fn uma_mao(&mut self, q: &mut Quadro, j: &Jogo, e: usize, parcial: f32, fov: f32, forca: f32, pele: u8) {
        use core::f32::consts::PI; let s = if e == 0 { 1.0 } else { -1.0 }; let (i, sobe) = (self.troca[e].0, self.troca[e].1); if e == 1 && i.vazia() { return; } let usa = j.comendo > 0 && j.esquerda == (e == 1);
        let g = if j.golpe >= 6 || j.esquerda != (e == 1) { 0.0 } else { ((f32::from(j.golpe) + parcial) / 6.0).min(1.0) }; let (r, s1, s2) = (libm::sqrtf(g), libm::sinf(g * g * PI), libm::sinf(libm::sqrtf(g) * PI)); let gr = |e, a: f32| gira(e, a.to_radians());
        let andou = -(j.jogador.andou as f32) * 0.6 * PI; let b = if j.jogador.no_chao { (j.jogador.vel[0].abs().max(j.jogador.vel[2].abs()) as f32 * 0.6).min(0.1) } else { 0.0 }; let (balanca, fov) = (fov > 0.0, fov.abs()); let balanco = if !balanca { move_por([0.0; 3]) } else { move_por([libm::sinf(andou) * b * 0.5, -(libm::cosf(andou) * b).abs(), 0.0]) };
        let mut slot = T_BLOCOS; let v = &mut self.soltos; v.clear(); let o = j.jogador.olho(1.0).map(crate::mundo::floor_i32); let c = modelo::clarao(j.mundo.luz(BlockPos { x: o[0], y: o[1], z: o[2] }), forca);
        let golpe = move_por([-0.4 * s * libm::sinf(r * PI), 0.2 * libm::sinf(r * PI * 2.0), -0.2 * libm::sinf(g * PI)]); let vira = |m: Mat4, l: &[Mat4]| l.iter().fold(m, |a, b| vezes(&a, b)); let lugar = move_por([0.56 * s, -0.52 - 0.6 * (1.0 - sobe), -0.72]);
        if i.vazia() {
            let m = vira(vezes(&balanco, &golpe), &[move_por([0.64, -0.6 - 0.6 * (1.0 - sobe), -0.72]), gr(1, 45.0 + s2 * 70.0), gr(2, -s1 * 20.0), move_por([-1.0, 3.6, 3.5]), gr(2, 120.0), gr(0, 200.0), gr(1, -135.0), move_por([5.6, 0.0, 0.0]), escala([1.0 / 16.0; 3])]);
            corpo::braco_solto(pele, &m, c, v); slot = T_BICHOS;
        } else {
            let arco = j.quadro_arco().filter(|_| usa && i.id == 261); let firme = i.id == crate::extras::ESCUDO && usa; let m = if firme { vira(balanco, &[lugar]) } else if arco.is_some() {
                let t = (j.comendo as f32 - 1.0 + parcial).max(0.0); let f = t / 20.0; let f = ((f * f + f * 2.0) / 3.0).min(1.0); let treme = if f > 0.1 { libm::sinf((t - 0.1) * 1.3) * (f - 0.1) * 0.004 } else { 0.0 };
                vira(balanco, &[lugar, move_por([-0.278_568_2 * s, 0.183_443_87, 0.157_315_31]), gr(0, -13.935), gr(1, 35.3 * s), gr(2, -9.785 * s), move_por([0.0, treme, f * 0.04]), escala([1.0, 1.0, 1.0 + f * 0.2]), gr(1, -45.0 * s)])
            } else if usa {
                let f = 33.0 - j.comendo as f32 - parcial; let k = f / 32.0; let mexe = if k < 0.8 { (libm::cosf(f / 4.0 * PI) * 0.1).abs() } else { 0.0 }; let p = 1.0 - libm::powf(k.clamp(0.0, 1.0), 27.0); vira(balanco, &[move_por([p * 0.6 * s, mexe - p * 0.5, 0.0]), gr(1, s * p * 90.0), gr(0, p * 10.0), gr(2, s * p * 30.0), lugar])
            } else { vira(balanco, &[golpe, lugar, gr(1, s * (45.0 - s1 * 20.0)), gr(2, -s * s2 * 20.0), gr(0, -s2 * 80.0), gr(1, -45.0 * s)]) };
            if i.id == crate::extras::ESCUDO { coisas::escudo(&m, if firme { coisas::Modo::OlhoFirme } else { coisas::Modo::Olho }, e == 1, c, v); slot = T_COISAS; } else {
            let m = if modelo::plano(&j.mundo.reg, i) { vira(m, &[move_por([1.13 / 16.0 * s, 3.2 / 16.0, 1.13 / 16.0]), gr(1, -90.0), gr(2, 25.0), escala([0.68; 3]), move_por([-0.5; 3])]) } else { vira(m, &[gr(1, if e == 0 { modelo::giro_mao(i) } else { 135.0 }), escala([0.4; 3]), move_por([-0.5; 3])]) };
            if let Some(t) = arco { self.mascara.item(t, !0, &m, c, v); } else { modelo::item(&j.mundo.reg, &j.posse.itens, &self.mascara, i, &m, c, v); if modelo::plano(&j.mundo.reg, i) && brilho::tem(i) { brilho::no_mundo(i, modelo::figura(&j.mundo.reg, &j.posse.itens, i).0, &m, &mut self.brilhos); } }
            }
        }
        let mut p = perspectiva(fov.min(70.0), 16.0 / 9.0, 0.05, 8.0); for k in &mut p[2] { *k *= 0.05; } q.matriz(&p); q.ps(0, &[[0.4, 0.0, 0.0, 0.0]]); q.geral(v, Z | Z_GRAVA | FUNDO_SOME | RECORTE, slot); q.ps(0, &[[0.0; 4]]); if !self.brilhos.is_empty() { q.geral(&self.brilhos, Z | MISTURA | SOMA | FUNDO_SOME, T_BLOCOS); self.brilhos.clear(); }
    }
    /// Contorno do bloco mirado e as rachaduras.
    fn mira(&mut self, q: &mut Quadro, j: &Jogo, olho: [f64; 3]) {
        let Some((p, _, _)) = j.alvo else { return }; let e = j.mundo.bloco(p); let o = [p.x, p.y, p.z]; let s = &mut self.soltos; s.clear();
        let r: [f32; 3] = core::array::from_fn(|i| (f64::from(o[i]) - olho[i]) as f32); let racha = j.quebra.filter(|q| q.0 == p).map(|q| textura_racha(q.1));
        let mut rachas = Vec::new(); j.mundo.reg.medidas(e, false, &|d| j.mundo.bloco(p.mais(d)), &mut |a, b| {
            let (a, b) = (a.map(|v| f32::from(v) / 16.0 - 0.002), b.map(|v| f32::from(v) / 16.0 + 0.002));
            for (f, c) in CANTOS.iter().enumerate() {
                let w = c.map(|c| core::array::from_fn::<f32, 3, _>(|i| r[i] + if c[i] == 0 { a[i] } else { b[i] }));
                if let Some(t) = racha { for (n, uv) in [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]].into_iter().enumerate() { rachas.push(vert(w[n], t, uv, !0)); } }
                let _ = f; let m: [f32; 3] = core::array::from_fn(|i| (w[0][i] + w[2][i]) / 2.0);
                for n in 0..4 { let (u, v) = (w[n], w[(n + 1) % 4]); let d = |x: [f32; 3]| core::array::from_fn::<f32, 3, _>(|i| x[i] + (m[i] - x[i]) * 0.018); for x in [u, v, d(v), d(u)] { s.push(vert(x, tex::BRANCO, [0.5, 0.5], 0x9000_0000)); } }
            }
        });
        if !rachas.is_empty() { q.ps(0, &[[0.05, 0.0, 0.0, 0.0]]); q.geral(&rachas, Z | RECORTE | DOBRA, T_BLOCOS); q.ps(0, &[[0.0; 4]]); } q.geral(s, Z | MISTURA, T_BLOCOS);
    }
}
/// De onde e para onde se olha: 0 dos olhos, 1 pelas costas, 2 de frente.
fn camera(j: &Jogo, parcial: f32, visao: u8) -> (f32, f32, [f64; 3]) { if let Some(v) = j.vista_da_camera(parcial) { return v; } let (mut yaw, mut pitch) = (j.jogador.yaw, j.jogador.pitch); if visao == 2 { yaw += 180.0; pitch = -pitch; } let mut olho = j.jogador.olho(parcial); if visao > 0 { olho = recua(j, olho, direcao(yaw, pitch)); } (yaw, pitch, olho) }
#[derive(Clone, Copy, PartialEq)]
enum Meio { Ar, Agua, Lava }
struct Nevoa { dentro: Meio, ini: f32, fim: f32, cor: u32 }
fn meio(j: &Jogo, o: [f64; 3]) -> Meio {
    use crate::{blocos::{Forma, id}, malha::altura_liquido}; let q = o.map(crate::mundo::floor_i32); let p = BlockPos { x: q[0], y: q[1], z: q[2] }; let b = j.mundo.bloco(p); if j.mundo.reg.de(b).forma != Forma::Liquido { return Meio::Ar; }
    let cheio = id(j.mundo.bloco(p.mais([0, 1, 0]))) / 2 == id(b) / 2; if !cheio && o[1] - f64::from(q[1]) > f64::from(altura_liquido(b)) { return Meio::Ar; } if matches!(id(b), 10 | 11) { Meio::Lava } else { Meio::Agua }
}
/// Cor da névoa no ar: a do horizonte do Java, escurecida pela hora, puxada para a do céu quando se vê pouco e para o laranja quando se olha para o sol nascendo ou se pondo.
fn horizonte(j: &Jogo, parcial: f32, [yaw, pitch]: [f32; 2]) -> u32 {
    let a = (j.tempo as f32 + parcial) / 24000.0 * core::f32::consts::TAU; let k = (libm::sinf(a) * 2.0 + 0.5).clamp(0.0, 1.0); let ceu = j.ceu(parcial).1; let f = 1.0 - libm::powf(0.25 + 0.75 * (j.raio as f32 / 32.0).min(1.0), 0.25);
    let (chuva, trovao) = j.clima.quanto(parcial); let h = libm::sinf(a); let (mut t, mut sol) = (0.0, [0.0; 3]); if h.abs() < 0.4 { let g = h / 0.4 * 0.5 + 0.5; let q = 1.0 - (1.0 - libm::sinf(g * core::f32::consts::PI)) * 0.99; sol = [g * 0.3 + 0.7, g * g * 0.7 + 0.2, 0.2]; let d = direcao(yaw, pitch); t = (d[0] * if libm::cosf(a) >= 0.0 { 1.0 } else { -1.0 }).max(0.0) * q * q * (1.0 - chuva); }
    let c: [u32; 3] = core::array::from_fn(|i| { let s = 16 - i as u32 * 8; let b = (0xC0_D8FFu32 >> s & 255) as f32 * if i < 2 { k * 0.94 + 0.06 } else { k * 0.91 + 0.09 }; let b = b * (1.0 - chuva * if i < 2 { 0.5 } else { 0.4 }) * (1.0 - trovao * 0.5); let b = b + ((ceu >> s & 255) as f32 - b) * f; ((b + (sol[i] * 255.0 - b) * t) as u32).min(255) }); 0xFF00_0000 | c[0] << 16 | c[1] << 8 | c[2]
}
/// Neblina como no Java: só o último décimo da distância; as outras opções começam antes. Na água a cor é a do bioma e a vista vai clareando em meio minuto; na lava quase não se vê.
fn nevoa(j: &Jogo, olho: [f64; 3], parcial: f32, para: [f32; 2], vd: &Video) -> Nevoa {
    let ve_longe = vd.ver_longe && vd.longe as i32 > j.raio; let longe = if ve_longe { f32::from(vd.longe) } else { j.raio as f32 } * 16.0; let dentro = meio(j, olho);
    match dentro {
        Meio::Ar => { let (ini, fim) = match vd.nevoa { 0 if ve_longe => (longe * 0.6, longe), 0 => (longe - (longe / 10.0).clamp(4.0, 64.0), longe), 1 => (longe * 0.55, longe), 2 => (longe * 0.1, longe * 0.65), _ => (longe * 40.0, longe * 41.0) }; Nevoa { dentro, ini, fim, cor: horizonte(j, parcial, para) } } Meio::Lava => Nevoa { dentro, ini: 0.25, fim: 1.0, cor: 0xFF99_1A00 },
        Meio::Agua => {
            let v = j.vista_na_agua(); let (x, z) = (crate::mundo::floor_i32(olho[0]), crate::mundo::floor_i32(olho[2])); let mut s = [0.0f32; 3]; let mut perto = 1.0;
            for (i, k) in [(0, 0), (-6, -6), (6, -6), (-6, 6), (6, 6)] { let b = j.mundo.chunk((x + i) >> 4, (z + k) >> 4).map_or(1, |c| c.bioma[(((z + k) & 15) * 16 + ((x + i) & 15)) as usize]); if (i, k) == (0, 0) && b == crate::biomas::PANTANO { perto = 0.85; } let c = crate::biomas::nevoa_na_agua(b); for (n, s) in s.iter_mut().enumerate() { *s += (c >> (16 - n * 8) & 255) as f32 / 5.0; } }
            let k = 1.0 + (255.0 / s.iter().copied().fold(1.0, f32::max) - 1.0) * v; let c = s.map(|s| (s * k) as u32); Nevoa { dentro, ini: -8.0, fim: 96.0 * perto * v.max(0.25), cor: 0xFF00_0000 | c[0] << 16 | c[1] << 8 | c[2] }
        }
    }
}
/// Cor com que o quadro começa: o que não tem nada desenhado na frente fica com ela.
pub fn fundo(j: &Jogo, visao: u8, vd: &Video) -> u32 { let (yaw, pitch, olho) = camera(j, 1.0, visao); nevoa(j, olho, 1.0, [yaw, pitch], vd).cor }
/// Câmera até 4 blocos para trás, sem entrar em parede.
fn recua(j: &Jogo, o: [f64; 3], d: [f32; 3]) -> [f64; 3] { let mut v = Vec::new(); let mut bom = o; for k in 1..=40 { let p: [f64; 3] = core::array::from_fn(|i| o[i] - f64::from(d[i]) * f64::from(k) * 0.1); v.clear(); j.mundo.solidos(p.map(|x| x - 0.12), p.map(|x| x + 0.12), &mut v); if !v.is_empty() { break; } bom = p; } bom }
/// Chamas de quem queima, como no Java: faixas viradas para a câmera, cada uma mais alta, estreita e próxima que a anterior.
fn fogo(p: [f32; 3], l: f32, a: f32, giro: &Mat4, v: &mut Vec<Vert>) {
    let k = l * 1.4; let (d, n) = ([giro[0][0], giro[0][2]], [giro[2][0], giro[2][2]]); let t = libm::sqrtf(n[0] * n[0] + n[1] * n[1]).max(0.01); let n = [n[0] / t, n[1] / t]; let mut alto = a / k; let (mut y, mut m, mut z) = (0.0, 0.5, -0.3 + (alto as i32) as f32 * 0.02); let mut i = 0;
    while alto > 0.0 && i < 20 { let t = if i % 2 == 0 { tex::FOGO } else { tex::FOGO_1 }; for (x, h) in [(-1.0, 1.4), (-1.0, 0.0), (1.0, 0.0), (1.0, 1.4)] { let u = if i / 2 % 2 == 0 { (1.0 - x) / 2.0 } else { (1.0 + x) / 2.0 }; v.push(vert([p[0] + (d[0] * x * m + n[0] * z) * k, p[1] + (y + h) * k, p[2] + (d[1] * x * m + n[1] * z) * k], t, [u, if h > 0.0 { 0.0 } else { 1.0 }], !0)); } alto -= 0.45; y += 0.45; m *= 0.9; z += 0.03; i += 1; }
}
/// Quatro cantos de cada estrela, sorteadas com a mesma conta e semente do Java.
fn estrelas() -> Vec<[f32; 3]> {
    let mut r: u64 = 10842 ^ 0x5_DEEC_E66D; let mut bits = |n: u32| { r = r.wrapping_mul(0x5_DEEC_E66D).wrapping_add(11) & 0xFFFF_FFFF_FFFF; r >> (48 - n) }; let mut v = Vec::new();
    for _ in 0..1500 {
        let mut f = || bits(24) as f32 / 16_777_216.0; let p = [f() * 2.0 - 1.0, f() * 2.0 - 1.0, f() * 2.0 - 1.0]; let tam = 0.15 + f() * 0.1; let q = p[0] * p[0] + p[1] * p[1] + p[2] * p[2]; if !(0.01..1.0).contains(&q) { continue; } let g = ((bits(26) << 27) + bits(27)) as f64 / (1u64 << 53) as f64 * core::f64::consts::TAU;
        let l = 1.0 / libm::sqrtf(q); let d = p.map(|v| v * l); let h = libm::sqrtf(d[0] * d[0] + d[2] * d[2]).max(1e-4); let a = [d[2] / h, 0.0, -d[0] / h]; let b = [d[1] * a[2], d[2] * a[0] - d[0] * a[2], -d[1] * a[0]]; let (s, c) = (libm::sin(g) as f32, libm::cos(g) as f32);
        let quatro = [(-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0), (1.0, 1.0)].map(|(x, y)| { let (x, y) = ((x * c - y * s) * tam, (x * s + y * c) * tam); core::array::from_fn(|i| d[i] * 60.0 + (a[i] * x + b[i] * y) * 0.6) }); v.extend(quatro);
    } v
}
fn vert(p: [f32; 3], t: u16, uv: [f32; 2], c: u32) -> Vert { Vert { p, uv: modelo::canto(t, [uv[0] * 16.0, uv[1] * 16.0]), c: cor(c) } }
