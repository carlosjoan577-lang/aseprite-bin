//! Skins do jogador: lê PNG, BMP e pacotes PCK, confere se servem num corpo e procura arquivos nos armazenamentos, um pouco por quadro.
use crate::{corpo, salvo::crc};
use alloc::{boxed::Box, collections::VecDeque, format, string::{String, ToString}, vec, vec::Vec};
pub const LADO: usize = 64; const PONTOS: usize = LADO * LADO;
pub type Desenho = Box<[u32]>;
/// Skin pronta: 64x64, ARGB, no formato atual do Java.
#[derive(Clone, Debug, PartialEq)]
pub struct Skin { pub nome: String, pub px: Desenho, /// Braços de 3 pontos
    pub fino: bool, pub soma: u32 }

// --- descompressão (RFC 1950 e 1951) ---
struct Bits<'a> { d: &'a [u8], i: usize, b: u32, n: u32 }
impl Bits<'_> {
    fn pega(&mut self, n: u32) -> Option<u32> { while self.n < n { self.b |= u32::from(*self.d.get(self.i)?) << self.n; self.i += 1; self.n += 8; } let v = self.b & ((1 << n) - 1); self.b >>= n; self.n -= n; Some(v) }
}
struct Codigo { quantos: [u16; 16], simbolos: Vec<u16> }
impl Codigo {
    fn novo(t: &[u8]) -> Self { let mut q = [0u16; 16]; for l in t { q[*l as usize] += 1; } q[0] = 0; let mut ini = [0u16; 16]; for i in 1..16 { ini[i] = ini[i - 1] + q[i - 1]; } let mut s = vec![0u16; t.len()]; for (i, l) in t.iter().enumerate() { if *l > 0 { s[ini[*l as usize] as usize] = i as u16; ini[*l as usize] += 1; } } Self { quantos: q, simbolos: s } }
    fn le(&self, b: &mut Bits) -> Option<u16> { let (mut c, mut p, mut i) = (0i32, 0i32, 0i32); for q in &self.quantos[1..] { c |= b.pega(1)? as i32; let q = i32::from(*q); if c - q < p { return self.simbolos.get((i + c - p) as usize).copied(); } i += q; p = (p + q) << 1; c <<= 1; } None }
}
/// Dados de um fluxo zlib com exatamente `tam` bytes, ou nada.
pub fn abre_zlib(d: &[u8], tam: usize) -> Option<Vec<u8>> {
    const BASE: [u16; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258]; const EXTRA: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
    const LONGE: [u16; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
    const ORDEM: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
    if d.len() < 2 || d[0] & 15 != 8 || d[1] & 32 != 0 { return None; } let mut b = Bits { d, i: 2, b: 0, n: 0 }; let mut s: Vec<u8> = Vec::with_capacity(tam);
    loop {
        let fim = b.pega(1)?;
        let (l, a) = match b.pega(2)? {
            0 => { b.b = 0; b.n = 0; let n = usize::from(u16::from_le_bytes([*d.get(b.i)?, *d.get(b.i + 1)?])); s.extend_from_slice(d.get(b.i + 4..b.i + 4 + n)?); b.i += 4 + n; if s.len() > tam { return None; } if fim == 1 { break; } continue; }
            1 => { let t: Vec<u8> = (0..288).map(|i| match i { 0..=143 => 8, 144..=255 => 9, 256..=279 => 7, _ => 8 }).collect(); (Codigo::novo(&t), Codigo::novo(&[5; 30])) }
            2 => { let (nl, na, nc) = (b.pega(5)? as usize + 257, b.pega(5)? as usize + 1, b.pega(4)? as usize + 4); let mut c = [0u8; 19]; for o in &ORDEM[..nc] { c[*o] = b.pega(3)? as u8; } let c = Codigo::novo(&c); let mut t: Vec<u8> = Vec::new();
                while t.len() < nl + na { let (v, n) = match c.le(&mut b)? { v @ 0..=15 => (v as u8, 1), 16 => (*t.last()?, 3 + b.pega(2)?), 17 => (0, 3 + b.pega(3)?), _ => (0, 11 + b.pega(7)?) }; for _ in 0..n { t.push(v); } } if t.len() != nl + na { return None; } (Codigo::novo(&t[..nl]), Codigo::novo(&t[nl..])) }
            _ => return None,
        };
        loop { match l.le(&mut b)? {
            v @ 0..=255 => { if s.len() == tam { return None; } s.push(v as u8); } 256 => break,
            v => { let v = usize::from(v) - 257; let n = usize::from(*BASE.get(v)?) + b.pega(EXTRA[v].into())? as usize; let k = usize::from(a.le(&mut b)?); let q = usize::from(*LONGE.get(k)?) + b.pega((k as u32 / 2).saturating_sub(1))? as usize; if q > s.len() || s.len() + n > tam { return None; } for _ in 0..n { s.push(s[s.len() - q]); } }
        } }
        if fim == 1 { break; }
    }
    (s.len() == tam).then_some(s)
}
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
fn n32(d: &[u8], i: usize) -> Option<u32> { d.get(i..i + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]])) }
fn l32(d: &[u8], i: usize) -> Option<u32> { n32(d, i).map(u32::swap_bytes) }
fn medida_serve(l: usize, a: usize) -> bool { matches!(l, 64 | 128 | 256 | 512) && (a == l || a * 2 == l) }
/// Largura, altura e pontos ARGB. Só medidas de skin.
fn png(d: &[u8]) -> Option<(usize, usize, Vec<u32>)> {
    if !d.starts_with(PNG) || d.get(12..16)? != b"IHDR" { return None; } let (l, a) = (n32(d, 16)? as usize, n32(d, 20)? as usize); let (bits, tipo) = (usize::from(*d.get(24)?), *d.get(25)?); if !medida_serve(l, a) || *d.get(28)? > 1 { return None; }
    let canais = match (tipo, bits) { (0 | 3, 1 | 2 | 4 | 8) | (0, 16) => 1, (2, 8 | 16) => 3, (4, 8 | 16) => 2, (6, 8 | 16) => 4, _ => return None };
    let (mut i, mut z, mut cores, mut some) = (8, Vec::new(), &d[..0], &d[..0]);
    loop { let n = n32(d, i)? as usize; let t = d.get(i + 4..i + 8)?; let c = d.get(i + 8..(i + 8).checked_add(n)?)?; match t { b"IDAT" => z.extend_from_slice(c), b"PLTE" => cores = c, b"tRNS" => some = c, b"IEND" => break, _ => {} } i += n + 12; }
    // entrelaçado (Adam7) são sete imagens menores, uma depois da outra
    const PASSOS: [[usize; 4]; 7] = [[0, 0, 8, 8], [4, 0, 8, 8], [0, 4, 4, 8], [2, 0, 4, 4], [0, 2, 2, 4], [1, 0, 2, 2], [0, 1, 1, 2]];
    let partes: &[[usize; 4]] = if d[28] == 1 { &PASSOS } else { &[[0, 0, 1, 1]] }; let medida = |p: &[usize; 4]| ((l - p[0]).div_ceil(p[2]), (a - p[1]).div_ceil(p[3])); let da_linha = |l: usize| (canais * bits * l).div_ceil(8);
    let mut v = abre_zlib(&z, partes.iter().map(|p| { let (l, a) = medida(p); (da_linha(l) + 1) * a }).sum())?; let passo = (canais * bits).div_ceil(8); let mut s = vec![0u32; l * a]; let mut resto = &mut v[..];
    for q in partes {
        let (lp, ap) = medida(q); let linha = da_linha(lp); let (v, depois) = core::mem::take(&mut resto).split_at_mut((linha + 1) * ap); resto = depois;
        for y in 0..ap { let o = y * (linha + 1); let f = v[o]; for x in 0..linha { let p = o + 1 + x; let e = if x >= passo { i32::from(v[p - passo]) } else { 0 }; let (c, q) = if y > 0 { (i32::from(v[p - linha - 1]), if x >= passo { i32::from(v[p - linha - 1 - passo]) } else { 0 }) } else { (0, 0) };
            let k = match f { 0 => 0, 1 => e, 2 => c, 3 => (e + c) / 2, 4 => { let t = e + c - q; let (de, dc, dq) = ((t - e).abs(), (t - c).abs(), (t - q).abs()); if de <= dc && de <= dq { e } else if dc <= dq { c } else { q } } _ => return None }; v[p] = v[p].wrapping_add(k as u8); } }
        for y in 0..ap { let r = &v[y * (linha + 1) + 1..][..linha]; for x in 0..lp {
            let c = |k: usize| u32::from(r[(x * canais + k) * bits / 8]); let cinza = |g: u32| g << 16 | g << 8 | g;
            s[(q[1] + y * q[3]) * l + q[0] + x * q[2]] = match tipo {
                2 => { let q = bits / 8; let some = some.len() == 6 && (0..canais * q).all(|k| r[x * canais * q + k] == some[if q == 2 { k } else { k * 2 + 1 }]); if some { 0 } else { 0xFF00_0000 | c(0) << 16 | c(1) << 8 | c(2) } }
                6 => c(3) << 24 | c(0) << 16 | c(1) << 8 | c(2), 4 => c(1) << 24 | cinza(c(0)),
                _ => { let v = if bits >= 8 { c(0) } else { u32::from(r[x * bits / 8]) >> (8 - bits - x * bits % 8) & ((1 << bits) - 1) }; if tipo == 3 { let p = v as usize; let q = cores.get(p * 3..p * 3 + 3)?; u32::from(*some.get(p).unwrap_or(&255)) << 24 | u32::from(q[0]) << 16 | u32::from(q[1]) << 8 | u32::from(q[2]) } else { let max = if bits >= 8 { 255 } else { (1 << bits) - 1 }; let fora = bits <= 8 && some.len() == 2 && u32::from(some[1]) == v; if fora { 0 } else { 0xFF00_0000 | cinza(v * 255 / max) } } }
            };
        } }
    }
    Some((l, a, s))
}
fn bmp(d: &[u8]) -> Option<(usize, usize, Vec<u32>)> {
    if !d.starts_with(b"BM") { return None; } let (de, l, a) = (l32(d, 10)? as usize, l32(d, 18)? as usize, l32(d, 22)? as i32); let (virada, a) = (a > 0, a.unsigned_abs() as usize); let bits = usize::from(*d.get(28)?); if !medida_serve(l, a) || !matches!((bits, l32(d, 30)?), (24, 0) | (32, 0 | 3)) { return None; }
    let linha = (l * bits / 8 + 3) & !3; let v = d.get(de..de + linha * a)?; let mut s: Vec<u32> = (0..a).flat_map(|y| { let o = if virada { a - 1 - y } else { y } * linha; (0..l).map(move |x| { let p = &v[o + x * bits / 8..]; let c = u32::from(p[2]) << 16 | u32::from(p[1]) << 8 | u32::from(p[0]); if bits == 32 { u32::from(p[3]) << 24 | c } else { 0xFF00_0000 | c } }) }).collect();
    // muitos programas gravam a transparência zerada em tudo
    if s.iter().all(|c| c >> 24 == 0) { for c in &mut s { *c |= 0xFF00_0000; } } Some((l, a, s))
}
/// Deixa no formato 64x64 do Java e confere se é mesmo uma skin. O caminho é o do Java: skins antigas ganham o braço e a perna esquerdos espelhados.
/// `livre`: veio da pasta de skins, então basta ter um rosto; fora dela a conferência evita ícones e blocos de outros jogos.
fn arruma(l: usize, a: usize, v: &[u32], livre: bool) -> Option<(Desenho, bool)> {
    let k = l / LADO; let velha = a * 2 == l; let mut s = vec![0u32; PONTOS]; for y in 0..a / k { for x in 0..LADO { s[y * LADO + x] = v[y * k * l + x * k]; } }
    let em = |s: &[u32], x: usize, y: usize| s[y * LADO + x]; let cheio = |s: &[u32], x: usize, y: usize, l: usize, a: usize| (y..y + a).all(|y| (x..x + l).all(|x| em(s, x, y) >> 24 > 127));
    // rosto, peito, braço e perna de frente têm de estar pintados; dos dois cantos que nenhum corpo usa, um pode ter assinatura; os dois pintados é outra coisa
    if livre && (8..16).all(|y| (8..16).all(|x| em(&s, x, y) >> 24 == 0)) { return None; }
    let pintado = |de: usize| { let vago = em(&s, de, 0); (0..64).any(|i| { let c = em(&s, de + i % 8, i / 8); c != vago && c >> 24 != 0 }) };
    if livre {} else if !cheio(&s, 8, 8, 8, 8) || !cheio(&s, 20, 20, 8, 12) || !cheio(&s, 44, 20, 3, 12) || !cheio(&s, 4, 20, 4, 12) || pintado(0) && pintado(24) { return None; }
    if !livre && (8..16).all(|x| (8..16).all(|y| em(&s, x, y) == em(&s, 8, 8))) && (20..28).all(|x| em(&s, x, 25) == em(&s, 8, 8)) { return None; }
    if velha {
        for (x, y, dx, dy, l, a) in [(4, 16, 16, 32, 4, 4), (8, 16, 16, 32, 4, 4), (0, 20, 24, 32, 4, 12), (4, 20, 16, 32, 4, 12), (8, 20, 8, 32, 4, 12), (12, 20, 16, 32, 4, 12), (44, 16, -8, 32, 4, 4), (48, 16, -8, 32, 4, 4), (40, 20, 0, 32, 4, 12), (44, 20, -8, 32, 4, 12), (48, 20, -16, 32, 4, 12), (52, 20, -8, 32, 4, 12)] {
            for j in 0..a { for i in 0..l { s[(y + dy + j) * LADO + (x as i32 + dx) as usize + l - 1 - i] = s[(y + j) * LADO + x + i]; } }
        }
        // chapéu sem nenhuma transparência é só fundo pintado
        if (0..32).all(|y| (32..64).all(|x| em(&s, x, y) >> 24 > 127)) { for y in 0..32 { for x in 32..64 { s[y * LADO + x] &= 0x00FF_FFFF; } } }
    }
    let fino = !velha && (20..32).all(|y| em(&s, 54, y) >> 24 == 0 && em(&s, 55, y) >> 24 == 0);
    for (x, y, l, a) in [(0, 0, 32, 16), (0, 16, 64, 16), (16, 48, 32, 16)] { for j in y..y + a { for i in x..x + l { s[j * LADO + i] |= 0xFF00_0000; } } }
    Some((s.into_boxed_slice(), fino))
}
impl Skin {
    fn nova(nome: &str, px: Desenho, fino: bool) -> Self { let b: Vec<u8> = px.iter().flat_map(|c| c.to_be_bytes()).collect(); let soma = crc(&[&b, &[u8::from(fino)]]); Self { nome: nome.into(), px, fino, soma } }
    pub fn de_arquivo(nome: &str, d: &[u8]) -> Option<Self> { Self::confere(nome, d, false) }
    fn confere(nome: &str, d: &[u8], livre: bool) -> Option<Self> { let (l, a, v) = png(d).or_else(|| bmp(d))?; let (px, fino) = arruma(l, a, &v, livre)?; Some(Self::nova(nome, px, fino)) }
    /// A pele 64x32 que já está na folha de peles.
    pub fn da_folha(folha: &[u32]) -> Self { let v: Vec<u32> = (0..32).flat_map(|y| (0..64).map(move |x| (corpo::TOPO as usize + y) * 512 + x)).map(|i| folha[i]).collect(); let (px, fino) = arruma(64, 32, &v, false).unwrap_or_else(|| (vec![0xFF80_8080; PONTOS].into(), false)); Self::nova("Steve", px, fino) }
    pub fn grava(&self) -> Vec<u8> { let mut c = vec![0u8; 40]; c[..4].copy_from_slice(&u32::from(self.fino).to_be_bytes()); let mut n = self.nome.len().min(36); while !self.nome.is_char_boundary(n) { n -= 1; } c[4..4 + n].copy_from_slice(&self.nome.as_bytes()[..n]); c.extend(self.px.iter().flat_map(|p| p.to_be_bytes())); let mut v = b"U3P1".to_vec(); v.extend(crc(&[&c]).to_be_bytes()); v.extend(c); v }
    pub fn le(d: &[u8]) -> Option<Self> { if d.len() != TAM_GRAVADA || !d.starts_with(b"U3P1") || n32(d, 4)? != crc(&[&d[8..]]) { return None; } let nome = String::from_utf8_lossy(&d[12..48]); Some(Self::nova(nome.trim_end_matches('\0'), d[48..].chunks_exact(4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]])).collect(), n32(d, 8)? != 0)) }
}
/// Por que um arquivo da pasta de skins não serviu, para mostrar na página.
fn motivo(d: &[u8]) -> String { if d.is_empty() { "não deu para ler".into() } else if d.starts_with(&[0xFF, 0xD8]) { "é JPG, salve como PNG".into() } else if d.starts_with(b"RIFF") { "é WEBP, salve como PNG".into() } else if d.starts_with(PNG) { match (n32(d, 16), n32(d, 20)) { (Some(l), Some(a)) if !medida_serve(l as usize, a as usize) => format!("tamanho {l}x{a}, precisa ser 64x64"), _ => "PNG estragado ou sem rosto".into() } } else { "não é PNG nem BMP de skin".into() } }
pub const TAM_GRAVADA: usize = 48 + PONTOS * 4;
/// Skins de um pacote PCK da edição de console. `None`: ainda falta ler; senão, o que saiu dele.
pub fn pck(d: &[u8], todo: bool) -> Option<Vec<Skin>> {
    let mut fora = Vec::new(); let grande = match n32(d, 0) { Some(1..=0xFFFF) => true, Some(_) => false, None => return todo.then_some(fora) }; let n = |i: usize| if grande { n32(d, i) } else { l32(d, i) }.map(|v| v as usize);
    let texto = |i: usize| -> Option<(String, usize)> { let l = n(i)?; if l > 512 { return None; } let b = d.get(i + 4..i + 4 + 2 * l)?; let u: Vec<u16> = b.chunks_exact(2).map(|b| if grande { u16::from_be_bytes([b[0], b[1]]) } else { u16::from_le_bytes([b[0], b[1]]) }).collect(); Some((String::from_utf16_lossy(&u), i + 8 + 2 * l)) };
    let tabela = || -> Option<_> {
        if n(0)? > 8 || n(4)? > 256 { return None; } let mut i = 8; let mut chaves = Vec::new(); for _ in 0..n(4)? { let (t, f) = texto(i + 4)?; chaves.push((n(i)?, t)); i = f; } if chaves.iter().any(|c| c.1 == "XMLVERSION") { i += 4; }
        let q = n(i)?; i += 4; if q > 8192 { return None; } let mut a = Vec::new(); for _ in 0..q { let (t, f) = texto(i + 8)?; a.push((n(i)?, t)); i = f; } Some((chaves, a, i))
    };
    let Some((chaves, arquivos, mut i)) = tabela() else { return (todo || d.len() >= 1 << 20).then_some(fora) };
    if !arquivos.iter().any(|a| a.1.to_ascii_lowercase().contains("dlcskin")) { return Some(fora); } if !todo { return None; }
    for (tam, caminho) in arquivos {
        let mut nome = caminho.rsplit(['/', '\\']).next().unwrap_or("").to_string(); let Some(q) = n(i) else { break }; i += 4; if q > 256 { break; } let mut ruim = false; for _ in 0..q { let (Some(c), Some((t, f))) = (n(i), texto(i + 4)) else { ruim = true; break }; if chaves.iter().any(|k| k.0 == c && k.1 == "DISPLAYNAME") && !t.is_empty() { nome = t; } i = f; } if ruim { break; }
        let Some(b) = i.checked_add(tam).and_then(|f| d.get(i..f)) else { break }; if caminho.to_ascii_lowercase().contains("dlcskin") && let Some(s) = Skin::de_arquivo(&nome, b) { fora.push(s); } i += tam;
    }
    Some(fora)
}

/// O que a busca precisa do console.
pub trait Pastas {
    fn abre(&mut self, p: &str) -> bool;
    /// Nome, se é pasta e o tamanho
    fn prox(&mut self) -> Option<(String, bool, u32)>;
    fn le(&mut self, p: &str, de: usize, max: usize) -> Option<Vec<u8>>;
    /// Resposta do sistema à última pasta: por que não abriu ou como a lista terminou.
    fn erro(&self) -> u32 { 0 }
}
/// Onde procurar: ao lado do jogo primeiro, depois HD, pendrives e memórias.
pub const RAIZES: [&str; 9] = ["GAME:\\", "\\Device\\Mass0\\", "\\Device\\Mass1\\", "\\Device\\Mass2\\", "\\Device\\Harddisk0\\Partition1\\", "\\Device\\Mu0\\", "\\Device\\Mu1\\", "\\Device\\BuiltInMuUsb\\Storage\\", "\\Device\\BuiltInMuSfc\\"];
/// Abertas pelo nome, sem depender de listar a pasta do jogo.
const DIRETAS: [&str; 4] = ["GAME:\\Skins", "GAME:\\Skins\\DLC", "GAME:\\Skin", "GAME:\\DLC"];
/// A pasta do jogo e qualquer pasta chamada skin ou skins: o que está lá foi posto para ser skin.
fn da_pessoa(p: &str) -> bool { let m = p.to_ascii_lowercase(); m.starts_with("game:") || m.split('\\').any(|n| matches!(n, "skin" | "skins")) }
const FUNDO: u8 = 6; const MAX_PASTAS: u32 = 6000; const MAX_SKINS: usize = 400; const MAX_IMAGEM: u32 = 300 << 10; const MAX_RECUSAS: usize = 40; const MAX_PCK: u32 = 12 << 20; const PEDACO: usize = 128 << 10;
#[derive(Default)]
struct Busca { fila: VecDeque<(String, u8)>, agora: Option<(String, u8)>, ler: VecDeque<(String, String, u32)>, pacote: Option<(String, u32, Vec<u8>)>, pastas: u32, achou: usize, itens: u32 }
/// Uma aba da página: as skins soltas e as de pacote.
pub struct Galeria { pub abas: [Vec<Skin>; 2], pub aba: usize, pub ativa: Skin, pub muda: bool, busca: Option<Busca>, pub procurou: bool, /// Arquivos da pasta de skins que não serviram e o motivo
    pub recusas: Vec<String>, casas: [u32; CASAS] }
pub const CASAS: usize = 32; pub const VISIVEIS: usize = 7;
impl Galeria {
    pub fn nova() -> Self { let s = Skin { nome: "Steve".into(), px: vec![0xFF80_8080; PONTOS].into(), fino: false, soma: 0 }; Self { abas: [vec![s.clone()], Vec::new()], aba: 0, ativa: s, muda: false, busca: None, procurou: false, recusas: Vec::new(), casas: [1; CASAS] } }
    /// A primeira da lista é a que já vem com as texturas; `salva` é a escolhida da outra vez.
    pub fn comeca(&mut self, folha: &[u32], salva: Option<Skin>) { let s = Skin::da_folha(folha); self.ativa = salva.unwrap_or_else(|| s.clone()); self.abas = [vec![s], Vec::new()]; }
    pub fn lista(&self) -> &[Skin] { &self.abas[self.aba] }
    pub fn procurando(&self) -> Option<u32> { self.busca.as_ref().map(|b| b.pastas) }
    pub fn procura(&mut self) { if self.busca.is_none() { self.procurou = true; self.recusas.clear(); self.busca = Some(Busca { fila: DIRETAS.iter().chain(&RAIZES).map(|r| ((*r).into(), 0)).collect(), ..Default::default() }); } }
    pub fn usa(&mut self, i: usize) -> bool { let Some(s) = self.lista().get(i) else { return false }; if s.soma == self.ativa.soma { return false; } self.ativa = s.clone(); self.muda = true; true }
    fn guarda(&mut self, s: Skin, dlc: bool) -> bool { if self.abas.iter().map(Vec::len).sum::<usize>() >= MAX_SKINS || self.abas.iter().flatten().any(|a| a.soma == s.soma) { return false; } self.abas[usize::from(dlc)].push(s); true }
    /// Um passo da busca; devolve o que registrar. Cada passo mexe no disco no máximo uma vez.
    pub fn passo(&mut self, d: &mut impl Pastas) -> Option<String> {
        let mut b = self.busca.take()?; let mut nota = None;
        if let Some((nome, tam, mut v)) = b.pacote.take() {
            let k = d.le(&nome, v.len(), PEDACO); let n = k.as_ref().map_or(0, Vec::len); v.extend(k.unwrap_or_default()); let todo = n == 0 || v.len() >= tam as usize;
            match pck(&v, todo) { None => b.pacote = Some((nome, tam, v)), Some(l) => { let q = l.into_iter().filter(|s| self.guarda(s.clone(), true)).count(); b.achou += q; if q > 0 { nota = Some(format!("pacote {nome}: {q} skins")); } } }
        } else if let Some((caminho, nome, tam)) = b.ler.pop_front() {
            if nome.to_ascii_lowercase().ends_with(".pck") { b.pacote = Some((caminho, tam, Vec::new())); }
            // o começo do PNG já diz a medida: a maioria das imagens de outros jogos para aqui
            else if let Some(v) = d.le(&caminho, 0, 4096).or_else(|| da_pessoa(&caminho).then(Vec::new)) && (da_pessoa(&caminho) || !v.starts_with(PNG) || medida_serve(n32(&v, 16).unwrap_or(0) as usize, n32(&v, 20).unwrap_or(0) as usize)) {
                let v = if tam as usize > v.len() { d.le(&caminho, 0, tam as usize).unwrap_or_default() } else { v };
                let livre = da_pessoa(&caminho); match Skin::confere(&nome, &v, livre) { Some(s) => if self.guarda(s, caminho.to_ascii_lowercase().contains("\\dlc")) { b.achou += 1; nota = Some(format!("skin {caminho}")); }, None if livre => { let m = format!("{nome}: {}", motivo(&v)); if self.recusas.len() < MAX_RECUSAS && !self.recusas.contains(&m) { nota = Some(format!("skin recusada {caminho}: {}", motivo(&v))); self.recusas.push(m); } } None => {} }
            }
        } else if let Some((p, f)) = b.agora.take() {
            match d.prox() {
                Some((n, pasta, tam)) => {
                    b.itens += 1; let nossa = da_pessoa(&p);
                    let m = n.to_ascii_lowercase(); let baixo = if p.ends_with('\\') { format!("{p}{n}") } else { format!("{p}\\{n}") };
                    if pasta { if f < FUNDO && !DIRETAS.iter().any(|d| d.eq_ignore_ascii_case(&baixo)) && !n.starts_with(['.', '$']) && !matches!(m.as_str(), "system volume information" | "cache" | "content") { b.fila.push_back((baixo, f + 1)); } }
                    else if (tam <= if nossa { 2 << 20 } else { MAX_IMAGEM } && (m.ends_with(".png") || m.ends_with(".bmp"))) || (tam <= MAX_PCK && m.ends_with(".pck")) { b.ler.push_back((baixo, n, tam)); }
                    b.agora = Some((p, f));
                }
                None => if da_pessoa(&p) || f == 0 { nota = Some(format!("pasta {p}: {} itens, fim {:08X}", b.itens, d.erro())); }
            }
        } else if let Some((p, f)) = b.fila.pop_front().filter(|_| b.pastas < MAX_PASTAS) { b.pastas += 1; if d.abre(&p) { b.itens = 0; b.agora = Some((p, f)); } else if f == 0 { nota = Some(format!("pasta {p} nao abriu: {:08X}", d.erro())); if p == RAIZES[0] { self.recusas.push(format!("Pasta do jogo não abriu: {:08X}", d.erro())); } } }
        else { return Some(format!("busca de skins: {} achadas em {} pastas", b.achou, b.pastas)); }
        self.busca = Some(b); nota
    }
    /// Lugar da skin `i` da aba na folha: a que está em uso fica na casa 0.
    pub fn casa(i: usize) -> usize { 1 + i % (CASAS - 1) }
    pub fn primeira(sel: usize, n: usize) -> usize { sel.saturating_sub(VISIVEIS / 2).min(n.saturating_sub(VISIVEIS)) }
    /// O que precisa subir para a folha agora: a em uso e, com a página aberta, as visíveis.
    pub fn envios(&mut self, aberta: Option<usize>) -> Vec<(usize, &[u32])> {
        let mut q = vec![(0, &self.ativa)]; if let Some(s) = aberta { let l = &self.abas[self.aba]; let p = Self::primeira(s, l.len()); q.extend(l.iter().enumerate().skip(p).take(VISIVEIS).map(|(i, s)| (Self::casa(i), s))); }
        q.into_iter().filter(|(c, s)| core::mem::replace(&mut self.casas[*c], s.soma) != s.soma).map(|(c, s)| (c, &s.px[..])).collect()
    }
}
/// Pele do corpo para uma casa da folha.
pub fn pele(casa: usize, fino: bool) -> u8 { corpo::SKIN | casa as u8 | if fino { corpo::FINO } else { 0 } }
#[cfg(test)]
mod testes {
    use super::*; use alloc::collections::BTreeMap;
    fn steve() -> Vec<u32> { let mut v = vec![0u32; PONTOS]; let mut p = |x: usize, y: usize, l: usize, a: usize| for j in y..y + a { for i in x..x + l { v[j * 64 + i] = 0xFF00_0000 | ((i * 4) << 16 | (j * 4) << 8 | 77) as u32; } }; p(8, 0, 16, 8); p(0, 8, 32, 8); p(4, 16, 8, 4); p(20, 16, 16, 4); p(44, 16, 8, 4); p(0, 20, 56, 12); p(20, 48, 8, 4); p(16, 52, 16, 12); p(36, 48, 8, 4); p(32, 52, 16, 12); v }
    fn pedaco(v: &mut Vec<u8>, t: &[u8], d: &[u8]) { v.extend((d.len() as u32).to_be_bytes()); v.extend(t); v.extend(d); v.extend(crc(&[t, d]).to_be_bytes()); }
    /// PNG RGBA sem compressão, com o filtro pedido em todas as linhas menos a primeira.
    fn faz_png(l: usize, v: &[u32], filtro: u8) -> Vec<u8> {
        let a = v.len() / l; let b: Vec<Vec<u8>> = v.chunks(l).map(|r| r.iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8, (c >> 24) as u8]).collect()).collect(); let mut d = Vec::new();
        for y in 0..a { let f = if y == 0 { 0 } else { filtro }; d.push(f); for x in 0..l * 4 { let (e, c, q) = (if x > 3 { b[y][x - 4] } else { 0 }, if y > 0 { b[y - 1][x] } else { 0 }, if x > 3 && y > 0 { b[y - 1][x - 4] } else { 0 }); let k = match f { 0 => 0, 1 => e, 2 => c, 3 => ((u16::from(e) + u16::from(c)) / 2) as u8, _ => { let (e1, c1, q1) = (i32::from(e), i32::from(c), i32::from(q)); let t = e1 + c1 - q1; let (x, y, z) = ((t - e1).abs(), (t - c1).abs(), (t - q1).abs()); if x <= y && x <= z { e } else if y <= z { c } else { q } } }; d.push(b[y][x].wrapping_sub(k)); } }
        let mut z = vec![0x78, 1]; let n = d.len(); for (i, p) in d.chunks(60000).enumerate() { z.push(u8::from((i + 1) * 60000 >= n)); z.extend((p.len() as u16).to_le_bytes()); z.extend((!(p.len() as u16)).to_le_bytes()); z.extend(p); } z.extend([0; 4]);
        let mut s = PNG.to_vec(); let mut h = (l as u32).to_be_bytes().to_vec(); h.extend((a as u32).to_be_bytes()); h.extend([8, 6, 0, 0, 0]); pedaco(&mut s, b"IHDR", &h); pedaco(&mut s, b"IDAT", &z); pedaco(&mut s, b"IEND", &[]); s
    }
    #[test]
    fn zlib_com_tabela_fixa_e_variavel() {
        assert_eq!(abre_zlib(&crate::skins_dados::FIXO, crate::skins_dados::TEXTO.len()).as_deref(), Some(crate::skins_dados::TEXTO)); let v: Vec<u8> = (0..3000u32).map(|i| (i * i % 251 % 23) as u8).collect(); assert_eq!(abre_zlib(&crate::skins_dados::VARIAVEL, 3000), Some(v));
        for n in 0..crate::skins_dados::VARIAVEL.len() - 4 { let _ = abre_zlib(&crate::skins_dados::VARIAVEL[..n], 3000); } assert_eq!(abre_zlib(&crate::skins_dados::VARIAVEL, 2999), None);
    }
    #[test]
    fn png_de_todo_jeito_da_a_mesma_skin() {
        let v = steve(); let a = Skin::de_arquivo("a.png", &faz_png(64, &v, 0)).unwrap(); assert!(!a.fino); assert_eq!(a.px[8 * 64 + 8], v[8 * 64 + 8]); for f in 1..5 { assert_eq!(Skin::de_arquivo("a.png", &faz_png(64, &v, f)).unwrap(), a); }
        // 128x128 com cada ponto dobrado é a mesma skin
        let g: Vec<u32> = (0..128 * 128).map(|i| v[i / 128 / 2 * 64 + i % 128 / 2]).collect(); assert_eq!(Skin::de_arquivo("a.png", &faz_png(128, &g, 4)).unwrap(), a);
        let mut f = v.clone(); for y in 20..32 { for x in 54..56 { f[y * 64 + x] = 0; } } assert!(Skin::de_arquivo("f", &faz_png(64, &f, 1)).unwrap().fino);
        // bloco pintado inteiro com desenho, imagem vazia e arquivo cortado não são skins
        let bloco: Vec<u32> = (0..4096u32).map(|i| 0xFF00_0000 | i * 991).collect(); assert!(Skin::de_arquivo("b", &faz_png(64, &bloco, 0)).is_none()); assert!(Skin::de_arquivo("b", &faz_png(64, &[0; 4096], 0)).is_none()); let p = faz_png(64, &v, 4); for n in (0..p.len() - 12).step_by(97) { assert!(Skin::de_arquivo("c", &p[..n]).is_none()); }
        assert_eq!(Skin::le(&a.grava()).unwrap(), a); let mut r = a.grava(); r[900] ^= 1; assert!(Skin::le(&r).is_none());
    }
    #[test]
    fn skin_antiga_ganha_o_lado_esquerdo_espelhado() {
        let v = &steve()[..2048]; let s = Skin::de_arquivo("v", &faz_png(64, v, 2)).unwrap(); let em = |x: usize, y: usize| s.px[y * 64 + x];
        for y in 0..12 { for x in 0..4 { assert_eq!(em(20 + x, 52 + y), em(7 - x, 20 + y), "perna"); assert_eq!(em(36 + x, 52 + y), em(47 - x, 20 + y), "braço"); assert_eq!(em(24 + x, 52 + y), em(3 - x, 20 + y), "lado de fora"); } }
        assert_eq!(em(40, 8) >> 24, 0);
    }
    struct Falso { arvore: BTreeMap<String, Vec<(String, Option<Vec<u8>>)>>, lendo: Vec<(String, bool, u32)>, leituras: usize }
    impl Pastas for Falso {
        fn abre(&mut self, p: &str) -> bool { let Some(l) = self.arvore.get(p) else { return false }; self.lendo = l.iter().rev().map(|(n, d)| (n.clone(), d.is_none(), d.as_ref().map_or(0, |d| d.len() as u32))).collect(); true }
        fn prox(&mut self) -> Option<(String, bool, u32)> { self.lendo.pop() }
        fn le(&mut self, p: &str, de: usize, max: usize) -> Option<Vec<u8>> { self.leituras += 1; let (d, n) = p.rsplit_once('\\')?; let l = self.arvore.get(d).or_else(|| self.arvore.get(&format!("{d}\\")))?; let v = l.iter().find(|a| a.0 == n)?.1.as_ref()?; Some(v[de.min(v.len())..(de + max).min(v.len())].to_vec()) }
    }
    fn faz_pck(itens: &[(&str, &str, Vec<u8>)]) -> Vec<u8> {
        let t = |v: &mut Vec<u8>, s: &str| { let u: Vec<u16> = s.encode_utf16().collect(); v.extend((u.len() as u32).to_be_bytes()); for c in u { v.extend(c.to_be_bytes()); } v.extend([0; 4]); }; let mut v = Vec::new(); for n in [3u32, 1, 0] { v.extend(n.to_be_bytes()); } t(&mut v, "DISPLAYNAME"); v.extend((itens.len() as u32).to_be_bytes()); for (n, _, d) in itens { v.extend((d.len() as u32).to_be_bytes()); v.extend([0; 4]); t(&mut v, n); }
        for (_, n, d) in itens { v.extend(1u32.to_be_bytes()); v.extend([0; 4]); t(&mut v, n); v.extend(d); } v
    }
    #[test]
    fn busca_acha_em_qualquer_pasta_sem_repetir() {
        let v = steve(); let cor = |k: u32| { let mut v = v.clone(); v[8 * 64 + 9] = 0xFF00_0000 | k; faz_png(64, &v, 4) }; let pack = faz_pck(&[("dlcskin00000001.png", "Herói", cor(1)), ("dlcskin00000002.png", "Vilão", cor(2)), ("info", "", vec![1; 9])]);
        let mut a = BTreeMap::new(); let f = |n: &str, d: Vec<u8>| (n.to_string(), Some(d)); let p = |n: &str| (n.to_string(), None);
        a.insert("GAME:\\".into(), vec![f("lixo.png", b"nada".to_vec()), f("steve.png", cor(3)), p("DLC")]); a.insert("GAME:\\DLC".into(), vec![f("Pack.pck", pack.clone()), f("solta.png", cor(4))]);
        a.insert("\\Device\\Mass0\\".into(), vec![p("fotos"), p("$oculta"), f("steve de novo.png", cor(3))]); a.insert("\\Device\\Mass0\\fotos".into(), vec![p("mais"), f("skin 1.PNG", cor(5))]); a.insert("\\Device\\Mass0\\fotos\\mais".into(), vec![f("67.png", cor(6))]); a.insert("\\Device\\Mass0\\$oculta".into(), vec![f("x.png", cor(7))]);
        let mut d = Falso { arvore: a, lendo: Vec::new(), leituras: 0 }; let mut g = Galeria::nova(); g.procura(); let mut n = 0; while g.procurando().is_some() { g.passo(&mut d); n += 1; assert!(n < 200); }
        let nomes = |g: &Galeria, i: usize| g.abas[i].iter().map(|s| s.nome.clone()).collect::<Vec<_>>(); assert_eq!(nomes(&g, 0), ["Steve", "steve.png", "skin 1.PNG", "67.png"]); assert_eq!(nomes(&g, 1), ["Herói", "Vilão", "solta.png"]);
        assert!(g.usa(2)); assert!(g.muda); assert!(!g.usa(2)); assert_eq!(g.ativa.nome, "skin 1.PNG"); let e: Vec<usize> = g.envios(Some(0)).iter().map(|e| e.0).collect(); assert_eq!(e, [0, 1, 2, 3, 4]); assert!(g.envios(Some(0)).is_empty()); for i in (0..pack.len()).step_by(61) { let _ = pck(&pack[..i], true); }
        // procurar outra vez não repete ninguém
        g.procura(); while g.procurando().is_some() { g.passo(&mut d); } assert_eq!(g.abas[0].len() + g.abas[1].len(), 7);
    }
    #[test]
    fn png_entrelacado() {
        let v = steve(); let mut d = Vec::new();
        for [x0, y0, dx, dy] in [[0, 0, 8, 8], [4, 0, 8, 8], [0, 4, 4, 8], [2, 0, 4, 4], [0, 2, 2, 4], [1, 0, 2, 2], [0, 1, 1, 2]] { for y in (y0..64).step_by(dy) { d.push(1); let mut antes = [0u8; 4]; for x in (x0..64).step_by(dx) { let c = v[y * 64 + x]; let b = [(c >> 16) as u8, (c >> 8) as u8, c as u8, (c >> 24) as u8]; for k in 0..4 { d.push(b[k].wrapping_sub(antes[k])); } antes = b; } } }
        let mut z = vec![0x78, 1, 1]; z.extend((d.len() as u16).to_le_bytes()); z.extend((!(d.len() as u16)).to_le_bytes()); z.extend(&d); z.extend([0; 4]);
        let mut s = PNG.to_vec(); let mut h = 64u32.to_be_bytes().repeat(2); h.extend([8, 6, 0, 0, 1]); pedaco(&mut s, b"IHDR", &h); pedaco(&mut s, b"IDAT", &z); pedaco(&mut s, b"IEND", &[]);
        assert_eq!(Skin::de_arquivo("a", &s).unwrap(), Skin::de_arquivo("a", &faz_png(64, &v, 0)).unwrap()); for n in (0..s.len() - 12).step_by(97) { assert!(Skin::de_arquivo("c", &s[..n]).is_none()); }
    }
    #[test]
    fn na_pasta_de_skins_entra_tudo_que_tem_rosto_e_o_resto_diz_por_que() {
        let v = steve(); let muda = |k: u32, q: &dyn Fn(&mut Vec<u32>)| { let mut v = v.clone(); v[8 * 64 + 9] = 0xFF00_0000 | k; q(&mut v); faz_png(64, &v, 4) };
        let canto = muda(1, &|v| v[1] = 0xFFFF_0000); let furada = muda(2, &|v| for x in 20..28 { v[22 * 64 + x] = 0; }); let ambos = muda(3, &|v| { v[1] = 0xFFFF_0000; v[25] = 0xFFFF_0000; });
        assert!(Skin::de_arquivo("canto", &canto).is_some()); assert!(Skin::de_arquivo("f", &furada).is_none()); assert!(Skin::de_arquivo("f", &ambos).is_none());
        let f = |n: &str, d: &[u8]| (n.to_string(), Some(d.to_vec())); let mut a = BTreeMap::new(); let grande = faz_png(64, &vec![0xFF00_0000; 64 * 40], 0);
        // a pasta do jogo nem lista: as skins entram mesmo assim, pelo nome da pasta
        a.insert("GAME:\\Skins".into(), vec![f("canto.png", &canto), f("furada.png", &furada), f("herói ação.png", &ambos), f("foto.png", &[0xFF, 0xD8, 0xFF]), f("torta.png", &grande), f("vazia.png", &faz_png(64, &[0; 4096], 0)), f("LEIA.txt", b"oi")]); a.insert("GAME:\\Skins\\DLC".into(), vec![f("dlc.png", &muda(4, &|v| v[1] = 0xFF00_0001))]);
        a.insert("\\Device\\Mass0\\".into(), vec![f("furada.png", &muda(5, &|v| for x in 20..28 { v[22 * 64 + x] = 0; }))]);
        let mut d = Falso { arvore: a, lendo: Vec::new(), leituras: 0 }; let mut g = Galeria::nova(); g.procura(); while g.procurando().is_some() { g.passo(&mut d); }
        let nomes = |g: &Galeria, i: usize| g.abas[i].iter().map(|s| s.nome.clone()).collect::<Vec<_>>(); assert_eq!(nomes(&g, 0), ["Steve", "canto.png", "furada.png", "herói ação.png"]); assert_eq!(nomes(&g, 1), ["dlc.png"]);
        assert_eq!(g.recusas, ["foto.png: é JPG, salve como PNG", "torta.png: tamanho 64x40, precisa ser 64x64", "vazia.png: PNG estragado ou sem rosto", "Pasta do jogo não abriu: 00000000"]);
    }
    #[test]
    fn janela_da_lista() { for n in 0..40 { for s in 0..n.max(1) { let p = Galeria::primeira(s, n); assert!(p <= s && s < p + VISIVEIS && (n <= VISIVEIS && p == 0 || p + VISIVEIS <= n)); } } }
}
