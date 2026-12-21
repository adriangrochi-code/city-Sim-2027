# Arquitectura de la época 4: Art Déco y la Rambla (1930–1960)

> Guía de fuentes y decisiones del kit de vóxeles y los sistemas de la época 4 (casa de
> apartamentos art déco con ochava curva, edificio en altura, chalet de barrio jardín, casa
> racionalista, garaje, fábrica nacional, gran edificio, cine, estación de servicio, estación
> de ómnibus, hotel de la rambla, la rambla por tramos, autos y ómnibus). Complementa a
> [arquitectura-epoca3.md](arquitectura-epoca3.md) y a
> [../epocas/04-art-deco-rambla.md](../epocas/04-art-deco-rambla.md).
>
> Marcas: **[F]** dato documentado en una fuente citada abajo; **[E]** estimación de diseño
> del juego (proporciones, frecuencias, colores elegidos para que se lea en vóxeles).

---

## 1. Fechas y hechos verificados

| Hecho | Fecha | Fuente | Uso en el juego |
|---|---|---|---|
| Palacio Salvo, de Mario Palanti: construcción desde 1922, inaugurado el 12 de octubre de 1928; unos 100 m (105 m con el cono de luz de 2017), 27 plantas sobre el nivel de la calle (la ficha dice 29), estilo ecléctico; el más alto de América Latina de 1928 a 1934 (lo pasa el Edificio Martinelli) y el edificio de hormigón armado más alto del mundo en su momento | 1922–1928 | [F] Wikipedia (es) «Palacio Salvo» | **Gran edificio de la plaza**: basamento ancho, torre en tres cuerpos que se achican, templete y faro; unos 90 m hasta el faro y 94 m con el mástil [forma E; no copia el nombre] |
| Rambla Sur: obras entre 1923 y 1935, inaugurada en 1935; ganó unas 40 manzanas al mar y eliminó las playas Santa Ana y de los Patricios y el barrio de El Bajo | 1923–1935 | [F] Wikipedia (es) «Rambla de Montevideo» | La **rambla por tramos**; la calzada nueva borra los solares que pisa |
| La rambla de Montevideo mide unos 22 km, del puerto al arroyo Carrasco | — | [F] ídem | Escala: el motor juega un trazado de hasta 2,1 km (seis tramos) [E] |
| Estadio Centenario, de Juan Antonio Scasso: inaugurado el 18 de julio de 1930 (Uruguay 1–Perú 0), para la primera Copa Mundial; el nombre es por el centenario de la Jura de la Constitución | 1930 | [F] Wikipedia (es) «Estadio Centenario» | El estadio queda pendiente (datos en este documento, §5) |
| ANCAP, ente estatal de alcoholes, combustibles y portland: ley 8.764 del 15 de octubre de 1931 | 1931 | [F] Wikipedia (es) «ANCAP» | **Estación de servicio** (el texto de la ficha) |
| CUTCSA, la compañía de ómnibus de Montevideo: primera asamblea el 13 de mayo de 1937, fundada el 16 de agosto de 1937 (servicios desde el 14 de agosto) | 1937 | [F] Wikipedia (es) «CUTCSA» | **Estación de ómnibus** y los ómnibus como agentes |
| Caída de la bolsa de Nueva York | octubre de 1929 | [F: conocimiento general] | Acontecimiento del **Crac de los mercados de ultramar**: en el modo fiel, entre 1929 y 1930 |
| Barrio Jardín (Montevideo): edificios de renta art déco de los años 30, entre ellos el edificio Soler con balcones curvos | años 1930 | [F] Intendencia de Montevideo, municipio B, «Documento base BIM Barrio Jardín» (2024) | Balcones curvos en la **ochava** de la casa de apartamentos |
| El art déco montevideano es sobrio, de volúmenes curvos y líneas horizontales | — | [F] AMURA (amuraworld.com), notas sobre el art déco de Montevideo; El Observador, notas sobre hitos art déco (Edificio Artigas) | Fajas horizontales, esquinas redondeadas, coronamientos escalonados |

Fuentes que no se pudieron verificar y quedan fuera: la fecha del fin de los tranvías de
Montevideo (la página de Wikipedia «Tranvías de Montevideo» no existe: 404); un dato preciso
sobre la regla de la ochava y los balcones corridos en las ordenanzas de los años 30 (la
ochava curva y los balcones corridos son [E], apoyados en las fotos del Barrio Jardín). La
inmigración por origen de la época 4 sigue con la tabla de `poblacion::origenes` (la época ya
existía en las tablas; pesos [E]).

---

## 2. Tipologías de la época 4 en el motor

Las casas se eligen como en las épocas anteriores (`structures::estilo::estilo`): con el
contexto `epoca == 3` (desde el paso a la época 4, `City::contexto_solar`),
`structures::epoca4::estilo4` pone la tipología (`tipo4`), los colores y los remates, y
`construir4` las dibuja. El año mínimo es 1930 (`ANIO_ART_DECO`).

| Nivel / uso | Tipo (`tipo4`) | Qué se ve |
|---|---|---|
| 1, afueras o nivel 2 sin densidad alta | **Chalet de barrio jardín** (62 %) | Una o dos plantas de revoque crema (o ladrillo visto) retiradas detrás de un jardín con cerco bajo y reja, techo de teja a cuatro aguas con alero, ventanas con postigos, porche con columnas, chimenea y un árbol [E] |
| ídem | **Casa racionalista** (38 %) | Dos cubos blancos encastrados (cal o hueso), uno con la esquina redondeada; azotea con baranda de caño, **ventana corrida**, ojo de buey y la escalera exterior del estilo «barco» [E] |
| 2 (vivienda) y 3 sin densidad alta | **Casa de apartamentos art déco** | 3 a 6 plantas, planta baja más alta con zócalo de granito, **ochava curva** (radio 3,5 m) en las esquinas con los balcones y el vidrio siguiendo la curva, balcones corridos (macizos con líneas horizontales o de caño), pilastras, faja en zigzag y coronamiento escalonado (50 %) [E] |
| 3, alta, frente a la rambla o clase alta | **Edificio en altura** | 9 a 15 plantas (10 a 14 frente a la rambla), las dos últimas retiradas en terrazas, torre-mirador en la esquina (55 %) o coronamiento escalonado [E] |
| comercio 2, sin esquina (20 %) | **Garaje art déco** | Fachada de dos plantas con el portón grande, las letras en relieve y pilastras escalonadas; adentro, la planta libre de asfalto con autos estacionados (modelos de detalle) [E] |
| comercio | Comercio en la planta baja | La casa de apartamentos o el edificio en altura con vidrieras [E] |
| industria (50 %) | **Fábrica nacional** | Nave de hormigón y ladrillo con ventanas corridas de hierro, la oficina racionalista al frente con letras y la esquina redonda, el tanque de agua elevado y la chimenea de hormigón [E] |

### Colores [E]
La paleta de `docs/epocas/04-art-deco-rambla.md` §11: revoques crema, ocre, hueso, gris
piedra y blanco (`REVOQUES4`, con pesos); relieves en ocre claro o blanco piedra; zócalos de
granito gris (≈ #7D7A75, `ROCK`); carpinterías en verde agua (≈ `COBRE_VERDE`), madera oscura
o hierro. Un material nuevo: `ASFALTO` (#3C3C3E), que llena la paleta de la GPU (96 ranuras: la
próxima época tiene que agrandar `PALETTE_SLOTS` y los dos arreglos de los shaders).

### Modelos de detalle nuevos
`Id::Auto` (sedán de los años 30 de 4,3 m: capó largo, guardabarros, estribos, faros, techo
redondeado; seis colores), `Id::Omnibus` (10 m, crema con la franja y ventanillas entre
parantes) e `Id::Surtidor` (surtidor rojo con el globo). Los autos se dibujan también como
agentes (abajo).

---

## 3. Edificios de servicio

| Edificio | Qué tiene en vóxeles | Fuente |
|---|---|---|
| Gran edificio de la plaza (uno por ciudad, a menos de 500 m de la plaza) | Basamento de 11 plantas con galería de arcos en la planta baja, ventanas pareadas, balcones cada dos pisos, pilastras, zigzag y dos cúpulas de cobre verde en las esquinas; torre en tres cuerpos (7, 5 y 2 plantas) que se achican; templete octogonal con columnas y cúpula; el **faro** arriba (luz) y el mástil. Unos 90 m al faro | Palacio Salvo [F]; forma [E] |
| Cine | Fachada de 14 m con ventanales verticales entre pilastras y remate escalonado, el cartel vertical luminoso con letras rojas, la **marquesina** corrida con lamparitas, puertas de vidrio y boletería, la sala alta detrás con salidas laterales | [E] |
| Estación de servicio | La marquesina volada sobre columnas finas con el frente curvo, tres **surtidores** en la isla, la oficina con la ventana corrida, el lavadero y el cartel alto, sobre asfalto | ANCAP 1931 [F]; forma [E] |
| Estación de ómnibus | Edificio racionalista con la torrecita del reloj y la ventana corrida, el andén cubierto por una losa curva sobre columnas y cuatro dársenas de asfalto | CUTCSA 1937 [F]; forma [E] |
| Hotel de la rambla (a menos de 80 m de un tramo abierto) | Seis plantas racionalistas con balcones corridos curvos en las puntas, la torre del letrero, la terraza con toldo y la confitería en la planta baja | [E] |

---

## 4. Sistemas de la época

- **Paso de la época 3 a la 4** (`city::epocas::epoca4`): 5.000 habitantes [E], puerto
  moderno, usina eléctrica, agua corriente y el acontecimiento del **Crac de los mercados de
  ultramar** (modo fiel: 1929–1930; historia alternativa: puerto moderno y 4.000 habitantes,
  1/36 por mes). Las **secuelas del Crac** bajan las llegadas a ×0,6 durante 36 meses [E].
  La decisión, para siempre: **el trazado de la costanera** (`Costanera`):
  - *Paseo amplio*: 9 m de paseo con bancos, palmeras y escalinatas a la playa; el valor del
    suelo frente a la rambla y el turismo ×1,3.
  - *Avenida rápida*: paseo de 4 m sin bancos ni palmeras; más autos (×1,5) y ómnibus (+4 por
    día); valor y turismo ×0,8.
  Pantalla de resumen y crónica como en las épocas anteriores.
- **La rambla** (`city::epocas::rambla`): al pasar se traza siguiendo la orilla del río
  (sondeos de 1 m sobre la normal, cada 20 m, con el rumbo corregido de a poco porque la
  orilla del mapa real es un escalonado de la grilla de alturas), con el eje a 26 m del agua.
  Arranca en las orillas más cercanas a la plaza que quedan a más de 300 m del muelle y del
  puerto moderno (la bahía es del puerto; la rambla mira al río abierto) y sigue hacia los dos
  lados; para en las puntas (más de 60° en 200 m), en los arroyos y en el borde del mapa. Se
  suaviza (radio mayor que el mínimo de las calles empedradas), se corta donde hay plaza,
  servicios, el muelle o agua, y queda el tramo libre con mejor nota (largo menos distancia a
  la plaza) de los doce arranques. Se parte en tramos de 350 m, el primero frente a la plaza. Cada tramo cuesta 35.000 pesos y tarda 10
  meses [E], de a uno (botón en el panel de la época). Al terminar: la **calzada** entra a la
  red de calles (carros, autos y ómnibus la recorren; los solares que pisa se borran, como El
  Bajo) y, del lado del agua, el **paseo**: cordón de granito, baldosas rosadas con juntas,
  baranda (murito blanco con pasamanos de hierro), coronamiento del muro de contención y
  escollera de bloques; farolas de dos brazos cada 30 m (luz por `luces_cerca`, 16 m e
  intensidad 1,5); en el paseo amplio, bancos cada 15 m, palmeras cada 24 m y escalinatas a la
  playa cada 150 m. El paseo queda como obstáculo (no se lotea) y se redibuja al cargar
  (`rambla_rebuild`).
- **Valor del suelo**: hasta +0,12 a menos de 400 m de la rambla abierta (× costanera), +0,06
  junto al gran edificio y +0,04 junto a un cine [E]. Los solares a menos de 70 m de la rambla
  se levantan como edificios en altura (contexto `costa`).
- **Turismo**: cada hotel de la rambla cobra 80 pesos por mes más 60 por tramo abierto, ×
  costanera; si la boca de un colector está a menos de 600 m de la rambla, la **playa está
  sucia** y rinde la mitad [E].
- **Autos y ómnibus** (`agentes::idm::Tipo::Auto`, `Tipo::Omnibus`): agentes como los carros,
  por la misma red y con el mismo modelo de conducción (IDM): auto a 30 km/h, 4,3 m; ómnibus a
  25 km/h, 10 m, que arranca y frena más despacio [E]. Por día (`City::motor_por_dia`): autos
  = habitantes/400 + 8 por estación de servicio (×1,5 con la avenida rápida; hasta 60);
  ómnibus = 6 + habitantes/1.500 con una estación de ómnibus (hasta 24); los domingos, la
  mitad. Los autos van de una casa a un comercio; los ómnibus cruzan la ciudad entre dos
  solares lejanos. Sin carriles todavía: siguen al de adelante (ver Pendiente).
- **Atracción**: el gran edificio y un cine suman ×1,05 cada uno a las llegadas.

## 5. Capturas (`MOTOR_EPOCA4=1 --demo-ciudad`)

![La ciudad del Art Déco](../capturas/epoca4-01-general.jpg)
![La rambla](../capturas/epoca4-02-rambla.jpg)
![Casas de apartamentos con ochava curva](../capturas/epoca4-04-apartamentos.jpg)
![Edificios en altura](../capturas/epoca4-05-altura.jpg)
![Chalets y casas racionalistas](../capturas/epoca4-06-chalets.jpg)
![El gran edificio](../capturas/epoca4-09-gran-edificio.jpg)
![Ómnibus y autos](../capturas/epoca4-14-autos.jpg)
![La rambla de noche](../capturas/epoca4-15-noche-rambla.jpg)

## 6. Pendiente

- **Carriles**: autos y ómnibus siguen al de adelante en la misma fila; falta el sistema de
  carriles (dos por sentido en la rambla y las avenidas), el adelantamiento de los autos, las
  paradas de ómnibus, los semáforos de la época y el estacionamiento.
- El estadio (datos verificados arriba), la usina del estado, la crecida de la costa que la
  rambla protege, la playa como recurso con arena y bañistas, los acontecimientos de la época
  (Segunda Guerra lejana, Guerra en Oriente, el campeonato y la hazaña, el fin del auge) y la
  transición a la época 5.
- La avenida que sale de la rambla tierra adentro (hoy el jugador la traza con las calles de
  siempre), el asfalto en las calzadas de la época (el material ya existe) y los tramos de la
  rambla en obra a la vista (hoy aparecen al terminar).
- Frigoríficos, barrios jardín con trazado propio y el tranvía que deja de circular.
- Medir en GPU real el costo de las farolas de la rambla (una luz cada 30 m).

## 7. Fuentes

- Wikipedia (es), «Palacio Salvo», «Rambla de Montevideo», «Estadio Centenario», «CUTCSA»,
  «ANCAP» (consultadas en diciembre de 2026).
- Intendencia de Montevideo, municipio B: «Documento base BIM Barrio Jardín» (11-09-2024).
- AMURA (amuraworld.com), notas sobre el art déco de Montevideo.
- El Observador (Uruguay), notas sobre los hitos art déco de Montevideo (Edificio Artigas).
