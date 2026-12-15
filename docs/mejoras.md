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

## 14. Estudio comparativo: HeroCoop y app oficial (2026-12-15)

Se revisaron la web pública de **HEROCoop** (`herocoop.es`), la ficha y notas
de la **HeroQuest Companion App** oficial de Hasbro/Avalon Hill, y las notas de
prensa de la futura *HeroQuest Digital Edition*. La conclusión es que nuestro
motor ya cubre buena parte de lo importante (reglas, campañas, IA digital,
editor, dados, guardado, accesibilidad); las mayores ideas que faltan están en
**claridad de sesión**, **ayuda al jugador**, **control del ritmo** y
**herramientas de autoría/comunidad**. Las ideas son inspiración de producto:
no copiar assets, textos ni sonidos de esas aplicaciones.

### 14.1 Qué hacen bien

| Referencia | Ideas observadas |
|---|---|
| **App oficial (Digital Zargon)** | Zargon digital para jugar en solitario o hasta 4 héroes; mapa de misión en pantalla; peligros que se revelan al explorar; seguimiento de eventos y progreso; registro digital de Cuerpo/Mente; hechizos y artefactos que se lanzan/disparan en pantalla; narración de Mentor/Zargon y ambiente; tutorial guiado para nuevos jugadores; diario de misión con pistas («Revelar pistas») y repaso de lo que se perdió; opción de «muebles intangibles» como regla casera; guardado y reanudación por grupo. |
| **HEROCoop** | Cooperativo 100 % contra Zargon; campañas oficiales, fan-made y mazmorras de la comunidad; **Dungeon Design Kit** para crear y publicar misiones; IA de monstruos ajustable y modo clásico/avanzado; estadísticas de monstruos visibles/ocultas y de jefes personalizables; **deshacer** instantáneo; dados y estados en pantalla; resumen de misión con exploración, pasos, bajas, trampas y puertas secretas; perfiles, oro, mercenarios y progreso de campaña; audio/ambiente y voces; traducción multiidioma; PDFs de reglas y questbooks. |
| **HeroQuest Digital Edition (anuncio)** | Multijugador online de hasta 4 héroes + un Zargon humano opcional; editor de misiones con disparadores de enemigos, puertas secretas, textos y mods. |

### 14.2 Matriz de oportunidades para nuestro juego

| Idea | Referencia | Estado actual | Propuesta concreta | Prioridad / coste |
|---|---|---|---|---|
| **Resumen de misión** | HeroCoop (summary), app oficial (progreso) | Hay victoria/derrota, pero no resumen detallado ni historial | Pantalla/popup al terminar: rondas, pasos, % explorado, monstruos derrotados/restantes, trampas activadas/desactivadas/restantes, puertas secretas, oro ganado, héroes caídos, objetos conseguidos. Guardar cifras por perfil. | Alta / Bajo |
| **Diario de misión con pistas** | App oficial (quest log + Reveal Quest Hints), HeroCoop (objetivos) | `F4` muestra briefing; el registro existe pero es efímero y mezclado | Renombrar/ampliar `F4` a pestañas **Objetivo · Pistas · Notas · Registro**: conservar introducción, notas de sala descubiertas, eventos clave y un botón «Pedir pista a Mentor» que muestre la siguiente pista contextual sin revelar la solución entera. | Alta / Medio |
| **Deshacer (undo)** | HeroCoop (botón deshacer con snapshot) | No existe; un clic equivocado en movimiento/ataque no se puede revertir | Pila de 1–3 snapshots antes de cada acción/paso o del turno completo, con botón `Z`/`Ctrl+Z` y aviso de «deshacer último paso»; en modo estricto deshabilitado si ya se reveló información nueva de tiradas. | Alta / Medio |
| **Tutorial contextual** | App oficial (guía de movimiento, acciones, búsqueda...) | Aviso inicial de bienvenida y ayuda `F1`; no hay pasos guiados | Primer turno de la primera misión: resaltar tirada de movimiento, movimiento, puerta, búsqueda, ataque y fin de turno según lo que falte; se puede desactivar en `F3`. Reutilizar el patrón de avisos existente. | Alta / Medio |
| **Reglas caseras y opciones de tablero** | App oficial («intangible furniture»), HeroCoop (modo clásico/avanzado, ocultar stats) | `F3` tiene accesibilidad, dificultad y audio; faltan opciones de tablero | Añadir toggles persistentes: «Muebles atravesables», «Mostrar estadísticas de monstruos siempre», «Ocultar barra de vida enemiga», «Confirmar fin de turno con acciones disponibles», «Dificultad personalizada (stat mods de jefes)». | Alta / Bajo-Medio |
| **Previsión de combate y movimiento** | HeroCoop (stats visibles, IA calculada) | Tooltip ya muestra vida/ataque/defensa y daño medio; no hay probabilidad ni rango de movimiento | Al mantener pulsado o seleccionar ataque: probabilidad de al menos 1 impacto, distribución de daño y probabilidad de matar; al seleccionar héroe: resaltar casillas alcanzables, línea de visión y casillas amenazadas por monstruos visibles. | Alta / Medio |
| **Modo de dados manuales** | App oficial (dados físicos y entrada de resultados) | El motor tira automáticamente; `RollMove` ya acepta caras | Opción `F3`: permitir introducir caras de dados de movimiento/combate/defensa con clic o teclado (calavera, escudo blanco/negro), manteniendo el modo automático por defecto. | Media / Medio |
| **Estadísticas de perfil y campaña** | HeroCoop (perfil/oro/mercenarios), app oficial (progreso) | Los perfiles guardan avance de misión y héroes; no hay panel de logros ni resumen acumulado | Añadir ficha de grupo/campaña: misiones completadas, mejor ronda, oro total, bajas, bestiario descubierto, misiones favoritas y logros sencillos. | Media / Medio |
| **Presentación narrativa de sala** | App oficial (narración, atmósfera), HeroCoop (audio/ambiente) | Avisos y registro; sin transición de revelado ni ambiente por campaña | Al revelar sala: pausa breve, título de sala/nota pública, sonido de ambiente por tema (cripta, hielo, jungla, palacio) y foco suave; opcional en `F3` y compatible con «reducir animaciones». | Media / Medio |
| **Más ayuda contextual en mapa** | App oficial (peligros al explorar), HeroCoop (barra de estado) | Hover de enemigo mejorado; estados solo en tooltip | Iconos/badges sobre tokens (dormido, aturdido, hipnotizado, foso, veneno), línea de tiempo de turnos y aviso antes de pisar una trampa ya descubierta. | Media / Bajo |
| **Editor más completo** | HeroCoop (Dungeon Design Kit), Digital Edition (quest editor) | Editor propio con plantilla, validación y guardado; sin efectos ni deshacer | Añadir edición de `[EFFECT]`, deshacer/rehacer, validación en vivo visible, «probar misión» desde el editor, duplicar/exportar/importar misión y generador de código de compartición local. | Alta / Alto |
| **Hot-seat cooperativo** | App oficial y HeroCoop (todos juegan héroes) | Un jugador controla a todos los héroes | Modo «un jugador por héroe» en la misma pantalla: pantalla de traspaso entre turnos, ocultar información privada y resumen de turno; base para futuro multijugador. | Media / Medio |
| **Online/mods** | Digital Edition (4 héroes + Zargon), HeroCoop (comunidad) | No existe | Más adelante: estado autoritativo, semilla y eventos sincronizados, paquetes de misiones firmados/validados. No es la siguiente pasada. | Baja / Alto |

### 14.3 Lo que ya tenemos y no hay que duplicar

- Campañas oficiales, fan-made y editor de mapas; navegación por expansiones.
- Motor de reglas con eventos, dados deterministas, IA de Zargon con dificultad.
- Guardado/carga, perfiles de grupo, tienda e inventario de grupo.
- Historial de dados (`F7`), accesibilidad, tamaño de texto, daltonismo, movimiento reducido y audio sintetizado opcional.
- Ficha flotante de enemigo con Cuerpo, Mente, Ataque y Defensa.
- Sistema declarativo `[EFFECT]`, puertas secretas ocultas, aliados y PNJ separados.

### 14.4 Siguiente pasada recomendada (orden sugerido)

1. **Resumen de misión** al ganar/perder (bajo coste, alto impacto emocional y de claridad).
2. **Diario de misión + pista de Mentor** en `F4` (aprovecha `map.intro`, `room_notes`, `log` y `[EFFECT]`).
3. **Undo de paso/acción** en la UI (la pureza de `GameState` lo hace viable con snapshots).
4. **Opciones de reglas caseras** en `F3` y **previsión de combate** con probabilidades.
5. **Editor: `[EFFECT]` + deshacer/rehacer + probar misión**.

Con estas cinco se cubre lo más visible de HeroCoop y de la app oficial sin
romper la arquitectura actual ni inventar reglas.
