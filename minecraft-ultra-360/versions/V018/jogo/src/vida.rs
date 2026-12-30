//! Vida, fome, fôlego, efeitos e experiência com as contas do Java 26.x (docs/MECANICAS.md, capítulos 4, 5 e 7).
/// Efeitos, na ordem do registro do Java.
pub mod ef {
    pub const VELOCIDADE: usize = 0; pub const LENTIDAO: usize = 1; pub const PRESSA: usize = 2; pub const FADIGA: usize = 3; pub const FORCA: usize = 4; pub const SUPERSALTO: usize = 7; pub const NAUSEA: usize = 8; pub const REGENERA: usize = 9;
    pub const RESISTE: usize = 10; pub const SEM_FOGO: usize = 11; pub const FOLEGO: usize = 12; pub const VISAO: usize = 15; pub const FOME: usize = 16; pub const FRAQUEZA: usize = 17; pub const VENENO: usize = 18; pub const DECOMPOE: usize = 19;
    pub const VIDA_EXTRA: usize = 20; pub const ABSORVE: usize = 21; pub const SACIA: usize = 22; pub const LEVITA: usize = 24; pub const QUEDA_LENTA: usize = 27; pub const CONDUTO: usize = 28; pub const GOLFINHO: usize = 29; pub const TODOS: usize = 33;
}
/// De onde veio o dano: escolhe a proteção que vale e a frase da morte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Causa { #[default] Golpe, Flecha, Projetil, Explosao, Queda, Fogo, Queima, Lava, Magma, Afogado, Fome, Sufoca, Cacto, Baga, Espeto, Vazio, Magia, Decompoe, Raio, Comando }
impl Causa {
    /// Nada diminui este dano.
    fn cru(self) -> bool { matches!(self, Self::Vazio | Self::Comando | Self::Fome) }
    /// Qual das proteções próprias vale: fogo, explosão, projétil ou queda.
    fn tipo(self) -> Option<usize> { match self { Self::Fogo | Self::Queima | Self::Lava | Self::Magma => Some(1), Self::Explosao => Some(2), Self::Flecha | Self::Projetil => Some(3), Self::Queda | Self::Espeto => Some(4), _ => None } }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vida { pub vida: f32, pub fome: i32, pub sat: f32, pub cansaco: f32, pub relogio: i32, pub ar: i32, pub fogo: i32, /// Ticks que faltam da proteção depois de um golpe, e o tamanho dele
    pub folga: i32, pub ultimo: f32, pub morto: bool, pub nivel: u32, pub xp: f32, /// Para o coração tremer e a tela piscar
    pub golpe: i32, /// Cada efeito: ticks que faltam e nível, com 0 para o primeiro
    pub ef: [(i32, u8); ef::TODOS], /// Corações dourados
    pub escudo: f32, pub dificuldade: u8, /// O último dano
    pub causa: Causa, /// Pontos dos encantamentos vestidos: geral, fogo, explosão, projétil e queda
    pub prot: [u8; 5], /// Nível de Respiração do capacete
    pub folego: u8, pub gasta_ar: u8, /// Regras do jogo desligadas: 1 queda, 2 fogo, 4 afogamento, 8 cura pela fome
    pub poupa: u8 }
impl Default for Vida { fn default() -> Self { Self { vida: 20.0, fome: 20, sat: 5.0, cansaco: 0.0, relogio: 0, ar: 300, fogo: 0, folga: 0, ultimo: 0.0, morto: false, nivel: 0, xp: 0.0, golpe: 0, ef: [(0, 0); ef::TODOS], escudo: 0.0, dificuldade: 2, causa: Causa::Golpe, prot: [0; 5], folego: 0, gasta_ar: 0, poupa: 0 } } }
/// Quanto do dano passa pela armadura.
pub fn passa(dano: f32, armadura: f32, dureza: f32) -> f32 { dano * (1.0 - (armadura - dano / (2.0 + dureza / 4.0)).clamp(armadura * 0.2, 20.0) / 25.0) }
impl Vida {
    /// Nível do efeito contando de 1, ou 0 quando não há.
    pub fn tem(&self, n: usize) -> i32 { if self.ef[n].0 > 0 { i32::from(self.ef[n].1) + 1 } else { 0 } }
    /// Dá um efeito: o nível maior vence; no mesmo nível, o que dura mais.
    pub fn da(&mut self, n: usize, ticks: i32, nivel: u8) { let v = self.ef[n]; if v.0 <= 0 || nivel > v.1 || nivel == v.1 && ticks > v.0 { self.ef[n] = (ticks, nivel); if n == ef::ABSORVE { self.escudo = self.escudo.max(4.0 * f32::from(nivel + 1)); } } }
    /// O balde de leite.
    pub fn limpa(&mut self) { self.ef = [(0, 0); ef::TODOS]; self.escudo = 0.0; self.vida = self.vida.min(self.cheia()); }
    pub fn cheia(&self) -> f32 { 20.0 + 4.0 * self.tem(ef::VIDA_EXTRA) as f32 }
    /// Dano; a armadura protege quando `corpo` é verdade. Durante a folga só passa o que exceder o golpe anterior. Devolve se machucou.
    pub fn fere(&mut self, dano: f32, armadura: (u8, f32), corpo: bool, causa: Causa) -> bool {
        if self.morto || dano <= 0.0 || self.poupa & match causa { Causa::Queda | Causa::Espeto => 1, Causa::Fogo | Causa::Queima | Causa::Lava | Causa::Magma => 2, Causa::Afogado => 4, _ => 0 } != 0 { return false; } let novo = self.folga <= 0; let d = if novo { dano } else if dano > self.ultimo { dano - self.ultimo } else { return false }; self.ultimo = dano;
        let mut d = if corpo { passa(d, f32::from(armadura.0), armadura.1) } else { d }; if !causa.cru() { d *= (1.0 - 0.2 * self.tem(ef::RESISTE) as f32).max(0.0); let p = u32::from(self.prot[0]) + causa.tipo().map_or(0, |t| u32::from(self.prot[t])); d *= 1.0 - p.min(20) as f32 / 25.0; } self.causa = causa;
        let come = d.min(self.escudo); self.escudo -= come; self.vida = (self.vida - (d - come)).max(0.0); if novo { self.folga = 10; self.golpe = 10; } if corpo { self.cansaco += 0.1; } self.morto = self.vida <= 0.0; true
    }
    pub fn cura(&mut self, v: f32) { if !self.morto { self.vida = (self.vida + v).min(self.cheia()); } }
    pub fn come(&mut self, fome: u8, sat: f32) { self.fome = (self.fome + i32::from(fome)).min(20); self.sat = (self.sat + f32::from(fome) * sat * 2.0).min(self.fome as f32); }
    pub fn falta(&self) -> f32 { Self::falta_em(self.nivel) }
    fn falta_em(n: u32) -> f32 { (if n >= 30 { 112 + (n - 30) * 9 } else if n >= 15 { 37 + (n - 15) * 5 } else { 7 + n * 2 }) as f32 }
    pub fn ganha(&mut self, v: f32) { let mut v = self.xp * self.falta() + v; while v >= self.falta() - 1e-4 { v -= self.falta(); self.nivel += 1; } self.xp = (v / self.falta()).max(0.0); }
    fn efeitos(&mut self) {
        use ef::*;
        for n in 0..TODOS {
            let (t, k) = self.ef[n]; if t <= 0 { continue; } let vez = |cada: i32| t % (cada >> k.min(5)).max(1) == 0;
            match n {
                REGENERA if vez(50) => self.cura(1.0), VENENO if vez(25) && self.vida > 1.0 => { self.vida = (self.vida - 1.0).max(1.0); self.golpe = 10; self.causa = Causa::Magia; }
                DECOMPOE if vez(40) => { self.folga = 0; self.fere(1.0, (0, 0.0), false, Causa::Decompoe); } FOME => self.cansaco += 0.005 * f32::from(k + 1), SEM_FOGO => self.fogo = 0, SACIA => self.come(k + 1, 1.0), _ => {}
            }
            self.ef[n].0 -= 1; if t == 1 { if n == ABSORVE { self.escudo = 0.0; } self.vida = self.vida.min(self.cheia()); }
        }
    }
    /// `submerso`: a cabeça está dentro da água.
    pub fn tick(&mut self, submerso: bool) {
        self.folga = (self.folga - 1).max(0); self.golpe = (self.golpe - 1).max(0); if self.morto { return; } self.efeitos(); if self.morto { return; }
        if self.cansaco > 4.0 { self.cansaco -= 4.0; if self.sat > 0.0 { self.sat = (self.sat - 1.0).max(0.0); } else if self.dificuldade > 0 { self.fome = (self.fome - 1).max(0); } }
        let ferido = self.vida > 0.0 && self.vida < self.cheia() && self.poupa & 8 == 0; self.relogio += 1;
        if self.dificuldade == 0 { if ferido && self.relogio % 20 == 0 { self.cura(1.0); } if self.fome < 20 && self.relogio % 10 == 0 { self.fome += 1; } self.relogio %= 1000; }
        else if self.sat > 0.0 && ferido && self.fome >= 20 { if self.relogio >= 10 { let f = self.sat.min(6.0); self.cura(f / 6.0); self.cansaco += f; self.relogio = 0; } }
        else if self.fome >= 18 && ferido { if self.relogio >= 80 { self.cura(1.0); self.cansaco += 6.0; self.relogio = 0; } }
        else if self.fome <= 0 { if self.relogio >= 80 { if self.vida > [20.0, 10.0, 1.0, 0.0][self.dificuldade.min(3) as usize] { self.fere(1.0, (0, 0.0), false, Causa::Fome); } self.relogio = 0; } } else { self.relogio = 0; }
        if submerso && self.tem(ef::FOLEGO) == 0 && self.tem(ef::CONDUTO) == 0 { self.gasta_ar += 1; if self.gasta_ar > self.folego { self.gasta_ar = 0; self.ar -= 1; } if self.ar <= -20 { self.ar = 0; self.fere(2.0, (0, 0.0), false, Causa::Afogado); } } else if !submerso { self.ar = (self.ar + 4).min(300); }
        if self.fogo > 0 { if self.fogo % 20 == 0 && self.tem(ef::SEM_FOGO) == 0 { self.fere(1.0, (0, 0.0), false, Causa::Queima); } self.fogo -= 1; }
    }
}
#[cfg(test)]
mod testes {
    use super::*; const NU: (u8, f32) = (0, 0.0);
    fn passam(v: &mut Vida, n: i32) { for _ in 0..n { v.tick(false); } }
    #[test]
    fn contas_da_vida_e_da_fome() {
        let mut v = Vida { vida: 14.0, sat: 20.0, ..Default::default() }; let mut n = 0; while v.vida < 20.0 { v.tick(false); n += 1; assert!(n < 9000); } assert!(v.sat < 16.0, "curar gasta comida");
        for (d, resta) in [(1, 10.0), (2, 1.0), (3, 0.0)] { let mut v = Vida { fome: 0, sat: 0.0, dificuldade: d, ..Default::default() }; passam(&mut v, 80 * 40); assert_eq!((v.vida, v.morto), (resta, d == 3), "fome na dificuldade {d}"); }
        let mut v = Vida { dificuldade: 0, vida: 10.0, fome: 4, sat: 0.0, ..Default::default() }; passam(&mut v, 200); assert_eq!((v.vida, v.fome), (20.0, 20), "pacífico");
        let mut v = Vida { fome: 10, sat: 0.0, ..Default::default() }; v.come(8, 0.8); assert_eq!((v.fome, v.sat), (18, 12.8)); let mut v = Vida::default(); v.ganha(7.0); assert_eq!(v.nivel, 1); v.ganha(9.0 + 11.0); assert_eq!(v.nivel, 3); v.fere(99.0, NU, false, Causa::Golpe); assert!(v.morto);
    }
    #[test]
    fn afoga_e_o_ar_volta_aos_poucos() { let mut v = Vida::default(); for _ in 0..320 { v.tick(true); } assert_eq!(v.vida, 18.0); let mut v = Vida { ar: 100, ..Default::default() }; passam(&mut v, 10); assert_eq!(v.ar, 140); passam(&mut v, 40); assert_eq!(v.ar, 300); }
    #[test]
    fn armadura_dureza_e_golpe_mais_forte() {
        assert!((passa(10.0, 20.0, 0.0) - 4.0).abs() < 0.01, "ferro mais forte sem dureza"); assert!((passa(10.0, 20.0, 8.0) - 3.0).abs() < 0.01, "diamante completo contra 10"); assert!((passa(10.0, 20.0, 12.0) - 2.8).abs() < 0.01, "netherita");
        let mut v = Vida::default(); assert!(v.fere(4.0, NU, true, Causa::Golpe)); assert!(!v.fere(4.0, NU, true, Causa::Golpe), "golpe igual não passa"); assert!(v.fere(7.0, NU, true, Causa::Golpe)); assert_eq!(v.vida, 13.0, "só a diferença"); passam(&mut v, 10); assert!(v.fere(1.0, NU, true, Causa::Golpe));
    }
    #[test]
    fn efeitos_contam_como_no_java() {
        let mut v = Vida { sat: 0.0, fome: 10, ..Default::default() }; v.da(ef::VENENO, 100, 0); passam(&mut v, 101); assert_eq!(v.vida, 16.0); v.da(ef::VENENO, 2000, 1); passam(&mut v, 2000); assert_eq!(v.vida, 1.0, "veneno não mata"); v.da(ef::DECOMPOE, 80, 0); passam(&mut v, 80); assert!(v.morto, "decomposição mata");
        let mut v = Vida { vida: 10.0, sat: 0.0, fome: 10, ..Default::default() }; v.da(ef::REGENERA, 100, 1); passam(&mut v, 100); assert_eq!(v.vida, 14.0); v.da(ef::ABSORVE, 2400, 0); v.fere(5.0, NU, false, Causa::Golpe); assert_eq!((v.escudo, v.vida), (0.0, 13.0)); v.da(ef::ABSORVE, 50, 3); assert_eq!(v.escudo, 16.0); v.limpa(); assert_eq!((v.escudo, v.tem(ef::ABSORVE)), (0.0, 0));
        let mut v = Vida::default(); v.da(ef::RESISTE, 100, 0); v.fere(10.0, NU, false, Causa::Golpe); assert_eq!(v.vida, 12.0); v.da(ef::LENTIDAO, 50, 1); v.da(ef::LENTIDAO, 900, 0); assert_eq!(v.ef[ef::LENTIDAO], (50, 1), "o mais forte fica");
    }
}
