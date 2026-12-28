# TODO — pendiente

Estado de partida: últimos commits de terreno de El Horror Congelado e Hielo
Mágico (`bd5b967`, `e86f514` y siguientes); `cargo fmt`, `cargo clippy
--all-targets -- -D warnings`, `cargo build --all-targets` y `cargo test` en
verde.

## 1. Cartas, artefactos y objetos especiales

- [x] Auditoría final carta↔motor: las 458 cartas de `cartas.txt` marcadas en
      `docs/indice_cartas.md` (458 exactas, 0 aproximadas y 0 pendientes):
      mercenarios de El Horror Congelado y La Luna del Terror contratables en
      tienda, Cuerno de Guerra de Mando (orden extra y renovación a mitad de
      precio), aliados animales con administración de pociones, Orbe de
      Respiración Acuática y Gremlin de Hielo cubiertos con tests.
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
- [x] Armas/equipo de expansión revisados: Espada Larga de la Fortuna,
      Daga Mágica Arrojadiza, Hacha de Batalla de Hielo, Lanza de Dragón
      (3 dados; 5 contra Dragón), Filo/Hoja Fantasma, Arco Élfico de la
      Venganza, Espada Larga de Hueso (nombre propio), Lanza de la Reina de
      Hielo, Varita de Telor (2 dados) y Varita de Mythic (3 dados); `Varita
      de Celeridad`/`Maza` quedan como alias documentados en `docs/objetos.md`.
- [x] Eventos de mazmorra y efectos de misión revisados: herramientas
      (`tools`/`bandolier`) como equipo especial, llaves automáticas por
      etiqueta, Pociones de Visión/Maldición, Elixir de Vida, botín de
      artefactos y cartas antes de resolver; las reglas que exigen mesa o
      cambios de tablero entre mapas quedan marcadas como aproximadas en la
      auditoría y en cada mapa.

## 2. Fichas y reglas de terreno restantes

- [x] Reglas de hielo según el PDF (páginas 5–6 y M4-E), corregidas:
  - [x] `Hielo Resbaladizo`: Escudo Blanco = cae y termina el turno;
        cualquier otro resultado permite seguir; Raquetas lo anulan.
  - [x] `Bóveda de Hielo`: tirada al entrar y al empezar turno; Calavera =
        1 PC; protecciones de frío lo evitan.
  - [x] `Río Helado`: cuesta 2 de movimiento por casilla; Escudo Blanco =
        1 PC; Monstruos no sufren limitaciones ni daño.
  - [x] `Cornisa de Hielo` (M4-E): una tirada al entrar (Calavera/Escudo
        Blanco seguro); Escudo Negro = 1 PC + segunda tirada (otro negro =
        desaparece; si no, vuelve a la casilla anterior).
  - [x] `Sala del Cetro` (solo Escudo Negro permite continuar al entrar).
  - [x] `Habitación del Tesoro del Gremlin`: sin tirada de daño propia al
        buscar (se quitó la regla errónea de `Treasure_room`).
- [x] `Niebla Viviente` (M7-D): al atacar a un Monstruo tira 1 Dado;
      Escudo Negro o Calavera = ilusión y pierde el ataque; solo Escudo
      Blanco ataca al Monstruo real. Los Monstruos sí ven a los Héroes.
- [x] Monstruos en `Río Helado` / `Hielo Resbaladizo`: confirmado en el PDF
      que los Monstruos no se ven afectados (no requieren tirada).
- [x] `Abismo Insondable`: foso central añadido en la sala 6 de
      `maps/congelado/mision10.txt` (se salta como foso; caer en
      `Bottomless_chasm_room` pierde al Héroe para siempre).
- [x] `Sanctasanctórum`: `tipo=sanctasanctorum` (solo entra un Héroe con la
      Esfera Celestial; los Monstruos no pueden entrar) y asignado a la cámara
      de Sinestra en `maps/espejo/mision10.txt`.
- [x] `Hielo Mágico` atacable con armas (`A` + clic en la ficha): 3 dados
      por ataque, se destruye al acumular 5 Calaveras; `Muro de Hielo` crea
      Hielo Sólido (bloquea el paso pero no la visión y desaparece al morir el
      lanzador) y `Puente de Hielo` crea un puente permanente de Hielo Mágico
      sobre fosos, trampas, Hielo Sólido/helado y el Abismo, que puede
      destruirse con 5 Calaveras.
- [x] `Tobogán de Hielo`: `tipo=tobogan` con dirección por `giro` (0 E, 90 S,
      180 O, 270 N); desliza a la última casilla del tile, no admite entrada
      en sentido opuesto, tira 1 dado (Escudo Blanco = 1 PC) y termina el
      turno; los Monstruos no pueden entrar. No hay aún mapa oficial que lo
      use, pero el formato y el motor lo soportan.
- [x] Fichas grandes (templo, taberna, dragón, Telor, tumba, trono) revisadas:
      no necesitan rectángulo explícito; el arte se ajusta al suelo visible de
      su sala y ampliarlo invadiría salas/muros vecinos (documentado en
      `docs/formato_mapas.md`).
- [x] Ala este de `maps/tsqt/mision04.txt`: se mantiene sellada como muro
      fuera del área jugable; no hay notas que describan acceso y no se
      inventan salas/puertas (documentado en el mapa).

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

- [x] Resumen de misión al terminar (`MissionSummary`): rondas, pasos,
      % explorado, monstruos, trampas, puertas secretas, daño, oro, bajas y
      objetos.
- [x] Diario de misión en `F4` (Objetivo / Pistas / Notas / Registro) con
      pistas contextuales de Mentor.
- [x] Deshacer la última acción en la UI de partida con instantáneas (tecla Z).
- [x] Opciones en `F3`: mazo de eventos, velocidad de Zargon, dificultad,
      tamaño de texto, daltonismo, reducir animaciones, alto contraste,
      controles, volumen/silencio/música y muebles atravesables.
- [x] Previsión de combate con probabilidades (herir/daño medio/matar) en la
      ficha del objetivo y resaltado de movimiento/amenaza.
- [x] Ajustes de accesibilidad: texto grande, paleta para daltonismo, alto
      contraste y reducción de animaciones.
- [x] Audio implementado y configurable en `F3` (volumen, silencio y música).

## Notas de estado

- Editor: ya tiene edición de `[EFFECT]`, edición de `[ROOM_TILES]`,
  deshacer/rehacer y guardar/probar (`F5`); solo quedaría pulido visual/UX si
  se desea.
- Completado recientemente: tienda/pociones por `CardPool`, pociones completas,
  inmunidades del Señor de los Brujos M10, Daga Mágica Arrojadiza, pergaminos
  de hielo de El Horror Congelado, Hechizos de Terror de El Horror/Espejo/Luna
  y Aliento Ácido, reglas de terreno de hielo/Sala del Cetro/Sala del Cofre,
  y reconstrucción de `trowl/mision10` y `congelado/mision01`.
