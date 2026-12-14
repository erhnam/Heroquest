# TODO — próximas pasadas

Fecha: 2026-12-14

## Prioridades altas pendientes

1. **Sistema genérico de efectos de misión**
   - Condiciones y acciones declarativas para llaves, escolta/rescate, transformaciones, invocaciones, salas giratorias, bloques de hielo, puentes y trampas de equilibrio.
   - Debe integrarse con `[EXIT] requiere=objetivo`.

2. **Filtros de mochila y tienda**
   - Armas, armaduras, pociones, pergaminos, artefactos, herramientas y objetos de misión.
   - Mantener selección, compra y equipo al cambiar de filtro.

3. **Inventario de grupo con arrastrar y soltar**
   - Transferir objetos y oro entre héroes con ratón.
   - Resaltar destinatarios válidos y mostrar restricciones de clase.

4. **Accesibilidad avanzada**
   - Tamaño de fuente global.
   - Paletas para daltonismo.
   - Remapeo de teclas.
   - Velocidad de animaciones y reducción de movimiento.

5. **Audio**
   - Efectos de combate, movimiento, puertas, trampas y hechizos.
   - Ambiente y música.
   - Volumen y silencio persistente.

6. **IA a distancia con dificultad**
   - Kiting: monstruos con arma a distancia mantienen distancia.
   - Niveles fácil/normal/difícil.
   - Prioridad de objetivos ya implementada; ampliar a uso de cobertura y retirada.

## Trabajo de los subagentes (geometría contra el tablero común)

Estado: **5 subagentes pausados**. Hay cambios sin comitear en el árbol.

### Congelado y Espejo

- Añadidas puertas de borde en congelado M1–M10 y espejo M3, M5, M7, M8 y M10.
- Congelado M6: cofre movido a `(11,14)` sala 19.
- Espejo M10: `(14,14)` convertida en sala 4, puertas del Rastrillo y sala 12.
- Tests: `notes_congelado` 12/12 y `notes_espejo` 18/18.
- Pendiente: documentar overrides de geometría y revisar puertas automáticas/accesibilidad.

### Retorno y Telor

- **Telor (`ttp`)**: 13 mapas alineados; `notes_ttp` 16/16 y `ttp` 9/9.
- **Retorno (`trowl`)**: 10 mapas modificados, pero **roto a medias**.
  - Error: `maps/trowl/mision02.txt: Enemy en (8,15) declara sala 13 pero el tile pertenece a la sala 22`.
  - `tests/trowl` falla al parsear y `notes_trowl` tiene 4 tests fallando.
  - Decisión pendiente: revertir `trowl` a su último commit verde o corregir salas declaradas, puertas y tests.

### Reina de los Espíritus y Horda

- TSQT M2: cofre falso a sala 15. TSQT M4: puerta secreta movida a `18,15,E`.
- Horda: puertas añadidas en M1–M10; 3 orcos movidos a sala 21.
- Tests: `notes_tsqt` 16/16 y `notes_toh` 15/15.
- Pendiente: reducir/documentar diferencias de geometría (aprox. 3–32 casillas en TSQT y 10–28 en Horda).

### Luna y Delthrak

- Luna sin cambios.
- Delthrak: puertas y ajustes 14→15 en M1 y M4.
- Tests: `notes_delthrak` 18/18 y `notes_luna` 12/12.
- Pendiente: cerrar diferencias de geometría y documentar overrides.

### Cripta y campañas sueltas

- Modificados: `nc`, `cripta/m08`, `norte`, `caida`, `reinabruja`.
- `rogar` y `xorxel` sin cambios aplicados.
- Estado no verificado del todo por falta de recompilación en su último tramo.
- Pendiente:
  - `rogar`: mover Estante, Banco del alquimista, Sarcófago y Potro; ajustar artefactos y salas; añadir puertas; actualizar tests.
  - `xorxel`: corregir sala de D (`21,17` es 23) y Sarcófago (sala 13).
  - `cripta` M1–M10: revisar geometría completa (solo M8 tocado).
  - `caida`: confirmar escombros de `(13,3)`, `(14,3)` y `(13,4)` en sala 0.
  - Re-ejecutar todos los tests del grupo y `room_geometry_report`.

## Grupos completados y comiteados

- **Retorno + Telor** (`cbca22d`):
  - `trowl` arreglado; `notes_trowl` 13/13 y `trowl` 6/6.
  - `ttp` verde; `notes_ttp` 16/16 y `ttp` 9/9.
  - Quedan diferencias de geometría documentadas en algunos mapas.
- **Luna + Delthrak** (`e262000`):
  - `notes_luna` 12/12 y `notes_delthrak` 18/18.
  - Delthrak con puertas y accesibilidad validadas.
  - Luna y Delthrak conservan overrides de sala documentados.
- **Congelado + Espejo** (`e1a395a`):
  - `notes_congelado` 12/12 y `notes_espejo` 18/18.
  - Accesibilidad y conexiones revisadas sin errores.
  - Overrides de geometría documentados en cada mapa.

## Estado del repositorio

- `cargo test` solo falla en `expansion_campaigns_load_and_are_listed` por `trowl`.
- El resto de suites comprobadas pasan.
- Hay **117 archivos modificados** sin comitear (mapas y tests de los grupos anteriores).
- No se ha comiteado nada desde la pausa.

## Siguiente pasada: checklist

1. Decidir `trowl`:
   ```bash
   git checkout -- maps/trowl tests/notes_trowl.rs
   ```
   o corregir salas declaradas y tests.
2. Revisar y comitear por grupos los cambios verdes.
3. Continuar la geometría con `room_geometry_report`:
   ```bash
   cargo test --test map_validation room_geometry_report -- --ignored --nocapture
   ```
4. Implementar el sistema de efectos de misión.
5. Abordar UX: filtros, grupo con arrastrar y soltar, accesibilidad.
6. Audio e IA a distancia con dificultad.
7. Mantener `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo build --all-targets` y `cargo test` limpios antes de comitear.
