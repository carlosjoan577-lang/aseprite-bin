//! O que `gpu.c` mede a cada quadro.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Medida { pub comandos: u32, pub desenhos: u32, pub vertices: u32, pub espera_us: u32 }
