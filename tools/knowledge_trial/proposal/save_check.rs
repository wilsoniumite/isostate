//! Run "write" against the original core, then "read" against the proposal.
//! Use the same empty output directory for both commands.
use isostate_core::{
    Rules,
    save::{self, Game, Save},
};
use std::{env, fs, path::PathBuf};

fn main() {
    let mut args = env::args().skip(1);
    let operation = args.next().expect("write or read");
    let dir = PathBuf::from(args.next().expect("folder for the two islands"));
    for (name, seed, landfall) in [("settled", 7, false), ("landfall", 39, true)] {
        let start = dir.join(format!("{name}-14.json"));
        let finish = dir.join(format!("{name}-38.json"));
        match operation.as_str() {
            "write" => {
                let mut g =
                    Game::begin(Rules::Game, seed, 6, 0, 1900, landfall, Default::default())
                        .unwrap();
                for month in 1..=38 {
                    g.month().unwrap();
                    if month == 14 {
                        fs::write(&start, g.save(0).to_text()).unwrap();
                    }
                }
                fs::write(&finish, g.save(0).to_text()).unwrap();
            }
            "read" => {
                let old = Save::from_text(&fs::read_to_string(start).unwrap()).unwrap();
                let mut resumed = save::load(&old, |_| {}).unwrap();
                assert!(!resumed.drifted && resumed.refused.is_empty());
                let again = resumed.game.save(0);
                assert_eq!(again.to_text(), old.to_text());
                for _ in 14..38 {
                    resumed.game.month().unwrap();
                }
                let later = resumed.game.save(0);
                assert_eq!(later.to_text(), fs::read_to_string(finish).unwrap());
                assert!(!save::load(&later, |_| {}).unwrap().drifted);
                println!("{name} {seed} matched at 14 and 38 months and replayed cleanly");
            }
            _ => panic!("write or read"),
        }
    }
}
