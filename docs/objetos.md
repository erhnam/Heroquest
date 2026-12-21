# Catálogo de objetos — guía de referencia

Este documento es la lista de todos los objetos que el motor reconoce y de
cómo se referencian desde los mapas. Si algo no está aquí, no lo entiende el
parser o se está aproximando con otro id.

## Dónde se configura cada cosa

| Objeto | Código | Cómo se usa en un mapa |
|---|---|---|
| Armas | `src/entity/shared/weapon.rs` | `Weapon, sala, etiqueta, Arma` |
| Armaduras | `src/game/shop.rs` (`armor_item`) | `Armor, sala, etiqueta, id` |
| Pociones | `src/entity/shared/potion.rs` | `Treasure, sala, etiqueta, oro, Poción` |
| Pergaminos | `src/entity/shared/spell.rs` | `Scroll, sala, etiqueta, Hechizo` |
| Artefactos | `src/map/map.rs` + `src/game/board.rs` | `Artifact, sala, etiqueta, id` |
| Armas de tienda | `src/game/shop.rs` | Se compran en la Armería |
| Pociones de tienda | `src/game/shop.rs` | Se compran en la tienda |
| Objetos de misión con texto | `Treasure` con etiqueta y 0 oro | Se muestran en el modal de búsqueda |

## Armas (`Weapon`)

| Nombre exacto | Dados | Notas |
|---|---:|---|
| `Daga` | 1 | Arrojadiza; se pierde al lanzar. |
| `Hacha Enana` | 2 | Arrojadiza. |
| `Espada Corta` | 2 | — |
| `Espada Ancha` | 3 | — |
| `Espada Larga` | 3 | Diagonal. |
| `Hacha Pequeña` | 2 | — |
| `Hacha de Batalla` | 4 | No combina con Escudo. |
| `Estoque` | 2 | Diagonal. |
| `Varita` | 3 | A distancia; solo Bruja. |
| `Bastón` | 1 | Diagonal. |
| `Arco` | 2 | A distancia. |
| `Ballesta` | 3 | A distancia; no adyacente. |
| `Azote de Orcos` | 2 | 4 dados contra orcos. |
| `Báculo Mágico` | 1 | — |
| `Filo del Espíritu` | 3 | 4 dados contra muertos vivientes. |
| `Martillo de Guerra` | 3 | Contundente: escudos y aturdimiento. |

### Armas de expansión y alias

El parser reconoce estos nombres; la mayoría ya tiene perfil propio en
`src/entity/shared/weapon.rs`:

- `Espada larga de la Fortuna` → arma propia: 3 dados, diagonal; 1/misión
  repite 1 Dado de Ataque; no Mago.
- `Daga Mágica Arrojadiza` → arma propia arrojadiza: 1 daño directo sin
  defensa; se pierde.
- `Varita de Celeridad` → alias de `Varita` (3 dados a distancia, Bruja).
- `Hacha de Batalla de Hielo` → arma propia con el perfil del Hacha de Batalla
  (4 dados; no combina con Escudo; no Mago).
- `Lanza de Dragón` → arma propia: 3 dados, 5 contra Dragón, diagonal; no Mago.
- `Filo del Fantasma` / `Hoja Fantasma` → armas propias de 1 dado; 1/misión
  ignoran la defensa del objetivo.
- `Báculo Ancestral` → alias de `Bastón` como arma; su carta de Artefacto es
  el artefacto de La Maga del Espejo que refleja Hechizos del Terror (5 usos).
- `Arco Élfico de la Venganza` → arma propia de la Elfa con 4 flechas que
  matan salvo Escudo Negro en 1 Dado de Combate.
- `Espada Larga de Hueso` → arma propia idéntica a la Espada Larga (3 dados,
  diagonal; sin valor en oro).
- `Varita de Telor` (`ttp_varita`) → 2 dados a distancia, solo Bruja (la
  Varita de Mythic tiene 3 dados).
- `Maza` → alias de `Martillo de Guerra` (3 dados, contundente; no Mago).
- `Lanza de la Reina de Hielo` → arma propia: 2 dados (3 contra Oso de Guerra
  Polar), diagonal; no Mago.
- `Hacha de Mano` → arma arrojadiza de 2 dados que se pierde al lanzarse.

## Armaduras (`Armor`)

| Id | Nombre | Efecto |
|---|---|---|
| `helmet` | Yelmo | +1 defensa; no Mago. |
| `shield` | Escudo | +1 defensa; no Mago; no con Bastón/Hacha de Batalla. |
| `mail` | Cota de Malla | +1 defensa; no Mago. |
| `bracers` | Brazaletes | +1 defensa. |
| `plate` | Coraza | +2 defensa; 1 dado de movimiento. |
| `borin` | Armadura de Borin | +2 defensa sin ralentizar; no Mago. |
| `gauntlets` | Guanteletes | +1 defensa; combina con Yelmo/Escudo. |
| `hierro_frio` | Armadura de Hierro Frío | +2 defensa; 1 dado rojo de movimiento; no Mago. |
| `escudo_pinchos` | Escudo con Pinchos | +1 defensa; puede atacar con 2 dados; no Mago. |

## Pociones

Los efectos propios están en `src/entity/shared/potion.rs` (`PotionEffect`) y
se cargan desde `cartas.txt` con `potion::from_card`.

### Base

| Nombre | Efecto |
|---|---|
| `Poción curativa` | Restaura 1 dado rojo de PC. |
| `Poción de curación` (200) | Restaura 2 PC. |
| `Gran poción curativa` / `Poción de curación mayor` | Restaura todos los PC. |
| `Poción heroica` | Dos ataques en el turno. |
| `Poción de defensa` | +2 dados a la próxima defensa. |
| `Poción de fuerza` | +2 dados al próximo ataque. |
| `Poción de velocidad` (200) | Doble de dados en el próximo movimiento. |
| `Poción de magia` | Recupera 3 hechizos usados. |
| `Poción de sabiduría` / `de la Sabiduría Ancestral` | Recupera todo lo usado (1/misión). |
| `Elixir de pasos de araña` | Ignora fosos, trampas, muebles y monstruos hasta sufrir daño. |
| `Poción de sangre de serpiente` | Cura la parálisis por veneno. |

### Expansiones

| Nombre | Efecto en el motor |
|---|---|
| `Poción de Restablecimiento` / `Poción de Restauración` (500) | Restaura 1 PC y 1 PM. |
| `Poción de Restauración Superior` (800) | Restaura todos los PC y PM. |
| `Poción de Curación de la Maldición del Hombre Lobo` | Cura la licantropía (estado sin modelar). |
| `Poción de Batalla` / `Poción de Combate` | Repite 1 vez una tirada de ataque sin impactos. |
| `Poción de Destreza` | +5 a la próxima tirada de movimiento o salto de foso automático. |
| `Poción de Fuerza Gélida` | Doble daño en el próximo ataque con arma. |
| `Poción Furia de Batalla` / `de Furia de Combate` | Dos ataques mientras haya monstruos en LdV. |
| `Poción de Piel Congelada` | +2 dados de defensa mientras haya monstruos en LdV. |
| `Poción de Resistencia Mágica` | Anula el siguiente hechizo hostil. |
| `Poción de Calidez` | Restaura 2 PC si el último daño fue de frío; si no, 1 PC. |
| `Poción de Velocidad` (500, Espejo) / `Celeridad` | 12 casillas de movimiento y dos ataques en el turno; termina al sufrir daño. |
| `Poción de Visión` / `de la Visión` | Revela trampas y puertas secretas en LdC. |
| `Poción del Recuerdo` | Recupera 1 hechizo usado. |
| `Poción de Rejuvenecimiento` | Restaura 1 dado rojo de PC (máx. 6). |
| `Antídoto contra Venenos` / `Antídoto de Veneno` | Cura la parálisis por veneno. |
| `Grog Ogro` | Tira 1 dado de Combate: calavera = pierde 1 PM. |
| `Poción de Destino Imprevisible` | Roba una carta real del mazo de Alquimia (20 pociones de La Luna del Terror) y aplica su efecto. |

## Pergaminos (`Scroll`)

El campo `hechizo` debe existir en `src/entity/shared/spell.rs`. Los más usados:

`Bola de Fuego`, `Fuego de la Ira`, `Valentía`, `Tempestad`, `Ráfaga`,
`Genio`, `Agua Milagrosa`, `Dormir`, `Piel de Roca`, `Cura Corporal`,
`A Través de la Roca`, `Canción Curativa`, `Manos Curativas`,
`Piel de Piedra`, `Puños de Fuego`, `Patada Voladora`, `Contraataque de Aire`,
`Senda Aérea`, `Golpe Sísmico`.

## Artefactos (`Artifact`)

| Id | Nombre | Efecto |
|---|---|---|
| `retorno` | Anillo del Retorno | Con `Y`, los héroes visibles vuelven al inicio; un uso. |
| `estrella` | Estrella de Occidente | Objeto de misión. |
| `hechizos` | Anillo de Hechizos | Objeto de misión/artefacto. |

Muchos artefactos de expansión se representan con `estrella`, `retorno` o
`hechizos`, o como `Treasure` con etiqueta y 0 oro. Queda documentado en cada
mapa.

## Objetos especiales

| Objeto | Representación |
|---|---|
| Conjunto de herramientas | `ShopEffect::Tools` / `Action::Tools` |
| Bandolera de la Pícara | `ShopEffect::Bandolier` |
| Agua Bendita | `holy_water` del héroe |
| Llaves y objetos de misión | `Treasure` con etiqueta y 0 oro |
| Pociones de misión | `Treasure, sala, etiqueta, oro, Poción` |

## Ejemplos de mapa

```text
# Arma escondida
Weapon, 6, Daga mágica A, Daga
Weapon, 6, Daga mágica B, Daga

# Armadura
Armor, 4, Armero B, borin

# Poción
Treasure, 1, Alacena, 0, Poción curativa

# Pergamino
Scroll, 3, Altar, Bola de Fuego

# Artefacto
Artifact, 5, Anillo del Retorno, retorno
```
