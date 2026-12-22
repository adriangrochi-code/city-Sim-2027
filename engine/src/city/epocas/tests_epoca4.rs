//! [epoca4] Pruebas de la época 4, Art Déco y Rambla: el paso desde la época 3 con el Crac y
//! la costanera, el trazado y los tramos de la rambla, los servicios, los autos y ómnibus, las
//! casas de la época y guardar/cargar.

use super::epoca3::Ferrocarril;
use super::epoca4::*;
use super::rambla::*;
use super::tests::ciudad;
use super::*;
use crate::city::services::Kind;
use crate::city::City;
use crate::terrain::TerrainGen;

/// Un punto a 300 m de la plaza de la ciudad de prueba (la de `tests`), tierra adentro.
const SITIO: glam::Vec2 = glam::Vec2::new(13800.0, 16300.0);

/// Ciudad de prueba ya en la época 3.
fn ciudad_epoca3(t: &TerrainGen) -> City {
    let mut city = ciudad(t);
    city.pasar_epoca(t, Muralla::Conservar, true).unwrap();
    city.pasar_epoca3(t, Ferrocarril::Propio, true).unwrap();
    city
}

/// Ciudad de prueba ya en la época 4, con la costanera elegida.
fn ciudad_epoca4(t: &TerrainGen, c: Costanera) -> City {
    let mut city = ciudad_epoca3(t);
    city.pasar_epoca4(t, c, true).unwrap();
    city
}

#[test]
fn transicion_a_la_epoca4_con_el_crac() {
    let t = TerrainGen::new(1726);
    let mut city = ciudad_epoca3(&t);
    assert_eq!(city.epoca_siguiente(), Some(Epoca::ArtDeco));
    assert_eq!(city.requisitos_epoca().len(), 5);
    assert!(!city.puede_pasar_epoca());
    assert!(city.pasar_epoca4(&t, Costanera::Paseo, false).is_err(), "sin requisitos no se pasa");
    assert!(city.pasar_epoca(&t, Muralla::Derribar, true).is_err(), "con la muralla no se pasa a la época 4");
    // Modo fiel: el Crac llega a más tardar en 1930, no antes de 1929.
    let mut e = crate::buildings::Edits::default();
    city.month = (1920 - 1726) * 12;
    city.epoca_mes(&t, &mut e);
    assert!(city.epoca.crac.is_none(), "en 1920 no hay Crac");
    city.month = (CRAC_HASTA - 1726) * 12;
    let news = city.epoca_mes(&t, &mut e);
    assert!(city.epoca.crac.is_some() && news.iter().any(|n| n.contains("Crac")), "{news:?}");
    assert!(city.requisitos_epoca()[4].cumplido);
    assert!(city.factor_epoca4() < 1.0, "las secuelas del Crac bajan las llegadas");
    let (_, aviso) = city.pasar_epoca4(&t, Costanera::Avenida, true).unwrap();
    assert!(aviso.contains("Art Déco"), "{aviso}");
    assert_eq!(city.epoca.actual, Epoca::ArtDeco);
    assert_eq!(city.poblacion.epoca, Epoca::ArtDeco);
    assert_eq!(city.epoca.costanera, Some(Costanera::Avenida));
    assert_eq!(city.epoca.resumenes.len(), 3);
    assert!(city.epoca.resumenes[2].lineas.iter().any(|l| l.contains("costanera")));
    assert!(city.epoca_siguiente().is_none());
    assert!(city.pasar_epoca4(&t, Costanera::Paseo, true).is_err(), "la decisión es para siempre");
    city.month += MESES_SECUELAS + 1;
    assert_eq!(city.factor_epoca4(), 1.0);
}

#[test]
fn nada_de_la_epoca4_antes_de_la_transicion() {
    let t = TerrainGen::new(1726);
    let city = ciudad_epoca3(&t);
    for k in [Kind::GranEdificio, Kind::Cine, Kind::EstacionServicio, Kind::EstacionOmnibus, Kind::HotelRambla] {
        let (c, f) = city.service_site(k, SITIO);
        assert!(city.service_problem(&t, k, c, f).is_some_and(|m| m.contains("época")), "{k:?}");
    }
    assert_eq!(city.motor_por_dia(), [0, 0], "sin época 4 no hay autos");
    assert!(city.problema_tramo().is_some());
    let casa = city.lots.lots.values().find(|l| l.level >= 1).unwrap().id;
    assert_eq!(city.contexto_solar(casa, 2).epoca, 2, "en la época 3, el kit de la época 3");
}

#[test]
fn la_rambla_sigue_la_costa_y_se_abre_por_tramos() {
    let t = TerrainGen::new(1726);
    let mut city = ciudad_epoca4(&t, Costanera::Paseo);
    let r = city.epoca.rambla.clone();
    assert!(!r.tramos.is_empty(), "el mapa de prueba tiene costa cerca");
    assert!(r.largo() > 200.0 && r.largo() <= LARGO_MAXIMO + 50.0, "largo {}", r.largo());
    // El eje queda en tierra, cerca del agua, y es una calle válida (radio mínimo).
    for p in r.puntos() {
        assert!(!t.is_water(p.x, p.y), "{p}");
        let cerca = (0..16).any(|j| {
            let q = p + glam::Vec2::from_angle(j as f32 / 16.0 * std::f32::consts::TAU) * (DISTANCIA_COSTA * 2.5);
            t.height(q.x, q.y) < 0.5
        });
        assert!(cerca, "el agua lejos de {p}");
    }
    assert!(crate::city::roads::min_radius(&r.puntos()) >= 22.0);
    // Un tramo: se paga, tarda MESES_TRAMO meses y abre la calzada y el paseo.
    city.money = 1_000_000;
    let calles = city.net.edges.len();
    let dinero = city.money;
    city.empezar_tramo().unwrap();
    assert_eq!(city.money, dinero - COSTO_TRAMO);
    assert!(city.empezar_tramo().is_err(), "de a un tramo por vez");
    let mut e = crate::buildings::Edits::default();
    for _ in 0..MESES_TRAMO - 1 {
        city.month += 1;
        city.epoca_mes(&t, &mut e);
    }
    assert_eq!(city.epoca.rambla.hechos(), 0);
    city.month += 1;
    let news = city.epoca_mes(&t, &mut e);
    assert_eq!(city.epoca.rambla.hechos(), 1, "{news:?}");
    assert!(news.iter().any(|n| n.contains("rambla")));
    assert!(city.net.edges.len() > calles, "la calzada entra a la red");
    assert!(!city.epoca.rambla.luces.is_empty(), "farolas");
    assert!(e.voxels.values().any(|&m| m == crate::palette::ROSA_SUCIA), "baldosas del paseo");
    // El valor del suelo sube cerca de la rambla abierta.
    let p = city.epoca.rambla.puntos_tramo(0)[1];
    assert!(city.valor_epoca4(p) > 0.05);
    assert!(city.frente_rambla(p));
    assert!(city.distancia_rambla(p + glam::Vec2::new(5000.0, 0.0)).is_some_and(|d| d > 1000.0));
}

#[test]
fn servicios_turismo_y_autos() {
    let t = TerrainGen::new(1726);
    let mut city = ciudad_epoca4(&t, Costanera::Paseo);
    city.money = 2_000_000;
    // Un hotel no va lejos de la rambla.
    let (c, f) = city.service_site(Kind::HotelRambla, SITIO);
    assert!(city.service_problem(&t, Kind::HotelRambla, c, f).is_some());
    assert_eq!(city.turismo(), 0);
    let [a0, o0] = city.motor_por_dia();
    assert_eq!(o0, 0, "sin estación de ómnibus no hay ómnibus");
    let mut puestos = 0;
    for k in [Kind::EstacionServicio, Kind::EstacionOmnibus] {
        'buscar: for r in 1..12 {
            for j in 0..16 {
                let q = city.lots.plaza_center.unwrap() + glam::Vec2::from_angle(j as f32 / 16.0 * std::f32::consts::TAU) * (r as f32 * 60.0);
                let (c, f) = city.service_site(k, q);
                if city.service_problem(&t, k, c, f).is_none() {
                    city.place_service(&t, k, c, f).unwrap();
                    puestos += 1;
                    break 'buscar;
                }
            }
        }
    }
    assert_eq!(puestos, 2);
    let [a1, o1] = city.motor_por_dia();
    assert!(a1 > a0 && o1 > 0, "{a0} → {a1}, {o1}");
}

#[test]
fn casas_de_la_epoca4() {
    use crate::structures::epoca4::tipo4;
    let t = TerrainGen::new(1726);
    let mut city = ciudad_epoca4(&t, Costanera::Paseo);
    let casa = city.lots.lots.values().find(|l| l.level >= 1).unwrap().id;
    assert_eq!(city.contexto_solar(casa, 2).epoca, 3, "en la época 4, el kit de la época 4");
    city.fast_forward(&t, 12);
    let nuevas: Vec<_> = city.lots.lots.values().filter(|l| l.level > 0 && l.obra.is_some_and(|o| o.contexto.epoca >= 3)).map(|l| l.id).collect();
    assert!(!nuevas.is_empty(), "se levantan casas de la época 4");
    let tipos: std::collections::BTreeSet<u8> = nuevas.iter().filter_map(|&id| city.estilo_de_solar(id)).map(|e| e.e4).collect();
    assert!(tipos.iter().all(|&k| (tipo4::CHALET..=tipo4::GARAJE).contains(&k) || k == 0), "{tipos:?}");
}

#[test]
fn guardar_y_cargar_la_epoca4() {
    let t = TerrainGen::new(1726);
    let mut city = ciudad_epoca4(&t, Costanera::Paseo);
    city.money = 1_000_000;
    city.empezar_tramo().unwrap();
    city.fast_forward(&t, MESES_TRAMO + 1);
    assert_eq!(city.epoca.rambla.hechos(), 1);
    let data = crate::city::save::CityData::from_city(&city);
    let json = serde_json::to_string(&data).unwrap();
    let back: crate::city::save::CityData = serde_json::from_str(&json).unwrap();
    let mut c2 = back.to_city().unwrap();
    c2.rebuild_edits(&t);
    assert_eq!(c2.epoca, city.epoca);
    assert_eq!(c2.poblacion.epoca, Epoca::ArtDeco);
    // El paseo se dibuja igual al cargar.
    let mut a = crate::buildings::Edits::default();
    city.rambla_rebuild(&t, &mut a);
    let mut b = crate::buildings::Edits::default();
    c2.rambla_rebuild(&t, &mut b);
    assert_eq!(a.voxels, b.voxels);
    assert!(!a.voxels.is_empty());
    // Una partida de la v0.13 (sin lo de la época 4) carga como época 3.
    let mut v: serde_json::Value = serde_json::to_value(&data).unwrap();
    let ep = v.get_mut("epoca").unwrap().as_object_mut().unwrap();
    for k in ["crac", "secuelas_hasta", "costanera", "rambla", "avisada4"] {
        ep.remove(k);
    }
    ep.insert("actual".into(), serde_json::json!("Inmigracion"));
    let vieja: crate::city::save::CityData = serde_json::from_value(v).unwrap();
    let c3 = vieja.to_city().unwrap();
    assert_eq!(c3.epoca.actual, Epoca::Inmigracion);
    assert!(c3.epoca.rambla.tramos.is_empty() && c3.epoca.costanera.is_none());
}

/// En el mapa real la orilla es un escalonado de la grilla de alturas: la traza la sigue igual
/// y no arranca en la bahía del puerto.
#[test]
fn la_rambla_en_el_mapa_real() {
    let t = TerrainGen::montevideo();
    let plaza = crate::terrain::FOUNDING_REAL;
    let puerto = glam::Vec2::new(10630.0, 13877.0);
    let pts = trazar(&t, plaza, &|_| true, &[puerto]);
    let largo = crate::city::roads::polyline_length(&pts);
    assert!(largo > 600.0, "traza de {largo} m");
    for q in &pts {
        assert!(!t.is_water(q.x, q.y) && t.height(q.x, q.y) >= 0.5, "eje en el agua: {q:?}");
        assert!(q.distance(puerto) > LEJOS_PUERTO - 50.0);
    }
}
