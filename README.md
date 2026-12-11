# HeroQuest

![HeroQuest](images/Heroquest.svg)

Recreación del juego de mesa **HeroQuest** escrita en Rust: un motor de reglas
completo, dos frontends (terminal y gráfico) y un editor de misiones.

El motor está separado de la presentación: la interfaz solo lee el estado y
emite `Action`, y toda la lógica (movimiento, línea de visión, combate, trampas,
hechizos, tesoro y turno de Zargon) vive en `src/game`.

## Características

- **Dos frontends** sobre el mismo motor:
  - `gfx`: ventana con Macroquad (tablero, paneles, modales, tienda y dados animados).
  - `rolegame`: interfaz de terminal con Ratatui.
- **Campañas y misiones**: campaña corta, campaña base de 14 misiones oficiales
  y misiones de varias expansiones.
- **Selección de 1 a 4 héroes** (sin duplicados), como en el reglamento.
- **Dados interactivos**: el jugador tira movimiento, ataque, defensa, trampas…
  y ve el resultado antes de que se registre.
- **Editor de misiones** integrado en el frontend gráfico.
- **Guardado y carga** de partidas.
- **Reglas documentadas y verificadas** en [`REGLAS.md`](REGLAS.md), con tests
  que cubren mapa, expansiones y comportamiento del motor.

## Requisitos

- [Rust](https://rustup.rs/) con soporte para la edición 2024 (Rust 1.85+).
- En Linux, las dependencias habituales de Macroquad (X11/Wayland + OpenGL):

  ```bash
  # Debian/Ubuntu
  sudo apt install build-essential pkg-config libx11-dev libxi-dev libgl1-mesa-dev
  ```

## Compilar y ejecutar

```bash
# Frontend gráfico (binario por defecto)
cargo run --release --bin gfx

# Frontend de terminal
cargo run --release --bin rolegame
```

### Controles del frontend gráfico

| Acción | Control |
| --- | --- |
| Mover | Click en casilla adyacente o flechas |
| Atacar | `A` + click en el enemigo |
| Acciones | `A C S T U R G V B` |
| Elegir en listas | `1`–`9` |
| Terminar turno | `Espacio` / `Enter` |
| Guardar / cargar | `F5` / `F9` |
| Tirar dados | Botón **¡TIRAR!** |

En el editor: `1`–`0` y `-` pintan casillas, `H` héroe, `M` monstruo, `F` mueble,
`Tab` cambia de clase y `X`/click derecho borra.

## Estructura del proyecto

```
src/
  game/     Motor de reglas: estado, combate, IA, magia, trampas, tesoro…
  gfx/      Frontend gráfico (Macroquad)
  ui/       Frontend de terminal (Ratatui)
  map/      Carga, guardado y validación de mapas
  entity/   Héroes, monstruos y objetos
  dice/     Dados y tiradas
  turn/     Gestión de turnos
maps/       Misiones y expansiones en texto plano
tests/      Tests de expansiones, mapas y notas de misión
```

## Mapas y expansiones

Las misiones viven en `maps/` en formato de texto plano. Incluye la campaña base y
expansiones como *La Caída de la Torre*, *Los Terrores del Abismo*, *El Retorno
del Brujo*, *La Luna de Cristal*, *Delthrak*, *El Espejo* y *El Congelado*,
entre otras.

## Tests

```bash
cargo test
```

## Documentación

- [`REGLAS.md`](REGLAS.md) — reglas de referencia que el motor debe cumplir.

La documentación de trabajo interna (notas de diseño, fuentes y material de
referencia) se mantiene fuera del repositorio.

## Licencia

Por definir.
