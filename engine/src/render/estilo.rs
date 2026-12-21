//! [maqueta] Estilo visual: «Realista» (el aspecto de siempre) o «Maqueta» (estilizado pero fiel,
//! ver `docs/sistemas/estilo-maqueta.md`): los mismos edificios, materiales y geografía, con una
//! paleta más limpia, luz cálida, sombras más suaves, menos ruido de textura a lo lejos, agua y
//! vegetación más legibles, nubes y un desenfoque de maqueta (tilt-shift) opcional.
//!
//! Lo de este archivo es lógica pura (sin GPU): el ajuste de la paleta por material, de la luz
//! del día y los parámetros que van a los shaders. Los materiales de `palette.rs` no se tocan: el
//! ajuste se aplica al subir la paleta a la GPU, y un material que no está en la tabla (los que
//! agreguen otras épocas) recibe el ajuste genérico.

use crate::palette as p;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Estilo {
    /// El aspecto de antes de la v0.13.2, sin cambios.
    Realista,
    /// Estilizado pero fiel (por omisión en las opciones nuevas).
    #[default]
    Maqueta,
}

impl Estilo {
    pub fn nombre(self) -> &'static str {
        match self {
            Estilo::Realista => "Realista",
            Estilo::Maqueta => "Maqueta",
        }
    }

    pub fn from_name(s: &str) -> Option<Estilo> {
        match s.to_lowercase().as_str() {
            "realista" => Some(Estilo::Realista),
            "maqueta" => Some(Estilo::Maqueta),
            _ => None,
        }
    }

    /// `MOTOR_ESTILO=maqueta|realista` para las capturas y los bancos (sin pantalla no hay
    /// opciones); sin la variable, Realista: las capturas de siempre no cambian.
    pub fn del_entorno() -> Estilo {
        std::env::var("MOTOR_ESTILO").ok().and_then(|v| Estilo::from_name(&v)).unwrap_or(Estilo::Realista)
    }

    pub fn maqueta(self) -> bool {
        self == Estilo::Maqueta
    }
}

/// Cómo se ajusta un material en la Maqueta: saturación y valor (multiplicadores, en HSV sobre el
/// color sRGB), y cuánto se acerca la variante gastada a su material limpio (0 = nada).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Ajuste {
    sat: f32,
    val: f32,
}

const GENERICO: Ajuste = Ajuste { sat: 1.0, val: 1.02 };

/// Grupo de cada material conocido. Los números de material son los de `palette.rs`.
fn ajuste(m: p::Mat) -> Ajuste {
    match m {
        // Pastos y huertas: verdes más vivos y algo más claros (se leen como campo, no barro).
        p::GRASS | p::GRASS_DRY | p::GRASS_LUSH | p::GARDEN | p::PASTO_MATA => Ajuste { sat: 0.86, val: 1.0 },
        // Copas: más claras y saturadas, para que cada árbol se lea como una forma.
        p::LEAF | p::LEAF_DARK | p::LEAF_OMBU | p::LEAF_SAUCE | p::LEAF_ESPINILLO | p::LEAF_TALA | p::JUNCO => Ajuste { sat: 0.96, val: 1.10 },
        // Flores: más vivas (son pocas y chicas: si no, no se ven).
        p::CEIBO_FLOR | p::FLOR_AMARILLA | p::FLOR_VIOLETA | p::FLOR_BLANCA => Ajuste { sat: 1.1, val: 1.05 },
        // Tierra, arena, barro y caminos: un poco más cálidos.
        p::DIRT | p::SAND | p::MUD | p::DIRT_ROAD | p::SAND_WET | p::DUNE | p::FOREST_FLOOR | p::MARSH => Ajuste { sat: 0.95, val: 1.04 },
        // Piedra: más neutra y limpia.
        p::ROCK | p::COAST_ROCK | p::STONE | p::STONE_DARK | p::GRIS_PIEDRA | p::GRIS_PIEDRA_SUCIA | p::COBBLE | p::PLAZA => Ajuste { sat: 0.94, val: 1.04 },
        // Revoques a la cal: más claros y parejos.
        p::CAL | p::CAL_OCRE | p::CAL_ROSA | p::CAL_AZUL | p::CAL_HUESO | p::CAL_ALMAGRE | p::CAL_GRIS | p::OCRE_CLARO | p::BLANCO_PIEDRA | p::ROSA_VIEJO | p::AMARILLO_PALIDO | p::CELESTE_GASTADO | p::AZOTEA => Ajuste { sat: 1.0, val: 1.05 },
        p::CAL_SUCIA | p::OCRE_SUCIA | p::ROSA_SUCIA | p::AZUL_SUCIA | p::HUESO_SUCIA | p::ALMAGRE_SUCIA | p::GRIS_SUCIA | p::OCRE_CLARO_SUCIA => Ajuste { sat: 1.0, val: 1.05 },
        // Tejas, paja, ladrillo y madera: los tonos que hacen acogedora a la ciudad, algo más vivos.
        p::TILE | p::TILE_DARK | p::TILE_LIGHT | p::TILE_LIQUEN => Ajuste { sat: 0.94, val: 1.02 },
        p::THATCH | p::THATCH_DARK => Ajuste { sat: 0.94, val: 1.04 },
        p::BRICK | p::BRICK_DARK | p::ADOBE | p::ADOBE_DARK | p::QUINCHA | p::QUINCHA_DARK => Ajuste { sat: 0.98, val: 1.03 },
        p::WOOD | p::WOOD_DARK | p::TRUNK | p::TRUNK_GRAY | p::SHUTTER | p::TABLAS | p::TABLAS_GRIS | p::CARP_ROJIZA | p::CARP_GRIS | p::CARP_OCRE | p::FENCE | p::SCAFFOLD => Ajuste { sat: 1.0, val: 1.04 },
        // Vidrio, hierro, rejas, luz de gas y el agua de los arroyos: como están (tienen su dibujo
        // en el shader).
        p::WINDOW | p::IRON | p::REJA | p::HIERRO_FUNDIDO | p::LUZ_GAS | p::STREAM => Ajuste { sat: 1.0, val: 1.0 },
        _ => GENERICO,
    }
}

/// Variante gastada → material limpio (la Maqueta las acerca: menos manchas en las fachadas,
/// sin perder del todo el desgaste, que es parte de la ciudad real).
fn limpio(m: p::Mat) -> Option<(p::Mat, f32)> {
    let k = 0.4;
    Some(match m {
        p::CAL_SUCIA => (p::CAL, k),
        p::OCRE_SUCIA => (p::CAL_OCRE, k),
        p::ROSA_SUCIA => (p::CAL_ROSA, k),
        p::AZUL_SUCIA => (p::CAL_AZUL, k),
        p::HUESO_SUCIA => (p::CAL_HUESO, k),
        p::ALMAGRE_SUCIA => (p::CAL_ALMAGRE, k),
        p::GRIS_SUCIA => (p::CAL_GRIS, k),
        p::OCRE_CLARO_SUCIA => (p::OCRE_CLARO, k),
        p::GRIS_PIEDRA_SUCIA => (p::GRIS_PIEDRA, k),
        // Tejas, paja y ladrillo con su variante clara y oscura: menos contraste entre piezas.
        p::TILE_DARK | p::TILE_LIGHT | p::TILE_LIQUEN => (p::TILE, 0.3),
        p::THATCH_DARK => (p::THATCH, 0.3),
        p::BRICK_DARK => (p::BRICK, 0.3),
        _ => return None,
    })
}

fn rgb_a_hsv(c: [f32; 3]) -> [f32; 3] {
    let (r, g, b) = (c[0], c[1], c[2]);
    let mx = r.max(g).max(b);
    let mn = r.min(g).min(b);
    let d = mx - mn;
    let h = if d <= 1e-6 {
        0.0
    } else if mx == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if mx == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    [h / 6.0, if mx > 0.0 { d / mx } else { 0.0 }, mx]
}

fn hsv_a_rgb(c: [f32; 3]) -> [f32; 3] {
    let (h, s, v) = (c[0].rem_euclid(1.0) * 6.0, c[1], c[2]);
    let i = h.floor();
    let f = h - i;
    let (pp, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    match i as i32 {
        0 => [v, t, pp],
        1 => [q, v, pp],
        2 => [pp, v, t],
        3 => [pp, q, v],
        4 => [t, pp, v],
        _ => [v, pp, q],
    }
}

/// Color sRGB (0..1) de un material con el estilo dado. Realista: el de `palette.rs` tal cual.
pub fn color_material(e: Estilo, m: p::Mat) -> [f32; 3] {
    let a = |m: p::Mat| {
        let c = p::color(m);
        [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
    };
    let mut c = a(m);
    if e == Estilo::Realista {
        return c;
    }
    if let Some((l, k)) = limpio(m) {
        let b = a(l);
        c = [c[0] + (b[0] - c[0]) * k, c[1] + (b[1] - c[1]) * k, c[2] + (b[2] - c[2]) * k];
    }
    let aj = ajuste(m);
    let mut hsv = rgb_a_hsv(c);
    hsv[1] = (hsv[1] * aj.sat).min(1.0);
    hsv[2] = (hsv[2] * aj.val).min(1.0);
    hsv_a_rgb(hsv)
}

/// La paleta de la GPU (vec4 por material, sRGB) con el estilo dado.
pub fn paleta(e: Estilo, slots: usize) -> Vec<[f32; 4]> {
    let mut pal = vec![[0f32; 4]; slots];
    for (m, c) in pal.iter_mut().enumerate().take(p::COUNT.min(slots)) {
        let rgb = color_material(e, m as u8);
        *c = [rgb[0], rgb[1], rgb[2], 1.0];
    }
    pal
}

/// Luz del día con el estilo: en la Maqueta, sol más cálido, cielo más azul, horizonte algo más
/// dorado y más luz del cielo en la sombra (sombras más suaves y legibles). De noche casi igual.
pub fn ajustar_luz(e: Estilo, l: &mut super::Lighting) {
    if e == Estilo::Realista {
        return;
    }
    let dia = 1.0 - l.night;
    let mul = |v: glam::Vec3, m: glam::Vec3, k: f32| v * glam::Vec3::ONE.lerp(m, k);
    l.sun_color = mul(l.sun_color, glam::Vec3::new(1.06, 0.99, 0.86), dia);
    l.sky_top = mul(l.sky_top, glam::Vec3::new(0.92, 1.03, 1.12), dia);
    l.sky_horizon = mul(l.sky_horizon, glam::Vec3::new(1.04, 1.01, 0.95), dia);
    l.ambient *= 1.0 + 0.16 * dia;
}

/// Parámetros del estilo para los shaders (`Globals::estilo`): x = Maqueta (0 o 1); y, z, w
/// libres.
pub fn uniform(e: Estilo) -> [f32; 4] {
    [if e.maqueta() { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0]
}

/// Intensidad del desenfoque de maqueta (radio en píxeles a 720 de alto) según la distancia de la
/// cámara a lo que mira: nada a la altura de la calle (se vería raro), entero desde unos 350 m.
pub fn desenfoque_px(distancia: f32, alto_px: u32) -> f32 {
    let t = ((distancia - 90.0) / 260.0).clamp(0.0, 1.0);
    let t = t * t * (3.0 - 2.0 * t);
    t * 2.6 * alto_px as f32 / 720.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn realista_es_la_paleta_de_siempre() {
        for m in 0..p::COUNT as u8 {
            let c = p::color(m);
            assert_eq!(color_material(Estilo::Realista, m), [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]);
        }
    }

    #[test]
    fn la_maqueta_conserva_el_tono_de_cada_material() {
        // Las tejas siguen rojizas, el pasto verde, la cal clara: fiel a los materiales reales.
        for m in 1..p::COUNT as u8 {
            let r = color_material(Estilo::Realista, m);
            let q = color_material(Estilo::Maqueta, m);
            assert!(q.iter().all(|v| (0.0..=1.0).contains(v)), "material {m}: {q:?}");
            let (hr, hq) = (rgb_a_hsv(r), rgb_a_hsv(q));
            if hr[1] > 0.12 && limpio(m).is_none() {
                let d = (hr[0] - hq[0]).abs().min(1.0 - (hr[0] - hq[0]).abs());
                assert!(d < 0.02, "material {m} cambió de tono: {hr:?} → {hq:?}");
            }
            // Nunca más oscuro: la maqueta es más clara y legible, no más dramática.
            assert!(hq[2] + 1e-4 >= hr[2].min(0.95) * 0.97, "material {m} más oscuro: {hr:?} → {hq:?}");
        }
    }

    #[test]
    fn las_variantes_gastadas_se_acercan_a_la_limpia() {
        let d = |a: [f32; 3], b: [f32; 3]| (0..3).map(|i| (a[i] - b[i]).abs()).sum::<f32>();
        for (s, l) in [(p::CAL_SUCIA, p::CAL), (p::TILE_DARK, p::TILE), (p::OCRE_SUCIA, p::CAL_OCRE)] {
            let antes = d(color_material(Estilo::Realista, s), color_material(Estilo::Realista, l));
            let ahora = d(color_material(Estilo::Maqueta, s), color_material(Estilo::Maqueta, l));
            assert!(ahora < antes, "{s} → {l}: {antes} → {ahora}");
            assert!(ahora > 0.0, "{s} perdió el desgaste");
        }
    }

    #[test]
    fn hsv_ida_y_vuelta() {
        for c in [[0.2, 0.5, 0.9], [1.0, 0.0, 0.0], [0.3, 0.3, 0.3], [0.9, 0.8, 0.1], [0.0, 0.7, 0.2]] {
            let b = hsv_a_rgb(rgb_a_hsv(c));
            assert!((0..3).all(|i| (b[i] - c[i]).abs() < 1e-5), "{c:?} → {b:?}");
        }
    }

    #[test]
    fn el_desenfoque_no_actua_a_la_altura_de_la_calle() {
        assert_eq!(desenfoque_px(30.0, 720), 0.0);
        assert!(desenfoque_px(700.0, 720) > 2.0);
        assert!(desenfoque_px(200.0, 720) < desenfoque_px(300.0, 720));
    }

    #[test]
    fn la_luz_realista_no_cambia() {
        let mut l = super::super::lighting(10.5);
        let (s, a) = (l.sun_color, l.ambient);
        ajustar_luz(Estilo::Realista, &mut l);
        assert_eq!((l.sun_color, l.ambient), (s, a));
        ajustar_luz(Estilo::Maqueta, &mut l);
        assert!(l.ambient > a && l.sun_color.z < s.z);
    }

    #[test]
    fn opciones_viejas_cargan() {
        #[derive(Deserialize)]
        struct S {
            #[serde(default)]
            estilo: Estilo,
        }
        let s: S = serde_json::from_str("{}").unwrap();
        assert_eq!(s.estilo, Estilo::Maqueta);
        let s: S = serde_json::from_str("{\"estilo\":\"Realista\"}").unwrap();
        assert_eq!(s.estilo, Estilo::Realista);
    }
}
