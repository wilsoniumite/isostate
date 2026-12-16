//! One ordinary game, including the first mid-year save on either start.
use isostate_core::{params::Rules, save::{self, Game, Save, Switches}};

#[test]
fn both_starts_use_the_same_world_and_replay_next_month() -> Result<(), String> {
    for landfall in [false, true] {
        let mut game = Game::begin(Rules::Game, 7, 6, 123, 1900, landfall, Switches::default())?;
        let p = &game.sim.params;
        let c = &game.sim.content;
        assert_eq!((c.G, c.M), (300, 322));
        assert!(p.tree.causes && p.tasks.rungs && p.tasks.whole && p.hands.feasible_bids);
        assert!(p.agents.trade && p.agents.works && p.engel.preview_meals && p.market_news.enabled);
        assert!(p.ports.enabled && p.firms.by_month);
        assert!(!p.abroad.ideas && !game.begun.experimental);
        assert_eq!(p.immigration.enabled, landfall);
        assert_eq!(c.goods_groups.iter().filter(|g| g.name.starts_with("matter_")).map(|g| g.members.len()).sum::<usize>(), 264);
        for _ in 0..14 {
            game.month()?;
        }
        let written = game.save(124);
        let saved = Save::from_text(&written.to_text())?;
        let mut resumed = save::load(&saved, |_| {})?;
        assert!(!resumed.drifted && resumed.refused.is_empty());
        game.month()?;
        resumed.game.month()?;
        assert_eq!(game.save(125).to_text(), resumed.game.save(125).to_text());
    }
    Ok(())
}
