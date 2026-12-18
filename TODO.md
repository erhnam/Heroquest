# TODO — próximas pasadas

Fecha: 2026-12-17

## Prioridades altas pendientes

- [x] Revisión senior de código (2026-12-17): corregir los hallazgos uno a uno.
  Ver la lista siguiente; los tests completos pasan pero faltan coberturas.

## Revisión senior de código (2026-12-17)

### Alta severidad

- [x] 1. Sacrificio de M16: `remove_dead` no debe revivir con pociones, hechizos, pergaminos ni Elixir a héroes `sacrificed`.
- [x] 2. Guardar/cargar en victoria: conservar `Phase::Victory` y `pending_reward_potions`, no duplicar recompensas ni convertir victoria en derrota.
- [x] 3. Anillo de Fuego: conservar `fire_ring_uses` al cambiar de misión y al transferir el artefacto.
- [x] 4. Borokk/`mind_attack`: el ataque mental debe respetar dormido, hipnotizado, aturdido y acobardado.
- [x] 5. Subyugación/Dominación: expirar al final del turno del lanzador y permitir que el héroe dominado ataque.
- [x] 6. Parálisis Mental: aplicar la regla de la carta (calaveras del atacante) y la defensa/ruptura correspondientes.
- [x] 7. Reliquias de misión compartidas/transferibles/recogibles; evitar softlock si muere el portador.
- [x] 8. Conclusión C: no dar el Cinturón del Poder al Mago/Bruja.
- [x] 9. Poción de Delthrak contextual en tienda y recompensas, no solo al resolver tesoros.

### Severidad media

- [x] 10. `EffectAction::Spawn` debe comprobar ocupación/muebles en ejecución (y revisar `Teleport`).
- [x] 11. Efecto `matar`: atribuir la recompensa al asesino o usar un héroe vivo de respaldo (Brazalete del Raptor a distancia).
- [x] 12. Cambiaformas: formas alcanzables con dado/carta, conservar inmunidad al aturdir y log con el nombre nuevo.
- [x] 13. M1 Delthrak: rescate de Tharn ligado a `rescatar=`/proximidad, no a revelar la sala.
- [x] 14. M9 Delthrak: el libro no debe cerrar la misión sin derrotar a las Momias Arcanas.
- [x] 15. Efectos `fin_turno`: reprocesar salas y `check_end`; no usar héroe eliminado como contexto.
- [x] 16. `has_visible_enemies` no debe contar gárgolas dormidas.
- [x] 17. Transiciones Delthrak sin descanso: activar `suppress_stats_once` para no contaminar estadísticas.
- [x] 18. Validación: sala de `[FORJA]`, razas de `[REFUERZOS]`, `WakeEnemy` vacío, `GiveArtifact` desconocido y `turno_zargon` con `sala`.
- [x] 19. Puertas de tile antiguas (`+`): pasar dados/turno a `open_door` para cerraduras nuevas.

### Observaciones menores

- [x] Regla de 0 PM: es regla general para todas las expansiones; el Héroe queda inconsciente (1 dado rojo de movimiento, 1 de ataque y 2 de defensa; sin bonos de equipo) y vuelve a la normalidad al recuperar Mente. Ya implementado en `Entity::unconscious()` y cubierto por tests.
- [x] `ChooseRewardPotion`: exigir `Phase::Victory`.
- [x] Guardados antiguos de Delthrak: derivar `delthrak_potions` al cargar si falta.

## Audio

Implementado con efectos sintetizados en memoria, pero **desactivado por
defecto** tras la feature de Cargo `audio` hasta la fase de audio (así no
aparece el aviso de macroquad sobre audio desactivado). Con `audio` activada:

- Pasos, puertas, ataques, trampas, hechizos, oro, victoria y derrota.
- Se elige un solo sonido por lote de eventos, con prioridad para victoria,
  derrota, trampas y combate, para no saturar en la fase de Zargon.
- Volumen (0/25/50/75/100 %) y silencio persistentes en `settings.json`, dentro
  de `F3`.
- Si el backend de audio falla, el juego sigue funcionando en silencio.
- Música de fondo sintetizada (pad de cuatro acordes con campana tenue), con
  bucle continuo y opción propia en `F3`.

## Filtros de mochila y tienda

Implementados en la interfaz gráfica:

- Ficha de personaje (`E`): pestañas de Todo, Armas, Armaduras, Pociones,
  Pergaminos, Artefactos, Herramientas y Misión; se cambian con `F` o con el
  ratón. Las teclas `1-9` siguen empuñando por el índice real del arma.
- Tienda: filtros de Todo, Armas, Armaduras, Pociones y Herramientas con `F` o
  clic. La selección se mantiene si el artículo sigue visible; si no, salta al
  primer artículo del filtro. Comprar y cambiar de héroe sigue funcionando.

## Inventario de grupo con arrastrar y soltar

Implementado en la ventana de grupo (`P` o `T` desde la tienda):

- Arrastrar una fila de objeto (o de oro) y soltarla sobre la pestaña de otro
  héroe ejecuta la transferencia.
- Al arrastrar, las pestañas se marcan en verde si el destino es válido y en
  rojo si la clase no permite el objeto; el motivo se muestra bajo las pestañas
  (por ejemplo, «El Mago no puede llevar esa arma»).
- El motor expone `Board::transfer_check` y `Board::transfer_gold_check`, que
  son la misma validación que aplica la transferencia real.
- Se corrigió la lista de armas vetadas al Mago para que coincida con los
  nombres reales del catálogo (`Espada Corta`, `Espada Ancha`, `Espada Larga`).

## IA a distancia y dificultad

Implementado en `src/game/ai.rs` y `src/game/difficulty.rs`:

- Niveles `Fácil`, `Normal` y `Difícil`, ajustables en `F3` y guardados con la
  partida.
- `Fácil`: los monstruos van al héroe más cercano y no hacen kiting.
- `Normal`: prioridad por héroe frágil/lanzador; los monstruos con ataque a
  distancia retroceden si el héroe se les pega y disparan desde la nueva
  posición.
- `Difícil`: además prioriza a quien lleva llaves/artefactos y, al retirarse,
  evita casillas rodeadas de héroes.
- La búsqueda de posición a distancia usa alcance, línea de visión y un BFS
  limitado por el movimiento; el propio arquero no se bloquea su línea de tiro.
- Tests en `tests/rules.rs`: objetivo fácil vs. normal y kiting normal vs. fácil.
- Relevo cuerpo a cuerpo: si un monstruo ataca desde su casilla (sin moverse
  antes) y le quedan movimientos libres, se aparta después del ataque para dejar
  libre la adyacente al héroe cuando otro monstruo cuerpo a cuerpo puede relevarlo
  o un aliado a distancia necesita esa línea de tiro. No parte el movimiento
  alrededor del ataque (REGLAS.md) y si no hay relevo mantiene el bloqueo.
- Un atacante a distancia que acaba pegado al héroe también favorece retirarse
  después de atacar si le quedan movimientos y no se movió antes.

## Animaciones de movimiento

- Deslizamiento con suavizado entrada/salida y pequeño arco de paso para héroes
  y monstruos.
- Los héroes ahora también se animan casilla a casilla (antes saltaban al
  destino). Un arrastre largo se ve en cola, sin saltos entre pasos.
- Las colas de enemigos y héroes encadenan el siguiente paso en el mismo tick
  al terminar el actual, evitando el parpadeo de un frame en el destino.

## Accesibilidad

Implementado en `F3` (se guarda en `settings.json`):

- **Tamaño de texto**: Normal, Grande y Muy grande; se aplica a los textos de
  interfaz y menús mediante `menu::set_font_scale`.
- **Paleta para daltonismo**: los indicadores rojo/verde (salud, destino de
  arrastre, destello de daño y anillo de ataque) pasan a naranja/azul.
- **Reducir animaciones**: la bandeja de dados cae al instante y los monstruos
  se desplazan sin deslizamiento.
- **Movimiento**: Flechas + teclado numérico, solo flechas o solo numérico.
- **Alto contraste** se mantiene como opción independiente.

## Sistema de efectos de misión

Implementado y documentado en `docs/formato_mapas.md` (sección 6):

- Disparadores: `inicio`, `entrar_sala`, `buscar_tesoro`, `matar`.
- Condiciones: `llave`/`objeto`, `flag`, `no_flag`, `oro`, `sin_monstruos`,
  `objetivo`, `enemigo`.
- Acciones: `mensaje`, `flag`, `quitar_flag`, `llave`/`objeto`, `oro`, `curar`,
  `abrir`, `spawn`, `objetivo`, `teleport`, `revelar`.
- Los efectos no repetibles se guardan con la partida y no vuelven a saltar al
  cargar.
- Tests propios en `tests/effects.rs` (7 casos) además de la suite de reglas.

Pendiente de contenido y herramientas:

- Aplicar `[EFFECT]` a las misiones que documentan aproximaciones (escolta,
  transformaciones, invocaciones, salas giratorias, bloques de hielo...).
- Añadir edición de `[EFFECT]` al editor (hoy crea misiones desde cero).
- Añadir `dano:N` u otras acciones solo si el contenido las necesita.

## Tiles de habitación de expansiones

Implementado el sistema de fichas de habitación con `images/Tiles/*.png`:

- Sección `[ROOM_TILES]` en los mapas: sala, imagen, `tipo=normal|giratoria`,
  rectángulo explícito opcional (`x/y/w/h`), rotación horaria del arte
  (`giro=0|90|180|270`) y cuatro `puertas=x:y;...` para la Sala Giratoria.
  Catálogo y validación en `src/map/room_tile.rs` y `src/map/map.rs`; pruebas
  en `tests/room_tiles.rs`. El catálogo completo de imágenes, tamaño, carácter
  y uso actual está documentado en `docs/formato_mapas.md` §15.
- Renderizado gráfico por casilla visible recortando el PNG (con niebla de
  guerra) en `src/gfx/map.rs`; precarga en `src/gfx/assets.rs`.
- Fichas aplicadas a `trowl` (Sala Giratoria y Salón del Trono), `congelado`
  (Cripta Congelada, Cueva/Bóveda/Cornisa de Hielo, Hielo Mágico/Resbaladizo,
  Río Helado, Cetro, Niebla Viviente, Sede del Poder, Tesoro y Abismo),
  `espejo` (Artífice, Alquimia y cámara de Sinestra), `toh` (arena, terraza,
  Ojo, Foso del Terror), `cripta` (taberna, pantano, pozo, forja/Moria, cripta
  y dragón), `luna` (canales, escondite, plaza, celda, templo), `ttp` (torre
  del mago, templo, tumba de Telor, salones, arena, cripta y capa) y `delthrak`
  (`Jungle*`, tronco y rincón de jungla). `base`, `ltdk` y `tsqt` no llevan
  fichas propias, según las fuentes.
- Sala Giratoria (M2-A de `trowl`) automatizada: al intentar salir se tira 1
  Dado Rojo (`1-2` Puerta 1, `3` Puerta 2, `4-5` Puerta 3, `6` Puerta 4) y se
  sale por la casilla configurada; si está ocupada/bloqueada se bloquea el
  paso sin gastar movimiento.

Pendiente de más contenido:

- [x] Automatizadas las reglas de ficha con mecánica completa: hielo
      resbaladizo, placa de hielo, cornisa de hielo, bóveda de hielo, río
      helado, Sala del Cetro y Sala del Cofre. Quedan como arte/notas las de
      mecánica ambigua (Abismo Insondable, Niebla Viviente/Venenosa,
      Sanctasanctórum) para no inventar tiradas.
- [ ] Revisar si alguna ficha grande (templo, taberna, dragón) necesita un
      rectángulo explícito ajustado al plano original en lugar de ajustarse al
      bbox de la sala.
- [x] Edición de `[ROOM_TILES]` en el editor (en Pintar: `G` asigna/cambia la
      ficha de la sala bajo el cursor y `Ctrl+G` la borra; se guarda y valida).

## Rehacer mapas posteriores a Kellar (Fase 0 en curso)

- [x] Documentado el problema de maquetación de los PDF: páginas PDF con dos
      páginas de libro apiladas (`a`/`b`), planos separados de sus notas y
      páginas giradas.
- [x] Herramienta `tools/split_pdf_pages.py` para separar páginas/recortes y
      generar hojas de contacto.
- [x] `docs/indice_mapas.md`: índices verificados de `trowl` (incluido el mapa
      real de M10 en `p07a`, antes reconstruido solo desde notas), `ttp`,
      `congelado` (mitades `a`/`b`), `tsqt` y `cripta`; pendiente completar
      `espejo`, `luna`, `toh`, `delthrak` y misiones online.
- [x] `tools/map_plan_extract.py`: calibración 26x19 de un plano y comparación
      suelo/roca (muestreo de color que distingue roca rosa uniforme de suelos
      rosas moteados e iconos/trampas). Resultado: `trowl/m01` tiene **0
      discrepancias** con `p09a` (1 casilla dudosa por icono); `congelado/m01`
      difiere en ~130 casillas de `p15a`: la reconstrucción antigua de
      `congelado` no corresponde al plano real y hay que rehacerla.
      Importante: los planos usan muros de borde (líneas gruesas) y puertas
      entre salas; la máscara suelo/roca sola no captura esas paredes internas
      — hay que segmentar salas/puertas antes de sustituir `[TILES]`.
- [x] `docs/indice_cartas.md`: inventario de PDF de cartas por expansión,
      reglas de cotejo, estado de volcado y discrepancias detectadas entre
      `docs/fuentes` y los PDF (especialmente La Maga del Espejo).
- [x] `cartas.txt` + `src/game/cartas.rs` + `tests/cartas.rs`: fichero de texto
      con nombre y descripción completa de cartas, cargado por el juego y usado
      al mostrar descripciones. **458 bloques**: base oficial + Fimir (83), FM
      de carpeta base (45), trowl oficial (14), Kellar (15 + FM), Telor (10),
      Tormento (8), trowl FM (7), Nuevos Comienzos FM (7), Horror Congelado
      (36 + Extra FM + Jefes FM), Maga del Espejo (34 + FM), Luna del Terror
      (56), Delthrak (35), Cripta (18), Horda del Ogro (14) y Mazo de Eventos
      opcional (46), Héroes HQ21 Pícaro/Monje (15) y 3 hechizos mentales de
      Horda del Ogro (libreto). Reimpresiones exactas no duplicadas; los
      perfiles de Pícaro/Pícara y Monje se releyeron del PDF/PNG a alta
      resolución y las cartas de héroe/habilidades/hechizos de héroe se
      incluyen siempre en cualquier pool. Título y texto de carta enlazados
      en hechizos/pergaminos, habilidades, pociones, hallazgos (avisos
      modales), artefactos, eventos, tienda, inventario y registro.
- [x] `src/game/card_pool.rs`: pool de cartas por campaña (Base + expansión)
      y selector de cartas por categoría para misiones personalizadas (gfx y
      TUI), persistido en `SaveData.card_pool`; `TreasureDeck::from_pool`
      construye el mazo de Tesoro real desde el pool (incluye cartas de
      expansión y cartas de héroe siempre disponibles).
- [x] Monje HQ21: 8 Técnicas reales de los 4 Estilos Elementales, una técnica
      por turno, agotamiento de estilo, Fuego bloqueado hasta agotar Aire/
      Tierra/Agua, recuperación sin monstruos en línea de visión y técnicas
      automáticas (Dragón Volador, Fuerza de Montaña, Torrente Giratorio y
      Marejada). Pruebas en `tests/monk.rs`.
- [x] Tienda y pociones por pool: `shop::catalog_for_pool` filtra por
      `CardPool` y añade equipo/pociones con precio de la expansión;
      `potion::from_card` implementa todos los efectos de poción del catálogo:
      restauración Cuerpo/Mente/Superior, Recuperar hechizos, Batalla,
      Celeridad/Velocidad 500, Grog Ogro, Visión, Destreza (+5/salto),
      Fuerza Gélida (doble daño), Furia de Batalla/Combate, Piel Congelada,
      Resistencia Mágica (anula hechizo), Calidez, Destino Imprevisible y
      curación de licantropía; armadura Guanteletes.
- [x] Señor de los Brujos (trowl M10): `permite_fuego=1` y `permite_daga=1`
      amplían `solo_filo=1` a Fuego de la Ira, Bola de Fuego y Daga Mágica
      Arrojadiza (impacto automático de 1 daño sin defensa, se pierde).
- [ ] Fase 1: comprobar y corregir cartas/efectos que falten o estén
      aproximados tras el índice de cartas (quedan artefactos/objetos
      especiales y equipo especial).
      Hechos los pergaminos de hielo de El Horror (Escalofrío, Tormenta de
      Hielo, Puente de Hielo, Recuperación Psíquica, Patinar, Calidez), Rayo
      Mortífero de pergamino y los Hechizos de Terror de El Horror Congelado,
      La Maga del Espejo, La Luna del Terror y Aliento Ácido (Venim).
- [ ] Fase 2: reconstruir mapas por expansión desde el plano real y sus notas
      emparejadas. Hechos: `trowl/mision10` (plano `p07a`) y
      `congelado/mision01` (plano `p15a`). Siguiente: resto de `congelado` y
      demás expansiones.

## Geometría contra el tablero común

Los cinco grupos de subagentes han terminado y están comiteados. La alineación de
IDs de sala canónicos está limpia en todas las campañas; las diferencias que
quedan son overrides deliberados documentados dentro de cada mapa con un bloque
`# Alineación board.txt`.

- Las puertas automáticas se añadieron solo para dar conectividad; no se eliminó
  ninguna puerta, escalera, entrada, salida, túnel, trampilla ni nota.
- Los overrides responden a nichos del tablero ocupados por contenido, salas
  agrupadas y pasillos propios del plano; reducirlos más exigiría cambiar la
  numeración o la geometría de las salas de misión.
- Único pendiente de diseño: `maps/tsqt/mision04.txt` mantiene sellada el ala
  este (salas 6, 12, 16, 20 y 23) porque el plano las separa con muros, no con
  bordes de sala. Abrirlas requiere convertir muro en suelo, no una puerta.
- Diagnósticos:
  ```bash
  cargo test --test map_validation room_geometry_report -- --ignored --nocapture
  cargo test --test map_validation reachability_report -- --ignored --nocapture
  ```

## Grupos completados y comiteados

- **Retorno + Telor** (`cbca22d`):
  - `trowl` arreglado; `notes_trowl` 13/13 y `trowl` 6/6.
  - `ttp` verde; `notes_ttp` 16/16 y `ttp` 9/9.
- **Luna + Delthrak** (`e262000`):
  - `notes_luna` 12/12 y `notes_delthrak` 18/18.
  - Delthrak con puertas y accesibilidad validadas.
- **Congelado + Espejo** (`e1a395a`):
  - `notes_congelado` 12/12 y `notes_espejo` 18/18.
  - Accesibilidad y conexiones revisadas sin errores.
- **Cripta + sueltas** (`3be767d`):
  - `notes_caida` 10/10, `notes_cripta` 13/13, `notes_nc` 18/18.
  - `notes_norte` 6/6, `notes_reinabruja` 13/13, `notes_rogar` 7/7, `notes_xorxel` 6/6.
- **Reina + Horda** (`077b1a9`):
  - `notes_tsqt` 16/16, `notes_toh` 15/15 y `tsqt` 4/4.
  - Salvo el ala este de TSQT M4, accesibilidad validada.

## Estado del repositorio

- `cargo test` completo en verde.
- `map_validation` en verde (los informes de geometría y accesibilidad son
  diagnósticos ignorados, no fallos).
- La alineación de salas está comiteada por grupos.

## Ideas del estudio HeroCoop / app oficial (ver `docs/mejoras.md` §14)

Prioridad alta:

1. Resumen de misión al terminar: rondas, pasos, % explorado, monstruos,
   trampas, puertas secretas, oro, bajas y objetos.
2. Diario de misión en `F4` (Objetivo / Pistas / Notas / Registro) con pista
   contextual de Mentor.
3. Deshacer (1-3 pasos) en la UI mediante snapshots del estado.
4. Opciones de reglas caseras en `F3` (muebles atravesables, stats de
   monstruos, confirmar fin de turno, etc.).
5. Previsión de combate con probabilidades y resaltado de movimiento/amenaza.
6. Editor: edición de `[EFFECT]`, deshacer/rehacer y «probar misión».

## Siguiente pasada: checklist

1. Seguir aplicando el sistema de efectos a misiones concretas (ya están la
   Misión 5 base y TSQT 6: llave del trono, Talismán y mitades de la Llave de
   Ónix).
2. Añadir edición de `[EFFECT]` al editor.
3. Ajustes finos de accesibilidad si aparece feedback de uso.
4. Decidir el diseño del ala este sellada de `maps/tsqt/mision04.txt`.
5. Mantener `cargo fmt`, `cargo clippy --all-targets -- -D warnings`,
   `cargo build --all-targets` y `cargo test` limpios antes de comitear.
