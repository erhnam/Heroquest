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

## Siguiente pasada: checklist

1. Implementar el sistema de efectos de misión.
2. Abordar UX: filtros, grupo con arrastrar y soltar, accesibilidad.
3. Audio e IA a distancia con dificultad.
4. Decidir el diseño del ala este sellada de `maps/tsqt/mision04.txt`.
5. Mantener `cargo fmt`, `cargo clippy --all-targets -- -D warnings`,
   `cargo build --all-targets` y `cargo test` limpios antes de comitear.
