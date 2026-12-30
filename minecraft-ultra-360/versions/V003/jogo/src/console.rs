//! Ligação com a plataforma em C (`platform/xbox360`) e o laço principal.
use crate::{aloca::Blocos, cena, gpu::{self, Quadro}, gui::{self, Gui}, mat4::{olhar, perspectiva, vezes, move_por}, salvo::{self, Disco, Salvo}, sessao::{Bruto, Pagina, Sessao}, telas::{self, Teste}};
use alloc::{format, string::String, vec::Vec};
use core::{alloc::{GlobalAlloc, Layout}, cell::UnsafeCell, ffi::{CStr, c_char}};

unsafe extern "C" {
    fn plat_paginas(n: u32) -> *mut u8;
    fn plat_devolve(p: *mut u8);
    fn plat_ms() -> u32;
    fn plat_us() -> u32;
    fn plat_registra(m: *const c_char);
    fn plat_fatal(m: *const c_char) -> !;
    fn pad_le(i: u32, s: *mut Bruto) -> i32;
    fn pad_vibra(i: u32, forte: u32, leve: u32);
    fn arq_le(nome: *const c_char, d: *mut u8, max: u32) -> i32;
    fn arq_grava(nome: *const c_char, d: *const u8, n: u32) -> i32;
    fn video_fonte(i: u32) -> *const u8;
    fn video_sem_gpu();
    fn testes_roda();
    fn teste_pega(i: u32, nome: *mut *const c_char, det: *mut *const c_char) -> i32;
}

struct Global(UnsafeCell<Blocos>);
// Só a thread principal roda código Rust (a interrupção de vídeo é assembly e não aloca).
unsafe impl Sync for Global {}
unsafe impl GlobalAlloc for Global {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { unsafe { (*self.0.get()).pega(l, |n| plat_paginas(n as u32)) } }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { unsafe { (*self.0.get()).solta(p, l, |p, _| plat_devolve(p)) } }
}
#[global_allocator]
static MEMORIA: Global = Global(UnsafeCell::new(Blocos::novo()));

/// Texto em espaço fixo, para a mensagem de pânico não precisar de memória.
struct Curto([u8; 200], usize);
impl core::fmt::Write for Curto {
    fn write_str(&mut self, s: &str) -> core::fmt::Result { for b in s.bytes() { if self.1 < 199 { self.0[self.1] = b; self.1 += 1; } } Ok(()) }
}
#[panic_handler]
fn panico(i: &core::panic::PanicInfo) -> ! {
    let mut c = Curto([0; 200], 0);
    let l = i.location();
    let _ = core::fmt::write(&mut c, format_args!("{}:{} {}", l.map_or("", |l| l.file()), l.map_or(0, |l| l.line()), i.message()));
    unsafe { plat_fatal(c.0.as_ptr().cast()) }
}

fn registra(s: &str) { let mut v: Vec<u8> = s.bytes().filter(|b| *b != 0).collect(); v.push(0); unsafe { plat_registra(v.as_ptr().cast()) } }
/// Texturas e malhas da cena. Texto do erro se faltar algo.
fn prepara() -> Result<[Option<gpu::Malha>; 2], &'static str> {
    if gpu::inicia() != 0 { return Err("a GPU nao iniciou"); }
    let letras = gui::textura_letras(core::array::from_fn(|i| { let (l, a) = gui::LETRA[i]; unsafe { core::slice::from_raw_parts(video_fonte(i as u32), (l * a) as usize * 191) } }));
    if !gpu::textura(gui::T_LETRAS, 512, 512, 1, &letras) { return Err("sem memoria para as letras"); }
    let (t, n) = cena::textura();
    if !gpu::textura(gui::T_BLOCOS, 512, 512, n, &t) { return Err("sem memoria para as texturas"); }
    let c = cena::monta();
    Ok([gpu::Malha::nova(&c.chao), gpu::Malha::nova(&c.agua)])
}
const CEU: u32 = 0xFF78A7FF;
fn desenha_cena(q: &mut Quadro, s: &Sessao, malhas: &[Option<gpu::Malha>; 2], t: f32, v: &mut Vec<gui::Vert>) {
    let p = s.jogador.no_quadro(s.parcial());
    let olho = [p[0] + 16.0, 4.62, p[1] + 28.0];
    let m = vezes(&perspectiva(70.0, 16.0 / 9.0, 0.05, 256.0), &olhar(s.jogador.yaw, s.jogador.pitch));
    q.matriz(&m);
    let o = move_por(olho.map(|v| -v as f32));
    q.vs(4, &[[o[0][3], o[1][3], o[2][3], 0.0], [1.0 / 256.0, 1.0 / 4096.0, 1.0 / 4096.0, 0.0], [-1.0 / 32.0, 1.6, 0.0, 1.0], [1.0, 0.05, 1.0, 0.0], [4.0, -3.0, 0.0, 1.0]]);
    let c = [16, 8, 0].map(|s| (CEU >> s & 255) as f32 / 255.0);
    q.ps(0, &[[0.5, 0.0, 0.0, 0.0], [c[0], c[1], c[2], 0.0]]);
    use gpu::{FUNDO_SOME, MISTURA, Z, Z_GRAVA};
    if let Some(m) = &malhas[0] { q.mundo(m, Z | Z_GRAVA | FUNDO_SOME, gui::T_BLOCOS); }
    v.clear(); cena::cubos(t, olho, v);
    q.geral(v, Z | Z_GRAVA | FUNDO_SOME, gui::T_BLOCOS);
    if let Some(m) = &malhas[1] { q.ps(0, &[[0.0; 4]]); q.mundo(m, Z | MISTURA, gui::T_BLOCOS); }
}
const VAGAS: [&CStr; 2] = [c"GAME:\\ultra360_a.sav", c"GAME:\\ultra360_b.sav"];
struct Arquivos;
impl Disco for Arquivos {
    fn le(&mut self, vaga: usize) -> Option<Vec<u8>> {
        let mut v = alloc::vec![0; salvo::MAX];
        let n = unsafe { arq_le(VAGAS[vaga].as_ptr(), v.as_mut_ptr(), salvo::MAX as u32) };
        v.truncate(usize::try_from(n).ok()?);
        Some(v)
    }
    fn grava(&mut self, vaga: usize, d: &[u8]) -> bool { unsafe { arq_grava(VAGAS[vaga].as_ptr(), d.as_ptr(), d.len() as u32) == 0 } }
}
fn testes() -> Vec<Teste> {
    let texto = |p: *const c_char| String::from_utf8_lossy(unsafe { CStr::from_ptr(p) }.to_bytes()).into_owned();
    (0..).map_while(|i| { let (mut n, mut d) = (c"".as_ptr(), c"".as_ptr()); let e = unsafe { teste_pega(i, &mut n, &mut d) }; (e >= 0).then(|| Teste { estado: e as u32, nome: texto(n), detalhe: texto(d) }) }).collect()
}

/// Laço principal. Volta quando o jogador pede para sair.
#[unsafe(no_mangle)]
extern "C" fn jogo_laco() {
    let (mut disco, mut g, mut soltos) = (Arquivos, Gui::default(), Vec::new());
    let (mut arquivo, texto) = Salvo::abre(&mut disco);
    let mut antes = unsafe { plat_ms() };
    let (mut ms, mut medida_em) = (0i64, 0);
    let mut s = Sessao::nova(ms, texto.as_deref());
    registra(&format!("abertura {}, dados salvos {}", s.aberturas, if texto.is_some() { "lidos" } else { "novos" }));
    let mut pode = arquivo.grava(&mut disco, &s.texto_salvo());
    registra(if pode { "gravacao conferida" } else { "AVISO pasta nao aceita gravacao" });
    let (mut lista, mut brutos, mut motores, mut us) = (testes(), [None; 4], [[0u16; 2]; 4], 0);
    let malhas = match prepara() { Ok(m) => m, Err(e) => { registra(&format!("FATAL {e}")); unsafe { plat_fatal(c"A GPU nao iniciou o 3D".as_ptr()) } } };
    registra("cena pronta");
    loop {
        let agora = unsafe { plat_ms() };
        ms += i64::from(agora.wrapping_sub(antes));
        antes = agora;
        let ini = unsafe { plat_us() };
        for (i, b) in brutos.iter_mut().enumerate() {
            // procurar um controle desligado é lento no console: um por vez, a cada 15 quadros
            if b.is_none() && s.quadros > 0 && s.quadros as usize % 60 != i * 15 { continue; }
            let mut e = Bruto::default();
            *b = (unsafe { pad_le(i as u32, &mut e) } == 0).then_some(e);
        }
        let r = s.quadro(ms, &brutos, us);
        for (i, m) in s.motores.into_iter().enumerate() {
            let Some(m) = m else { motores[i] = [0; 2]; continue };
            if m != motores[i] { motores[i] = m; unsafe { pad_vibra(i as u32, m[0].into(), m[1].into()) } registra(&format!("vibra {} {} {}", i + 1, m[0], m[1])); }
        }
        for e in core::mem::take(&mut s.eventos) { registra(&e); }
        if r.salvar { pode = arquivo.grava(&mut disco, &s.texto_salvo()); registra(if pode { "salvo" } else { "AVISO nao salvou" }); }
        if r.sair { registra(&format!("saida: {} quadros, {} ticks, {ms} ms", s.quadros, s.ticks)); return; }
        if r.testar { unsafe { testes_roda() } lista = testes(); }
        g.limpa();
        telas::desenha(&s, &lista, if pode { "Salvando nesta pasta" } else { "Pasta não aceita gravação" }, &gpu::medida(), &mut g);
        let Some(mut q) = Quadro::abre(CEU) else { registra("FATAL a GPU parou de responder"); unsafe { video_sem_gpu(); plat_fatal(c"A GPU parou de responder".as_ptr()) } };
        if s.pagina == Pagina::Mover { desenha_cena(&mut q, &s, &malhas, (ms % 1_000_000) as f32 / 1000.0, &mut soltos); }
        q.gui(&g);
        us = unsafe { plat_us() }.wrapping_sub(ini);
        if ms / 10_000 != medida_em {
            medida_em = ms / 10_000;
            let m = unsafe { &*MEMORIA.0.get() };
            registra(&format!("medida: {} quadros, {} ticks, {ms} ms, media {} us, pior {} us, {} desenhos, {} vertices, memoria {} KiB", s.quadros, s.ticks, s.medida.media_us, s.medida.pior_us, gpu::medida().desenhos, gpu::medida().vertices, m.reservado / 1024));
        }
        q.fecha();
    }
}
