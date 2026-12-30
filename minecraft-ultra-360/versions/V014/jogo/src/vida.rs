//! Vida, fome, fôlego e experiência com as contas da 1.12.2.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vida { pub vida: f32, pub fome: i32, pub sat: f32, pub cansaco: f32, pub relogio: i32, pub ar: i32, pub fogo: i32, /// Ticks sem levar outro golpe
    pub folga: i32, pub morto: bool, pub nivel: u32, pub xp: f32, /// Para o coração tremer e a tela piscar
    pub golpe: i32, /// Efeitos, em ticks: regeneração, veneno, fome e resistência ao fogo
    pub regenera: i32, pub veneno: i32, pub fome_ruim: i32, pub sem_fogo: i32, /// Corações dourados
    pub escudo: f32 }
impl Default for Vida { fn default() -> Self { Self { vida: 20.0, fome: 20, sat: 5.0, cansaco: 0.0, relogio: 0, ar: 300, fogo: 0, folga: 0, morto: false, nivel: 0, xp: 0.0, golpe: 0, regenera: 0, veneno: 0, fome_ruim: 0, sem_fogo: 0, escudo: 0.0 } } }
impl Vida {
    /// Dano; a armadura protege quando `corpo` é verdade. Devolve se machucou.
    pub fn fere(&mut self, dano: f32, armadura: u8, corpo: bool) -> bool {
        if self.morto || self.folga > 0 || dano <= 0.0 { return false; }
        let d = if corpo { let a = f32::from(armadura); dano * (1.0 - (a - dano / 2.0).clamp(a * 0.2, 20.0) / 25.0) } else { dano };
        let come = d.min(self.escudo); self.escudo -= come; let d = d - come; self.vida = (self.vida - d).max(0.0); self.folga = 10; self.golpe = 10; self.cansaco += 0.1; self.morto = self.vida <= 0.0; true
    }
    pub fn cura(&mut self, v: f32) { if !self.morto { self.vida = (self.vida + v).min(20.0); } }
    pub fn come(&mut self, fome: u8, sat: f32) { self.fome = (self.fome + i32::from(fome)).min(20); self.sat = (self.sat + f32::from(fome) * sat * 2.0).min(self.fome as f32); }
    pub fn falta(&self) -> f32 { self.falta_em(self.nivel) }
    fn falta_em(&self, n: u32) -> f32 { (if n >= 30 { 112 + (n - 30) * 9 } else if n >= 15 { 37 + (n - 15) * 5 } else { 7 + n * 2 }) as f32 }
    pub fn ganha(&mut self, v: f32) { let mut v = self.xp * self.falta() + v; while v >= self.falta() - 1e-4 { v -= self.falta(); self.nivel += 1; } self.xp = (v / self.falta()).max(0.0); }
    /// `submerso`: a cabeça está dentro da água.
    pub fn tick(&mut self, submerso: bool) {
        self.folga = (self.folga - 1).max(0); self.golpe = (self.golpe - 1).max(0); if self.morto { return; }
        if self.regenera > 0 { self.regenera -= 1; if self.regenera % 25 == 0 { self.cura(1.0); } } if self.veneno > 0 { self.veneno -= 1; if self.veneno % 25 == 0 && self.vida > 1.0 { self.vida -= 1.0; self.golpe = 10; } } if self.fome_ruim > 0 { self.fome_ruim -= 1; self.cansaco += 0.005; } if self.sem_fogo > 0 { self.sem_fogo -= 1; self.fogo = 0; }
        if self.cansaco > 4.0 { self.cansaco -= 4.0; if self.sat > 0.0 { self.sat = (self.sat - 1.0).max(0.0); } else { self.fome = (self.fome - 1).max(0); } }
        let ferido = self.vida > 0.0 && self.vida < 20.0;
        if self.sat > 0.0 && ferido && self.fome >= 20 { self.relogio += 1; if self.relogio >= 10 { let f = self.sat.min(6.0); self.cura(f / 6.0); self.cansaco += f; self.relogio = 0; } }
        else if self.fome >= 18 && ferido { self.relogio += 1; if self.relogio >= 80 { self.cura(1.0); self.cansaco += 6.0; self.relogio = 0; } }
        else if self.fome <= 0 { self.relogio += 1; if self.relogio >= 80 { if self.vida > 1.0 { self.fere(1.0, 0, false); } self.relogio = 0; } } else { self.relogio = 0; }
        if submerso { self.ar -= 1; if self.ar <= -20 { self.ar = 0; self.folga = 0; self.fere(2.0, 0, false); } } else { self.ar = 300; }
        if self.fogo > 0 { if self.fogo % 20 == 0 { self.fere(1.0, 0, false); } self.fogo -= 1; }
    }
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn contas_da_1_12() {
        let mut v = Vida { vida: 14.0, sat: 20.0, ..Default::default() }; let mut n = 0; while v.vida < 20.0 { v.tick(false); n += 1; assert!(n < 9000); } assert!(v.sat < 16.0, "curar gasta comida");
        let mut v = Vida { fome: 0, sat: 0.0, ..Default::default() }; for _ in 0..80 * 40 { v.tick(false); } assert_eq!((v.vida, v.morto), (1.0, false), "fome não mata no normal");
        let mut v = Vida::default(); for _ in 0..320 { v.tick(true); } assert_eq!(v.vida, 18.0); let mut v = Vida { fome: 10, sat: 0.0, ..Default::default() }; v.come(8, 0.8); assert_eq!((v.fome, v.sat), (18, 12.8));
        let mut v = Vida::default(); assert!(v.fere(10.0, 20, true)); assert!((v.vida - 16.0).abs() < 0.01, "diamante completo contra 10"); assert!(!v.fere(10.0, 0, true), "meio segundo de folga"); let mut v = Vida::default(); v.ganha(7.0); assert_eq!(v.nivel, 1); v.ganha(9.0 + 11.0); assert_eq!(v.nivel, 3); v.fere(99.0, 0, false); assert!(v.morto);
    }
}
