//! Campañas de expansión: constantes, mapas y grupos del navegador.

use rolegame::game::{LTDK_CAMPAIGN, TROWL_CAMPAIGN, TSQT_CAMPAIGN, TTP_CAMPAIGN};
use rolegame::map::Map;

#[test]
fn expansion_campaigns_load_and_are_listed() {
    let campaigns: [(&str, &[&str]); 4] = [
        ("La Torre de Kellar", LTDK_CAMPAIGN),
        ("El Retorno del Señor de los Brujos", TROWL_CAMPAIGN),
        ("La Profecía de Telor", TTP_CAMPAIGN),
        ("El Tormento de la Reina de los Espíritus", TSQT_CAMPAIGN),
    ];
    for (name, paths) in campaigns {
        assert!(!paths.is_empty(), "{name}: campaña vacía");
        for path in paths {
            Map::load(path).unwrap_or_else(|e| panic!("{name}: {path}: {e}"));
        }
    }
    let entries = rolegame::gfx::menu::collect_entries();
    for (name, _) in campaigns {
        assert!(
            entries.iter().any(|e| e.group == name),
            "falta el grupo '{name}' en el navegador"
        );
    }
}
