# Índice de cartas y efectos

Fase 0 del catálogo de cartas. La fuente es cada PDF de cartas de la
expansión revisado visualmente; `docs/fuentes/` es apoyo, no verdad
automática. Estado actual: **inventario de ficheros y páginas**; el cotejo
carta a carta (nombre, tipo, texto literal, restricciones, usos, oficial/FM y
estado en el motor) se irá completando por bloques.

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
