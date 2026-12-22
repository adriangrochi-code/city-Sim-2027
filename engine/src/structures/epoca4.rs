//! Kit de vóxeles de la época 4, Art Déco y la Rambla (≈1930–1960): el chalet de barrio
//! jardín, la casa racionalista, la casa de apartamentos art déco de tres a seis plantas con la
//! esquina en ochava curva y balcones corridos, el edificio en altura de ocho a catorce plantas
//! con coronamiento escalonado y torre-mirador, el garaje, la fábrica de la industria nacional,
//! y los edificios de servicio: el gran edificio en altura (el hito de la avenida), el cine, la
//! estación de servicio, la estación de ómnibus y el hotel de la rambla. La rambla misma (paseo
//! costero con baranda, escalinatas, bancos y farolas, y su avenida) se dibuja en
//! `city::epocas::rambla`, con las piezas de este módulo.
//!
//! Vóxeles de diseño de 0,5 m; el frente (w = 0) da a la calle. Las fuentes y las marcas
//! [F]/[E] están en `docs/sistemas/arquitectura-epoca4.md`.

use super::casas;
use super::estilo::*;
use super::*;
use crate::buildings::{Edits, Rng};
use crate::palette::*;
use crate::terrain::TerrainGen;

/// Primer año de la época 4: el Crac de octubre de 1929 cierra la época 3; en 1930 la ciudad
/// celebra el Centenario de la Jura de la Constitución (el Estadio Centenario se inauguró el
/// 18 de julio de 1930 [F]).
pub const ANIO_ART_DECO: u16 = 1930;

/// Tipos del kit de la época 4 (`Estilo::e4`).
pub mod tipo4 {
    /// Chalet de barrio jardín: una o dos plantas, techo de teja, jardín al frente y cerco bajo.
    pub const CHALET: u8 = 1;
    /// Casa racionalista: cubos blancos, azotea, ventana corrida, baranda de caño y ojo de buey.
    pub const RACIONALISTA: u8 = 2;
    /// Casa de apartamentos art déco (tres a seis plantas), con ochava curva en la esquina.
    pub const APARTAMENTOS: u8 = 3;
    /// Edificio en altura (ocho a catorce plantas), coronamiento escalonado y torre-mirador.
    pub const ALTURA: u8 = 4;
    /// Garaje: portón grande, rampa y los autos adentro.
    pub const GARAJE: u8 = 5;
}

/// Revoques de la época (`docs/epocas/04-art-deco-rambla.md` §11): crema (#E8DCC0 ≈ cal hueso),
/// ocre claro, gris "símil piedra", amarillo pálido y blanco (racionalismo) [E: pesos].
const REVOQUES4: [(Mat, f32); 5] = [(CAL_HUESO, 0.34), (OCRE_CLARO, 0.2), (GRIS_PIEDRA, 0.2), (AMARILLO_PALIDO, 0.12), (CAL, 0.14)];

fn sortear(r: &mut Rng, v: &[(Mat, f32)]) -> Mat {
    let total: f32 = v.iter().map(|x| x.1).sum();
    let mut x = r.f() * total;
    for &(m, p) in v {
        if x < p {
            return m;
        }
        x -= p;
    }
    v[v.len() - 1].0
}

/// La parte de la época 4 del estilo (sobre lo que eligieron las épocas anteriores): la
/// tipología, los pisos, los colores y la ochava. `costa`: el solar mira a la rambla.
pub fn estilo4(e: &mut Estilo, ctx: &Contexto, r: &mut Rng, nivel: u8, alta: bool) {
    let x = r.f();
    let afueras = ctx.lugar >= 2;
    e.e4 = match (e.uso, nivel) {
        (Uso::Vivienda, 0 | 1) => if x < 0.62 { tipo4::CHALET } else { tipo4::RACIONALISTA },
        (Uso::Vivienda, 2) if afueras && !alta => if x < 0.55 { tipo4::CHALET } else { tipo4::RACIONALISTA },
        (Uso::Vivienda, 2) => tipo4::APARTAMENTOS,
        (Uso::Vivienda, _) if alta || ctx.costa || ctx.clase >= 3 => tipo4::ALTURA,
        (Uso::Vivienda, _) => tipo4::APARTAMENTOS,
        (Uso::Comercio, 2) if x < 0.2 && ctx.esquina == 0 => tipo4::GARAJE,
        (Uso::Comercio, l) if l >= 3 && (x < 0.45 || ctx.costa) => tipo4::ALTURA,
        (Uso::Comercio, _) => tipo4::APARTAMENTOS,
    };
    e.muro = sortear(r, &REVOQUES4);
    if e.e4 == tipo4::RACIONALISTA {
        e.muro = if r.f() < 0.7 { CAL } else { CAL_HUESO };
    }
    // Relieves y coronamientos en ocre claro, o blanco piedra sobre los revoques oscuros.
    e.moldura = match e.muro {
        CAL_HUESO | CAL | AMARILLO_PALIDO => OCRE_CLARO,
        _ => BLANCO_PIEDRA,
    };
    // Carpinterías en verde agua (≈ el cobre verde de la paleta), madera o hierro [E].
    e.carpinteria = match (e.seed >> 17) % 3 {
        0 => COBRE_VERDE,
        1 => WOOD_DARK,
        _ => HIERRO_FUNDIDO,
    };
    e.zocalo = Some(ROCK); // granito gris (#7D7A75)
    e.blanqueo = 1;
    e.caido = 0.0;
    e.tienda = u8::from(e.uso == Uso::Comercio);
    e.pisos = match e.e4 {
        tipo4::CHALET => if nivel >= 2 || x > 0.8 { 2 } else { 1 },
        tipo4::RACIONALISTA => if nivel >= 2 || r.f() < 0.4 { 2 } else { 1 },
        tipo4::APARTAMENTOS => match nivel {
            0..=1 => 2,
            2 => 3 + (r.f() * 2.0) as u8,
            _ => 5 + u8::from(r.f() < 0.5),
        },
        tipo4::ALTURA => {
            let base = if ctx.costa { 10 } else { 8 };
            base + (r.f() * 5.0) as u8
        }
        _ => 2,
    };
    // Balcón: 0 ninguno, 1 corrido macizo (con líneas horizontales), 2 corrido de caño [E].
    e.balcon = if e.e4 == tipo4::APARTAMENTOS || e.e4 == tipo4::ALTURA { if r.f() < 0.6 { 1 } else { 2 } } else { 0 };
    // Remate de la esquina o del frente: 0 cornisa, 1 coronamiento escalonado, 2 torre-mirador.
    e.remate = if e.e4 == tipo4::ALTURA { if r.f() < 0.55 { 2 } else { 1 } } else if e.e4 == tipo4::APARTAMENTOS && r.f() < 0.5 { 1 } else { 0 };
}

/// Nombre para la ficha de los tipos de la época 4.
pub fn nombre4(es: &Estilo) -> Option<String> {
    let comercio = if es.uso == Uso::Comercio { ", con comercio en la planta baja" } else { "" };
    Some(match es.e4 {
        tipo4::CHALET => format!("chalet de barrio jardín de {} planta{}", es.pisos, if es.pisos > 1 { "s" } else { "" }),
        tipo4::RACIONALISTA => "casa racionalista con ventana corrida".into(),
        tipo4::APARTAMENTOS => format!("casa de apartamentos art déco de {} plantas{}{comercio}", es.pisos + 1, if es.esquina > 0 { " con ochava curva" } else { "" }),
        tipo4::ALTURA => format!("edificio en altura de {} plantas{}{comercio}", es.pisos + 1, if es.remate == 2 { " con torre-mirador" } else { " con coronamiento escalonado" }),
        tipo4::GARAJE => "garaje art déco".into(),
        _ => return None,
    })
}

/// ¿Lo dibuja este módulo?
pub fn propio(es: &Estilo) -> bool {
    es.e4 != 0 && es.conventillo == 0
}

/// Dibuja una casa de un tipo de la época 4.
pub(super) fn construir4(t: &TerrainGen, e: &mut Edits, f: &Frame, es: &Estilo) -> Option<casas::Frente> {
    match es.e4 {
        tipo4::CHALET => chalet(t, e, f, es),
        tipo4::RACIONALISTA => racionalista(t, e, f, es),
        tipo4::GARAJE => garaje(t, e, f, es),
        _ => apartamentos(t, e, f, es),
    }
    None
}

// --- Piezas ---------------------------------------------------------------------------------

/// Planta con la esquina (u = 0, w = 0) redondeada con radio `r` (la ochava curva).
fn en_planta(u: i32, w: i32, u0: i32, u1: i32, w0: i32, w1: i32, r: i32) -> bool {
    if u < u0 || u >= u1 || w < w0 || w >= w1 {
        return false;
    }
    if r > 0 && u < u0 + r && w < w0 + r {
        let (cu, cw) = ((u0 + r) as f32, (w0 + r) as f32);
        let (du, dw) = (u as f32 + 0.5 - cu, w as f32 + 0.5 - cw);
        return du * du + dw * dw <= (r as f32) * (r as f32);
    }
    true
}

/// ¿El vóxel (u, w) de la planta está en la curva de la ochava?
fn en_curva(u: i32, w: i32, u0: i32, w0: i32, r: i32) -> bool {
    r > 0 && u < u0 + r && w < w0 + r
}

/// Cuerpo hueco con la planta de [`en_planta`]: el perímetro de y0 a y1.
#[allow(clippy::too_many_arguments)]
fn cuerpo(f: &Frame, e: &mut Edits, u0: i32, u1: i32, w0: i32, w1: i32, r: i32, y0: i32, y1: i32, m: Mat) {
    for w in w0..w1 {
        for u in u0..u1 {
            if !en_planta(u, w, u0, u1, w0, w1, r) {
                continue;
            }
            let borde = !(en_planta(u - 1, w, u0, u1, w0, w1, r) && en_planta(u + 1, w, u0, u1, w0, w1, r) && en_planta(u, w - 1, u0, u1, w0, w1, r) && en_planta(u, w + 1, u0, u1, w0, w1, r));
            if borde {
                f.fill(e, u, u + 1, y0, y1, w, w + 1, m);
            }
        }
    }
}

/// Losa con la planta de [`en_planta`] en `y`.
#[allow(clippy::too_many_arguments)]
fn losa(f: &Frame, e: &mut Edits, u0: i32, u1: i32, w0: i32, w1: i32, r: i32, y: i32, m: Mat) {
    for w in w0..w1 {
        for u in u0..u1 {
            if en_planta(u, w, u0, u1, w0, w1, r) {
                f.raw(e, u, y, w, m);
            }
        }
    }
}

/// Vóxeles del perímetro de la ochava curva (de afuera hacia adentro: `d` es la distancia
/// hacia afuera del muro, 0 = el muro).
fn anillo_curva(u0: i32, w0: i32, r: i32, d: i32) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    if r <= 0 {
        return out;
    }
    let (cu, cw) = ((u0 + r) as f32, (w0 + r) as f32);
    let (ri, re) = (r as f32 - 1.0 + d as f32, r as f32 + d as f32);
    for w in w0 - d - 1..w0 + r {
        for u in u0 - d - 1..u0 + r {
            let (du, dw) = (u as f32 + 0.5 - cu, w as f32 + 0.5 - cw);
            let q = (du * du + dw * dw).sqrt();
            if q > ri && q <= re && du <= 0.0 && dw <= 0.0 {
                out.push((u, w));
            }
        }
    }
    out
}

/// Relieve geométrico art déco: una franja de zigzag (o de dientes) en la moldura, a la altura
/// `y`, de u0 a u1 sobre el frente.
fn zigzag(f: &Frame, e: &mut Edits, u0: i32, u1: i32, y: i32, m: Mat) {
    for u in u0..u1 {
        let k = (u - u0).rem_euclid(4);
        let dy = if k < 2 { k } else { 3 - k };
        f.raw(e, u, y + dy, -1, m);
    }
}

// --- Casas de apartamentos y edificios en altura -------------------------------------------

/// Casa de apartamentos art déco y edificio en altura: planta baja de 4 m con zócalo de
/// granito (y comercio con vidrieras en la zona comercial), pisos de 3 m con ventanas entre
/// pilastras de relieve, balcones corridos (macizos con líneas horizontales o de caño), la
/// esquina en ochava curva con su ventana y su balcón curvos, franja de zigzag bajo la cornisa
/// y el remate: coronamiento escalonado o torre-mirador con su mástil. Detrás, el patio de luz y
/// el fondo con jardín.
fn apartamentos(t: &TerrainGen, e: &mut Edits, f0: &Frame, es: &Estilo) {
    let f = &casas::marco_esquina(f0, es);
    let (u0, u1, w0) = (0, f.width, 0);
    let alta = es.e4 == tipo4::ALTURA;
    let fd = if alta { 40 } else { 34 };
    let r = if es.esquina > 0 { 7 } else { 0 };
    let hpb = 8;
    let hp = 6;
    let pisos = es.pisos.max(1) as i32;
    let h = hpb + hp * pisos;
    let m = es.muro;
    let mo = es.moldura;
    f.foundation(t, e, u0, u1, w0, fd, ZOCALO);
    // Los dos últimos pisos del edificio en altura van retirados (el "escalonado" del volumen).
    let ret = if alta && pisos >= 8 { 2 } else { 0 };
    let h_ret = h - hp * ret;
    cuerpo(f, e, u0, u1, w0, fd, r, 0, h_ret, m);
    if ret > 0 {
        cuerpo(f, e, u0 + 2, u1 - 2, w0 + 4, fd - 2, r, h_ret, h, m);
        losa(f, e, u0, u1, w0, fd, r, h_ret, AZOTEA);
        // Baranda de la terraza del retiro.
        for (u, w) in (u0..u1).flat_map(|u| [(u, w0)]).chain((w0..fd).map(|w| (u0, w))) {
            if en_planta(u, w, u0, u1, w0, fd, r) {
                f.raw_fill(e, u, u + 1, h_ret + 1, h_ret + 3, w, w + 1, mo);
            }
        }
    }
    // Losas entre pisos (una franja detrás del frente, para que se lean de lejos).
    for p in 0..pisos {
        let y = hpb + hp * p;
        let (a, b) = if alta && p >= pisos - ret { (u0 + 3, u1 - 3) } else { (u0 + 1, u1 - 1) };
        f.fill(e, a, b, y, y + 1, w0 + 2, w0 + 4, AZOTEA);
    }
    // Planta baja: zócalo de granito, puerta del edificio con su marco, vidrieras.
    f.fill(e, u0 + r, u1, 0, 2, -1, 0, ROCK);
    let pu = if es.esquina > 0 { u1 - 7 } else { (u1 - u0) / 2 - 2 };
    opening(f, e, pu, pu + 4, 0, 6, 1, es.carpinteria);
    f.raw_fill(e, pu + 1, pu + 3, 1, 5, 1, 2, WINDOW);
    f.fill(e, pu - 1, pu + 5, 6, 7, -1, 0, mo);
    f.fill(e, pu - 1, pu, 0, 6, -1, 0, ROCK);
    f.fill(e, pu + 4, pu + 5, 0, 6, -1, 0, ROCK);
    if es.tienda > 0 {
        // Vidrieras grandes con la marquesina corrida (y el toldo, en detalles).
        let (a, b) = (u0 + r + 1, pu - 1);
        if b > a + 2 {
            opening(f, e, a, b, 1, 6, 1, WINDOW);
        }
        f.fill(e, u0 + r, u1, 6, 7, -2, 0, mo);
    } else {
        let mut u = u0 + r + 2;
        while u + 3 < pu - 1 {
            opening(f, e, u, u + 3, 2, 6, 1, WINDOW);
            u += 5;
        }
    }
    // Pisos: ventanas entre pilastras.
    let pil: Vec<i32> = {
        let mut v = vec![u0 + r, u1 - 1];
        let mut u = u0 + r + 6;
        while u < u1 - 4 {
            v.push(u);
            u += 6;
        }
        v.sort_unstable();
        v
    };
    for p in 0..pisos {
        let y = hpb + hp * p;
        let retirado = alta && p >= pisos - ret;
        if retirado {
            let g = f.sub(0, 4, f.width, f.depth, 0);
            let mut u = u0 + 4;
            while u + 4 < u1 - 2 {
                opening(&g, e, u, u + 4, y + 1, y + 5, 1, WINDOW);
                u += 6;
            }
            continue;
        }
        for k in 0..pil.len() - 1 {
            let (a, b) = (pil[k] + 1, pil[k + 1]);
            if b - a >= 3 {
                opening(f, e, a + 1, b - 1, y + 1, y + 5, 1, WINDOW);
                if es.carpinteria != HIERRO_FUNDIDO {
                    f.raw_fill(e, (a + b) / 2, (a + b) / 2 + 1, y + 1, y + 5, 1, 2, es.carpinteria);
                }
            }
        }
        // Balcones corridos en el frente.
        if es.balcon > 0 && p % if alta { 2 } else { 1 } == 0 {
            f.fill(e, u0 + r, u1, y, y + 1, -2, 0, mo);
            if es.balcon == 1 {
                f.fill(e, u0 + r, u1, y + 1, y + 3, -2, -1, m);
                f.raw_fill(e, u0 + r, u1, y + 2, y + 3, -3, -2, mo);
            } else {
                f.raw_fill(e, u0 + r, u1, y + 2, y + 3, -2, -1, HIERRO_FUNDIDO);
            }
        }
    }
    // Pilastras de relieve (sobresalen y suben más que la cornisa).
    for &u in &pil {
        f.fill(e, u, u + 1, hpb, h_ret + 2, -1, 0, mo);
    }
    // Franja de zigzag y cornisa.
    zigzag(f, e, u0 + r, u1, h_ret - 4, mo);
    f.fill(e, u0 + r, u1, h_ret - 1, h_ret, -1, 0, mo);
    f.fill(e, u0 + r, u1, h_ret, h_ret + 2, 0, 1, m);
    losa(f, e, u0, u1, w0, fd, r, h - 1, AZOTEA);
    // La esquina: fachada lateral, la curva vidriada y el balcón curvo.
    if es.esquina > 0 {
        let side = f.left_side();
        side.fill(e, r, fd, 0, 2, -1, 0, ROCK);
        for p in 0..pisos {
            let y = hpb + hp * p;
            if alta && p >= pisos - ret {
                continue;
            }
            let mut w = r + 2;
            while w + 4 < fd - 2 {
                opening(&side, e, w, w + 3, y + 1, y + 5, 1, WINDOW);
                w += 6;
            }
            if es.balcon > 0 && p % if alta { 2 } else { 1 } == 0 {
                side.fill(e, r, fd - 4, y, y + 1, -2, 0, mo);
                side.fill(e, r, fd - 4, y + 1, y + 3, -2, -1, if es.balcon == 1 { m } else { HIERRO_FUNDIDO });
            }
            // La ventana curva: el perímetro de la ochava vidriado en la banda de ventanas.
            for (u, w) in anillo_curva(u0, w0, r, 0) {
                f.raw_fill(e, u, u + 1, y + 1, y + 5, w, w + 1, WINDOW);
            }
            if es.balcon > 0 {
                for (u, w) in anillo_curva(u0, w0, r, 2) {
                    f.raw(e, u, y, w, mo);
                    f.raw(e, u, y + 1, w, if es.balcon == 1 { m } else { HIERRO_FUNDIDO });
                }
            }
        }
        // En la planta baja, la ochava: la entrada del comercio o una vidriera curva.
        for (u, w) in anillo_curva(u0, w0, r, 0) {
            f.raw_fill(e, u, u + 1, 1, 6, w, w + 1, if es.tienda > 0 { WINDOW } else { m });
        }
        for (u, w) in anillo_curva(u0, w0, r, 1) {
            f.raw(e, u, h_ret - 1, w, mo);
        }
        zigzag(&side, e, r, fd - 2, h_ret - 4, mo);
        side.fill(e, r, fd, h_ret - 1, h_ret, -1, 0, mo);
    }
    remate(f, e, es, u0, u1, fd, r, h);
    // Patio de luz y fondo con jardín.
    let w1 = (fd + 16).min(f.depth - 4);
    f.foundation(t, e, u0, u1, fd, w1, ZOCALO);
    let hf = hpb + hp * (pisos.min(4) - 1);
    ring(f, e, u0, u0 + 8, 0, hf, fd, w1, m);
    losa(f, e, u0, u0 + 8, fd, w1, 0, hf - 1, AZOTEA);
    f.surface(e, u0 + 8, u1, fd, w1, PLAZA);
    f.surface(e, u0, u1, w1, f.depth, GARDEN);
}

/// Remate del edificio: coronamiento escalonado en el medio del frente (o sobre la ochava), o
/// torre-mirador: un tambor sobre la esquina (o un prisma en el medio) con dos o tres cuerpos
/// que se achican, el mirador vidriado y el mástil [E].
#[allow(clippy::too_many_arguments)]
fn remate(f: &Frame, e: &mut Edits, es: &Estilo, u0: i32, u1: i32, fd: i32, r: i32, h: i32) {
    let (m, mo) = (es.muro, es.moldura);
    match es.remate {
        1 => {
            // Escalonado: tres escalones de 1,5 m que se angostan.
            let (c0, c1) = if r > 0 { (u0, u0 + r + 2) } else { ((u1 - u0) / 2 - 5, (u1 - u0) / 2 + 5) };
            for k in 0..3 {
                let (a, b) = (c0 + k * 2, c1 - k * 2);
                if b <= a {
                    break;
                }
                let y = h + k * 3;
                f.fill(e, a, b, y, y + 3, 0, 2, m);
                f.fill(e, a, b, y + 2, y + 3, -1, 0, mo);
            }
        }
        2 => {
            let pisos_t = 3;
            if r > 0 {
                let (cu, cw) = ((u0 + r) as f32, r as f32);
                let mut rad = r as f32 + 0.3;
                for k in 0..pisos_t {
                    let y = h + k * 5;
                    cylinder(f, e, cu, cw, rad, y, y + 5, m);
                    cylinder(f, e, cu, cw, rad + 0.6, y + 4, y + 5, mo);
                    // Ventanas del tambor.
                    for a in 0..8 {
                        let ang = a as f32 / 8.0 * std::f32::consts::TAU;
                        let (pu, pw) = (cu + ang.cos() * (rad - 0.5), cw + ang.sin() * (rad - 0.5));
                        f.raw_fill(e, pu as i32, pu as i32 + 1, y + 1, y + 4, pw as i32, pw as i32 + 1, WINDOW);
                    }
                    rad -= 1.3;
                }
                let y = h + pisos_t * 5;
                cylinder(f, e, cu, cw, rad.max(1.5), y, y + 2, mo);
                f.raw_fill(e, cu as i32, cu as i32 + 1, y + 2, y + 10, cw as i32, cw as i32 + 1, HIERRO_FUNDIDO);
            } else {
                let c = (u1 - u0) / 2;
                for k in 0..pisos_t {
                    let (a, b) = (c - 5 + k, c + 5 - k);
                    let y = h + k * 5;
                    casas::caja(f, e, a, b, y, y + 5, 3 + k, 13 - k, m);
                    f.fill(e, a, b, y + 4, y + 5, 2 + k, 3 + k, mo);
                    opening(&f.sub(0, 3 + k, f.width, f.depth, 0), e, a + 2, b - 2, y + 1, y + 4, 1, WINDOW);
                }
                let y = h + pisos_t * 5;
                f.fill(e, c - 1, c + 1, y, y + 2, 7, 9, mo);
                f.raw_fill(e, c, c + 1, y + 2, y + 10, 8, 9, HIERRO_FUNDIDO);
            }
        }
        _ => {}
    }
    let _ = fd;
}

// --- Casas de barrio jardín ---------------------------------------------------------------

/// Cerco bajo del jardín del frente: murito de 0,5 m con pilares y reja, y el portoncito.
fn cerco_bajo(f: &Frame, e: &mut Edits, es: &Estilo, u0: i32, u1: i32, gate: i32) {
    for u in u0..u1 {
        if (gate..gate + 3).contains(&u) {
            continue;
        }
        f.fill(e, u, u + 1, 0, 1, 0, 1, es.muro);
        if (u - u0) % 5 == 0 {
            f.fill(e, u, u + 1, 1, 3, 0, 1, es.muro);
        } else if es.hierro {
            f.raw(e, u, 2, 0, HIERRO_FUNDIDO);
        }
    }
}

/// Chalet de barrio jardín: retirado detrás de un jardín con cerco bajo; una o dos plantas de
/// revoque crema (o de ladrillo visto), techo de teja a cuatro aguas con alero, ventanas con
/// postigos, un porche con columnas, la chimenea y un árbol en el jardín [E].
fn chalet(t: &TerrainGen, e: &mut Edits, f: &Frame, es: &Estilo) {
    let ret = 10;
    let (u0, u1) = (2, f.width - 2);
    let (w0, w1) = (ret, ret + 24);
    let pisos = es.pisos.max(1) as i32;
    let h = 7 * pisos;
    let muro = if (es.seed >> 21) % 3 == 0 { BRICK } else { es.muro };
    f.surface(e, 0, f.width, 0, ret, GARDEN);
    f.surface(e, 9, 12, 0, ret, PLAZA); // caminito
    cerco_bajo(f, e, es, 0, f.width, 9);
    f.foundation(t, e, u0, u1, w0, w1, ZOCALO);
    casas::caja(f, e, u0, u1, 0, h, w0, w1, muro);
    f.fill(e, u0, u1, 0, 1, w0 - 1, w0, ROCK);
    for p in 0..pisos {
        let y = p * 7;
        let g = f.sub(0, w0, f.width, w1 - w0, 3);
        for u in [u0 + 2, u1 - 6] {
            opening(&g, e, u, u + 3, y + 2, y + 6, 1, WINDOW);
            g.raw_fill(e, u - 1, u, y + 2, y + 6, -1, 0, es.carpinteria);
            g.raw_fill(e, u + 3, u + 4, y + 2, y + 6, -1, 0, es.carpinteria);
        }
        if p > 0 {
            f.fill(e, u0 + 1, u1 - 1, y, y + 1, w0 + 1, w1 - 1, AZOTEA);
        }
    }
    // Porche con dos columnas y la puerta.
    let g = f.sub(0, w0, f.width, w1 - w0, 4);
    opening(&g, e, 10, 13, 0, 6, 1, es.carpinteria);
    g.fill(e, 8, 15, 6, 7, -4, 0, TILE);
    for u in [8, 14] {
        g.fill(e, u, u + 1, 0, 6, -4, -3, es.muro);
    }
    // Techo de teja a cuatro aguas (con alero de medio metro).
    for k in 0..7 {
        let (a, b, c, d) = (u0 - 1 + k, u1 + 1 - k, w0 - 1 + k, w1 + 1 - k);
        if b <= a || d <= c {
            break;
        }
        f.fill(e, a, b, h + k, h + k + 1, c, c + 1, TILE);
        f.fill(e, a, b, h + k, h + k + 1, d - 1, d, TILE);
        f.fill(e, a, a + 1, h + k, h + k + 1, c, d, TILE);
        f.fill(e, b - 1, b, h + k, h + k + 1, c, d, TILE);
    }
    chimney(f, e, u1 - 5, w0 + 14, h, h + 8);
    // Árbol del jardín y el fondo.
    let (au, aw) = if (es.seed >> 9) & 1 == 0 { (4, 4) } else { (f.width - 5, 4) };
    f.raw_fill(e, au, au + 1, 0, 6, aw, aw + 1, TRUNK);
    f.raw_fill(e, au - 2, au + 3, 5, 9, aw - 2, aw + 3, LEAF);
    f.surface(e, 0, f.width, w1, f.depth, GARDEN);
}

/// Casa racionalista: dos cubos blancos encastrados, azotea con baranda de caño, ventana
/// corrida, la esquina de un cubo redondeada, el ojo de buey y la escalera exterior del estilo
/// "barco"; jardín al frente con cerco bajo [E].
fn racionalista(t: &TerrainGen, e: &mut Edits, f: &Frame, es: &Estilo) {
    let ret = 8;
    let pisos = es.pisos.max(1) as i32;
    let h = 6 * pisos + 1;
    f.surface(e, 0, f.width, 0, ret, GARDEN);
    f.surface(e, 16, 19, 0, ret, PLAZA);
    cerco_bajo(f, e, es, 0, f.width, 16);
    // Cubo grande (con la esquina redondeada) y cubo bajo al costado.
    let (u0, u1, w0, w1) = (1, 15, ret, ret + 22);
    f.foundation(t, e, 0, f.width - 1, w0, w1, ZOCALO);
    cuerpo(f, e, u0, u1, w0, w1, 5, 0, h, es.muro);
    losa(f, e, u0, u1, w0, w1, 5, h - 1, AZOTEA);
    for p in 0..pisos {
        let y = p * 6;
        // Ventana corrida en el frente y la curva.
        let g = f.sub(0, w0, f.width, w1 - w0, 5);
        opening(&g, e, u0 + 5, u1 - 1, y + 2, y + 5, 1, WINDOW);
        for (u, w) in anillo_curva(u0, w0, 5, 0) {
            f.raw_fill(e, u, u + 1, y + 2, y + 5, w, w + 1, WINDOW);
        }
        f.fill(e, u0 + 5, u1, y + 1, y + 2, w0 - 1, w0, es.moldura);
        if p > 0 {
            f.fill(e, u0 + 1, u1 - 1, y, y + 1, w0 + 1, w1 - 1, AZOTEA);
        }
    }
    // Baranda de caño en la azotea.
    for u in u0 + 5..u1 {
        f.raw(e, u, h + 2, w0, HIERRO_FUNDIDO);
    }
    for w in w0 + 5..w1 {
        f.raw(e, u0, h + 2, w, HIERRO_FUNDIDO);
    }
    for (u, w) in anillo_curva(u0, w0, 5, 0) {
        f.raw(e, u, h + 2, w, HIERRO_FUNDIDO);
    }
    // Cubo bajo con la entrada y el ojo de buey.
    let (b0, b1) = (15, f.width - 1);
    casas::caja(f, e, b0, b1, 0, 7, w0 + 2, w0 + 16, es.muro);
    f.fill(e, b0, b1, 6, 7, w0 + 3, w0 + 15, AZOTEA);
    let g = f.sub(0, w0 + 2, f.width, 14, 6);
    opening(&g, e, b0 + 2, b0 + 5, 0, 5, 1, es.carpinteria);
    g.fill(e, b0 + 1, b1, 5, 6, -2, 0, es.muro); // alero de la entrada
    g.raw_fill(e, b1 - 3, b1 - 1, 2, 4, 0, 1, WINDOW); // ojo de buey
    // Escalera exterior a la azotea.
    for k in 0..6 {
        f.raw(e, b1 - 1, k + 1, w0 + 16 + k, es.muro);
    }
    f.surface(e, 0, f.width, w1, f.depth, GARDEN);
}

/// Garaje art déco: fachada de dos plantas con el portón grande en el medio, las letras sobre
/// él y las pilastras escalonadas; adentro, la planta libre con los autos estacionados [E].
fn garaje(t: &TerrainGen, e: &mut Edits, f: &Frame, es: &Estilo) {
    let (u0, u1, w0, w1) = (0, f.width, 0, 56);
    let h = 14;
    f.foundation(t, e, u0, u1, w0, w1, ZOCALO);
    casas::caja(f, e, u0, u1, 0, h, w0, w1, es.muro);
    f.fill(e, u0 + 1, u1 - 1, h - 1, h, w0 + 1, w1 - 1, AZOTEA);
    f.surface(e, u0 + 1, u1 - 1, w0, w1, ASFALTO);
    // Portón y oficina.
    opening(f, e, 5, 19, 0, 9, 2, AIR);
    f.clear(e, 5, 19, 0, 9, 0, 3);
    f.fill(e, 4, 20, 9, 10, -1, 0, es.moldura);
    f.fill(e, 6, 18, 10, 12, -1, 0, es.moldura); // letrero con las letras en relieve
    for u in (7..17).step_by(2) {
        f.raw(e, u, 11, -2, HIERRO_FUNDIDO);
    }
    for u in [1, 2] {
        opening(f, e, u, u + 2, 2, 7, 1, WINDOW);
    }
    // Pilastras escalonadas a los lados.
    for (a, k) in [(0, 0), (u1 - 2, 1)] {
        let _ = k;
        f.fill(e, a, a + 2, 0, h + 4, -1, 0, es.moldura);
        f.fill(e, a, a + 2, h + 4, h + 5, 0, 1, es.moldura);
    }
    f.fill(e, 4, 20, h, h + 2, 0, 1, es.muro);
    // Ventanas altas de la planta de arriba.
    for u in [5, 10, 15] {
        opening(f, e, u, u + 3, 11, 13, 1, WINDOW);
    }
    f.fill(e, u0, u1, 0, 2, -1, 0, ROCK);
    // Autos estacionados adentro (modelos de detalle).
    for (k, w) in [16.0, 30.0, 44.0].into_iter().enumerate() {
        f.detalle(e, crate::detalle::Id::Auto, 7.0, 0.0, w, std::f32::consts::FRAC_PI_2, es.seed as u32 ^ k as u32);
        f.detalle(e, crate::detalle::Id::Auto, 17.0, 0.0, w + 4.0, -std::f32::consts::FRAC_PI_2, es.seed as u32 ^ (k as u32 + 7));
    }
    f.surface(e, u0, u1, w1, f.depth, DIRT);
}

/// Detalles de la época 4 sobre una casa ya dibujada: toldos y letreros de los comercios,
/// macetas en los balcones.
pub fn detalles4(e: &mut Edits, f0: &Frame, es: &Estilo) {
    if es.e4 == 0 || !Frame::con_detalles(e) {
        return;
    }
    let f = casas::marco_esquina(f0, es);
    if es.tienda > 0 && matches!(es.e4, tipo4::APARTAMENTOS | tipo4::ALTURA) {
        let u = if es.esquina > 0 { 12.0 } else { 6.0 };
        f.detalle(e, crate::detalle::Id::Toldo, u, 5.6, -2.0, 0.0, es.seed as u32 ^ 0x4D0);
        f.detalle(e, crate::detalle::Id::Letrero, u + 2.0, 7.2, -2.3, 0.0, es.seed as u32 ^ 0x4D1);
    }
    if es.balcon == 1 && es.e4 == tipo4::APARTAMENTOS {
        for p in 0..es.pisos as i32 {
            if (es.seed >> (p + 3)) & 1 == 1 {
                f.detalle(e, crate::detalle::Id::Maceta, 14.5, (8 + 6 * p) as f32 + 1.0, -1.5, 0.0, es.seed as u32 ^ p as u32);
            }
        }
    }
}

// --- Industria ------------------------------------------------------------------------------

/// Fábrica de la industria nacional (textiles, alimentos, metalurgia liviana; ver
/// `docs/epocas/04-art-deco-rambla.md` §4.1): nave de hormigón y ladrillo con ventanas corridas
/// de hierro, la oficina racionalista al frente con letras y la esquina redonda, el tanque de
/// agua elevado y la chimenea de hormigón [E]. Para un solar industrial (24 × 76).
pub fn fabrica_nacional(t: &TerrainGen, e: &mut Edits, f: &Frame) {
    let (u0, u1, w0, w1) = (1, 23, 10, 64);
    let h = 13;
    f.foundation(t, e, 0, f.width, 0, w1, STONE);
    ring(f, e, u0, u1, 0, h, w0, w1, BRICK);
    f.fill(e, u0 + 1, u1 - 1, h - 1, h, w0 + 1, w1 - 1, GRIS_PIEDRA_SUCIA);
    for side in [f.left_side(), f.right_side()] {
        let mut w = w0 + 2;
        while w + 6 < w1 {
            opening(&side, e, w, w + 6, 6, 10, 0, WINDOW);
            w += 8;
        }
        side.fill(e, w0, w1, h, h + 1, -1, 0, GRIS_PIEDRA);
    }
    // Oficina al frente, racionalista, con la esquina redonda y la ventana corrida.
    cuerpo(f, e, 0, 18, 0, w0, 4, 0, 9, CAL_HUESO);
    losa(f, e, 0, 18, 0, w0, 4, 8, AZOTEA);
    opening(f, e, 4, 16, 4, 7, 1, WINDOW);
    for (u, w) in anillo_curva(0, 0, 4, 0) {
        f.raw_fill(e, u, u + 1, 4, 7, w, w + 1, WINDOW);
    }
    f.fill(e, 4, 18, 9, 11, 0, 1, CAL_HUESO);
    for u in (5..17).step_by(2) {
        f.raw(e, u, 10, -1, HIERRO_FUNDIDO); // las letras
    }
    opening(f, e, 19, 23, 0, 8, 0, WOOD_DARK);
    // Tanque de agua elevado sobre cuatro patas.
    for (u, w) in [(4, 66), (9, 66), (4, 71), (9, 71)] {
        f.raw_fill(e, u, u + 1, 0, 18, w, w + 1, GRIS_PIEDRA);
    }
    cylinder(f, e, 7.0, 69.0, 3.4, 18, 24, GRIS_PIEDRA);
    cylinder(f, e, 7.0, 69.0, 3.6, 24, 25, GRIS_PIEDRA_SUCIA);
    // Chimenea de hormigón.
    cylinder(f, e, 18.0, 69.0, 1.8, 0, 50, GRIS_PIEDRA);
    cylinder(f, e, 18.0, 69.0, 2.1, 48, 50, GRIS_PIEDRA_SUCIA);
    f.surface(e, 0, f.width, w1, f.depth, ASFALTO);
}

// --- Servicios ------------------------------------------------------------------------------

/// Gran edificio en altura de la avenida (el hito de la época; en Montevideo, el Palacio Salvo
/// de Mario Palanti, inaugurado el 12 de octubre de 1928 con 101 m, fue el más alto de
/// Latinoamérica hasta 1934 [F]; este es uno propio, de la misma familia): basamento de once
/// plantas con galería comercial y balcones, la torre de otras catorce plantas que se achica en
/// tres cuerpos, el templete octogonal y el faro en la punta (de noche se ve desde el río).
/// Marco: 60 × 80 (30 × 40 m); unos 90 m hasta el faro y 94 m con el mástil.
pub fn gran_edificio(t: &TerrainGen, e: &mut Edits, f: &Frame) {
    let (m, mo) = (CAL_HUESO, OCRE_CLARO);
    let (u0, u1, w0, w1) = (2, 58, 2, 60);
    f.surface(e, 0, f.width, 0, f.depth, PLAZA);
    f.foundation(t, e, u0, u1, w0, w1, STONE);
    let hpb = 10;
    let hp = 6;
    let pb = 11; // plantas del basamento sobre la baja
    let hb = hpb + hp * pb;
    casas::caja(f, e, u0, u1, 0, hb, w0, w1, m);
    // Galería comercial en la planta baja: arcos sobre la vereda.
    f.fill(e, u0, u1, 0, 3, w0 - 1, w0, ROCK);
    let mut u = u0 + 2;
    while u + 5 < u1 - 1 {
        arch(f, e, u, u + 5, 0, 8, w0, w0 + 2);
        f.raw_fill(e, u, u + 5, 0, 7, w0 + 2, w0 + 3, WINDOW);
        u += 7;
    }
    f.fill(e, u0, u1, hpb - 1, hpb, w0 - 2, w0, mo);
    // Pisos del basamento: ventanas pareadas y balcones cada dos pisos; el frente del medio
    // avanza con el cuerpo de la torre.
    let fr = f.sub(0, w0, f.width, w1 - w0, 11);
    for p in 0..pb {
        let y = hpb + hp * p;
        let mut u = u0 + 3;
        while u + 3 < u1 - 2 {
            opening(&fr, e, u, u + 3, y + 1, y + 5, 1, WINDOW);
            u += 5;
        }
        if p % 2 == 1 {
            fr.fill(e, u0 + 2, u1 - 2, y, y + 1, -2, 0, mo);
            fr.raw_fill(e, u0 + 2, u1 - 2, y + 1, y + 2, -2, -1, HIERRO_FUNDIDO);
        }
        for side in [f.left_side(), f.right_side()] {
            let s = side.sub(w0, 0, side.width, side.depth, 3);
            let mut w = 3;
            while w + 3 < w1 - w0 - 2 {
                opening(&s, e, w, w + 3, y + 1, y + 5, 1, WINDOW);
                w += 6;
            }
        }
    }
    for &u in &[u0, u0 + 14, u1 - 15, u1 - 1] {
        fr.fill(e, u, u + 1, hpb, hb + 3, -1, 0, mo);
    }
    fr.fill(e, u0, u1, hb - 1, hb, -2, 0, mo);
    zigzag(&fr, e, u0, u1, hb - 5, mo);
    f.fill(e, u0 + 1, u1 - 1, hb - 1, hb, w0 + 1, w1 - 1, AZOTEA);
    // Cúpulas de las esquinas del basamento.
    for (cu, cw) in [(u0 as f32 + 4.0, w0 as f32 + 4.0), (u1 as f32 - 4.0, w0 as f32 + 4.0)] {
        cylinder(f, e, cu, cw, 3.5, hb, hb + 5, m);
        dome(f, e, cu, cw, 3.5, hb + 5, COBRE_VERDE);
    }
    // La torre, en tres cuerpos que se achican.
    let (tc_u, tc_w) = (30, 24);
    let mut y = hb;
    for (k, (half, pisos)) in [(12, 7), (9, 5), (7, 2)].into_iter().enumerate() {
        let (a, b, c, d) = (tc_u - half, tc_u + half, tc_w - half, tc_w + half);
        let alto = hp * pisos;
        casas::caja(f, e, a, b, y, y + alto, c, d, m);
        let tf = f.sub(0, c, f.width, d - c, 20 + k as u64);
        for p in 0..pisos {
            let yy = y + hp * p;
            let mut u = a + 2;
            while u + 2 < b - 1 {
                opening(&tf, e, u, u + 2, yy + 1, yy + 5, 1, WINDOW);
                u += 4;
            }
            // Ventanas de los costados de la torre (en las caras u = a y u = b − 1).
            let mut w = c + 2;
            while w + 2 < d - 1 {
                for uu in [a, b - 1] {
                    f.raw_fill(e, uu, uu + 1, yy + 1, yy + 5, w, w + 2, WINDOW);
                }
                w += 4;
            }
        }
        for &u in &[a, b - 1] {
            tf.fill(e, u, u + 1, y, y + alto + 2, -1, 0, mo);
        }
        f.fill(e, a - 1, b + 1, y + alto, y + alto + 1, c - 1, d + 1, mo);
        f.fill(e, a, b, y + alto, y + alto + 1, c, d, AZOTEA);
        y += alto + 1;
    }
    // Templete octogonal con columnas, la cúpula y el faro.
    let (cu, cw) = (tc_u as f32, tc_w as f32);
    for a in 0..8 {
        let ang = a as f32 / 8.0 * std::f32::consts::TAU;
        let (pu, pw) = (cu + ang.cos() * 4.5, cw + ang.sin() * 4.5);
        f.raw_fill(e, pu as i32, pu as i32 + 1, y, y + 8, pw as i32, pw as i32 + 1, m);
    }
    cylinder(f, e, cu, cw, 5.2, y + 8, y + 9, mo);
    dome(f, e, cu, cw, 4.6, y + 9, COBRE_VERDE);
    let yf = y + 13;
    f.raw_fill(e, tc_u - 1, tc_u + 1, yf, yf + 3, tc_w - 1, tc_w + 1, HIERRO_FUNDIDO);
    f.raw_fill(e, tc_u - 1, tc_u + 1, yf + 3, yf + 5, tc_w - 1, tc_w + 1, LUZ_GAS); // el faro
    f.raw_fill(e, tc_u, tc_u + 1, yf + 5, yf + 12, tc_w, tc_w + 1, HIERRO_FUNDIDO);
}

/// Alto del faro del gran edificio sobre su base (vóxeles de diseño): para la luz de noche.
pub const ALTO_FARO: i32 = 10 + 6 * 11 + (6 * 7 + 1) + (6 * 5 + 1) + (6 * 2 + 1) + 13 + 4;

/// Cine (la época de los grandes cines del centro): fachada art déco de 14 m con el cartel
/// vertical luminoso, la marquesina corrida con el borde de lamparitas, las puertas de vidrio y
/// la sala alta detrás, con las salidas laterales. Marco: 40 × 72 (20 × 36 m) [E].
pub fn cine(t: &TerrainGen, e: &mut Edits, f: &Frame) {
    let (m, mo) = (CAL_HUESO, OCRE_CLARO);
    let (u0, u1, w0, w1) = (1, 39, 2, 70);
    let h = 28;
    f.surface(e, 0, f.width, 0, w0, PLAZA);
    f.foundation(t, e, u0, u1, w0, w1, STONE);
    casas::caja(f, e, u0, u1, 0, h, w0, w0 + 12, m);
    casas::caja(f, e, u0 + 1, u1 - 1, 0, h - 4, w0 + 12, w1, GRIS_PIEDRA);
    f.fill(e, u0 + 2, u1 - 2, h - 5, h - 4, w0 + 12, w1 - 1, AZOTEA);
    f.fill(e, u0 + 1, u1 - 1, h - 1, h, w0 + 1, w0 + 11, AZOTEA);
    let fr = f.sub(0, w0, f.width, w1 - w0, 9);
    // Puertas de vidrio y la boletería.
    fr.fill(e, u0, u1, 0, 2, -1, 0, ROCK);
    opening(&fr, e, 8, 32, 0, 7, 1, WINDOW);
    for u in (8..32).step_by(4) {
        fr.raw_fill(e, u, u + 1, 0, 7, 1, 2, HIERRO_FUNDIDO);
    }
    // Marquesina con las lamparitas.
    fr.fill(e, u0, u1, 8, 9, -6, 0, mo);
    for u in u0..u1 {
        if u % 2 == 0 {
            fr.raw(e, u, 7, -6, LUZ_GAS);
        }
    }
    fr.fill(e, u0, u1, 9, 11, -6, -5, m); // el frente de la marquesina (las carteleras)
    // Ventanales verticales entre pilastras y el remate escalonado.
    for u in [5, 11, 27, 33] {
        opening(&fr, e, u, u + 2, 12, 24, 1, WINDOW);
    }
    for u in [u0, 9, 30, u1 - 1] {
        fr.fill(e, u, u + 1, 9, h + 3, -1, 0, mo);
    }
    for k in 0..3 {
        let (a, b) = (14 + k * 2, 26 - k * 2);
        fr.fill(e, a, b, h + k * 2, h + k * 2 + 2, 0, 2, m);
        fr.fill(e, a, b, h + k * 2 + 1, h + k * 2 + 2, -1, 0, mo);
    }
    zigzag(&fr, e, u0, u1, h - 4, mo);
    // El cartel vertical luminoso (la "lámina" que sale de la fachada) con las lamparitas.
    let (cu0, cu1) = (19, 21);
    fr.fill(e, cu0, cu1, 11, h + 8, -4, -1, CAL);
    for y in 11..h + 8 {
        if y % 2 == 0 {
            fr.raw(e, cu0 - 1, y, -3, LUZ_GAS);
            fr.raw(e, cu1, y, -3, LUZ_GAS);
        }
    }
    for y in (13..h + 6).step_by(4) {
        fr.raw_fill(e, cu0, cu1, y, y + 2, -5, -4, CEIBO_FLOR); // las letras rojas
    }
    // Salidas laterales.
    for side in [f.left_side(), f.right_side()] {
        for w in [30, 50] {
            opening(&side, e, w, w + 3, 0, 6, 1, WOOD_DARK);
        }
    }
}

/// Estación de servicio (la ANCAP se crea el 15 de octubre de 1931, ley 8.764, con el monopolio
/// de los combustibles [F]): la marquesina racionalista volada sobre columnas finas con el frente
/// curvo, tres surtidores en la isla, la oficina con la ventana corrida, el lavadero y el cartel
/// alto. Marco: 40 × 40 [E].
pub fn estacion_servicio(t: &TerrainGen, e: &mut Edits, f: &Frame) {
    f.surface(e, 0, f.width, 0, f.depth, ASFALTO);
    f.foundation(t, e, 0, f.width, 0, f.depth, STONE);
    // Isla y surtidores.
    f.fill(e, 8, 32, 0, 1, 12, 15, GRIS_PIEDRA);
    for u in [11, 19, 27] {
        f.raw_fill(e, u, u + 2, 1, 4, 13, 14, CEIBO_FLOR);
        f.raw_fill(e, u, u + 2, 4, 5, 13, 14, CAL);
        f.raw(e, u, 3, 12, HIERRO_FUNDIDO);
        f.detalle(e, crate::detalle::Id::Surtidor, u as f32 + 1.0, 1.0, 13.5, 0.0, u as u32);
    }
    // Marquesina: losa volada sobre dos columnas, el frente curvo.
    for u in [12, 28] {
        f.raw_fill(e, u, u + 1, 1, 10, 13, 14, GRIS_PIEDRA);
    }
    for w in 6..22 {
        for u in 4..36 {
            let du = if u < 10 { 10 - u } else if u > 29 { u - 29 } else { 0 };
            let dw = if w < 10 { 10 - w } else { 0 };
            if du * du + dw * dw <= 36 {
                f.raw(e, u, 10, w, CAL);
            }
        }
    }
    for u in 4..36 {
        f.raw(e, u, 11, 13, COBRE_VERDE);
    }
    // Oficina con la ventana corrida y el lavadero.
    let (u0, u1, w0, w1) = (4, 26, 26, 38);
    cuerpo(f, e, u0, u1, w0, w1, 4, 0, 8, CAL);
    losa(f, e, u0, u1, w0, w1, 4, 7, AZOTEA);
    let g = f.sub(0, w0, f.width, w1 - w0, 3);
    opening(&g, e, u0 + 4, u1 - 6, 3, 6, 1, WINDOW);
    opening(&g, e, u1 - 5, u1 - 2, 0, 6, 1, COBRE_VERDE);
    casas::caja(f, e, 27, 38, 0, 9, w0, w1, GRIS_PIEDRA);
    opening(&g, e, 28, 37, 0, 7, 1, AIR);
    // El cartel alto.
    f.raw_fill(e, 36, 37, 0, 16, 4, 5, HIERRO_FUNDIDO);
    f.raw_fill(e, 34, 39, 16, 20, 4, 5, CAL);
    f.raw_fill(e, 35, 38, 17, 19, 3, 4, COBRE_VERDE);
}

/// Estación de ómnibus (en Montevideo, CUTCSA empieza a operar el 14 de agosto de 1937 [F]):
/// el edificio racionalista con el reloj y la ventana corrida, el andén cubierto por una losa
/// curva sobre columnas y cuatro dársenas de asfalto. Marco: 60 × 50 [E].
pub fn estacion_omnibus(t: &TerrainGen, e: &mut Edits, f: &Frame) {
    f.surface(e, 0, f.width, 0, f.depth, ASFALTO);
    f.foundation(t, e, 0, f.width, 0, f.depth, STONE);
    let (u0, u1, w0, w1) = (2, 58, 2, 14);
    cuerpo(f, e, u0, u1, w0, w1, 5, 0, 12, CAL_HUESO);
    losa(f, e, u0, u1, w0, w1, 5, 11, AZOTEA);
    let g = f.sub(0, w0, f.width, w1 - w0, 5);
    opening(&g, e, u0 + 6, u1 - 2, 6, 10, 1, WINDOW);
    opening(&g, e, 24, 36, 0, 5, 1, WINDOW);
    for (u, w) in anillo_curva(u0, w0, 5, 0) {
        f.raw_fill(e, u, u + 1, 6, 10, w, w + 1, WINDOW);
    }
    // La torrecita del reloj.
    casas::caja(f, e, 27, 33, 12, 20, 4, 10, CAL_HUESO);
    g.raw_fill(e, 28, 32, 15, 19, 1, 2, CAL);
    g.raw(e, 30, 17, 0, HIERRO_FUNDIDO);
    // El andén cubierto.
    f.fill(e, u0, u1, 0, 1, 16, 20, GRIS_PIEDRA);
    for u in (u0..u1).step_by(8) {
        f.raw_fill(e, u, u + 1, 1, 9, 19, 20, GRIS_PIEDRA);
    }
    for w in 14..30 {
        let y = 9 + ((w - 14) as f32 * 0.15) as i32;
        f.raw_fill(e, u0, u1, y, y + 1, w, w + 1, CAL);
    }
    // Las dársenas: líneas pintadas.
    for u in [12, 26, 40, 54] {
        f.raw_fill(e, u, u + 1, -1, 0, 22, 46, CAL);
    }
}

/// Hotel de la rambla: frente al río, seis plantas racionalistas con balcones corridos curvos
/// en las puntas, la torre del letrero, el toldo de la terraza y la confitería en la planta
/// baja. Marco: 60 × 40 [E].
pub fn hotel_rambla(t: &TerrainGen, e: &mut Edits, f: &Frame) {
    let (m, mo) = (CAL, COBRE_VERDE);
    let (u0, u1, w0, w1) = (2, 58, 4, 30);
    f.surface(e, 0, f.width, 0, f.depth, PLAZA);
    f.foundation(t, e, u0, u1, w0, w1, STONE);
    let r = 6;
    let pisos = 6;
    let hpb = 9;
    let hp = 6;
    let h = hpb + hp * pisos;
    cuerpo(f, e, u0, u1, w0, w1, r, 0, h, m);
    // Esquina curva también del otro lado (marco espejado).
    let espejo = Frame { origin: f.origin + f.du * (f.width - 1), du: -f.du, ..*f };
    let fr = f.sub(0, w0, f.width, w1 - w0, 5);
    opening(&fr, e, u0 + r, u1 - r, 1, 7, 1, WINDOW);
    fr.fill(e, u0, u1, 7, 8, -4, 0, mo); // la marquesina de la confitería
    for p in 0..pisos {
        let y = hpb + hp * p;
        opening(&fr, e, u0 + r, u1 - r, y + 1, y + 5, 1, WINDOW);
        fr.fill(e, u0 + r, u1 - r, y, y + 1, -3, 0, m);
        fr.raw_fill(e, u0 + r, u1 - r, y + 2, y + 3, -3, -2, HIERRO_FUNDIDO);
        for g in [f, &espejo] {
            for (u, w) in anillo_curva(u0, w0, r, 0) {
                g.raw_fill(e, u, u + 1, y + 1, y + 5, w, w + 1, WINDOW);
            }
            for (u, w) in anillo_curva(u0, w0, r, 3) {
                g.raw(e, u, y, w, m);
            }
        }
        f.fill(e, u0 + 1, u1 - 1, y, y + 1, w0 + 2, w0 + 4, AZOTEA);
    }
    for g in [f, &espejo] {
        for w in w0..w0 + r {
            for u in u0..u0 + r {
                if !en_planta(u, w, u0, u1, w0, w1, r) {
                    g.clear(e, u, u + 1, 0, h, w, w + 1);
                }
            }
        }
    }
    losa(f, e, u0, u1, w0, w1, r, h - 1, AZOTEA);
    // Torre del letrero.
    casas::caja(f, e, 26, 34, h, h + 10, w0 + 2, w0 + 8, m);
    fr.fill(e, 25, 35, h + 6, h + 10, 1, 2, CAL_HUESO);
    for u in (26..34).step_by(2) {
        fr.raw(e, u, h + 8, 0, LUZ_GAS); // las letras luminosas
    }
    // La terraza con mesas bajo el toldo, frente al río.
    for u in (6..54).step_by(8) {
        f.raw_fill(e, u, u + 2, 0, 2, 1, 3, WOOD_DARK);
    }
}

/// Farola de la rambla (columna de hierro de 5 m con dos brazos y dos globos): la luz va por
/// `luces_cerca`, como la de los faroles eléctricos.
pub fn farola_rambla(e: &mut Edits, v: glam::IVec2, base: i32, dir: glam::IVec2) {
    use glam::IVec3;
    e.dfill(IVec3::new(v.x, base, v.y), IVec3::new(v.x + 1, base + 10, v.y + 1), HIERRO_FUNDIDO);
    for s in [-1, 1] {
        let q = v + dir * s;
        e.dset(IVec3::new(q.x, base + 9, q.y), HIERRO_FUNDIDO);
        e.dset(IVec3::new(q.x, base + 8, q.y), LUZ_GAS);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obra(ctx: Contexto, uso: Uso, nivel: u8, alta: bool, seed: u64) -> Estilo {
        let m = MaterialesObra { muro: Muro::Ladrillo, cubierta: Cubierta::Azotea, revoque: true, hierro: true };
        estilo(&ctx, &m, uso, nivel, alta, seed)
    }

    #[test]
    fn tipos_de_la_epoca_4() {
        let mut vistos = std::collections::BTreeSet::new();
        for s in 0..500u64 {
            let ctx = Contexto { anio: 1940, clase: (s % 4) as u8, esquina: (s / 3 % 3) as u8, lugar: (s % 4) as u8, epoca: 3, costa: s % 5 == 0, ..Default::default() };
            let uso = if s % 4 == 0 { Uso::Comercio } else { Uso::Vivienda };
            let es = obra(ctx, uso, 1 + (s % 3) as u8, s % 7 == 0, s);
            assert!(es.anio >= ANIO_ART_DECO, "año {}", es.anio);
            assert_ne!(es.e4, 0, "toda obra de la época 4 tiene tipo");
            vistos.insert(es.e4);
            if es.e4 == tipo4::ALTURA {
                assert!(es.pisos >= 8, "alto: {}", es.pisos);
            }
            assert!(es.nombre().len() > 5);
        }
        for k in [tipo4::CHALET, tipo4::RACIONALISTA, tipo4::APARTAMENTOS, tipo4::ALTURA, tipo4::GARAJE] {
            assert!(vistos.contains(&k), "falta el tipo {k}: {vistos:?}");
        }
        // Las de la época 3 no son de la época 4.
        let es = obra(Contexto { anio: 1900, epoca: 2, ..Default::default() }, Uso::Vivienda, 2, false, 3);
        assert_eq!(es.e4, 0);
    }

    #[test]
    fn la_ochava_curva_es_redonda() {
        // Ningún vóxel fuera del círculo en el cuadrado de la esquina, y la curva cerrada.
        let r = 7;
        assert!(!en_planta(0, 0, 0, 24, 0, 30, r));
        assert!(en_planta(r, 0, 0, 24, 0, 30, r));
        assert!(en_planta(0, r, 0, 24, 0, 30, r));
        assert!(en_planta(3, 3, 0, 24, 0, 30, r));
        let a = anillo_curva(0, 0, r, 0);
        assert!(a.len() >= 8, "{}", a.len());
        assert!(a.iter().all(|&(u, w)| en_planta(u, w, 0, 24, 0, 30, r)));
    }

    #[test]
    fn el_gran_edificio_pasa_los_90_metros() {
        // El faro a unos 90 m y el mástil arriba, pasando los 90 m (el Palacio Salvo, unos 100).
        assert!(ALTO_FARO as f32 * 0.5 >= 88.0, "{}", ALTO_FARO as f32 * 0.5);
        assert!((ALTO_FARO + 8) as f32 * 0.5 > 90.0);
    }
}
