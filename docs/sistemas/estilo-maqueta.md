# Estilo «Maqueta»: estilizado pero fiel

> Documento de dirección de arte, interfaz y diseño de juego. Complementa a
> [estetica-voxel.md](estetica-voxel.md), [motor-voxel.md](motor-voxel.md) y
> [tecnicas-minecraft-lod.md](tecnicas-minecraft-lod.md).
> Estado: **fase 1 (visual) implementada** en la v0.13.2-dev (`engine/src/render/estilo.rs` y los
> shaders). Las fases 2 a 4 (interfaz, jugabilidad, ritmo) están diseñadas acá y sin empezar.

## 1. El pedido y el límite

El jugador pidió que City Sim 2027 se sienta más como **Nova Roma** y **Kingdoms and Castles**:
en el aspecto, en la interfaz y en cómo se juega, con una intensidad **«estilizado pero fiel»**.

Lo que se toma de esos juegos es **el género y la sensación**: un constructor acogedor, que se
lee de un vistazo y que se mira como una maqueta sobre una mesa. No se copia nada concreto: ni
arte, ni nombres, ni íconos, ni la disposición de su interfaz, ni sus edificios, ni sus
recursos. Todo lo que se ve sigue siendo **Montevideo y Uruguay reales**, con sus fuentes
(ver `docs/fuentes/`, `arquitectura-colonial-fuentes.md`, `monte-1726-fuentes.md`): mismos
edificios, mismos materiales, misma geografía. Cambia **cómo se ve y cómo se juega**, no **qué**
se representa. El juego sigue sin representar la esclavitud (ver
`esclavitud-y-pueblos-originarios.md`).

## 2. Qué hace que esos juegos se sientan así (en general)

Rasgos comunes del género «constructor acogedor» (cozy builder), descriptos en términos generales:

| Rasgo | Qué produce | Lo que ya tenemos | Lo que falta |
|---|---|---|---|
| **Vista de maqueta**: cámara alta e inclinada, mundo chico y cercano, desenfoque en los bordes de la imagen | El jugador «mira una maqueta»; todo parece al alcance de la mano | Cámara orbital, vóxeles de 0,25/0,5 m | Desenfoque de maqueta (tilt-shift), luz de estudio |
| **Paleta limpia**: pocos colores por material, saturación media-alta, valores claros, poco ruido de textura | Cada cosa se reconoce por su color; la imagen descansa | Paleta rioplatense con desgaste y mucho detalle por material | Menos variación por vóxel, variantes gastadas más cerca de la limpia, detalle fino solo de cerca |
| **Luz cálida y sombras suaves**: sol dorado, sombras azuladas y claras, oclusión de contacto en la base de las cosas | Sensación de tarde agradable; los volúmenes se leen sin zonas negras | Sol con cascadas, AO por vértice, SSAO lejano | Más luz del cielo en la sombra, AO de contacto de cerca, gradación cálida |
| **Formas redondas y legibles**: copas como bolas, pasto parejo, agua de un color claro con orilla marcada | La naturaleza no compite con los edificios | Monte histórico, flora en micro-vóxeles | Copas menos moteadas, orillas con espuma, nubes |
| **Interfaz de íconos**: barra de construcción abajo por categorías, fichas con íconos y barras, indicadores sobre los edificios | Se juega sin leer párrafos | Paneles detallados (servicios, población, materiales, desarrollo) | Barra abajo, fichas visuales, indicadores flotantes, un panel por vez |
| **Necesidades simples**: comida, agua, vivienda, fe, seguridad, salud, trabajo | Objetivos claros, crecimiento visible | Simulación fina (servicios, epidemias, incendios, economía, población por grupos) | Capa legible arriba de la simulación (sin borrarla) |
| **Colocación suelta**: edificios sueltos que se conectan solos | Construir es rápido y tolerante | Lotes sobre el damero, trazado de calles | Senderos automáticos hasta la red |
| **Ritmo y metas**: hitos cortos, estaciones, dificultad elegible | Siempre hay «lo próximo» | Épocas con hitos históricos | Hitos por época a la vista, modo de dificultad |

## 3. Visual (fase 1, implementada)

### 3.1 Un estilo, no una calidad

El estilo es una opción aparte de la calidad: **Opciones → Estilo visual: Maqueta / Realista**
(`Settings::estilo`, `render::estilo::Estilo`). «Realista» es exactamente el aspecto de la
v0.13.1 (mismos píxeles: todo lo nuevo está detrás de `g.estilo.x`). «Maqueta» es el valor por
omisión de las opciones nuevas y de las viejas que no tienen el campo (`#[serde(default)]`). El
estilo no se guarda en la partida: es cómo la mira cada jugador.

Sin pantalla (capturas, bancos) manda `MOTOR_ESTILO=maqueta|realista` (Realista si no está),
así las capturas de los demás recorridos no cambian.

### 3.2 Paleta (en la subida a la GPU, no en `palette.rs`)

`palette.rs` sigue siendo la fuente de verdad de los colores reales (otros agentes le agregan
materiales). La Maqueta ajusta la paleta **al subirla a la GPU** (`estilo::color_material`):

- Saturación y valor por grupo (HSV sobre el sRGB). La primera prueba (más saturación en todo)
  dio un pasto verde limón y tejas anaranjadas: la Maqueta es **más limpia y clara, no más
  saturada**. Pastos ×0,86 de saturación (un verde de paño, menos ácido); copas ×0,96 y un 10 %
  más claras; flores ×1,1; tejas ×0,94, paja ×0,94, ladrillo ×0,98, madera ×1,0 con un 2–4 % más
  de valor; cales un 5 % más claras; piedra algo más neutra (×0,94); vidrio, hierro, rejas y luz
  de gas sin cambios. Un material que no está en la tabla (épocas nuevas) recibe un ajuste
  genérico chico (+2 % de valor).
- **Menos ruido**: las variantes gastadas (`CAL_SUCIA`, `OCRE_SUCIA`…) se acercan un 40 % a su
  limpia, y las tejas, paja y ladrillo oscuros o claros un 30 % a la pieza base. El desgaste sigue
  (es parte de la ciudad real), con menos manchas.
- **El tono no cambia** (prueba `la_maqueta_conserva_el_tono_de_cada_material`): la teja sigue
  siendo teja colonial, la cal sigue siendo cal. Nada se oscurece.

### 3.3 Luz y gradación

- Sol más dorado (×1,06 / 0,99 / 0,86 de día), cenit más azul, horizonte algo más cálido, y
  **un 16 % más de luz del cielo** en la sombra: las sombras se aclaran y se leen
  (`estilo::ajustar_luz`). De noche casi no cambia: la noche ya es azul con faroles ámbar.
- **Gradación** (`estilo.wgsl`, antes de la curva tonal, en terreno, flora, agentes, agua y
  cielo): saturación +5 % en los medios (no en los claros), claros cálidos (+2 % rojo, −3 % azul),
  sombras levemente frías y levantadas (solo de día: de noche la imagen se volvía gris),
  exposición +3 %. De noche los faroles alumbran un 27 % más (noche acogedora).
- **Sombras más suaves**: además del cielo, en la Maqueta la cara en sombra recibe un tinte frío
  claro (luz del cielo azul), no gris.

### 3.4 Volumen: oclusión de contacto

- La oclusión por vértice de la obra es un poco más honda (piso 0,42 → 0,34) y con una curva más
  suave: la base de las paredes, los aleros y los rincones se marcan como en una maqueta.
- Con la opción «Oclusión lejana» (SSAO, ya era una perilla del auto-ajuste y de los presets Alto
  y Ultra), la Maqueta la extiende **de cerca** con un radio chico (1,2 m que crece hacia los 2 m
  del lejano): la oclusión de contacto donde la pared toca la calle, debajo de los árboles y entre
  casas. Cuesta lo mismo por píxel que la lejana; antes de cerca salía temprano.

### 3.5 Menos ruido lejano

- Tinte por vóxel a la mitad (0,9–1,06 → 0,95–1,03).
- Variación de color de gran escala del campo y manchas de pasto a la mitad: el campo se ve
  parejo, como paño de maqueta, sin perder las zonas húmedas y secas.
- El detalle fino por material (tejas, juntas, tablas, empedrado) se apaga **antes** al alejarse
  (con la mitad de la distancia): de cerca se ven las tejas, de media altura solo el color del
  techo. Es la regla 1 de `estetica-voxel.md` llevada más lejos.
- Copas menos moteadas (0,68–1,15 → 0,84–1,08) y con la parte de arriba más clara: cada árbol se
  lee como una forma redonda.

### 3.6 Agua, flora y cielo

- **El Río de la Plata sigue color león** (fidelidad: es un río de agua turbia). La Maqueta lo
  hace algo más claro y limpio, con más reflejo del cielo y **una franja de espuma en la orilla**
  (donde el agua es baja): la costa se lee como un borde.
- Flora baja con menos variación por pieza.
- **Nubes**: cúmulos suaves en el cielo (ruido de valor de dos octavas, solo en la Maqueta),
  que se mueven con el reloj del juego. No proyectan sombra (fase 4 si se quiere).

### 3.7 Desenfoque de maqueta (tilt-shift)

Opción «Desenfoque de maqueta» (prendida por omisión con la Maqueta). Una pasada de pantalla
(`post.wgsl::fs_tilt`): la franja central de la imagen nítida y el arriba y el abajo desenfocados
con 12 lecturas en disco. Su fuerza crece con la distancia de la cámara (nada a la altura de la
calle, entero desde ~350 m, `estilo::desenfoque_px`); con la cámara baja la pasada no se dibuja.

### 3.8 Rendimiento y qué se apaga

| Parte | Costo | Se apaga con |
|---|---|---|
| Paleta, luz | 0 (se hace en la CPU al subir) | — |
| Gradación, detalle más corto, espuma, nubes | unas instrucciones por píxel | (nada: es el estilo) |
| AO de contacto | la SSAO de cerca deja de salir temprano | perilla «oclusión lejana» (presets y auto-ajuste) |
| Desenfoque | una pasada de pantalla + una textura del tamaño de la escena | la opción; el auto-ajuste en el piso de las sombras (`apply_knobs`) |

Mediciones en [§7](#7-mediciones).

## 4. Interfaz (fase 2, a diseñar en detalle con el agente de `ui/`)

Principio: **la simulación fina queda debajo, la interfaz muestra lo legible**. Nada de lo que hoy
muestran los paneles se borra: pasa a un segundo nivel («ver detalle»).

1. **Barra de construcción abajo** (`ui/mod.rs`, `ui/icons.rs`): una fila de íconos grandes por
   categoría — Calles, Viviendas, Comercio y oficios, Agua, Fe, Seguridad, Salud y educación,
   Puerto y defensa, Campo — y al tocar una, la fila de edificios de esa categoría con su ícono,
   costo (en íconos de material) y un renglón. Íconos propios en vóxeles (render del edificio
   real del catálogo visto en diagonal), no dibujos de otros juegos.
2. **Fichas visuales** (ficha de lote y de servicio): cabecera con el nombre histórico, luego
   barras (ocupación, salud, agua, materiales) e íconos de estado; el texto largo va en
   «Historia y fuentes», plegado.
3. **Indicadores flotantes** sobre los edificios (anclados al lote en pantalla, `overlay.wgsl` o
   egui): falta trabajo, falta agua, sin camino, en obra, incendio, epidemia. Uno por edificio a la
   vez (el más grave), con opción para apagarlos.
4. **Un panel por vez**: abrir uno cierra el anterior; los avisos van a una pila arriba a la
   derecha que se vacía sola.
5. **Tipografía**: una sola familia legible para el cuerpo y una de rótulo para los títulos (ya en
   `ui/theme.rs`); tamaños de 3 escalones, números con barras.
6. **Paleta de la interfaz** coherente con la Maqueta: pergamino claro, tinta oscura, acentos de
   teja y de cal azul (los colores de la ciudad).

Archivos: `ui/mod.rs`, `ui/icons.rs`, `ui/theme.rs`, `ui/services.rs`, `ui/poblacion.rs`,
`ui/materiales.rs`, `ui/desarrollo.rs`, `render/shaders/overlay.wgsl`.

## 5. Jugabilidad (fase 3)

### 5.1 Colocación suelta con senderos automáticos

Hoy se traza el damero y se zonifica. Se agrega, **sin quitar el damero** (la ciudad colonial real
era un damero de Leyes de Indias):

- Edificios sueltos (chacras, pulperías de camino, hornos de ladrillo, saladeros, capillas) se
  colocan donde se quiera; al soltarlos, `city/roads.rs` traza **un sendero de tierra** por el
  camino más corto (A* sobre la pendiente) hasta la red, y se cobra como calle.
- Dentro del ejido la colocación sigue alineada a la manzana (fidelidad histórica); fuera, libre.

### 5.2 Necesidades legibles (capa de lectura de la simulación)

| Necesidad (ícono) | Sistemas existentes que la calculan |
|---|---|
| Comida | `economy.rs` (abasto, carne, trigo), `recursos/`, campo |
| Agua | `services` (aljibes, pozos, aguadores; luego agua corriente), `water.rs` |
| Vivienda | `lots.rs`, `poblacion/` (hacinamiento, conventillos) |
| Fe | iglesia matriz, capillas (`services`) |
| Seguridad | serenos, fuerte, muralla, `services/fires.rs` |
| Salud | `services/epidemics.rs`, hospital, saneamiento |
| Trabajo | `economy.rs`, oficios, puerto (`services/port.rs`) |

Cada necesidad es un número 0–100 por barrio y por ciudad **derivado** (función pura nueva, p. ej.
`city/necesidades.rs`), que no cambia la simulación. La felicidad legible es su combinación. La
UI muestra las 7 barras; el detalle sigue en los paneles actuales.

### 5.3 Ritmo y metas

- **Hitos por época a la vista**: una lista corta de 3 a 5 metas históricas (p. ej. época 1:
  fundar la plaza, la iglesia matriz, la ciudadela, 1 000 vecinos; época 3: tranvía, estación,
  puerto nuevo), con recompensa y con lo histórico en la ficha (`city/epocas/`, `ui/epocas.rs`).
- **Estaciones** con efecto chico y visible (`climate.rs`): cosecha en verano, temporales en
  invierno.
- **Dificultad**: Tranquila (sin incendios ni epidemias graves, materiales baratos), Normal (lo de
  hoy) e Histórica (eventos con las fechas reales). Se guarda en la partida
  (`city/save.rs`, `#[serde(default)]` = Normal).

## 6. Plan por fases

| Fase | Qué | Archivos | Estado |
|---|---|---|---|
| 1 · Visual | Estilo Maqueta: paleta, luz, gradación, AO de contacto, menos ruido, agua, flora, nubes, desenfoque | `render/estilo.rs` (nuevo), `render/mod.rs`, `render/shaders/{estilo (nuevo), voxel, water, detail, agentes, sky, post}.wgsl`, `save.rs`, `menu.rs`, `app.rs`, `tour.rs` (`// [maqueta]`) | **Hecha** |
| 2 · Interfaz | Barra abajo, fichas visuales, indicadores flotantes, un panel por vez | `ui/*`, `overlay.wgsl` | Diseñada |
| 3 · Jugabilidad | Colocación suelta con senderos, necesidades legibles, dificultad | `city/roads.rs`, `city/necesidades.rs` (nuevo), `city/game.rs`, `city/save.rs` | Diseñada |
| 4 · Ritmo y pulido | Hitos por época, estaciones visibles, sombras de nubes, íconos de edificios en vóxeles | `city/epocas/*`, `ui/epocas.rs`, `climate.rs`, `sky.wgsl` | Diseñada |

## 7. Mediciones

Lavapipe (render por CPU, 4 núcleos) en una máquina compartida con otros trabajos (carga 15–30):
los números absolutos no dicen nada y el ruido es grande; valen las proporciones.

| Banco del juego (150 cuadros, mediana) | Realista | Maqueta |
|---|---|---|
| Calle (30 m): trabajo del hilo principal | 6,9 ms | 2,9 ms |
| Calle: GPU (marcas de tiempo; sin desenfoque a esa altura) | 3010 ms | 3092 ms (+2,7 %) |
| Media altura (260 m): trabajo del hilo principal | 15,1 ms | 14,1 ms |
| Media altura: GPU (con desenfoque al ~60 %) | 2836 ms | 2380 ms (ruido) |

El hilo principal no cambia (el estilo no agrega trabajo por cuadro en la CPU). La GPU queda dentro
del ruido; el costo esperado en una placa real es una pasada de pantalla de 13 lecturas (el
desenfoque) y unas decenas de instrucciones por píxel.

**Determinismo.** Con el estilo fijo la imagen solo depende de la escena: las vistas de noche del
recorrido `MOTOR_ESTILO_CAPTURAS=1` salieron idénticas byte a byte en dos corridas, con los dos
estilos. Las de día difieren entre corridas **igual con Realista que con Maqueta** (14–100 % de los
píxeles en ambas): el reloj del día y del agua sigue avanzando mientras el recorrido espera el
streaming, y con la máquina cargada esa espera cambia. Lo mismo pasa con el texto de
`--demo-ciudad` completo desde «crecer 60 meses» (el estado de la partida depende de cuántos
cuadros pasaron esperando); hasta ahí es idéntico entre los dos estilos, y el recorrido corto
(sin esperas antes de crecer) imprime lo mismo en todas las corridas.

## 8. Riesgos

- **Perder identidad**: una paleta «de juguete» borraría la diferencia entre la cal, el ladrillo y
  la piedra de las casas reales. Mitigación: el tono de cada material no se toca (prueba), los
  ajustes son de ±16 %, y «Realista» queda a un clic.
- **Fidelidad del paisaje**: el río no se pinta azul Caribe, el monte sigue siendo monte nativo,
  el campo sigue siendo pastizal. Las nubes son cúmulos de clima templado.
- **Rendimiento**: lo caro (AO de contacto, desenfoque) va con perillas que el auto-ajuste ya
  maneja; el resto es aritmética por píxel.
- **Conflictos con otros agentes**: los materiales nuevos de `palette.rs` reciben el ajuste
  genérico sin tocar este archivo; los cambios en archivos compartidos van marcados `// [maqueta]`.
- **Interfaz y jugabilidad simplificadas** podrían esconder la historia: por eso la simulación no
  se borra y lo histórico queda en «Historia y fuentes» de cada ficha.
