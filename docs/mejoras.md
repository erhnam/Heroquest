# Estudio de mejoras — HeroQuest rolegame

Fecha: 2026-12-14

## 1. Resumen ejecutivo

El proyecto está en un estado sólido: motor separado de la interfaz, mapas
data-driven, 133 misiones de 17 campañas, editor propio y una batería amplia de
tests. La deuda principal ya no es “que funcione”, sino:

1. **Fidelidad de reglas**: varias mecánicas oficiales están aproximadas o no
   modeladas (llaves, escolta, transformaciones, invocaciones, salas giratorias,
   bloques de hielo, puentes, etc.).
2. **Geometría del contenido**: los IDs de sala ya son canónicos, pero muchas
   misiones conservan diferencias de casilla contra el tablero común.
3. **Experiencia de usuario**: faltan comodidades de un juego moderno
   (tooltips, historial de dados, comparación clara, accesibilidad, audio).
4. **Herramientas de contenido**: el editor ha mejorado mucho, pero aún no es un
   pipeline completo de autoría, validación y publicación.

## 2. Mapa del proyecto

| Área | Tamaño aproximado | Notas |
|---|---:|---|
| Motor y reglas (`src/game`) | ~8.000 líneas | `state`, `board`, `combat`, `magic`, `ai`, `dungeon`, `shop` |
| Interfaz gfx (`src/gfx`) | ~12.000 líneas | `modals`, `menu`, `map`, `editor`, `toolbar`, `panels` |
| Parser y validador (`src/map`) | ~2.700 líneas | `map.rs`, `validate.rs` |
| TUI (`src/ui`) | ~1.900 líneas | Segunda interfaz, menos prioritaria |
| Tests | 28 suites | Reglas, campañas, mapas, editor, progreso, party |
| Contenido | 133 misiones | 17 campañas + niveles de prueba |
| Plantillas | 2 | Tablero estándar y First Light provisional |

Fortalezas actuales:

- `GameState::apply(Action) -> Vec<Event>` mantiene el motor puro.
- Los eventos permiten que gfx, TUI, tests y futuros clientes consuman lo mismo.
- Formato de mapa legible, con `[BASE]`, máscaras, `[OBJECTS]`, `[ENTRY]`,
  `[EXIT]`, `[TRAPDOOR]`, `[TUNNEL]` y notas.
- Validador estructural y diagnóstico de accesibilidad.
- Dados deterministas con semilla y guardado de partida.
- Editor con tablero común, overlays, entradas y guardado con máscara.
- `cargo test`, `cargo build --all-targets`, `cargo clippy -D warnings` y
  `cargo fmt --check` limpios en el momento de este estudio.

## 3. Reglas y simulación

### 3.1 Mecánicas oficiales no modeladas o aproximadas

Hay muchas notas en los mapas que documentan aproximaciones. Las más repetidas:

- Llaves y cerraduras (Cobre, Cristal, etc.).
- Rescate y escolta de PNJ (Gothar, Alegraíz, Tharn, prospector, arcanos).
- Transformaciones de jefe (Forma de Demonio, Caldero, etc.).
- Invocaciones y refuerzos por evento o por fisura.
- Salas giratorias, bloques de hielo mágico, puertas que aparecen o caen.
- Trampas de equilibrio, columnas inestables, cornisa de hielo.
- Arrojar objetos a un foso o desgarro para cerrar la misión.
- Objetos de misión sin id propio (llaves, herramientas, frascos).
- Algunos hechizos de Terror se aproximan con otros del catálogo.

**Mejora propuesta:** un pequeño sistema de **efectos de misión** declarativo,
sin convertir el motor en un motor de scripts completo:

```text
[EFFECT]
id = abrir_trono
trigger = buscar_tesoro
room = 5
requires = llave_melar
message = ...
set = puerta_trono_abierta
```

Con un catálogo cerrado de condiciones y efectos (llave, contador, bandera,
spawn, transformación, teleport, daño, mensaje) se pueden modelar docenas de
misiones sin código ad hoc. Es la mejora de mayor impacto en fidelidad.

### 3.2 Semántica de `[EXIT]`

Hoy `[EXIT]` sustituye a `kill_all` y `return_to_stairs`: la victoria es estar
todos en la casilla, aunque el objetivo no se haya cumplido. Ya se corrigieron
las salidas triviales, pero sigue siendo un atajo en misiones de “rescatar y
volver” o “encontrar y escapar”.

**Mejora:** `[EXIT_REQUIRES_OBJECTIVE]` o `[EXIT_AFTER]` para que la salida solo
cuente si `objective_met`, si se ha matado a un jefe o si se lleva un objeto.
También conviene separar “salida” de “condición de victoria”.

### 3.3 Combate y dados

- La defensa se tira automáticamente; el jugador solo ve el resultado.
- No hay modo de dados manuales, aunque la app oficial deja tirar en mesa.
- El ataque no muestra una previsión de probabilidad ni de daño esperado.
- Faltan estados visibles unificados (aturdido, dormido, dominado, miedo,
  veneno, parálisis, fuego, etc.) más allá de iconos puntuales.

**Mejoras:** modo “dados manuales”, historial de tiradas, previsión de combate
con probabilidades, panel de estados y registro filtrable.

### 3.4 IA de Zargon

La IA actual es funcional, pero básica. Mejoras realistas:

- Mapa de amenaza por héroe y por casilla.
- Prioridad de objetivos: herido, mago, portador de objeto, héroe aislado.
- Monstruos a distancia que mantienen distancia y retroceden.
- Evitar trampas conocidas y casillas de foso.
- Uso de hechizos de apoyo/curación antes de atacar.
- Activación por grupos y “líder” que coordina.
- Niveles de dificultad configurables.
- Modo avanzado con iniciativa individual, como HeroCoop.

### 3.5 Movimiento y tablero

- Ya hay arrastre, camino y tirada mínima gratis.
- Falta deshacer el último paso dentro del turno (si las reglas lo permiten) o
  al menos confirmar el camino.
- La línea de visión ya distingue objetos que bloquean visión; se puede ampliar
  a cobertura parcial por tamaño y a monstruos grandes.

## 4. Interfaz y experiencia

### 4.1 Lo que ya está bien

- Iconos vectoriales de armas, armaduras, pociones, pergaminos y artefactos.
- Modal de pociones en tarjetas.
- Comparación de dados de arma en equipo y tienda.
- Haces de hechizo azul/morado.
- Marcador de entrada y salida.
- Barra de héroe con estados y aviso de turno de Zargon.

### 4.2 Mejoras de UX recomendadas

Prioridad alta:

- **Tooltip único de objeto** con nombre, dados, restricciones, comparación y
  motivo de no poder usarlo.
- **Inventario de grupo** con arrastrar y soltar entre héroes, huecos de equipo
  y objetos compartidos.
- **Filtros** en mochila y tienda: armas, armaduras, pociones, artefactos,
  usables, misiones.
- **Historial de dados** y registro de combate filtrable.
- **Registro de misión/objetivos** con pistas y eventos importantes.
- **Confirmación de acciones destructivas** (tirar objeto, abandonar misión).
- **Ajustes de accesibilidad**: tamaño de fuente, paleta para daltonismo,
  remapeo de teclas, alto contraste, velocidad de animaciones.
- **Onboarding contextual**: primer turno, primera búsqueda, primer ataque.

Prioridad media:

- Números de daño/curación flotantes.
- Cola de animaciones y transiciones entre héroes/Zargon.
- Vista previa de alcance y línea de visión al seleccionar hechizo.
- Leyenda del mapa y ayuda contextual.
- Mapa de teclas en pantalla.

Prioridad baja:

- Audio: efectos, ambiente, música y voces. No está en el alcance actual, pero
  es la mejora perceptiva más grande.
- TUI a la par con gfx para todas las funciones nuevas.

## 5. Contenido y pipeline

### 5.1 Estado

- 133 misiones con `[BASE]` y máscara.
- IDs de sala canónicos.
- Plantilla común y plantilla First Light provisional.
- Editor con tablero común, overlays, entradas y guardado con máscara.
- Diagnóstico de IDs canónicos limpio.
- Diagnóstico de geometría: muchas misiones conservan diferencias de casilla
  respecto a la plantilla; una parte son overrides necesarios de borde,
  entrada, puerta o nicho.

### 5.2 Mejoras de pipeline

- **Editor como herramienta completa**:
  - selector de plantilla y vista previa del tablero base;
  - pintar/borrar salas y pasillos completos;
  - validación en vivo (puertas, accesibilidad, muebles, entradas);
  - previsualización de la misión con entidades;
  - importar/exportar y duplicar misiones;
  - historial de deshacer con entradas y objetos.
- **Validador de contenido**:
  - toda sala con puerta o escalera;
  - toda entidad alcanzable;
  - ningún mueble tapando paso;
  - salidas no triviales;
  - objetos de misión referenciados.
- **Migrador de contenido**: convertir mapas antiguos, detectar IDs huérfanos,
  reparar salas y generar informes.
- **First Light**: plantilla definitiva y primeras misiones.
- **Internacionalización**: español/inglés como mínimo; los textos están muy
  repartidos entre mapas, eventos y UI.

## 6. Arquitectura y calidad de código

### 6.1 Puntos fuertes

- Motor puro y eventos.
- Tests de reglas y de campañas.
- Validadores y diagnósticos.
- Clippy/fmt/build limpios.

### 6.2 Deuda técnica

- Archivos muy grandes:
  - `src/gfx/modals.rs` (~2.450 líneas),
  - `src/map/map.rs` (~2.190),
  - `src/game/state.rs` (~2.030),
  - `src/gfx/menu.rs` (~1.550).
- Errores basados en `String`; conviene `thiserror` y errores estructurados.
- Parser y validador mezclan responsabilidades; separar parsing, resolución de
  plantilla y validación.
- Guardados: versión y migraciones; faltan tests de compatibilidad de versiones
  antiguas.
- Eventos sin versión explícita; para replay o clientes externos conviene un
  esquema versionado.
- Cobertura de UI y de rutas de error baja.

### 6.3 Mejoras concretas

1. Extraer `modals` en módulos por modal.
2. Extraer `Map::parse` en parser + `MapTemplate` + `MapValidator`.
3. Introducir `GameError`/`MapError` con contexto.
4. Añadir tests de round-trip de guardado y de migración de versiones.
5. Añadir tests de propiedad: accesibilidad, simetría de puertas, reciprocidad
   de túneles/trampillas, invariantes de inventario.
6. Añadir un test de replay determinista: misma semilla + mismas acciones =
   mismos eventos.

## 7. Testing y QA

- 28 suites, buena base.
- Añadir:
  - geometría de tablero y overrides;
  - guardado/carga y versiones;
  - parser con entradas inválidas y fuzz ligero;
  - accesibilidad de todas las salidas;
  - UI smoke tests (arranque, menús, modales);
  - contenido: todas las campañas cargan y terminan.
- CI: fmt, clippy, test, build; añadir cobertura y `cargo audit`/`cargo deny`.
- Métricas: mapa válido al 100%, tiempo medio de autoría de misión, número de
  overrides por mapa, incidencias de crash.

## 8. Distribución y plataformas

- Escritorio con macroquad; WASM es plausible.
- Mando y teclado remapeable.
- Multijugador: hotseat primero; online después (estado autoritativo + eventos).
- Mods: mapas de usuario, validación y compartición.
- Empaquetado: instaladores, actualizaciones, logs de crash.

## 9. Roadmap priorizado

### P0 — Terminar la base (1–2 semanas)

1. Cerrar la revisión de geometría de todas las campañas y dejar el diagnóstico
   en cero o con overrides documentados.
2. `[EXIT]` condicionada al objetivo.
3. Tests de migración de guardados.
4. Editor: validación en vivo y selector de plantilla definitivo.
5. Cobertura de rutas de error y de carga de campañas.

### P1 — Calidad percibida (2–4 semanas)

1. Tooltip único, comparación e inventario de grupo.
2. Historial de dados y registro filtrable.
3. Accesibilidad: fuente, daltonismo, teclas, alto contraste.
4. IA v2: amenaza, prioridad de objetivos, distancia, dificultad.
5. Audio básico.

### P2 — Escala (1–2 meses)

1. Sistema de efectos de misión.
2. i18n español/inglés.
3. WASM/web y mando.
4. Editor completo con validación y previsualización.
5. Mods y compartición de misiones.

### P3 — Largo plazo

1. Multijugador online.
2. Analítica y equilibrio.
3. Campañas y contenido nuevo.
4. Herramientas de importación semiautomática desde PDF/imagen.

## 10. Quick wins (1–3 días)

- Tooltip de objeto y comparación en todos los listados.
- Filtros en mochila y tienda.
- Historial de dados.
- Paleta para daltonismo y tamaño de fuente.
- Leyenda del mapa.
- Confirmación al tirar objetos.
- Slots de autoguardado.
- Mensajes de error de mapa con contexto.
- Igualar TUI y gfx en entradas/overlays.

## 11. Riesgos

- **Fidelidad de contenido**: cada aproximación es una decisión de reglas; hay
  que documentarla y probarla.
- **Compatibilidad de guardados**: cualquier cambio de estructura exige
  migración y tests.
- **Alcance**: el sistema de efectos, la IA y el multijugador pueden crecer sin
  límite; conviene un catálogo cerrado.
- **Rendimiento**: el tablero es pequeño; el riesgo está en animaciones y
  assets, no en la simulación.
- **Licencias**: no copiar assets/datos de HeroCoop; usar solo ideas y arte
  propio o con permiso.

## 12. Estado de implementación (2026-12-14)

Implementado en esta fase:

- `[EXIT]` condicionada con `requiere=libre|kill_all|objetivo`.
- IA de Zargon con prioridad por héroe frágil, lanzador, aislado y cercano.
- Los hechizos de Terror priorizan daño contra objetivos con 2 PC o menos.
- Historial de dados con `F7`.
- Puertas con llave: sección `[LOCK]`, llaves en el inventario del héroe y
  entrega automática al buscar tesoros cuya etiqueta contenga «Llave».
- Diagnósticos de IDs canónicos y de geometría de salas.
- Revisión de geometría de Base y Kellar, y revisión en curso por campañas.
- Sistema declarativo de efectos de misión (`[EFFECT]`): disparadores `inicio`,
  `entrar_sala`, `buscar_tesoro` y `matar`; condiciones de llave, bandera, oro,
  monstruos y objetivo; acciones de mensaje, bandera, llave, oro, curación,
  apertura de puerta, invocación, objetivo, teletransporte y revelado de sala.
  Los efectos no repetibles se guardan con la partida. Ya se usa en la Misión 5
  base (Talismán y llave del trono) y en TSQT 6 (mitades de la Llave de Ónix).
- Filtros de mochila y tienda: pestañas por tipo de objeto con `F` o clic,
  manteniendo la selección, la compra y el equipo al cambiar de filtro.
- Inventario de grupo con arrastrar y soltar: destinos válidos en verde,
  restricciones de clase en rojo y el motivo bajo las pestañas; el motor valida
  con `transfer_check` antes de mover el objeto.
- IA a distancia y dificultad: `Fácil`/`Normal`/`Difícil` en `F3`; kiting con
  retroceso y disparo, prioridad de portadores de objetivos en Difícil,
  búsqueda de posición con alcance y línea de visión y relevo tras atacar
  cuando otro monstruo (cuerpo a cuerpo o a distancia con línea de tiro) puede
  aprovechar la casilla junto al héroe, sin partir el movimiento alrededor de
  la acción y solo con movimientos libres.
- Animaciones de movimiento: deslizamiento suavizado con arco de paso para
  héroes y monstruos, cola de pasos de héroe y encadenado sin parpadeos.
- Accesibilidad: tamaño de texto (Normal/Grande/Muy grande), paleta para
  daltonismo, reducción de animaciones, alto contraste y esquema de movimiento
  flechas/teclado numérico, persistidos en `settings.json`.
- Audio: efectos sintetizados en memoria (pasos, puertas, combate, trampas,
  hechizos, oro, victoria y derrota), un sonido por lote con prioridad, música
  de fondo en bucle, volumen y silencio persistentes.

Pendiente inmediato:

- Revisar y usar el sistema de efectos en las misiones que hoy documentan
  aproximaciones (escolta, transformaciones, invocaciones, salas giratorias).
- Añadir edición de `[EFFECT]` al editor.

## 13. Recomendación

El siguiente bloque de mayor valor es:

1. terminar la geometría de las campañas,
2. condicionar `[EXIT]` al objetivo,
3. añadir tooltips/comparación/inventario de grupo,
4. mejorar la IA con prioridad de objetivos y dificultad,
5. dejar preparada la migración de guardados.

Con eso el juego gana fidelidad, claridad y capacidad de crecer sin romper lo
que ya funciona.
