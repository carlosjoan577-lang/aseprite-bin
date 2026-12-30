//! Ligação com a plataforma em C (`platform/xbox360`) e o laço principal.
use crate::{aloca::Blocos, anima::{self, Fitas}, cena, corpo::{self, Pose}, cenario::{self, Cenario}, gpu::{self, Quadro}, gui::{self, Gui}, hud::{self, Letras, Tela}, menu::{self, Pedido, Resumo}, modelo::Mascara, tex, salvo::{self, Disco, Salvo}, som::{Maestro, Mesa}, sessao::{self, Bruto, Pagina, Sessao}, skins::{self, Pastas}, telas::{self, Teste}};
use crate::oficina::{Oficina, Oficio};
use alloc::{format, string::String, sync::Arc, vec::Vec};
use core::{alloc::{GlobalAlloc, Layout}, cell::UnsafeCell, sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, Ordering}, ffi::{CStr, c_char}};

unsafe extern "C" {
    fn plat_paginas(n: u32) -> *mut u8;
    fn plat_devolve(p: *mut u8);
    fn plat_ms() -> u32;
    fn plat_us() -> u32;
    /// Modo de imagem guardado; de 0 em diante, guarda um novo e devolve 1 se deu certo.
    fn plat_imagem(novo: i32) -> i32;
    fn plat_registra(m: *const c_char);
    fn plat_fatal(m: *const c_char) -> !;
    fn pad_le(i: u32, s: *mut Bruto) -> i32;
    fn pad_vibra(i: u32, forte: u32, leve: u32);
    fn arq_le(nome: *const c_char, d: *mut u8, max: u32) -> i32;
    fn arq_parte(nome: *const c_char, de: u32, d: *mut u8, max: u32) -> i32;
    fn audio_abre() -> i32;
    fn audio_vago() -> *mut f32;
    fn audio_manda();
    fn audio_ritmo();
    fn audio_conta(qual: u32) -> u32;
    fn audio_fecha();
    fn pasta_abre(nome: *const c_char) -> i32;
    fn pasta_prox(nome: *mut u8, tam: *mut u32) -> i32;
    fn pasta_fecha();
    fn pasta_erro() -> u32;
    fn teclado_abre(usuario: u32, padrao: *const u16, chat: i32) -> i32;
    fn teclado_olha(texto: *mut u16, n: u32) -> i32;
    fn perfil_nome(i: u32, nome: *mut u8);
    fn arq_grava(nome: *const c_char, d: *const u8, n: u32) -> i32;
    fn video_fonte(i: u32) -> *const u8;
    fn video_sem_gpu();
    fn testes_roda();
    fn linha_cria(r: extern "C" fn(u32), dado: u32, nucleo: u32) -> i32;
    fn linha_quem() -> u32;
    fn linha_dorme(ms: u32);
    fn teste_pega(i: u32, nome: *mut *const c_char, det: *mut *const c_char) -> i32;
}

/// Uma linha por vez mexe nas listas; a interrupção de vídeo é assembly e não aloca.
struct Global(UnsafeCell<Blocos>, AtomicBool);
unsafe impl Sync for Global {}
unsafe impl GlobalAlloc for Global {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { // o sistema demora a dar páginas: fora da trava, para uma linha não parar a outra
        if let Some(n) = Blocos::grande(&l) { let p = unsafe { plat_paginas(n as u32) }; if !p.is_null() { self.com(|b| { b.reservado += n; b.usado += n; }); } return p; } self.com(|b| unsafe { b.pega(l, |n| plat_paginas(n as u32)) }) }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { if let Some(n) = Blocos::grande(&l) { unsafe { plat_devolve(p) } return self.com(|b| { b.reservado -= n; b.usado -= n; }); } self.com(|b| unsafe { b.solta(p, l, |p, _| plat_devolve(p)) }) }
}
impl Global { fn com<T>(&self, f: impl FnOnce(&mut Blocos) -> T) -> T { while self.1.compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() { core::hint::spin_loop(); } let r = f(unsafe { &mut *self.0.get() }); self.1.store(false, Ordering::Release); r } }
#[global_allocator]
static MEMORIA: Global = Global(UnsafeCell::new(Blocos::novo()), AtomicBool::new(false));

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
    // numa linha de trabalho, quem mostra o erro é a principal, no começo do próximo quadro
    if unsafe { linha_quem() } != PRINCIPAL.load(Ordering::Relaxed) { if ERRO.1.compare_exchange(0, 1, Ordering::AcqRel, Ordering::Relaxed).is_ok() { unsafe { *ERRO.0.get() = c.0; } ERRO.1.store(2, Ordering::Release); } loop { unsafe { linha_dorme(1000) } } }
    unsafe { plat_fatal(c.0.as_ptr().cast()) }
}
struct Erro(UnsafeCell<[u8; 200]>, AtomicU32); unsafe impl Sync for Erro {}
static ERRO: Erro = Erro(UnsafeCell::new([0; 200]), AtomicU32::new(0)); static PRINCIPAL: AtomicU32 = AtomicU32::new(0);
/// A oficina vive até o fim do programa; as linhas de trabalho a acham por aqui.
static OFICINA: AtomicPtr<Oficina> = AtomicPtr::new(core::ptr::null_mut());
extern "C" fn trabalha(_: u32) {
    let Some(of) = (unsafe { OFICINA.load(Ordering::Acquire).as_ref() }) else { return }; let mut o = Oficio::novo(); let n = of.entra();
    loop { let Some((v, t)) = of.pega(n) else { unsafe { linha_dorme(1) } continue }; let ini = unsafe { plat_us() }; let r = o.faz(t); of.gasto.fetch_add(unsafe { plat_us() }.wrapping_sub(ini), Ordering::Relaxed); of.entrega(v, r); }
}
/// Uma linha em cada núcleo que o jogo não usa. Sem elas, o jogo faz tudo sozinho, como antes.
fn abre_oficina() -> Option<Arc<Oficina>> {
    PRINCIPAL.store(unsafe { linha_quem() }, Ordering::Relaxed); let of = Arc::new(Oficina::nova()); OFICINA.store(Arc::into_raw(of.clone()).cast_mut(), Ordering::Release);
    let certas = [2, 4].into_iter().filter(|n| unsafe { linha_cria(trabalha, *n, *n) } == 0).count(); let mut t = 0; while certas > 0 && !of.aberta() && t < 500 { unsafe { linha_dorme(1) } t += 1; }
    registra(&format!("linhas de trabalho: {certas}, {}", if of.aberta() { "andando" } else { "paradas" })); of.aberta().then_some(of)
}

fn registra(s: &str) { let mut v: Vec<u8> = s.bytes().filter(|b| *b != 0).collect(); v.push(0); unsafe { plat_registra(v.as_ptr().cast()) } }
static ATLAS: &[u8] = include_bytes!(env!("ATLAS"));
/// Atlas, interface, peles, nuvens e quadros animados, como `tools/interface.py` junta.
const PIXELS: usize = 512 * tex::ALTO * 4; const FOLHA: usize = 512 * 256 * 4; const TUDO: usize = PIXELS + 2 * FOLHA + 8192 + anima::QUADROS * 1024 + FOLHA;
/// Texturas do pacote do jogador, se houver um que sirva; senão, as nossas.
struct Desenhos { atlas: Vec<u32>, folha: Vec<u32>, peles: Vec<u32>, nuvens: Vec<u8>, fitas: Vec<u32>, coisas: Vec<u32>, de: &'static str }
fn desenhos() -> Desenhos {
    let mut v: Vec<u8> = alloc::vec![0; TUDO + 20]; let n = unsafe { arq_le(c"GAME:\\ultra360_texturas.bin".as_ptr(), v.as_mut_ptr(), v.len() as u32) };
    let p = |b: &[u8]| b.chunks_exact(4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]])).collect::<Vec<u32>>(); let c = p(&v[..16]);
    let serve = n as usize == TUDO + 16 && v.starts_with(b"UTX5") && c[1] == tex::TOTAL.into() && c[2] == tex::ASSINATURA && c[3] == salvo::crc(&[&v[16..TUDO + 16]]);
    let d = if serve { &v[16..TUDO + 16] } else { ATLAS }; Desenhos { atlas: p(&d[..PIXELS]), folha: p(&d[PIXELS..PIXELS + FOLHA]), peles: p(&d[PIXELS + FOLHA..PIXELS + 2 * FOLHA]), nuvens: d[PIXELS + 2 * FOLHA..][..8192].to_vec(), fitas: p(&d[PIXELS + 2 * FOLHA + 8192..TUDO - FOLHA]), coisas: p(&d[TUDO - FOLHA..TUDO]), de: if serve { "do pacote" } else if n < 0 { "proprias" } else { "proprias (o pacote nao serve nesta versao)" } }
}
/// Folha dos menus e telas de abertura do pacote do jogador. Sem ele, o menu usa a interface comum e não há abertura.
struct Menus { folha: [f32; 2], telas: Vec<[f32; 4]> }
fn menus() -> Option<Menus> {
    const CAB: usize = 8 + 37 * 4; let nome = b"GAME:\\ultra360_menus.bin\0"; let (mut v, mut n) = (Vec::new(), 0); loop { let k = parte(nome, n, &mut v, 1 << 20); if k <= 0 || n > 32 << 20 { break; } n += k as usize; } if n == 0 { return None; }
    let i = |k: usize| u32::from_be_bytes([v[8 + k * 4], v[9 + k * 4], v[10 + k * 4], v[11 + k * 4]]) as usize; if n < CAB || !v.starts_with(b"U3N1") || u32::from_be_bytes([v[4], v[5], v[6], v[7]]) != salvo::crc(&[&v[8..]]) { registra("AVISO ultra360_menus.bin nao serve"); return None; }
    let (l, a, il, ia, q) = (i(0), i(1), i(2), i(3), i(4)); if [l as f32, a as f32] != menu::FOLHA_MENU || q > 8 || il > 2048 || ia > 2048 || n != CAB + (l * a + il * ia) * 4 { registra("AVISO ultra360_menus.bin e de outra versao"); return None; }
    let p: Vec<u32> = v[CAB..].chunks_exact(4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]])).collect(); if !gpu::textura(menu::T_MENU, l as u32, a as u32, 1, &p[..l * a]) || !gpu::textura(menu::T_INTRO, il as u32, ia as u32, 1, &p[l * a..]) { registra("AVISO sem memoria para os menus"); return None; }
    registra(&format!("menus do pacote, {q} telas de abertura")); Some(Menus { folha: [il as f32, ia as f32], telas: (0..q).map(|t| core::array::from_fn(|k| i(5 + t * 4 + k) as f32)).collect() })
}
/// Mobs do pacote do jogador. Sem ele ficam as oito criaturas de sempre.
fn mobs_do_pacote() {
    let nome = b"GAME:\\ultra360_mobs.bin\0"; let (mut v, mut n) = (Vec::new(), 0); loop { let k = parte(nome, n, &mut v, 1 << 20); if k <= 0 || n > 24 << 20 { break; } n += k as usize; } if n == 0 { registra("sem ultra360_mobs.bin: so as oito criaturas basicas"); return; }
    let Some((mut m, ini, l, a)) = crate::mobs::abre(&v) else { registra("AVISO ultra360_mobs.bin nao serve"); return }; let p: Vec<u32> = v[ini..].chunks_exact(4).take((l * a) as usize).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]])).collect(); drop(v);
    if p.len() != (l * a) as usize || !gpu::textura(menu::T_MOBS, l, a, 1, &p) { registra("AVISO sem memoria para os mobs"); return; } registra(&format!("mobs do pacote: {}", m.esp.len())); crate::ia::ajusta(&mut m); crate::mobs::guarda(m);
}
const FNAF: &[u8] = b"GAME:\\ultra360_fnaf.bin\0"; const FNAF_SONS: &[u8] = b"GAME:\\ultra360_fnaf_sons.bin\0";
fn inteiro(nome: &[u8], max: usize) -> Vec<u8> { let (mut v, mut n) = (Vec::new(), 0); loop { let k = parte(nome, n, &mut v, 1 << 20); if k <= 0 || n > max { return v; } n += k as usize; } }
/// Lê o FNaF Universe quando ele é ligado. Fica na memória até o jogo fechar; desligar só o esconde.
fn fnaf_do_pacote(c: &mut Cenario, audio: Option<&mut Audio>) -> bool {
    if crate::mobs::mobs().is_none() { registra("AVISO o FNaF precisa do ultra360_mobs.bin"); return false; } let t = unsafe { plat_ms() }; let v = inteiro(FNAF, 24 << 20); let Some((m, ini, l, a)) = crate::fnaf::abre(&v) else { registra("AVISO ultra360_fnaf.bin nao serve"); return false }; let p: Vec<u32> = v[ini..].chunks_exact(4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]])).collect(); drop(v);
    if !gpu::textura(crate::fnaf::T_FNAF, l, a, 1, &p[..(l * a) as usize]) { registra("AVISO sem memoria para o FNaF"); return false; }
    let [el, ea] = crate::vigia::FOLHA; if let Some(e) = p.get((l * a) as usize..).filter(|e| e.len() >= (el * ea) as usize) { crate::vigia::TEM_ESTATICA.store(gpu::textura(crate::vigia::T_ESTATICA, el, ea, 1, e), core::sync::atomic::Ordering::Relaxed); } drop(p);
    for (n, f) in m.figuras.iter().enumerate() { let t = crate::fnaf::celula(n as u16); c.figura(t, f); let (px, _) = cena::niveis(f.clone(), 16, 5); let (mut i, mut l) = (0, 16u32); for k in 0..5 { gpu::textura_parte(gui::T_BLOCOS, k, u32::from(t % 32) * l, u32::from(t / 32) * l, l, &px[i..]); i += (l * l) as usize; l /= 2; } }
    let sons = audio.is_some_and(|a| a.mesa.junta(inteiro(FNAF_SONS, SONS_MAX))); registra(&format!("FNaF Universe: {} criaturas, {} blocos, {} itens, sons {}, {} ms", m.esp.len(), m.moveis.len(), m.itens.len(), if sons { "sim" } else { "nao" }, unsafe { plat_ms() }.wrapping_sub(t))); crate::fnaf::guarda(m); true
}
const PELE: &CStr = c"GAME:\\ultra360_skin.bin";
/// As pastas do Xbox para a busca de skins.
struct Armazens;
/// O disco dá o nome em bytes, um por letra: vão e voltam sem mudar, acentos inclusive.
fn com_zero(p: &str) -> Vec<u8> { let mut v: Vec<u8> = p.chars().filter(|c| *c != '\0').map(|c| u8::try_from(u32::from(c)).unwrap_or(b'?')).collect(); v.push(0); v }
impl Pastas for Armazens {
    fn erro(&self) -> u32 { unsafe { pasta_erro() } }
    fn abre(&mut self, p: &str) -> bool { unsafe { pasta_abre(com_zero(p).as_ptr().cast()) == 0 } }
    fn prox(&mut self) -> Option<(String, bool, u32)> { let (mut n, mut t) = ([0u8; 256], 0); let r = unsafe { pasta_prox(n.as_mut_ptr(), &mut t) }; if r == 0 { unsafe { pasta_fecha() } return None; } let f = n.iter().position(|b| *b == 0).unwrap_or(255); Some((n[..f].iter().map(|b| char::from(*b)).collect(), r == 2, t)) }
    fn le(&mut self, p: &str, de: usize, max: usize) -> Option<Vec<u8>> { let mut v = alloc::vec![0; max]; let n = unsafe { arq_parte(com_zero(p).as_ptr().cast(), de as u32, v.as_mut_ptr(), max as u32) }; v.truncate(usize::try_from(n).ok()?); Some(v) }
}
fn prepara() -> Result<(Cenario, Letras, Fitas, Vec<u32>), &'static str> {
    if gpu::inicia() != 0 { return Err("a GPU nao iniciou"); }
    let letras = gui::textura_letras(core::array::from_fn(|i| { let (l, a) = gui::LETRA[i]; unsafe { core::slice::from_raw_parts(video_fonte(i as u32), (l * a) as usize * 191) } }));
    if !gpu::textura(gui::T_LETRAS, 512, 512, 1, &letras) { return Err("sem memoria para as letras"); }
    let d = desenhos(); registra(&format!("texturas {}", d.de)); { // chuva, neve e símbolos dos efeitos saem das células do atlas para texturas próprias, que se repetem
        let fio = |i: usize| { let c = usize::from(tex::EXTRA_0) + i / 256; d.atlas[(c / 32 * 16 + i % 256 / 16) * 512 + c % 32 * 16 + i % 16] }; for (t, de) in [(crate::clima::T_CHUVA, 0), (crate::clima::T_NEVE, 64 * 256)] { let v: Vec<u32> = (0..64 * 256).map(|i| fio(de + i)).collect(); let _ = gpu::textura(t, 64, 256, 1, &v); }
        let mut v = alloc::vec![0u32; 256 * 128]; let mut i = 2 * 64 * 256; for n in 0..33 { for k in 0..18 * 18 { v[(n / 14 * 18 + k / 18) * 256 + n % 14 * 18 + k % 18] = fio(i); i += 1; } } for k in 0..24 * 24 { v[(72 + k / 24) * 256 + k % 24] = fio(i); i += 1; } let _ = gpu::textura(crate::clima::T_EFEITOS, 256, 128, 1, &v);
    }
    if !gpu::textura(crate::coisas::T_COISAS, 512, 256, 1, &d.coisas) { return Err("sem memoria para os botes"); }
    let mascara = Mascara::nova(&d.atlas); crate::brilho::guarda(&d.atlas); let cores = crate::longe::Cores::nova(&d.atlas); let (t, n) = cena::niveis(d.atlas, 512, 5); let mut peles = d.peles; peles.resize(512 * corpo::FOLHA as usize, 0);
    if !gpu::textura(gui::T_BLOCOS, 512, tex::ALTO as u32, n, &t) || !gpu::textura(gui::T_GUI, 512, 256, 1, &d.folha) || !gpu::textura(menu::T_BICHOS, 512, corpo::FOLHA as u32, 1, &peles) { return Err("sem memoria para as texturas"); }
    let n = crate::nomes::abre(&inteiro(b"GAME:\\ultra360_nomes.txt\0", 1 << 20)); if n.is_empty() { registra("sem ultra360_nomes.txt: nomes do jogo"); } else { registra(&format!("nomes do pacote: {}", n.len())); crate::nomes::guarda(n); }
    mobs_do_pacote(); let mut cen = Cenario::novo(d.nuvens, mascara).ok_or("sem memoria para o mundo")?; cen.longe_cores(cores); Ok((cen, Letras::nova(&d.folha), Fitas::nova(&d.fitas), peles))
}
/// Sons do pacote do jogador. A música é lida aos poucos, um pedaço por quadro, para não travar a imagem.
struct Audio { mesa: Mesa, maestro: Maestro, musicas: u32, lendo: Option<(u32, Vec<u8>)>, tick: u32, r: u32 }
const PEDACO: usize = 64 << 10; const SONS_MAX: usize = 16 << 20;
fn musica_nome(n: u32) -> Vec<u8> { format!("GAME:\\ultra360_musica_{n:02}.bin\0").into_bytes() }
fn parte(nome: &[u8], de: usize, v: &mut Vec<u8>, max: usize) -> i32 { v.resize(de + max, 0); let n = unsafe { arq_parte(nome.as_ptr().cast(), de as u32, v[de..].as_mut_ptr(), max as u32) }; v.truncate(de + n.max(0) as usize); n }
impl Audio {
    fn abre() -> Option<Self> {
        let (mut v, mut n) = (Vec::new(), 0); loop { let k = parte(b"GAME:\\ultra360_sons.bin\0", n, &mut v, 1 << 20); if k <= 0 || n > SONS_MAX { break; } n += k as usize; } if n == 0 { registra("sem ultra360_sons.bin: jogo mudo"); return None; } let Some(mesa) = Mesa::abre(v) else { registra("AVISO ultra360_sons.bin nao serve"); return None; };
        let mut m = Vec::new(); let musicas = (0..99).take_while(|i| parte(&musica_nome(*i), 0, &mut m, 16) == 16).count() as u32; let e = unsafe { audio_abre() }; registra(&format!("som: {} gravacoes, {musicas} musicas, saida {e}", mesa.sons())); (e == 0).then_some(Self { mesa, maestro: Maestro::default(), musicas, lendo: None, tick: 0, r: unsafe { plat_us() } | 1 })
    }
    fn quadro(&mut self, s: &mut Sessao) {
        self.mesa.volume = f32::from(s.volumes[0]) / 100.0; self.mesa.volume_musica = f32::from(s.volumes[1]) / 100.0; let (o, y) = if s.no_mundo { (s.jogo.jogador.olho(1.0), s.jogo.jogador.yaw) } else { ([0.0; 3], 0.0) };
        for p in core::mem::take(&mut s.jogo.sons) { if s.no_mundo || p.pos.is_none() { self.mesa.toca(&p, o, y); } }
        let t = (s.ms / 50) as u32; for _ in 0..t.wrapping_sub(self.tick).min(20) { self.r ^= self.r << 13; self.r ^= self.r >> 17; self.r ^= self.r << 5; let tipo = if !s.no_mundo { 0 } else if s.jogo.criativo { 2 } else { 1 }; let (para, qual) = self.maestro.tick(tipo, self.mesa.tocando() || self.lendo.is_some(), self.musicas, self.r); if para { self.mesa.musica(None); self.lendo = None; } if let Some(n) = qual { self.lendo = Some((n, Vec::new())); } } self.tick = t;
        if let Some((n, mut v)) = self.lendo.take() { let de = v.len(); let k = parte(&musica_nome(n), de, &mut v, PEDACO); if k as usize == PEDACO { self.lendo = Some((n, v)); } else if k >= 0 && self.mesa.musica(Some(v)) { registra(&format!("musica {n}")); } else { registra(&format!("AVISO musica {n} nao abriu")); } }
        unsafe { audio_ritmo() } self.enche();
    }
    fn enche(&mut self) { while let Some(q) = core::ptr::NonNull::new(unsafe { audio_vago() }) { let q = unsafe { core::slice::from_raw_parts_mut(q.as_ptr(), 512) }; let (e, d) = q.split_at_mut(256); self.mesa.mistura(e, d); unsafe { audio_manda() } } }
}
const VAGAS: [&CStr; 2] = [c"GAME:\\ultra360_a.sav", c"GAME:\\ultra360_b.sav"];
const MUNDOS: [[&CStr; 2]; 3] = [[c"GAME:\\ultra360_mundo_a.sav", c"GAME:\\ultra360_mundo_b.sav"], [c"GAME:\\ultra360_mundo2_a.sav", c"GAME:\\ultra360_mundo2_b.sav"], [c"GAME:\\ultra360_mundo3_a.sav", c"GAME:\\ultra360_mundo3_b.sav"]];
struct Arquivos([&'static CStr; 2]);
impl Disco for Arquivos {
    fn le(&mut self, vaga: usize) -> Option<Vec<u8>> {
        let mut v = alloc::vec![0; salvo::MAX];
        let n = unsafe { arq_le(self.0[vaga].as_ptr(), v.as_mut_ptr(), salvo::MAX as u32) };
        v.truncate(usize::try_from(n).ok()?);
        Some(v)
    }
    fn grava(&mut self, vaga: usize, d: &[u8]) -> bool { unsafe { arq_grava(self.0[vaga].as_ptr(), d.as_ptr(), d.len() as u32) == 0 } }
}
/// Uma região de um mundo, também em duas vagas.
struct ArqRegiao(usize, (i32, i32));
impl ArqRegiao { fn nome(&self, vaga: usize) -> Vec<u8> { format!("GAME:\\ultra360_m{}_{}_{}_{}.sav\0", self.0 + 1, self.1.0, self.1.1, ["a", "b"][vaga]).into_bytes() } }
impl Disco for ArqRegiao {
    fn le(&mut self, vaga: usize) -> Option<Vec<u8>> { let nome = self.nome(vaga); for max in [256 << 10, salvo::MAX_REGIAO] { let mut v = alloc::vec![0; max]; let n = usize::try_from(unsafe { arq_le(nome.as_ptr().cast(), v.as_mut_ptr(), max as u32) }).ok()?; if n < max || max == salvo::MAX_REGIAO { v.truncate(n); return Some(v); } } None }
    fn grava(&mut self, vaga: usize, d: &[u8]) -> bool { unsafe { arq_grava(self.nome(vaga).as_ptr().cast(), d.as_ptr(), d.len() as u32) == 0 } }
    fn max(&self) -> usize { salvo::MAX_REGIAO }
}
fn sem_gpu() -> ! { registra("FATAL a GPU parou de responder"); unsafe { video_sem_gpu(); plat_fatal(c"A GPU parou de responder".as_ptr()) } }
fn testes() -> Vec<Teste> {
    let texto = |p: *const c_char| String::from_utf8_lossy(unsafe { CStr::from_ptr(p) }.to_bytes()).into_owned();
    (0..).map_while(|i| { let (mut n, mut d) = (c"".as_ptr(), c"".as_ptr()); let e = unsafe { teste_pega(i, &mut n, &mut d) }; (e >= 0).then(|| Teste { estado: e as u32, nome: texto(n), detalhe: texto(d) }) }).collect()
}

/// Laço principal. Volta quando o jogador pede para sair.
#[unsafe(no_mangle)]
extern "C" fn jogo_laco() {
    let (mut disco, mut g) = (Arquivos(VAGAS), Gui::default());
    let (mut arquivo, texto) = Salvo::abre(&mut disco);
    let (mut ms, mut medida_em) = (0i64, 0);
    let mut s = Sessao::nova(ms, texto.as_deref());
    registra(&format!("abertura {}, dados salvos {}", s.aberturas, if texto.is_some() { "lidos" } else { "novos" }));
    let mut salvos = MUNDOS.map(|m| Salvo::abre(&mut Arquivos(m)));
    for (i, m) in salvos.iter_mut().enumerate() { s.mundos[i] = m.1.take().as_deref().and_then(Resumo::le); }
    let mut regioes = salvo::Regioes::new(); let mut teclado = 0u8; let mut insiste = false; registra(&format!("mundos salvos: {}", s.mundos.iter().flatten().count())); let mut mundo = 0;
    let mut mundo_em = ms;
    let mut pode = arquivo.grava(&mut disco, &s.texto_salvo());
    let mut imagem = unsafe { plat_imagem(-1) }.clamp(0, 4) as u8; s.video.imagem = imagem;
    if !pode { s.recado("Esta pasta não aceita gravação: mundos e ajustes não serão guardados."); }
    registra(if pode { "gravacao conferida" } else { "AVISO pasta nao aceita gravacao" });
    let (mut lista, mut brutos, mut motores, mut us) = (testes(), [None; 4], [[0u16; 2]; 4], 0);
    let (mut cenario, letras, mut fitas, peles) = match prepara() { Ok(m) => m, Err(e) => { registra(&format!("FATAL {e}")); unsafe { plat_fatal(c"A GPU nao iniciou o 3D".as_ptr()) } } };
    let arte = menus(); if let Some(m) = &arte { s.arte = true; s.intro = (m.telas.len() as u8, ms); }
    { let mut v = alloc::vec![0; skins::TAM_GRAVADA + 1]; let n = unsafe { arq_le(PELE.as_ptr(), v.as_mut_ptr(), v.len() as u32) }; let salva = skins::Skin::le(&v[..n.max(0) as usize]); registra(&match &salva { Some(k) => format!("skin salva: {}", k.nome), None => "skin do pacote de texturas".into() }); s.skins.comeca(&peles, salva); drop(peles); }
    let mut audio = Audio::abre();
    let mut dono = None; let (mut longe_quer, mut longe_em) = (false, None); let mut sem_sol = false;
    { let mut v = Vec::new(); let ok = parte(FNAF, 0, &mut v, 16) == 16; s.pacotes[..2].fill(ok); } let mut fnaf = None; // ainda não tentou ler
    let oficina = abre_oficina();
    registra("cena pronta");
    let mut passeio = crate::passeio::Passeio::default(); let (mut completo, mut carga_em, mut vibrou, mut pausas) = (false, ms, 0u32, 0u32);
    let mut antes = unsafe { plat_ms() }; // o tempo de carregar não conta como jogo
    loop {
        if ERRO.1.load(Ordering::Acquire) == 2 { unsafe { plat_fatal(ERRO.0.get().cast()) } }
        let agora = unsafe { plat_ms() };
        // o jogo não recupera mais de dez ticks: uma pausa maior não conta como tempo, mas fica no registro
        let passou = agora.wrapping_sub(antes); if passou > 500 { pausas += 1; if pausas <= 40 { registra(&format!("pausa de {passou} ms no quadro {}", s.quadros)); } }
        ms += i64::from(passou.min(500));
        antes = agora;
        let ini = unsafe { plat_us() };
        let mut etapa = [ini; 6];
        for (i, b) in brutos.iter_mut().enumerate() {
            // procurar um controle desligado é lento no console: um por vez, a cada 15 quadros
            if b.is_none() && s.quadros > 0 && s.quadros as usize % 60 != i * 15 { continue; }
            let mut e = Bruto::default();
            *b = (unsafe { pad_le(i as u32, &mut e) } == 0).then_some(e);
        }
        // com o teclado do Xbox aberto, o jogo não ouve o controle; ao fechar, espera soltar os botões
        if teclado > 0 { if teclado == 1 && brutos.iter().flatten().all(|b| b.botoes == 0) { teclado = 0; } for b in brutos.iter_mut().flatten() { *b = Bruto::default(); } }
        if teclado == 2 { let mut v = [0u16; 260]; match unsafe { teclado_olha(v.as_mut_ptr(), 260) } { -1 => {} n => { teclado = 1; registra(if n == 1 { "teclado: texto recebido" } else { "teclado: cancelado" }); if n == 1 { let f = v.iter().position(|c| *c == 0).unwrap_or(259); s.digitou(&v[..f]); } } } }
        let r = s.quadro(ms, &brutos, us);
        if core::mem::take(&mut s.quer_teclado) { let mut v: Vec<u16> = match &s.escreve { Some(e) => e.t.encode_utf16().collect(), None => format!("{}", s.novo.2).encode_utf16().collect() }; v.push(0); let e = unsafe { teclado_abre(s.dono.unwrap_or(0) as u32, v.as_ptr(), i32::from(s.escreve.is_some())) }; if e == 0 { teclado = 2; registra("teclado aberto"); } else { registra(&format!("AVISO o teclado nao abriu: {e}")); s.recado("O teclado do Xbox não abriu. Use os botões da tela."); } }
        for (i, m) in s.motores.into_iter().enumerate() {
            let Some(m) = m else { motores[i] = [0; 2]; continue };
            if m != motores[i] { motores[i] = m; unsafe { pad_vibra(i as u32, m[0].into(), m[1].into()) } vibrou += 1; if vibrou <= 8 { registra(&format!("vibra {} {} {}", i + 1, m[0], m[1])); } }
        }
        if s.dono != dono { dono = s.dono; if let Some(i) = dono { let mut n = [0u8; 16]; unsafe { perfil_nome(i as u32, n.as_mut_ptr()) } s.perfil = String::from_utf8_lossy(&n).trim_end_matches('\0').into(); registra(if s.perfil.is_empty() { "sem perfil do Xbox" } else { "perfil do Xbox lido" }); } }
        for e in core::mem::take(&mut s.eventos) { registra(&e); }
        // a busca de skins só anda nos menus, no máximo 4 ms por quadro
        if s.skins.procurando().is_some() && !s.no_mundo { let t = unsafe { plat_us() }; while s.skins.procurando().is_some() && unsafe { plat_us() }.wrapping_sub(t) < 4000 { if let Some(m) = s.skins.passo(&mut Armazens) { registra(&m); } } }
        if core::mem::take(&mut s.skins.muda) { let v = s.skins.ativa.grava(); registra(if unsafe { arq_grava(PELE.as_ptr(), v.as_ptr(), v.len() as u32) } == 0 { "skin guardada" } else { "AVISO a skin nao foi guardada" }); }
        let aberta = (s.pagina == Pagina::Skins).then_some(s.selecao); for (c, px) in s.skins.envios(aberta) { gpu::textura_parte(menu::T_BICHOS, 0, (c % 8 * 64) as u32, (corpo::SKINS + c / 8 * 64) as u32, 64, px); }
        if let Some(a) = &mut audio { a.quadro(&mut s); } else { s.jogo.sons.clear(); }
        { let quer = s.mods & 1 != 0 && s.pacotes[0]; if quer && fnaf.is_none() { let ok = fnaf_do_pacote(&mut cenario, audio.as_mut()); fnaf = Some(ok); if !ok { s.pacotes[..2].fill(false); } antes = unsafe { plat_ms() }; } crate::fnaf::liga(quer && fnaf == Some(true)); }
        if r.salvar { pode = arquivo.grava(&mut disco, &s.texto_salvo()); registra(if pode { "salvo" } else { "AVISO nao salvou" }); }
        let mut fica = false;
        if s.no_mundo && (r.sair || r.pedido == Some(Pedido::Volta) || r.salvar && ms - mundo_em > 1000 || ms - mundo_em > 60_000) { mundo_em = ms; let n = s.jogo.mundo.sujas.len(); if salvo::grava_mundo(&mut salvos[mundo].0, &mut regioes, &mut s.jogo, &mut Arquivos(MUNDOS[mundo]), |r| ArqRegiao(mundo, r)) { insiste = false; registra(&format!("mundo salvo, {n} regioes")); } else { registra("AVISO o mundo nao foi salvo"); if r.pedido == Some(Pedido::Volta) { fica = !insiste; insiste = true; } s.recado(if fica { "O mundo não foi salvo! Saia de novo para sair sem salvar." } else { "O mundo não foi salvo! Veja se há espaço no HD. Tento de novo em 1 minuto." }); } }
        if let Some(p) = r.pedido {
            match p {
                Pedido::Abre(i) => { let (a, v, j, ruins) = salvo::abre_mundo(&mut Arquivos(MUNDOS[i]), |r| ArqRegiao(i, r)); salvos[i].0 = a; regioes = v; mundo = i; match j { Some(j) => { s.entra(j); registra(&format!("mundo {} aberto, {} regioes, {} com defeito", i + 1, regioes.len(), ruins.len())); if !ruins.is_empty() { s.recado("Parte das construções não pôde ser lida do HD."); } } None => { registra("AVISO o mundo nao abriu"); s.mundos[i] = None; } } }
                Pedido::Cria { vaga, semente, criativo, dificuldade, trapacas } => { mundo = vaga; regioes.clear(); let mut j = menu::cria(semente, criativo, dificuldade); j.trapacas = trapacas; j.marca = unsafe { plat_us() } ^ (s.aberturas << 24) | 1; s.entra(j); registra(&format!("mundo {} criado, semente {semente}", vaga + 1)); }
                // as duas vagas recebem um texto que não é mundo nenhum
                Pedido::Apaga(i) => { for _ in 0..2 { salvos[i].0.grava(&mut Arquivos(MUNDOS[i]), "apagado"); } registra(&format!("mundo {} apagado", i + 1)); }
                // sem conseguir gravar, a primeira saída é recusada
                Pedido::Volta => if !fica { insiste = false; s.recado = None; s.sai_do_mundo() },
            }
            if !matches!(p, Pedido::Apaga(_)) { cenario.limpa(); if let Some(of) = &oficina { of.troca(); } completo = false; mundo_em = ms; carga_em = ms; }
        }
        if r.sair { unsafe { audio_fecha() } registra(&format!("saida: {} quadros, {} ticks, {ms} ms", s.quadros, s.ticks)); return; }
        if s.video.imagem != imagem { imagem = s.video.imagem; let ok = unsafe { plat_imagem(imagem.into()) } != 0; s.recado(if ok { "O modo de imagem vale na próxima vez que o jogo abrir." } else { "Não deu para guardar o modo de imagem." }); }
        if r.testar { unsafe { testes_roda() } lista = testes(); }
        // até 8 ms por quadro para gerar, iluminar e montar o mundo; no começo, o quadro inteiro
        if s.no_mundo { if s.jogo.raio != s.video.distancia { let r = s.video.distancia; s.jogo.raio(r); } s.jogo.poupa = s.video.particulas; }
        if completo && s.no_mundo && option_env!("ULTRA_PASSEIO").is_some() && let Some(l) = passeio.quadro(&mut s.jogo) { registra(&l); }
        etapa[1] = unsafe { plat_us() }; let limite = if completo { [4_000, 8_000, 12_000][usize::from(s.video.trabalho.min(2))] } else { 30_000 }; let ini_mundo = unsafe { plat_us() }; let mut tem = || unsafe { plat_us() }.wrapping_sub(ini_mundo) < limite;
        if s.jogo.oficina.is_none() { s.jogo.oficina = oficina.clone(); }
        let mut falta = true; if oficina.is_some() { falta = s.jogo.carrega_fora(&mut tem); } else { while tem() { falta = s.jogo.carrega(); if !falta { break; } } }
        let prontas = cenario.atualiza(&mut s.jogo, &mut tem); cenario.reserva.vira_quadro();
        { let quer = s.mods & menu::MOD_LUZ != 0; if quer != s.video.shaders { s.video.shaders = quer; registra(if quer { "shaders ligados" } else { "shaders desligados" }); } if quer && cenario.sem_sol() && !sem_sol { sem_sol = true; registra("AVISO sem memoria para os shaders"); s.recado("Não há memória livre para os shaders."); } }
        { let quer = s.no_mundo && s.mods & menu::MOD_LONGE != 0; if quer != longe_quer { longe_quer = quer; let ok = cenario.liga_longe(quer); registra(if ok { "terreno distante ligado" } else if quer { "AVISO sem memoria para o terreno distante" } else { "terreno distante desligado" }); s.video.ver_longe = ok; longe_em = Some(ms); }
          if s.video.ver_longe && (!falta || oficina.is_some() && completo) && let Some(l) = &mut cenario.longe && l.passo(&s.jogo, &s.video, &mut tem) && let Some(t) = longe_em.take() { registra(&format!("terreno distante pronto em {} ms: {} pecas, {} KiB", ms - t, l.feitas, l.reserva.usado / 1024)); } }
        let entra = !falta && prontas || s.no_mundo && s.jogo.entorno_pronto(5); s.carregando = s.no_mundo && !entra && !completo;
        if !completo && entra { completo = true; registra(&format!("{} pronto em {} ms: {} malhas, {} KiB na GPU", if s.no_mundo { "mundo" } else { "titulo" }, ms - carga_em, cenario.refeitas, cenario.reserva.usado / 1024)); }
        if s.video.animar { fitas.tick(if s.no_mundo { s.jogo.tempo_total } else { (s.ms / 50) as u32 }, |k, x, y, l, d| gpu::textura_parte(gui::T_BLOCOS, k, x, y, l, d)); }
        if let Some(a) = &mut audio { a.enche(); }
        { let m = unsafe { &*MEMORIA.0.get() }; s.memoria = [cenario.reserva.usado, cenario.reserva.total, cenario.longe.as_ref().map_or(0, |l| l.reserva.usado), cenario.longe.as_ref().map_or(0, |l| l.reserva.total), m.reservado as u32]; }
        etapa[2] = unsafe { plat_us() };
        g.limpa();
        telas::desenha(&s, &lista, if pode { "Salvando nesta pasta" } else { "Pasta não aceita gravação" }, &gpu::medida(), &mut g);
        let cena = !matches!(s.pagina, Pagina::Controle | Pagina::Testes); let pose = Pose { pele: menu::pele(&s), armadura: s.jogo.posse.armadura, tempo: s.ms as f32 / 50.0, ..Default::default() };
        crate::brilho::agora(s.ms as u32);
        if cena {
            let mut t = Tela { g: &mut g, l: &letras };
            if s.claridade < 100 { t.cheio(0.0, 0.0, hud::L + 1.0, hud::A, u32::from(100 - s.claridade) * 255 / 100 << 24); }
            if let Some(m) = arte.as_ref().filter(|m| s.intro.0 > 0 && !m.telas.is_empty()) { let q = s.ms - s.intro.1; let k = (q.min(sessao::INTRO - q) as f32 / sessao::ESMAECE as f32).clamp(0.0, 1.0); menu::intro(&mut t, m.telas[m.telas.len() - usize::from(s.intro.0).min(m.telas.len())], m.folha, k); }
            else if !completo { hud::carregando(&mut t, if s.no_mundo { "Construindo o terreno" } else { "Carregando" }); } else if s.pagina != Pagina::Mover { menu::desenha(&mut t, &s); } else if s.jogo.vida.morto { hud::morto(&mut t, &s.jogo); } else if s.jogo.vigia.is_some() { crate::vigia::desenha(&mut t, &s.jogo, s.ms); } else { hud::jogo(&mut t, &s.jogo, s.hotbar, s.ticks, hud::nome_quanto(s.ms - s.trocou)); hud::janela(&mut t, &s.jogo, s.vaga, &pose); hud::titulo(&mut t, &s.jogo); }
            if completo && s.no_mundo && s.intro.0 == 0 && s.pagina == Pagina::Mover && s.jogo.posse.janela.is_none() { hud::chat(&mut t, &s.jogo, s.escreve.as_ref(), s.ms); }
            if let Some((m, em)) = &s.recado { if s.ms - em < 9000 { menu::recado(&mut t, m); } }
            if let Some((i, em)) = s.aviso { let q = (s.ms - em) as f32; menu::aviso(&mut t, &s.jogo, i, (q / 400.0).min((5000.0 - q) / 400.0).clamp(0.0, 1.0)); }
        }
        if s.no_mundo && s.jogo.nome != s.perfil { s.jogo.nome = s.perfil.clone(); }
        if s.pausado { telas::sem_controle(&mut g); }
        etapa[3] = unsafe { plat_us() }; let Some(mut q) = Quadro::abre(if cena { cenario::fundo(&s.jogo, if s.no_mundo { s.visao } else { 0 }, &s.video) } else { 0xFF10_1418 }) else { sem_gpu() };
        if cena { let p = if s.no_mundo && s.pagina != Pagina::Mover { 1.0 } else { s.parcial() }; cenario.desenha(&mut q, &s.jogo, p, s.no_mundo.then_some(s.hotbar), if s.no_mundo { f32::from(s.video.campo) * s.jogo.campo(p) } else { 70.0 }, s.visao, pose.pele, &s.video); }
        etapa[4] = unsafe { plat_us() }; q.gui(&g); etapa[5] = unsafe { plat_us() };
        for i in 0..5 { s.fases[i] = (s.fases[i] * 15 + etapa[i + 1].wrapping_sub(etapa[i])) / 16; } if let Some(o) = &oficina { s.fases[5] = (s.fases[5] * 15 + o.gasto.swap(0, Ordering::Relaxed)) / 16; }
        us = etapa[5].wrapping_sub(ini);
        if ms / 10_000 != medida_em {
            medida_em = ms / 10_000;
            let m = unsafe { &*MEMORIA.0.get() };
            registra(&format!("medida: {} quadros, {} ticks, {ms} ms, media {} us, pior {} us, {} desenhos, {} vertices, memoria {} KiB, malhas {} de {} KiB, escuras {:?}, som {} mudos, etapas {:?} us, {} atras de morros, sombra feita {} vezes", s.quadros, s.ticks, s.medida.media_us, s.medida.pior_us, gpu::medida().desenhos, gpu::medida().vertices, m.reservado / 1024, cenario.reserva.usado / 1024, cenario.reserva.total / 1024, cenario.espera(), unsafe { audio_conta(1) }, s.fases, cenario.escondidas, cenario.sombras_feitas()));
        }
        if !q.fecha() { sem_gpu() }
    }
}
