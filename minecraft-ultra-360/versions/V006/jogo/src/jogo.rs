//! A partida: carrega o mundo em volta do jogador, quebra e coloca blocos, hora do dia.
use crate::{blocos::*, gerador::{Coluna, Gerador}, jogador::Jogador, mat4::direcao, mundo::{BlockPos, Mundo, floor_i32}, tex};
use alloc::{format, string::String, vec::Vec};
#[derive(Clone, Copy, Debug, Default)]
pub struct Comandos { pub mover: [f32; 2], pub pular: bool, pub atacar: bool, pub usar: bool }
pub struct Jogo {
    pub mundo: Mundo, pub ger: Gerador, pub jogador: Jogador, pub tempo: u32, pub raio: i32, pub criativo: bool,
    pub alvo: Option<(BlockPos, usize, [f64; 3])>, /// Bloco sendo quebrado e quanto já foi, de 0 a 1
    pub quebra: Option<(BlockPos, f32)>, pub espera: u8, usa_espera: u8, pub sumiram: Vec<(i32, i32)>, /// Blocos quebrados neste quadro, para vibrar e soltar itens
    pub quebrados: Vec<(BlockPos, Estado)>, ordem: Vec<(i32, i32)>, pub barra: [Estado; 9], pronto: bool,
}
pub const BARRA: [Estado; 9] = [e(GRAMA, 0), e(PEDREGULHO, 0), e(TABUAS, 0), e(TRONCO, 0), e(VIDRO, 0), e(TOCHA, 5), e(LAJE, 0), e(ESCADA_MADEIRA, 0), e(CERCA, 0)];
impl Jogo {
    pub fn novo(semente: i64) -> Self {
        let ger = Gerador::novo(semente); let p = ger.comeco(); let c = ger.coluna(p[0], p[1]);
        Self { mundo: Mundo::novo(semente), ger, jogador: Jogador { yaw: 180.0, ..Jogador::em([f64::from(p[0]) + 0.5, f64::from(c.alt) + 1.0, f64::from(p[1]) + 0.5]) }, tempo: 1000, raio: 6, criativo: false, alvo: None, quebra: None, espera: 0, usa_espera: 0, sumiram: Vec::new(), quebrados: Vec::new(), ordem: Vec::new(), barra: BARRA, pronto: false }
    }
    pub fn raio(&mut self, r: i32) { self.raio = r.clamp(3, 12); self.ordem.clear(); }
    pub fn chunk_atual(&self) -> (i32, i32) { (floor_i32(self.jogador.pos[0]) >> 4, floor_i32(self.jogador.pos[2]) >> 4) }
    pub fn aqui(&self) -> Coluna { self.ger.coluna(floor_i32(self.jogador.pos[0]), floor_i32(self.jogador.pos[2])) }
    /// Um passo do carregamento: gera ou ilumina o chunk mais perto que falta. Falso se não há nada a fazer.
    pub fn carrega(&mut self) -> bool {
        let r = self.raio + 2; let (cx, cz) = self.chunk_atual();
        if self.ordem.is_empty() { for z in -r..=r { for x in -r..=r { if x * x + z * z <= r * r + 1 { self.ordem.push((x, z)); } } } self.ordem.sort_by_key(|(x, z)| x * x + z * z); }
        for i in 0..self.ordem.len() {
            let (dx, dz) = self.ordem[i]; let (x, z) = (cx + dx, cz + dz);
            match self.mundo.chunk(x, z) {
                None => { if let Some(v) = self.despeja(x, z) { self.sumiram.push(v); } let c = self.ger.gera(x, z); self.mundo.recebe(c); return true; }
                Some(c) => if !c.iluminado && self.mundo.vizinhos(x, z, |_| true) { self.mundo.ilumina(x, z); return true; }
            }
        }
        let longe: Vec<(i32, i32)> = self.mundo.todos().filter(|c| (c.x - cx).abs().max((c.z - cz).abs()) > r + 2).map(|c| (c.x, c.z)).collect();
        for (x, z) in longe { self.mundo.solta(x, z); self.sumiram.push((x, z)); }
        false
    }
    /// A vaga do chunk pode estar com outro, de 32 chunks atrás.
    fn despeja(&mut self, x: i32, z: i32) -> Option<(i32, i32)> { let v = self.mundo.todos().find(|c| (c.x - x) % 32 == 0 && (c.z - z) % 32 == 0).map(|c| (c.x, c.z))?; self.mundo.solta(v.0, v.1); Some(v) }
    /// O chão debaixo do jogador já existe.
    pub fn pronto(&mut self) -> bool {
        if self.pronto { return true; }
        let (x, z) = self.chunk_atual(); if !self.mundo.vizinhos(x, z, |c| c.iluminado) { return false; }
        // sobe se nasceu dentro de algo (árvore, por exemplo)
        for _ in 0..64 { let c = self.jogador.caixa(); let mut v = Vec::new(); self.mundo.solidos([c[0], c[1] + 0.001, c[2]], [c[3], c[4], c[5]], &mut v); if v.is_empty() { break; } self.jogador.pos[1] = libm::floor(self.jogador.pos[1]) + 1.0; self.jogador.antes = self.jogador.pos; }
        self.pronto = true; true
    }
    /// Segundos para quebrar com a mão ou a ferramenta certa, como na 1.12.2.
    fn ganho(&self, e: Estado) -> f32 { let b = self.mundo.reg.de(e); if b.dureza < 0.0 { 0.0 } else if b.dureza == 0.0 || self.criativo { 1.0 } else { let mut v = 1.0 / b.dureza / if b.nivel == 0 { 30.0 } else { 100.0 }; if !self.jogador.no_chao { v /= 5.0; } if self.jogador.na_agua { v /= 5.0; } v } }
    pub fn tick(&mut self, c: &Comandos, mao: usize) {
        if !self.pronto() { return; }
        self.tempo = (self.tempo + 1) % 24000; self.jogador.pulando = c.pular; self.jogador.tick(c.mover, &self.mundo);
        let o = self.jogador.olho(1.0); let d = direcao(self.jogador.yaw, self.jogador.pitch).map(f64::from); self.alvo = self.mundo.mira(o, d, if self.criativo { 5.0 } else { 4.5 });
        self.espera = self.espera.saturating_sub(1); self.usa_espera = self.usa_espera.saturating_sub(1);
        match (c.atacar, self.alvo) {
            (true, Some((p, _, _))) if self.espera == 0 => {
                let e = self.mundo.bloco(p); let g = self.ganho(e); let v = self.quebra.filter(|q| q.0 == p).map_or(0.0, |q| q.1) + g;
                if v >= 1.0 && g > 0.0 { self.quebra = None; self.espera = if g >= 1.0 && !self.criativo { 0 } else { 5 }; self.tira(p); } else { self.quebra = Some((p, v)); }
            }
            (true, Some(_)) => {} _ => self.quebra = None,
        }
        if !c.usar { self.usa_espera = 0; } else if self.usa_espera == 0 { self.usa_espera = 4; self.usa(mao); }
        self.vizinhanca();
    }
    pub fn tira(&mut self, p: BlockPos) {
        let e = self.mundo.bloco(p); self.quebrados.push((p, e));
        if id(e) == PORTA { let q = p.mais([0, if e & 8 != 0 { -1 } else { 1 }, 0]); if id(self.mundo.bloco(q)) == PORTA { self.mundo.poe(q, 0); } }
        self.mundo.poe(p, 0);
    }
    fn usa(&mut self, mao: usize) {
        let Some((p, f, h)) = self.alvo else { return }; let e = self.mundo.bloco(p);
        if id(e) == PORTA && !self.jogador.agachado { let q = if e & 8 != 0 { p.mais([0, -1, 0]) } else { p }; let b = self.mundo.bloco(q); if id(b) == PORTA { self.mundo.poe(q, b ^ 4); } return; }
        self.coloca(p, f, h, self.barra[mao]);
    }
    /// Coloca um bloco na face mirada, virado como no Minecraft.
    pub fn coloca(&mut self, alvo: BlockPos, f: usize, h: [f64; 3], novo: Estado) -> bool {
        if novo == 0 { return false; }
        let (m, velho) = (&self.mundo, self.mundo.bloco(alvo)); let fr = h[1] - f64::from(alvo.y);
        if matches!(id(novo), LAJE | LAJE_MADEIRA) && id(velho) == id(novo) && (velho ^ novo) & 7 == 0 && (f == 1 && velho & 8 == 0 || f == 0 && velho & 8 != 0) { return self.mundo.poe(alvo, if id(novo) == LAJE { e(LAJE_DUPLA, novo & 7) } else { e(TABUAS, novo & 7) }); }
        let p = if m.reg.cede(velho) { alvo } else { alvo.mais(DIR[f]) }; if !(0..256).contains(&p.y) || !m.reg.cede(m.bloco(p)) { return false; }
        let frente = ((floor_i32(f64::from(self.jogador.yaw) / 90.0 + 0.5)) & 3) as usize; // 0 sul, 1 oeste, 2 norte, 3 leste
        let alto = f == 0 || f > 1 && fr > 0.5; let firme = |d: [i32; 3]| m.reg.tapa(m.bloco(p.mais(d)));
        let n = match m.reg.de(novo).forma {
            Forma::Escada => (novo & !7) | [2, 1, 3, 0][frente] | if alto { 4 } else { 0 }, Forma::Laje => novo & !8 | if alto { 8 } else { 0 },
            Forma::Tocha => { let v = match f { 1 if firme([0, -1, 0]) || id(m.bloco(p.mais([0, -1, 0]))) == CERCA => 5, 2 if firme([0, 0, 1]) => 4, 3 if firme([0, 0, -1]) => 3, 4 if firme([1, 0, 0]) => 2, 5 if firme([-1, 0, 0]) => 1, _ => return false }; novo & !15 | v }
            Forma::EscadaMao => if f > 1 && firme(DIR[f ^ 1]) { novo & !15 | f as u16 } else { return false },
            Forma::Bau => novo & !15 | [2, 5, 3, 4][frente], Forma::Porta => { if !firme([0, -1, 0]) || !m.reg.cede(m.bloco(p.mais([0, 1, 0]))) { return false; } novo & !15 | [1, 2, 3, 0][frente] }
            Forma::Cruz | Forma::Plantacao => { if !self.apoio(p, novo) { return false; } novo } Forma::Cacto | Forma::Camada => { if !self.apoio(p, novo) { return false; } novo }
            Forma::Cubo => match id(novo) { TRONCO | TRONCO2 | FENO => novo & !12 | [0, 0, 8, 8, 4, 4][f], FORNALHA => novo & !15 | [2, 5, 3, 4][frente], ABOBORA | ABOBORA_ACESA => novo & !15 | [2, 3, 0, 1][frente], _ => novo }, _ => novo,
        };
        let c = self.jogador.caixa(); let mut bate = false;
        if m.reg.solido(n) { m.reg.caixas(n, 0, &mut |a, b| { let k = |i: usize, v: u8| f64::from([p.x, p.y, p.z][i]) + f64::from(v) / 16.0; bate |= (0..3).all(|i| k(i, a[i]) < c[i + 3] - 1e-6 && k(i, b[i]) > c[i] + 1e-6); }); }
        if bate { return false; }
        self.mundo.poe(p, n); if id(n) == PORTA { self.mundo.poe(p.mais([0, 1, 0]), e(PORTA, 8)); } true
    }
    /// O bloco pode ficar neste lugar.
    pub fn apoio(&self, p: BlockPos, b: Estado) -> bool {
        let m = &self.mundo; let a = m.bloco(p.mais([0, -1, 0]));
        match id(b) {
            CAPIM | DENTE | FLOR | MUDA => matches!(id(a), GRAMA | TERRA | ARADA), TRIGO => id(a) == ARADA, ARBUSTO => matches!(id(a), AREIA | BARRO | TERRACOTA | TERRA), COG_MARROM | COG_VERMELHO | NEVE => m.reg.tapa(a) || matches!(id(a), FOLHAS | FOLHAS2),
            CANA => id(a) == CANA || matches!(id(a), GRAMA | TERRA | AREIA) && DIR[2..].iter().any(|d| matches!(id(m.bloco(p.mais([d[0], -1, d[2]]))), AGUA | AGUA_CORRE)), CACTO => matches!(id(a), CACTO | AREIA) && DIR[2..].iter().all(|d| !m.reg.solido(m.bloco(p.mais(*d)))),
            TOCHA => m.reg.tapa(m.bloco(p.mais(match meta(b) { 1 => [-1, 0, 0], 2 => [1, 0, 0], 3 => [0, 0, -1], 4 => [0, 0, 1], _ => [0, -1, 0] }))) || meta(b) == 5 && id(a) == CERCA, ESCADA_MAO => m.reg.tapa(m.bloco(p.mais(DIR[(meta(b) as usize ^ 1).min(5)]))), PORTA => if b & 8 != 0 { id(a) == PORTA } else { m.reg.tapa(a) },
            _ => true,
        }
    }
    /// Consequências das trocas de bloco: planta sem chão cai, areia desce, água corre.
    fn vizinhanca(&mut self) {
        let v = core::mem::take(&mut self.mundo.avisos);
        for (n, p) in v.iter().enumerate() {
            if n >= 256 { self.mundo.avisos.extend_from_slice(&v[n..]); break; }
            for q in [[0; 3], DIR[0], DIR[1], DIR[2], DIR[3], DIR[4], DIR[5]].map(|d| p.mais(d)) {
                let b = self.mundo.bloco(q); if b == 0 || !self.mundo.carregado(q) { continue; }
                match id(b) {
                    AREIA | CASCALHO => { let mut d = q; while d.y > 0 && self.mundo.reg.cede(self.mundo.bloco(d.mais([0, -1, 0]))) { d.y -= 1; } if d != q { self.mundo.poe(q, 0); self.mundo.poe(d, b); } }
                    AGUA | AGUA_CORRE | LAVA | LAVA_CORRE => self.corre(q, b),
                    _ => if !self.apoio(q, b) { self.quebrados.push((q, b)); self.mundo.poe(q, 0); }
                }
            }
        }
    }
    fn corre(&mut self, p: BlockPos, b: Estado) {
        let quente = matches!(id(b), LAVA | LAVA_CORRE); let base = if quente { LAVA_CORRE } else { AGUA_CORRE }; let mesmo = |e: Estado| matches!(id(e), x if x == base || x == base + 1); let passo = if quente { 2 } else { 1 };
        let baixo = p.mais([0, -1, 0]); let nivel = meta(b);
        if nivel != 0 { // corrente: refaz o nível pelos vizinhos
            let cima = mesmo(self.mundo.bloco(p.mais([0, 1, 0]))); let mut m = 8; let mut fontes = 0;
            for d in &DIR[2..] { let v = self.mundo.bloco(p.mais(*d)); if mesmo(v) { if meta(v) == 0 { fontes += 1; } m = m.min(if meta(v) & 8 != 0 { 0 } else { meta(v) } + passo); } }
            let novo = if fontes >= 2 && !quente && (self.mundo.reg.tapa(self.mundo.bloco(baixo)) || self.mundo.bloco(baixo) >> 4 == base + 1 && self.mundo.bloco(baixo) & 15 == 0) { 0 } else if cima { 8 } else if m > 7 { self.mundo.poe(p, 0); return; } else { m };
            if novo != nivel { self.mundo.poe(p, if novo == 0 { e(base + 1, 0) } else { e(base, novo) }); return; }
        }
        let abaixo = self.mundo.bloco(baixo); let pode = |s: &Self, q: BlockPos| { let v = s.mundo.bloco(q); s.mundo.carregado(q) && q.y >= 0 && !mesmo(v) && !matches!(s.mundo.reg.de(v).forma, Forma::Cubo | Forma::Laje | Forma::Escada | Forma::Bau | Forma::Arada | Forma::Cerca | Forma::Porta | Forma::Cacto | Forma::Cama | Forma::Outra | Forma::EscadaMao) };
        if quente && matches!(id(abaixo), AGUA | AGUA_CORRE) { self.mundo.poe(baixo, e(PEDRA, 0)); return; }
        if !quente && matches!(id(abaixo), LAVA | LAVA_CORRE) { self.mundo.poe(baixo, if meta(abaixo) == 0 { e(OBSIDIANA, 0) } else { e(PEDREGULHO, 0) }); return; }
        if pode(self, baixo) { self.mundo.poe(baixo, e(base, 8)); return; }
        if mesmo(abaixo) && meta(b) != 0 { return; }
        let n = if nivel & 8 != 0 { 0 } else { nivel } + passo; if n > 7 { return; }
        for d in &DIR[2..] { let q = p.mais(*d); let v = self.mundo.bloco(q); if quente && matches!(id(v), AGUA | AGUA_CORRE) || !quente && matches!(id(v), LAVA | LAVA_CORRE) { self.mundo.poe(q, if quente || meta(v) != 0 { e(PEDREGULHO, 0) } else { e(OBSIDIANA, 0) }); } else if pode(self, q) || mesmo(v) && meta(v) & 8 == 0 && meta(v) > n { self.mundo.poe(q, e(base, n)); } }
    }
    /// Força do céu de 0,2 (noite) a 1 e cor do céu.
    pub fn ceu(&self, parcial: f32) -> (f32, u32) {
        let a = ((self.tempo as f32 + parcial) / 24000.0 - 0.25) * core::f32::consts::TAU; let k = (libm::cosf(a) * 2.0 + 0.5).clamp(0.0, 1.0);
        let c = |s: u32| ((0x78A7FFu32 >> s & 255) as f32 * (0.05 + 0.95 * k)) as u32; (0.2 + 0.8 * k, 0xFF00_0000 | c(16) << 16 | c(8) << 8 | c(0))
    }
    pub fn texto_salvo(&self) -> String {
        let j = &self.jogador; let mut s = format!("semente {}\njogador {} {} {} {} {}\ntempo {}\ncriativo {}\n", self.mundo.semente, j.pos[0], j.pos[1], j.pos[2], j.yaw, j.pitch, self.tempo, u8::from(self.criativo));
        for ((x, z), m) in &self.mundo.mudancas { s += &format!("c {x} {z}"); for (p, e) in m { s += &format!(" {p:x}:{e:x}"); } s.push('\n'); } s
    }
    pub fn abre(t: &str) -> Option<Self> {
        let mut l = t.lines(); let mut g = Self::novo(l.next()?.strip_prefix("semente ")?.parse().ok()?);
        for l in l {
            let mut p = l.split(' '); let nome = p.next()?;
            match nome {
                "jogador" => { let v: Vec<f64> = p.filter_map(|v| v.parse().ok()).filter(|v: &f64| v.is_finite()).collect(); if let [x, y, z, a, b] = v[..] && x.abs() < 3e7 && z.abs() < 3e7 && (-64.0..512.0).contains(&y) { g.jogador = Jogador::em([x, y, z]); g.jogador.olha((a as f32, b as f32)); g.pronto = false; } }
                "tempo" => g.tempo = p.next()?.parse::<u32>().ok()? % 24000, "criativo" => g.criativo = p.next()? == "1",
                "c" => { let k = (p.next()?.parse().ok()?, p.next()?.parse().ok()?); let m = g.mundo.mudancas.entry(k).or_default(); for v in p { let (a, b) = v.split_once(':')?; m.insert(u16::from_str_radix(a, 16).ok()?, u16::from_str_radix(b, 16).ok()?); } }
                _ => {}
            }
        }
        Some(g)
    }
}
pub fn textura_racha(v: f32) -> u16 { tex::RACHA_0 + (v * 10.0).clamp(0.0, 9.0) as u16 }
#[cfg(test)]
mod testes {
    use super::*; use crate::mundo::Chunk; use alloc::boxed::Box;
    fn plano() -> Jogo { let mut g = Jogo::novo(1); for z in -3..=3 { for x in -3..=3 { let mut c = Box::new(Chunk::novo(x, z)); for y in 0..4 { for k in 0..256 { c.poe(k & 15, y, k >> 4, e(PEDRA, 0)); } } g.mundo.recebe(c); } } for z in -2..=2 { for x in -2..=2 { g.mundo.ilumina(x, z); } } g.jogador = Jogador::em([0.5, 4.0, 0.5]); g }
    fn p(x: i32, y: i32, z: i32) -> BlockPos { BlockPos { x, y, z } }
    fn passa(g: &mut Jogo, n: u32) { for _ in 0..n { g.tick(&Comandos::default(), 0); } }
    #[test]
    fn carrega_o_mundo_e_o_jogador_pisa_no_chao() {
        let mut g = Jogo::novo(360); g.raio(3); let mut n = 0; while g.carrega() { n += 1; assert!(n < 500); }
        assert!(g.pronto()); let y = g.jogador.pos[1]; passa(&mut g, 60); assert!(g.jogador.no_chao || g.jogador.na_agua); assert!((g.jogador.pos[1] - y).abs() < 2.0);
        g.jogador.pos[0] += 200.0; while g.carrega() {} assert!(!g.sumiram.is_empty());
    }
    #[test]
    fn quebrar_leva_o_tempo_certo_e_colocar_respeita_o_corpo() {
        let mut g = plano(); g.jogador.pitch = 90.0; passa(&mut g, 2); let c = Comandos { atacar: true, ..Default::default() }; let mut n = 0; while g.mundo.bloco(p(0, 3, 0)) != 0 { g.tick(&c, 0); n += 1; assert!(n < 400); } assert!((150..=151).contains(&n), "pedra na mão: 7,5 s");
        let mut g = plano(); g.jogador.pitch = 90.0; passa(&mut g, 2); g.tick(&Comandos { usar: true, ..Default::default() }, 0); assert_eq!(g.mundo.bloco(p(0, 4, 0)), 0, "não se tranca dentro do bloco");
        assert!(g.coloca(p(2, 3, 2), 1, [2.5, 4.0, 2.5], e(LAJE, 0)) && g.coloca(p(2, 4, 2), 1, [2.5, 4.5, 2.5], e(LAJE, 0))); assert_eq!(g.mundo.bloco(p(2, 4, 2)), e(LAJE_DUPLA, 0));
    }
    #[test]
    fn agua_corre_sete_blocos_e_seca() {
        let mut g = plano(); g.jogador.pos = [30.5, 4.0, 30.5]; g.mundo.poe(p(0, 4, 0), e(AGUA, 0)); passa(&mut g, 60);
        assert_eq!((g.mundo.bloco(p(7, 4, 0)), g.mundo.bloco(p(8, 4, 0))), (e(AGUA_CORRE, 7), 0)); g.mundo.poe(p(0, 4, 0), 0); passa(&mut g, 120); for x in -8..9 { for z in -8..9 { assert_eq!(g.mundo.bloco(p(x, 4, z)), 0, "{x} {z}"); } }
    }
    #[test]
    fn areia_cai_tocha_solta_e_salvar_volta() {
        let mut g = plano(); g.mundo.poe(p(3, 9, 3), e(AREIA, 0)); g.mundo.poe(p(5, 4, 5), e(PEDRA, 0)); assert!(g.coloca(p(5, 4, 5), 5, [6.0, 4.5, 5.5], e(TOCHA, 5))); passa(&mut g, 3); assert_eq!((g.mundo.bloco(p(3, 4, 3)), g.mundo.bloco(p(3, 9, 3)), g.mundo.bloco(p(6, 4, 5))), (e(AREIA, 0), 0, e(TOCHA, 1)));
        g.tira(p(5, 4, 5)); passa(&mut g, 2); assert_eq!(g.mundo.bloco(p(6, 4, 5)), 0);
        let h = Jogo::abre(&g.texto_salvo()).unwrap(); assert_eq!((&h.mundo.mudancas, h.jogador.pos, h.tempo), (&g.mundo.mudancas, g.jogador.pos, g.tempo)); assert!(Jogo::abre("lixo").is_none() && Jogo::abre("semente 1\nc 0 0 zz:1").is_none());
    }
}
