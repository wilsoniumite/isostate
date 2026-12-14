//! The planet's view as a program of its own: `isostate-planet 7`.
//! Until the game's window takes it in as a screen (one window), it is begun
//! from the command line; see `isostate_planet::USAGE`.

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match isostate_planet::parse(&argv) {
        Ok(args) => std::process::exit(isostate_planet::run(args)),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    }
}
