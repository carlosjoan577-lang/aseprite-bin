//! Conversa do Java: mensagens coloridas, histórico, frases do pacote de nomes e a frase de cada morte.
use crate::{jogo::Jogo, nomes, vida::Causa};
use alloc::{format, string::{String, ToString}, vec::Vec};
pub const BRANCO: u32 = 0xFFFFFF; pub const VERMELHO: u32 = 0xFF5555; pub const CINZA: u32 = 0xAAAAAA;
/// Máximo de letras digitadas, de mensagens guardadas e largura da caixa, em pontos.
pub const LETRAS: usize = 256; const GUARDA: usize = 100; pub const LARGO: f32 = 320.0;
/// Pedaços da mensagem, cada um com a sua cor.
pub type Trechos = Vec<(u32, String)>;
#[derive(Clone, Debug)]
pub struct Fala { pub t: Trechos, pub em: u32 }
#[derive(Clone, Debug, Default)]
pub struct Chat { pub falas: Vec<Fala>, /// O que o jogador já escreveu, do mais velho ao mais novo
    pub ditos: Vec<String>, pub relogio: u32 }
impl Chat {
    pub fn poe(&mut self, t: Trechos) { if self.falas.len() >= GUARDA { self.falas.remove(0); } self.falas.push(Fala { t, em: self.relogio }); }
    pub fn diz(&mut self, cor: u32, s: impl Into<String>) { self.poe(alloc::vec![(cor, s.into())]); }
    pub fn lembra(&mut self, s: &str) { if self.ditos.last().is_none_or(|d| d != s) { if self.ditos.len() >= GUARDA { self.ditos.remove(0); } self.ditos.push(s.into()); } }
    /// Quanto a mensagem ainda aparece com o chat fechado, de 0 a 1: some no último segundo dos dez.
    pub fn claro(&self, f: &Fala) -> f32 { let v = self.relogio.wrapping_sub(f.em) as f32 / 200.0; let k = ((1.0 - v) * 10.0).clamp(0.0, 1.0); k * k }
}
/// O que está sendo escrito com o chat aberto: texto, sugestão marcada, linhas roladas e quantas mensagens atrás no histórico.
#[derive(Clone, Debug, Default)]
pub struct Escrita { pub t: String, pub sel: usize, pub rola: usize, pub atras: usize, pub sugere: Vec<String>, pub falta: String }
impl Escrita {
    pub fn nova(t: &str, j: &Jogo) -> Self { let mut e = Self { t: t.into(), ..Default::default() }; e.olha(j); e }
    pub fn olha(&mut self, j: &Jogo) { (self.sugere, self.falta) = match self.t.strip_prefix('/') { Some(c) => crate::comandos::sugere(j, c), None => Default::default() }; self.sel = 0; }
    /// Troca a palavra em curso pela sugestão marcada e já deixa o espaço da próxima.
    pub fn completa(&mut self, j: &Jogo) { let Some(s) = self.sugere.get(self.sel) else { return }; let de = self.t.rfind(' ').map_or(1, |i| i + 1); let t = format!("{}{s} ", &self.t[..de]); if t.chars().count() <= LETRAS { self.t = t; self.olha(j); } }
    /// Apaga a última palavra.
    pub fn apaga(&mut self, j: &Jogo) { let t = self.t.trim_end(); let de = t.rfind(' ').map_or(0, |i| i + 1); let barra = de == 0 && t.len() > 1 && t.starts_with('/'); self.t.truncate(if barra { 1 } else { de }); self.olha(j); }
    pub fn historico(&mut self, j: &Jogo, d: i32) { let n = j.chat.ditos.len(); let a = (self.atras as i32 + d).clamp(0, n as i32) as usize; if a == self.atras { return; } self.atras = a; self.t = if a == 0 { String::new() } else { j.chat.ditos[n - a].clone() }; self.olha(j); }
}
/// Quebra uma mensagem em linhas que cabem em `max`, de preferência nos espaços.
pub fn linhas(t: &Trechos, max: f32, larg: &dyn Fn(&str) -> f32) -> Vec<Trechos> {
    let letras: Vec<(u32, char)> = t.iter().flat_map(|(c, s)| s.chars().map(|l| (*c, l))).collect(); let mut v = Vec::new(); let mut de = 0;
    loop {
        let (mut l, mut n, mut espaco) = (0.0, de, None); while n < letras.len() { let mut b = [0; 4]; l += larg(letras[n].1.encode_utf8(&mut b)) + 1.0; if l > max + 1.0 && n > de { break; } if letras[n].1 == ' ' { espaco = Some(n); } n += 1; }
        let (ate, segue) = if n >= letras.len() { (n, n) } else { espaco.filter(|e| *e > de).map_or((n, n), |e| (e, e + 1)) };
        let mut q: Trechos = Vec::new(); for (c, l) in &letras[de..ate] { match q.last_mut() { Some(u) if u.0 == *c => u.1.push(*l), _ => q.push((*c, l.to_string())) } } v.push(q); if segue >= letras.len() { return v; } de = segue;
    }
}
/// Frases que o pacote de nomes traz com este número; a posição na lista é o segundo número. Só se acrescenta no fim.
pub const FRASE: u16 = 65532;
pub const FRASES: [(&str, &str); 138] = include!("frases.in");
/// Troca `%s` e `%1$s` pelos argumentos.
pub fn preenche(m: &str, a: &[&str]) -> String {
    let mut s = String::new(); let mut vez = 0; let mut r = m; while let Some(p) = r.find('%') { s += &r[..p]; let q = &r[p + 1..]; let b = q.as_bytes();
        if b.first() == Some(&b's') { s += a.get(vez).copied().unwrap_or(""); vez += 1; r = &q[1..]; } else if b.len() > 2 && b[0].is_ascii_digit() && b[1] == b'$' && b[2] == b's' { s += a.get(usize::from(b[0] - b'1')).copied().unwrap_or(""); r = &q[3..]; } else if b.first() == Some(&b'%') { s.push('%'); r = &q[1..]; } else { s.push('%'); r = q; } } s + r
}
pub fn frase(chave: &str, a: &[&str]) -> String { let n = FRASES.iter().position(|f| f.0 == chave); debug_assert!(n.is_some(), "{chave}"); let Some(n) = n else { return chave.into() }; preenche(nomes::exato(FRASE, n as u16).unwrap_or(FRASES[n].1), a) }
impl Jogo {
    pub fn apelido(&self) -> &str { if self.nome.is_empty() { "Jogador" } else { &self.nome } }
    /// A frase da morte de agora: a causa e quem bateu nos últimos cinco segundos.
    pub fn frase_da_morte(&self) -> String {
        let eu = self.apelido(); let quem = self.quem.filter(|q| self.tempo_total.wrapping_sub(q.1) <= 100).map(|q| q.0.nome()); let alto = self.vida.ultimo > 2.0;
        let (k, com) = match self.vida.causa {
            Causa::Golpe => ("generic", "mob"), Causa::Flecha => ("generic", "arrow"), Causa::Projetil => ("generic", "thrown"), Causa::Explosao => ("explosion", "explosion.player"),
            Causa::Queda => return match (alto, quem) { (true, Some(q)) => frase("death.fell.finish", &[eu, q]), (true, None) => frase("death.fell.accident.generic", &[eu]), (_, Some(q)) => frase("death.attack.fall.player", &[eu, q]), _ => frase("death.attack.fall", &[eu]) },
            Causa::Fogo => ("inFire", "inFire.player"), Causa::Queima => ("onFire", "onFire.player"), Causa::Lava => ("lava", "lava.player"), Causa::Magma => ("hotFloor", "hotFloor.player"), Causa::Afogado => ("drown", "drown.player"), Causa::Fome => ("starve", "starve.player"), Causa::Sufoca => ("inWall", "inWall.player"),
            Causa::Cacto => ("cactus", "cactus.player"), Causa::Baga => ("sweetBerryBush", "sweetBerryBush.player"), Causa::Espeto => ("stalagmite", "stalagmite.player"), Causa::Vazio => ("outOfWorld", "outOfWorld.player"), Causa::Magia => ("magic", "indirectMagic"), Causa::Decompoe => ("wither", "wither.player"), Causa::Raio => ("lightningBolt", "lightningBolt.player"), Causa::Comando => ("genericKill", "genericKill.player") };
        match quem { Some(q) => frase(&format!("death.attack.{com}"), &[eu, q]), None => frase(&format!("death.attack.{k}"), &[eu]) }
    }
    /// O que o jogador escreveu: comando com a barra, conversa sem ela.
    pub fn escreveu(&mut self, s: &str) {
        let s: String = s.split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| *c != '§').take(LETRAS).collect(); if s.is_empty() { return; } self.chat.lembra(&s);
        match s.strip_prefix('/') { Some(c) => { let c: String = c.into(); self.comando(&c); } None => { let t = frase("chat.type.text", &[&String::from(self.apelido()), &s]); self.chat.diz(BRANCO, t); } }
    }
}
