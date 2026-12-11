use serde::{Deserialize, Serialize};

use crate::entity::shared::Potion;

/// Efecto de un Hechizo de Terror. Textos oficiales en
/// docs/fuentes/sistema-base.md §5. Solo Zargon; un uso por misión.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TerrorEffect {
    /// Tempestad: el héroe pierde su siguiente turno.
    Tempest,
    /// Invocar Muertos Vivientes: 1d6 → 4 esq. / 3 esq+2 zom. / 2 zom+2 mom.
    SummonUndead,
    /// Invocar Orcos: 1d6 → 4 / 5 / 6 orcos.
    SummonOrcs,
    /// Dormir: el héroe no actúa; rompe con 6 por mente.
    Sleep,
    /// Oxidación: destruye un arma metálica o el yelmo.
    Oxidize,
    /// Rayo Mortífero: 2 de daño a todo en la línea hasta pared/puerta.
    Lightning,
    /// Bola en Llamas: 2 de daño; cada 5-6 en 2 rojos reduce 1.
    Fireball,
    /// Nube de Terror: paraliza a los héroes de la sala/pasillo.
    TerrorCloud,
    /// Dominación: Zargon controla al héroe; rompe con 6 por mente.
    Dominate,
    /// Huída Fugaz: el lanzador desaparece a un lugar seguro.
    Escape,
    /// Miedo: el héroe ataca con 1 dado; rompe con 6 por mente.
    Fear,
    /// Tormenta de Fuego: 3 de daño en la habitación (save 2 rojos).
    Firestorm,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerrorSpell {
    pub name: String,
    pub description: String,
    pub effect: TerrorEffect,
}

impl TerrorSpell {
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        effect: TerrorEffect,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            effect,
        }
    }
}

/// Los 12 Hechizos de Terror oficiales.
pub fn catalog() -> Vec<TerrorSpell> {
    vec![
        TerrorSpell::new(
            "Tempestad",
            "El héroe pierde su siguiente turno.",
            TerrorEffect::Tempest,
        ),
        TerrorSpell::new(
            "Invocar Muertos Vivientes",
            "Rodea al lanzador de esqueletos, zombis o momias (1 Dado Rojo).",
            TerrorEffect::SummonUndead,
        ),
        TerrorSpell::new(
            "Invocar Orcos",
            "Rodea al lanzador de orcos (1 Dado Rojo).",
            TerrorEffect::SummonOrcs,
        ),
        TerrorSpell::new(
            "Dormir",
            "El héroe duerme (no actúa); rompe con 6 por mente.",
            TerrorEffect::Sleep,
        ),
        TerrorSpell::new(
            "Oxidación",
            "Un arma metálica o el yelmo se vuelve inútil para siempre.",
            TerrorEffect::Oxidize,
        ),
        TerrorSpell::new(
            "Rayo Mortífero",
            "2 de daño a todo en línea recta hasta pared o puerta.",
            TerrorEffect::Lightning,
        ),
        TerrorSpell::new(
            "Bola en Llamas",
            "2 de daño; cada 5-6 en 2 rojos reduce 1.",
            TerrorEffect::Fireball,
        ),
        TerrorSpell::new(
            "Nube de Terror",
            "Paraliza a los héroes de la sala o pasillo.",
            TerrorEffect::TerrorCloud,
        ),
        TerrorSpell::new(
            "Dominación",
            "Controla al héroe como un monstruo; rompe con 6 por mente.",
            TerrorEffect::Dominate,
        ),
        TerrorSpell::new(
            "Huída Fugaz",
            "El lanzador desaparece a un lugar seguro.",
            TerrorEffect::Escape,
        ),
        TerrorSpell::new(
            "Miedo",
            "El héroe ataca con 1 dado; rompe con 6 por mente.",
            TerrorEffect::Fear,
        ),
        TerrorSpell::new(
            "Tormenta de Fuego",
            "3 de daño en la habitación (save 2 rojos). No en pasillos.",
            TerrorEffect::Firestorm,
        ),
    ]
}

pub fn by_name(name: &str) -> Option<TerrorSpell> {
    let needle = name.trim().to_lowercase();
    catalog()
        .into_iter()
        .find(|spell| spell.name.to_lowercase() == needle)
}

/// Hechizos iniciales del Hechicero del Caos (provisional: 3 de misión).
pub fn chaos_sorcerer_spells() -> Vec<TerrorSpell> {
    ["Bola en Llamas", "Miedo", "Dormir"]
        .into_iter()
        .filter_map(by_name)
        .collect()
}

/// Gárgola jefa con magia (provisional).
pub fn gargoyle_spells() -> Vec<TerrorSpell> {
    ["Bola en Llamas"].into_iter().filter_map(by_name).collect()
}

/// Pociones que puede vender la Tienda del Alquimista.
pub fn alchemist_stock() -> Vec<Potion> {
    vec![
        crate::entity::shared::potion::shop_healing_potion(),
        crate::entity::shared::potion::shop_greater_healing_potion(),
        crate::entity::shared::potion::magic_potion(),
    ]
}
