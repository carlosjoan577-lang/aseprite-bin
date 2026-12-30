//! Biomas: nome, cores e a escolha pelos cinco valores do clima, no esquema público do Minecraft recente (temperatura, umidade, continente, erosão e estranheza).
pub const OCEANO: u8 = 0; pub const PLANICIE: u8 = 1; pub const DESERTO: u8 = 2; pub const VENTANIA: u8 = 3; pub const FLORESTA: u8 = 4; pub const TAIGA: u8 = 5; pub const PANTANO: u8 = 6; pub const RIO: u8 = 7; pub const OCEANO_GELADO: u8 = 10; pub const RIO_GELADO: u8 = 11; pub const NEVADO: u8 = 12; pub const PRAIA: u8 = 16; pub const SELVA: u8 = 21; pub const SELVA_RALA: u8 = 23; pub const OCEANO_FUNDO: u8 = 24; pub const COSTA_PEDRA: u8 = 25; pub const PRAIA_NEVADA: u8 = 26; pub const BETULAS: u8 = 27; pub const ESCURA: u8 = 29; pub const TAIGA_NEVADA: u8 = 30; pub const TAIGA_ANTIGA: u8 = 32; pub const VENTANIA_FLORESTA: u8 = 34; pub const SAVANA: u8 = 35; pub const SAVANA_ALTA: u8 = 36; pub const ARIDO: u8 = 37; pub const ARIDO_MATA: u8 = 38;
pub const MORNO: u8 = 44; pub const TEPIDO: u8 = 45; pub const FRIO: u8 = 46; pub const FLORIDA: u8 = 132; pub const BETULAS_ALTAS: u8 = 155; pub const SAVANA_VENTO: u8 = 163; pub const CAMPINA: u8 = 177; pub const ARVOREDO: u8 = 178; pub const ENCOSTA: u8 = 179; pub const RECORTADO: u8 = 180; pub const CONGELADO: u8 = 181; pub const PEDREGOSO: u8 = 182; pub const CEREJEIRAS: u8 = 192;
/// Nome, cor da grama, cor das folhas e cor da água. Os números são os da 1.12.2; os biomas mais novos usam os que ela deixou livres.
pub const fn bioma(b: u8) -> (&'static str, u32, u32, u32) {
    const A: u32 = 0x3F76E4;
    match b {
        OCEANO => ("Oceano", 0x8EB971, 0x71A74D, A), OCEANO_FUNDO => ("Oceano profundo", 0x8EB971, 0x71A74D, A), OCEANO_GELADO => ("Oceano congelado", 0x80B497, 0x60A17B, 0x3938C9), FRIO => ("Oceano frio", 0x8EB971, 0x71A74D, 0x3D57D6), TEPIDO => ("Oceano tépido", 0x8EB971, 0x71A74D, 0x45ADF2), MORNO => ("Oceano morno", 0x8EB971, 0x71A74D, 0x43D5EE),
        RIO => ("Rio", 0x8EB971, 0x71A74D, A), RIO_GELADO => ("Rio congelado", 0x80B497, 0x60A17B, 0x3938C9), PRAIA => ("Praia", 0x91BD59, 0x77AB2F, A), PRAIA_NEVADA => ("Praia nevada", 0x83B593, 0x64A278, 0x3D57D6), COSTA_PEDRA => ("Costa rochosa", 0x8AB689, 0x6DA36B, A),
        DESERTO => ("Deserto", 0xBFB755, 0xAEA42A, A), ARIDO => ("Terras áridas", 0x90814D, 0x9E814D, A), ARIDO_MATA => ("Terras áridas arborizadas", 0x90814D, 0x9E814D, A), SAVANA => ("Savana", 0xBFB755, 0xAEA42A, A), SAVANA_ALTA => ("Planalto da savana", 0xBFB755, 0xAEA42A, A), SAVANA_VENTO => ("Savana ventosa", 0xBFB755, 0xAEA42A, A),
        VENTANIA => ("Colinas ventosas", 0x8AB689, 0x6DA36B, A), VENTANIA_FLORESTA => ("Floresta ventosa", 0x8AB689, 0x6DA36B, A), FLORESTA => ("Floresta", 0x79C05A, 0x59AE30, A), FLORIDA => ("Floresta florida", 0x79C05A, 0x59AE30, A), BETULAS => ("Floresta de bétulas", 0x88BB67, 0x6BA941, A), BETULAS_ALTAS => ("Bétulas antigas", 0x88BB67, 0x6BA941, A), ESCURA => ("Floresta escura", 0x507A32, 0x59AE30, A),
        TAIGA => ("Taiga", 0x86B783, 0x68A464, A), TAIGA_ANTIGA => ("Taiga antiga", 0x86B87F, 0x68A55F, A), TAIGA_NEVADA => ("Taiga nevada", 0x80B497, 0x60A17B, 0x3D57D6), NEVADO => ("Planície nevada", 0x80B497, 0x60A17B, A), PANTANO => ("Pântano", 0x6A7039, 0x6A7039, 0x617B64), SELVA => ("Selva", 0x59C93C, 0x30BB0B, A), SELVA_RALA => ("Selva rala", 0x64C73F, 0x3EB80F, A),
        CAMPINA => ("Campina", 0x83BB6D, 0x63A948, 0x0E4ECF), CEREJEIRAS => ("Bosque de cerejeiras", 0xB6DB61, 0xB6DB61, 0x5DB7EF), ARVOREDO => ("Arvoredo", 0x80B497, 0x60A17B, A), ENCOSTA => ("Encosta nevada", 0x80B497, 0x60A17B, A), RECORTADO => ("Picos recortados", 0x80B497, 0x60A17B, A), CONGELADO => ("Picos congelados", 0x80B497, 0x60A17B, A), PEDREGOSO => ("Picos pedregosos", 0x9ABE4B, 0x82AC1E, A),
        200 => ("Cavernas exuberantes", 0x91BD59, 0x77AB2F, A), 201 => ("Cavernas de espeleotemas", 0x91BD59, 0x77AB2F, A), 202 => ("Escuridão profunda", 0x91BD59, 0x77AB2F, A), 203 => ("Cavernas de enxofre", 0x91BD59, 0x77AB2F, A), 204 => ("Cavernas de gelo", 0x80B497, 0x60A17B, 0x3938C9),
        _ => ("Planície", 0x91BD59, 0x77AB2F, A),
    }
}
/// Cor da neblina debaixo da água, a `water_fog_color` do Java.
pub const fn nevoa_na_agua(b: u8) -> u32 { match b { PANTANO => 0x23_2317, MORNO => 0x04_1F33, TEPIDO => 0x04_1633, CEREJEIRAS => 0x5D_B7EF, _ => 0x05_0533 } }
pub const fn mar(b: u8) -> bool { matches!(b, OCEANO | OCEANO_FUNDO | OCEANO_GELADO | FRIO | TEPIDO | MORNO) }
pub const fn rio(b: u8) -> bool { matches!(b, RIO | RIO_GELADO) }
pub const fn praia(b: u8) -> bool { matches!(b, PRAIA | PRAIA_NEVADA | COSTA_PEDRA) }
/// Altura a partir da qual neva em vez de chover; `None` onde nunca neva.
pub const fn neva(b: u8) -> Option<i32> {
    match b { NEVADO | TAIGA_NEVADA | ENCOSTA | ARVOREDO | RECORTADO | CONGELADO | PRAIA_NEVADA | RIO_GELADO | OCEANO_GELADO => Some(0), VENTANIA | VENTANIA_FLORESTA | COSTA_PEDRA => Some(118), TAIGA | TAIGA_ANTIGA => Some(150), CAMPINA | CEREJEIRAS | PEDREGOSO | DESERTO | ARIDO | ARIDO_MATA | SAVANA | SAVANA_ALTA | SAVANA_VENTO | SELVA | SELVA_RALA => None, _ => Some(200) }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Clima { pub t: f32, pub u: f32, pub c: f32, pub e: f32, pub w: f32 }
fn nivel(v: f32, l: &[f32]) -> usize { l.iter().filter(|x| v >= **x).count() }
impl Clima {
    /// Picos e vales: -1 no leito de um rio, 1 no alto da crista.
    pub fn pv(&self) -> f32 { 1.0 - (3.0 * self.w.abs() - 2.0).abs() }
    fn meio(&self, t: usize, u: usize) -> u8 {
        const M: [[u8; 5]; 5] = [[NEVADO, NEVADO, NEVADO, TAIGA_NEVADA, TAIGA], [PLANICIE, PLANICIE, FLORESTA, TAIGA, TAIGA_ANTIGA], [FLORIDA, PLANICIE, FLORESTA, BETULAS, ESCURA], [SAVANA, SAVANA, FLORESTA, SELVA, SELVA], [DESERTO; 5]];
        if self.w > 0.0 { match (t, u) { (0, 2) => return TAIGA_NEVADA, (2, 3) => return BETULAS_ALTAS, (3, 2) => return PLANICIE, (3, 3) => return SELVA_RALA, _ => {} } } M[t][u]
    }
    fn planalto(&self, t: usize, u: usize) -> u8 {
        const P: [[u8; 5]; 5] = [[NEVADO, NEVADO, NEVADO, TAIGA_NEVADA, TAIGA_NEVADA], [CAMPINA, CAMPINA, FLORESTA, TAIGA, TAIGA_ANTIGA], [CAMPINA, CAMPINA, CAMPINA, CAMPINA, ESCURA], [SAVANA_ALTA, SAVANA_ALTA, FLORESTA, FLORESTA, SELVA], [ARIDO, ARIDO, ARIDO, ARIDO_MATA, ARIDO_MATA]];
        if self.w > 0.0 { match (t, u) { (1, 0) | (2, 0 | 1) => return CEREJEIRAS, (1, 2 | 3) => return CAMPINA, (2, 2) => return FLORESTA, (2, 3) => return BETULAS, _ => {} } } P[t][u]
    }
    fn encosta(&self, t: usize, u: usize) -> u8 { if t < 3 { if u < 2 { ENCOSTA } else { ARVOREDO } } else { self.planalto(t, u) } }
    fn pico(&self, t: usize, u: usize) -> u8 { match t { 0..=2 => if self.w < 0.0 { RECORTADO } else { CONGELADO }, 3 => PEDREGOSO, _ => if u > 2 { ARIDO_MATA } else { ARIDO } } }
    fn vento(&self, t: usize, u: usize) -> u8 { match t { 0 | 1 => if u > 2 { VENTANIA_FLORESTA } else { VENTANIA }, 2 => if u > 2 { VENTANIA_FLORESTA } else { VENTANIA }, 3 => if self.w > 0.0 { SAVANA_VENTO } else { self.meio(t, u) }, _ => DESERTO } }
    /// O bioma de terra firme deste clima, para onde a altura desmente a água.
    pub fn no_seco(&self) -> u8 { let t = nivel(self.t, &[-0.45, -0.15, 0.2, 0.55]); let u = nivel(self.u, &[-0.35, -0.1, 0.1, 0.3]); self.meio(t, u) }
    pub fn bioma(&self) -> u8 {
        let t = nivel(self.t, &[-0.45, -0.15, 0.2, 0.55]); let u = nivel(self.u, &[-0.35, -0.1, 0.1, 0.3]); let e = nivel(self.e, &[-0.78, -0.375, -0.2225, 0.05, 0.45, 0.55]); let p = nivel(self.pv(), &[-0.85, -0.2, 0.2, 0.7]);
        if self.c < -0.455 { return [OCEANO_GELADO, FRIO, OCEANO_FUNDO, TEPIDO, MORNO][t]; } if self.c < -0.19 { return [OCEANO_GELADO, FRIO, OCEANO, TEPIDO, MORNO][t]; }
        let c = nivel(self.c, &[-0.11, 0.03, 0.3]); // costa, perto, meio, longe
        let quente = |v: u8| if t == 4 { if u > 2 { ARIDO_MATA } else { ARIDO } } else { v }; let rio = if t == 0 { RIO_GELADO } else { RIO }; let praia = match t { 0 => PRAIA_NEVADA, 4 => DESERTO, _ => PRAIA }; let brejo = e == 6 && (1..4).contains(&t) && c > 0;
        match p {
            0 => if c == 0 { if e < 2 { COSTA_PEDRA } else { rio } } else if brejo { PANTANO } else if e < 2 && c > 1 { quente(self.meio(t, u)) } else { rio },
            1 => if c == 0 { if e < 3 { COSTA_PEDRA } else { praia } } else if brejo { PANTANO } else if e < 2 { if t == 0 && c > 1 { self.encosta(t, u) } else { quente(self.meio(t, u)) } } else if e < 4 && c > 1 { quente(self.meio(t, u)) } else { self.meio(t, u) },
            2 => if c == 0 { if e < 3 { COSTA_PEDRA } else if e < 5 && self.w < 0.0 || e == 6 { praia } else { self.meio(t, u) } } else if brejo { PANTANO } else if e == 0 { self.encosta(t, u) } else if e == 1 { if c == 1 { quente(self.meio(t, u)) } else { self.encosta(t, u) } } else if e == 2 { if c == 3 { self.planalto(t, u) } else { quente(self.meio(t, u)) } } else if e == 3 { quente(self.meio(t, u)) } else if e == 5 && c > 0 { self.vento(t, u) } else { self.meio(t, u) },
            _ => { let alto = p == 4; if c == 0 { return if e == 5 { self.vento(t, u) } else { self.meio(t, u) }; }
                match e { 0 => if alto || c > 1 { self.pico(t, u) } else { self.encosta(t, u) }, 1 => if c == 1 { if alto { self.encosta(t, u) } else { quente(self.meio(t, u)) } } else if alto { self.pico(t, u) } else { self.encosta(t, u) }, 2 => if c == 1 { self.meio(t, u) } else { self.planalto(t, u) }, 3 => if c == 3 { self.planalto(t, u) } else { quente(self.meio(t, u)) }, 5 => self.vento(t, u), _ => self.meio(t, u) } }
        }
    }
}
fn curva(x: f32, p: &[(f32, f32)]) -> f32 { let n = p.iter().take_while(|q| q.0 <= x).count(); if n == 0 { return p[0].1; } if n == p.len() { return p[n - 1].1; } let (a, b) = (p[n - 1], p[n]); a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0) }
/// Altura do chão antes do ruído de volume, e quanto esse ruído pode mexer nela.
pub fn relevo(k: &Clima) -> (f32, f32) {
    let pv = k.pv(); let chao = curva(k.c, &[(-1.1, 26.0), (-0.6, 31.0), (-0.455, 37.0), (-0.3, 47.0), (-0.19, 56.0), (-0.15, 61.5), (-0.11, 64.0), (0.03, 66.0), (0.3, 71.0), (1.0, 78.0)]);
    let dentro = curva(k.c, &[(-0.19, 0.0), (-0.11, 0.3), (0.03, 0.62), (0.3, 1.0)]);
    let serra = curva(k.e, &[(-0.9, 128.0), (-0.7, 112.0), (-0.42, 80.0), (-0.33, 40.0), (-0.2, 27.0), (0.05, 13.0), (0.4, 7.0), (0.46, 26.0), (0.53, 26.0), (0.58, 3.0), (1.0, 2.0)]);
    let plato = curva(k.e, &[(-0.8, 16.0), (-0.4, 26.0), (-0.25, 24.0), (0.0, 10.0), (0.4, 3.0), (0.55, 0.0)]);
    let mut h = chao + dentro * (serra * curva(pv, &[(-0.85, 0.0), (-0.4, 0.1), (0.0, 0.3), (0.4, 0.58), (0.8, 0.9), (1.0, 1.0)]) + plato * curva(pv, &[(-0.85, 0.0), (-0.45, 0.65), (0.0, 1.0)]));
    // leito dos rios: some nos pântanos e no mar
    if k.c > -0.19 && k.e < 0.56 { let r = ((-0.72 - pv) / 0.2).clamp(0.0, 1.0); let r = r * r * (3.0 - 2.0 * r); let leito = 55.0f32.min(h); h += (leito - h) * r; }
    if k.e > 0.55 && k.c > -0.11 { let s = ((k.e - 0.55) / 0.06).clamp(0.0, 1.0); h += (62.1 + (h - 62.1) * 0.12 - h) * s; }
    let solto = curva(k.e, &[(-0.8, 24.0), (-0.375, 15.0), (-0.2, 8.0), (0.1, 5.0), (0.4, 3.5), (0.47, 24.0), (0.53, 24.0), (0.58, 2.2)]) * (0.25 + 0.75 * dentro) * curva(pv, &[(-0.95, 0.25), (-0.5, 0.6), (0.1, 1.0)]);
    (h, solto.max(1.8))
}
