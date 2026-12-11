use rolegame::map::Map;

#[test]
fn todas_parsean() {
    for n in 1..=10 {
        let p = format!("maps/espejo/mision{n:02}.txt");
        Map::load(&p).unwrap_or_else(|e| panic!("{p}: {e}"));
    }
}
