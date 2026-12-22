//! [epoca4] La época 4, Art Déco y la Rambla (≈1930–1960; `docs/epocas/04-art-deco-rambla.md`):
//! el paso desde la época de la inmigración, el Crac, la decisión de la costanera, la rambla
//! por tramos ([`super::rambla`]), los primeros autos y ómnibus, y el turismo de playa.
//!
//! - **Paso de época** (`docs/epocas/03-inmigracion.md` §8): 5.000 habitantes [E], el puerto
//!   moderno, la usina eléctrica, el agua corriente y el acontecimiento del **Crac de los
//!   mercados de ultramar**. En el modo fiel llega entre 1929 y 1930 (la caída de la bolsa de
//!   Nueva York es de octubre de 1929 [F: conocimiento general]); en historia alternativa, con
//!   el puerto moderno y 4.000 habitantes, 1/36 por mes.
//! - **La decisión**: el trazado de la costanera, para siempre: **paseo amplio** o **avenida
//!   rápida** ([`Costanera`]). Después, la rambla se construye por tramos.
//! - **Secuelas del Crac**: unos [`MESES_SECUELAS`] meses con menos llegadas.
//! - **Turismo**: los hoteles de la rambla cobran por mes según los tramos abiertos; la playa
//!   cerca de la boca de un colector está sucia y rinde la mitad.
//! - **Autos y ómnibus**: los cuenta [`City::motor_por_dia`] (estaciones de servicio, estaciones
//!   de ómnibus y habitantes) y salen a la calle como agentes (`agentes::idm`).

use super::super::poblacion::Epoca;
use super::super::services::Kind;
use super::super::{City, START_YEAR};
use super::{tirada, Requisito};
use crate::buildings::Edits;
use crate::terrain::TerrainGen;
use glam::Vec2;
use serde::{Deserialize, Serialize};

/// Habitantes que pide el paso a la época 4 [E].
pub const HABITANTES_EPOCA4: i32 = 5000;
/// En historia alternativa, el Crac puede llegar con estos habitantes y el puerto moderno [E].
pub const HABITANTES_CRAC: i32 = 4000;
/// Años del Crac en el modo fiel (el último: llega seguro) [F: octubre de 1929].
pub const CRAC_DESDE: u32 = 1929;
pub const CRAC_HASTA: u32 = 1930;
/// Las secuelas del Crac: meses y factor de las llegadas [E].
pub const MESES_SECUELAS: u32 = 36;
pub const FACTOR_SECUELAS: f32 = 0.6;
/// Turismo: pesos por mes de cada hotel de la rambla, más por tramo abierto [E].
pub const TURISMO_BASE: i64 = 80;
pub const TURISMO_POR_TRAMO: i64 = 60;
/// Distancia de la boca de un colector a la que la playa está sucia (m) [E].
pub const PLAYA_SUCIA: f32 = 600.0;

/// El trazado de la costanera (la decisión del paso a la época 4).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Costanera {
    /// Paseo amplio: 9 m de baldosas, bancos, palmeras y escalinatas a la playa. Más valor del
    /// suelo frente al agua y más turismo; los autos van más despacio.
    #[default]
    Paseo,
    /// Avenida rápida: paseo angosto de 4 m, sin bancos ni palmeras. Más autos y ómnibus,
    /// menos valor frente al agua.
    Avenida,
}

impl Costanera {
    pub const ALL: [Costanera; 2] = [Costanera::Paseo, Costanera::Avenida];
    pub fn nombre(self) -> &'static str {
        match self {
            Costanera::Paseo => "Una rambla de paseo amplio",
            Costanera::Avenida => "Una avenida costera rápida",
        }
    }
    pub fn desc(self) -> &'static str {
        match self {
            Costanera::Paseo => "Baldosas, bancos, palmeras y escalinatas a la playa: la ciudad se vuelve hacia el agua. Sube el valor del suelo de la costa y el turismo; los autos van más despacio. Para siempre.",
            Costanera::Avenida => "Una calzada rápida con un paseo angosto: más autos y ómnibus, menos tiempo de viaje. El frente costero vale menos y llegan menos turistas. Para siempre.",
        }
    }
    /// Multiplicador del valor del suelo frente a la rambla y del turismo.
    pub fn factor(self) -> f32 {
        match self {
            Costanera::Paseo => 1.3,
            Costanera::Avenida => 0.8,
        }
    }
}

impl City {
    /// Requisitos para pasar a la época 4.
    pub fn requisitos_epoca4(&self) -> Vec<Requisito> {
        let hab = self.habitantes();
        vec![
            Requisito { texto: format!("{} habitantes (hay {})", super::super::game::fmt_thousands(HABITANTES_EPOCA4 as i64), super::super::game::fmt_thousands(hab as i64)), cumplido: hab >= HABITANTES_EPOCA4 },
            Requisito { texto: "Puerto moderno".into(), cumplido: self.services.count(Kind::PuertoModerno) > 0 },
            Requisito { texto: "Usina eléctrica".into(), cumplido: self.services.count(Kind::UsinaElectrica) > 0 },
            Requisito { texto: "Agua corriente".into(), cumplido: self.services.count(Kind::AguaCorriente) > 0 },
            Requisito {
                texto: match self.epoca.crac {
                    Some(m) => format!("El Crac de los mercados de ultramar (desde {} de {})", super::super::MONTHS[(m % 12) as usize], START_YEAR + m / 12),
                    None => "Acontecimiento: el Crac de los mercados de ultramar".into(),
                },
                cumplido: self.epoca.crac.is_some(),
            },
        ]
    }

    /// El acontecimiento del Crac (en la época 3).
    pub fn crac_mes(&mut self) -> Option<String> {
        if self.epoca.actual != Epoca::Inmigracion || self.epoca.crac.is_some() {
            return None;
        }
        let anio = START_YEAR + self.month / 12;
        let llega = if self.poblacion.fiel_historia {
            anio >= CRAC_HASTA || (anio >= CRAC_DESDE && tirada(self.month, 0xC4AC) < 1.0 / 6.0)
        } else {
            self.services.count(Kind::PuertoModerno) > 0 && self.habitantes() >= HABITANTES_CRAC && tirada(self.month, 0xC4AD) < 1.0 / 36.0
        };
        if !llega {
            return None;
        }
        self.epoca.crac = Some(self.month);
        self.epoca.secuelas_hasta = Some(self.month + MESES_SECUELAS);
        Some("El Crac de los mercados de ultramar: se derrumban los precios de la lana y la carne, cierran casas de comercio y llegan menos barcos. Se habla de obra pública para dar trabajo: una costanera junto al agua (panel de la época)".into())
    }

    /// Pasa a la época 4 con la decisión de la costanera. Con `forzar` no se miran los
    /// requisitos (demostración y pruebas). Traza la rambla (los tramos se construyen después).
    pub fn pasar_epoca4(&mut self, t: &TerrainGen, c: Costanera, forzar: bool) -> Result<(Edits, String), String> {
        if self.epoca.actual != Epoca::Inmigracion {
            return Err("La época 4 sigue a la de la inmigración".into());
        }
        if !forzar && !self.puede_pasar_epoca() {
            let faltan: Vec<String> = self.requisitos_epoca().into_iter().filter(|r| !r.cumplido).map(|r| r.texto).collect();
            return Err(format!("Todavía no: {}", faltan.join("; ")));
        }
        let mut res = self.resumen_epoca();
        res.lineas.push(format!("La costanera: {}", c.nombre().to_lowercase()));
        self.epoca.resumenes.push(res);
        self.epoca.mostrar_resumen = true;
        self.epoca.actual = Epoca::ArtDeco;
        self.epoca.desde_mes = self.month;
        self.epoca.costanera = Some(c);
        if self.epoca.crac.is_none() {
            self.epoca.crac = Some(self.month);
        }
        self.poblacion.epoca = Epoca::ArtDeco;
        self.trazar_rambla(t);
        let n = self.epoca.rambla.tramos.len();
        let aviso = format!(
            "Comienza la época «{}»: edificios de renta art déco, chalets y casas racionalistas, cines, garajes y estaciones de servicio; llegan los autos y los ómnibus. {}",
            Epoca::ArtDeco.nombre(),
            match n {
                0 => "No hay costa libre para la rambla".to_string(),
                1 => format!("La rambla se trazó en un tramo ({:.1} km): se construye desde el panel de la época", self.epoca.rambla.largo() / 1000.0),
                _ => format!("La rambla se trazó en {n} tramos ({:.1} km): se construyen de a uno desde el panel de la época", self.epoca.rambla.largo() / 1000.0),
            }
        );
        self.poblacion.anotar(self.month as i32, format!("Fin de la época de la inmigración. {}", aviso));
        Ok((Edits::default(), aviso))
    }

    /// Las llegadas del mes, más bajas durante las secuelas del Crac.
    pub fn factor_epoca4(&self) -> f32 {
        if self.epoca.secuelas_hasta.is_some_and(|m| self.month < m) {
            FACTOR_SECUELAS
        } else {
            1.0
        }
    }

    /// ¿La playa de la rambla está sucia (la boca de un colector cerca de un tramo abierto)?
    pub fn playa_sucia(&self) -> bool {
        self.services.of_kind(Kind::Colector).any(|b| self.distancia_rambla(b.c).is_some_and(|d| d < PLAYA_SUCIA))
    }

    /// Turismo del mes (pesos): los hoteles de la rambla, por los tramos abiertos.
    pub fn turismo(&self) -> i64 {
        let hoteles = self.services.count(Kind::HotelRambla) as i64;
        if hoteles == 0 {
            return 0;
        }
        let tramos = self.epoca.rambla.hechos() as i64;
        let f = self.epoca.costanera.map_or(1.0, |c| c.factor()) * if self.playa_sucia() { 0.5 } else { 1.0 };
        ((hoteles * (TURISMO_BASE + TURISMO_POR_TRAMO * tramos)) as f32 * f).round() as i64
    }

    /// Autos y ómnibus que salen por día [E]: las estaciones de servicio traen autos (y la gente
    /// que puede pagarlos); la estación de ómnibus, las líneas.
    pub fn motor_por_dia(&self) -> [u16; 2] {
        if !self.en_epoca(Epoca::ArtDeco) {
            return [0, 0];
        }
        let hab = self.habitantes().max(0) as u32;
        let nafta = self.services.count(Kind::EstacionServicio) as u32;
        let avenida = u32::from(self.epoca.costanera == Some(Costanera::Avenida));
        let autos = (hab / 400 + nafta * 8) * (2 + avenida) / 2;
        let omnibus = if self.services.count(Kind::EstacionOmnibus) > 0 { 6 + hab / 1500 + avenida * 4 } else { 0 };
        [autos.min(60) as u16, omnibus.min(24) as u16]
    }

    /// El mes de la época 4: la obra de la rambla y el turismo.
    pub(crate) fn epoca4_mes(&mut self, t: &TerrainGen, e: &mut Edits) -> Vec<String> {
        let mut news = Vec::new();
        if self.epoca.secuelas_hasta == Some(self.month) {
            news.push("Pasan las secuelas del Crac: vuelven los barcos y el comercio".into());
        }
        news.extend(self.rambla_mes(t, e));
        let tur = self.turismo();
        if tur > 0 {
            self.money += tur;
        }
        news
    }

    /// Lo que sube el valor del suelo en la época 4: la rambla (según la costanera), el gran
    /// edificio y los cines [E].
    pub fn valor_epoca4(&self, p: Vec2) -> f32 {
        if !self.en_epoca(Epoca::ArtDeco) {
            return 0.0;
        }
        let f = self.epoca.costanera.map_or(1.0, |c| c.factor());
        let rambla = self.distancia_rambla(p).map_or(0.0, |d| if d < 400.0 { 0.12 * f * (1.0 - d / 400.0) } else { 0.0 });
        let gran = self.services.of_kind(Kind::GranEdificio).map(|b| 0.06 * (-p.distance(b.c) / 500.0).exp()).fold(0.0f32, f32::max);
        let cine = self.services.of_kind(Kind::Cine).map(|b| 0.04 * (-p.distance(b.c) / 300.0).exp()).fold(0.0f32, f32::max);
        rambla + gran + cine
    }

    /// Líneas de la ficha de los servicios de la época 4.
    pub fn lineas_epoca4(&self, k: Kind) -> Vec<String> {
        let [autos, omnibus] = self.motor_por_dia();
        match k {
            Kind::GranEdificio => vec!["El edificio más alto de la ciudad: de noche, el faro de su torre se ve desde el río".into(), "Sube el valor del suelo alrededor".into()],
            Kind::Cine => vec!["Funciones a la tarde y a la noche: la marquesina ilumina la vereda".into()],
            Kind::EstacionServicio => vec![format!("Autos por día en la ciudad: {autos}")],
            Kind::EstacionOmnibus => vec![format!("Ómnibus por día: {omnibus}"), "Las líneas recorren las calles empedradas y la rambla".into()],
            Kind::HotelRambla => vec![
                format!("Turismo: {} pesos por mes ({} tramos de rambla abiertos)", self.turismo(), self.epoca.rambla.hechos()),
                if self.playa_sucia() { "La playa está sucia: hay un colector cerca de la rambla (rinde la mitad)".into() } else { "La playa está limpia".into() },
            ],
            _ => Vec::new(),
        }
    }
}
