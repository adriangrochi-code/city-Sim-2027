//! Recorrido automático para probar el motor sin intervención: mueve la cámara, construye,
//! excava, viaja lejos (streaming) y guarda capturas en puntos clave con métricas.
//! Funciona igual con ventana o sin pantalla.

use crate::menu::{Menu, MenuAction, Screen};
use crate::render::Renderer;
use crate::save;
use crate::ui::{self, paint::UiPainter, GameUi};
use crate::session::{memory_mb, Session};
use glam::Vec2;
use std::time::{Duration, Instant};

pub enum Act {
    /// Cámara: x, z, distancia, giro, inclinación.
    Cam([f32; 5]),
    Hour(f32),
    Smooth(bool),
    WaitIdle(&'static str),
    Shot(&'static str),
    /// Coloca una estructura del catálogo (índice, giro) en x, z.
    Place(usize, u32, f32, f32),
    /// Coloca usando el rayo del centro de la pantalla (como un clic).
    PlaceCenter(usize, u32),
    Dig(f32, f32, i32),
    Fill(f32, f32, i32),
    /// Viaja con la cámara hasta x, z en N cuadros (el mundo se va cargando en el camino).
    Travel(f32, f32, u32),
    /// Lleva la cámara al puente que construyó la demostración.
    Bridge,
    /// Cámara calculada a partir de la partida (un servicio, el muelle, la muralla…); si no
    /// hay nada que mirar, la deja donde está.
    CamFn(fn(&Session) -> Option<[f32; 5]>),
    /// Una acción del modo juego (fundar, trazar, zonificar, crecer); devuelve lo que pasó.
    Game(&'static str, fn(&mut Session) -> String),
    /// Captura con la interfaz del juego encima, después de prepararla (herramienta, ficha,
    /// avisos, panel) con la función dada.
    UiShot(&'static str, fn(&mut Session, &mut GameUi)),
    /// Captura con el menú (principal, pausa, cargar…) armado por la función dada.
    MenuShot(&'static str, fn(&mut Session, &mut GameUi, &mut Menu)),
    /// Guarda la partida, la vuelve a cargar (mundo regenerado desde el archivo) y compara.
    SaveLoad(&'static str),
    /// Mide el cuadro con y sin los vecinos dibujados.
    MedirVecinos(&'static str),
    /// [ia] Deja pasar unos cuadros (lo que cambió sin mover la cámara, como las rampas de las
    /// calles, se sube a la GPU antes de la captura).
    Cuadros(u32),
    /// Banco del juego: cuadros como en la ventana, con el desglose por sección (ver
    /// `bench::medir_juego`).
    MedirJuego(&'static str),
    /// [maqueta] Cambia el estilo visual (capturas antes/después).
    Estilo(crate::render::estilo::Estilo),
}

/// Interfaz para las capturas sin pantalla: contexto de egui, pintor y estado del juego.
struct TourUi {
    ctx: egui::Context,
    painter: UiPainter,
    game_ui: GameUi,
    menu: Menu,
    ms: Vec<f64>,
}

/// Paisajes del mapa real de Montevideo (`motor --mapa real --auto-test carpeta`): para revisar
/// el relieve, la costa, los médanos y los biomas con el mismo generador que usa el juego.
pub fn landscape_steps() -> Vec<Act> {
    use Act::*;
    let views: [(&'static str, [f32; 5]); 47] = [
        ("paisaje-general", [14000.0, 12500.0, 7000.0, 200.0, 50.0]),
        // Hidrografía oficial (IDE): la playa de Pocitos y los bañados del Carrasco y el Pantanoso.
        ("paisaje-playa-pocitos", [16500.0, 15000.0, 700.0, 200.0, 28.0]),
        ("paisaje-banado-carrasco", [24000.0, 5000.0, 1500.0, 230.0, 30.0]),
        ("paisaje-banado-pantanoso", [7000.0, 9000.0, 1200.0, 200.0, 32.0]),
        ("paisaje-ciudad-vieja", [11300.0, 14350.0, 900.0, 200.0, 38.0]),
        ("paisaje-medanos-carrasco", [22000.0, 13100.0, 520.0, 200.0, 30.0]),
        ("paisaje-costa-este-lejos", [21500.0, 13000.0, 2600.0, 230.0, 28.0]),
        ("paisaje-arroyo-monte", [12752.5, 5055.0, 260.0, 200.0, 38.0]),
        ("paisaje-cerro", [5924.0, 12270.0, 1600.0, 200.0, 32.0]),
        ("paisaje-miguelete-cerca", [10431.2, 9144.2, 45.0, 120.0, 14.0]),
        ("paisaje-miguelete-medio", [10431.2, 9144.2, 220.0, 120.0, 32.0]),
        ("paisaje-ladera-cerca", [9000.0, 9000.0, 120.0, 200.0, 30.0]),
        ("paisaje-isla-ratas", [8294.0, 12280.0, 420.0, 200.0, 32.0]),
        // La cámara no sale del mapa: la isla (x 36 200, z 18 400) se ve a 12 km, en el horizonte.
        ("paisaje-isla-flores", [24000.0, 18400.0, 300.0, 270.0, 3.0]),
        ("paisaje-cenital-este", [21500.0, 13000.0, 14000.0, 230.0, 85.0]),
        // Monte nativo de 1726 (bosque.bin): galería del Miguelete de cerca, a media distancia
        // y el monte del Miguelete alto (que hoy sigue en pie).
        ("vegetacion-galeria-cerca", [12140.0, 7560.0, 40.0, 200.0, 12.0]),
        ("vegetacion-galeria-media", [12120.0, 7600.0, 260.0, 210.0, 26.0]),
        ("vegetacion-monte-norte", [13000.0, 6140.0, 140.0, 160.0, 20.0]),
        // Flora baja por zonas, de cerca: bañado del Pantanoso, médanos de Carrasco y el Cerro.
        ("vegetacion-banado-cerca", [5840.0, 8300.0, 35.0, 200.0, 14.0]),
        ("vegetacion-medanos-cerca", [22600.0, 13150.0, 35.0, 180.0, 14.0]),
        ("vegetacion-cerro-cerca", [5900.0, 12350.0, 40.0, 200.0, 16.0]),
        // Afloramientos del basamento cristalino (CONEAT, rocas.bin): colina rocosa del
        // interior de cerca y de lejos, y la costa rocosa.
        ("roca-colina-cerca", [13480.0, 8480.0, 45.0, 200.0, 14.0]),
        ("roca-colina-media", [14640.0, 8200.0, 300.0, 200.0, 24.0]),
        ("roca-costa-cerca", [12580.0, 15240.0, 50.0, 200.0, 16.0]),
        // Puntas de piedra de la costa sur (costa.json): Punta Carretas y Punta Gorda de cerca.
        ("costa-punta-carretas", [15190.0, 17380.0, 150.0, 200.0, 22.0]),
        ("costa-punta-gorda", [22420.0, 13470.0, 150.0, 200.0, 22.0]),
        ("costa-isla-gaviotas", [20175.0, 13600.0, 260.0, 200.0, 18.0]),
        ("costa-punta-yeguas", [1120.0, 14000.0, 200.0, 200.0, 22.0]),
        ("costa-pocitos", [16100.0, 15400.0, 180.0, 200.0, 20.0]),
        // El mundo más allá del mapa (entorno amplio, amplio.bin): desde los bordes y las
        // esquinas mirando hacia afuera, y la vista más alta. La tierra tiene que llegar al
        // horizonte, sin cortes rectos contra el agua.
        ("mundo-borde-norte", [12000.0, 400.0, 1500.0, 0.0, 10.0]),
        ("mundo-borde-oeste", [400.0, 12000.0, 1500.0, 90.0, 10.0]),
        ("mundo-borde-este", [23600.0, 12000.0, 1500.0, 270.0, 10.0]),
        ("mundo-esquina-noroeste", [400.0, 400.0, 3000.0, 45.0, 14.0]),
        ("mundo-esquina-noreste", [23600.0, 400.0, 3000.0, 315.0, 14.0]),
        ("mundo-borde-sur-rio", [12000.0, 23600.0, 2500.0, 200.0, 8.0]),
        ("mundo-alto-norte", [12000.0, 2000.0, 15000.0, 0.0, 25.0]),
        ("mundo-general-maximo", [12000.0, 12000.0, 15000.0, 200.0, 45.0]),
        ("mundo-alto-este", [23600.0, 12000.0, 15000.0, 260.0, 14.0]),
        ("mundo-alto-rio-argentina", [2000.0, 23600.0, 15000.0, 135.0, 12.0]),
        // [atlas] Ecosistemas del atlas: chircal y pastizal ralo en el mapa jugable, monte
        // serrano en mosaico con roca en las sierras de Maldonado y bosque parque en Colonia
        // (entorno amplio).
        ("atlas-chircal-cerca", [13600.0, 7650.0, 45.0, 200.0, 14.0]),
        ("atlas-pastizal-ralo", [12100.0, 6500.0, 260.0, 200.0, 22.0]),
        ("atlas-serrano-cerca", [147000.0, -30500.0, 90.0, 200.0, 16.0]),
        ("atlas-serrano-lejos", [147000.0, -30500.0, 2500.0, 200.0, 20.0]),
        ("atlas-parque-colonia", [-70000.0, -72000.0, 140.0, 200.0, 16.0]),
        // [ciudad] Islas con su contorno real (islas.json): la de Flores en el entorno y la
        // Gorriti y la de Lobos en el entorno amplio (fuera del alcance de la cámara del juego).
        ("islas-flores", [36474.0, 18194.0, 650.0, 200.0, 24.0]),
        ("islas-gorriti", [123592.0, 19747.0, 1100.0, 200.0, 22.0]),
        ("islas-lobos", [131728.0, 27624.0, 800.0, 200.0, 22.0]),
    ];
    // `MOTOR_HORA=17.3` saca las vistas a esa hora (para revisar la luz baja).
    let hora = std::env::var("MOTOR_HORA").ok().and_then(|h| h.parse().ok()).unwrap_or(10.5);
    let mut out = vec![Hour(hora)];
    // `MOTOR_VISTAS=vegetacion` saca solo las vistas cuyo nombre contiene ese texto.
    let filtro = std::env::var("MOTOR_VISTAS").unwrap_or_default();
    // [agua en vóxeles] Varios filtros separados por coma (`MOTOR_VISTAS=costa,agua`).
    let pasa = |n: &str| filtro.split(',').any(|f| n.contains(f));
    for (name, cam) in views.into_iter().filter(|(n, _)| pasa(n)) {
        out.push(Cam(cam));
        out.push(WaitIdle(name));
        out.push(Shot(name));
    }
    // [agua en vóxeles] Agua y terreno en vóxeles: arroyo de cerca (con su cascada), bahía,
    // playa, ladera y caminos.
    // [ciudad] Agua quieta: una laguneta del bañado del Pantanoso y una laguna del entorno.
    let agua: [(&'static str, fn(&Session) -> Option<[f32; 5]>); 4] = [
        ("agua-arroyo-cerca", |s| cam_arroyo(s, 12752.5, 5055.0, 30.0)),
        ("agua-arroyo-medio", |s| cam_arroyo(s, 10900.0, 8200.0, 90.0)),
        ("agua-laguneta-banado", |s| cam_quieta(s, 6500.0, 8800.0, 0.4, 70.0)),
        ("agua-laguna", |s| cam_quieta(s, -12230.0, -13229.0, 1.0, 220.0)),
    ];
    for (name, f) in agua.into_iter().filter(|(n, _)| pasa(n)) {
        out.push(CamFn(f));
        out.push(WaitIdle(name));
        out.push(Shot(name));
    }
    let vistas_agua: [(&'static str, [f32; 5]); 4] = [
        ("agua-bahia", [9300.0, 13000.0, 900.0, 160.0, 24.0]),
        ("agua-playa-cerca", [16180.0, 15330.0, 45.0, 200.0, 22.0]),
        ("agua-costa-piedra-cerca", [15190.0, 17380.0, 40.0, 200.0, 24.0]),
        ("agua-ladera-cerca", [9000.0, 9000.0, 40.0, 200.0, 26.0]),
    ];
    for (name, cam) in vistas_agua.into_iter().filter(|(n, _)| pasa(n)) {
        out.push(Cam(cam));
        out.push(WaitIdle(name));
        out.push(Shot(name));
    }
    out
}

/// [agua en vóxeles] Cámara sobre el arroyo más cercano a (x, z), mirando aguas abajo.
fn cam_arroyo(s: &Session, x: f32, z: f32, dist: f32) -> Option<[f32; 5]> {
    let p = Vec2::new(x, z);
    let m = s.terrain.stream_water().into_iter().flatten().filter(|m| m.alcance > 4.0).min_by(|a, b| a.p.distance(p).total_cmp(&b.p.distance(p)))?;
    let yaw = m.corriente.y.atan2(m.corriente.x).to_degrees();
    Some([m.p.x, m.p.y, dist, yaw, 26.0])
}

/// [ciudad] Cámara sobre el agua quieta (laguna o laguneta de bañado) más cercana a (x, z) con
/// al menos `prof` m de agua.
fn cam_quieta(s: &Session, x: f32, z: f32, prof: f32, dist: f32) -> Option<[f32; 5]> {
    for r in 0..60 {
        let r = r as f32 * 40.0;
        let n = ((r / 20.0) as i32).max(1);
        for k in 0..n {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            let p = Vec2::new(x, z) + Vec2::from_angle(a) * r;
            if s.terrain.agua_quieta(p.x, p.y).is_some_and(|(_, h)| h >= prof) {
                return Some([p.x, p.y, dist, 200.0, 30.0]);
            }
        }
    }
    None
}

/// Recorrido del modo juego: funda la plaza, traza un damero y una calle curva, zonifica,
/// hace crecer la ciudad y saca capturas (general, de cerca sobre la curva y de noche).
pub fn city_steps() -> Vec<Act> {
    use crate::city::game_demo as d;
    use Act::*;
    if std::env::var("MOTOR_BANCO_JUEGO").is_ok() {
        return pasos_banco_juego();
    }
    if let Ok(v) = std::env::var("MOTOR_ESTILO_CAPTURAS") {
        return pasos_estilo(v == "3"); // [maqueta]
    }
    if std::env::var("MOTOR_SOLO_ARQ").is_ok() {
        return pasos_solo_arquitectura();
    }
    if std::env::var("MOTOR_EPOCA4").is_ok() {
        return pasos_epoca4(); // [epoca4]
    }
    if std::env::var("MOTOR_EPOCA3").is_ok() {
        return pasos_epoca3(); // [epoca3]
    }
    if std::env::var("MOTOR_EPOCA2").is_ok() {
        return pasos_epoca2();
    }
    if std::env::var("MOTOR_SOLO_PERSONAJES").is_ok() {
        return pasos_solo_personajes(); // [personajes]
    }
    if std::env::var("MOTOR_SOLO_IA").is_ok() {
        return pasos_solo_ia(); // [ia]
    }
    let c = d::PLAZA;
    let mut pasos = vec![
        Cam([c.x, c.y, 700.0, 200.0, 45.0]),
        Hour(10.5),
        WaitIdle("terreno virgen"),
        Game("fundar la plaza", d::found),
        Cam([c.x + 20.0, c.y + 30.0, 250.0, 200.0, 40.0]),
        WaitIdle("plaza fundada de cerca"),
        Shot("motor-plaza-fundada-cerca"),
        Cam([c.x + 20.0, c.y + 30.0, 700.0, 200.0, 40.0]),
        WaitIdle("plaza fundada de lejos"),
        Shot("motor-plaza-fundada-lejos"),
        Cam([c.x, c.y, 700.0, 200.0, 45.0]),
        Game("damero", d::grid),
        Game("calle curva", d::curve),
        Game("zonificar", d::zone),
        Game("servicios, puerto, muralla y campo", d::servicios),
        Game("escuelas, salud, seguridad y saneamiento", d::barrio),
        Game("puente", d::bridge),
        Bridge,
        WaitIdle("puente"),
        Shot("motor-puente"),
        Cam([c.x, c.y, 700.0, 200.0, 45.0]),
        WaitIdle("trazado"),
        Shot("motor-ciudad-trazado"),
        Game("crecer 60 meses", d::grow),
        WaitIdle("ciudad crecida"),
        Game("escuelas, salud y delito después de crecer", d::barrio_informe),
        Game("un mes al ritmo del juego", d::month_realtime),
        WaitIdle("re-mallado de un mes"),
        // Materiales de construcción: una cuadra levantada con lo que había (ver `city::materiales`).
        Game("una cuadra con lo que había", d::materiales),
        Hour(10.5),
        CamFn(d::view_materiales),
        WaitIdle("cuadra de materiales"),
        Shot("motor-materiales-cuadra"),
        UiShot("motor-ui-ficha-materiales", ui_ficha_materiales),
        UiShot("motor-ui-materiales", |s, u| {
            s.game.as_mut().unwrap().inspected = None;
            ui_detail(s, u, ui::Detail::Materiales)
        }),
        UiShot("motor-ui-colocar-sin-ladrillos", ui_colocar_sin_ladrillos),
        Game("devolver los ladrillos y la piedra", crate::city::game_demo::devolver_ladrillos),
        // Vecinos y vehículos: la mañana de un día hábil.
        Game("unir los pedazos del damero", d::unir_calles),
        Game("vecinos y vehículos", d::vecinos),
        Hour(7.5),
        CamFn(|s| d::calle_concurrida(s, 38.0, 30.0)),
        WaitIdle("vecinos de cerca"),
        Shot("motor-vecinos-cerca"),
        CamFn(|s| d::calle_concurrida(s, 110.0, 38.0)),
        WaitIdle("vecinos en las calles"),
        Shot("motor-vecinos-calles"),
        MedirVecinos("dibujo con y sin vecinos"),
        CamFn(|_| crate::city::game_demo::BRIDGE_AT.lock().unwrap().map(|p| [p.x, p.y, 34.0, 50.0, 24.0])),
        WaitIdle("vecinos en el puente"),
        Shot("motor-vecinos-puente"),
        Hour(10.5),
        Cam([c.x + 60.0, c.y + 40.0, 620.0, 215.0, 42.0]),
        WaitIdle("vista general"),
        Shot("motor-ciudad-general"),
        Cam([d::CURVE_VIEW.x, d::CURVE_VIEW.y, 110.0, 160.0, 38.0]),
        WaitIdle("curva de cerca"),
        Shot("motor-ciudad-curva"),
        Cam([c.x, c.y, 150.0, 200.0, 32.0]),
        WaitIdle("plaza de cerca"),
        Shot("motor-ciudad-plaza"),
        Cam([c.x + 60.0, c.y + 40.0, 520.0, 215.0, 40.0]),
        Hour(20.5),
        WaitIdle("noche"),
        Shot("motor-ciudad-noche"),
        // Servicios (Fase 2 #5): cada edificio de cerca, el puerto, la muralla, la iglesia en
        // obra, los faroles de noche y un incendio con sus ruinas.
        CamFn(d::view_lamps),
        WaitIdle("faroles de noche"),
        Shot("motor-servicios-faroles-noche"),
        Hour(10.5),
        Game("iglesia por fases", d::iglesia),
        CamFn(d::view_church),
        Hour(11.0),
        WaitIdle("iglesia en obra"),
        Shot("motor-servicios-iglesia"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Aljibe, 40.0)),
        Hour(11.0),
        WaitIdle("aljibe"),
        Shot("motor-servicios-aljibe"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Pozo, 28.0)),
        Hour(11.0),
        WaitIdle("pozo"),
        Shot("motor-servicios-pozo"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Aguadores, 50.0)),
        Hour(11.0),
        WaitIdle("aguadores"),
        Shot("motor-servicios-aguadores"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Serenos, 35.0)),
        Hour(11.0),
        WaitIdle("serenos"),
        Shot("motor-servicios-serenos"),
        CamFn(d::view_pier),
        Hour(11.0),
        WaitIdle("muelle"),
        Shot("motor-servicios-muelle"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Aduana, 75.0)),
        Hour(11.0),
        WaitIdle("aduana"),
        Shot("motor-servicios-aduana"),
        CamFn(d::view_wall),
        Hour(11.0),
        WaitIdle("muralla"),
        Shot("motor-servicios-muralla"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Lazareto, 95.0)),
        Hour(11.0),
        WaitIdle("lazareto"),
        Shot("motor-servicios-lazareto"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Chacra, 170.0)),
        Hour(11.0),
        WaitIdle("chacra"),
        Shot("motor-servicios-chacra"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Estancia, 120.0)),
        Hour(11.0),
        WaitIdle("estancia"),
        Shot("motor-servicios-estancia"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Horno, 75.0)),
        Hour(11.0),
        WaitIdle("horno"),
        Shot("motor-servicios-horno"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Cantera, 80.0)),
        Hour(11.0),
        WaitIdle("cantera"),
        Shot("motor-servicios-cantera"),
        // Educación, salud, seguridad y saneamiento: cada edificio de cerca, un basural y las capas.
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Escuela, 34.0)),
        Hour(11.0),
        WaitIdle("escuela"),
        Shot("motor-barrio-escuela"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Convento, 85.0)),
        Hour(11.0),
        WaitIdle("convento"),
        Shot("motor-barrio-convento"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Botica, 26.0)),
        Hour(11.0),
        WaitIdle("botica"),
        Shot("motor-barrio-botica"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Medico, 32.0)),
        Hour(11.0),
        WaitIdle("médico"),
        Shot("motor-barrio-medico"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Hospital, 85.0)),
        Hour(11.0),
        WaitIdle("hospital"),
        Shot("motor-barrio-hospital"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Carcel, 60.0)),
        Hour(11.0),
        WaitIdle("cárcel"),
        Shot("motor-barrio-carcel"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Alcalde, 18.0)),
        Hour(11.0),
        WaitIdle("alcalde"),
        Shot("motor-barrio-alcalde"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Basurero, 70.0)),
        Hour(11.0),
        WaitIdle("basurero"),
        Shot("motor-barrio-basurero"),
        CamFn(d::view_basural),
        Hour(11.0),
        WaitIdle("basural"),
        Shot("motor-barrio-basural"),
        Cam([c.x + 60.0, c.y + 40.0, 620.0, 215.0, 42.0]),
        Hour(11.0),
        WaitIdle("capas del barrio"),
        UiShot("motor-ui-capa-educacion", |s, u| ui_layer(s, u, crate::city::services::Layer::Educacion)),
        UiShot("motor-ui-capa-salud", |s, u| ui_layer(s, u, crate::city::services::Layer::Salud)),
        UiShot("motor-ui-capa-saneamiento", |s, u| ui_layer(s, u, crate::city::services::Layer::Saneamiento)),
        UiShot("motor-ui-capa-delito", |s, u| ui_layer(s, u, crate::city::services::Layer::Delito)),
        // Recursos del suelo, molestias y valor del suelo (ver `city::recursos`).
        UiShot("motor-ui-capa-valor", |s, u| ui_layer(s, u, crate::city::services::Layer::Valor)),
        Cam([c.x + 300.0, c.y - 20.0, 950.0, 215.0, 50.0]),
        WaitIdle("molestias"),
        UiShot("motor-ui-capa-molestias", |s, u| ui_capa_terreno(s, u, crate::city::services::Layer::Molestias, Vec2::new(300.0, 0.0))),
        UiShot("motor-ui-capa-valor-industria", |s, u| ui_layer(s, u, crate::city::services::Layer::Valor)),
        Cam([c.x + 1500.0, c.y - 1700.0, 5200.0, 200.0, 58.0]),
        WaitIdle("el campo de lejos"),
        UiShot("motor-ui-capa-cultivo", |s, u| ui_capa_terreno(s, u, crate::city::services::Layer::Cultivo, Vec2::new(1500.0, -1700.0))),
        UiShot("motor-ui-capa-pasturas", |s, u| ui_capa_terreno(s, u, crate::city::services::Layer::Pasturas, Vec2::new(1500.0, -1700.0))),
        UiShot("motor-ui-capa-piedra", |s, u| ui_capa_terreno(s, u, crate::city::services::Layer::Piedra, Vec2::new(1500.0, -1700.0))),
        UiShot("motor-ui-capa-arcilla", |s, u| ui_capa_terreno(s, u, crate::city::services::Layer::Arcilla, Vec2::new(1500.0, -1700.0))),
        UiShot("motor-ui-capa-arena", |s, u| ui_capa_terreno(s, u, crate::city::services::Layer::Arena, Vec2::new(1500.0, -1700.0))),
        UiShot("motor-ui-ficha-terreno", ui_ficha_terreno),
        UiShot("motor-ui-capa-cal", |s, u| ui_capa_terreno(s, u, crate::city::services::Layer::Cal, Vec2::new(1500.0, -1700.0))),
        // Materiales con tipo: la bahía con el Cerro (gneis), la Ciudad Vieja y el oeste.
        Cam([c.x - 2800.0, c.y - 1200.0, 6200.0, 200.0, 60.0]),
        WaitIdle("la bahía de lejos"),
        UiShot("motor-ui-capa-piedra-bahia", |s, u| ui_capa_terreno(s, u, crate::city::services::Layer::Piedra, Vec2::new(-4600.0, -1600.0))),
        UiShot("motor-ui-capa-arcilla-bahia", |s, u| ui_capa_terreno(s, u, crate::city::services::Layer::Arcilla, Vec2::new(-4600.0, -1600.0))),
        UiShot("motor-ui-capa-arena-bahia", |s, u| ui_capa_terreno(s, u, crate::city::services::Layer::Arena, Vec2::new(-4600.0, -1600.0))),
        UiShot("motor-ui-capa-cal-bahia", |s, u| ui_capa_terreno(s, u, crate::city::services::Layer::Cal, Vec2::new(-4600.0, -1600.0))),
        UiShot("motor-ui-ficha-terreno-cerro", |s, u| ui_ficha_terreno_en(s, u, crate::terrain::CERRO_REAL + Vec2::new(150.0, 150.0) - crate::city::game_demo::PLAZA)),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Cantera, 90.0)),
        WaitIdle("ficha de la cantera"),
        UiShot("motor-ui-ficha-cantera", |s, u| ui_ficha_servicio(s, u, crate::city::services::Kind::Cantera)),
        Cam([c.x + 60.0, c.y + 40.0, 620.0, 215.0, 42.0]),
        WaitIdle("capas del barrio (cajones)"),
        UiShot("motor-ui-cajon-educacion", |s, u| ui_grupo(s, u, crate::city::services::Grupo::Educacion)),
        UiShot("motor-ui-cajon-salud", |s, u| ui_grupo(s, u, crate::city::services::Grupo::Salud)),
        UiShot("motor-ui-cajon-seguridad", |s, u| ui_grupo(s, u, crate::city::services::Grupo::Seguridad)),
        UiShot("motor-ui-cajon-saneamiento", |s, u| ui_grupo(s, u, crate::city::services::Grupo::Saneamiento)),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Escuela, 120.0)),
        WaitIdle("ficha de la escuela"),
        UiShot("motor-ui-ficha-escuela", |s, u| ui_ficha_servicio(s, u, crate::city::services::Kind::Escuela)),
        Game("incendio con viento del oeste", d::incendio),
        CamFn(d::view_fire),
        Hour(11.0),
        WaitIdle("incendio"),
        Shot("motor-servicios-incendio"),
        UiShot("motor-ui-capa-fuego", |s, u| ui_layer(s, u, crate::city::services::Layer::Fuego)),
        Cam([c.x + 60.0, c.y + 40.0, 620.0, 215.0, 42.0]),
        Hour(11.0),
        WaitIdle("capa de agua"),
        UiShot("motor-ui-capa-agua", |s, u| ui_layer(s, u, crate::city::services::Layer::Agua)),
        UiShot("motor-ui-cajon-puerto", ui_port),
        CamFn(d::view_church),
        Hour(11.0),
        WaitIdle("ficha de la iglesia"),
        UiShot("motor-ui-ficha-iglesia", ui_church),
        Cam([c.x + 40.0, c.y + 30.0, 330.0, 205.0, 40.0]),
        WaitIdle("vista para la interfaz"),
        UiShot("motor-ui-barra", ui_toolbar),
        UiShot("motor-ui-trazar-calle", ui_trazar),
        UiShot("motor-ui-cajon-servicios", ui_services),
        UiShot("motor-ui-zonas", ui_zones),
        UiShot("motor-ui-detalle-pan", |s, u| ui_detail(s, u, ui::Detail::Recurso(crate::city::economy::Res::Pan))),
        UiShot("motor-ui-detalle-clima", |s, u| ui_detail(s, u, ui::Detail::Clima)),
        UiShot("motor-ui-detalle-vecinos", |s, u| ui_detail(s, u, ui::Detail::Opinion(0))),
        UiShot("motor-ui-transito", |s, u| ui_detail(s, u, ui::Detail::Transito)),
        UiShot("motor-ui-ficha-calle", ui_inspect_calle),
        UiShot("motor-ui-ficha", ui_inspect),
        UiShot("motor-ui-gaceta", ui_gazette),
        UiShot("motor-ui-panel", ui_panel),
        // La población: cuarenta años de historia y sus paneles.
        Game("cuarenta años de historia", d::historia),
        WaitIdle("ciudad con historia"),
        UiShot("motor-ui-poblacion", |s, u| ui_pob(s, u, ui::Detail::Poblacion(0))),
        UiShot("motor-ui-poblacion-desigualdad", |s, u| ui_pob(s, u, ui::Detail::Poblacion(1))),
        UiShot("motor-ui-poblacion-felicidad", |s, u| ui_pob(s, u, ui::Detail::Poblacion(2))),
        UiShot("motor-ui-poblacion-cronica", |s, u| ui_pob(s, u, ui::Detail::Poblacion(3))),
        UiShot("motor-ui-vecinos", ui_vecinos),
        UiShot("motor-ui-persona", ui_persona),
        // Desarrollo: tecnologías, escuelas, industrias, inversores y comercio exterior.
        Game("cinco años de desarrollo", d::desarrollo),
        WaitIdle("ciudad con industrias"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Saladero, 95.0)),
        Hour(11.0),
        WaitIdle("saladero"),
        Shot("motor-desarrollo-saladero"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Molino, 32.0)),
        Hour(11.0),
        WaitIdle("molino"),
        Shot("motor-desarrollo-molino"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Astillero, 60.0)),
        Hour(11.0),
        WaitIdle("carpintería de ribera"),
        Shot("motor-desarrollo-astillero"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::EscuelaOficios, 45.0)),
        Hour(11.0),
        WaitIdle("escuela de oficios"),
        Shot("motor-desarrollo-escuela-oficios"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::EscuelaNautica, 40.0)),
        Hour(11.0),
        WaitIdle("escuela de náutica"),
        Shot("motor-desarrollo-escuela-nautica"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Imprenta, 28.0)),
        Hour(11.0),
        WaitIdle("imprenta"),
        Shot("motor-desarrollo-imprenta"),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Saladero, 150.0)),
        WaitIdle("ficha del saladero"),
        UiShot("motor-ui-ficha-saladero", |s, u| {
            u.detail = None;
            ui_ficha_servicio(s, u, crate::city::services::Kind::Saladero)
        }),
        Cam([c.x + 40.0, c.y + 30.0, 330.0, 205.0, 40.0]),
        WaitIdle("vista para el panel de desarrollo"),
        UiShot("motor-ui-desarrollo-cajon", |s, u| ui_desarrollo(s, u, None)),
        UiShot("motor-ui-desarrollo-tecnologias", |s, u| ui_desarrollo(s, u, Some(0))),
        UiShot("motor-ui-desarrollo-saberes", |s, u| ui_desarrollo(s, u, Some(1))),
        UiShot("motor-ui-desarrollo-industria", |s, u| ui_desarrollo(s, u, Some(2))),
        UiShot("motor-ui-desarrollo-fomento", |s, u| ui_desarrollo(s, u, Some(3))),
        UiShot("motor-ui-desarrollo-comercio", |s, u| ui_desarrollo(s, u, Some(4))),
        UiShot("motor-ui-cajon-produccion", ui_produccion),
        // Arquitectura: la ciudad crecida de cerca y seis calles de muestra de cada época (ver
        // `city::arquitectura` y docs/sistemas/arquitectura-colonial.md).
        Game("medir los edificios de los solares", d::medir),
        Hour(10.0),
        Cam([c.x + 40.0, c.y - 60.0, 95.0, 215.0, 26.0]),
        WaitIdle("calles del centro de cerca"),
        Shot("motor-arq-ciudad-centro"),
        Cam([c.x - 120.0, c.y - 250.0, 110.0, 160.0, 28.0]),
        WaitIdle("calles del sur de cerca"),
        Shot("motor-arq-ciudad-sur"),
        Cam([c.x + 200.0, c.y + 20.0, 120.0, 250.0, 30.0]),
        WaitIdle("calles del este de cerca"),
        Shot("motor-arq-ciudad-este"),
    ];
    let mut resto = vec![
        // Guardar y cargar: la ciudad cargada tiene que verse igual que la general.
        Cam([c.x + 60.0, c.y + 40.0, 620.0, 215.0, 42.0]),
        SaveLoad("guardar y cargar la ciudad"),
        WaitIdle("ciudad cargada"),
        Shot("motor-ciudad-cargada"),
        Cam([c.x + 40.0, c.y + 30.0, 330.0, 205.0, 40.0]),
        WaitIdle("vista para el menú de pausa"),
        MenuShot("motor-menu-pausa", menu_pause),
        Cam(crate::menu::BACKGROUND_CAM),
        Hour(crate::menu::BACKGROUND_HOUR),
        WaitIdle("fondo del menú principal"),
        MenuShot("motor-menu-principal", menu_main),
        MenuShot("motor-menu-cargar", menu_load),
        MenuShot("motor-menu-opciones", menu_options),
        MenuShot("motor-menu-nueva", menu_new),
    ];
    pasos.extend(pasos_arquitectura());
    pasos.append(&mut resto);
    pasos
}

/// Calles de muestra de cada época y sus capturas (ver `city::arquitectura`).
fn pasos_arquitectura() -> Vec<Act> {
    use crate::city::game_demo as d;
    use Act::*;
    vec![
        Game("calles de muestra de cada época", d::arquitectura),
        Game("medir con las calles de muestra", d::medir),
        Hour(10.0),
        CamFn(|_| d::view_arquitectura(1, 24.0, 46.0, 70.0, 32.0)),
        WaitIdle("ranchos de 1732"),
        Shot("motor-arq-ranchos-1732"),
        Hour(10.0),
        CamFn(|_| d::view_arquitectura(2, 21.0, 40.0, 50.0, 28.0)),
        WaitIdle("casas de teja de 1760"),
        Shot("motor-arq-teja-1760"),
        Hour(10.0),
        CamFn(|_| d::view_arquitectura(3, 21.0, 40.0, 50.0, 28.0)),
        WaitIdle("casas de azotea de 1805"),
        Shot("motor-arq-azotea-1805"),
        // [ciudad] De cerca: rejas, faroles de fachada y llamadores (modelos de detalle).
        Hour(10.0),
        CamFn(|_| d::view_arquitectura(3, 18.0, 13.0, 38.0, 9.0)),
        WaitIdle("rejas y faroles de 1805 de cerca"),
        Shot("motor-arq-fachadas-detalle"),
        Hour(10.0),
        CamFn(|_| d::view_arquitectura(3, 0.0, 75.0, -35.0, 50.0)),
        WaitIdle("azoteas y patios de 1805 desde arriba"),
        Shot("motor-arq-azotea-1805-patios"),
        Hour(10.0),
        CamFn(|_| d::view_arquitectura(4, 21.0, 40.0, 50.0, 28.0)),
        WaitIdle("casas de altos de 1822"),
        Shot("motor-arq-altos-1822"),
        Hour(10.0),
        CamFn(|_| d::view_arquitectura(0, 21.0, 40.0, 50.0, 28.0)),
        WaitIdle("comercio y pulperías de 1795"),
        Shot("motor-arq-comercio-1795"),
        Hour(10.0),
        CamFn(d::view_esquina),
        WaitIdle("una esquina"),
        Shot("motor-arq-esquina"),
        Hour(10.0),
        CamFn(|_| d::view_arquitectura(5, 20.0, 60.0, 40.0, 32.0)),
        WaitIdle("quintas de 1812"),
        Shot("motor-arq-quintas-1812"),
    ]
}

/// Recorrido de la época 2, Ciudad Nueva (`MOTOR_EPOCA2=1`): la ciudad colonial de la
/// demostración, el paso de época, el ensanche, gas, teatro, agua corriente y colector, unos
/// años de crecimiento, calles de muestra, capturas de día y de noche, y guardar y cargar.
fn pasos_epoca2() -> Vec<Act> {
    use crate::city::game_demo as d;
    use crate::city::game_demo2 as d2;
    use crate::city::services::Kind;
    use Act::*;
    let c = d::PLAZA;
    vec![
        Cam([c.x, c.y, 700.0, 200.0, 45.0]),
        Hour(10.5),
        Game("fundar la plaza", d::found),
        Game("damero", d::grid),
        Game("calle curva", d::curve),
        Game("zonificar", d::zone),
        Game("servicios, puerto, muralla y campo", d::servicios),
        Game("escuelas, salud, seguridad y saneamiento", d::barrio),
        Game("crecer 60 meses", d::grow),
        Game("iglesia matriz", d::iglesia),
        Cam([c.x + 60.0, c.y + 40.0, 620.0, 215.0, 42.0]),
        WaitIdle("la ciudad colonial"),
        Shot("epoca2-00-ciudad-colonial"),
        Game("pasar a la Ciudad Nueva", d2::pasar),
        UiShot("epoca2-ui-resumen", |s, u| ui_detail(s, u, ui::Detail::Epoca(1))),
        Game("ensanche sobre el ejido", d2::ensanche),
        Hour(10.0),
        CamFn(|s| d2::view_ensanche(s, 0.5, 520.0, 52.0)),
        WaitIdle("ensanche trazado"),
        Shot("epoca2-01-ensanche-trazado"),
        Game("zonificar el ensanche", d2::zonificar),
        Game("usina de gas, teatro, agua corriente y colector", d2::servicios),
        Game("cuatro años de Ciudad Nueva", d2::crecer),
        Game("calles de muestra de la época 2", d2::muestras),
        Game("medir los edificios de los solares", d::medir),
        Hour(10.0),
        Hour(10.0),
        CamFn(|s| d2::view_ensanche(s, 0.5, 420.0, 40.0)),
        WaitIdle("ensanche crecido"),
        Shot("epoca2-02-ensanche-general"),
        Hour(10.0),
        CamFn(|s| d2::view_ensanche(s, 0.35, 90.0, 22.0)),
        WaitIdle("bulevar"),
        Shot("epoca2-03-bulevar"),
        Hour(10.0),
        CamFn(|_| d2::view_muestra(0, 21.0, 40.0, 50.0, 26.0)),
        WaitIdle("casas neoclásicas de patio"),
        Shot("epoca2-04-casas-neoclasicas"),
        Hour(10.0),
        CamFn(|_| d2::view_muestra(1, 21.0, 46.0, 50.0, 26.0)),
        WaitIdle("casas de altos"),
        Shot("epoca2-05-casas-de-altos"),
        // [ciudad] De cerca: balcones con macetas, faroles de gas de fachada y llamadores.
        Hour(10.0),
        CamFn(|_| d2::view_muestra(1, 18.0, 15.0, 35.0, 14.0)),
        WaitIdle("fachadas de la época 2 de cerca"),
        Shot("epoca2-05b-fachadas-detalle"),
        Hour(10.0),
        CamFn(|_| d2::view_muestra(2, 21.0, 42.0, 50.0, 26.0)),
        WaitIdle("almacenes"),
        Shot("epoca2-06-almacenes"),
        Hour(10.0),
        CamFn(|_| d2::view_muestra(3, 21.0, 42.0, 50.0, 26.0)),
        WaitIdle("calle vieja modernizada"),
        Shot("epoca2-07-calle-mixta"),
        Hour(10.0),
        CamFn(|s| d2::view_servicio(s, Kind::Teatro, 95.0, 24.0)),
        WaitIdle("teatro"),
        Shot("epoca2-08-teatro"),
        Hour(10.0),
        CamFn(|s| d2::view_servicio(s, Kind::UsinaGas, 80.0, 30.0)),
        WaitIdle("usina de gas"),
        Shot("epoca2-09-usina-gas"),
        Hour(10.0),
        CamFn(|s| d2::view_plaza(s, 110.0, 34.0)),
        WaitIdle("plaza del ensanche"),
        Shot("epoca2-10-plaza-ensanche"),
        Hour(10.0),
        CamFn(|s| d2::view_servicio(s, Kind::AguaCorriente, 70.0, 28.0)),
        WaitIdle("agua corriente"),
        Shot("epoca2-11-agua-corriente"),
        // De noche: los faroles de gas.
        Hour(21.5),
        Hour(21.5),
        CamFn(|s| d2::view_ensanche(s, 0.35, 90.0, 22.0)),
        WaitIdle("bulevar de noche"),
        Shot("epoca2-12-noche-bulevar"),
        Hour(21.5),
        CamFn(|_| d2::view_muestra(3, 21.0, 42.0, 50.0, 26.0)),
        WaitIdle("calle vieja de noche"),
        Shot("epoca2-13-noche-calle-mixta"),
        Hour(21.5),
        CamFn(|s| d2::view_plaza(s, 110.0, 34.0)),
        WaitIdle("plaza de noche"),
        Shot("epoca2-14-noche-plaza"),
        Hour(21.5),
        CamFn(|s| d2::view_ensanche(s, 0.5, 420.0, 40.0)),
        WaitIdle("la ciudad de noche"),
        Shot("epoca2-15-noche-general"),
        Hour(10.5),
        Cam([c.x + 60.0, c.y + 40.0, 620.0, 215.0, 42.0]),
        UiShot("epoca2-ui-epoca", |s, u| ui_detail(s, u, ui::Detail::Epoca(0))),
        UiShot("epoca2-ui-ficha-reformada", |s, u| {
            u.open = None;
            u.detail = None;
            let g = s.game.as_mut().unwrap();
            g.set_tool(7);
            g.inspected = None;
            if let Some(p) = d2::solar_colonial(s) {
                let g = s.game.as_mut().unwrap();
                g.inspected = Some(p);
                g.hover = Some(p);
            }
        }),
        UiShot("epoca2-ui-servicios-seguridad", |s, u| ui_grupo(s, u, crate::city::services::Grupo::Seguridad)),
        Cam([c.x + 60.0, c.y + 40.0, 620.0, 215.0, 42.0]),
        SaveLoad("guardar y cargar la Ciudad Nueva"),
        CamFn(|s| d2::view_ensanche(s, 0.5, 420.0, 40.0)),
        WaitIdle("Ciudad Nueva cargada"),
        Shot("epoca2-16-cargada"),
    ]
}

// [epoca3]
/// Recorrido de la época 3, Inmigración (`MOTOR_EPOCA3=1`): la ciudad colonial y la Ciudad
/// Nueva de las demostraciones anteriores (sin capturas), el paso a la época 3 con el
/// ferrocarril propio, la estación, la usina eléctrica, los tranvías, el hotel de inmigrantes y
/// el puerto moderno, cuatro años de crecimiento, calles de muestra con el kit de la época,
/// capturas de día y de noche, y guardar y cargar.
/// Banco del juego (`MOTOR_BANCO_JUEGO=1 motor --demo-ciudad carpeta`): la ciudad poblada de la
/// época 1 (y con `MOTOR_BANCO_JUEGO=3`, también la de la época 3), medida cuadro a cuadro como
/// en la ventana (ver `bench::medir_juego`).
fn pasos_banco_juego() -> Vec<Act> {
    use crate::city::game_demo as d;
    use crate::city::game_demo2 as d2;
    use crate::city::game_demo3 as d3;
    use Act::*;
    let c = d::PLAZA;
    let mut v = vec![
        Cam([c.x, c.y, 700.0, 200.0, 45.0]),
        Hour(10.5),
        Game("fundar la plaza", d::found),
        Game("damero", d::grid),
        Game("calle curva", d::curve),
        Game("zonificar", d::zone),
        Game("servicios, puerto, muralla y campo", d::servicios),
        Game("escuelas, salud, seguridad y saneamiento", d::barrio),
        Game("crecer 60 meses", d::grow),
        Game("unir los pedazos del damero", d::unir_calles),
        Game("vecinos y vehículos", d::vecinos),
    ];
    let epoca3 = std::env::var("MOTOR_BANCO_JUEGO").is_ok_and(|x| x == "3" || x == "4"); // [epoca4]
    let epoca4 = std::env::var("MOTOR_BANCO_JUEGO").is_ok_and(|x| x == "4");
    if !epoca3 {
        v.extend([CamFn(|s| d::calle_concurrida(s, 38.0, 30.0)), WaitIdle("calle concurrida"), MedirJuego("época 1")]);
        return v;
    }
    v.extend([
        Game("iglesia matriz", d::iglesia),
        Game("pasar a la Ciudad Nueva", d2::pasar),
        Game("ensanche sobre el ejido", d2::ensanche),
        Game("zonificar el ensanche", d2::zonificar),
        Game("usina de gas, teatro, agua corriente y colector", d2::servicios),
        Game("cuatro años de Ciudad Nueva", d2::crecer),
        Game("pasar a la época de la inmigración", d3::pasar),
        Game("estación, usina eléctrica, tranvías, hotel de inmigrantes y puerto", d3::servicios),
        Game("barrio de fábricas", d3::zonificar),
        Game("cuatro años de inmigración", d3::crecer),
        Game("vecinos y vehículos", d::vecinos),
        Hour(10.5),
        CamFn(|s| d::calle_concurrida(s, 38.0, 30.0)),
        WaitIdle("calle concurrida"),
        MedirJuego("época 3"),
    ]);
    // [epoca4] Con `MOTOR_BANCO_JUEGO=4`, también la ciudad de la época 4 (rambla, autos).
    if epoca4 {
        use crate::city::game_demo4 as d4;
        v.extend([
            Game("pasar a la época del Art Déco", d4::pasar),
            Game("la rambla, tramo por tramo", d4::rambla),
            Game("gran edificio, cine, estaciones y hotel", d4::servicios),
            Game("renta frente a la rambla", d4::zonificar),
            Game("dos años de época 4", d4::crecer),
            Game("vecinos y vehículos", d::vecinos),
            Hour(10.5),
            CamFn(|s| d::calle_concurrida(s, 38.0, 30.0)),
            WaitIdle("calle concurrida"),
            MedirJuego("época 4"),
        ]);
    }
    v
}

/// [maqueta] Capturas antes/después del estilo (`MOTOR_ESTILO_CAPTURAS=1`, o `=3` con la época
/// 3): la misma vista con Realista y con Maqueta, de cerca, a media altura, de lejos y de noche.
fn pasos_estilo(epoca3: bool) -> Vec<Act> {
    use crate::city::game_demo as d;
    use crate::render::estilo::Estilo::{Maqueta, Realista};
    use Act::*;
    let c = d::PLAZA;
    let mut pasos = vec![
        Cam([c.x, c.y, 700.0, 200.0, 45.0]),
        Hour(10.5),
        Game("fundar la plaza", d::found),
        Game("damero", d::grid),
        Game("calle curva", d::curve),
        Game("zonificar", d::zone),
        Game("servicios, puerto, muralla y campo", d::servicios),
        Game("escuelas, salud, seguridad y saneamiento", d::barrio),
        Game("crecer 60 meses", d::grow),
        Game("iglesia matriz", d::iglesia),
    ];
    let vistas: Vec<(&'static str, &'static str, [f32; 5], f32)> = if epoca3 {
        use crate::city::game_demo2 as d2;
        use crate::city::game_demo3 as d3;
        pasos.extend([
            Game("pasar a la Ciudad Nueva", d2::pasar),
            Game("ensanche sobre el ejido", d2::ensanche),
            Game("zonificar el ensanche", d2::zonificar),
            Game("usina de gas, teatro, agua corriente y colector", d2::servicios),
            Game("cuatro años de Ciudad Nueva", d2::crecer),
            Game("pasar a la época de la inmigración", d3::pasar),
            Game("estación, usina eléctrica, tranvías, hotel de inmigrantes y puerto", d3::servicios),
            Game("barrio de fábricas", d3::zonificar),
            Game("cuatro años de inmigración", d3::crecer),
        ]);
        vec![
            ("maqueta-e3-general-realista", "maqueta-e3-general-maqueta", [c.x + 60.0, c.y + 40.0, 620.0, 215.0, 42.0], 10.0),
            ("maqueta-e3-cerca-realista", "maqueta-e3-cerca-maqueta", [c.x + 20.0, c.y + 30.0, 160.0, 215.0, 30.0], 10.0),
        ]
    } else {
        vec![
            ("maqueta-cerca-realista", "maqueta-cerca-maqueta", [c.x, c.y, 150.0, 200.0, 32.0], 10.5),
            ("maqueta-curva-realista", "maqueta-curva-maqueta", [d::CURVE_VIEW.x, d::CURVE_VIEW.y, 110.0, 160.0, 38.0], 10.5),
            ("maqueta-media-realista", "maqueta-media-maqueta", [c.x + 60.0, c.y + 40.0, 520.0, 215.0, 40.0], 10.5),
            ("maqueta-lejos-realista", "maqueta-lejos-maqueta", [c.x + 200.0, c.y + 200.0, 1800.0, 215.0, 34.0], 16.5),
            ("maqueta-noche-realista", "maqueta-noche-maqueta", [c.x + 60.0, c.y + 40.0, 520.0, 215.0, 40.0], 20.5),
        ]
    };
    for (antes, despues, cam, hora) in vistas {
        pasos.extend([Hour(hora), Cam(cam), Estilo(Realista), WaitIdle(antes), Shot(antes), Estilo(Maqueta), Shot(despues)]);
    }
    pasos
}

// [epoca4]
/// Recorrido de la época 4, Art Déco y Rambla (`MOTOR_EPOCA4=1`): la ciudad de las tres
/// demostraciones anteriores (sin capturas), el paso a la época 4 con la rambla de paseo
/// amplio, los tramos de la rambla, el gran edificio, el cine, las estaciones de servicio y de
/// ómnibus, el hotel de la rambla, dos años de crecimiento, calles de muestra con el kit de la
/// época, autos y ómnibus, capturas de día y de noche, y guardar y cargar.
fn pasos_epoca4() -> Vec<Act> {
    use crate::city::game_demo as d;
    use crate::city::game_demo2 as d2;
    use crate::city::game_demo3 as d3;
    use crate::city::game_demo4 as d4;
    use crate::city::services::Kind;
    use Act::*;
    let c = d::PLAZA;
    vec![
        Cam([c.x, c.y, 700.0, 200.0, 45.0]),
        Hour(10.5),
        Game("fundar la plaza", d::found),
        Game("damero", d::grid),
        Game("calle curva", d::curve),
        Game("zonificar", d::zone),
        Game("servicios, puerto, muralla y campo", d::servicios),
        Game("escuelas, salud, seguridad y saneamiento", d::barrio),
        Game("crecer 60 meses", d::grow),
        Game("iglesia matriz", d::iglesia),
        Game("pasar a la Ciudad Nueva", d2::pasar),
        Game("ensanche sobre el ejido", d2::ensanche),
        Game("zonificar el ensanche", d2::zonificar),
        Game("usina de gas, teatro, agua corriente y colector", d2::servicios),
        Game("cuatro años de Ciudad Nueva", d2::crecer),
        Game("pasar a la época de la inmigración", d3::pasar),
        Game("estación, usina eléctrica, tranvías, hotel de inmigrantes y puerto", d3::servicios),
        Game("barrio de fábricas", d3::zonificar),
        Game("cuatro años de inmigración", d3::crecer),
        Hour(10.0),
        Cam([c.x + 60.0, c.y + 40.0, 620.0, 215.0, 42.0]),
        WaitIdle("la ciudad de la inmigración"),
        Shot("epoca4-00-inmigracion"),
        Game("pasar a la época del Art Déco", d4::pasar),
        UiShot("epoca4-ui-resumen", |s, u| ui_detail(s, u, ui::Detail::Epoca(1))),
        Game("la rambla, tramo por tramo", d4::rambla),
        Game("gran edificio, cine, estaciones y hotel", d4::servicios),
        Game("renta frente a la rambla", d4::zonificar),
        Game("dos años de época 4", d4::crecer),
        Game("calles de muestra de la época 4", d4::muestras),
        Game("medir los edificios de los solares", d::medir),
        Game("vecinos y vehículos", d::vecinos),
        Hour(10.0),
        Hour(10.0),
        Cam([c.x + 60.0, c.y + 40.0, 620.0, 215.0, 42.0]),
        WaitIdle("la ciudad del Art Déco"),
        Shot("epoca4-01-general"),
        Hour(10.0),
        CamFn(|s| d4::view_rambla(s, 0.35, 110.0, 35.0, 24.0)),
        WaitIdle("la rambla"),
        Shot("epoca4-02-rambla"),
        Hour(10.0),
        CamFn(|s| d4::view_rambla(s, 0.6, 32.0, 70.0, 14.0)),
        WaitIdle("el paseo de la rambla"),
        Shot("epoca4-03-paseo"),
        Hour(10.0),
        CamFn(|_| d4::view_muestra(0, 21.0, 45.0, 50.0, 24.0)),
        WaitIdle("apartamentos art déco"),
        Shot("epoca4-04-apartamentos"),
        Hour(10.0),
        CamFn(|_| d4::view_muestra(1, 21.0, 90.0, 50.0, 22.0)),
        WaitIdle("edificios en altura"),
        Shot("epoca4-05-altura"),
        Hour(10.0),
        CamFn(|_| d4::view_muestra(2, 18.0, 40.0, 45.0, 28.0)),
        WaitIdle("chalets y racionalistas"),
        Shot("epoca4-06-chalets"),
        Hour(10.0),
        CamFn(|_| d4::view_muestra(3, 18.0, 40.0, 45.0, 24.0)),
        WaitIdle("comercios y garajes"),
        Shot("epoca4-07-garajes"),
        Hour(10.0),
        CamFn(|_| d4::view_muestra(4, 21.0, 60.0, 50.0, 30.0)),
        WaitIdle("fábricas nacionales"),
        Shot("epoca4-08-fabricas"),
        Hour(10.0),
        CamFn(|s| d2::view_servicio(s, Kind::GranEdificio, 190.0, 18.0)),
        WaitIdle("gran edificio"),
        Shot("epoca4-09-gran-edificio"),
        Hour(10.0),
        CamFn(|s| d2::view_servicio(s, Kind::Cine, 60.0, 24.0)),
        WaitIdle("cine"),
        Shot("epoca4-10-cine"),
        Hour(10.0),
        CamFn(|s| d2::view_servicio(s, Kind::EstacionServicio, 45.0, 28.0)),
        WaitIdle("estación de servicio"),
        Shot("epoca4-11-estacion-servicio"),
        Hour(10.0),
        CamFn(|s| d2::view_servicio(s, Kind::EstacionOmnibus, 60.0, 28.0)),
        WaitIdle("estación de ómnibus"),
        Shot("epoca4-12-estacion-omnibus"),
        Hour(10.0),
        CamFn(|s| d2::view_servicio(s, Kind::HotelRambla, 70.0, 22.0)),
        WaitIdle("hotel de la rambla"),
        Shot("epoca4-13-hotel"),
        Hour(10.0),
        CamFn(|s| d4::view_motor(s, 16.0, 22.0)),
        WaitIdle("autos y ómnibus"),
        Shot("epoca4-14-autos"),
        // De noche: las farolas de la rambla y el faro del gran edificio.
        Hour(21.5),
        Hour(21.5),
        CamFn(|s| d4::view_rambla(s, 0.4, 110.0, 30.0, 20.0)),
        WaitIdle("la rambla de noche"),
        Shot("epoca4-15-noche-rambla"),
        Hour(21.5),
        Cam([c.x + 60.0, c.y + 40.0, 620.0, 215.0, 42.0]),
        WaitIdle("la ciudad de noche"),
        Shot("epoca4-16-noche-general"),
        Hour(10.5),
        UiShot("epoca4-ui-epoca", |s, u| ui_detail(s, u, ui::Detail::Epoca(0))),
        UiShot("epoca4-ui-servicios-otros", |s, u| ui_grupo(s, u, crate::city::services::Grupo::Otros)),
        Cam([c.x + 60.0, c.y + 40.0, 620.0, 215.0, 42.0]),
        SaveLoad("guardar y cargar la ciudad del Art Déco"),
        WaitIdle("época 4 cargada"),
        Shot("epoca4-17-cargada"),
    ]
}

fn pasos_epoca3() -> Vec<Act> {
    use crate::city::game_demo as d;
    use crate::city::game_demo2 as d2;
    use crate::city::game_demo3 as d3;
    use crate::city::services::Kind;
    use Act::*;
    let c = d::PLAZA;
    vec![
        Cam([c.x, c.y, 700.0, 200.0, 45.0]),
        Hour(10.5),
        Game("fundar la plaza", d::found),
        Game("damero", d::grid),
        Game("calle curva", d::curve),
        Game("zonificar", d::zone),
        Game("servicios, puerto, muralla y campo", d::servicios),
        Game("escuelas, salud, seguridad y saneamiento", d::barrio),
        Game("crecer 60 meses", d::grow),
        Game("iglesia matriz", d::iglesia),
        Game("pasar a la Ciudad Nueva", d2::pasar),
        Game("ensanche sobre el ejido", d2::ensanche),
        Game("zonificar el ensanche", d2::zonificar),
        Game("usina de gas, teatro, agua corriente y colector", d2::servicios),
        Game("cuatro años de Ciudad Nueva", d2::crecer),
        Hour(10.0),
        Cam([c.x + 60.0, c.y + 40.0, 620.0, 215.0, 42.0]),
        WaitIdle("la Ciudad Nueva"),
        Shot("epoca3-00-ciudad-nueva"),
        Game("pasar a la época de la inmigración", d3::pasar),
        UiShot("epoca3-ui-resumen", |s, u| ui_detail(s, u, ui::Detail::Epoca(1))),
        Game("estación, usina eléctrica, tranvías, hotel de inmigrantes y puerto", d3::servicios),
        Game("barrio de fábricas", d3::zonificar),
        Game("cuatro años de inmigración", d3::crecer),
        Game("calles de muestra de la época 3", d3::muestras),
        Game("medir los edificios de los solares", d::medir),
        Hour(10.0),
        Hour(10.0),
        Cam([c.x + 60.0, c.y + 40.0, 620.0, 215.0, 42.0]),
        WaitIdle("la ciudad de la inmigración"),
        Shot("epoca3-01-general"),
        Hour(10.0),
        CamFn(|_| d3::view_muestra(0, 21.0, 40.0, 50.0, 26.0)),
        WaitIdle("casas standard"),
        Shot("epoca3-02-casas-standard"),
        Hour(10.0),
        CamFn(|_| d3::view_muestra(1, 21.0, 55.0, 50.0, 24.0)),
        WaitIdle("edificios de renta"),
        Shot("epoca3-03-edificios-de-renta"),
        Hour(10.0),
        CamFn(|_| d3::view_muestra(2, 18.0, 30.0, 40.0, 20.0)),
        WaitIdle("almacenes y bares de esquina"),
        Shot("epoca3-04-almacen-bar"),
        Hour(10.0),
        CamFn(|_| d3::view_muestra(3, 21.0, 46.0, 50.0, 26.0)),
        WaitIdle("casas de altos"),
        Shot("epoca3-05-casas-de-altos"),
        Hour(10.0),
        CamFn(|_| d3::view_muestra(4, 10.0, 48.0, 20.0, 50.0)),
        WaitIdle("conventillos"),
        Shot("epoca3-06-conventillos"),
        Hour(10.0),
        CamFn(|_| d3::view_muestra(5, 21.0, 60.0, 50.0, 30.0)),
        WaitIdle("fábricas"),
        Shot("epoca3-07-fabricas"),
        Hour(10.0),
        CamFn(|s| d2::view_servicio(s, Kind::Estacion, 110.0, 28.0)),
        WaitIdle("estación"),
        Shot("epoca3-08-estacion"),
        Hour(10.0),
        CamFn(|s| d2::view_servicio(s, Kind::UsinaElectrica, 90.0, 28.0)),
        WaitIdle("usina eléctrica"),
        Shot("epoca3-09-usina-electrica"),
        Hour(10.0),
        CamFn(|s| d2::view_servicio(s, Kind::CocherasTranvia, 90.0, 30.0)),
        WaitIdle("cocheras de tranvía"),
        Shot("epoca3-10-cocheras"),
        Hour(10.0),
        CamFn(|s| d3::view_tranvia(s, 0.3, 75.0, 30.0)),
        WaitIdle("línea de tranvía"),
        Shot("epoca3-11-tranvia"),
        Hour(10.0),
        CamFn(|s| d2::view_servicio(s, Kind::HotelInmigrantes, 90.0, 30.0)),
        WaitIdle("hotel de inmigrantes"),
        Shot("epoca3-12-hotel-inmigrantes"),
        Hour(10.0),
        CamFn(|s| d2::view_servicio(s, Kind::PuertoModerno, 130.0, 30.0)),
        WaitIdle("puerto moderno"),
        Shot("epoca3-13-puerto"),
        // De noche: la luz eléctrica.
        Hour(21.5),
        Hour(21.5),
        CamFn(|s| d3::view_tranvia(s, 0.3, 90.0, 32.0)),
        WaitIdle("tranvía de noche"),
        Shot("epoca3-14-noche-tranvia"),
        Hour(21.5),
        Cam([c.x + 60.0, c.y + 40.0, 620.0, 215.0, 42.0]),
        WaitIdle("la ciudad de noche"),
        Shot("epoca3-15-noche-general"),
        Hour(10.5),
        UiShot("epoca3-ui-epoca", |s, u| ui_detail(s, u, ui::Detail::Epoca(0))),
        UiShot("epoca3-ui-ficha-conventillo", |s, u| {
            u.open = None;
            u.detail = None;
            let g = s.game.as_mut().unwrap();
            g.set_tool(7);
            g.inspected = None;
            if let Some(p) = d3::solar_conventillo(s) {
                let g = s.game.as_mut().unwrap();
                g.inspected = Some(p);
                g.hover = Some(p);
            }
        }),
        UiShot("epoca3-ui-servicios-otros", |s, u| ui_grupo(s, u, crate::city::services::Grupo::Otros)),
        Cam([c.x + 60.0, c.y + 40.0, 620.0, 215.0, 42.0]),
        SaveLoad("guardar y cargar la ciudad de la inmigración"),
        WaitIdle("época 3 cargada"),
        Shot("epoca3-16-cargada"),
    ]
}

/// Recorrido corto para mirar la arquitectura (`MOTOR_SOLO_ARQ=1`): funda, traza, zonifica,
/// crece y saca las calles de muestra.
fn pasos_solo_arquitectura() -> Vec<Act> {
    use crate::city::game_demo as d;
    use Act::*;
    let c = d::PLAZA;
    let mut v = vec![
        Cam([c.x, c.y, 700.0, 200.0, 45.0]),
        Hour(10.0),
        Game("fundar la plaza", d::found),
        Game("damero", d::grid),
        Game("calle curva", d::curve),
        Game("zonificar", d::zone),
        Game("servicios, puerto, muralla y campo", d::servicios),
        Game("crecer 60 meses", d::grow),
        Game("medir los edificios de los solares", d::medir),
    ];
    v.extend(pasos_arquitectura());
    v
}

// [ia]
/// Recorrido corto de la IA de los vecinos y el tránsito (`MOTOR_SOLO_IA=1`): funda, traza,
/// levanta la muralla, crece, larga la mañana de un día hábil y saca el portón con su cola,
/// la ficha del portón, la capa «cola en portones», un arreo y la ficha de un vecino con su
/// agenda; guarda y carga la ciudad.
fn pasos_solo_ia() -> Vec<Act> {
    use crate::city::game_demo as d;
    use crate::city::game_demo_ia as oi; // [ia]
    use Act::*;
    let c = d::PLAZA;
    vec![
        Cam([c.x, c.y, 700.0, 200.0, 45.0]),
        Hour(10.0),
        Game("fundar la plaza", d::found),
        Game("damero", d::grid),
        Game("calle curva", d::curve),
        Game("zonificar", d::zone),
        Game("servicios, puerto, muralla y campo", d::servicios),
        Game("crecer 60 meses", d::grow),
        Game("unir los pedazos del damero", d::unir_calles),
        Game("vecinos y vehículos", d::vecinos),
        Game("portón con cola", d::ia_porton),
        CamFn(d::view_porton),
        WaitIdle("portón con cola"),
        Shot("ia-porton-cola"),
        UiShot("ia-ui-ficha-porton", ui_ficha_porton),
        UiShot("ia-ui-capa-portones", |s, u| ui_layer(s, u, crate::city::services::Layer::Portones)),
        Game("arreo de la estancia a los corrales", d::ia_arreo),
        CamFn(d::view_arreo),
        WaitIdle("arreo"),
        Shot("ia-arreo"),
        CamFn(|s| d::calle_concurrida(s, 38.0, 30.0)),
        WaitIdle("vecinos"),
        UiShot("ia-ui-ficha-vecino", ui_ficha_vecino),
        // [ia] Oficios y sucesos de la colonia, poses y detalles (v0.12.x).
        Game("aguador en una puerta", oi::aguador),
        CamFn(oi::vista),
        WaitIdle("aguador"),
        Shot("ia-aguador"),
        Game("boyero con la picana", oi::boyero),
        CamFn(oi::vista),
        WaitIdle("boyero"),
        Shot("ia-boyero-picana"),
        Game("incendio con cadena de baldes", oi::incendio),
        CamFn(oi::vista),
        WaitIdle("incendio"),
        Shot("ia-incendio-baldes"),
        Game("apagar el incendio", oi::apagar),
        Game("tardecita en la pulpería", oi::tardecita),
        CamFn(oi::vista),
        WaitIdle("pulpería"),
        Shot("ia-pulperia-sentados"),
        Game("sereno que enciende los faroles", oi::sereno),
        CamFn(oi::vista),
        WaitIdle("sereno"),
        Shot("ia-sereno-farol"),
        Game("salida de misa", oi::misa),
        CamFn(oi::vista),
        WaitIdle("misa"),
        Shot("ia-salida-de-misa"),
        Game("postigos y poyo", oi::fachada),
        CamFn(oi::vista),
        WaitIdle("fachada"),
        Shot("ia-fachada-postigos-poyo"),
        Game("calle en pendiente", oi::calle_en_pendiente),
        CamFn(oi::vista),
        Game("sin rampas", oi::sin_rampas),
        WaitIdle("calle en pendiente"),
        Cuadros(3),
        Shot("ia-pendiente-antes"),
        Game("con rampas", oi::con_rampas),
        Cuadros(3),
        WaitIdle("calle en pendiente"),
        Shot("ia-pendiente-despues"),
        SaveLoad("guardar y cargar la ciudad"),
    ]
}

/// Ficha del portón de la demostración (con su cola).
fn ui_ficha_porton(s: &mut Session, u: &mut GameUi) {
    u.open = None;
    u.detail = None;
    let g = s.game.as_mut().unwrap();
    g.set_tool(7);
    g.layer = None;
    g.inspected = crate::city::game_demo::PORTON_DEMO.lock().unwrap().map(|x| x.0);
    g.hover = g.inspected;
}

/// Ficha de un vecino en la calle: la persona, su carácter, su ruta y su agenda del día.
fn ui_ficha_vecino(s: &mut Session, u: &mut GameUi) {
    u.open = None;
    u.detail = None;
    let p = crate::city::game_demo::vecino_con_agenda(s);
    let g = s.game.as_mut().unwrap();
    g.set_tool(7);
    g.layer = None;
    g.inspected = p;
    g.hover = p;
}
// [/ia]

// [personajes]
/// Recorrido corto para mirar los personajes, los animales y los detalles de cerca
/// (`MOTOR_SOLO_PERSONAJES=1`): funda, traza, crece, larga la mañana de un día hábil y saca
/// las vistas de cerca; mide el dibujo y guarda y carga la ciudad.
fn pasos_solo_personajes() -> Vec<Act> {
    use crate::city::agentes::Tipo;
    use crate::city::game_demo as d;
    use Act::*;
    let c = d::PLAZA;
    vec![
        Cam([c.x, c.y, 700.0, 200.0, 45.0]),
        Hour(10.0),
        Game("fundar la plaza", d::found),
        Game("damero", d::grid),
        Game("calle curva", d::curve),
        Game("zonificar", d::zone),
        Game("servicios, puerto, muralla y campo", d::servicios),
        Game("crecer 60 meses", d::grow),
        Game("unir los pedazos del damero", d::unir_calles),
        Game("vecinos y vehículos", d::vecinos),
        Game("carreta, carro y jinete de paseo", d::traer_vehiculos),
        Game("muestra de modelos de detalle", d::muestra_detalles),
        Hour(9.0),
        Hour(9.5),
        CamFn(|s| d::calle_concurrida(s, 38.0, 30.0)),
        WaitIdle("personajes en la calle"),
        Shot("personajes-calle"),
        Hour(9.5),
        CamFn(|s| d::view_grupo(s, 9.0)),
        WaitIdle("gente de cerca"),
        Shot("personajes-gente-cerca"),
        Hour(9.5),
        CamFn(|s| d::view_agente(s, Tipo::Carreta, 13.0, 60.0, 16.0)),
        WaitIdle("carreta de bueyes"),
        Shot("personajes-carreta"),
        Hour(9.5),
        CamFn(|s| d::view_agente(s, Tipo::Jinete, 8.5, 70.0, 9.0)),
        WaitIdle("jinete"),
        Shot("personajes-jinete"),
        Hour(9.5),
        CamFn(|s| d::view_agente(s, Tipo::Carro, 9.0, 60.0, 16.0)),
        WaitIdle("carro"),
        Shot("personajes-carro"),
        Hour(9.5),
        CamFn(d::view_pulperia),
        WaitIdle("pulpería"),
        Shot("personajes-pulperia"),
        Hour(9.5),
        CamFn(|s| d::view_muestra(s, 0.5, 26.0, 195.0)),
        WaitIdle("muestra de detalles"),
        Shot("personajes-muestra"),
        Hour(9.5),
        CamFn(|s| d::view_muestra(s, 0.2, 9.0, 190.0)),
        WaitIdle("muestra de cerca"),
        Shot("personajes-muestra-cerca"),
        Hour(9.5),
        CamFn(|s| d::view_of(s, crate::city::services::Kind::Estancia, 70.0)),
        WaitIdle("estancia"),
        Shot("personajes-estancia"),
        Hour(9.5),
        CamFn(|s| d::view_pastura(s, 24.0)),
        WaitIdle("rodeo"),
        Shot("personajes-rodeo"),
        Hour(9.5),
        CamFn(d::view_pier),
        WaitIdle("muelle"),
        Shot("personajes-muelle"),
        Hour(9.5),
        CamFn(|s| d::calle_concurrida(s, 110.0, 38.0)),
        WaitIdle("vecinos en las calles"),
        MedirVecinos("dibujo con y sin vecinos"),
        SaveLoad("guardar y cargar la ciudad"),
    ]
}
// [/personajes]


/// Menú de pausa sobre la partida (con la interfaz del juego detrás).
fn menu_pause(s: &mut Session, u: &mut GameUi, m: &mut Menu) {
    let g = s.game.as_mut().unwrap();
    g.inspected = None;
    u.open = None;
    u.time += 30.0;
    m.open_pause();
}

/// Menú principal con la ciudad de fondo; deja guardadas otras dos partidas para el listado.
fn menu_main(s: &mut Session, u: &mut GameUi, m: &mut Menu) {
    let t = s.terrain.clone();
    let (cam, hour) = (s.cam_array(), s.hour);
    let g = s.game.as_mut().unwrap();
    // Un autoguardado de hace dos días y una fundación nueva en otro sitio.
    let mut auto = save::snapshot(g, cam, hour, true);
    auto.guardada -= 2 * 86_400 + 3600;
    let _ = save::write(&save::path_for(&m.saves_dir, &g.city_name, true), &auto);
    let mut colonia = crate::city::game::Game::default();
    colonia.city_name = "Colonia del Sacramento".into();
    let _ = colonia.city.found_plaza(&t, crate::city::game_demo::PLAZA, 0.4);
    colonia.city.fast_forward(&t, 7);
    let mut f = save::snapshot(&colonia, crate::menu::new_game_cam(), 10.5, false);
    f.guardada -= 5 * 3600;
    let _ = save::write(&save::unique_path(&m.saves_dir, "Colonia del Sacramento"), &f);
    u.time += 30.0;
    // Como al volver al menú principal: sin partida en curso.
    m.current = None;
    m.stack.clear();
    m.push(Screen::Main);
}

fn menu_load(_s: &mut Session, _u: &mut GameUi, m: &mut Menu) {
    m.push(Screen::Load);
}

fn menu_options(_s: &mut Session, _u: &mut GameUi, m: &mut Menu) {
    m.stack.truncate(1);
    m.push(Screen::Options);
}

fn menu_new(_s: &mut Session, _u: &mut GameUi, m: &mut Menu) {
    m.stack.truncate(1);
    m.push(Screen::NewGame);
    m.name_input = "San Felipe de Montevideo".into();
}

/// Barra de categorías con el cajón de calles abierto (calle recta elegida).
fn ui_toolbar(s: &mut Session, u: &mut GameUi) {
    let g = s.game.as_mut().unwrap();
    g.set_tool(1);
    u.open = Some(ui::Category::Calles);
    g.hover = Some(crate::city::game_demo::PLAZA + Vec2::new(60.0, 90.0));
    u.sync_news(g);
    u.time += 30.0; // sin avisos en esta captura
}

/// Trazando una calle desde una esquina de la plaza con el cursor algo torcido: la calle se
/// engancha a 90° del damero, con la guía punteada y el largo, el ángulo y el costo.
fn ui_trazar(s: &mut Session, u: &mut GameUi) {
    let (corner, f) = {
        let g = s.game.as_ref().unwrap();
        let (c, a) = g.city.plaza.unwrap();
        let (f, side) = crate::city::plaza_frame(a);
        (c + (f + side) * (crate::city::BLOCK * 0.5), f)
    };
    s.cam.target = glam::Vec3::new(corner.x + f.x * 120.0, s.terrain.height(corner.x, corner.y), corner.y + f.y * 120.0);
    s.cam.distance = 380.0;
    s.cam.pitch = 58.0;
    s.update(0.0);
    let g = s.game.as_mut().unwrap();
    let side = crate::city::plaza_frame(g.city.plaza.unwrap().1).1;
    g.inspected = None;
    g.set_tool(1);
    g.p0 = corner;
    g.stage = 1;
    g.hover = Some(corner + f * 260.0 + side * 22.0);
    u.open = Some(ui::Category::Calles);
    u.time += 30.0;
}

/// Cajón de servicios: tarjetas de lo que llega más adelante, desactivadas con el motivo.
fn ui_services(s: &mut Session, u: &mut GameUi) {
    let g = s.game.as_mut().unwrap();
    g.inspected = None;
    g.set_tool(4);
    g.hover = Some(crate::city::game_demo::PLAZA + Vec2::new(60.0, 90.0));
    u.open = Some(ui::Category::Servicios);
}

/// Una pestaña del cajón de Servicios (educación, salud, seguridad, saneamiento).
fn ui_grupo(s: &mut Session, u: &mut GameUi, g: crate::city::services::Grupo) {
    let game = s.game.as_mut().unwrap();
    game.layer = None;
    game.inspected = None;
    game.set_tool(7);
    game.grupo = g;
    u.open = Some(ui::Category::Servicios);
    u.time += 30.0;
}

/// La ficha del primer edificio de un tipo.
fn ui_ficha_servicio(s: &mut Session, u: &mut GameUi, k: crate::city::services::Kind) {
    let game = s.game.as_mut().unwrap();
    game.layer = None;
    game.set_tool(7);
    game.inspected = game.city.services.of_kind(k).next().map(|b| b.c);
    u.open = None;
    u.time += 30.0;
}

/// Una capa de datos (agua o fuego) con el cajón de capas abierto.
fn ui_layer(s: &mut Session, u: &mut GameUi, l: crate::city::services::Layer) {
    let g = s.game.as_mut().unwrap();
    g.set_tool(7);
    g.inspected = None;
    g.layer = Some(l);
    u.open = Some(ui::Category::Capas);
    u.sync_news(g);
}

/// Una capa sobre el terreno (recursos o molestias) alrededor de un punto relativo a la plaza.
fn ui_capa_terreno(s: &mut Session, u: &mut GameUi, l: crate::city::services::Layer, rel: Vec2) {
    ui_layer(s, u, l);
    let g = s.game.as_mut().unwrap();
    g.hover = Some(crate::city::game_demo::PLAZA + rel);
}

/// Ficha del terreno en el campo, tierra adentro (suelo CONEAT, geología, recursos).
fn ui_ficha_terreno(s: &mut Session, u: &mut GameUi) {
    u.open = None;
    let g = s.game.as_mut().unwrap();
    g.layer = Some(crate::city::services::Layer::Cultivo);
    g.set_tool(7);
    let p = crate::city::game_demo::PLAZA + Vec2::new(1500.0, -1700.0);
    g.inspected = Some(p);
    g.hover = Some(p);
}

/// Ficha del terreno en un punto relativo a la plaza, con la capa de piedra.
fn ui_ficha_terreno_en(s: &mut Session, u: &mut GameUi, rel: Vec2) {
    u.open = None;
    let g = s.game.as_mut().unwrap();
    g.layer = Some(crate::city::services::Layer::Piedra);
    g.set_tool(7);
    let p = crate::city::game_demo::PLAZA + rel;
    g.inspected = Some(p);
    g.hover = Some(p);
}

/// Cajón del puerto y la muralla, con la herramienta de muralla elegida.
fn ui_port(s: &mut Session, u: &mut GameUi) {
    let g = s.game.as_mut().unwrap();
    g.layer = None;
    g.set_service(crate::city::services::Placeable::Muralla);
    g.hover = Some(crate::city::game_demo::PLAZA + Vec2::new(300.0, 60.0));
    u.open = Some(ui::Category::Puerto);
    u.time += 30.0;
}

/// Ficha de la iglesia matriz en obra.
fn ui_church(s: &mut Session, u: &mut GameUi) {
    let g = s.game.as_mut().unwrap();
    g.set_tool(7);
    g.inspected = g.city.church_site().map(|(c, _)| c);
    u.open = None;
}

/// Panel de detalle de una ficha de la barra superior.
fn ui_detail(s: &mut Session, u: &mut GameUi, d: ui::Detail) {
    let g = s.game.as_mut().unwrap();
    g.set_tool(7);
    u.open = None;
    u.budget = false;
    u.detail = Some(d);
}

/// El cajón de Desarrollo (sin panel) o el panel en una pestaña.
fn ui_desarrollo(s: &mut Session, u: &mut GameUi, tab: Option<u8>) {
    let g = s.game.as_mut().unwrap();
    g.set_tool(7);
    g.inspected = None;
    g.layer = None;
    u.list.open = false;
    u.budget = false;
    u.detail = tab.map(ui::Detail::Desarrollo);
    u.open = if tab.is_none() { Some(ui::Category::Desarrollo) } else { None };
    u.time += 30.0;
}

/// El cajón de Producción con las industrias.
fn ui_produccion(s: &mut Session, u: &mut GameUi) {
    let g = s.game.as_mut().unwrap();
    g.set_tool(7);
    g.inspected = None;
    u.detail = None;
    u.open = Some(ui::Category::Produccion);
    u.time += 30.0;
}

/// Un panel de la población (sin el listado de ordenanzas de la captura anterior).
fn ui_pob(s: &mut Session, u: &mut GameUi, d: ui::Detail) {
    ui_detail(s, u, d);
    u.list.open = false;
    s.game.as_mut().unwrap().inspected = None;
}

/// Los vecinos de la casa con más familias, con su ficha de solar abierta.
fn ui_vecinos(s: &mut Session, u: &mut GameUi) {
    let g = s.game.as_mut().unwrap();
    g.set_tool(7);
    u.open = None;
    u.budget = false;
    u.list.open = false;
    let p = &g.city.poblacion;
    let lote = g.city.lots.lots.values().filter(|l| l.level > 0).max_by_key(|l| (p.hogares_de_lote(l.id).count(), p.habitantes_de_lote(l.id).count(), std::cmp::Reverse(l.id))).map(|l| (l.id, l.c));
    if let Some((id, c)) = lote {
        g.inspected = Some(c);
        u.detail = Some(ui::Detail::Hogares(id));
    }
}

/// Ficha de la persona viva con el linaje más largo (y más historia).
fn ui_persona(s: &mut Session, u: &mut GameUi) {
    let g = s.game.as_mut().unwrap();
    g.inspected = None;
    u.open = None;
    let p = &g.city.poblacion;
    let id = p.vivos().filter(|x| x.edad(p.mes) >= 18).max_by_key(|x| (p.linaje(x.id).len(), x.historial.len(), std::cmp::Reverse(x.id))).map(|x| x.id);
    u.detail = id.map(ui::Detail::Persona);
}

/// Cajón de zonas: residencial, comercial e industrial, densidad y medidor de demanda.
fn ui_zones(s: &mut Session, u: &mut GameUi) {
    let g = s.game.as_mut().unwrap();
    g.set_tool(4);
    g.zone_kind = crate::city::lots::ZoneKind::Comercial;
    g.density = crate::city::lots::Density::Media;
    g.hover = Some(crate::city::game_demo::PLAZA + Vec2::new(60.0, 90.0));
    u.open = Some(ui::Category::Zonas);
}

/// Ficha de un solar que todavía puede crecer (el de nivel más bajo cerca de la plaza).
fn ui_inspect(s: &mut Session, u: &mut GameUi) {
    u.open = None;
    let g = s.game.as_mut().unwrap();
    g.set_tool(7);
    // El más cercano al centro de la vista que tenga un motivo concreto para no crecer.
    let view = crate::city::game_demo::PLAZA + Vec2::new(40.0, 30.0);
    let mut cands: Vec<Vec2> = g.city.lots.lots.values().filter(|l| l.level < 2).map(|l| l.c).collect();
    cands.sort_by_key(|p| p.distance(view) as i32);
    let pick = cands.iter().copied().find(|&p| {
        g.inspected = Some(p);
        g.inspect_info().is_some_and(|i| !i.why.is_empty() && !i.why[0].starts_with("Nada"))
    });
    g.inspected = pick.or(cands.first().copied());
    g.hover = g.inspected;
}

/// Colocar una escuela cuando no hay ladrillos ni piedra: la tarjeta y la pista dicen con qué
/// se hará (no se bloquea). Los ladrillos se devuelven en el paso siguiente.
fn ui_colocar_sin_ladrillos(s: &mut Session, u: &mut GameUi) {
    crate::city::game_demo::guardar_ladrillos(s);
    let g = s.game.as_mut().unwrap();
    g.inspected = None;
    g.layer = None;
    g.set_service(crate::city::services::Placeable::Building(crate::city::services::Kind::Escuela));
    g.grupo = crate::city::services::Grupo::Educacion;
    g.hover = Some(crate::city::game_demo::PLAZA + Vec2::new(60.0, 90.0));
    u.detail = None;
    u.open = Some(ui::Category::Servicios);
    u.time += 30.0;
}

/// Ficha de una casa de la hilera de muestra de materiales (la de adobe).
fn ui_ficha_materiales(s: &mut Session, u: &mut GameUi) {
    u.open = None;
    u.detail = None;
    let g = s.game.as_mut().unwrap();
    g.set_tool(7);
    if let Some((_, _, ids)) = crate::city::game_demo::MUESTRA.lock().unwrap().clone() {
        if let Some(l) = ids.get(3).or(ids.last()).and_then(|id| g.city.lots.lots.get(id)) {
            g.inspected = Some(l.c);
            g.hover = g.inspected;
        }
    }
}

/// Ficha de la calle con más gente ahora (tránsito y tiempo de paso medido).
fn ui_inspect_calle(s: &mut Session, u: &mut GameUi) {
    u.open = None;
    u.detail = None;
    let g = s.game.as_mut().unwrap();
    g.set_tool(7);
    let c = &g.city;
    let tramo = c.net.edges.keys().copied().max_by_key(|&e| c.agentes.info_tramo(&c.net, e).map_or(0, |i| i.por_tipo.iter().sum::<u32>()));
    if let Some(e) = tramo {
        let ed = &c.net.edges[&e];
        g.inspected = Some(ed.point(ed.len() * 0.5).0);
        g.hover = g.inspected;
    }
}

/// Un aviso de la gaceta y una calle recta empezada que no se puede trazar (cruza el río).
fn ui_gazette(s: &mut Session, u: &mut GameUi) {
    let terrain = s.terrain.clone();
    let g = s.game.as_mut().unwrap();
    g.inspected = None;
    g.set_tool(1);
    let c = crate::city::game_demo::PLAZA;
    let _ = g.press(&terrain, c + Vec2::new(0.0, 160.0));
    g.hover = Some(Vec2::new(c.x, 19000.0));
    g.say("Llegaron 40 pobladores en la fragata «Santa Rosa»; piden solares cerca del puerto.");
    u.sync_news(g);
}

/// El panel genérico de decisiones con el ejemplo de ordenanzas.
fn ui_panel(s: &mut Session, u: &mut GameUi) {
    let g = s.game.as_mut().unwrap();
    g.cancel();
    g.set_tool(7);
    g.hover = None;
    u.time += 30.0;
    u.list.open = true;
    u.budget = true;
    u.open = Some(ui::Category::Ordenanzas);
}

pub struct Tour {
    steps: Vec<Act>,
    i: usize,
    dir: String,
    width: u32,
    height: u32,
    step_start: Instant,
    travel: Option<(Vec2, Vec2, u32, u32)>,
    pub report: Vec<String>,
    ui: Option<TourUi>,
}

pub fn default_steps() -> Vec<Act> {
    use Act::*;
    let site = (13600.0, 15800.0);
    vec![
        Cam([13500.0, 16300.0, 1600.0, 200.0, 42.0]),
        WaitIdle("vista general"),
        Shot("motor-vista-general"),
        Cam([13200.0, 15000.0, 4200.0, 190.0, 28.0]),
        Smooth(false),
        WaitIdle("vista lejana"),
        Shot("motor-escalones-antes"),
        Smooth(true),
        Shot("motor-escalones-despues"),
        Cam([13500.0, 16300.0, 170.0, 205.0, 30.0]),
        WaitIdle("plaza de cerca"),
        Shot("motor-plaza"),
        Cam([site.0, site.1, 150.0, 200.0, 38.0]),
        WaitIdle("terreno para construir"),
        PlaceCenter(2, 0),
        Place(1, 0, site.0 + 16.0, site.1),
        Place(3, 0, site.0 - 16.0, site.1),
        Place(4, 0, site.0, site.1 + 20.0),
        Place(5, 0, site.0 - 30.0, site.1 + 25.0),
        Place(0, 1, site.0 + 40.0, site.1 + 22.0),
        WaitIdle("construcción"),
        Shot("motor-construir"),
        Cam([site.0, site.1 + 40.0, 70.0, 200.0, 40.0]),
        Dig(site.0 + 10.0, site.1 + 45.0, 9),
        Dig(site.0 + 14.0, site.1 + 45.0, 9),
        Dig(site.0 + 18.0, site.1 + 45.0, 9),
        Fill(site.0 - 12.0, site.1 + 45.0, 7),
        Fill(site.0 - 16.0, site.1 + 45.0, 7),
        WaitIdle("excavar y rellenar"),
        Place(2, 2, site.0 + 2.0, site.1 + 30.0),
        WaitIdle("otra casa, girada"),
        Shot("motor-excavar"),
        Cam([site.0, site.1, 700.0, 200.0, 35.0]),
        Travel(10400.0, 14900.0, 150),
        Cam([10000.0, 15100.0, 1100.0, 200.0, 22.0]),
        WaitIdle("viaje al cerro (3 km)"),
        Shot("motor-cerro"),
        Hour(20.5),
        Cam([13500.0, 16300.0, 450.0, 200.0, 35.0]),
        WaitIdle("vuelta a la plaza de noche"),
        Shot("motor-noche"),
    ]
}

impl Tour {
    pub fn with_steps(dir: &str, width: u32, height: u32, steps: Vec<Act>) -> Tour {
        let _ = std::fs::create_dir_all(dir);
        Tour { steps, i: 0, dir: dir.to_string(), width, height, step_start: Instant::now(), travel: None, report: Vec::new(), ui: None }
    }

    /// La interfaz de las capturas (se arma la primera vez que hace falta).
    fn tour_ui(&mut self, r: &Renderer) -> &mut TourUi {
        let dir = self.dir.clone();
        self.ui.get_or_insert_with(|| {
            let ctx = egui::Context::default();
            ui::theme::install(&ctx);
            // Las partidas del recorrido van a una carpeta propia (se vacía al empezar).
            let base = std::path::Path::new(&dir).join("datos");
            let _ = std::fs::remove_dir_all(&base);
            let mut menu = Menu::new(base, save::Settings::default(), 8, 2, false);
            menu.threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).saturating_sub(1).max(1);
            TourUi { ctx, painter: UiPainter::new(r.device(), r.format()), game_ui: GameUi::default(), menu, ms: Vec::new() }
        })
    }

    /// Captura con la interfaz del juego y el menú encima.
    fn ui_capture(&mut self, name: &str, s: &mut Session, r: &mut Renderer) {
        let u = self.ui.as_mut().unwrap();
        r.set_overlay(&if u.menu.in_main_menu() { Vec::new() } else { s.overlay() });
        let ppp = ui::zoom_for(self.height, 1.0);
        let (w, h) = (self.width, self.height);
        let terrain = s.terrain.clone();
        let hour = s.hour;
        let g = s.game.as_ref();
        // Varias pasadas: egui mide las áreas en la primera y las muestra en la siguiente.
        // Las texturas (la fuente) de las pasadas descartadas se suben en orden.
        let mut full = None;
        let t0 = Instant::now();
        for k in 0..3 {
            u.game_ui.time += 0.05;
            let (game_ui, menu) = (&mut u.game_ui, &mut u.menu);
            let mut out = u.ctx.run(ui::headless_input(w, h, ppp, game_ui.time), |ctx| {
                if let Some(g) = g.filter(|_| !menu.in_main_menu()) {
                    let _ = game_ui.draw(ctx, g, &terrain, hour, "");
                }
                let _ = menu.draw(ctx, g, 0.0);
            });
            if k == 2 {
                full = Some(out);
            } else {
                u.painter.update_textures(r.device(), r.queue(), &std::mem::take(&mut out.textures_delta));
            }
        }
        let full = full.unwrap();
        let ms_run = t0.elapsed().as_secs_f64() * 1000.0 / 3.0;
        let path = format!("{}/{}.png", self.dir, name);
        let (ctx, painter) = (&u.ctx, &mut u.painter);
        let mut paint_ms = 0.0;
        let mut out = Some(full);
        let mut hook = |d: &wgpu::Device, q: &wgpu::Queue, enc: &mut wgpu::CommandEncoder, view: &wgpu::TextureView, size: (u32, u32)| {
            if let Some(f) = out.take() {
                let t = Instant::now();
                painter.paint(d, q, enc, view, size, ctx, f);
                paint_ms = t.elapsed().as_secs_f64() * 1000.0;
            }
        };
        match r.capture_with(&s.cam, s.hour, w, h, &path, Some(&mut hook)) {
            Ok(()) => {
                u.ms.push(ms_run + paint_ms);
                let line = format!("Captura con interfaz {path}: interfaz {:.2} ms de CPU (egui {ms_run:.2} + pintar {paint_ms:.2})", ms_run + paint_ms);
                println!("{line}");
                self.report.push(line);
            }
            Err(e) => eprintln!("Error en la captura {path}: {e}"),
        }
    }

    pub fn done(&self) -> bool {
        self.i >= self.steps.len()
    }

    fn next(&mut self) {
        self.i += 1;
        self.step_start = Instant::now();
    }

    /// Ejecuta los pasos que se puedan en este cuadro. Devuelve `true` al terminar.
    pub fn step(&mut self, s: &mut Session, r: &mut Renderer) -> bool {
        while !self.done() {
            match &self.steps[self.i] {
                Act::Cam(c) => {
                    s.cam.target.x = c[0];
                    s.cam.target.z = c[1];
                    s.cam.target.y = s.terrain.height(c[0], c[1]).max(0.0);
                    s.cam.distance = c[2];
                    s.cam.yaw = c[3];
                    s.cam.pitch = c[4];
                    s.update(0.0);
                    self.next();
                }
                Act::CamFn(f) => {
                    if let Some(c) = f(s) {
                        s.cam.target.x = c[0];
                        s.cam.target.z = c[1];
                        s.cam.target.y = s.terrain.height(c[0], c[1]).max(0.0);
                        s.cam.distance = c[2];
                        s.cam.yaw = c[3];
                        s.cam.pitch = c[4];
                        s.update(0.0);
                    } else {
                        self.report.push("cámara: no hay nada que mirar".into());
                    }
                    self.next();
                }
                Act::Bridge => {
                    if let Some(p) = *crate::city::game_demo::BRIDGE_AT.lock().unwrap() {
                        s.cam.target.x = p.x;
                        s.cam.target.z = p.y;
                        s.cam.target.y = s.terrain.height(p.x, p.y).max(0.0);
                        s.cam.distance = 90.0;
                        s.cam.yaw = 30.0;
                        s.cam.pitch = 28.0;
                        s.update(0.0);
                    }
                    self.next();
                }
                Act::Game(label, f) => {
                    let t0 = Instant::now();
                    let out = f(s);
                    let line = format!("{label}: {out} ({:.2?})", t0.elapsed());
                    println!("{line}");
                    self.report.push(line);
                    self.next();
                }
                Act::Hour(h) => {
                    s.hour = *h;
                    self.next();
                }
                Act::Estilo(e) => {
                    r.set_estilo(*e); // [maqueta]
                    self.next();
                }
                Act::Smooth(on) => {
                    r.smooth_terrain = *on;
                    self.next();
                }
                Act::WaitIdle(label) => {
                    // La escena tiene que estar cargada y todo lo visible generado.
                    if !(s.scene_loaded() && s.streamer.idle()) {
                        if self.step_start.elapsed() > Duration::from_secs(300) {
                            self.report.push(format!("{label}: ¡tiempo agotado esperando el streaming! ({} pendientes)", s.streamer.pending()));
                            self.next();
                        }
                        return false;
                    }
                    crate::session::trim_memory();
                    let (rss, peak) = memory_mb();
                    let line = format!(
                        "{label}: listo en {:.2?} · {} columnas pedidas, {} con malla · {:.2} M triángulos · mallas {:.0} MB · memoria {rss:.0} MB (máx. {peak:.0} MB)",
                        self.step_start.elapsed(),
                        s.streamer.wanted_columns(),
                        r.column_count(),
                        r.triangles() as f32 / 1e6,
                        r.mesh_mb()
                    );
                    println!("{line}");
                    self.report.push(line);
                    self.next();
                }
                Act::Shot(name) => {
                    r.set_overlay(&s.overlay());
                    let path = format!("{}/{}.png", self.dir, name);
                    let t0 = Instant::now();
                    match r.capture(&s.cam, s.hour, self.width, self.height, &path) {
                        Ok(()) => println!("Captura {path} ({:.2?})", t0.elapsed()),
                        Err(e) => eprintln!("Error en la captura {path}: {e}"),
                    }
                    self.next();
                }
                Act::UiShot(name, setup) => {
                    let (name, setup) = (*name, *setup);
                    let u = self.tour_ui(r);
                    setup(s, &mut u.game_ui);
                    self.ui_capture(name, s, r);
                    self.next();
                }
                Act::MenuShot(name, setup) => {
                    let (name, setup) = (*name, *setup);
                    let u = self.tour_ui(r);
                    setup(s, &mut u.game_ui, &mut u.menu);
                    self.ui_capture(name, s, r);
                    self.next();
                }
                Act::SaveLoad(label) => {
                    let label = *label;
                    let u = self.tour_ui(r);
                    let summary = |s: &Session| {
                        let c = &s.game.as_ref().unwrap().city;
                        let sv = &c.services;
                        let mut valor: Vec<(u32, [f32; 3])> = c.lots.valor.iter().map(|(&k, v)| (k, [v.valor, v.molestia, v.atractivo])).collect();
                        valor.sort_by_key(|x| x.0);
                        let rinde: Vec<f32> = sv.buildings.values().map(|b| b.rinde).collect();
                        (c.net.edges.len(), c.lots.lots.len(), c.lots.lots.values().map(|l| l.level as usize).sum::<usize>(), c.population(), c.money, c.month, c.economy.taxes, (sv.buildings.len(), sv.church.view_phase(), sv.walls.tramos.len(), sv.ruins.len(), sv.lamps.len(), sv.water.len()), (sv.barrio.guardar(), sv.barrio.escuela.len(), sv.barrio.delito.len()), serde_json::to_string(&c.poblacion).unwrap_or_default(), (valor, rinde, format!("{:?}", c.suelo.molestias)), (serde_json::to_string(&c.desarrollo).unwrap_or_default(), serde_json::to_string(&c.epoca).unwrap_or_default()))
                    };
                    // Lo derivado del barrio (escuelas, delito por solar) y del suelo (molestias,
                    // valor), al día con el estado que se guarda (al cargar se recalcula igual).
                    let terreno = s.terrain.clone();
                    s.game.as_mut().unwrap().city.refresh_barrio();
                    s.game.as_mut().unwrap().city.refresh_suelo(&terreno);
                    let before = summary(s);
                    let t0 = Instant::now();
                    u.menu.perform(MenuAction::Save, s, Some(r), &mut u.game_ui);
                    let t_save = t0.elapsed();
                    let path = u.menu.current.clone().unwrap();
                    let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                    let t1 = Instant::now();
                    let res = u.menu.load(&path, s, Some(r), &mut u.game_ui);
                    let t_load = t1.elapsed();
                    s.update(0.0);
                    let after = summary(s);
                    let ok = res.is_ok() && before == after;
                    if !ok {
                        println!("  antes:   {before:?}\n  después: {after:?}");
                    }
                    let line = format!(
                        "{label}: {} · guardada en {t_save:.2?} ({} KB) · cargada y regenerada en {t_load:.2?} · {} tramos, {} solares, {} vecinos",
                        if ok { "IGUAL" } else { "¡DISTINTA!" },
                        bytes / 1024,
                        after.0,
                        after.1,
                        after.3
                    );
                    if let Err(e) = res {
                        self.report.push(format!("{label}: error {e}"));
                    }
                    println!("{line}");
                    self.report.push(line);
                    self.next();
                }
                Act::MedirJuego(label) => {
                    let md = crate::bench::medir_juego(s, r, self.width, self.height, label);
                    println!("{md}");
                    let path = format!("{}/juego-{}.md", self.dir, label.replace(' ', "-"));
                    let _ = std::fs::write(&path, &md);
                    self.report.push(format!("banco del juego ({label}): {path}"));
                    self.next();
                }
                Act::MedirVecinos(label) => {
                    let (w, h, cam, hour) = (self.width, self.height, s.cam, s.hour);
                    let medir = |r: &mut Renderer| {
                        r.bench_frame(&cam, hour, w, h);
                        (0..9).map(|_| r.bench_frame(&cam, hour, w, h).total_ms).fold(f64::INFINITY, f64::min)
                    };
                    let cajas = r.agent_count();
                    let con = medir(r);
                    r.set_agents(&[]);
                    let sin = medir(r);
                    // Multitud de prueba: 2500 agentes (el tope de dibujo) alrededor de la vista.
                    let gente = crate::city::agentes::dibujo::multitud(&s.terrain, glam::Vec2::new(cam.target.x, cam.target.z), crate::city::agentes::dibujo::MAX_DIBUJADOS);
                    let t0 = Instant::now();
                    r.set_agents(&gente);
                    let subir = t0.elapsed();
                    let mucha = medir(r);
                    r.set_agents(&[]);
                    let sin2 = medir(r);
                    let line = format!(
                        "{label}: {cajas} cajas · cuadro (mínimo de 9) con vecinos {con:.1} ms, sin vecinos {sin:.1} ms · con {} agentes de prueba ({} cajas, {} KB, subidas en {subir:.2?}) {mucha:.1} ms · sin vecinos otra vez {sin2:.1} ms",
                        crate::city::agentes::dibujo::MAX_DIBUJADOS,
                        gente.len(),
                        gente.len() * std::mem::size_of::<crate::city::agentes::dibujo::Caja>() / 1024
                    );
                    println!("{line}");
                    self.report.push(line);
                    self.next();
                }
                Act::Place(kind, rot, x, z) => {
                    s.tool = *kind;
                    s.rot = *rot;
                    s.pick_xz(*x, *z);
                    let n = s.place();
                    self.report.push(format!("colocar {} en ({x:.0}, {z:.0}): {:?} columnas re-malladas", s.tool_name(), n));
                    self.next();
                }
                Act::PlaceCenter(kind, rot) => {
                    s.tool = *kind;
                    s.rot = *rot;
                    let (o, d) = s.cam.ray(self.width as f32 * 0.5, self.height as f32 * 0.5, self.width as f32, self.height as f32);
                    let hit = s.pick(o, d);
                    let n = s.place();
                    self.report.push(format!("colocar {} con el rayo del centro de pantalla (vóxel {:?}): {:?} columnas re-malladas", s.tool_name(), hit.map(|h| h.voxel), n));
                    self.next();
                }
                Act::Dig(x, z, rad) => {
                    s.pick_xz(*x, *z);
                    let n = s.dig(*rad);
                    self.report.push(format!("excavar en ({x:.0}, {z:.0}) radio {rad}: {:?} columnas re-malladas", n));
                    self.next();
                }
                Act::Fill(x, z, rad) => {
                    s.pick_xz(*x, *z);
                    let n = s.fill(*rad);
                    self.report.push(format!("rellenar en ({x:.0}, {z:.0}) radio {rad}: {:?} columnas re-malladas", n));
                    self.next();
                }
                Act::Travel(x, z, frames) => {
                    let (from, to, k, n) = *self.travel.get_or_insert((Vec2::new(s.cam.target.x, s.cam.target.z), Vec2::new(*x, *z), 0, *frames));
                    let p = from.lerp(to, (k + 1) as f32 / n as f32);
                    s.cam.target.x = p.x;
                    s.cam.target.z = p.y;
                    s.update(1.0 / 30.0);
                    if k + 1 >= n {
                        self.travel = None;
                        self.report.push(format!("viaje de {:.0} m en {n} cuadros: {:.2?}", from.distance(to), self.step_start.elapsed()));
                        self.next();
                    } else {
                        self.travel = Some((from, to, k + 1, n));
                    }
                    return false;
                }
                // [ia]
                Act::Cuadros(n) => {
                    let (a, b, k, m) = *self.travel.get_or_insert((Vec2::ZERO, Vec2::ZERO, 0, *n));
                    if k + 1 >= m {
                        self.travel = None;
                        self.next();
                    } else {
                        self.travel = Some((a, b, k + 1, m));
                    }
                    return false;
                }
            }
        }
        true
    }
}
