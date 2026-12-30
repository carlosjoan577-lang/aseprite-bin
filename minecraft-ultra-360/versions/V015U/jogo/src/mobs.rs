//! Mobs do pacote externo `ultra360_mobs.bin`: leitura, máquina de expressões, animação e malha. Sem o pacote só existem as oito criaturas de sempre.
use crate::{bichos::Tipo, cena::{CANTOS, SOMBRA}, gui::{Vert, cor}, mat4::{Mat4, UM, aplica, escala, gira, move_por, vezes}, modelo::escurece};
use alloc::{boxed::Box, collections::BTreeMap, string::String, vec, vec::Vec};
/// O que as expressões perguntam, na ordem de `QUERIES` em tools/molang.py.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum C {
    AnimTime, LifeTime, ModifiedDistanceMoved, ModifiedMoveSpeed, TargetXRotation, TargetYRotation, IsBaby, IsOnGround, IsInWater, IsAngry, IsSitting, IsTamed,
    Variant, MarkVariant, IsSheared, IsMoving, IsSprinting, IsCharging, IsSneaking, IsSleeping, HasTarget, DeltaTime, FrameAlpha, BodyYRotation,
    BodyXRotation, GroundSpeed, VerticalSpeed, AllAnimationsFinished, AnyAnimationFinished, HurtTime, IsAlive, IsSwimming, SwellAmount, CurrentSquishValue, PreviousSquishValue, ModelScale,
    IsShaking, IsSaddled, IsChested, Health, DistanceFromCamera, HeadYRotation, HeadXRotation, SkinId, IsDelayedAttacking, IsRoaring, IsSniffing, IsDigging,
    IsEmerging, IsJumping, IsLevitating, IsInWaterOrRain, IsGliding, IsStanding, StandingScale, IsEating, IsGrazing, IsPlayingDead, IsCroaking, IsCelebrating,
    TimeStamp, TradeTier, IsCasting, IsUsingItem, IsAttacking, FacingTargetToRangeAttack, DeathTicks, IsPowered, IsOnFire, IsResting, IsStalking, IsInterested,
    SitAmount, LieAmount, TailAngle, SwimAmount, HasCollision, WalkDistance, IsSearching, Propriedade, /// O que a Mojang calcula fora do modelo: tentáculos da lula em graus, asa, item na mão, arco puxado, soco do golem e cauda dos peixes
    Tentaculo, Asa, Segura, Mira, GolemBate, NadoPeixe,
}
pub const NC: usize = C::NadoPeixe as usize + 1;
pub type Dados = [f32; NC];
/// Meta de comportamento: prioridade, número em `METAS` do empacotador, rapidez, distância, dois ajustes, famílias aceitas e recusadas, itens.
#[derive(Clone, Debug, Default)]
pub struct Meta { pub prio: u8, pub tipo: u8, pub v: f32, pub d: f32, pub a: f32, pub b: f32, pub sim: u64, pub nao: u64, pub itens: Vec<(u16, u16)> }
#[derive(Clone, Debug, Default)]
pub struct Fase { pub larg: f32, pub alt: f32, pub vida: f32, pub vel: f32, pub ataque: f32, pub alcance: f32, pub escala: f32, pub firme: f32, pub na_agua: f32, pub no_ar: f32, pub marcas: u32, /// 0 anda, 1 nada, 2 voa, 3 anda e nada
    pub meio: u8, pub jeito: u8, pub familia: u64, pub cria: Vec<(u16, u16)>, pub doma: Vec<(u16, u16)>, pub chance: f32, pub metas: Vec<Meta> }
impl Fase { pub fn tem(&self, m: u32) -> bool { self.marcas & m != 0 } }
pub const NAO_QUEIMA: u32 = 1; pub const QUEIMA_NO_SOL: u32 = 2; pub const ESCALA_PAREDE: u32 = 4; pub const MONTAVEL: u32 = 1 << 8;
#[derive(Clone, Copy, Debug)]
pub struct Saque { pub i: (u16, u16), pub de: u8, pub a: u8, pub chance: f32, pub assado: (u16, u16) }
/// `m` é o giro próprio, já pronto.
pub(crate) struct Cubo { o: [f32; 3], t: [f32; 3], infla: f32, m: Option<Mat4>, uv: [[f32; 4]; 6] }
pub(crate) struct Osso { n: usize, pai: usize, p: [f32; 3], r: [f32; 3], cubos: Vec<Cubo> }
struct Geo { tam: [f32; 2], ossos: Vec<Osso> }
struct Camada { se: u32, geo: u32, pele: u32, marcas: u32, ve: Vec<(u32, Vec<u32>)> }
struct Chave { t: f32, curva: bool, a: [u32; 3], b: [u32; 3] }
struct Canal { osso: usize, c: u32, chaves: Vec<Chave> }
struct Anim { volta: u32, fim: f32, tempo: Option<u32>, peso: u32, limpa: bool, canais: Vec<Canal> }
/// Tipo (0 animação, 1 controlador), número, peso.
type Toca = (u32, usize, u32);
struct Estado { toca: Vec<Toca>, sai: Vec<(usize, u32)>, entra: u32, deixa: u32 }
struct Controle { ini: usize, estados: Vec<Estado> }
#[derive(Default)]
pub struct Modelo { nvars: usize, nossos: usize, braco: usize, ini: u32, pre: u32, esc: [u32; 3], geos: Vec<Geo>, peles: Vec<[f32; 4]>, camadas: Vec<Camada>, anims: Vec<Anim>, ctls: Vec<Controle>, toca: Vec<Toca> }
pub struct Especie { pub nome: String, pub variantes: u32, pub fases: [Option<Fase>; 4], pub saques: Vec<Saque>, pub corpo: Modelo }
impl core::fmt::Debug for Especie { fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { f.write_str(&self.nome) } }
/// Categoria (0 animal, 1 monstro, 2 ambiente, 3 e 4 água, 5 água funda, 6 axolote), mob, peso, de quantos a quantos.
#[derive(Clone, Copy, Debug)]
pub struct Nasce { pub classe: u8, pub mob: u8, pub peso: u32, pub de: u8, pub a: u8 }
pub struct Mobs { cod: Vec<u32>, pub esp: Vec<Especie>, /// Por bioma: clima (1 temperado, 2 quente, 3 frio) e quem nasce
    pub biomas: BTreeMap<u8, (u8, Vec<Nasce>)>, folha: [f32; 2] }
pub(crate) struct Le<'a> { d: &'a [u32], pub(crate) i: usize, pub(crate) ok: bool }
impl<'a> Le<'a> { pub(crate) fn novo(d: &'a [u32]) -> Self { Self { d, i: 0, ok: true } } }
impl Le<'_> {
    pub(crate) fn i(&mut self) -> u32 { let v = self.d.get(self.i).copied(); self.i += 1; self.ok &= v.is_some(); v.unwrap_or(0) }
    pub(crate) fn n(&mut self, max: usize) -> usize { let v = self.i() as usize; if v > max { self.ok = false; 0 } else { v } }
    fn f(&mut self) -> f32 { let v = f32::from_bits(self.i()); if v.is_finite() { v } else { self.ok = false; 0.0 } }
    pub(crate) fn fs<const N: usize>(&mut self) -> [f32; N] { core::array::from_fn(|_| self.f()) }
    pub(crate) fn is<const N: usize>(&mut self) -> [u32; N] { core::array::from_fn(|_| self.i()) }
    fn item(&mut self) -> (u16, u16) { let v = self.i(); ((v >> 16) as u16, v as u16) }
    pub(crate) fn lista<T>(&mut self, max: usize, mut f: impl FnMut(&mut Self) -> T) -> Vec<T> { let n = self.n(max); let mut v = Vec::with_capacity(n); for _ in 0..n { if !self.ok { break; } v.push(f(self)); } v }
    fn largo(&mut self) -> u64 { let a = self.i(); u64::from(a) << 32 | u64::from(self.i()) }
    fn toca(&mut self) -> Vec<Toca> { self.lista(256, |l| (l.i(), l.i() as usize, l.i())) }
    fn fase(&mut self) -> Option<Fase> {
        if self.i() == 0 { return None; } let v: [f32; 10] = self.fs();
        Some(Fase { larg: v[0], alt: v[1], vida: v[2].max(1.0), vel: v[3], ataque: v[4], alcance: v[5], escala: v[6], firme: v[7], na_agua: v[8], no_ar: v[9], marcas: self.i(), meio: self.i() as u8, jeito: self.i() as u8, familia: self.largo(), cria: self.lista(16, Self::item), doma: self.lista(16, Self::item), chance: self.f(),
            metas: self.lista(96, |l| Meta { prio: l.i() as u8, tipo: l.i() as u8, v: l.f(), d: l.f(), a: l.f(), b: l.f(), sim: l.largo(), nao: l.largo(), itens: l.lista(16, Self::item) }) })
    }
    pub(crate) fn ossos(&mut self) -> Vec<Osso> { self.lista(256, |l| Osso { n: l.i() as usize, pai: l.i() as usize, p: l.fs(), r: l.fs(), cubos: l.lista(2048, |l| { let (o, t, infla, p, r) = (l.fs(), l.fs(), l.f(), l.fs::<3>(), l.fs()); Cubo { o, t, infla, m: (r != [0.0; 3]).then(|| vezes(&move_por(p), &vezes(&giro(r), &move_por(p.map(|x| -x))))), uv: core::array::from_fn(|_| l.fs()) } }) }) }
    pub(crate) fn especie(&mut self) -> Especie { let r = self; let n: Vec<u8> = r.is::<6>().iter().flat_map(|v| v.to_be_bytes()).take_while(|b| *b != 0).collect(); let fim = r.i() as usize; let fim = r.i + fim; let e = Especie { nome: String::from_utf8(n).unwrap_or_default(), variantes: r.i().max(1), fases: core::array::from_fn(|_| r.fase()), saques: r.lista(64, |r| Saque { i: r.item(), de: r.i() as u8, a: r.i() as u8, chance: r.f(), assado: r.item() }), corpo: r.modelo() }; r.ok &= r.i == fim && e.fases[0].is_some(); e }
    fn modelo(&mut self) -> Modelo {
        let c: [u32; 8] = self.is(); let (nvars, nossos) = (c[0] as usize, c[1] as usize); self.ok &= nvars < 512 && nossos < 256;
        let geos = self.lista(64, |l| Geo { tam: l.fs(), ossos: l.ossos() });
        let peles = self.lista(256, |l| l.is::<4>().map(|v| v as f32)); let camadas = self.lista(32, |l| Camada { se: l.i(), geo: l.i(), pele: l.i(), marcas: l.i(), ve: l.lista(128, |l| (l.i(), l.lista(256, Self::i))) });
        let anims = self.lista(512, |l| Anim { volta: l.i(), fim: l.f(), tempo: Some(l.i()).filter(|v| *v != !0), peso: l.i(), limpa: l.i() != 0, canais: l.lista(1024, |l| Canal { osso: l.i() as usize, c: l.i(), chaves: l.lista(1024, |l| Chave { t: l.f(), curva: l.i() != 0, a: l.is(), b: l.is() }) }) });
        let ctls = self.lista(256, |l| Controle { ini: l.i() as usize, estados: l.lista(64, |l| Estado { toca: l.toca(), sai: l.lista(64, |l| (l.i() as usize, l.i())), entra: l.i(), deixa: l.i() }) }); let toca = self.toca(); let (na, nc) = (anims.len(), ctls.len());
        // todo número aponta para algo que existe
        let vale = |t: &[Toca]| t.iter().all(|t| t.1 < if t.0 == 0 { na } else { nc });
        self.ok &= !geos.is_empty() && geos.iter().all(|g| g.tam[0] > 0.0 && g.tam[1] > 0.0 && g.ossos.iter().enumerate().all(|(i, o)| o.n < nossos && (o.pai < i || o.pai == 0xFFFF_FFFF))) && anims.iter().all(|a| a.canais.iter().all(|c| c.osso < nossos && !c.chaves.is_empty())) && ctls.iter().all(|c| c.ini < c.estados.len() && c.estados.iter().all(|e| vale(&e.toca) && e.sai.iter().all(|s| s.0 < c.estados.len()))) && vale(&toca) && camadas.iter().all(|c| c.ve.iter().all(|v| v.1.iter().all(|o| (*o as usize) < nossos)));
        Modelo { nvars, nossos, braco: c[2] as usize, ini: c[3], pre: c[4], esc: [c[5], c[6], c[7]], geos, peles, camadas, anims, ctls, toca }
    }
}
/// Quantas espécies o jogo conhece, na ordem do empacotador; as oito primeiras são as de sempre.
pub const NOMES: [&str; 85] = ["sheep", "cow", "pig", "chicken", "zombie", "skeleton", "creeper", "spider", "allay", "armadillo", "axolotl", "bat", "bee", "blaze", "bogged", "breeze", "camel", "camel_husk", "cat", "cave_spider", "cod", "copper_golem", "creaking", "dolphin", "donkey", "drowned", "enderman", "endermite", "evoker", "fox", "frog", "ghast", "glow_squid", "goat", "guardian", "happy_ghast", "hoglin", "horse", "husk", "iron_golem", "llama", "magma_cube", "mooshroom", "mule", "nautilus", "ocelot", "panda", "parched", "parrot", "phantom", "piglin", "piglin_brute", "pillager", "polar_bear", "pufferfish", "rabbit", "ravager", "salmon", "shulker", "silverfish", "skeleton_horse", "slime", "sniffer", "snow_golem", "squid", "stray", "strider", "sulfur_cube", "tadpole", "tropical_fish", "turtle", "vex", "villager", "vindicator", "wandering_trader", "warden", "witch", "wither_skeleton", "wolf", "zoglin", "zombie_horse", "zombie_nautilus", "zombie_villager", "zombified_piglin", "frostbite"];
/// Confere o começo de um pacote e devolve o código, os dados, onde começa a folha, a largura e a altura dela.
/// `extra`: bytes que o pacote pode trazer a mais depois da folha, ou tudo ou nada.
pub(crate) fn cabeca(d: &[u8], marca: &[u8; 4], extra: usize) -> Option<(Vec<u32>, Vec<u32>, usize, u32, u32)> {
    let u = |i: usize| d.get(i..i + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]])); if d.get(..4)? != marca || u(4)? != crate::salvo::crc(&[&d[8..]]) { return None; }
    let (l, a, nc, nd) = (u(8)?, u(12)?, u(16)? as usize, u(20)? as usize); if l > 4096 || a > 4096 || nc > 1 << 20 || nd > 1 << 22 { return None; } let fim = 24 + (nc + nd + (l * a) as usize) * 4; if d.len() != fim && d.len() != fim + extra { return None; }
    let p = |i: usize, n: usize| d[i..i + n * 4].chunks_exact(4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]])).collect::<Vec<u32>>(); Some((p(24, nc), p(24 + nc * 4, nd), 24 + (nc + nd) * 4, l, a))
}
/// Lê o pacote. Devolve os mobs e onde começam os pontos da folha (ARGB), com largura e altura dela.
pub fn abre(d: &[u8]) -> Option<(Mobs, usize, u32, u32)> {
    let (cod, dados, ini, l, a) = cabeca(d, b"U3B1", 0)?; let mut r = Le::novo(&dados);
    let biomas = r.lista(256, |r| (r.i() as u8, (r.i() as u8, r.lista(128, |r| { let v: [u32; 5] = r.is(); Nasce { classe: v[0] as u8, mob: v[1] as u8, peso: v[2], de: v[3] as u8, a: v[4] as u8 } })))).into_iter().collect();
    let esp = r.lista(NOMES.len(), Le::especie);
    (r.ok && r.i == dados.len() && esp.len() == NOMES.len() && esp.iter().zip(NOMES).all(|(e, n)| e.nome == n)).then_some((Mobs { cod, esp, biomas, folha: [l as f32, a as f32] }, ini, l, a))
}
/// A espécie `n`, deste pacote ou do mod ligado. Número sem dono vira o primeiro mob.
impl Mobs { pub fn de(&'static self, n: Tipo) -> &'static Especie { let k = usize::from(n.0); self.esp.get(k).or_else(|| crate::fnaf::fnaf()?.esp.get(k - NOMES.len())).unwrap_or(&self.esp[0]) } }
/// De onde o desenho tira as expressões e a folha.
#[derive(Clone, Copy)]
pub struct Fonte<'a> { pub cod: &'a [u32], pub folha: [f32; 2], pub esp: &'a Especie, /// Caixa menor que isto, em 1/16, não aparece desta distância
    pub minimo: f32 }
impl Mobs { pub fn fonte(&'static self, n: Tipo, minimo: f32) -> Fonte<'static> { match crate::fnaf::fnaf().filter(|_| usize::from(n.0) >= NOMES.len()) { Some(f) => Fonte { cod: &f.cod, folha: f.folha, esp: self.de(n), minimo }, None => Fonte { cod: &self.cod, folha: self.folha, esp: self.de(n), minimo: 0.0 } } } }
#[cfg(not(test))]
static MOBS: core::sync::atomic::AtomicPtr<Mobs> = core::sync::atomic::AtomicPtr::new(core::ptr::null_mut());
#[cfg(not(test))]
pub fn mobs() -> Option<&'static Mobs> { unsafe { MOBS.load(core::sync::atomic::Ordering::Acquire).as_ref() } }
/// Guarda o pacote até o fim do programa; só vale a primeira vez.
#[cfg(not(test))]
pub fn guarda(m: Mobs) { let _ = MOBS.compare_exchange(core::ptr::null_mut(), Box::into_raw(Box::new(m)), core::sync::atomic::Ordering::AcqRel, core::sync::atomic::Ordering::Acquire); }
// cada teste tem o seu, para um não mudar o mundo do outro
#[cfg(test)]
std::thread_local! { static MOBS: core::cell::Cell<Option<&'static Mobs>> = const { core::cell::Cell::new(None) }; }
#[cfg(test)]
pub fn mobs() -> Option<&'static Mobs> { MOBS.get() }
#[cfg(test)]
pub fn guarda(m: Mobs) { MOBS.set(Some(Box::leak(Box::new(m)))); }
fn sorte(r: &mut u32) -> f32 { *r = r.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (*r >> 8) as f32 / 16_777_216.0 }
fn mistura(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
fn volta(a: f32) -> f32 { crate::bichos::volta(a) }
/// Curvas de entrada (`k` 0), saída (1) e as duas (2).
fn curva(f: u32, k: u32, t: f32) -> f32 {
    use core::f32::consts::PI; let e = |t: f32| -> f32 { match f { 0 => t * t, 1 => t * t * t, 2 => t * t * t * t, 3 => t * t * t * t * t, 4 => 1.0 - libm::cosf(t * PI / 2.0), 5 => if t <= 0.0 { 0.0 } else { libm::powf(2.0, 10.0 * t - 10.0) }, 6 => 1.0 - libm::sqrtf((1.0 - t * t).max(0.0)), 7 => 2.70158 * t * t * t - 1.70158 * t * t,
        8 => if t <= 0.0 { 0.0 } else if t >= 1.0 { 1.0 } else { -libm::powf(2.0, 10.0 * t - 10.0) * libm::sinf((t * 10.0 - 10.75) * 2.0 * PI / 3.0) }, _ => { let t = 1.0 - t; let n = 7.5625; 1.0 - if t < 1.0 / 2.75 { n * t * t } else if t < 2.0 / 2.75 { let t = t - 1.5 / 2.75; n * t * t + 0.75 } else if t < 2.5 / 2.75 { let t = t - 2.25 / 2.75; n * t * t + 0.9375 } else { let t = t - 2.625 / 2.75; n * t * t + 0.984_375 } } } };
    let t = t.clamp(0.0, 1.0); match k { 0 => e(t), 1 => 1.0 - e(1.0 - t), _ => if t < 0.5 { e(2.0 * t) / 2.0 } else { 1.0 - e(2.0 - 2.0 * t) / 2.0 } }
}
/// A máquina de pilha das expressões. Variável que ninguém pôs vale NaN e, fora do `??`, conta como zero.
struct Conta<'a> { cod: &'a [u32], q: &'a mut Dados, v: &'a mut [f32], r: &'a mut u32 }
impl Conta<'_> {
    fn vale(&mut self, a: u32, isto: f32) -> f32 {
        let mut p = [0.0f32; 24]; let mut n = 0usize; let mut a = a as usize; let logico = |b: bool| if b { 1.0 } else { 0.0 };
        for _ in 0..4096 {
            let Some(w) = self.cod.get(a) else { return 0.0 }; a += 1; let (op, k) = (w >> 24, (w & 0xFF_FFFF) as usize); if n >= 23 { return 0.0; }
            macro_rules! tira { () => {{ if n == 0 { return 0.0; } n -= 1; p[n] }} } macro_rules! poe { ($v:expr) => {{ p[n] = $v; n += 1; }} }
            match op {
                0 => { let v = if n > 0 { p[n - 1] } else { 0.0 }; return if v.is_finite() { v } else { 0.0 }; } 1 => { poe!(f32::from_bits(self.cod.get(a).copied().unwrap_or(0))); a += 1; } 2 => poe!(self.q.get(k).copied().unwrap_or(0.0)), 3 => { let v = self.v.get(k).copied().unwrap_or(0.0); poe!(if v.is_nan() { 0.0 } else { v }); }
                4 => if n > 0 && let Some(x) = self.v.get_mut(k) { *x = p[n - 1]; }, 9 => { let x = tira!(); poe!(-x); } 10 => { let x = tira!(); poe!(logico(x == 0.0)); } 17 => { let x = tira!(); if x == 0.0 { a += k; } } 18 => a += k, 19 => if n > 0 && p[n - 1].is_nan() { n -= 1; } else { a += k; }, 20 => poe!(self.v.get(k).copied().unwrap_or(f32::NAN)), 21 => poe!(isto), 22 => { let _ = tira!(); }
                23 => {
                    if k >= 64 { let t = tira!(); let b = tira!(); let c = tira!(); poe!(mistura(c, b, curva((k as u32 - 64) / 3, (k as u32 - 64) % 3, t))); continue; }
                    let z = match k { 2..=4 | 24 | 26 | 27 => tira!(), _ => 0.0 }; let y = match k { 2..=4 | 6..=9 | 15 | 16 | 24..=27 | 29 => tira!(), _ => 0.0 }; let x = tira!(); let r = |v: f32| v.to_radians();
                    poe!(match k { 0 => libm::sinf(r(x)), 1 => libm::cosf(r(x)), 2 => x.max(y).min(z), 3 => mistura(x, y, z), 4 => x + volta(y - x) * z, 5 => x.abs(), 6 => x.min(y), 7 => x.max(y), 8 => if y == 0.0 { 0.0 } else { libm::fmodf(x, y) }, 9 => libm::powf(x, y), 10 => libm::sqrtf(x.max(0.0)), 11 => libm::expf(x), 12 => libm::floorf(x), 13 => libm::ceilf(x), 14 => libm::roundf(x), 15 => mistura(x, y, sorte(self.r)), 16 => libm::atan2f(x, y).to_degrees(), 17 => libm::asinf(x.clamp(-1.0, 1.0)).to_degrees(), 18 => libm::acosf(x.clamp(-1.0, 1.0)).to_degrees(), 19 => libm::logf(x.max(1e-9)), 20 => 3.0 * x * x - 2.0 * x * x * x, 21 => libm::truncf(x), 22 => volta(x), 23 => libm::atanf(x).to_degrees(),
                        24 | 26 => (0..(x as u32).min(32)).map(|_| { let v = mistura(y, z, sorte(self.r)); if k == 26 { libm::roundf(v) } else { v } }).sum(), 25 => libm::floorf(mistura(x, y + 1.0, sorte(self.r))).min(y), 27 => if x == y { 0.0 } else { (z - x) / (y - x) }, 28 => if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { 0.0 }, 29 => libm::copysignf(x, y), _ => 0.0 });
                }
                5..=8 | 11..=16 => { let y = tira!(); let x = tira!(); poe!(match op { 5 => x + y, 6 => x - y, 7 => x * y, 8 => if y == 0.0 { 0.0 } else { x / y }, 11 => logico(x < y), 12 => logico(x <= y), 13 => logico(x > y), 14 => logico(x >= y), 15 => logico(x == y), _ => logico(x != y) }); } _ => return 0.0,
            }
        } 0.0
    }
}
/// O que a animação de um mob guarda de um quadro para outro.
#[derive(Clone, Debug, Default)]
pub struct Anima { v: Vec<f32>, t: Vec<f32>, acabou: Vec<bool>, ctl: Vec<(usize, f32)>, r: u32, relogio: f32, pub visto: u32 }
struct Pose { rot: Vec<[f32; 3]>, pos: Vec<[f32; 3]>, esc: Vec<[f32; 3]>, solto: Vec<bool> }
struct Palco<'a> { m: &'a Modelo, c: Conta<'a>, t: &'a mut [f32], acabou: &'a mut [bool], ctl: &'a mut [(usize, f32)], pose: Pose, base: Vec<[f32; 3]>, lugar: Vec<[f32; 3]>, dt: f32 }
impl Palco<'_> {
    fn zera(&mut self, l: &[Toca]) { for t in l { if t.0 == 0 { self.t[t.1] = 0.0; self.acabou[t.1] = false; } else { self.ctl[t.1] = (usize::MAX, 0.0); } } }
    fn toca(&mut self, l: &[Toca], peso: f32, fundo: u32) { for t in l { let p = self.c.vale(t.2, 0.0) * peso; if t.0 == 0 { self.anima(t.1, p); } else if fundo < 6 && p != 0.0 { self.controla(t.1, p, fundo + 1); } } }
    fn controla(&mut self, n: usize, peso: f32, fundo: u32) {
        let m = self.m; let c = &m.ctls[n]; if self.ctl[n].0 >= c.estados.len() { let e = &c.estados[c.ini]; self.c.vale(e.entra, 0.0); self.zera(&e.toca); self.ctl[n] = (c.ini, 0.0); }
        let e = &c.estados[self.ctl[n].0]; let mut fins = e.toca.iter().filter(|t| t.0 == 0).map(|t| self.acabou[t.1]); let algum = fins.clone().any(|x| x); let todos = fins.all(|x| x); self.c.q[C::AllAnimationsFinished as usize] = f32::from(u8::from(todos)); self.c.q[C::AnyAnimationFinished as usize] = f32::from(u8::from(algum));
        if let Some(s) = e.sai.iter().find(|s| self.c.vale(s.1, 0.0) != 0.0) { self.c.vale(e.deixa, 0.0); let e = &c.estados[s.0]; self.zera(&e.toca); self.c.vale(e.entra, 0.0); self.ctl[n] = (s.0, 0.0); }
        self.ctl[n].1 += self.dt; let agora = self.ctl[n].0; self.toca(&c.estados[agora].toca, peso, fundo);
    }
    fn anima(&mut self, n: usize, peso: f32) {
        let a = &self.m.anims[n]; self.c.q[C::AnimTime as usize] = self.t[n]; let mut t = match a.tempo { Some(e) => self.c.vale(e, 0.0), None => self.t[n] + self.dt }; self.t[n] = t;
        if a.fim > 0.0 { if t >= a.fim { self.acabou[n] = true; t = match a.volta { 1 => libm::fmodf(t, a.fim), 2 => a.fim, _ if a.tempo.is_none() => return, _ => a.fim }; } } self.c.q[C::AnimTime as usize] = t;
        let p = self.c.vale(a.peso, 0.0) * peso; if p == 0.0 { return; }
        for k in &a.canais {
            let (o, tipo) = (k.osso, k.c & 3); let i = k.chaves.iter().rposition(|c| c.t <= t); let atual = match tipo { 0 => core::array::from_fn(|e| self.base[o][e] + self.pose.rot[o][e]), 1 => core::array::from_fn(|e| self.lugar[o][e] + self.pose.pos[o][e]), _ => self.pose.esc[o] };
            let mut le = |e: &[u32; 3]| -> [f32; 3] { core::array::from_fn(|i| self.c.vale(e[i], atual[i])) };
            let v = match i { None => le(&k.chaves[0].a), Some(i) if i + 1 == k.chaves.len() => le(&k.chaves[i].b), Some(i) => { let (x, y) = (&k.chaves[i], &k.chaves[i + 1]); let f = ((t - x.t) / (y.t - x.t).max(1e-5)).clamp(0.0, 1.0); let (p1, p2) = (le(&x.b), le(&y.a));
                if x.curva || y.curva { let p0 = if i > 0 { le(&k.chaves[i - 1].b) } else { p1 }; let p3 = if i + 2 < k.chaves.len() { le(&k.chaves[i + 2].a) } else { p2 }; core::array::from_fn(|e| 0.5 * (2.0 * p1[e] + (p2[e] - p0[e]) * f + (2.0 * p0[e] - 5.0 * p1[e] + 4.0 * p2[e] - p3[e]) * f * f + (3.0 * p1[e] - p0[e] - 3.0 * p2[e] + p3[e]) * f * f * f)) } else { core::array::from_fn(|e| mistura(p1[e], p2[e], f)) } } };
            match tipo { 0 => { if a.limpa { self.pose.rot[o] = [0.0; 3]; } for e in 0..3 { self.pose.rot[o][e] += v[e] * p; } if k.c & 4 != 0 { self.pose.solto[o] = true; } } 1 => { if a.limpa { self.pose.pos[o] = [0.0; 3]; } for e in 0..3 { self.pose.pos[o][e] += v[e] * p; } } _ => { if a.limpa { self.pose.esc[o] = [1.0; 3]; } for e in 0..3 { self.pose.esc[o][e] *= mistura(1.0, v[e], p.clamp(0.0, 1.0)); } } }
        }
    }
}
fn giro(r: [f32; 3]) -> Mat4 { let mut m = UM; for e in [2, 1, 0] { if r[e] != 0.0 { m = vezes(&m, &gira(e, r[e].to_radians())); } } m }
/// Desenha o mob `n`. `base` leva do corpo (1/16, y para baixo, 24 é o chão) ao mundo, sem a escala do modelo. Devolve onde fica o item da mão.
#[allow(clippy::too_many_arguments)]
pub fn desenha(fonte: Fonte, q: &mut Dados, est: &mut Anima, [golpe, estado]: [f32; 2], base: impl Fn([f32; 3]) -> Mat4, luz: f32, tinge: u32, v: &mut Vec<Vert>, claro: &mut Vec<Vert>) -> Option<Mat4> {
    let m = &fonte.esp.corpo; let Anima { v: vars, t, acabou, ctl, r, relogio, .. } = est; let novo = vars.len() != m.nvars || t.len() != m.anims.len(); if novo { *vars = vec![f32::NAN; m.nvars]; *t = vec![0.0; m.anims.len()]; *acabou = vec![false; m.anims.len()]; *ctl = vec![(usize::MAX, 0.0); m.ctls.len()]; *r |= 1; *relogio = q[C::LifeTime as usize]; }
    let dt = (q[C::LifeTime as usize] - *relogio).clamp(0.0, 0.25); *relogio = q[C::LifeTime as usize]; q[C::DeltaTime as usize] = dt; if let [a, _, b, ..] = &mut vars[..] { *a = golpe; *b = estado; }
    let mut c = Conta { cod: fonte.cod, q, v: vars, r }; if novo { c.vale(m.ini, 0.0); } c.vale(m.pre, 0.0);
    let ativas: Vec<(&Camada, usize)> = m.camadas.iter().filter_map(|k| (c.vale(k.se, 0.0) != 0.0).then(|| (k, (c.vale(k.geo, 0.0).max(0.0) as usize).min(m.geos.len() - 1)))).collect(); let (mut rest, mut lugar) = (vec![[0.0; 3]; m.nossos], vec![[0.0; 3]; m.nossos]); if let Some(a) = ativas.first() { let l = &m.geos[a.1].ossos; for o in l { rest[o.n] = o.r; let q = l.get(o.pai).map_or([0.0; 3], |p| p.p); lugar[o.n] = [o.p[0] - q[0], q[1] - o.p[1], o.p[2] - q[2]]; } }
    let mut p = Palco { m, c, t, acabou, ctl, pose: Pose { rot: vec![[0.0; 3]; m.nossos], pos: vec![[0.0; 3]; m.nossos], esc: vec![[1.0; 3]; m.nossos], solto: vec![false; m.nossos] }, base: rest, lugar, dt }; p.toca(&m.toca, 1.0, 0);
    let Palco { mut c, pose, .. } = p; let mundo = base(m.esc.map(|e| c.vale(e, 1.0))); let mut mao = None;
    for (k, g) in ativas {
        let g = &m.geos[g]; let s = c.vale(k.pele, 0.0); if s < 0.0 { continue; } let Some(pele) = m.peles.get(s as usize) else { continue }; let mut some = vec![false; m.nossos]; for (e, l) in &k.ve { let x = c.vale(*e, 0.0) == 0.0; for o in l { some[*o as usize] = x; } }
        let mut ms: Vec<Mat4> = Vec::with_capacity(g.ossos.len()); let mut ve = Vec::with_capacity(g.ossos.len());
        for o in &g.ossos {
            let pai = ms.get(o.pai).copied().unwrap_or(mundo); let some = some[o.n]; ve.push(!some); let (r, d, e) = (pose.rot[o.n], pose.pos[o.n], pose.esc[o.n]); let mut a = vezes(&pai, &move_por([o.p[0] + d[0], o.p[1] - d[1], o.p[2] + d[2]]));
            // giro contado a partir do corpo, não do osso de cima
            if pose.solto[o.n] { for i in 0..3 { for j in 0..3 { a[i][j] = mundo[i][j]; } } }
            a = vezes(&a, &giro(core::array::from_fn(|i| o.r[i] + r[i]))); if e != [1.0; 3] { a = vezes(&a, &escala(e)); } let a = vezes(&a, &move_por(o.p.map(|x| -x))); if o.n == m.braco && mao.is_none() { mao = Some(vezes(&a, &move_por(o.p))); } ms.push(a);
        }
        let para = if k.marcas & 4 != 0 { &mut *claro } else { &mut *v }; let (uf, vf) = (pele[2] / g.tam[0], pele[3] / g.tam[1]); let luz = if k.marcas & 1 != 0 { 1.0 } else { luz };
        for (o, (a, ve)) in g.ossos.iter().zip(ms.iter().zip(&ve)) { if *ve { for q in &o.cubos { if fonte.minimo > 0.0 && q.t.iter().all(|t| *t < fonte.minimo) { continue; } cubo(q, a, [pele[0], pele[1], uf, vf], fonte.folha, luz, k.marcas & 1 != 0, tinge, para); } } }
    } mao
}
#[allow(clippy::too_many_arguments)]
fn cubo(q: &Cubo, m: &Mat4, pele: [f32; 4], folha: [f32; 2], luz: f32, brilha: bool, tinge: u32, v: &mut Vec<Vert>) {
    let m = q.m.map_or(*m, |g| vezes(m, &g)); let inf = q.infla; let chato: [bool; 3] = core::array::from_fn(|i| q.t[i] + 2.0 * inf < 0.001);
    let ponta: [[f32; 3]; 8] = core::array::from_fn(|n| { let r = aplica(&m, core::array::from_fn(|i| q.o[i] - inf + if n >> i & 1 == 1 { q.t[i] + 2.0 * inf } else { 0.0 })); [r[0], r[1], r[2]] });
    for (f, c) in CANTOS.iter().enumerate() {
        let u = q.uv[f]; let (l, a) = (u[2] - u[0], u[3] - u[1]); if l == 0.0 || a == 0.0 || (0..3).any(|i| chato[i] && i != [1, 1, 2, 2, 0, 0][f]) { continue; } let s = if brilha { 1.0 } else { SOMBRA[[1, 0, 2, 3, 4, 5][f]].max(0.55) * luz }; let k = cor(escurece(tinge, s)); let e = [0.02 * l.signum(), 0.02 * a.signum()];
        for q in c { let [x, y, z] = q.map(|v| v as f32); let s1 = match f { 3 => 1.0 - x, 4 => 1.0 - z, 5 => z, _ => x }; let t = if f < 2 { 1.0 - z } else { y }; v.push(Vert { p: ponta[(q[0] | q[1] << 1 | q[2] << 2) as usize], uv: [(pele[0] + (u[0] + e[0] + s1 * (l - 2.0 * e[0])) * pele[2]) / folha[0], (pele[1] + (u[1] + e[1] + t * (a - 2.0 * e[1])) * pele[3]) / folha[1]], c: k }); }
    }
}
/// Um desenho parado em faces soltas, para os blocos dos mods: os ossos já dobrados, cantos e pontos da folha.
pub(crate) fn faces(ossos: &[Osso]) -> Vec<crate::fnaf::Face> {
    let mut ms: Vec<Mat4> = Vec::new(); let mut v = Vec::new(); for o in ossos { let pai = ms.get(o.pai).copied().unwrap_or(UM); ms.push(vezes(&pai, &vezes(&move_por(o.p), &vezes(&giro(o.r), &move_por(o.p.map(|x| -x)))))); }
    let mut solto = Vec::new(); for (o, m) in ossos.iter().zip(&ms) { for q in &o.cubos { solto.clear(); cubo(q, m, [0.0, 0.0, 1.0, 1.0], [1.0; 2], 1.0, true, !0, &mut solto); v.extend(solto.chunks_exact(4).map(|c| crate::fnaf::Face { p: core::array::from_fn(|i| c[i].p), uv: core::array::from_fn(|i| c[i].uv) })); } } v
}
/// Pacote só com comportamento, para os testes que não podem trazer o do jogador.
#[cfg(test)]
pub fn de_teste(muda: impl Fn(&str, &mut Especie)) -> Mobs {
    let esp = NOMES.iter().enumerate().map(|(i, n)| { let mut e = Especie { nome: (*n).into(), variantes: 1, fases: [Some(Fase { larg: 0.6, alt: 0.9, vida: 10.0, vel: 0.25, ataque: 3.0, alcance: 16.0, escala: 1.0, familia: if (4..8).contains(&i) { 2 } else { 0 }, ..Default::default() }), None, None, None], saques: Vec::new(), corpo: Modelo::default() }; muda(n, &mut e); e }).collect();
    Mobs { cod: Vec::new(), esp, biomas: Default::default(), folha: [1.0; 2] }
}
#[cfg(test)]
mod testes {
    use super::*;
    /// `MOBS_PACOTE` e `MOBS_SAIDA`: escreve a malha de cada mob para `tools/ver_mobs.py`. Sem eles não faz nada.
    /// Com o pacote do FNaF saem as criaturas e depois os blocos; `MOBS_ESTADO` 1 é o susto e 2 o duto.
    #[test]
    fn malhas_do_pacote() {
        let (Ok(a), Ok(s)) = (std::env::var("MOBS_PACOTE"), std::env::var("MOBS_SAIDA")) else { return }; let d = std::fs::read(a).unwrap(); let mut o: Vec<u8> = Vec::new(); let bebe = std::env::var("MOBS_BEBE").is_ok(); let anda = std::env::var("MOBS_ANDA").is_ok(); let estado = std::env::var("MOBS_ESTADO").map_or(3.0, |v| v.parse().unwrap());
        let mut junta = |l: &[&Vec<Vert>]| { o.extend((l.iter().map(|v| v.len()).sum::<usize>() as u32).to_be_bytes()); for x in l.iter().flat_map(|v| v.iter()) { for f in x.p.iter().chain(&x.uv) { o.extend(f.to_be_bytes()); } o.extend(x.c.to_be_bytes()); } };
        let (cod, folha, esp, moveis); if d.starts_with(b"U3F1") { let (m, ..) = crate::fnaf::abre(&d).expect("o pacote não serve"); (cod, folha, esp, moveis) = (m.cod, m.folha, m.esp, m.moveis); } else { let (m, ..) = abre(&d).expect("o pacote não serve"); (cod, folha, esp, moveis) = (m.cod, m.folha, m.esp, Vec::new()); }
        for e_ in &esp {
            let mut e = Anima::default(); let (mut v, mut w) = (Vec::new(), Vec::new()); let f = e_.fases[usize::from(bebe && e_.fases[1].is_some())].as_ref().unwrap(); let k = f.escala.max(0.05) / 16.0;
            for i in 0..20 { v.clear(); w.clear(); let mut q: Dados = [0.0; NC]; q[C::LifeTime as usize] = 1.0 + i as f32 * 0.05; q[C::IsBaby as usize] = f32::from(u8::from(bebe)); q[C::IsOnGround as usize] = 1.0; q[C::IsAlive as usize] = 1.0; q[C::Health as usize] = f.vida; q[C::ModelScale as usize] = 1.0; q[C::Propriedade as usize] = 4.0; if matches!(e_.nome.as_str(), "slime" | "magma_cube") { q[C::Variant as usize] = 2.0; } if f.meio == 1 { q[C::IsInWater as usize] = 1.0; q[C::IsOnGround as usize] = 0.0; } if anda { q[C::IsMoving as usize] = 1.0; q[C::ModifiedMoveSpeed as usize] = 0.8; q[C::ModifiedDistanceMoved as usize] = i as f32 * 0.4; q[C::GroundSpeed as usize] = 2.0; }
                desenha(Fonte { cod: &cod, folha, esp: e_, minimo: 0.0 }, &mut q, &mut e, [0.0, estado], |s| vezes(&gira(1, core::f32::consts::PI), &vezes(&escala([-k * s[0], -k * s[1], k * s[2]]), &move_por([0.0, -24.0, 0.0]))), 1.0, !0, &mut v, &mut w); }
            junta(&[&v, &w]);
        }
        for m in &moveis { let v: Vec<Vert> = m.viradas(0).flat_map(|(p, uv, s)| core::array::from_fn::<Vert, 4, _>(|i| Vert { p: p[i].map(|v| v / 16.0), uv: [uv[i][0] / folha[0], uv[i][1] / folha[1]], c: cor(escurece(!0, s)) })).collect(); junta(&[&v]); }
        std::fs::write(s, o).unwrap();
    }
}
