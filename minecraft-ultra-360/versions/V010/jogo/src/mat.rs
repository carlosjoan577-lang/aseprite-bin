//! O que `f32`/`f64` só têm na biblioteca padrão, com os mesmos nomes para o código do Horizon entrar como está.
#[allow(dead_code)]
pub trait Mat {
    fn sqrt(self) -> Self;
    fn powi(self, n: i32) -> Self;
}
impl Mat for f32 {
    fn sqrt(self) -> f32 { libm::sqrtf(self) }
    fn powi(self, n: i32) -> f32 { (0..n).fold(1.0, |a, _| a * self) }
}
impl Mat for f64 {
    fn sqrt(self) -> f64 { libm::sqrt(self) }
    fn powi(self, n: i32) -> f64 { (0..n).fold(1.0, |a, _| a * self) }
}
