# Índice de cartas y efectos

Fase 0 del catálogo de cartas. La fuente es cada PDF de cartas de la
expansión revisado visualmente; `docs/fuentes/` es apoyo, no verdad
automática.

**Textos completos:** el fichero raíz `cartas.txt` es la fuente de verdad para
el nombre y la descripción completa de cada carta que se muestra en el juego.
Se carga en `src/game/cartas.rs` (`parse`, `todas`, `por_nombre`,
`por_nombre_y_tipo`, `por_id`, `texto`, `texto_de`, `texto_o`, `texto_o_tipo`)
y se usa como respaldo preferente al mostrar descripciones de hechizos/objetos
(`gfx`, estado y tesoro). El formato se explica en la cabecera de `cartas.txt`:
bloques `=== Nombre ===` con `id` (opcional), `tipo`, `expansion`, `grupo`
(opcional), `precio` (opcional), `copias` (opcional) y `texto`. Las cartas
homónimas de distinto tipo se distinguen por `tipo` o `id` (p. ej. `Tempestad`
de Héroe y de Terror; dos `Oro!`, dos `Peligro!` y dos `El Señor de los Brujos`
con `id` explícito). Solo se añaden cartas cotejadas; las dudosas se marcan y no
se inventan.

Estado actual del `cartas.txt`: **142 bloques**, todos con texto:

- **Sistema base oficial + Fimir extra (83):** 8 Cartas de Héroe (incluye
  variantes de género), 9 Cartas de Monstruo (incluye Fimir, `Base (Extra FM)`),
  12 Hechizos de Héroe (Aire/Fuego/Agua/Tierra), 12 Hechizos de Terror,
  12 cartas de Tesoro (con copias: Gema ×2, Oro 15 ×2, Oro 25 ×2, Joyas ×2,
  Peligro foso ×2, Peligro flecha ×2, Monstruo Errante ×6, Poción Curativa ×3),
  16 cartas de Equipo de la Armería y 14 Artefactos. Texto literal de
  `docs/fuentes/sistema-base.md` / PDF de cartas base.
- **PDFs fan-made de la carpeta base (45):**
  - `Base (Bruja Demoníaca y Druida Oso, FM)` (2): Bruja Demoníaca y Druida Oso.
  - `Mythic (FM)` (32): héroes Bardo/Bruja/Druida; sus 9 Hechizos de Héroe;
    Aliento Ácido (Terror); jefes extra Venim/Fellmarak/Reina de Espíritus;
    6 artefactos; Daga (reimpresión Mythic, `id: mythic_daga`), Estoque y
    Varita; 4 pociones; Orbe de Respiración Acuática, Vial de Ungüento
    Protector y Aceite de Inmunidad. `Fuerza Vital` queda marcado `[DUDOSO]`
    en su texto (el nombre no casa con el efecto impreso).
  - `Jefes Finales (FM)` (11): Verag, Guardián de la Tumba, Sir Ragnar, Ulag,
    Gulthor, Grak, Guerrero del Terror de Piedra, Wardoz, Balur, y dos versiones
    de El Señor de los Brujos (Misión 12 y Misión 14) con `id` explícito.
- **`trowl` oficial (14):** 5 Pergaminos de Hechizo, 5 Artefactos y 4 Pociones
  con texto literal del PDF.

Las Cartas de Monstruo/Jefe de los PDFs base/Mythic/Finales no traen texto
descriptivo impreso (solo stats y notas de pie); su `texto` resume fielmente
esas stats/notas (Movimiento/Ataque/Defensa/Cuerpo/Mente + hechizos que conoce).
El resto de expansiones (`trowl` FM, `ttp`, `tsqt`, `congelado`, `espejo`,
`luna`, `cripta`, `nc`, etc.) está pendiente de volcar tras su revisión.

## Inventario por expansión

| Expansión | PDF | Páginas | Contenido a revisar | Estado |
|---|---|---:|---|---|
| `trowl` | `05.1.2 - El Retorno del Señor de los Brujos - Cartas.pdf` | 4 | p.1 anversos: Pergaminos (Fuego de la Ira, Valentía, Bola de Fuego, A Través de la Roca), Botas de Conejo, Aguja contra Veneno, Polvo de Desaparición, Brazalete de Curación, Daga Mágica Arrojadiza. p.2: reversos de artefactos. p.3 anversos: Pergamino Cura Corporal, Poción de Restauración, Poción de Batalla, Poción de Destreza, Antídoto contra Venenos. p.4: reversos de equipo/artefactos. | Revisado visualmente; falta contrastar estado en motor y texto literal |
| `trowl` | `05.1.2 - El Retorno del Señor de los Brujos - Cartas - Jefes Finales (FM).pdf` | 2 | Jefes fan-made (FM) | Pendiente; separar de oficiales |
| `ttp` | `03.1.2 - La Profecía de Telor - Cartas - Bruja y Fellmarak.pdf` | 2 | Cartas de Bruja/Fellmarak | Pendiente |
| `tsqt` | `04.1.2 - El Tormento de la Reina de los Espíritus - Cartas.pdf` | 2 | Cartas de la expansión | Pendiente |
| `toh` | — | — | No hay PDF de cartas en la carpeta; las cartas se citan en `docs/fuentes/horda-ogro-*` | Documentado: sin PDF de cartas |
| `congelado` | `07.2.2 - El Horror Congelado - Cartas.pdf` | 8 | Hechizos de héroe, Terror, artefactos, pociones y equipo | Pendiente |
| `congelado` | `07.2.2 - Horror Congelado - Cartas - Extra.pdf` | 2 | Cartas extra | Pendiente |
| `congelado` | `07.2.2. Horror Congelado - Cartas - Jefes Finales (FM).pdf` | 2 | Jefes FM | Pendiente; separar de oficiales |
| `espejo` | `08.1.2 - La Maga del Espejo - Cartas.pdf` | 8 | Cartas de la expansión | Pendiente |
| `espejo` | `08.1.2 - La Maga del Espejo - Cartas (Alquimia).pdf` | 8 | Planchas de Alquimia; comprobar si reimprime cartas de `Cartas.pdf` | Pendiente; marcar reimpresiones/variantes |
| `espejo` | `08.1.2 - La Maga del Espejo - Cartas - Jefes Finales (FM).pdf` | 2 | Jefes FM | Pendiente |
| `luna` | `09.2.2 - Luna del Terror - Cartas.pdf` | 14 | Cartas de la expansión | Pendiente |
| `delthrak` | — | — | La carpeta de la expansión no trae PDF de cartas; las cartas se citan en `docs/fuentes/nuevos-heroes-delthrak.md` | Documentado: sin PDF de cartas |
| `cripta` | `11.1.2 - La Cripta de la Oscuridad Perpetua - Cartas - Druida.pdf` | 2 | Cartas de Druida | Pendiente |
| `cripta` | `11.1.2 - La Cripta de la Oscuridad Perpetua - Cartas - Venim.pdf` | 2 | Cartas de Venim | Pendiente |
| `nc` | `01.1.1 - Nuevos Comienzos - Cartas - Jefes Finales.pdf` | 2 | Jefes FM de la misión online | Pendiente |

## Reglas de indexado acordadas

1. Renderizar cada plancha y leer las cartas visualmente; no fiarse solo de
   `pdftotext` ni de `docs/fuentes/`.
2. Cada carta se anota con: nombre, tipo (hechizo héroe/Terror, tesoro,
   artefacto, poción, pergamino, arma, armadura, equipo, monstruo/jefe,
   mercenario, aliado, alquimia, evento u objeto de misión), expansión, página
   y posición en la plancha, texto literal, restricciones de clase/objeto,
   usos/consumo, y si es oficial, fan-made (`FM`), reimpresión o variante.
3. No duplicar reimpresiones (por ejemplo, comprobar Alquimia) sin conservar
   la variante documentada.
4. Contrastar cada carta con el catálogo del motor: `exacta`, `aproximada` o
   `pendiente`, y enlazar los mapas que la usan.
5. Si el texto es ilegible o ambiguo, dejarlo pendiente/dudoso; no inventar el
   efecto.
