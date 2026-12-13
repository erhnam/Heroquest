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

### Alias de armas de expansión

El parser también acepta estos nombres y los aproxima:

- `Espada larga de la Fortuna` → `Espada Larga`.
- `Daga Mágica Arrojadiza` → `Daga`.
- `Varita de Celeridad` → `Varita`.
- `Hacha de Batalla de Hielo` → `Hacha de Batalla`.
- `Lanza de Dragón` → `Espada Larga`.
- `Filo del Fantasma` → `Filo del Espíritu`.
- `Báculo Ancestral` → `Bastón`.
- `Arco Élfico de la Venganza` → `Arco`.
- `Espada Larga de Hueso` → `Espada Larga`.
- `Maza` → `Martillo de Guerra`.

## Armaduras (`Armor`)

| Id | Nombre | Efecto |
|---|---|---|
| `helmet` | Yelmo | +1 defensa; no Mago. |
| `shield` | Escudo | +1 defensa; no Mago; no con Bastón/Hacha de Batalla. |
| `mail` | Cota de Malla | +1 defensa; no Mago. |
| `bracers` | Brazaletes | +1 defensa. |
| `plate` | Coraza | +2 defensa; 1 dado de movimiento. |
| `borin` | Armadura de Borin | +2 defensa sin ralentizar; no Mago. |

## Pociones

### Base

| Nombre | Efecto |
|---|---|
| `Poción curativa` | Restaura 1 dado rojo de PC. |
| `Poción de curación` | Restaura 2 PC (aproximación de tienda). |
| `Gran poción curativa` / `Poción de curación mayor` | Restauración completa. |
| `Poción heroica` | Dos ataques en el turno. |
| `Poción de defensa` | +2 dados a la próxima defensa. |
| `Poción de fuerza` | +2 dados al próximo ataque. |
| `Poción de velocidad` | Doble movimiento. |
| `Poción de magia` | Recupera 3 hechizos usados. |
| `Poción de sabiduría` | Recupera todos los hechizos (1/misión). |
| `Elixir de pasos de araña` | Ignora fosos, trampas, muebles y monstruos. |
| `Poción de sangre de serpiente` | Cura la parálisis por veneno. |

### Expansiones

| Nombre | Aproximación en el motor |
|---|---|
| `Poción de Restablecimiento` | Restauración completa. |
| `Poción de Restauración` | Restauración completa. |
| `Elixir de Vida` | Restauración completa. |
| `Poción de Calidez` | Restaura 2 PC. |
| `Poción de Resistencia Mágica` | +2 defensa al siguiente ataque. |
| `Poción de Furia de Batalla` | Dos ataques (solo Bárbaro). |
| `Poción de Fuerza Gélida` | +2 dados al siguiente ataque. |
| `Poción de Rejuvenecimiento` | Restaura 1 dado rojo de PC. |
| `Poción de Piel Congelada` | +2 defensa. |
| `Poción de Curación de la Maldición` | Restauración completa. |
| `Poción de Destreza` | Doble movimiento. |
| `Poción de Visión` | Recupera 3 hechizos. |
| `Poción de sabiduría` | Recupera todos los hechizos. |

> Las pociones con efectos que el motor no modela exactamente se aproximan al
> efecto más cercano. Está indicado en el texto del objeto.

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
