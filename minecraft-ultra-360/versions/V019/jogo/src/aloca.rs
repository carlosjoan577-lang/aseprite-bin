//! Memória do jogo em Rust: listas de blocos livres por potência de dois (16 B a 32 KiB); acima disso, direto do sistema.
//! Uma trava em `console.rs` deixa uma linha por vez aqui. O heap Java é outro (UMR).
use core::{alloc::Layout, ptr::null_mut};
const MENOR: u32 = 4;
const N: usize = 12;
const PAGINA: usize = 64 * 1024;
pub struct Blocos { livres: [*mut u8; N], pub reservado: usize, pub usado: usize }
impl Blocos {
    pub const fn novo() -> Self { Self { livres: [null_mut(); N], reservado: 0, usado: 0 } }
    fn classe(l: &Layout) -> usize { (l.size().max(l.align()).max(1).next_power_of_two().trailing_zeros().max(MENOR) - MENOR) as usize }
    /// Pedidos grandes vão direto ao sistema: o tamanho em páginas.
    pub fn grande(l: &Layout) -> Option<usize> { (Self::classe(l) >= N && l.align() <= PAGINA).then(|| l.size().next_multiple_of(PAGINA)) }
    /// `sistema` devolve memória alinhada em 64 KiB, ou nulo.
    /// # Safety
    /// Mesmas regras de `GlobalAlloc::alloc`.
    pub unsafe fn pega(&mut self, l: Layout, sistema: impl Fn(usize) -> *mut u8) -> *mut u8 {
        let c = Self::classe(&l);
        if c >= N {
            if l.align() > PAGINA { return null_mut(); }
            let n = l.size().next_multiple_of(PAGINA); let p = sistema(n);
            if !p.is_null() { self.reservado += n; self.usado += n; }
            return p;
        }
        let t = 1usize << (c as u32 + MENOR);
        if self.livres[c].is_null() {
            let p = sistema(PAGINA);
            if p.is_null() { return p; }
            self.reservado += PAGINA;
            for i in (0..PAGINA / t).rev() { unsafe { let b = p.add(i * t); b.cast::<*mut u8>().write(self.livres[c]); self.livres[c] = b; } }
        }
        let p = self.livres[c];
        self.livres[c] = unsafe { p.cast::<*mut u8>().read() };
        self.usado += t;
        p
    }
    /// # Safety
    /// Mesmas regras de `GlobalAlloc::dealloc`.
    pub unsafe fn solta(&mut self, p: *mut u8, l: Layout, sistema: impl Fn(*mut u8, usize)) {
        let c = Self::classe(&l);
        if c >= N { let n = l.size().next_multiple_of(PAGINA); self.reservado -= n; self.usado -= n; return sistema(p, n); }
        self.usado -= 1 << (c as u32 + MENOR);
        unsafe { p.cast::<*mut u8>().write(self.livres[c]); }
        self.livres[c] = p;
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn nada_se_sobrepoe_e_tudo_volta() {
        let pag = |n| Layout::from_size_align(n, PAGINA).unwrap();
        let (mut b, mut vivos, mut s) = (Blocos::novo(), Vec::<(*mut u8, Layout, u8)>::new(), 99u32);
        let mut pico = 0;
        for i in 0..60_000u32 {
            s ^= s << 13; s ^= s >> 17; s ^= s << 5;
            if !vivos.is_empty() && (s & 1 == 0 || vivos.len() > 200 || i > 59_000) {
                let (p, l, m) = vivos.swap_remove(s as usize / 2 % vivos.len());
                unsafe { assert!((0..l.size()).all(|k| *p.add(k) == m)); b.solta(p, l, |p, n| std::alloc::dealloc(p, pag(n))); }
            } else if i <= 59_000 {
                let l = Layout::from_size_align((s >> 8) as usize % if s & 62 == 0 { 200_000 } else { 700 } + 1, 1 << (s >> 4 & 7)).unwrap();
                let p = unsafe { b.pega(l, |n| std::alloc::alloc(pag(n))) };
                assert!(!p.is_null() && p as usize % l.align() == 0);
                unsafe { p.write_bytes(i as u8, l.size()); }
                vivos.push((p, l, i as u8));
            }
            pico = pico.max(b.usado);
        }
        assert!(vivos.is_empty() && b.usado == 0 && b.reservado <= pico + N * PAGINA * 2, "{} {pico}", b.reservado);
        assert!(unsafe { b.pega(Layout::new::<u64>(), |_| null_mut()) } as usize != 0 || b.reservado == 0);
    }
}
