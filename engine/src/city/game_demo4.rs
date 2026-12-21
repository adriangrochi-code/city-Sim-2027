//! [epoca4] Recorrido de la época 4, Art Déco y Rambla (`MOTOR_EPOCA4=1 motor --demo-ciudad
//! carpeta`): después de la ciudad de la inmigración de la demostración anterior, el paso a la
//! época 4 (con la rambla de paseo amplio), los tramos de la rambla, el gran edificio, el cine,
//! las estaciones de servicio y de ómnibus, el hotel de la rambla, unos años de crecimiento y
//! calles de muestra con el kit de la época para las capturas.

use super::epocas::epoca4::Costanera;
use super::game_demo::{apply, hileras, place, PLAZA};
use super::lots::{zone_code, Density, ZoneKind};
use super::materiales::{Material, Obra, Pared, Techo};
use super::services::Kind;
use crate::session::Session;
use glam::Vec2;

/// Calles de muestra de la época 4: (nombre, centro, frente, solares).
pub static MUESTRAS: std::sync::Mutex<Vec<super::game_demo::MuestraArq>> = std::sync::Mutex::new(Vec::new());

/// Pasa a la época 4 con la rambla de paseo amplio (forzado si faltan requisitos).
pub fn pasar(s: &mut Session) -> String {
    let t = s.terrain.clone();
    let g = s.game.as_mut().unwrap();
    let faltan: Vec<String> = g.city.requisitos_epoca().into_iter().filter(|r| !r.cumplido).map(|r| r.texto).collect();
    let txt = match g.city.pasar_epoca4(&t, Costanera::Paseo, true) {
        Ok((e, aviso)) => {
            g.message = aviso.clone();
            g.message_seq += 1;
            format!("{aviso} · {}", apply(s, Ok(e)))
        }
        Err(m) => format!("ERROR: {m}"),
    };
    format!("{txt} · requisitos que faltaban (forzado para la demostración): {}", if faltan.is_empty() { "ninguno".into() } else { faltan.join("; ") })
}

fn abastecer(g: &mut crate::city::game::Game) {
    let m = &mut g.city.materiales;
    for (mat, q) in [(Material::Cal, 3000.0), (Material::Hierro, 1500.0), (Material::Teja, 2000.0), (Material::Vidrio, 900.0), (Material::Madera, 2000.0), (Material::Arena, 3000.0)] {
        m.ex[mat.idx()].cantidad = m.ex[mat.idx()].cantidad.max(q);
    }
    g.city.economy.stocks[super::economy::Res::Ladrillos as usize].amount = g.city.economy.stocks[super::economy::Res::Ladrillos as usize].amount.max(8000.0);
    g.city.economy.stocks[super::economy::Res::Piedra as usize].amount = g.city.economy.stocks[super::economy::Res::Piedra as usize].amount.max(6000.0);
}

/// La rambla: todos los tramos, de a uno, con el tiempo de cada obra.
pub fn rambla(s: &mut Session) -> String {
    let t = s.terrain.clone();
    let g = s.game.as_mut().unwrap();
    let mut e = crate::buildings::Edits::default();
    let t0 = std::time::Instant::now();
    let mut avisos = Vec::new();
    for _ in 0..g.city.epoca.rambla.tramos.len() {
        g.city.money = g.city.money.max(0) + super::epocas::rambla::COSTO_TRAMO;
        abastecer(g);
        match g.city.empezar_tramo() {
            Ok(m) => avisos.push(m),
            Err(m) => {
                avisos.push(format!("ERROR: {m}"));
                break;
            }
        }
        e.extend(g.city.fast_forward(&t, super::epocas::rambla::MESES_TRAMO));
    }
    let r = &g.city.epoca.rambla;
    let out = format!("{} tramos abiertos de {} ({:.2} km) en {:.2?} · {} · {} · ", r.hechos(), r.tramos.len(), r.metros_hechos() / 1000.0, t0.elapsed(), g.city.date(), avisos.len());
    out + &apply(s, Ok(e))
}

/// Un punto de la rambla abierta (fracción del trazado) y su dirección.
fn punto_rambla(c: &super::City, frac: f32) -> Option<(Vec2, Vec2)> {
    use super::epocas::rambla::en_largo;
    let pts = c.epoca.rambla.puntos();
    if pts.len() < 2 {
        return None;
    }
    let l = c.epoca.rambla.largo();
    let s = l * frac;
    let p = en_largo(&pts, s);
    let d = (en_largo(&pts, (s + 6.0).min(l)) - en_largo(&pts, (s - 6.0).max(0.0))).normalize_or(Vec2::X);
    Some((p, d))
}

/// Del lado de tierra de la rambla (la normal que se aleja del agua).
fn tierra_adentro(t: &crate::terrain::TerrainGen, p: Vec2, d: Vec2) -> Vec2 {
    let n = Vec2::new(-d.y, d.x);
    let (a, b) = (p + n * 30.0, p - n * 30.0);
    if t.sea_distance(a.x, a.y) > t.sea_distance(b.x, b.y) { n } else { -n }
}

/// El gran edificio, el cine, las estaciones de servicio y de ómnibus y el hotel de la rambla.
pub fn servicios(s: &mut Session) -> String {
    let t = s.terrain.clone();
    let mut out = Vec::new();
    let costa = {
        let g = s.game.as_mut().unwrap();
        g.city.money += 400_000;
        abastecer(g);
        punto_rambla(&g.city, 0.5).map(|(p, d)| p + tierra_adentro(&t, p, d) * 30.0)
    };
    out.push(place(s, Kind::GranEdificio, PLAZA, 480.0));
    out.push(place(s, Kind::Cine, PLAZA, 600.0));
    out.push(place(s, Kind::EstacionServicio, PLAZA, 900.0));
    out.push(place(s, Kind::EstacionOmnibus, PLAZA, 900.0));
    if let Some(p) = costa {
        out.push(place(s, Kind::HotelRambla, p, 300.0));
    }
    let c = &s.game.as_ref().unwrap().city;
    let [a, o] = c.motor_por_dia();
    format!("{} · {a} autos y {o} ómnibus por día · turismo {} pesos por mes", out.join(" · "), c.turismo())
}

/// Casas de renta frente a la rambla.
pub fn zonificar(s: &mut Session) -> String {
    let t = s.terrain.clone();
    let g = s.game.as_mut().unwrap();
    let c = &mut g.city;
    let mut n = 0;
    for k in 0..6 {
        if let Some((p, d)) = punto_rambla(c, 0.1 + k as f32 * 0.16) {
            let q = p + tierra_adentro(&t, p, d) * 45.0;
            n += c.paint(q, 70.0, zone_code(ZoneKind::Residencial, Density::Alta)).0;
        }
    }
    format!("{n} solares de renta frente a la rambla")
}

/// Años de época 4: el kit de la época en las casas que se levantan.
pub fn crecer(s: &mut Session) -> String {
    let t = s.terrain.clone();
    let g = s.game.as_mut().unwrap();
    let months = 24;
    let t0 = std::time::Instant::now();
    let mut e = crate::buildings::Edits::default();
    for _ in 0..months / 6 {
        abastecer(g);
        e.extend(g.city.fast_forward(&t, 6));
    }
    let sim = t0.elapsed();
    let c = &g.city;
    let e4 = c.lots.lots.values().filter(|l| l.level > 0).filter_map(|l| l.obra).filter(|o| o.contexto.epoca >= 3).count();
    let frente = c.lots.lots.values().filter(|l| l.level > 0).filter(|l| l.obra.is_some_and(|o| o.contexto.costa)).count();
    let out = format!("{months} meses en {sim:.2?} · {} · {} habitantes ({:?}) · casas de la época 4: {e4} ({frente} frente a la rambla) · ", c.date(), c.habitantes(), c.poblacion.epoca);
    out + &apply(s, Ok(e))
}

/// Calles de muestra de la época 4 (para las capturas).
pub fn muestras(s: &mut Session) -> String {
    let t = s.terrain.clone();
    let g = s.game.as_mut().unwrap();
    let c = &mut g.city;
    let todas = hileras(c, 5);
    let sol = Vec2::new(0.5, -0.42).normalize();
    let al_sol: Vec<Vec<u32>> = todas.iter().filter(|f| c.lots.lots[&f[0]].f.dot(sol) > 0.1).cloned().collect();
    let filas = if al_sol.len() >= 5 { al_sol } else { todas.clone() };
    // (nombre, zona, densidad, nivel, año, clase base, frente a la rambla)
    type M = (&'static str, ZoneKind, Density, u8, u16, u8, bool);
    let muestras: [M; 5] = [
        ("casas de apartamentos art déco con ochava curva, 1936", ZoneKind::Residencial, Density::Alta, 2, 1936, 2, false),
        ("edificios en altura con torre-mirador, 1950", ZoneKind::Residencial, Density::Alta, 3, 1950, 2, true),
        ("chalets y casas racionalistas de barrio jardín, 1940", ZoneKind::Residencial, Density::Baja, 1, 1940, 2, false),
        ("comercios y garajes, 1942", ZoneKind::Comercial, Density::Media, 2, 1942, 1, false),
        ("fábricas nacionales, 1945", ZoneKind::Industrial, Density::Media, 2, 1945, 1, false),
    ];
    let mut e = crate::buildings::Edits::default();
    let mut lista = Vec::new();
    let mut nombres = std::collections::BTreeMap::<String, usize>::new();
    let mut usadas = std::collections::HashSet::new();
    for (nombre, kind, dens, nivel, anio, clase, costa) in muestras {
        let esquina = |f: &&Vec<u32>| f.iter().take(8).any(|id| c.esquina_de(&c.lots.lots[id]) > 0);
        let Some(fila) = filas.iter().find(|f| !usadas.contains(&f[0]) && (kind != ZoneKind::Residencial || nivel != 2 || esquina(f))).or_else(|| filas.iter().find(|f| !usadas.contains(&f[0]))) else {
            continue;
        };
        usadas.insert(fila[0]);
        let ids: Vec<u32> = fila.iter().take(8).copied().collect();
        for (j, &id) in ids.iter().enumerate() {
            {
                let l = c.lots.lots.get_mut(&id).unwrap();
                l.zone = zone_code(kind, dens);
                l.level = nivel;
            }
            let mut o = Obra::nueva(Pared::Ladrillo, Techo::Azotea, true, true);
            o.contexto = c.contexto_solar(id, nivel);
            o.contexto.anio = anio;
            o.contexto.clase = (clase + [0, 1, 0, 1, 2, 0, 1, 0][j % 8]).min(3);
            o.contexto.epoca = 3;
            o.contexto.reforma = 0;
            o.contexto.conventillo = 0;
            o.contexto.costa = costa;
            c.elegir_giro(id, nivel, &mut o);
            c.lots.lots.get_mut(&id).unwrap().obra = Some(o);
            if let Some(linea) = c.lineas_estilo(&c.lots.lots[&id]).into_iter().next() {
                let tipo = linea.split(',').next().unwrap_or("").to_string();
                *nombres.entry(tipo).or_default() += 1;
            }
            c.revoxelizar(&t, id, &mut e);
        }
        let centro = ids.iter().map(|id| c.lots.lots[id].c).sum::<Vec2>() / ids.len() as f32;
        lista.push((nombre, centro, c.lots.lots[&ids[0]].f, ids));
    }
    let n = lista.len();
    *MUESTRAS.lock().unwrap() = lista;
    let tipos = nombres.iter().map(|(k, v)| format!("{k} ×{v}")).collect::<Vec<_>>().join(", ");
    format!("{n} calles de muestra · tipos: {tipos} · {}", apply(s, Ok(e)))
}

/// Cámara sobre la calle de muestra `k`.
pub fn view_muestra(k: usize, hacia: f32, lejos: f32, giro: f32, pitch: f32) -> Option<[f32; 5]> {
    let m = MUESTRAS.lock().unwrap();
    let (_, c, f, _) = m.get(k)?;
    let p = *c + *f * hacia;
    Some([p.x, p.y, lejos, f.x.atan2(f.y).to_degrees() + giro, pitch])
}

/// Cámara sobre la rambla (`frac` del trazado), mirando a lo largo, con `giro` hacia el agua.
pub fn view_rambla(s: &Session, frac: f32, lejos: f32, giro: f32, pitch: f32) -> Option<[f32; 5]> {
    let c = &s.game.as_ref()?.city;
    let (p, d) = punto_rambla(c, frac)?;
    Some([p.x, p.y, lejos, d.x.atan2(d.y).to_degrees() + giro, pitch])
}

/// Un auto o un ómnibus en la calle (para la captura de cerca), o la rambla si no hay.
pub fn view_motor(s: &Session, lejos: f32, pitch: f32) -> Option<[f32; 5]> {
    use super::agentes::Tipo;
    let c = &s.game.as_ref()?.city;
    let a = c.agentes.e.agentes.iter().find(|a| a.tipo == Tipo::Omnibus).or_else(|| c.agentes.e.agentes.iter().find(|a| a.tipo == Tipo::Auto));
    match a {
        Some(a) => {
            let (p, d) = super::agentes::pose(&c.net, a);
            Some([p.x, p.y, lejos, d.x.atan2(d.y).to_degrees() + 35.0, pitch])
        }
        None => view_rambla(s, 0.5, lejos, 30.0, pitch),
    }
}
