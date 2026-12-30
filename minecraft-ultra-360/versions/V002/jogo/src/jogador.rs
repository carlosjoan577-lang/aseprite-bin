//! Boneco da tela de movimento: chão plano, com o passo por tick do Minecraft (atrito 0,6 x 0,91 e aceleração 0,1).
//! Serve para sentir o controle. A física completa, com blocos e colisão, entra nas versões de mundo.
#[allow(unused_imports)] // no PC quem responde é a biblioteca padrão
use crate::mat::Mat;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Jogador { pub pos: [f64; 2], pub antes: [f64; 2], pub vel: [f64; 2], pub yaw: f32, pub pitch: f32, pub agachado: bool, pub correndo: bool }
impl Jogador {
    /// `mover` é `[esquerda, frente]`, com tamanho de 0 a 1.
    pub fn tick(&mut self, mover: [f32; 2]) {
        self.antes = self.pos;
        let k = 0.98 * if self.agachado { 0.3 } else { 1.0 };
        let a = 0.1 * if self.correndo { 1.3 } else { 1.0 };
        let (x, z) = (f64::from(mover[0] * k) * a, f64::from(mover[1] * k) * a);
        let r = f64::from(self.yaw).to_radians();
        let (s, c) = (libm::sin(r), libm::cos(r));
        self.vel[0] += x * c - z * s;
        self.vel[1] += z * c + x * s;
        for i in 0..2 {
            self.pos[i] += self.vel[i];
            self.vel[i] *= 0.6f32 as f64 * 0.91f32 as f64;
            if self.vel[i].abs() < 0.003 { self.vel[i] = 0.0; }
        }
    }
    pub fn olha(&mut self, (yaw, pitch): (f32, f32)) {
        self.yaw = (self.yaw + yaw) % 360.0;
        self.pitch = (self.pitch + pitch).clamp(-90.0, 90.0);
    }
    pub fn no_quadro(&self, parcial: f32) -> [f64; 2] { core::array::from_fn(|i| self.antes[i] + (self.pos[i] - self.antes[i]) * f64::from(parcial)) }
    pub fn blocos_por_segundo(&self) -> f64 { let d: [f64; 2] = core::array::from_fn(|i| self.pos[i] - self.antes[i]); (d[0] * d[0] + d[1] * d[1]).sqrt() * 20.0 }
}

#[cfg(test)]
mod testes {
    use super::*;
    fn anda(j: Jogador, m: [f32; 2]) -> Jogador { let mut j = j; for _ in 0..100 { j.tick(m); } j }
    #[test]
    fn velocidades_do_minecraft() {
        let v = |j, m| anda(j, m).blocos_por_segundo();
        assert!((v(Jogador::default(), [0.0, 1.0]) - 4.317).abs() < 0.001);
        assert!((v(Jogador { correndo: true, ..Default::default() }, [0.0, 1.0]) - 5.612).abs() < 0.001);
        assert!((v(Jogador { agachado: true, ..Default::default() }, [0.0, 1.0]) - 1.295).abs() < 0.001);
    }
    #[test]
    fn frente_segue_o_olhar() {
        // yaw 0 é sul (+z), 90 é oeste (-x), como no Minecraft
        let j = anda(Jogador::default(), [0.0, 1.0]); assert!(j.pos[1] > 1.0 && j.pos[0].abs() < 1e-9);
        let j = anda(Jogador { yaw: 90.0, ..Default::default() }, [0.0, 1.0]); assert!(j.pos[0] < -1.0 && j.pos[1].abs() < 1e-9);
        let j = anda(Jogador::default(), [1.0, 0.0]); assert!(j.pos[0] > 1.0, "esquerda de quem olha para o sul é leste");
    }
    #[test]
    fn para_sozinho() { let mut j = anda(Jogador::default(), [0.0, 1.0]); for _ in 0..20 { j.tick([0.0; 2]); } assert_eq!(j.vel, [0.0; 2]); }
}
