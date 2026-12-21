# TODO — pendiente

Estado de partida: último commit `1b13c47`; `cargo fmt`, `cargo clippy
--all-targets -- -D warnings`, `cargo build --all-targets` y `cargo test` en
verde.

## 1. Cartas, artefactos y objetos especiales

- [ ] Auditoría final carta↔motor y marcar cada carta como `exacta`,
      `aproximada` o `pendiente` en `docs/indice_cartas.md`.
- [ ] Equipo especial:
  - [x] `Abrojos`.
  - [x] `Bomba de Humo`.
  - [x] `Estuche de Reactivos`.
  - [x] Inventario y acciones de uso para estos objetos.
- [x] Sistema de Alquimia completo:
  - [x] Mazo de Alquimia real.
  - [x] Reactivos y elaboración de pociones.
  - [x] Banco de Alquimista y Estuche (5 usos).
  - [x] `Poción de Destino Imprevisible` desde el mazo real (hoy elige entre
        20 efectos implementados).
- [x] Artefactos con efectos únicos (todos los artefactos del catálogo):
  - [x] `Capa Élfica de Paso` (3 usos para atravesar paredes; atrapado si
        termina en roca).
  - [x] `Paseo Aéreo` (un turno sin activar trampas y cruzando fosos).
  - [x] `Cenizas de Fénix`.
  - [x] `Escamas de Elethorn`.
  - [x] `Escudo del Alba`.
  - [x] `Garra de Cuervo`.
  - [x] `Manto de las Sombras`.
  - [x] Resto de artefactos de expansión con efecto único: Botas de Conejo,
        Brazalete de Curación, Aguja/Pluma contra el Veneno, Polvo de
        Desaparición, Talismán de la Sabiduría, Amuleto del Norte, Brazaletes
        Élficos, Botas Élficas, Capa de Mago, Corona de las Sombras, Anillo de
        Calidez, Brazalete de Hielo, Tomo de Hechicero, armas artefacto
        (Espada Larga de la Fortuna, Filo del Fantasma, Hoja Fantasma, Bastón
        del Mago, Arco Élfico de la Venganza, Lanza de Dragón), Anillo de
        Hechizos, Varita Mágica, Vara de Telekinesis, Dedo con Anillo,
        Familiar de Mago, Esfera Celestial, Báculo Ancestral, Pergamino
        Hechizado y Varita de Hueso.
- [ ] Armas/equipo de expansión que siguen como alias del catálogo base:
  Espada Larga de la Fortuna, Varita de Celeridad, Hacha de Batalla de Hielo,
  Lanza de Dragón, Filo del Fantasma, Báculo Ancestral, Arco Élfico de la
  Venganza, Espada Larga de Hueso, Maza…
- [ ] Eventos de mazmorra y efectos de misión que aún usan aproximaciones.

## 2. Fichas y reglas de terreno restantes

- [ ] `Abismo Insondable`.
- [ ] `Niebla Venenosa` / `Niebla Viviente` (ilusión).
- [ ] `Sanctasanctórum`.
- [ ] `Hielo Mágico` atacable (5 Calaveras).
- [ ] `Tobogán de Hielo`.
- [ ] `Puente de Hielo` real (hoy aproximado).
- [ ] Monstruos entrando en `Río Helado` y otras casillas de hielo.
- [ ] Revisar si alguna ficha grande (templo, taberna, dragón) necesita
      rectángulo explícito ajustado al plano.
- [ ] Decidir el diseño del ala este sellada de `maps/tsqt/mision04.txt`.

## 3. Fase 2 — mapas desde los planos reales

- [ ] Reconstruir `congelado` M2–M10 (todos siguen muy lejos del plano real).
- [ ] Reconstruir el resto de expansiones que no coincidan con su plano:
      `trowl` restantes, `espejo`, `luna`, `toh`, `ttp`, `tsqt`, `cripta`,
      `delthrak`, etc.
- [ ] Herramientas: detección automática de muros internos, puertas, salas,
      escombros/estatuas y terreno coloreado en `tools/map_plan_extract.py`.
- [ ] Revisar asignaciones heurísticas de `[ROOM_TILES]`.

## 4. Efectos de misión

- [ ] Aplicar `[EFFECT]` a más misiones que documentan aproximaciones:
      escolta, transformaciones de jefe, invocaciones, bloques de hielo, salas
      especiales, llaves, etc. (más allá de Base M5 y TSQT M6).

## 5. UX y mejoras

- [ ] Resumen de misión al terminar: rondas, pasos, % explorado, monstruos,
      trampas, puertas secretas, oro, bajas y objetos.
- [ ] Diario de misión en `F4` (Objetivo / Pistas / Notas / Registro) con pista
      contextual de Mentor.
- [ ] Deshacer 1–3 pasos en la UI de partida mediante snapshots del estado
      (el editor ya tiene deshacer/rehacer).
- [ ] Opciones de reglas caseras en `F3`.
- [ ] Previsión de combate con probabilidades y resaltado de movimiento/amenaza.
- [ ] Ajustes finos de accesibilidad si aparece feedback de uso.
- [ ] Audio opcional: ya implementado pero desactivado por defecto hasta su
      fase.

## Notas de estado

- Editor: ya tiene edición de `[EFFECT]`, edición de `[ROOM_TILES]`,
  deshacer/rehacer y guardar/probar (`F5`); solo quedaría pulido visual/UX si
  se desea.
- Completado recientemente: tienda/pociones por `CardPool`, pociones completas,
  inmunidades del Señor de los Brujos M10, Daga Mágica Arrojadiza, pergaminos
  de hielo de El Horror Congelado, Hechizos de Terror de El Horror/Espejo/Luna
  y Aliento Ácido, reglas de terreno de hielo/Sala del Cetro/Sala del Cofre,
  y reconstrucción de `trowl/mision10` y `congelado/mision01`.
