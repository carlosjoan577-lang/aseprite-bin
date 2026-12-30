//! Chamadas da GPU em C (`platform/xbox360/gpu.c`).
use crate::{gpu_medida::Medida, gui::{Gui, Vert}, mat4::Mat4};
use core::ffi::c_void;
pub const Z: u32 = 1;
pub const Z_GRAVA: u32 = 2;
pub const MISTURA: u32 = 4;
pub const FUNDO_SOME: u32 = 8;
pub const RECORTE: u32 = 16;
/// Soma a cor ao que está atrás, para o sol e a lua.
pub const SOMA: u32 = 32;
/// Só marca a profundidade.
pub const SEM_COR: u32 = 64;
/// Multiplica a cor pelo dobro do que está atrás, como as rachaduras do Java.
pub const DOBRA: u32 = 128;
/// Sombra, água e o resto dos shaders: ver `shaders.xsh`.
pub const AGUA: u32 = 256; pub const SOMBRA: u32 = 512;
unsafe extern "C" {
    fn gpu_alvo(slot: i32, l: u32, a: u32) -> i32;
    fn gpu_textura_em(constante: i32, slot: i32, modo: i32);
    fn gpu_sombra_abre(lado: u32);
    fn gpu_sombra_fecha(slot: i32);
    fn gpu_copia_cena(slot: i32);
    static g_gpu_medida: Medida;
    fn gpu_inicia() -> i32;
    fn gpu_memoria(n: u32) -> *mut u8;
    fn gpu_textura(slot: i32, l: u32, a: u32, niveis: u32, argb: *const u32) -> i32;
    fn gpu_textura_parte(slot: i32, nivel: u32, x: u32, y: u32, l: u32, a: u32, argb: *const u32);
    fn gpu_abre(cor: u32) -> i32;
    fn gpu_estado(formato: i32, estado: u32, slot: i32);
    fn gpu_vs(c: u32, v: *const f32, n: u32);
    fn gpu_ps(c: u32, v: *const f32, n: u32);
    fn gpu_solto(n: u32) -> *mut u8;
    fn gpu_desenha(tipo: i32, v: *const c_void, vertices: u32);
    fn gpu_fecha() -> i32;
}
pub fn medida() -> Medida { unsafe { g_gpu_medida } }
pub fn inicia() -> i32 { unsafe { gpu_inicia() } }
pub fn textura(slot: i32, l: u32, a: u32, niveis: u32, d: &[u32]) -> bool {
    assert!(d.len() >= (0..niveis).map(|k| ((l >> k) * (a >> k)) as usize).sum());
    unsafe { gpu_textura(slot, l, a, niveis, d.as_ptr()) == 0 }
}
/// Troca um quadrado de `l` pontos num dos níveis da textura.
pub fn textura_parte(slot: i32, nivel: u32, x: u32, y: u32, l: u32, d: &[u32]) { assert!(d.len() >= (l * l) as usize); unsafe { gpu_textura_parte(slot, nivel, x, y, l, l, d.as_ptr()) } }
/// Textura em que a GPU desenha.
pub fn alvo(slot: i32, l: u32, a: u32) -> bool { unsafe { gpu_alvo(slot, l, a) == 0 } }
pub fn memoria(n: u32) -> *mut u8 { unsafe { gpu_memoria(n) } }
/// Um quadro aberto. Só existe entre `abre` e `fecha`.
pub struct Quadro { /// Desenha com os shaders
    pub luz: bool }
impl Quadro {
    /// `None` se a GPU parou de responder.
    pub fn abre(cor: u32) -> Option<Self> { (unsafe { gpu_abre(cor) } == 0).then_some(Self { luz: false }) }
    pub fn fecha(self) -> bool { unsafe { gpu_fecha() == 0 } }
    pub fn matriz(&mut self, m: &Mat4) { unsafe { gpu_vs(0, m.as_ptr().cast(), 4) } }
    pub fn vs(&mut self, c: u32, v: &[[f32; 4]]) { unsafe { gpu_vs(c, v.as_ptr().cast(), v.len() as u32) } }
    pub fn ps(&mut self, c: u32, v: &[[f32; 4]]) { unsafe { gpu_ps(c, v.as_ptr().cast(), v.len() as u32) } }
    /// Vértices do formato `mundo` já na memória da GPU.
    pub fn cru(&mut self, p: *const u8, n: u32, estado: u32, slot: i32) { let f = if estado & AGUA != 0 { 3 } else if estado & SOMBRA != 0 { 4 } else if self.luz { 2 } else { 0 }; unsafe { gpu_estado(f, estado & 255, slot); gpu_desenha(13, p.cast(), n); } }
    pub fn geral(&mut self, v: &[Vert], estado: u32, slot: i32) {
        for v in v.chunks(65532) {
            let n = size_of_val(v);
            unsafe { let p = gpu_solto(n as u32); if p.is_null() { return; } core::ptr::copy_nonoverlapping(v.as_ptr().cast(), p, n); gpu_estado(if self.luz && estado & (MISTURA | DOBRA) == 0 { 5 } else { 1 }, estado, slot); gpu_desenha(13, p.cast(), v.len() as u32); }
        }
    }
    /// Tudo que `f` desenhar vai para o mapa de sombra. Só logo depois de `abre`.
    pub fn sombra(&mut self, lado: u32, slot: i32, f: impl FnOnce(&mut Self)) { unsafe { gpu_sombra_abre(lado) } f(self); unsafe { gpu_sombra_fecha(slot) } }
    /// Guarda a tela como está numa textura.
    pub fn copia_cena(&mut self, slot: i32) { unsafe { gpu_copia_cena(slot) } }
    pub fn textura_em(&mut self, constante: i32, slot: i32, modo: i32) { unsafe { gpu_textura_em(constante, slot, modo) } }
    pub fn gui(&mut self, g: &Gui) {
        self.luz = false; self.matriz(&crate::mat4::tela());
        self.vs(6, &[[0.0, 1.0, 0.0, 0.0]]); // sem névoa
        self.ps(0, &[[0.0; 4]; 2]);
        for (i, (t, a)) in g.grupos.iter().enumerate() { self.geral(&g.v[*a..g.grupos.get(i + 1).map_or(g.v.len(), |p| p.1)], MISTURA | if t & crate::gui::SOMADA != 0 { SOMA } else { 0 }, *t & 0xFFFF); }
    }
}
