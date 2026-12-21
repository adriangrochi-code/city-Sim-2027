//! [epoca4] La rambla (`docs/epocas/04-art-deco-rambla.md` §5): el paseo costero que se
//! construye por tramos a lo largo de la costa, la obra pública más grande de la época 4.
//!
//! - **Trazado**: se sigue la curva de la costa a [`DISTANCIA_COSTA`] m del agua (la isolínea
//!   de `TerrainGen::sea_distance`), desde el punto de la costa más cercano a la plaza que no
//!   pisa el muelle; para en los arroyos grandes, en el borde del mapa, en los obstáculos
//!   (plaza, servicios) y en las curvas cerradas. Se suaviza para que sea una calle válida.
//! - **Tramos** de [`LARGO_TRAMO`] m, de a uno por vez, de [`MESES_TRAMO`] meses y
//!   [`COSTO_TRAMO`] pesos [E]. Al terminar un tramo se abre su calzada (una calle empedrada
//!   más de la red: la recorren carros, autos y ómnibus) y, del lado del agua, el paseo:
//!   baldosas, cordón, baranda, farolas, bancos, palmeras y escalinatas a la playa, sobre un
//!   muro de contención con escollera.
//! - La decisión de la costanera (al pasar de época, para siempre): **paseo amplio** (9 m de
//!   paseo, bancos y palmeras: más valor del suelo y más turismo) o **avenida rápida** (paseo
//!   de 4 m: más autos, menos valor).
//!
//! La Rambla Sur de Montevideo se construyó entre 1923 y 1935 y ganó unas 40 manzanas al mar;
//! la rambla completa mide unos 22 km del puerto al arroyo Carrasco [F: Wikipedia, «Rambla de
//! Montevideo»]. Las medidas del perfil son [E].

use super::super::lots::{corners_of, Obstacle};
use super::super::voxelize::road_height;
use super::super::City;
use super::epoca4::Costanera;
use crate::buildings::Edits;
use crate::lod::{BASE_VOXEL, DESIGN_VOXEL};
use crate::palette::*;
use crate::terrain::{TerrainGen, MAP_SIZE};
use glam::{IVec2, IVec3, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Distancia al agua del eje de la calzada (m) [E].
pub const DISTANCIA_COSTA: f32 = 26.0;
/// Largo de un tramo (m), costo (pesos) y duración (meses) [E].
pub const LARGO_TRAMO: f32 = 350.0;
pub const COSTO_TRAMO: i64 = 35_000;
pub const MESES_TRAMO: u32 = 10;
/// Largo máximo del trazado (seis tramos) [E].
/// Distancia mínima del arranque de la rambla al muelle y al puerto moderno (m) [E].
pub const LEJOS_PUERTO: f32 = 300.0;
pub const LARGO_MAXIMO: f32 = 6.0 * LARGO_TRAMO;
/// Ancho de la calzada (la calle empedrada de la red).
const ANCHO_CALZADA: f32 = 10.4;

/// Un tramo de la rambla: desde y hasta (m a lo largo del trazado), avance de la obra (0 a 1)
/// y si ya está abierto.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Tramo {
    pub desde: f32,
    pub hasta: f32,
    pub avance: f32,
    pub hecho: bool,
    /// Mes en que empezó la obra.
    pub inicio: Option<u32>,
}

/// La rambla: trazado y tramos (se guarda con la partida).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Rambla {
    /// Eje de la calzada (m), ordenado desde el comienzo.
    pub traza: Vec<[f32; 2]>,
    pub tramos: Vec<Tramo>,
    /// Luces de las farolas de los tramos abiertos (x, y, z en m).
    #[serde(default)]
    pub luces: Vec<[f32; 3]>,
}

impl Rambla {
    pub fn puntos(&self) -> Vec<Vec2> {
        self.traza.iter().map(|p| Vec2::new(p[0], p[1])).collect()
    }
    pub fn largo(&self) -> f32 {
        super::super::roads::polyline_length(&self.puntos())
    }
    pub fn hechos(&self) -> usize {
        self.tramos.iter().filter(|t| t.hecho).count()
    }
    pub fn en_obra(&self) -> Option<usize> {
        self.tramos.iter().position(|t| t.inicio.is_some() && !t.hecho)
    }
    /// Siguiente tramo para empezar (en orden desde el comienzo).
    pub fn siguiente(&self) -> Option<usize> {
        if self.en_obra().is_some() {
            return None;
        }
        self.tramos.iter().position(|t| !t.hecho)
    }
    /// Puntos de un tramo (sub-polilínea del trazado).
    pub fn puntos_tramo(&self, i: usize) -> Vec<Vec2> {
        let tr = &self.tramos[i];
        sub_largo(&self.puntos(), tr.desde, tr.hasta)
    }
    /// Metros de rambla abiertos.
    pub fn metros_hechos(&self) -> f32 {
        self.tramos.iter().filter(|t| t.hecho).map(|t| t.hasta - t.desde).sum()
    }
}

/// El punto a `s` m a lo largo de una polilínea.
pub fn en_largo(pts: &[Vec2], s: f32) -> Vec2 {
    let mut acc = 0.0;
    for w in pts.windows(2) {
        let l = w[0].distance(w[1]);
        if acc + l >= s {
            return w[0].lerp(w[1], ((s - acc) / l.max(1e-6)).clamp(0.0, 1.0));
        }
        acc += l;
    }
    pts.last().copied().unwrap_or_default()
}

/// La parte de una polilínea entre `s0` y `s1` m.
pub fn sub_largo(pts: &[Vec2], s0: f32, s1: f32) -> Vec<Vec2> {
    if pts.len() < 2 {
        return Vec::new();
    }
    let mut out = vec![en_largo(pts, s0)];
    let mut acc = 0.0;
    for w in pts.windows(2) {
        acc += w[0].distance(w[1]);
        if acc > s0 + 0.05 && acc < s1 - 0.05 {
            out.push(w[1]);
        }
    }
    out.push(en_largo(pts, s1));
    out
}

/// Muestras cada `paso` m de una polilínea, con la dirección.
fn muestras(pts: &[Vec2], paso: f32) -> Vec<(Vec2, Vec2)> {
    let mut out = Vec::new();
    let mut resto = 0.0;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let l = a.distance(b);
        if l < 1e-4 {
            continue;
        }
        let d = (b - a) / l;
        let mut s = resto;
        while s < l {
            out.push((a + d * s, d));
            s += paso;
        }
        resto = s - l;
    }
    if let (Some(&p), Some(w)) = (pts.last(), pts.windows(2).last()) {
        out.push((p, (w[1] - w[0]).normalize_or_zero()));
    }
    out
}

/// ¿Es río o bahía (no un arroyo ni una laguna)? El agua bajo el nivel del mar.
fn mar(t: &TerrainGen, p: Vec2) -> bool {
    t.height(p.x, p.y) < 0.5
}

/// La orilla sobre la recta que pasa por `p` con la normal `n` hacia el agua: el primer punto
/// de agua desde 80 m tierra adentro (paso de 1 m, hasta 160 m).
fn orilla(t: &TerrainGen, p: Vec2, n: Vec2) -> Option<Vec2> {
    let mut k = -80.0;
    let mut tierra = false;
    while k < 80.0 {
        let q = p + n * k;
        if mar(t, q) {
            if tierra {
                return Some(q);
            }
        } else {
            tierra = true;
        }
        k += 1.0;
    }
    None
}

/// Traza la rambla siguiendo la orilla del río a [`DISTANCIA_COSTA`] m tierra adentro, desde el
/// punto de la costa más cercano a la plaza hacia los dos lados. `libre` dice si un punto se
/// puede pisar (no es plaza, servicio ni muelle): de la traza queda el tramo libre más largo
/// (y cercano a la plaza). La rambla no arranca a menos de [`LEJOS_PUERTO`] m de los puntos de
/// `evitar` (el muelle y el puerto: la bahía es del puerto; la rambla mira al río abierto).
/// Devuelve el eje ya suavizado (vacío si no hay costa).
pub fn trazar(t: &TerrainGen, plaza: Vec2, libre: &dyn Fn(Vec2) -> bool, evitar: &[Vec2]) -> Vec<Vec2> {
    // Las orillas que se ven desde la plaza (64 rumbos, cada 8 m, hasta 2,5 km) lejos del
    // puerto; de cada una de las 12 más cercanas sale una traza y queda la mejor.
    let mut arranques: Vec<(f32, Vec2, Vec2)> = Vec::new();
    for j in 0..64 {
        let r = Vec2::from_angle(j as f32 / 64.0 * std::f32::consts::TAU);
        let mut d = 8.0;
        while d < 2500.0 {
            let q = plaza + r * d;
            if mar(t, q) {
                let eje = q - r * DISTANCIA_COSTA;
                if !t.is_water(eje.x, eje.y) && evitar.iter().all(|e| e.distance(q) > LEJOS_PUERTO) {
                    arranques.push((d, q, r));
                }
                break;
            }
            d += 8.0;
        }
    }
    arranques.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut mejor: Option<(f32, Vec<Vec2>)> = None;
    for &(_, s0, r0) in arranques.iter().take(12) {
        if let Some((nota, pts)) = trazar_desde(t, plaza, s0, r0, libre) {
            if mejor.as_ref().is_none_or(|m| nota > m.0) {
                mejor = Some((nota, pts));
            }
        }
    }
    mejor.map(|m| m.1).unwrap_or_default()
}

/// Una traza desde la orilla `s0` (a la que se llegó desde la plaza con el rumbo `r0`): el
/// tramo libre mejor puntuado y su nota (largo menos distancia a la plaza).
fn trazar_desde(t: &TerrainGen, plaza: Vec2, s0: Vec2, r0: Vec2, libre: &dyn Fn(Vec2) -> bool) -> Option<(f32, Vec<Vec2>)> {
    // Normal hacia el agua: la de la orilla misma (dos sondeos a los costados).
    let n0 = {
        let tg = Vec2::new(-r0.y, r0.x);
        match (orilla(t, s0 + tg * 6.0, r0), orilla(t, s0 - tg * 6.0, r0)) {
            (Some(a), Some(b)) => {
                let d = (a - b).normalize_or(tg);
                let n = Vec2::new(-d.y, d.x);
                if n.dot(r0) > 0.0 { n } else { -n }
            }
            _ => r0,
        }
    };
    // Paso de 20 m: la orilla del mapa real es un escalonado de la grilla de alturas, y con
    // pasos cortos cada escalón parece un giro.
    let paso = 20.0;
    let seguir = |sentido: f32| -> Vec<Vec2> {
        let mut out: Vec<Vec2> = Vec::new();
        let mut orillas: Vec<Vec2> = vec![s0];
        let (mut s, mut n) = (s0, n0);
        let mut d = Vec2::new(-n.y, n.x) * sentido;
        let mut largo = 0.0;
        while largo < LARGO_MAXIMO * 0.5 {
            let Some(s2) = orilla(t, s + d * paso, n) else { break };
            // El rumbo se corrige de a poco (la orilla del mapa es un escalonado); una vuelta
            // atrás es una punta o la boca de un arroyo.
            let d2 = (s2 - s).normalize_or_zero();
            if d2.dot(d) < 0.0 {
                break;
            }
            let d3 = (d * 0.6 + d2 * 0.4).normalize_or(d);
            // Punta: el rumbo de los últimos 100 m contra el de los 100 m anteriores, más de 60°.
            orillas.push(s2);
            let k = orillas.len();
            if k > 10 {
                let a = (orillas[k - 1] - orillas[k - 6]).normalize_or_zero();
                let b = (orillas[k - 6] - orillas[k - 11]).normalize_or_zero();
                if a.dot(b) < 0.5 {
                    out.truncate(out.len().saturating_sub(3));
                    break;
                }
            }
            let n2 = Vec2::new(-d3.y, d3.x);
            let n2 = if n2.dot(n) >= 0.0 { n2 } else { -n2 };
            let eje = s2 - n2 * DISTANCIA_COSTA;
            let edge = eje.x.min(eje.y).min(MAP_SIZE - eje.x).min(MAP_SIZE - eje.y);
            if edge < 200.0 || mar(t, eje) || t.is_water(eje.x, eje.y) || t.arroyo_distance(eje.x, eje.y) < 20.0 {
                break;
            }
            largo += s2.distance(s);
            n = n2;
            d = d3;
            s = s2;
            out.push(eje);
        }
        out
    };
    let mut a = seguir(1.0);
    let b = seguir(-1.0);
    // Ordenado de una punta a la otra: los tramos se abren desde ahí.
    a.reverse();
    let mut pts = a;
    pts.push(s0 - n0 * DISTANCIA_COSTA);
    pts.extend(b);
    if pts.len() < 4 {
        return None;
    }
    // Suavizado (media móvil, con los extremos fijos) para que cumpla el radio mínimo.
    for _ in 0..40 {
        let mut s = pts.clone();
        for i in 2..pts.len().saturating_sub(2) {
            s[i] = (pts[i - 2] + pts[i - 1] + pts[i] + pts[i + 1] + pts[i + 2]) / 5.0;
        }
        pts = s;
        if super::super::roads::min_radius(&pts) >= 40.0 {
            break;
        }
    }
    // Remuestreo cada 12 m.
    let l = super::super::roads::polyline_length(&pts);
    let n = (l / 12.0).ceil().max(2.0) as usize;
    let pts: Vec<Vec2> = (0..=n).map(|i| en_largo(&pts, l * i as f32 / n as f32)).collect();
    if super::super::roads::min_radius(&pts) < 30.0 {
        return None;
    }
    // El suavizado puede meter el eje en una ensenada: esos puntos tampoco se pisan.
    let libre = |q: Vec2| libre(q) && !mar(t, q) && !t.is_water(q.x, q.y);
    // Lo que ya está construido en la orilla (la plaza, los servicios, el muelle o el puerto)
    // corta la traza: queda el tramo libre más largo y, entre dos parecidos, el más cercano a
    // la plaza.
    let mut mejor: Option<(f32, std::ops::Range<usize>)> = None;
    let mut i = 0;
    while i < pts.len() {
        if !libre(pts[i]) {
            i += 1;
            continue;
        }
        let j = (i..pts.len()).find(|&k| !libre(pts[k])).unwrap_or(pts.len());
        let largo = (j - i) as f32 * l / n as f32;
        let cerca = pts[i..j].iter().map(|p| p.distance(plaza)).fold(f32::MAX, f32::min);
        // Cada 100 m de cercanía valen 100 m de largo.
        let nota = largo - cerca;
        if j - i >= 4 && mejor.as_ref().is_none_or(|m| nota > m.0) {
            mejor = Some((nota, i..j));
        }
        i = j;
    }
    mejor.map(|(nota, r)| (nota, pts[r].to_vec()))
}

/// Perfil del lado del agua, desde el borde de la calzada (m): cordón, paseo, baranda, muro y
/// escollera.
struct Perfil {
    paseo: f32,
    baranda: f32,
    muro: f32,
    escollera: f32,
}

fn perfil(c: Costanera) -> Perfil {
    match c {
        Costanera::Paseo => Perfil { paseo: 9.0, baranda: 9.5, muro: 11.0, escollera: 15.0 },
        Costanera::Avenida => Perfil { paseo: 4.0, baranda: 4.5, muro: 6.0, escollera: 10.0 },
    }
}

fn top_index(h: f32) -> i32 {
    (h / BASE_VOXEL - 0.5).floor() as i32
}

fn top_at(t: &TerrainGen, x: i32, z: i32) -> i32 {
    top_index(t.height((x as f32 + 0.5) * BASE_VOXEL, (z as f32 + 0.5) * BASE_VOXEL))
}

/// Lleva una columna base a `top` con `m` arriba (corte o relleno con `relleno`).
fn columna(e: &mut Edits, c: IVec2, g: i32, top: i32, m: Mat, relleno: Mat) {
    e.ground.insert(c, top);
    for y in (top + 1)..=g.max(top) {
        e.set(IVec3::new(c.x, y, c.y), AIR);
    }
    for y in (g + 1).min(top)..top {
        e.set(IVec3::new(c.x, y, c.y), relleno);
    }
    e.set(IVec3::new(c.x, top, c.y), m);
}

/// Lado del agua de un punto de la calzada (+1 o −1 sobre la normal izquierda).
fn lado_agua(t: &TerrainGen, p: Vec2, d: Vec2) -> f32 {
    let n = Vec2::new(-d.y, d.x);
    for k in [30.0, 40.0, 55.0, 75.0] {
        match (mar(t, p + n * k), mar(t, p - n * k)) {
            (true, false) => return 1.0,
            (false, true) => return -1.0,
            _ => {}
        }
    }
    let (a, b) = (p + n * 30.0, p - n * 30.0);
    if t.sea_distance(a.x, a.y) <= t.sea_distance(b.x, b.y) { 1.0 } else { -1.0 }
}

/// Columnas del paseo de un tramo: (columna base, distancia desde el borde de la calzada,
/// punto del eje, dirección, normal hacia el agua, metros a lo largo).
fn columnas(t: &TerrainGen, pts: &[Vec2], alcance: f32) -> Vec<(IVec2, f32, Vec2, Vec2, Vec2, f32)> {
    let hw = ANCHO_CALZADA * 0.5;
    let mut out: HashMap<IVec2, (f32, Vec2, Vec2, Vec2, f32)> = HashMap::new();
    let mut s = 0.0;
    for (p, d) in muestras(pts, BASE_VOXEL * 0.7) {
        let n = Vec2::new(-d.y, d.x) * lado_agua(t, p, d);
        let mut o = 0.05;
        while o < alcance {
            let q = p + n * (hw + o);
            let c = IVec2::new((q.x / BASE_VOXEL).floor() as i32, (q.y / BASE_VOXEL).floor() as i32);
            let ent = out.entry(c).or_insert((o, p, d, n, s));
            if o < ent.0 {
                *ent = (o, p, d, n, s);
            }
            o += BASE_VOXEL * 0.7;
        }
        s += BASE_VOXEL * 0.7;
    }
    let mut v: Vec<_> = out.into_iter().map(|(c, (o, p, d, n, s))| (c, o, p, d, n, s)).collect();
    v.sort_by_key(|x| (x.0.x, x.0.y));
    v
}

/// Farolas de un tramo: cada 30 m junto al cordón (columna de diseño, base, brazos, luz).
fn farolas(t: &TerrainGen, pts: &[Vec2]) -> Vec<(IVec2, i32, IVec2, [f32; 3])> {
    let hw = ANCHO_CALZADA * 0.5;
    let mut out = Vec::new();
    let mut s = 0.0;
    let mut prev: Option<Vec2> = None;
    for (p, d) in muestras(pts, 1.0) {
        if let Some(q) = prev {
            s += p.distance(q);
        }
        prev = Some(p);
        if s.round() as i32 % 30 != 15 {
            continue;
        }
        let n = Vec2::new(-d.y, d.x) * lado_agua(t, p, d);
        let q = p + n * (hw + 1.0);
        let v = IVec2::new((q.x / DESIGN_VOXEL).floor() as i32, (q.y / DESIGN_VOXEL).floor() as i32);
        let base = (top_index(road_height(t, p)) + 3).div_euclid(2);
        let dir = if d.x.abs() > d.y.abs() { IVec2::new(0, 1) } else { IVec2::new(1, 0) };
        out.push((v, base, dir, [(v.x as f32 + 0.5) * DESIGN_VOXEL, (base + 8) as f32 * DESIGN_VOXEL + 0.25, (v.y as f32 + 0.5) * DESIGN_VOXEL]));
    }
    out
}

/// Vóxeles del paseo de un tramo abierto (determinista: lo mismo al jugar y al cargar).
pub fn dibujar_tramo(t: &TerrainGen, pts: &[Vec2], c: Costanera, e: &mut Edits) {
    if pts.len() < 2 {
        return;
    }
    let pf = perfil(c);
    for (col, o, p, _d, _n, s) in columnas(t, pts, pf.escollera) {
        let yb = top_index(road_height(t, p));
        let g = top_at(t, col.x, col.y);
        // Escalinatas a la playa cada 150 m (2 m de ancho), solo en el paseo amplio.
        let escalera = c == Costanera::Paseo && (s % 150.0) < 2.0 && s > 20.0;
        if o < 0.6 {
            // Cordón de granito.
            columna(e, col, g, yb + 1, GRIS_PIEDRA, DIRT);
        } else if o < pf.paseo {
            // Baldosas rosadas (con una franja de granito cada 3 m, como juntas).
            let m = if (s % 3.0) < 0.3 { GRIS_PIEDRA } else { ROSA_SUCIA };
            columna(e, col, g, yb + 1, m, DIRT);
        } else if o < pf.baranda {
            columna(e, col, g, yb + 1, BLANCO_PIEDRA, MAMPOSTERIA);
            if !escalera {
                // Baranda: murito de 0,5 m con un pasamanos de hierro de 1 m.
                for k in 2..=3 {
                    e.set(IVec3::new(col.x, yb + k, col.y), BLANCO_PIEDRA);
                }
                if (s % 2.5) < 0.4 {
                    for k in 4..=5 {
                        e.set(IVec3::new(col.x, yb + k, col.y), HIERRO_FUNDIDO);
                    }
                }
                e.set(IVec3::new(col.x, yb + 6, col.y), HIERRO_FUNDIDO);
            }
        } else if o < pf.muro {
            // Coronamiento del muro de contención.
            let top = if escalera { yb + 1 - ((o - pf.baranda) / 0.3) as i32 } else { yb + 1 };
            columna(e, col, g, top, GRIS_PIEDRA, MAMPOSTERIA);
        } else {
            // Escollera: bloques de piedra hasta un poco sobre el agua, irregulares.
            let h = crate::structures::hash(IVec3::new(col.x / 3, 0, col.y / 3), 0xE5C0);
            let alto = top_index(0.6 + h * 1.2 + (pf.escollera - o) * 0.25);
            let top = if escalera { (yb + 1 - ((o - pf.baranda) / 0.3) as i32).max(top_index(0.6)) } else { alto };
            if top > g {
                columna(e, col, g, top, if escalera { GRIS_PIEDRA } else { COAST_ROCK }, COAST_ROCK);
            }
        }
    }
    // Farolas cada 30 m junto al cordón, bancos cada 15 m contra la baranda, palmeras cada
    // 24 m en el paseo amplio.
    for (v, base, dir, _) in farolas(t, pts) {
        crate::structures::epoca4::farola_rambla(e, v, base, dir);
    }
    if c != Costanera::Paseo {
        return;
    }
    let hw = ANCHO_CALZADA * 0.5;
    let mut s = 0.0;
    let mut prev: Option<Vec2> = None;
    for (p, d) in muestras(pts, 1.0) {
        if let Some(q) = prev {
            s += p.distance(q);
        }
        prev = Some(p);
        let n = Vec2::new(-d.y, d.x) * lado_agua(t, p, d);
        let yb = top_index(road_height(t, p));
        let i = s.round() as i32;
        if i % 15 == 7 {
            banco(e, p + n * (hw + pf.paseo - 1.0), d, n, yb + 1);
        }
        if i % 24 == 3 {
            palmera(e, p + n * (hw + 3.0), yb + 1, i as u64);
        }
    }
}

/// Banco de listones: asiento de 1,75 m a 0,5 m y respaldo hacia el paseo.
fn banco(e: &mut Edits, c: Vec2, d: Vec2, n: Vec2, y0: i32) {
    let mut k = -0.9;
    while k <= 0.9 {
        let q = c + d * k;
        let v = IVec2::new((q.x / BASE_VOXEL).floor() as i32, (q.y / BASE_VOXEL).floor() as i32);
        e.set(IVec3::new(v.x, y0 + 2, v.y), WOOD);
        let r = q + n * 0.3;
        let w = IVec2::new((r.x / BASE_VOXEL).floor() as i32, (r.y / BASE_VOXEL).floor() as i32);
        for y in y0 + 3..=y0 + 4 {
            e.set(IVec3::new(w.x, y, w.y), WOOD);
        }
        if k.abs() > 0.7 {
            e.set(IVec3::new(v.x, y0 + 1, v.y), HIERRO_FUNDIDO);
        }
        k += BASE_VOXEL * 0.7;
    }
}

/// Palmera (fénix de los paseos): tronco de 6 m y una copa de hojas en estrella.
fn palmera(e: &mut Edits, c: Vec2, y0: i32, seed: u64) {
    let v = IVec2::new((c.x / BASE_VOXEL).floor() as i32, (c.y / BASE_VOXEL).floor() as i32);
    let alto = 22 + (seed % 5) as i32;
    for y in y0 + 1..=y0 + alto {
        e.set(IVec3::new(v.x, y, v.y), TRUNK_GRAY);
    }
    let cima = y0 + alto;
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
        for k in 1..=6 {
            let caida = (k * k) / 9;
            e.set(IVec3::new(v.x + dx * k, cima + 1 - caida, v.y + dz * k), LEAF_DARK);
        }
    }
    e.set(IVec3::new(v.x, cima + 1, v.y), LEAF_DARK);
}

impl City {
    /// Traza la rambla (al decidir la costanera). Los obstáculos y el muelle no se pisan.
    pub(crate) fn trazar_rambla(&mut self, t: &TerrainGen) {
        let Some(plaza) = self.lots.plaza_center else { return };
        let obst: Vec<[Vec2; 4]> = self.lots.obstacles.iter().map(|o| corners_of(o.c, o.f, o.w + 20.0, o.d + 20.0)).collect();
        let muelle = self.services.port.pier.as_ref().map(|p| p.land);
        let puerto: Vec<Vec2> = self.services.of_kind(super::super::services::Kind::PuertoModerno).map(|b| b.c).collect();
        let libre = |q: Vec2| {
            !obst.iter().any(|cs| super::super::lots::point_in_poly(q, cs)) && muelle.is_none_or(|m| m.distance(q) > 80.0) && puerto.iter().all(|c| c.distance(q) > 220.0)
        };
        let mut evitar: Vec<Vec2> = puerto.clone();
        evitar.extend(muelle);
        let pts = trazar(t, plaza, &libre, &evitar);
        let largo = super::super::roads::polyline_length(&pts);
        let n = (largo / LARGO_TRAMO).round().max(1.0) as usize;
        let mut tramos: Vec<Tramo> = if pts.len() < 2 || largo < 120.0 {
            Vec::new()
        } else {
            (0..n).map(|i| Tramo { desde: largo * i as f32 / n as f32, hasta: largo * (i + 1) as f32 / n as f32, ..Default::default() }).collect()
        };
        // Primero el tramo frente a la plaza, después hacia las puntas.
        let cerca = |tr: &Tramo| en_largo(&pts, (tr.desde + tr.hasta) * 0.5).distance(plaza);
        tramos.sort_by(|a, b| cerca(a).total_cmp(&cerca(b)));
        self.epoca.rambla = Rambla { traza: pts.iter().map(|p| [p.x, p.y]).collect(), tramos, luces: Vec::new() };
    }

    /// ¿Se puede empezar el tramo siguiente? `None` si sí; si no, el motivo.
    pub fn problema_tramo(&self) -> Option<String> {
        if self.epoca.costanera.is_none() {
            return Some("La rambla llega con la época 4".into());
        }
        let r = &self.epoca.rambla;
        if r.tramos.is_empty() {
            return Some("Esta costa no tiene lugar para una rambla".into());
        }
        if r.en_obra().is_some() {
            return Some("Ya hay un tramo en obra".into());
        }
        if r.siguiente().is_none() {
            return Some("La rambla está terminada".into());
        }
        if self.money < COSTO_TRAMO {
            return Some(format!("Fondos insuficientes: hacen falta {} pesos", super::super::game::fmt_thousands(COSTO_TRAMO)));
        }
        None
    }

    /// Empieza la obra del tramo siguiente.
    pub fn empezar_tramo(&mut self) -> Result<String, String> {
        if let Some(p) = self.problema_tramo() {
            return Err(p);
        }
        let i = self.epoca.rambla.siguiente().unwrap();
        self.money -= COSTO_TRAMO;
        self.epoca.rambla.tramos[i].inicio = Some(self.month);
        Ok(format!("Empieza la obra del tramo {} de la rambla: muro de contención, relleno y paseo ({} meses)", i + 1, MESES_TRAMO))
    }

    /// Abre un tramo terminado: su calzada entra a la red y se dibuja el paseo.
    pub(crate) fn abrir_tramo(&mut self, t: &TerrainGen, i: usize, e: &mut Edits) {
        let pts = self.epoca.rambla.puntos_tramo(i);
        self.epoca.rambla.tramos[i].hecho = true;
        self.epoca.rambla.tramos[i].avance = 1.0;
        if pts.len() < 2 {
            return;
        }
        let c = self.epoca.costanera.unwrap_or(Costanera::Paseo);
        // El paseo, del lado del agua, queda como obstáculo: ahí no se lotea.
        let pf = perfil(c);
        let hw = ANCHO_CALZADA * 0.5;
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            let l = a.distance(b);
            if l < 0.5 {
                continue;
            }
            let d = (b - a) / l;
            let m = (a + b) * 0.5;
            let n = Vec2::new(-d.y, d.x) * lado_agua(t, m, d);
            let ancho = pf.escollera;
            self.lots.obstacles.push(Obstacle { c: m + n * (hw + ancho * 0.5), f: n, w: l + 0.5, d: ancho });
        }
        let new = self.net.add_road(&pts, super::super::roads::RoadKind::Stone);
        self.after_roads(t, &new, e);
        dibujar_tramo(t, &pts, c, e);
        self.epoca.rambla.luces.extend(farolas(t, &pts).into_iter().map(|f| f.3));
    }

    /// El mes de la obra de la rambla.
    pub(crate) fn rambla_mes(&mut self, t: &TerrainGen, e: &mut Edits) -> Vec<String> {
        let mut news = Vec::new();
        let Some(i) = self.epoca.rambla.en_obra() else { return news };
        let tr = &mut self.epoca.rambla.tramos[i];
        tr.avance = (tr.avance + 1.0 / MESES_TRAMO as f32).min(1.0);
        if tr.avance >= 0.999 {
            self.abrir_tramo(t, i, e);
            let r = &self.epoca.rambla;
            news.push(if r.hechos() == r.tramos.len() {
                format!("Se inaugura la rambla completa: {:.1} km de paseo junto al agua", r.metros_hechos() / 1000.0)
            } else {
                format!("Se abre el tramo {} de la rambla ({} de {}): la ciudad baja a pasear junto al agua", i + 1, r.hechos(), r.tramos.len())
            });
        }
        news
    }

    /// Distancia a la rambla abierta (m), si hay.
    pub fn distancia_rambla(&self, p: Vec2) -> Option<f32> {
        let r = &self.epoca.rambla;
        (0..r.tramos.len())
            .filter(|&i| r.tramos[i].hecho)
            .filter_map(|i| {
                let pts = r.puntos_tramo(i);
                pts.windows(2).map(|w| super::super::roads::closest_on_segment(p, w[0], w[1]).distance(p)).min_by(|a, b| a.total_cmp(b))
            })
            .min_by(|a, b| a.total_cmp(b))
    }

    /// ¿El solar da a la rambla (o está muy cerca)? Para el tipo de obra (edificios en altura).
    pub fn frente_rambla(&self, p: Vec2) -> bool {
        self.distancia_rambla(p).is_some_and(|d| d < 70.0)
    }

    /// Las farolas de la rambla como luces (posición, alcance e intensidad).
    pub(crate) fn luces_rambla(&self, c: Vec2, radio: f32, v: &mut Vec<(f32, [f32; 5])>) {
        for q in &self.epoca.rambla.luces {
            let d = Vec2::new(q[0], q[2]).distance(c);
            if d < radio {
                v.push((d, [q[0], q[1], q[2], 16.0, 1.5]));
            }
        }
    }

    /// Vuelve a dibujar el paseo de los tramos abiertos (al cargar).
    pub fn rambla_rebuild(&self, t: &TerrainGen, e: &mut Edits) {
        let Some(c) = self.epoca.costanera else { return };
        for i in 0..self.epoca.rambla.tramos.len() {
            if self.epoca.rambla.tramos[i].hecho {
                dibujar_tramo(t, &self.epoca.rambla.puntos_tramo(i), c, e);
            }
        }
    }
}

