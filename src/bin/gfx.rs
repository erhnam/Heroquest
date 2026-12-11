use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "HeroQuest".to_string(),
        // Arranca maximizado (sin título de barras propio): el tablero y los
        // menús se adaptan al tamaño de la ventana.
        window_width: 1600,
        window_height: 950,
        window_resizable: true,
        // Ventana normal; se agranda al tamaño de la pantalla al arrancar.
        fullscreen: false,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    rolegame::gfx::run().await;
}
