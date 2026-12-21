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
        let pts = self.puntos();
        let l = super::super::roads::polyline_length(&pts).max(1e-3);
        let tr = &self.tramos[i];
        super::super::roads::sub_polyline(&pts, tr.desde / l, tr.hasta / l)
    }
    /// Metros de rambla abiertos.
    pub fn metros_hechos(&self) -> f32 {
        self.tramos.iter().filter(|t| t.hecho).map(|t| t.hasta - t.desde).sum()
    }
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

/// Gradiente (normalizado) de la distancia al agua: apunta tierra adentro.
fn gradiente(t: &TerrainGen, p: Vec2) -> Vec2 {
    let h = 4.0;
    let gx = t.sea_distance(p.x + h, p.y) - t.sea_distance(p.x - h, p.y);
    let gz = t.sea_distance(p.x, p.y + h) - t.sea_distance(p.x, p.y - h);
    Vec2::new(gx, gz).normalize_or_zero()
}

/// Lleva `p` a la isolínea de `DISTANCIA_COSTA` m del agua (unos pasos de Newton).
fn a_la_costa(t: &TerrainGen, mut p: Vec2) -> Vec2 {
    for _ in 0..6 {
        let g = gradiente(t, p);
        if g == Vec2::ZERO {
            break;
        }
        let err = DISTANCIA_COSTA - t.sea_distance(p.x, p.y);
        if err.abs() < 0.5 {
            break;
        }
        p += g * err.clamp(-12.0, 12.0);
    }
    p
}

/// Traza la rambla siguiendo la costa desde el punto más cercano a la plaza. `libre` dice si
/// un punto se puede pisar (no es plaza, servicio ni muelle). Devuelve el eje ya suavizado.
pub fn trazar(t: &TerrainGen, plaza: Vec2, libre: &dyn Fn(Vec2) -> bool) -> Vec<Vec2> {
    // Comienzo: el punto de la costa más cercano a la plaza (anillos de 60 m en 32 rumbos).
    let mut inicio = None;
    'buscar: for k in 1..40 {
        let r = k as f32 * 60.0;
        let mut mejor: Option<(f32, Vec2)> = None;
        for j in 0..64 {
            let a = j as f32 / 64.0 * std::f32::consts::TAU;
            let q = plaza + Vec2::new(a.cos(), a.sin()) * r;
            let sd = t.sea_distance(q.x, q.y);
            if (DISTANCIA_COSTA * 0.5..DISTANCIA_COSTA * 3.0).contains(&sd) {
                let q = a_la_costa(t, q);
                if t.height(q.x, q.y) > 0.8 && libre(q) {
                    let d = q.distance(plaza);
                    if mejor.is_none_or(|m| d < m.0) {
                        mejor = Some((d, q));
                    }
                }
            }
        }
        if let Some((_, q)) = mejor {
            inicio = Some(q);
            break 'buscar;
        }
    }
    let Some(p0) = inicio else { return Vec::new() };
    let paso = 8.0;
    let seguir = |sentido: f32| -> Vec<Vec2> {
        let mut out = Vec::new();
        let mut p = p0;
        let mut dir_prev: Option<Vec2> = None;
        let mut largo = 0.0;
        while largo < LARGO_MAXIMO * 0.5 {
            let g = gradiente(t, p);
            if g == Vec2::ZERO {
                break;
            }
            let mut d = Vec2::new(-g.y, g.x) * sentido;
            if let Some(dp) = dir_prev {
                if d.dot(dp) < 0.0 {
                    d = -d;
                }
                // Curva demasiado cerrada (una punta, la boca de un arroyo): ahí termina.
                if d.dot(dp) < 0.9 {
                    break;
                }
            }
            let q = a_la_costa(t, p + d * paso);
            let edge = q.x.min(q.y).min(MAP_SIZE - q.x).min(MAP_SIZE - q.y);
            if edge < 200.0 || t.height(q.x, q.y) < 0.8 || t.is_water(q.x, q.y) || !libre(q) || (q.distance(p) - paso).abs() > paso * 0.8 {
                break;
            }
            largo += q.distance(p);
            dir_prev = Some((q - p).normalize_or_zero());
            p = q;
            out.push(p);
        }
        out
    };
    let mut a = seguir(1.0);
    let b = seguir(-1.0);
    // Ordenado: el lado más largo primero desde el comienzo (los tramos se abren desde la
    // plaza hacia afuera: primero el de un lado, después el del otro).
    a.reverse();
    let mut pts = a;
    pts.push(p0);
    pts.extend(b);
    if pts.len() < 4 {
        return Vec::new();
    }
    // Suavizado (media móvil, con los extremos fijos) para que cumpla el radio mínimo.
    for _ in 0..8 {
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
    (0..=n).map(|i| super::super::roads::point_at(&pts, i as f32 / n as f32)).collect()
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
    let a = p + n * 14.0;
    let b = p - n * 14.0;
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
        let obst: Vec<[Vec2; 4]> = self.lots.obstacles.iter().map(|o| corners_of(o.c, o.f, o.w + 30.0, o.d + 30.0)).collect();
        let muelle = self.services.port.pier.as_ref().map(|p| p.land);
        let puerto: Vec<Vec2> = self.services.of_kind(super::super::services::Kind::PuertoModerno).map(|b| b.c).collect();
        let libre = |q: Vec2| {
            !obst.iter().any(|cs| super::super::lots::point_in_poly(q, cs)) && muelle.is_none_or(|m| m.distance(q) > 220.0) && puerto.iter().all(|c| c.distance(q) > 220.0)
        };
        let pts = trazar(t, plaza, &libre);
        let largo = super::super::roads::polyline_length(&pts);
        let n = (largo / LARGO_TRAMO).round().max(1.0) as usize;
        let tramos = if pts.len() < 2 || largo < 120.0 {
            Vec::new()
        } else {
            (0..n).map(|i| Tramo { desde: largo * i as f32 / n as f32, hasta: largo * (i + 1) as f32 / n as f32, ..Default::default() }).collect()
        };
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
