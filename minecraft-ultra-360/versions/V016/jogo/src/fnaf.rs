//! FNaF Universe (Forge 1.12.2), convertido por `tools/pacote_fnaf.py` em `ultra360_fnaf.bin`: criaturas, blocos, itens e abas do mod.
//! O mod começa desligado. Desligado, nada dele aparece nem pensa, mas o que está salvo num mundo continua salvo.
use crate::{bichos::Tipo, blocos::{Bloco, Ferramenta, Forma, NENHUMA, Registro, Som}, mat4::{Mat4, UM, aplica}, mobs::{self, Especie, Le}, tex};
use alloc::{boxed::Box, string::String, vec::Vec};
use core::sync::atomic::{AtomicBool, Ordering};
/// Primeiro número de bloco, os dos dois itens e o da primeira criatura.
pub const BLOCOS: u16 = 900; pub const ITENS: u16 = 498; pub const CRIATURAS: u8 = mobs::NOMES.len() as u8;
/// Folha de desenhos do mod na GPU.
pub const T_FNAF: i32 = 8;
pub const SO_DE_NOITE: u32 = 1; pub const PASSEIA_DE_DIA: u32 = 2; pub const SUSTO: u32 = 4; pub const SOME_NO_PACIFICO: u32 = 8; pub const ANIMATRONICO: u32 = 16;
/// `sons`: fala, dor, morte e passo; `chance`: a fala sai uma vez em tantas.
pub struct Criatura { pub nome: String, pub cores: [u32; 2], pub marcas: u32, pub chance: u32, sons: [u32; 4] }
/// Um lado de uma caixa: quatro cantos em 1/16 e o lugar na folha, em pontos.
pub struct Face { pub p: [[f32; 3]; 4], pub uv: [[f32; 2]; 4] }
pub struct Movel { pub nome: String, dureza: f32, ferramenta: u32, nivel: u32, som: u32, luz: u32, pub aba: u8, pub senta: bool, figura: u16, pub faces: Vec<Face>, pub gira: [Mat4; 4], /// Por direção (sul, oeste, norte, leste): caixa de mirar e as de bater, em 1/16, já giradas; podem passar da célula
    pub caixas: [(Medida, Vec<Medida>); 4] }
pub type Medida = [[i16; 3]; 2];
pub struct Receita { pub sai: (u16, u8), pub l: usize, pub a: usize, pub c: Vec<u16> }
pub struct Fnaf { pub cod: Vec<u32>, pub folha: [f32; 2], pub esp: Vec<Especie>, pub criaturas: Vec<Criatura>, pub sons: Vec<String>, pub moveis: Vec<Movel>, pub itens: Vec<(String, u16)>, pub receitas: Vec<Receita>, pub abas: [String; 4], /// 16 por 16, ARGB: blocos, itens e, no fim, os ovos
    pub figuras: Vec<Vec<u32>> }
fn texto(r: &mut Le) -> String { let n = r.n(256); let v: Vec<u8> = (0..n.div_ceil(4)).flat_map(|_| r.i().to_be_bytes()).take(n).collect(); String::from_utf8(v).unwrap_or_default() }
fn movel(r: &mut Le) -> Movel {
    let (nome, [dureza, _]) = (texto(r), r.fs()); let v: [u32; 7] = r.is(); let modelo = r.i() != 0; let k = |v: [f32; 6]| -> Medida { let v = v.map(|v| libm::roundf(v).clamp(-128.0, 255.0) as i16); [[v[0], v[1], v[2]], [v[3], v[4], v[5]]] };
    let caixas = core::array::from_fn(|_| (k(r.fs()), r.lista(256, |r| k(r.fs())))); let (mut faces, mut gira) = (Vec::new(), [UM; 4]);
    if modelo { faces = mobs::faces(&r.ossos()); for g in &mut gira { let v: [f32; 12] = r.fs(); for i in 0..3 { for j in 0..4 { g[i][j] = v[i * 4 + j]; } } } }
    Movel { nome, dureza, ferramenta: v[0], nivel: v[1], som: v[2], luz: v[3].min(15), aba: v[4].min(3) as u8, senta: v[5] != 0, figura: v[6] as u16, faces, gira, caixas }
}
/// Lê o pacote. Devolve o mod e onde começam os pontos da folha (ARGB), com largura e altura dela.
pub fn abre(d: &[u8]) -> Option<(Fnaf, usize, u32, u32)> {
    let (cod, dados, ini, l, a) = mobs::cabeca(d, b"U3F1", (crate::vigia::FOLHA[0] * crate::vigia::FOLHA[1] * 4) as usize)?; let mut r = Le::novo(&dados); let r = &mut r; let cabem = usize::from(u8::MAX - CRIATURAS);
    let esp: Vec<Especie> = r.lista(cabem, Le::especie); let n = esp.len(); let criaturas: Vec<Criatura> = (0..n).map(|_| Criatura { nome: texto(r), cores: r.is(), marcas: r.i(), chance: r.i(), sons: r.is() }).collect(); let sons = r.lista(256, texto); let moveis = r.lista(60, movel);
    let itens = r.lista(2, |r| (texto(r), r.i() as u16)); let receitas = r.lista(64, |r| { let v: [u32; 4] = r.is(); let (l, a) = (v[2] as usize, v[3] as usize); r.ok &= (1..=3).contains(&l) && (1..=3).contains(&a) && v[0] < 2; Receita { sai: (ITENS + v[0].min(1) as u16, v[1].min(64) as u8), l, a, c: (0..l.min(3) * a.min(3)).map(|_| r.i() as u16).collect() } });
    let abas = core::array::from_fn(|_| texto(r)); let figuras: Vec<Vec<u32>> = r.lista(512, |r| (0..256).map(|_| r.i()).collect()); let nf = figuras.len();
    let certo = r.ok && r.i == dados.len() && itens.len() == 2 && nf >= n && usize::from(tex::TOTAL) + nf <= tex::ALTO * 2 && criaturas.iter().all(|c| c.sons.iter().all(|s| *s == !0 || (*s as usize) < sons.len())) && moveis.iter().all(|m| usize::from(m.figura) < nf) && itens.iter().all(|i| usize::from(i.1) < nf);
    certo.then_some((Fnaf { cod, folha: [l as f32, a as f32], esp, criaturas, sons, moveis, itens, receitas, abas, figuras }, ini, l, a))
}
static LIGADO: AtomicBool = AtomicBool::new(false);
#[cfg(not(test))]
static MOD: core::sync::atomic::AtomicPtr<Fnaf> = core::sync::atomic::AtomicPtr::new(core::ptr::null_mut());
/// O mod, se está carregado e ligado.
#[cfg(not(test))]
pub fn fnaf() -> Option<&'static Fnaf> { if LIGADO.load(Ordering::Relaxed) { carregado() } else { None } }
#[cfg(not(test))]
pub fn carregado() -> Option<&'static Fnaf> { unsafe { MOD.load(Ordering::Acquire).as_ref() } }
/// Guarda o pacote até o fim do programa; só vale a primeira vez.
#[cfg(not(test))]
pub fn guarda(m: Fnaf) { let _ = MOD.compare_exchange(core::ptr::null_mut(), Box::into_raw(Box::new(m)), Ordering::AcqRel, Ordering::Acquire); }
pub fn liga(sim: bool) { LIGADO.store(sim, Ordering::Relaxed); }
// cada teste tem o seu
#[cfg(test)]
std::thread_local! { static MOD: core::cell::Cell<Option<&'static Fnaf>> = const { core::cell::Cell::new(None) }; }
#[cfg(test)]
pub fn fnaf() -> Option<&'static Fnaf> { MOD.get() }
#[cfg(test)]
pub fn guarda(m: Fnaf) { MOD.set(Some(Box::leak(Box::new(m)))); }
/// A criatura do mod por trás deste tipo.
pub fn criatura(t: Tipo) -> Option<&'static Criatura> { fnaf()?.criaturas.get(usize::from(t.0.checked_sub(CRIATURAS)?)) }
pub fn movel_de(e: u16) -> Option<&'static Movel> { fnaf()?.moveis.get(usize::from((e >> 4).checked_sub(BLOCOS)?)) }
/// Célula do atlas de uma figura do mod.
pub fn celula(n: u16) -> u16 { tex::TOTAL + n }
/// Nome da gravação de um som do mod: `fnaf_00`, `fnaf_01`... Vazio quando a criatura não tem.
pub fn som(t: Tipo, fim: &str) -> String { let n = match fim { "" => 0, "_dor" => 1, "_morre" => 2, "_passo" => 3, _ => return String::new() }; criatura(t).map(|c| c.sons[n]).filter(|s| *s != !0).map_or(String::new(), |s| alloc::format!("fnaf_{s:02}")) }
pub fn som_chamado(n: &str) -> String { fnaf().and_then(|f| f.sons.iter().position(|s| s == n)).map_or(String::new(), |s| alloc::format!("fnaf_{s:02}")) }
/// Põe os blocos do mod no registro.
pub fn poe(r: &mut Registro) {
    let Some(f) = fnaf() else { return }; for (n, m) in f.moveis.iter().enumerate() {
        let cubo = m.faces.is_empty(); let t = celula(m.figura); let Some(b) = r.blocos.get_mut(usize::from(BLOCOS) + n) else { return };
        *b = Bloco { nome: m.nome.clone(), forma: if cubo { Forma::Cubo } else { Forma::Outra }, tex: [t; 6], dureza: m.dureza, ferramenta: [Ferramenta::Nenhuma, Ferramenta::Picareta, Ferramenta::Machado, Ferramenta::Pa][m.ferramenta.min(3) as usize], nivel: m.nivel as u8, luz: m.luz as u8, opaco: if cubo { 15 } else { 0 }, som: [Som::Pedra, Som::Madeira, Som::Terra, Som::Grama, Som::Metal, Som::Vidro, Som::La, Som::Areia, Som::Neve, Som::Metal][m.som.min(9) as usize], icone: if cubo { NENHUMA } else { t }, ..Bloco::vazio() };
    }
}
/// Caixa do bloco: a de mirar ou a de bater.
pub fn caixas(e: u16) -> Option<&'static (Medida, Vec<Medida>)> { Some(&movel_de(e)?.caixas[usize::from(e & 3)]) }
/// O bloco passa da própria célula, para os lados ou mais de 8 pontos para cima.
pub fn largo(e: u16) -> bool { caixas(e).is_some_and(|c| c.1.iter().chain([&c.0]).any(|c| c[0].iter().any(|v| *v < 0) || c[1][0] > 16 || c[1][1] > 24 || c[1][2] > 16)) }
/// Lugares da criativa: aba do mod de 0 a 3 e o item.
pub fn catalogo() -> Vec<(u8, u16, u16)> { let Some(f) = fnaf() else { return Vec::new() }; let mut v: Vec<(u8, u16, u16)> = f.moveis.iter().enumerate().map(|(n, m)| (m.aba, BLOCOS + n as u16, 0)).collect(); v.extend((0..2).map(|i| (0, ITENS + i, 0))); v.extend((0..f.esp.len()).map(|n| (0, 383, u16::from(CRIATURAS) + n as u16))); v }
/// Sombra de uma face virada para onde for, como a luz difusa do Java: cima 1, lados 0,8 e 0,6, baixo 0,5.
fn sombra(p: &[[f32; 3]; 4]) -> f32 { let d = |a: usize, b: usize| -> [f32; 3] { core::array::from_fn(|i| p[b][i] - p[a][i]) }; let (u, v) = (d(0, 1), d(0, 3)); let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]; let q = n.iter().map(|v| v * v).sum::<f32>().max(1e-9); (n[0] * n[0] * 0.6 + n[2] * n[2] * 0.8 + n[1] * n[1] * if n[1] > 0.0 { 1.0 } else { 0.5 }) / q }
impl Movel {
    /// As faces na direção `d`, com a sombra de cada uma.
    pub fn viradas(&self, d: usize) -> impl Iterator<Item = ([[f32; 3]; 4], &[[f32; 2]; 4], f32)> { let g = self.gira[d & 3]; self.faces.iter().map(move |f| { let p = f.p.map(|p| { let r = aplica(&g, p); [r[0], r[1], r[2]] }); (p, &f.uv, sombra(&p)) }) }
}
#[cfg(test)]
pub fn de_teste() -> Fnaf {
    let base = mobs::de_teste(|n, e| if matches!(n, "sheep" | "cow" | "pig") { let f = e.fases[0].as_mut().unwrap(); f.larg = 0.8; f.alt = 2.8; f.vida = 100.0; f.vel = 0.23; f.ataque = 50.0; f.alcance = 70.0; f.familia = 2; f.firme = 1.0; f.metas = alloc::vec![mobs::Meta { prio: 2, tipo: 10, v: 1.0, d: 70.0, sim: 1, ..Default::default() }, mobs::Meta { prio: 2, tipo: 8, v: 1.7, ..Default::default() }]; e.fases[1] = None; e.fases[2] = None; e.fases[3] = None; });
    let mut v = base.esp.into_iter(); let (urso, mut raposa, mut parado) = (v.next().unwrap(), v.next().unwrap(), v.next().unwrap()); { let f = raposa.fases[0].as_mut().unwrap(); f.larg = 0.6; f.alt = 0.9; f.ataque = 0.0; } { let f = parado.fases[0].as_mut().unwrap(); f.familia = 1 << 20; f.metas.clear(); }
    let c = |nome: &str, marcas, chance| Criatura { nome: nome.into(), cores: [0xFF_0000, 0xFF], marcas, chance, sons: [0, 1, 2, 3] }; let m = |nome: &str, senta, cubo, bate: Vec<Medida>| Movel { nome: nome.into(), dureza: 1.0, ferramenta: 1, nivel: 0, som: 1, luz: 11, aba: 1, senta, figura: 0, faces: if cubo { Vec::new() } else { alloc::vec![Face { p: [[0.0, 24.0, 0.0], [0.0, 0.0, 0.0], [16.0, 0.0, 0.0], [16.0, 24.0, 0.0]], uv: [[0.0; 2]; 4] }] }, gira: [UM; 4], caixas: core::array::from_fn(|_| ([[0; 3], [16, 24, 16]], bate.clone())) };
    Fnaf { cod: Vec::new(), folha: [64.0; 2], esp: alloc::vec![urso, raposa, parado], criaturas: alloc::vec![c("Urso", 25, 1), c("Raposa", 29, 0), c("Parado", 0, 0)], sons: ["fala", "dor", "morte", "passo", "mob.tormented.scream"].map(String::from).into(), moveis: alloc::vec![m("Cadeira", true, false, alloc::vec![[[0; 3], [16, 24, 16]]]), m("Fio", false, false, Vec::new()), m("Parede", false, true, Vec::new()), { let mut l = m("Mesa", false, false, alloc::vec![[[-13, 0, 2], [32, 32, 15]]]); for c in &mut l.caixas { c.0 = c.1[0]; } l }], itens: alloc::vec![("Tablet".into(), 1), ("Resto".into(), 2)], receitas: alloc::vec![Receita { sai: (ITENS, 1), l: 2, a: 1, c: alloc::vec![265, 331] }], abas: ["A", "B", "C", "D"].map(String::from), figuras: alloc::vec![alloc::vec![!0; 256]; 6] }
}
#[cfg(test)]
mod testes {
    use super::*; use crate::{bichos::novo, blocos::id, itens::p as pilha, jogo::testes::{p, passa, plano}, mundo::BlockPos};
    fn mundo() -> crate::jogo::Jogo { mobs::guarda(mobs::de_teste(|_, _| {})); guarda(de_teste()); let mut g = plano(); g.nascem = false; g.jogador.pos = [0.5, 4.0, 0.5]; g }
    const URSO: Tipo = Tipo(CRIATURAS); const RAPOSA: Tipo = Tipo(CRIATURAS + 1);
    /// `FNAF=ultra360_fnaf.bin`: medida de cada móvel em 1/16, por direção.
    #[test]
    #[ignore]
    fn mede() { let d = std::fs::read(std::env::var("FNAF").unwrap()).unwrap(); let (m, ..) = abre(&d).unwrap(); for (n, k) in m.moveis.iter().enumerate() { for g in [0, 1] { let (mut a, mut b) = ([99.0f32; 3], [-99.0f32; 3]); for (p, ..) in k.viradas(g) { for q in p { for i in 0..3 { a[i] = a[i].min(q[i]); b[i] = b[i].max(q[i]); } } } std::println!("{n:2} {:28} d{g} malha {:?} {:?} mira {:?} bate {:?}", k.nome, a.map(|v| v.round() as i32), b.map(|v| v.round() as i32), k.caixas[g].0, k.caixas[g].1.len()); } } }
    #[test]
    fn pacote_estragado_e_recusado() { for d in [&b""[..], b"U3F1", b"U3B1\0\0\0\0", &[0; 64]] { assert!(abre(d).is_none()); } let mut d = b"U3F1".to_vec(); let corpo = [0u8; 20]; d.extend(crate::salvo::crc(&[&corpo]).to_be_bytes()); d.extend(corpo); assert!(abre(&d).is_none()); }
    #[test]
    fn de_dia_parado_e_de_noite_mata() {
        let mut g = mundo(); g.tempo = 6000; g.bichos.push(novo(URSO, [8.5, 4.0, 0.5], 0.0)); passa(&mut g, 60); assert!((g.bichos[0].pos[0] - 8.5).abs() < 0.01 && !g.vida.morto, "de dia não se mexe");
        g.tempo = 18000; let mut n = 0; while !g.vida.morto && n < 400 { passa(&mut g, 1); n += 1; } assert!(g.vida.morto, "de noite alcança e o golpe tira 50"); assert!(g.sons.is_empty() || g.sons.iter().all(|s| !s.nome.is_empty()));
    }
    #[test]
    fn raposa_agarra_sem_ferir_e_solta_de_dia() {
        let mut g = mundo(); g.tempo = 18000; g.bichos.push(novo(RAPOSA, [2.5, 4.0, 0.5], 0.0)); passa(&mut g, 3); assert!(g.bichos[0].pos[1] > 5.3 && g.sons.iter().any(|s| s.nome == "fnaf_04"), "{:?}", g.bichos[0].pos); passa(&mut g, 40); assert!(g.bichos[0].pos[1] > 5.3 && g.vida.vida == 20.0); g.tempo = 6000; passa(&mut g, 30); assert!(g.bichos[0].pos[1] < 4.1, "de dia cai no chão");
    }
    #[test]
    fn pacifico_some_mas_o_enfeite_fica() { let mut g = mundo(); g.bichos.push(novo(URSO, [8.5, 4.0, 0.5], 0.0)); g.bichos.push(novo(Tipo(CRIATURAS + 2), [9.5, 4.0, 3.5], 0.0)); g.dificuldade = 0; passa(&mut g, 2); assert_eq!(g.bichos.len(), 1); assert_eq!(g.bichos[0].tipo.nome(), "Parado"); }
    #[test]
    fn cadeira_senta_e_agachar_levanta() {
        let mut g = mundo(); passa(&mut g, 2); let q = p(2, 4, 0); assert!(g.coloca(p(2, 3, 0), 1, [2.5, 4.0, 0.5], BLOCOS << 4)); assert_eq!(id(g.mundo.bloco(q)), BLOCOS); assert_eq!(g.mundo.bloco(q) & 15, 2, "vira para quem pôs"); g.senta_em(q); passa(&mut g, 5); assert!((g.jogador.pos[1] - 4.15).abs() < 0.01 && (g.jogador.pos[0] - 2.5).abs() < 0.01, "{:?} {}", g.jogador.pos, g.ia.montado); g.jogador.agachado = true; passa(&mut g, 3); assert!(g.jogador.pos[0] > 3.0, "{:?}", g.jogador.pos);
        g.senta_em(q); passa(&mut g, 2); g.mundo.poe(q, 0); passa(&mut g, 2); assert!(g.jogador.pos[0] > 3.0, "sem cadeira ninguém fica sentado");
    }
    #[test]
    fn movel_largo_bate_e_mira_fora_da_celula() {
        let mut g = mundo(); let q = p(4, 4, 4); let mesa = (BLOCOS + 3) << 4; assert!(largo(mesa)); assert!(g.mundo.poe(q, mesa)); let bate = |g: &crate::jogo::Jogo, a: [f64; 3]| { let mut v = Vec::new(); g.mundo.solidos(a, a.map(|v| v + 0.1), &mut v); !v.is_empty() };
        assert!(bate(&g, [3.4, 4.5, 4.5]) && bate(&g, [5.9, 5.8, 4.5]) && !bate(&g, [3.0, 4.5, 4.5]) && !bate(&g, [4.5, 4.5, 5.0]));
        let m = g.mundo.mira([3.5, 4.5, 1.5], [0.0, 0.0, 1.0], 5.0).unwrap(); assert_eq!((m.0, m.1), (q, 2)); assert!((m.2[2] - 4.125).abs() < 1e-9); g.mundo.poe(p(3, 4, 3), 1 << 4); assert_eq!(g.mundo.mira([3.5, 4.5, 1.5], [0.0, 0.0, 1.0], 5.0).unwrap().0, p(3, 4, 3), "a pedra está na frente");
        assert!(g.coloca(q, 3, [5.5, 4.5, 4.9375], 1 << 4)); assert_eq!(id(g.mundo.bloco(p(5, 4, 4))), 1, "vai para onde o olhar tocou"); g.mundo.poe(q, 0); assert!(!bate(&g, [3.4, 4.5, 4.5]));
    }
    #[test]
    fn blocos_itens_abas_e_receita() {
        let g = mundo(); let r = &g.mundo.reg; assert!(r.solido(BLOCOS << 4) && !r.solido((BLOCOS + 1) << 4) && r.tapa((BLOCOS + 2) << 4) && !r.tapa(BLOCOS << 4)); assert_eq!(r.de(BLOCOS << 4).luz, 11);
        let i = &g.posse.itens; assert_eq!(i.nome(pilha(ITENS, 0, 1), r), "Tablet"); assert_eq!(i.nome(pilha(383, 85, 1), r), "Ovo de Urso"); assert_eq!(i.textura(pilha(383, 86, 1)), celula(4)); assert_eq!(i.monta(&[pilha(265, 0, 1), pilha(331, 0, 1), pilha(0, 0, 0), pilha(0, 0, 0)], 2).id, ITENS);
        let mut c = crate::criativo::Catalogo::default(); c.monta(i, r); assert_eq!(crate::criativo::abas(), 16); c.vai(12); assert_eq!(c.itens().len(), 5, "dois itens e três ovos"); c.vai(13); assert_eq!(c.itens().len(), 4); c.vai(16); assert_eq!(c.aba, 0); assert!(!c.itens().iter().any(|q| q.id >= BLOCOS), "não repete em construção");
    }
    #[test]
    fn salva_com_o_mod_e_guarda_sem_ele() {
        let mut g = mundo(); g.bichos.push(novo(URSO, [8.5, 4.0, 0.5], 0.0)); g.mundo.poe(p(2, 4, 0), BLOCOS << 4 | 1); let t = g.texto_salvo(); let com = crate::jogo::Jogo::abre(&t).unwrap(); assert!(com.bichos.iter().any(|b| b.tipo == URSO));
        std::thread::spawn(move || { mobs::guarda(mobs::de_teste(|_, _| {})); let sem = crate::jogo::Jogo::abre(&t).unwrap(); assert!(sem.bichos.is_empty()); let t2 = sem.texto_salvo(); assert!(t2.lines().any(|l| l.starts_with("bicho 85 ")), "o animatrônico continua no salvo"); assert!(t.lines().filter(|l| l.starts_with("c ")).all(|l| t2.contains(l)), "os blocos também"); }).join().unwrap();
    }
    #[test]
    fn so_o_baixo_passa_no_duto() { let mut g = mundo(); for x in 3..7 { for z in -8..=8 { for y in 4..8 { if !(z == 0 && y == 4) { g.mundo.poe(BlockPos { x, y, z }, 1 << 4); } } } } let q = |b| crate::bichos::caminho_de(&g.mundo, p(0, 4, 0), p(9, 4, 0), 200, b); assert_eq!(q(true).last(), Some(&p(9, 4, 0))); assert_eq!(q(true).len(), 9); assert_ne!(q(false).len(), 9); }
}
