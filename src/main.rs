fn main() {
    if let Err(err) = rolegame::ui::run() {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
}
