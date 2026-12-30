//! Matrizes da câmera. Vetor à direita, linhas guardadas em sequência (cada linha é uma constante do shader).
//! Mundo do Minecraft: +y para cima, +x leste, +z sul; yaw 0 olha para +z e cresce para oeste; pitch positivo olha para baixo.
pub type Mat4 = [[f32; 4]; 4];
pub const UM: Mat4 = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
pub fn vezes(a: &Mat4, b: &Mat4) -> Mat4 { core::array::from_fn(|i| core::array::from_fn(|j| (0..4).map(|k| a[i][k] * b[k][j]).sum())) }
pub fn aplica(m: &Mat4, v: [f32; 3]) -> [f32; 4] { core::array::from_fn(|i| m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2] + m[i][3]) }
pub fn move_por(v: [f32; 3]) -> Mat4 { let mut m = UM; for i in 0..3 { m[i][3] = v[i]; } m }
pub fn escala(v: [f32; 3]) -> Mat4 { let mut m = UM; for i in 0..3 { m[i][i] = v[i]; } m }
/// Giro em volta de um eixo (0 x, 1 y, 2 z), regra da mão direita, em radianos.
pub fn gira(eixo: usize, a: f32) -> Mat4 {
    let (s, c) = (libm::sinf(a), libm::cosf(a));
    let (i, j) = ((eixo + 1) % 3, (eixo + 2) % 3);
    let mut m = UM;
    m[i][i] = c; m[i][j] = -s; m[j][i] = s; m[j][j] = c;
    m
}
/// Perspectiva com profundidade de 0 (perto) a 1 (longe), como a GPU recorta. `fov` é o ângulo vertical em graus.
pub fn perspectiva(fov: f32, aspecto: f32, perto: f32, longe: f32) -> Mat4 {
    let f = 1.0 / libm::tanf(fov.to_radians() / 2.0);
    let k = longe / (longe - perto);
    [[f / aspecto, 0.0, 0.0, 0.0], [0.0, f, 0.0, 0.0], [0.0, 0.0, -k, -k * perto], [0.0, 0.0, -1.0, 0.0]]
}
/// Do mundo (já relativo ao olho) para a câmera, que olha para -z.
pub fn olhar(yaw: f32, pitch: f32) -> Mat4 { vezes(&gira(0, pitch.to_radians()), &gira(1, (yaw + 180.0).to_radians())) }
pub fn direcao(yaw: f32, pitch: f32) -> [f32; 3] {
    let (y, p) = (yaw.to_radians(), pitch.to_radians());
    [-libm::sinf(y) * libm::cosf(p), -libm::sinf(p), libm::cosf(y) * libm::cosf(p)]
}
/// Tela de 1280x720 em pontos, com y para baixo.
pub fn tela() -> Mat4 { [[2.0 / 1280.0, 0.0, 0.0, -1.0], [0.0, -2.0 / 720.0, 0.0, 1.0], [0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0]] }

/// Os seis planos do campo de visão, para não desenhar o que está fora dele.
pub struct Visao([[f32; 4]; 6]);
impl Visao {
    pub fn nova(m: &Mat4) -> Self {
        let l = |s: f32, i: usize| core::array::from_fn(|j| m[3][j] + s * m[i][j]);
        Self([l(1.0, 0), l(-1.0, 0), l(1.0, 1), l(-1.0, 1), m[2], l(-1.0, 2)])
    }
    /// Caixa em coordenadas relativas ao olho.
    pub fn ve(&self, min: [f32; 3], max: [f32; 3]) -> bool {
        self.0.iter().all(|p| (0..3).map(|i| p[i] * if p[i] > 0.0 { max[i] } else { min[i] }).sum::<f32>() + p[3] >= 0.0)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    fn ponto(yaw: f32, pitch: f32, v: [f32; 3]) -> [f32; 3] { let m = vezes(&perspectiva(70.0, 16.0 / 9.0, 0.05, 512.0), &olhar(yaw, pitch)); let p = aplica(&m, v); [p[0] / p[3], p[1] / p[3], p[2] / p[3]] }
    #[test]
    fn camera_do_minecraft() {
        for (yaw, pitch) in [(0.0, 0.0), (90.0, 0.0), (180.0, 30.0), (-45.0, -60.0), (270.0, 89.0)] {
            let d = direcao(yaw, pitch);
            let p = ponto(yaw, pitch, d.map(|v| v * 10.0));
            assert!(p[0].abs() < 1e-5 && p[1].abs() < 1e-5 && p[2] > 0.9 && p[2] < 1.0, "{yaw} {pitch} {p:?}");
        }
        assert!(ponto(0.0, 0.0, [-1.0, 0.0, 5.0])[0] > 0.0, "olhando para o sul, oeste fica à direita");
        assert!(ponto(0.0, 0.0, [0.0, 1.0, 5.0])[1] > 0.0);
        assert!((ponto(0.0, 0.0, [0.0, 0.0, 0.05])[2]).abs() < 1e-4 && (ponto(0.0, 0.0, [0.0, 0.0, 512.0])[2] - 1.0).abs() < 1e-4);
    }
    #[test]
    fn visao_descarta_o_que_fica_fora() {
        let v = Visao::nova(&vezes(&perspectiva(70.0, 16.0 / 9.0, 0.05, 128.0), &olhar(0.0, 0.0)));
        let c = |x: f32, y: f32, z: f32| v.ve([x, y, z], [x + 16.0, y + 16.0, z + 16.0]);
        assert!(c(-8.0, -8.0, 20.0) && c(-8.0, -8.0, -8.0));
        assert!(!c(-8.0, -8.0, -40.0) && !c(-8.0, -8.0, 200.0) && !c(100.0, 0.0, 20.0) && !c(0.0, 90.0, 40.0));
    }
}
