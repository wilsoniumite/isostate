//! The saved game end to end, without a window: a game is played through the
//! simulation thread as the interface plays it (edits over the channel, a
//! month at a time), the thread's own save is loaded as `--load` loads it, and
//! everything the viewer holds of the two is compared.

use super::*;
use isostate_core::edits::{Edit, Purse};

/// One game as the app holds it, with the thread's answers taken in the way
/// `game::pump` takes them in.
struct Table {
    r: Replay,
    live: Live,
    /// each town's prices and wages by the month, for the price and wage maps
    months: Months,
    /// edits the simulation carried out, by kind
    carried: std::collections::BTreeMap<&'static str, usize>,
    refused: usize,
    /// what the thread last said of an edit
    said: String,
    /// what became, at the last year's turn, of the edits that waited for it
    turned: Vec<(bool, String)>,
}

impl Table {
    fn open(o: &Opening) -> Table {
        // (each year's end saved, whatever the clock says between: the tests wait on each year's save)
        let o = &Opening { save_every: Some(std::time::Duration::ZERO), ..o.clone() };
        let (r, mut live) = start(o).expect("the game starts");
        // (`game::pump` takes the months the books kept on its first call)
        let months = live.months_kept.take().expect("the months the books kept, for the maps");
        Table { r, live, months, carried: Default::default(), refused: 0, said: String::new(), turned: Vec::new() }
    }

    fn wait(&self) -> Msg {
        loop {
            match self.live.try_recv() {
                Some(Msg::Unsaved(Some(why))) => panic!("the game could not be saved: {why}"),
                Some(Msg::Unsaved(None)) => {}
                Some(m) => return m,
                None => std::thread::sleep(std::time::Duration::from_millis(1)),
            }
        }
    }

    /// Ask for the next month, as `game::drive` does, and take in what comes
    /// as `game::pump` does. True when the year turned with it.
    fn month(&mut self) -> bool {
        self.live.step();
        loop {
            match self.wait() {
                Msg::Month(m) => {
                    self.months.add(&m);
                    apply_month(&mut self.r, &m);
                    self.live.month_came();
                    if self.live.months < 12 {
                        return false;
                    }
                }
                Msg::Year(end) => {
                    end.apply(&mut self.r);
                    self.live.year_came();
                    self.live.standing = end.standing.clone();
                    self.turned = end.carried.clone();
                    return true;
                }
                Msg::Failed(e) => panic!("the month failed: {e}"),
                _ => panic!("a month was asked for"),
            }
        }
    }

    /// Play on to the year's turn.
    fn step(&mut self) {
        while !self.month() {}
    }

    fn order(&mut self, kind: &'static str, c: Cmd) -> bool {
        self.live.send(c);
        match self.wait() {
            Msg::Done { ok, text, standing } => {
                self.said = text;
                self.live.standing = standing;
                if ok {
                    *self.carried.entry(kind).or_default() += 1;
                } else {
                    self.refused += 1;
                }
                ok
            }
            _ => panic!("an edit was given"),
        }
    }

    /// An edit by hand, as the tray sends it.
    fn edit(&mut self, kind: &'static str, e: Edit) -> bool {
        self.order(kind, Cmd::ByHand(e))
    }

    /// Take the last edit back, and forget what came after it as
    /// `back::taken_back` does; or the thread's refusal.
    fn take_back(&mut self) -> Result<TakenBack, String> {
        self.live.send(Cmd::TakeBack);
        match self.wait() {
            Msg::TakenBack(to) => {
                crate::back::forget(&mut self.r, &to);
                self.months.forget_from(to.t);
                self.live.taken_back(to.filled.clamp(1, self.r.ny) - 1, to.months, to.standing.clone());
                Ok(*to)
            }
            Msg::Done { ok: false, text, standing, .. } => {
                self.live.standing = standing;
                Err(text)
            }
            _ => panic!("a take back was asked for"),
        }
    }

    fn site(&self, cell: usize) -> SiteInfo {
        self.live.send(Cmd::Site(cell));
        match self.wait() {
            Msg::Site(s) => s,
            _ => panic!("a square was asked about"),
        }
    }

    /// What the simulation knows of a thing, asked as the sandbox's inspector asks it.
    fn ask(&self, thing: isostate_core::inspect::Thing) -> Result<isostate_core::inspect::Told, String> {
        self.live.send(Cmd::Ask(thing));
        match self.wait() {
            Msg::Told { thing: about, told } => {
                assert_eq!(about, thing, "the answer is about what was asked");
                told
            }
            _ => panic!("a thing was asked about"),
        }
    }

    /// The rules as they stand, asked as the sandbox's Rules tab asks.
    fn rules(&self) -> RulesNow {
        self.live.send(Cmd::Rules);
        match self.wait() {
            Msg::Rules(now) => *now,
            _ => panic!("the rules were asked for"),
        }
    }

    /// Wait until the keeper has written every save the thread has asked of
    /// it (`Tally`). A save is counted before the answer that called for it
    /// comes, so after an answer the file holds what it answered, and not a
    /// save before it that says the same: a wait on what the file said once
    /// took the harvest's save for the cancel's (20 December 2026).
    fn saved(&self) {
        let written = saves::waited_for(120.0, || self.live.tally.all_written());
        let (asked, done) = self.live.tally.counts();
        assert!(written, "{} ({asked} saves asked for and {done} written)", saves::gave_up(120.0, "every save asked for was to be written"));
    }

    /// The clock stops, and the interface asks the thread to keep the months
    /// since the last save (`Cmd::Keep`). The thread does not answer it: the
    /// save it asks for is seen in the count, and waited for.
    fn keep(&self) {
        let (before, _) = self.live.tally.counts();
        self.live.send(Cmd::Keep);
        let kept = saves::waited_for(120.0, || self.live.tally.counts().0 > before && self.live.tally.all_written());
        let (asked, done) = self.live.tally.counts();
        assert!(kept, "{} ({before} saves asked for before, {asked} now, and {done} written)", saves::gave_up(120.0, "the months were to be kept when the clock stopped"));
    }

    fn year(&self) -> i32 {
        self.r.y0 + self.r.filled as i32 - 1
    }

    /// The towns standing in the newest year.
    fn towns(&self) -> Vec<usize> {
        let k = self.r.filled - 1;
        (0..self.r.n_towns).filter(|&t| self.r.town_active[k * self.r.n_towns + t] != 0).collect()
    }

    /// A scripted hand's edits for the year on the table: a town's people,
    /// the households' money and the harvest multiplied, and now and then a
    /// works built by the first town.
    fn play_year(&mut self) {
        let year = self.year();
        let towns = self.towns();
        let town = towns[year as usize % towns.len()];
        self.edit("people", Edit::People { town, factor: if year % 2 == 0 { 1.05 } else { 0.97 } });
        if year % 3 == 1 {
            self.edit("money", Edit::Money { purse: Purse::Households, town: None, factor: 1.1 });
        }
        if year % 4 == 2 {
            self.edit("harvest", Edit::Harvest { town: Some(town), factor: 0.9 });
        }
        if year % 5 == 3 {
            let (cell, method) = a_square_for_a_works(self);
            self.edit("build_works", Edit::BuildWorks { method, cell });
        }
        // one the simulation refuses: it must not reach the save
        assert!(!self.edit("refused", Edit::People { town: usize::MAX, factor: 1.1 }));
    }
}

fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|x| x.to_bits()).collect()
}

/// Both viewers hold months `ts` for the price and wage maps, with the same
/// prices and wages to the last bit.
fn same_months(a: &Table, b: &Table, ts: impl Iterator<Item = usize>, when: &str) {
    let (x, y) = (&a.months, &b.months);
    assert_eq!((x.nt, x.ng), (y.nt, y.ng), "{when}: towns and goods in a month");
    let (nt, ng) = (x.nt, x.ng);
    for t in ts {
        let (Some(i), Some(j)) = (x.row(t), y.row(t)) else { panic!("{when}: month {t} is not held by both ({} from {}, {} from {})", x.wage.len() / nt.max(1), x.first, y.wage.len() / nt.max(1), y.first) };
        assert_eq!(bits(&x.wage[i * nt..(i + 1) * nt]), bits(&y.wage[j * nt..(j + 1) * nt]), "{when}: the wages of month {t}");
        assert_eq!(bits(&x.price[i * nt * ng..(i + 1) * nt * ng]), bits(&y.price[j * nt * ng..(j + 1) * nt * ng]), "{when}: the prices of month {t}");
    }
}

/// Everything the viewer holds of two games is the same, to the last digit.
fn same(a: &Table, b: &Table, when: &str) {
    let (ra, rb) = (&a.r, &b.r);
    assert_eq!(ra.filled, rb.filled, "{when}: years played");
    // what the ground is painted from: the land's own living things, its deposits and its year
    // (a game opened from a save painted its ground by its classes alone until 21 December 2026)
    let land = |r: &Replay| r.land.as_deref().map(|l| (l.living.is_some(), l.deposits.kinds.len(), l.year.is_some()));
    assert_eq!(land(ra), land(rb), "{when}: what the land is painted from (living things, deposits, the region's year)");
    for (name, x, y) in [
        ("land use", &ra.use_, &rb.use_),
        ("intensity", &ra.inten, &rb.inten),
        ("roads and rails", &ra.trans, &rb.trans),
        ("catchments", &ra.catch, &rb.catch),
        ("first land class", &ra.mix_a, &rb.mix_a),
        ("second land class", &ra.mix_b, &rb.mix_b),
        ("their shares", &ra.mix_s, &rb.mix_s),
        ("towns standing", &ra.town_active, &rb.town_active),
        ("the land's workers", &ra.holds.hands, &rb.holds.hands),
    ] {
        if let Some(at) = (0..x.len().min(y.len())).find(|&i| x[i] != y[i]) {
            panic!("{when}: {name} differs, first in year {} at square {} ({} against {}), {} places in all", at / ra.n, at % ra.n, x[at], y[at], (0..x.len().min(y.len())).filter(|&i| x[i] != y[i]).count());
        }
        assert!(x == y, "{when}: {name} differs");
    }
    // traffic (the core's docs/rules/traffic.md): what each way carried, and the trade between towns
    assert!(ra.traffic.goods == rb.traffic.goods && ra.traffic.mode == rb.traffic.mode, "{when}: what the ways carried differs");
    assert!(ra.traffic.pairs == rb.traffic.pairs, "{when}: the trade between towns differs");
    // series by series first, so that a failure says which, when and by how much
    assert_eq!((&ra.series_names, ra.series_len), (&rb.series_names, rb.series_len), "{when}: which series there are");
    let mut differ = Vec::new();
    for (i, name) in ra.series_names.iter().enumerate() {
        let months = i * ra.series_len..(i + 1) * ra.series_len;
        let (x, y) = (&ra.series[months.clone()], &rb.series[months]);
        let at: Vec<usize> = (0..x.len()).filter(|&t| x[t].to_bits() != y[t].to_bits()).collect();
        if let (Some(&first), Some(&last)) = (at.first(), at.last()) {
            let date = |t: usize| format!("{}-{:02}", ra.y0 + (t / 12) as i32, t % 12 + 1);
            differ.push(format!("{name}: {} months, {} to {}; in {} it is {} against {}", at.len(), date(first), date(last), date(first), x[first], y[first]));
        }
    }
    assert!(differ.is_empty(), "{when}: the island's series: {} of {} differ\n  {}", differ.len(), ra.series_names.len(), differ.join("\n  "));
    assert_eq!(bits(&ra.series), bits(&rb.series), "{when}: the island's series");
    assert_eq!(bits(&ra.town_pop), bits(&rb.town_pop), "{when}: town populations");
    assert_eq!(bits(&ra.town_urban), bits(&rb.town_urban), "{when}: townspeople");
    // the works' capacities year by year, as the viewer reads them (`replay::firm_k`): a game
    // opened from a save holds them as a recorded run lays them out, with no years of nothing
    // after a works has closed, and a game watched as they came
    let capacities = |r: &Replay| (0..r.header.firms.len()).flat_map(|f| (0..r.filled).map(move |k| replay::firm_k(r, f, k).to_bits())).collect::<Vec<u32>>();
    if let Some(at) = capacities(ra).iter().zip(capacities(rb)).position(|(x, y)| *x != y) {
        let (f, k) = (at / ra.filled, at % ra.filled);
        panic!("{when}: the capacity of works {f} ({}) in year {k} is {} against {}", ra.header.firms[f].name, replay::firm_k(ra, f, k), replay::firm_k(rb, f, k));
    }
    // the works. A game opened from a save has them as its record has them (`Board::opened`): with
    // those founded in the months of the year in progress already, which a game watched is sent at
    // the year's end, and those closed in them; and with the town each works answers to now, where a game watched has the
    // town it answered to when it was sent
    let firms = |r: &Replay| r.header.firms.iter().map(|f| format!("{} {} {} {}", f.name, f.method, f.cell, f.born)).collect::<Vec<_>>();
    let (fa, fb) = (firms(ra), firms(rb));
    if let Some(at) = fa.iter().zip(&fb).position(|(x, y)| x != y) {
        panic!("{when}: works {at} is {} against {} ({} works against {}); the next: {:?} against {:?}", fa[at], fb[at], fa.len(), fb.len(), &fa[at + 1..(at + 4).min(fa.len())], &fb[at + 1..(at + 4).min(fb.len())]);
    }
    assert!(fb.len() >= fa.len(), "{when}: the works: {} against {}", fa.len(), fb.len());
    let year_now = a.year() as i32 + 1;
    assert!(rb.header.firms[fa.len()..].iter().all(|f| f.born == year_now), "{when}: works the game watched has not been sent that were not founded this year");
    // (and a works closed in the months of the year in progress is closed there, where a game
    // watched is told so at the year's end)
    for (f, (x, y)) in ra.header.firms.iter().zip(&rb.header.firms).enumerate() {
        assert!(x.died == y.died || (x.died == -1 && y.died == year_now), "{when}: works {f}, {}, closed in {} against {}", x.name, x.died, y.died);
    }
    let towns = |r: &Replay| r.header.towns.iter().map(|t| format!("{} {} {}", t.name, t.node, t.founded)).collect::<Vec<_>>();
    assert_eq!(towns(ra), towns(rb), "{when}: the towns");
    // (the news of the years played: an edit given at the turn is told in a game played through
    // the window with the next month, and in one loaded as it opens)
    let turn = (a.year() + 1) as f32;
    let news = |r: &Replay| r.header.events.iter().filter(|e| e.year < turn).map(|e| format!("{} {} {} {} {}", e.year, e.kind, e.weight, e.title, e.text)).collect::<Vec<_>>();
    let (na, nb) = (news(ra), news(rb));
    if let Some(at) = (0..na.len().max(nb.len())).find(|&i| na.get(i) != nb.get(i)) {
        panic!("{when}: news {at} of {} against {}: {:?} against {:?}", na.len(), nb.len(), na.get(at), nb.get(at));
    }
}

#[test]
fn a_game_left_in_the_middle_of_a_year_is_gone_on_with_there() {
    let dir = saves::test_dir("midyear-test");
    let file = dir.join("game.json");
    let name = file.to_string_lossy().into_owned();

    // four years, with the script's edits at each turn; then into the fifth, to the end of May
    let mut a = Table::open(&Opening { seed: 7, fresh: true, shots: true, save: Some(name.clone()), ..default() });
    a.play_year();
    for _ in 0..3 {
        a.step();
        a.play_year();
    }
    assert_eq!((a.year(), a.live.months, a.live.at_turn()), (1753, 0, true));
    // (the thread saves the year's end on a thread of its own, after it has sent the year)
    a.saved();
    assert_eq!(saved_at(&file), Some((1753, 0)), "the year's save");
    for m in 1..=5 {
        assert!(!a.month());
        assert_eq!((a.live.months, a.live.at_turn()), (m, false));
    }
    assert_eq!(a.year(), 1753, "the year in progress is not a year played");
    // the months came with their own figures: the price of grain is not the same every month of 1754
    let grain = replay::monthly(&a.r, "price_grain", 4 * 12, 12);
    assert!(grain[..5].iter().all(|v| v.is_finite()) && grain[5..].iter().all(|v| v.is_nan()), "{grain:?}");
    assert!(grain[..5].windows(2).any(|w| w[0] != w[1]), "{grain:?}");

    // edits given in June: a works, which waits, and the thread says until when; the harvest cut, at once
    let (cell, method) = a_square_for_a_works(&a);
    assert!(a.edit("build_works", Edit::BuildWorks { method: method.clone(), cell }));
    assert!(a.said.contains("at the year's turn, in January 1755"), "{}", a.said);
    assert!(a.edit("harvest", Edit::Harvest { town: None, factor: 0.9 }));
    assert!(a.edit("build_works", Edit::BuildWorks { method: method.clone(), cell }), "the works is ordered twice");
    assert_eq!(a.live.standing.waiting.len(), 2);
    // the last of them is taken back
    assert!(a.order("cancel", Cmd::Cancel(1)));
    assert!(!a.order("cancel", Cmd::Cancel(1)));
    let stands = a.live.standing.clone();
    assert_eq!(stands.waiting.len(), 1);
    assert!(stands.pegs.contains(&cell), "the works to be has its stake");
    assert!(crate::live::order_words(&stands.waiting[0], &a.r).contains(&format!("{}, {}", cell % a.r.w, cell / a.r.w)), "{}", crate::live::order_words(&stands.waiting[0], &a.r));

    // the save was written with the last edit: the month, what waits, and what was carried out in June.
    // (The harvest's save holds the same two, so this waits on the keeper's count, not the file: on a
    // busy machine a wait on the file met the harvest's, and the game loaded below had two waiting.)
    a.saved();
    let saved = opened(&file);
    let in_june = saved.orders.iter().filter(|o| (o.year, o.month) == (1753, 5)).count();
    assert_eq!((saved.last_year(), saved.month, saved.waiting.len(), in_june), (1753, 5, 1, 1), "the year and month saved, the edits waiting, and those carried out in June");
    // the harvest has been carried out in June, and the works not (the edits before it are the
    // script's, at the turns, and the works that waited for them)
    assert!(matches!(&saved.orders.last().unwrap().order, Order::ByHand { edit: Edit::Harvest { .. } }), "{:?}", saved.orders.last());
    // two more months, and the game is left: the thread saves them on its way out
    assert!(!a.month() && !a.month());

    // gone on with: the same month, the same edits waiting, the same island
    let mut b = Table::open(&Opening { load: Some(name.clone()), shots: true, ..default() });
    // (the first game is still open: its months since the last edit are not in the file yet)
    assert_eq!(b.live.resumed.as_ref().map(|r| (r.year, r.month, r.date(false))), Some((1753, 5, "June 1754".to_string())));
    assert_eq!((b.live.months, b.live.asked), (5, 5));
    // (an edit is taken back only in the window it was made in)
    assert_eq!(b.live.standing, crate::live::Standing { back: None, last: None, ..stands.clone() });
    // the price and wage maps have the months the loaded game played before it was opened, 1753's and
    // 1754's (the books kept them), as the game that was watched has them; December as it ended in both
    assert_eq!(b.months.first, 3 * 12);
    same_months(&a, &b, 3 * 12..4 * 12 + 5, "loaded in June 1754");
    assert!(!b.month() && !b.month());
    same_months(&a, &b, 4 * 12..4 * 12 + 7, "seven months into 1754");
    same(&a, &b, "seven months into 1754");

    // the year's turn: the works is built
    for t in [&mut a, &mut b] {
        t.step();
        assert_eq!(t.year(), 1754);
        assert_eq!(t.turned.len(), 1, "{:?}", t.turned);
        assert!(t.turned[0].0, "{:?}", t.turned);
        assert!(t.live.standing.waiting.is_empty());
    }
    same(&a, &b, "at the turn of 1755");
    // and the maps by the month, across the turn the edits waited for: 1753's and 1754's, December as it ended
    same_months(&a, &b, 3 * 12..5 * 12, "at the turn of 1755");
    drop(b);

    // left with the clock in the middle of a year and nothing ordered since the turn: the months are kept all the same
    assert!(!a.month() && !a.month());
    // (the turn's save is written on a thread of its own, as above: read at once, on a busy
    // machine it was still June's, 20 December 2026; a month saved as played would be March's)
    a.saved();
    assert_eq!(saved_at(&file), Some((1754, 0)), "a month is not saved as it is played");
    // the clock stops: the interface asks for the months to be kept, and they are
    a.keep();
    assert_eq!(saved_at(&file), Some((1754, 2)), "the months are kept when the clock stops");
    // and one more month, saved by the thread on its way out
    assert!(!a.month());
    drop(a);
    let left = saves::read(&file).unwrap();
    assert_eq!((left.year, left.month), (1754, 3));
    assert!(opened(&file).waiting.is_empty());
    let c = Table::open(&Opening { load: Some(name), shots: true, ..default() });
    assert_eq!(c.live.resumed.as_ref().unwrap().date(false), "April 1755");
    // a game that is over has no January after its last year
    assert_eq!(Resumed { year: 1900, month: 0, orders: 0, passed_over: 0, by_hand: 0, start: "half", switches: Default::default(), island: Default::default(), anew: None, same_land: true }.date(true), "1900");
    drop(c);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_edit_by_hand_goes_through_the_thread_and_comes_back_from_the_save() {
    // The sandbox (docs/designs/sandbox.md at v0.6.0, section 6.1): an edit is sent to the
    // game's thread as the tray sends it, is answered with the line it wrote in
    // the island's news, and is kept in the save like any edit. Played under
    // the game's rules.
    let dir = saves::test_dir("by-hand-test");
    let file = dir.join("game.json");
    let name = file.to_string_lossy().into_owned();
    let mut a = Table::open(&Opening { seed: 7, fresh: true, shots: true, save: Some(name.clone()), ..default() });
    a.step();
    a.step();
    for _ in 0..4 {
        assert!(!a.month());
    }
    // April 1753: the rest of the year's crop on the whole island is cut by three tenths
    assert!(a.order("by_hand", Cmd::ByHand(isostate_core::edits::Edit::Harvest { town: None, factor: 0.7 })), "{}", a.said);
    assert!(a.said.starts_with("By hand: the rest of 1753's harvest in the whole region"), "{}", a.said);
    // and the households' money of the first town doubled
    let town = (0..a.r.n_towns).find(|&t| a.r.town_active[(a.r.filled - 1) * a.r.n_towns + t] != 0).unwrap();
    assert!(a.order("by_hand", Cmd::ByHand(isostate_core::edits::Edit::Money { purse: isostate_core::edits::Purse::Households, town: Some(town), factor: 2.0 })));
    assert!(a.said.starts_with(&format!("By hand: households' money in {}", a.r.header.towns[town].name)), "{}", a.said);
    // a factor out of bounds is refused, and nothing is kept of it
    assert!(!a.order("by_hand", Cmd::ByHand(isostate_core::edits::Edit::People { town, factor: 50.0 })));
    // the edits are kept at once, dated in the month they were made
    a.saved();
    assert_eq!(saves::read(&file).ok().map(|s| (s.year, s.month, s.edits)), Some((1752, 4, 2)), "the month saved and the edits in it");
    let saved = opened(&file);
    let edits: Vec<&isostate_core::save::Given> = saved.orders.iter().filter(|g| matches!(g.order, Order::ByHand { .. })).collect();
    assert_eq!(edits.len(), 2);
    assert!(edits.iter().all(|g| (g.year, g.month) == (1752, 4)), "{:?}", edits.iter().map(|g| (g.year, g.month)).collect::<Vec<_>>());
    // a year on, the save holds both and loads with no drift, the same island
    a.step();
    a.step();
    assert_eq!(a.year(), 1754);
    // (the thread writes the year's save after it has sent the year)
    a.saved();
    assert_eq!(saved_at(&file), Some((1754, 0)), "the year's save");
    let saved = opened(&file);
    assert_eq!(saved.orders.iter().filter(|g| matches!(g.order, Order::ByHand { .. })).count(), 2);
    let b = Table::open(&Opening { load: Some(name), shots: true, ..default() });
    let back = b.live.resumed.as_ref().expect("the game is gone on with");
    assert_eq!(back.orders, 2, "{back:?}");
    same(&a, &b, "a year after two edits by hand");
    drop(a);
    drop(b);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_thread_tells_of_a_thing_what_a_game_played_to_the_same_month_tells() {
    // The sandbox's inspector (docs/designs/sandbox.md at v0.6.0, 4.5 and 6.5): a
    // question goes to the game's thread between months and comes back as
    // `inspect::tell` makes it. On island 7, a game
    // played to June 1760 tells of each of its towns what a game played to
    // June 1760 without a thread tells; a works is asked for by its slot in
    // the record's list; and an edit is seen in the next answer. Both games
    // are played under the game's rules as they stand, side by side, so the
    // case leans on no one island's history and sets no rule by name.
    use isostate_core::edits::Edit;
    use isostate_core::inspect::{Thing, Told};
    let mut a = Table::open(&Opening { seed: 7, fresh: true, shots: true, advance: 9, ..default() });
    assert_eq!(a.year(), 1759);
    for _ in 0..5 {
        assert!(!a.month());
    }
    let rules = isostate_core::params::Rules::Game;
    let mut b = isostate_core::save::Game::under_to(rules, 7, 0, isostate_core::save::content_last_year(rules)).unwrap();
    // (a town's card dates its ideas by what is watched at each year's end, as the thread watches it)
    let mut learnt = isostate_core::inspect::Learnt::default();
    for _ in 0..10 {
        b.year().unwrap();
        learnt.year_end(&b.sim);
        b.turn();
    }
    for _ in 0..5 {
        assert!(!b.month().unwrap());
    }
    let k = a.r.filled - 1;
    let towns: Vec<usize> = (0..a.r.n_towns).filter(|&t| a.r.town_active[k * a.r.n_towns + t] != 0).collect();
    assert!(towns.len() > 5, "{} towns", towns.len());
    for &t in &towns {
        let told = a.ask(Thing::Town(t)).expect("a town that stands is told of");
        assert_eq!(told.as_of, "June 1760");
        assert_eq!(Ok(told), isostate_core::inspect::tell_with(&b.sim, Thing::Town(t), Some(&learnt)), "{}", a.r.header.towns[t].name);
    }
    // five works that stand, each asked for by its place in the record's list
    let mut works = 0;
    for f in 0..a.r.header.firms.len() {
        if let Ok(told) = a.ask(Thing::Works(f)) {
            assert_eq!(told.title, a.r.header.firms[f].name);
            works += 1;
            if works == 5 {
                break;
            }
        }
    }
    assert_eq!(works, 5);
    // the most populous town's people halved by hand: the next answer has them at half
    let row = |told: &Told, group: &str, name: &str| told.groups.iter().find(|g| g.name == group).and_then(|g| g.rows.iter().find(|r| r.0 == name)).map(|r| r.1.clone()).unwrap_or_else(|| panic!("no row {name} in {group}"));
    let figure = |s: String| s.replace(',', "").parse::<f64>().unwrap_or_else(|_| panic!("not a figure: {s}"));
    let town = *towns.iter().max_by_key(|&&t| a.r.town_pop[k * a.r.n_towns + t] as u64).unwrap();
    let before = a.ask(Thing::Town(town)).unwrap();
    assert_eq!(row(&a.ask(Thing::Island).unwrap(), "By hand", "edits carried out"), "none yet");
    assert!(a.order("by_hand", Cmd::ByHand(Edit::People { town, factor: 0.5 })), "{}", a.said);
    let after = a.ask(Thing::Town(town)).unwrap();
    let (was, now) = (figure(row(&before, "People", "people in its market area")), figure(row(&after, "People", "people in its market area")));
    assert!((now - 0.5 * was).abs() <= 1.0, "{was} halved is {now}");
    // (the purses are as they were: those who are left inherit)
    for purse in ["the households' money", "the landlords' money", "the merchants' money"] {
        assert_eq!(row(&before, "Money and prices", purse), row(&after, "Money and prices", purse));
    }
    assert_eq!(row(&a.ask(Thing::Island).unwrap(), "By hand", "edits carried out"), "1");
}

#[test]
fn the_thread_tells_the_rules_and_a_rule_set_by_hand_is_in_its_next_answer() {
    // The sandbox's Rules tab (docs/designs/sandbox.md at v0.6.0, 4.6 and 6.6): the
    // rules are asked for over the channel and come back walked
    // (`isostate_core::rulebook`), with an entry for every player choice; after
    // money.growth is set to nothing by hand, the next answer has it at
    // nothing, differing from the game's. On island 7 under
    // the game's rules as they stand: it asks for no history beyond the rule
    // of money's issue being there to set (`money.growth`, whose game value
    // it reads from the game's rules rather than writing down).
    use isostate_core::edits::Edit;
    use isostate_core::rulebook::player_names;
    let mut a = Table::open(&Opening { seed: 7, fresh: true, shots: true, advance: 3, ..default() });
    assert!(!a.month());
    let before = a.rules();
    assert!(before.entries.iter().map(|e| e.name.as_str()).eq(player_names()));
    assert!(!before.unfound.is_empty());
    let growth = |now: &RulesNow| now.entries.iter().find(|e| e.name == "money.growth").cloned().unwrap();
    let game = isostate_core::params::default_params().money.growth;
    assert_eq!(growth(&before).value.as_f64(), Some(game));
    assert!(a.order("by_hand", Cmd::ByHand(Edit::Rule { name: "money.growth".into(), value: serde_json::json!(0) })), "{}", a.said);
    assert!(a.said.starts_with("By hand"), "{}", a.said);
    let after = growth(&a.rules());
    assert_eq!(after.value.as_f64(), Some(0.0));
    assert_eq!(after.game.as_f64(), Some(game));
    assert_ne!(after.value.as_f64(), after.game.as_f64(), "money.growth differs from the game's");
    // (and the walk offers it back: As set, the game's figure, is not refused)
    assert!(after.offers.iter().any(|o| o.word == "As set" && o.refused.is_none()));
    // a month on it still stands
    assert!(!a.month());
    assert_eq!(growth(&a.rules()).value.as_f64(), Some(0.0));
}

#[test]
fn a_works_by_hand_is_offered_with_the_square_waits_with_its_stake_and_is_taken_back() {
    // The sandbox's Works tool (docs/designs/sandbox.md at v0.6.0, 4.4 and 6.7, stage 7b).
    // On island 7 in January 1791, the answer about a farm square of
    // the first town's district near it holds the hand's list
    // (`edits::works_offered`) with a method that may be built there; given
    // five months on, it is answered "Ordered by hand", stands among what
    // waits for the turn and pegs its square; `Cmd::Cancel(0)` takes it away.
    // Given again, it is carried out at the turn, told in the line it wrote in
    // the news, and its square stays pegged until the year's picture has it.
    // Played under the game's rules as they stand, nobody at the
    // first: it asks of the island's history only that the island's first town
    // stands and that some square near it takes a works, and it looks for that
    // square rather than naming one. (It was written to Melbourne on the old
    // island; since the game's rules took the new land, docs/rules/land.md,
    // island 7's towns have other names, and the first town is taken.)
    use isostate_core::edits::Edit;
    let mut a = Table::open(&Opening { seed: 7, fresh: true, shots: true, advance: 40, ..default() });
    assert_eq!(a.year(), 1790);
    let (k, w, n) = (a.r.filled - 1, a.r.w as i64, a.r.n);
    let town = 0;
    let name = a.r.header.towns[town].name.clone();
    let node = a.r.header.towns[town].node as i64;
    // the squares of its district round the town, the nearest first
    let mut near: Vec<usize> = (-5..=5i64)
        .flat_map(|dz| (-5..=5i64).map(move |dx| node + dz * w + dx))
        .filter(|&c| c >= 0 && (c as usize) < n && c != node)
        .map(|c| c as usize)
        .filter(|&c| a.r.catch[k * n + c] as usize == town + 1)
        .collect();
    near.sort_by_key(|&c| ((c as i64 % w - node % w).pow(2) + (c as i64 / w - node / w).pow(2), c));
    let (cell, method, cost) = near
        .iter()
        .find_map(|&c| {
            let hand = a.site(c).hand.ok()?;
            let best = hand.into_iter().filter(|o| o.allowed.is_ok()).filter_map(|o| o.sums.ok().map(|s| (o.name, s.capital_cost, s.expected_return))).max_by(|x, y| x.2.total_cmp(&y.2))?;
            Some((c, best.0, best.1))
        })
        .unwrap_or_else(|| panic!("a square near {name} takes a works"));
    assert!(cost > 0.0);
    // five months on, it is ordered, and waits with its stake
    for _ in 0..5 {
        assert!(!a.month());
    }
    let build = Edit::BuildWorks { method: method.clone(), cell };
    assert!(a.order("by_hand", Cmd::ByHand(build.clone())), "{}", a.said);
    assert!(a.said.starts_with("Ordered by hand: a works ("), "{}", a.said);
    assert!(a.said.contains(&format!("in {name}'s district")) && a.said.ends_with("at the year's turn, in January 1792."), "{}", a.said);
    assert_eq!(a.live.standing.waiting, vec![Order::ByHand { edit: build.clone() }]);
    assert!(a.live.standing.pegs.contains(&cell), "{:?}", a.live.standing.pegs);
    // the Hand tab's row: its words, with no "By hand" before them
    let row = crate::hand_tab::waiting_words(&a.live.standing.waiting[0], &a.r);
    assert!(row.starts_with("a works (") && row.contains(&format!("at {}, {}", cell % a.r.w, cell / a.r.w)), "{row}");
    // taken back: nothing waits, and the stake is gone
    assert!(a.order("cancel", Cmd::Cancel(0)), "{}", a.said);
    assert!(a.live.standing.waiting.is_empty() && !a.live.standing.pegs.contains(&cell), "{:?}", a.live.standing);
    // given again, it is carried out at the turn, in the line it wrote in the news
    assert!(a.order("by_hand", Cmd::ByHand(build)), "{}", a.said);
    a.step();
    assert_eq!(a.year(), 1791);
    let line = a.turned.iter().find(|t| t.1.starts_with("By hand")).unwrap_or_else(|| panic!("{:?}", a.turned));
    assert!(line.0 && line.1.contains("built for"), "{line:?}");
    assert!(a.live.standing.waiting.is_empty() && a.live.standing.pegs.contains(&cell), "{:?}", a.live.standing);
}

#[test]
fn a_towns_ideas_come_with_its_card_opening_it_changes_nothing_and_discover_is_the_idea_tools_edit() {
    // A town's ideas on its card (town_ideas.rs). On island 7 in January
    // 1791, played under the game's rules as they stand, nobody
    // at the first: every town's card, asked three times as the inspector asks
    // it, has its ideas, dated by what the thread has watched, and none of it
    // is an edit (the island's card still says "none yet"). Then the edit the
    // card's Discover it here makes for an idea found nowhere in the first
    // town is the Idea tool's, is carried out at once in the line it writes in
    // the news, and the card has the idea known there, found by hand. It leans
    // on no one island's history beyond some idea of the tree being found
    // nowhere in 1791, and looks for one rather than naming it.
    use isostate_core::inspect::{Stands, Thing};
    let mut a = Table::open(&Opening { seed: 7, fresh: true, shots: true, advance: 40, ..default() });
    assert_eq!(a.year(), 1790);
    let towns: Vec<usize> = (0..a.r.n_towns.min(a.r.header.towns.len())).filter(|&t| a.r.town_active[(a.r.filled - 1) * a.r.n_towns + t] != 0).collect();
    for _ in 0..3 {
        for &t in &towns {
            let told = a.ask(Thing::Town(t)).unwrap();
            let ideas = told.ideas.as_ref().expect("a town's card has its ideas");
            assert_eq!((ideas.town, ideas.from, ideas.to), (t, 1750, 1791));
            // every idea known here is dated, and only one found nowhere may be found here by hand
            for i in ideas.all() {
                assert!(i.stands != Stands::Here || i.year.is_some(), "{}: {}", told.title, i.name);
                assert!(!i.discover || i.stands == Stands::Nowhere, "{}: {}", told.title, i.name);
            }
        }
    }
    let island = a.ask(Thing::Island).unwrap();
    let edits = island.groups.iter().find(|g| g.name == "By hand").and_then(|g| g.rows.iter().find(|r| r.0 == "edits carried out")).map(|r| r.1.clone());
    assert_eq!(edits.as_deref(), Some("none yet"), "opening the cards made no edit");
    // Discover it here, on the first town's first idea found nowhere
    let t = towns[0];
    let ideas = a.ask(Thing::Town(t)).unwrap().ideas.unwrap();
    let idea = ideas.all().find(|i| i.discover).expect("some idea of the tree is found nowhere in 1791").clone();
    let edit = crate::sandbox::discover_edit(idea.name.clone(), t);
    assert_eq!(edit, crate::sandbox::idea_tool_edit(&idea.name, t), "the card's edit is the Idea tool's");
    assert!(a.order("by_hand", Cmd::ByHand(edit)), "{}", a.said);
    assert_eq!(a.said, format!("By hand: {} found in {} in 1791", idea.label, a.r.header.towns[t].name));
    let now = a.ask(Thing::Town(t)).unwrap().ideas.unwrap();
    let found = now.all().find(|i| i.name == idea.name).unwrap();
    assert_eq!((found.stands, found.year, found.discover), (Stands::Here, Some(1791), false));
    assert!(found.how.ends_with("by hand"), "{}", found.how);
    // and the same idea is now known elsewhere, not found nowhere, on every other town's card
    for &o in towns.iter().filter(|&&o| o != t) {
        let there = a.ask(Thing::Town(o)).unwrap().ideas.unwrap();
        assert_ne!(there.all().find(|i| i.name == idea.name).unwrap().stands, Stands::Nowhere);
    }
}

#[test]
fn a_game_that_is_played_holds_the_books_figures_of_its_years() {
    // The books' series (the shares of income, ownership in years of wages)
    // have one figure for a year, known when the year's books close: after
    // January to November have gone to the interface. The year brings it, and
    // a game played through the thread holds it in all twelve months of every
    // year played, as the simulation does; of the year in progress it holds
    // nothing yet. Three years and three months, with no orders given.
    let mut a = Table::open(&Opening { seed: 7, fresh: true, shots: true, ..default() });
    a.step();
    a.step();
    for _ in 0..3 {
        assert!(!a.month());
    }
    assert_eq!((a.year(), a.live.months), (1752, 3));
    // the same island played by the simulation alone
    let mut g = isostate_core::save::Game::new(7, 0);
    for _ in 0..3 {
        g.year().unwrap();
        g.turn();
    }
    for _ in 0..3 {
        g.month().unwrap();
    }
    let st = &g.sim.st;
    // (the reckoning of pay, counted among the books' own, has no figure before 1900: docs/rules/pay.md)
    let own: Vec<&String> = a.r.series_names.iter().filter(|n| isostate_core::accounts::own_series(n) && !n.starts_with("pay_")).collect();
    // the books' eight, and the gauges' read off them (docs/rules/gauges.md), which come the same way,
    // and the reckoning of the people's ages (docs/rules/people.md), and coverage and the rent
    // over the floors, the purse's (docs/rules/gauges.md, "Coverage")
    assert_eq!(own.len(), 8 + isostate_core::gauges::SERIES.len() + isostate_core::ages::N_SERIES + 2);
    for name in own {
        let held = replay::monthly(&a.r, name, 0, 48);
        let there = st.series.get(name);
        for t in 0..36 {
            // (what is inside machinery has no figure while no town can make it: the reckoning
            // finds no way, docs/rules/gauges.md)
            let unmade = name.ends_with("_in_machinery") && there[t].is_nan();
            assert!(held[t].is_finite() || unmade && held[t].is_nan(), "{name} has no figure in month {t}");
            if !unmade {
                assert_eq!(held[t].to_bits(), (there[t] as f32).to_bits(), "{name} in month {t}");
            }
        }
        assert!(held[36..].iter().all(|v| v.is_nan()) && there[36..48].iter().all(|v| v.is_nan()), "{name}: the year in progress has no figure yet");
        // (a gauge can read the same two years running, new work at nothing before anything is found,
        // and so can the years of school, two on an island too poor to buy more)
        assert!(held[..12].windows(2).all(|w| w[0].to_bits() == w[1].to_bits()) && (held[11] != held[12] || name.starts_with("gauge_") || name.starts_with("ages_")), "{name}: a year's figure, the same in its twelve months");
    }
    // which is the island's account of the year, and what a chart by the year shows
    let shares: Vec<f32> = st.acct.years.iter().map(|y| y.share_work as f32).collect();
    assert_eq!(shares.len(), 3);
    for (k, share) in shares.iter().enumerate() {
        assert_eq!(replay::month(&a.r, "acct_share_work", k * 12 + 4).map(f32::to_bits), Some(share.to_bits()));
        assert!((replay::yearly(&a.r, "acct_share_work")[k] - share).abs() < 1e-6);
    }
    // every other series has the months of the year in progress as they came
    let pop = replay::monthly(&a.r, "pop", 36, 12);
    assert!(pop[..3].iter().all(|v| v.is_finite()) && pop[3..].iter().all(|v| v.is_nan()), "{pop:?}");
}

#[test]
fn the_card_says_what_could_not_be_brought_back() {
    let back = Resumed { year: 1779, month: 0, orders: 41, passed_over: 0, by_hand: 41, start: "half", switches: Default::default(), island: Default::default(), anew: None, same_land: true };
    // a save opens as the game it was: nothing to say of it, but that it is an earlier one than the last
    assert_eq!(crate::game::resumed_note(&back), None);
    assert_eq!(crate::game::resumed_note(&Resumed { passed_over: 1, ..back }).unwrap(), "The last save could not be read, so this is an earlier one, from 1779.");
    // the session's card: where it was left and what was done by hand in it, and what Begin again leaves
    let session = |month, by_hand| Resumed { year: 1790, month, orders: by_hand, passed_over: 0, by_hand, start: "half", switches: Default::default(), island: Default::default(), anew: None, same_land: true };
    assert_eq!(crate::game::session_left_words(&session(2, 2), false), "As you left it in March 1791, with two edits by hand.");
    assert_eq!(crate::game::session_left_words(&session(0, 1), false), "As you left it in January 1791, with one edit by hand.");
    assert_eq!(crate::game::session_left_words(&session(0, 0), false), "As you left it in January 1791, with nothing done by hand.");
    assert_eq!(crate::game::session_left_words(&session(5, 23), false), "As you left it in June 1791, with 23 edits by hand.");
    assert_eq!(crate::game::begin_again_hint(7, 1750, true, true), "Begin again starts planet 7 anew in 1750 and keeps this session beside it.");
    assert_eq!(
        crate::game::begin_again_hint(7, 1750, false, true),
        "Begin again starts planet 7 anew in 1750. Nothing was done by hand in this session, so it is not kept beside the new one: the same planet makes it again."
    );
}

/// What Begin again leaves says, where the region on the table cannot be made again, since a new
/// game stands on this version's planet. Every new sentence keeps the glossary's rules for a
/// card: twelve words at most, none of the words kept out.
#[test]
fn begin_again_on_a_region_this_version_makes_otherwise_says_so() {
    // Begin again on a region that cannot be made again
    assert_eq!(crate::game::begin_again_hint(7, 1750, false, false), "Begin again starts planet 7 in 1750, as this version makes it. This session had no edits, so the new one takes its place. Its region cannot be made again.");
    assert_eq!(crate::game::begin_again_hint(7, 1750, true, false), "Begin again starts planet 7 in 1750, as this version makes it. This session is set aside beside it.");
    let texts = [
        crate::game::begin_again_hint(7, 1750, false, false),
        crate::game::begin_again_hint(7, 1750, true, false),
        crate::start_page::FIRST_OPEN.to_string(),
    ];
    for text in texts {
        assert_eq!(crate::words::kept_out_in(&text), Vec::<&str>::new(), "{text}");
        for sentence in crate::words::sentences(&text) {
            assert!(sentence.split_whitespace().count() <= 12, "{sentence}");
        }
    }
}

#[test]
fn a_sandbox_is_kept_in_its_session_and_a_plain_start_goes_on_with_it() {
    // The sessions folder (docs/designs/sandbox.md at v0.6.0, 6.8, 8a). Island 7
    // under the game's rules as they stand; the case holds what is kept and gone on with, not what
    // the island does, so it leans on no one island's history and sets no rule by name.
    use isostate_core::inspect::{Thing, Told};
    let dir = saves::test_dir("session-test");
    let _named = saves::SavesNamed::new(Some(&dir));
    let file = saves::session(7);
    assert_eq!(file, dir.join("sandbox").join("island-7.isosave"));
    let sandbox = |fresh| Opening { seed: 7, fresh, ..default() };
    assert!(sandbox(false).plain() && !sandbox(true).plain());
    assert_eq!((sandbox(false).keeping(), sandbox(true).keeping()), (Keeping::Session, Keeping::Session));
    let edits_carried_out = |t: &Table| {
        let told: Told = t.ask(Thing::Island).expect("the island is told of");
        told.groups.iter().find(|g| g.name == "By hand").and_then(|g| g.rows.iter().find(|r| r.0 == "edits carried out")).map(|r| r.1.clone()).expect("the ledger's row")
    };
    let by_hand = |s: &isostate_core::state_file::Head| s.edits;

    // a new session, kept in its session: its largest town's people halved, a year played, and let go
    let mut a = Table::open(&sandbox(true));
    assert!(a.live.resumed.is_none() && a.live.kept);
    let k = a.r.filled - 1;
    let town = (0..a.r.n_towns).filter(|&t| a.r.town_active[k * a.r.n_towns + t] != 0).max_by_key(|&t| a.r.town_pop[k * a.r.n_towns + t] as u64).unwrap();
    assert!(a.order("by_hand", Cmd::ByHand(Edit::People { town, factor: 0.5 })), "{}", a.said);
    a.step();
    let year = a.year();
    drop(a);
    let saved = saves::read(&file).unwrap();
    assert_eq!((saved.year, saved.month, by_hand(&saved)), (year as i64, 0, 1));
    // and nothing beside the sessions
    assert!(!dir.join("trials").exists() && !dir.join("island-7.isosave").exists());

    // a plain sandbox start goes on with it, the edit in its log
    let mut b = Table::open(&sandbox(false));
    let back = b.live.resumed.clone().expect("the session is gone on with");
    assert_eq!((back.year, back.month, back.by_hand), (year, 0, 1));
    assert!(b.live.kept);
    assert_eq!(edits_carried_out(&b), "1");
    // stopped five months into the year with an edit made that month: kept, and gone on with in that month
    for _ in 0..5 {
        assert!(!b.month());
    }
    assert!(b.order("by_hand", Cmd::ByHand(Edit::Money { purse: Purse::Households, town: None, factor: 2.0 })), "{}", b.said);
    drop(b);
    let c = Table::open(&sandbox(false));
    let back = c.live.resumed.clone().expect("the session is gone on with");
    assert_eq!((back.year, back.month, back.by_hand), (year, 5, 2));
    assert_eq!(edits_carried_out(&c), "2");
    drop(c);

    // a --new sandbox start makes the island anew and is saved at once, so that it is the session a plain
    // start goes on with from now: the session that was there is set aside whole
    let mut d = Table::open(&sandbox(true));
    assert!(d.live.resumed.is_none());
    let aside = saves::read(&saves::previous(&file)).expect("the session before is set aside");
    assert_eq!((aside.year, aside.month, by_hand(&aside)), (year as i64, 5, 2));
    let now = saves::read(&file).unwrap();
    assert!(now.edits == 0 && (now.year, now.month) == (1750, 0), "{} edits, {} {}", now.edits, now.year, now.month);
    // and kept as it is played
    d.month();
    drop(d);
    assert_eq!(saves::read(&file).unwrap().month, 1);
    assert_eq!(saves::read(&saves::previous(&file)).unwrap(), aside, "set aside once");
    // a plain start now goes on with the new session, which nobody did anything in
    let e = Table::open(&sandbox(false));
    assert_eq!(e.live.resumed.as_ref().map(|r| (r.month, r.by_hand)), Some((1, 0)));
    drop(e);

    // a sandbox nobody is at is kept nowhere, unless --keep asks for its session in a folder named for it
    assert_eq!(Opening { unattended: true, ..default() }.keeping(), Keeping::Nowhere);
    assert_eq!(Opening { shots: true, unattended: true, ..default() }.keeping(), Keeping::Nowhere);
    let check = Opening { unattended: true, keep: true, ..default() };
    assert_eq!(check.keeping(), Keeping::Session);
    assert!(check.keep_refused(false).unwrap().starts_with("--keep with nobody at the game"));
    assert_eq!(check.keep_refused(true), None);
    // and a place that was named is the place
    assert_eq!(Opening { save: Some("x.json".into()), ..default() }.keeping(), Keeping::Named("x.json".into()));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_session_is_left_alone_by_pictures_and_scripts_and_a_spoiled_one_is_never_written_over() {
    // ISOSTATE_SAVES is this test's while it holds the folder: the other tests name their files
    let dir = saves::test_dir("autosave-test");
    let _named = saves::SavesNamed::new(Some(&dir));
    let file = saves::session(7);
    let kept_in = file.parent().unwrap().to_path_buf();

    // a game played two years with edits, and let go. (Each year's save is waited for before the
    // next year is played: a keeper still writing when the next year's end comes writes only that
    // one, and the year before it is not kept beside the latest, as on a busy disk, 20 December 2026.)
    let mut a = Table::open(&Opening { seed: 7, ..default() });
    assert!(a.live.resumed.is_none());
    a.play_year();
    a.step();
    a.saved();
    a.step();
    a.saved();
    let orders = saves::read(&file).unwrap().edits;
    assert!(orders >= 1);
    drop(a);

    // a plain start goes on with it
    let b = Table::open(&Opening { seed: 7, ..default() });
    assert_eq!(b.live.resumed, Some(Resumed { year: 1752, month: 0, orders, passed_over: 0, by_hand: orders, start: "half", switches: Default::default(), island: Default::default(), anew: None, same_land: true }));
    assert!(b.live.kept);
    assert_eq!(b.year(), 1752);
    drop(b);

    // screenshots, --new, --advance and --save each get a new game
    assert!(Opening { seed: 7, ..default() }.plain());
    for o in [Opening { shots: true, ..default() }, Opening { fresh: true, ..default() }, Opening { advance: 1, ..default() }, Opening { save: Some("x.json".into()), ..default() }] {
        assert!(!o.plain(), "{o:?}");
    }
    // and a run that only takes pictures leaves the session alone
    let played = std::fs::read(&file).unwrap();
    let files = |dir: &std::path::Path| {
        let mut v: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        v.sort();
        v
    };
    let beside_it = files(&kept_in);
    assert_eq!(beside_it, ["island-7.1.isosave", "island-7.2.isosave", "island-7.isosave", "island-7.isosave.lock"]);
    assert_eq!(Opening { seed: 7, shots: true, ..default() }.keeping(), Keeping::Nowhere);
    let mut t = Table::open(&Opening { seed: 7, shots: true, ..default() });
    assert!(t.live.resumed.is_none() && !t.live.kept);
    t.play_year();
    t.step();
    drop(t);
    assert_eq!(std::fs::read(&file).unwrap(), played);

    // a script goes on with the session where ISOSTATE_SAVES names the folder, and writes nothing there
    let o = Opening { seed: 7, unattended: true, ..default() };
    assert!(o.plain() && o.keeping() == Keeping::Nowhere);
    let mut t = Table::open(&o);
    assert_eq!(t.live.resumed.as_ref().map(|r| r.year), Some(1752));
    assert!(!t.live.kept);
    t.play_year();
    t.step();
    drop(t);
    assert_eq!(std::fs::read(&file).unwrap(), played);
    assert_eq!(files(&kept_in), beside_it);

    // any start somebody is at is kept in the session; told to by name (--keep), so is one nobody is at
    assert_eq!(Opening { advance: 1, ..default() }.keeping(), Keeping::Session);
    assert_eq!(Opening { advance: 1, save: Some("x.json".into()), ..default() }.keeping(), Keeping::Named("x.json".into()));
    assert_eq!(Opening { advance: 1, unattended: true, ..default() }.keeping(), Keeping::Nowhere);
    assert_eq!(Opening { fresh: true, ..default() }.keeping(), Keeping::Session);
    assert_eq!(Opening { advance: 1, unattended: true, shots: true, keep: true, ..default() }.keeping(), Keeping::Session);
    assert_eq!(Opening { keep: true, save: Some("x.json".into()), ..default() }.keeping(), Keeping::Named("x.json".into()));
    // but with nobody at the game, only in a folder that was named for it: never among the player's own
    let check = Opening { unattended: true, keep: true, ..default() };
    assert!(check.keep_refused(false).unwrap().starts_with("--keep with nobody at the game"));
    assert_eq!(check.keep_refused(true), None);
    assert!(Opening { shots: true, keep: true, ..default() }.keep_refused(false).is_some());
    assert_eq!(Opening { advance: 5, keep: true, ..default() }.keep_refused(false), None, "somebody is at it, and asked");
    assert_eq!(Opening { unattended: true, ..default() }.keep_refused(false), None);
    assert_eq!(Opening { unattended: true, keep: true, save: Some("x.json".into()), ..default() }.keep_refused(false), None);

    // a second copy of the game on the island: refused before anything is played, whatever
    // it was asked for, and the first copy's game is as it was. "Before anything is played" is
    // held against the starts just below, which make the island and play its first year: each
    // refusal (the quickest of three tries) takes less than a quarter of the quickest of them,
    // all timed in the same run so that a busy machine slows both alike. (It used to be held to a
    // second, which a busy machine could run out.)
    let mut first = Table::open(&Opening { seed: 7, ..default() });
    let mut refusals = Vec::new();
    for o in [Opening { seed: 7, ..default() }, Opening { seed: 7, fresh: true, ..default() }, Opening { load: Some(file.to_string_lossy().into_owned()), ..default() }] {
        let mut quickest = f32::INFINITY;
        for _ in 0..3 {
            let t0 = std::time::Instant::now();
            let e = start(&o).err().expect("a second copy started");
            quickest = quickest.min(t0.elapsed().as_secs_f32());
            assert!(e.starts_with("another copy of the game is open and is keeping its game in ") && e.contains("island-7.isosave: play on in that window"), "{e}");
        }
        refusals.push(quickest);
    }
    assert_eq!(std::fs::read(&file).unwrap(), played);
    // what is not kept there is not in its way: pictures, a script
    let mut starts = Vec::new();
    for o in [Opening { seed: 7, shots: true, ..default() }, Opening { seed: 7, unattended: true, ..default() }] {
        let t0 = std::time::Instant::now();
        let t = Table::open(&o);
        starts.push(t0.elapsed().as_secs_f32());
        drop(t);
    }
    let slowest = refusals.iter().copied().fold(0.0, f32::max);
    let quickest = starts.iter().copied().fold(f32::INFINITY, f32::min);
    assert!(slowest < quickest / 4.0, "a second copy was refused only after {:.0} ms, and a start that makes the island and plays its first year took {:.0} ms", slowest * 1e3, quickest * 1e3);
    // the first copy plays on and is saved as ever
    first.step();
    // (the thread hands the year over and then writes it)
    first.saved();
    assert_eq!(saves::read(&file).ok().map(|s| s.year), Some(1753), "the first copy's year is saved");
    // the game left (for the menu, or a new game) lets go of the place, and the next goes on with it
    drop(first);
    let next = Table::open(&Opening { seed: 7, ..default() });
    assert_eq!(next.live.resumed.as_ref().map(|r| r.year), Some(1753));
    drop(next);
    // back to the game of 1752, for what follows
    std::fs::write(&file, &played).unwrap();

    // a new game on the island is saved at once, and sets the old one aside
    let mut d = Table::open(&Opening { seed: 7, fresh: true, ..default() });
    assert_eq!(saves::read(&saves::previous(&file)).unwrap().year, 1752);
    d.step();
    drop(d);
    assert_eq!(saves::read(&file).unwrap().year, 1751);
    assert_eq!(saves::read(&saves::previous(&file)).unwrap().year, 1752);
    assert_eq!(saves::read(&saves::previous(&file)).unwrap().edits, orders);

    // a latest save cut short: the one before it is gone on with, and the card is owed a word about it
    let mut e = Table::open(&Opening { seed: 7, ..default() });
    assert_eq!(e.year(), 1751);
    e.step();
    drop(e);
    assert_eq!(saves::read(&file).unwrap().year, 1752);
    let whole = std::fs::read(&file).unwrap();
    std::fs::write(&file, &whole[..whole.len() / 2]).unwrap();
    let f = Table::open(&Opening { seed: 7, ..default() });
    let back = f.live.resumed.clone().unwrap();
    assert_eq!((back.year, back.passed_over), (1751, 1));
    assert_eq!(f.year(), 1751);
    assert!(crate::game::resumed_note(&back).unwrap().contains("could not be read"));
    assert_eq!(f.live.unread, None, "there was a save to go on with");
    drop(f);

    // it is gone on with from there and played two years, with edits; and its latest save is spoiled again
    let mut on = Table::open(&Opening { seed: 7, ..default() });
    for _ in 0..2 {
        on.play_year();
        on.step();
        // (each year's save written before the next is played, as above: the year before the latest is kept)
        on.saved();
    }
    drop(on);
    let first_half = whole[..whole.len() / 2].to_vec();
    assert_eq!(std::fs::read(saves::unread(&file)).unwrap(), first_half);
    let whole = std::fs::read(&file).unwrap();
    std::fs::write(&file, &whole[..whole.len() / 2]).unwrap();
    // New game from the card that offers the year before: the spoiled latest is set aside as unread, and
    // the game that was offered whole as the game before, where the new game's years cannot push it out
    let earlier_one = saves::read(&saves::earlier(&file, 1)).unwrap();
    assert!(saves::holds_orders(&earlier_one) && earlier_one.year == 1752, "{earlier_one:?}");
    let mut g = Table::open(&Opening { seed: 7, fresh: true, ..default() });
    assert_eq!(g.live.unread.as_deref(), Some("island-7.unread.isosave"), "a new game over a file that cannot be read says so");
    for _ in 0..5 {
        g.play_year();
        g.step();
    }
    drop(g);
    assert_eq!(saves::read(&saves::previous(&file)).unwrap(), earlier_one, "the played game is not beside the new one");
    assert_eq!(std::fs::read(saves::unread(&file)).unwrap(), whole[..whole.len() / 2]);

    // nothing left that can be read: a plain start is a new game, and its card is owed a word about the file
    for n in 0..=saves::KEPT {
        std::fs::write(if n == 0 { file.clone() } else { saves::earlier(&file, n) }, "{\"format\": 9}").unwrap();
    }
    let mut h = Table::open(&Opening { seed: 7, ..default() });
    assert!(h.live.resumed.is_none());
    assert_eq!(h.live.unread.as_deref(), Some("island-7.unread.isosave"));
    assert!(crate::game::unread_note("island-7.unread.isosave").starts_with("The saved game that was here could not be read, so this is a new one. That file is not written over: it is set aside as island-7.unread.isosave,"));
    h.play_year();
    h.step();
    drop(h);
    assert_eq!(std::fs::read(saves::unread(&file)).unwrap(), b"{\"format\": 9}");
    assert_eq!(std::fs::read(saves::unread_before(&file, 2)).unwrap(), whole[..whole.len() / 2]);
    // (as many files that could not be read are kept as earlier years: the first half before is let go)
    assert!(!saves::unread_before(&file, 3).exists() && first_half.len() > 0);
    assert_eq!(saves::read(&saves::previous(&file)).unwrap(), earlier_one);
    // and a new game where nothing was, or where a game that can be read is, says nothing of the kind
    let i = Table::open(&Opening { seed: 7, fresh: true, ..default() });
    assert_eq!(i.live.unread, None);
    drop(i);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_month_leaves_what_scenery_is_built_from_as_it_was() {
    // (winter, task D) `rebuild_year` takes the years the run holds for the state of the run
    // that scenery is built from: a year built again from the same years is the camera's
    // alone, and only its houses go on screen again. That holds while a month writes
    // nothing a year's scenery reads, and a year's turn always adds a year
    let mut t = Table::open(&Opening { seed: 7, fresh: true, shots: true, ..default() });
    let of = |r: &Replay| (r.filled, r.header.firms.len(), bits(&r.firm_k), bits(&r.town_pop), r.mix_a.clone(), r.mix_b.clone(), r.mix_s.clone());
    let before = of(&t.r);
    let mut months = 0;
    while !t.month() {
        months += 1;
        assert!(of(&t.r) == before, "month {months} changed the years, the works or the land the scenery is built from");
    }
    assert!(months >= 11, "a year of months went by ({months})");
    assert_eq!(t.r.filled, before.0 + 1, "a year's turn adds a year to the run");
}

#[test]
fn a_new_game_is_on_the_one_land_and_a_save_of_another_is_not_gone_on_with() {
    // The game has one land, a piece of a globe (docs/rules/land.md). A new game has it in an
    // `Arc` of its own, which a year arriving does not copy, and the thread's save says its land.
    let dir = saves::test_dir("new-land-test");
    let file = dir.join("game.json");
    let name = file.to_string_lossy().into_owned();
    let mut a = Table::open(&Opening { seed: 7, fresh: true, shots: true, save: Some(name.clone()), ..default() });
    let land = a.r.land.clone().expect("a new game is on the new land");
    assert_eq!((land.w, land.h, land.fw, land.fh), (a.r.w, a.r.h, a.r.w * land.fine, a.r.h * land.fine));
    assert_eq!(land.height.len(), land.fw * land.fh);
    // (planet 7's piece has 88 lines and 14 lakes; the island maker's island 7 had more than 100 lines)
    assert!(land.lines.len() > 50 && land.lakes.len() >= 2, "{} lines and {} lakes", land.lines.len(), land.lakes.len());
    assert!(land.lines.iter().all(|l| l.pts.len() >= 2 && l.pts.len() == l.width.len() && l.pts.len() == l.level.len() && l.pts.len() == l.flow.len()));
    a.play_year();
    a.step();
    let copy = a.r.clone();
    assert!(std::sync::Arc::ptr_eq(&land, a.r.land.as_ref().unwrap()) && std::sync::Arc::ptr_eq(&land, copy.land.as_ref().unwrap()), "a copy of the run copies a pointer to the land");
    assert!(a.live.kept);
    drop(a);
    let head = saves::read(&file).unwrap();
    assert_eq!(head.land_model, iso::save::params(iso::params::Rules::Game, 7).land.globe.model(), "the save says the land the game is on: {head:?}");

    // gone on with as --load goes on with it, it is on the same land
    let b = Table::open(&Opening { load: Some(name.clone()), save: Some(name), ..default() });
    assert!(b.live.kept);
    let again = b.r.land.clone().expect("a game gone on with from a save on the new land has its land");
    assert_eq!(bits(&again.height), bits(&land.height));
    assert_eq!(b.r.terrain, copy.terrain);
    drop(b);

    // a save of an earlier version, a list of edits played again, is not gone on with: refused in
    // one sentence that names the file and the way round it, the file left as it was
    let earlier = concat!(env!("CARGO_MANIFEST_DIR"), "/../isostate-core/tests/data/settled_main_1760.json");
    let old = dir.join("old.json");
    std::fs::copy(earlier, &old).unwrap();
    let before = std::fs::read(&old).unwrap();
    let old_name = old.to_string_lossy().into_owned();
    let e = start(&Opening { load: Some(old_name.clone()), save: Some(old_name.clone()), ..default() }).err().expect("a save of an earlier version is refused");
    assert!(e.starts_with(&old_name) && e.contains("not a saved game"), "{e}");
    assert!(!e.contains('\n'), "one sentence: {e}");
    assert_eq!(std::fs::read(&old).unwrap(), before, "the refused save is left as it was");
    let _ = std::fs::remove_dir_all(&dir);
}

// Held back on Lexi's branch (2 December 2026, at her word): the hoist is found in 1901 but no works
// takes it up until 1912, so nothing is hauled by machine in the year after its find, which this
// asks for. The hoist's price is the simulation's (data/tasks.toml, priced against island 7 on
// 19 November) and is Stella's to set again; the test comes back with it (docs/backlog/from-lexi.md,
// the nineteenth round). `cargo test -- --ignored` still runs it.
#[test]
#[ignore = "the hoist is found in 1901 but not taken up until 1912: its price is the simulation's to set again"]
fn the_work_charts_hold_what_the_core_kept() {
    // The Markets panel's Work half (work_charts.rs) holds what the core kept, year by
    // year: island 7, a game to 2050 begun as a sandbox is (`Game::under_to`
    // under the game's rules), its years taken in by a `Board` as a game gone on with from
    // a save takes them in, to the end of the year after the hoist is found. In every
    // year, each of the viewer's own rows and each series the charts read holds the core's
    // figure from the game's own state, to the bit in every month, and the charts' year
    // figures (an f32 mean of the months) to a millionth; hauling by machine is above
    // nothing in the last year. Played under the game's rules with the books, the gauges,
    // the owners and the machines for tasks (and their land) on, which it says by name; and
    // on the old island, which the case was written to: since the game's rules took the new
    // land (docs/rules/land.md) island 7 is another island, on which nothing is
    // hauled by machine in the year after the hoist's find (1909).
    use crate::work_charts::{charts, MACHINE_ROWS, OWNED_ROWS};
    let t0 = std::time::Instant::now();
    let mut game = Game::on_test_land(iso::params::Rules::Game, 7, 0, 2050, false, Default::default(), &Default::default()).unwrap();
    let p = &game.sim.params;
    assert!(p.accounts.enabled && p.gauges.enabled, "the case is played with the books and gauges on");
    let hoist = game.sim.content.tasks.uses.iter().position(|u| u.name == "hoist").expect("the hoist is a machine for a task");
    let mut board = Board::new(&game.sim);
    let ratio = |a: f64, b: f64| if b.abs() > 1e-12 { a / b } else { f64::NAN };
    let mut until = None;
    let mut last_haul;
    loop {
        game.year().unwrap();
        board.year(&game.sim);
        game.turn();
        let (st, y0) = (&game.sim.st, game.sim.content.start_year);
        let y = game.last_year();
        let k = (y - y0) as usize;
        let r = &board.r;
        // every month of the year holds the core's figure, as an f32, to the bit
        let row = |name: &str, want: f64| {
            let i = r.series_names.iter().position(|s| s == name).unwrap_or_else(|| panic!("{y}: no row {name}"));
            for t in k * 12..(k + 1) * 12 {
                let x = r.series[i * r.series_len + t];
                assert_eq!(x.to_bits(), (want as f32).to_bits(), "{y}: {name} in month {t}: {x} against the core's {want}");
            }
        };
        let t = st.tasks.years.iter().find(|x| x.year == y).expect("the year's machines");
        let by_machine = |j: usize| ratio(t.held[j] + t.land_held.iter().map(|s| s[j]).sum::<f64>(), t.work[j] + t.land_work.iter().map(|s| s[j]).sum::<f64>());
        for (j, name) in MACHINE_ROWS.iter().enumerate() {
            row(name, by_machine(j));
        }
        last_haul = by_machine(0);
        let o = st.owners.years.iter().find(|x| x.year == y).expect("the year's owners");
        for (i, name) in OWNED_ROWS.iter().enumerate() {
            row(name, ratio(o.book[i], o.book.iter().sum()));
        }
        let a = st.acct.years.iter().find(|x| x.year == y).expect("the year's books");
        let g = st.gauges.years.iter().find(|x| x.year == y).expect("the year's gauges");
        let read = [
            ("acct_share_work", a.share_work),
            ("gauge_work_net", g.work_net),
            ("gauge_spend_work", g.spend_work),
            ("acct_share_works", a.share_works),
            ("acct_share_land", a.share_land),
            ("acct_share_merchants", a.share_merchants),
            ("gauge_fork_made", g.fork_made),
            ("gauge_fork_raw", g.fork_raw),
            ("gauge_fork_all", g.fork_all),
        ];
        for (name, v) in read {
            row(name, v);
        }
        // the chained and the linked wage are monthly series: each month as the core holds it
        for name in ["real_wage_chained", "real_wage_linked"] {
            let s = st.series.index[name];
            let i = r.series_names.iter().position(|n| n == name).unwrap();
            for t in k * 12..(k + 1) * 12 {
                assert_eq!(r.series[i * r.series_len + t].to_bits(), (st.series.data[s][t] as f32).to_bits(), "{y}: {name} in month {t}");
            }
        }
        // and the charts' figures for the year are the core's: what a wage buys is the linked
        // wage since 20 November 2026 (docs/rules/gauges.md)
        let plans = charts(r, k);
        let s = st.series.index["real_wage_linked"];
        let wage = iso::observer::annual(&st.series.data[s], y0, y) / iso::observer::annual(&st.series.data[s], y0, y0);
        let near = |x: f32, want: f64, tol: f64, what: &str| assert!((x.is_nan() && want.is_nan()) || (x as f64 - want).abs() <= tol * want.abs().max(1.0), "{y}: {what}: the chart has {x}, the core {want}");
        near(plans[0].lines[0].vals[k], wage, 1e-5, "what a wage buys");
        for (p, names) in [(1, [0, 1, 2]), (3, [3, 4, 5]), (5, [6, 7, 8])] {
            for (l, &j) in names.iter().enumerate() {
                near(plans[p].lines[l].vals[k], read[j].1, 1e-6, read[j].0);
            }
        }
        for j in 0..4 {
            near(plans[2].lines[j].vals[k], by_machine(j), 1e-6, MACHINE_ROWS[j]);
        }
        if until.is_none() && st.tasks.found[hoist] >= 0 {
            until = Some(st.tasks.found[hoist] + 1);
            eprintln!("the hoist was found in {}", st.tasks.found[hoist]);
        }
        if until == Some(y) || game.over() {
            break;
        }
    }
    assert!(until.is_some(), "the hoist was never found");
    assert!(last_haul > 0.0, "hauling by machine in {}: {last_haul}", game.last_year());
    eprintln!("the work charts held the core's figures to the end of {}, hauling by machine {:.4} then; {:.1} s", game.last_year(), last_haul, t0.elapsed().as_secs_f32());
}

#[test]
fn made_here_draws_every_good_that_is_made_and_the_ground_is_held_year_by_year() {
    // The map views of where a good is made and of what the ground holds read
    // what the game's thread hands over each year (`holds_year`). Island 7 is
    // played eighty years under the game's rules, which keep the books and the
    // mines; it leans on no history, only on the books and the workings being kept.
    use crate::overlay::{self, M};
    let mut game = isostate_core::save::Game::small(7, 0);
    let p = &game.sim.params;
    assert!(p.accounts.enabled, "the case is played with the books on");
    let mut board = Board::new(&game.sim);
    for _ in 0..80 {
        game.year().unwrap();
        board.year(&game.sim);
        game.turn();
    }
    let (r, st, ng) = (&board.r, &game.sim.st, game.sim.content.G);
    let k = (game.last_year() - game.sim.content.start_year) as usize;
    // what each town made is the books' own, to the bit, in every year played
    let h = &st.acct.hist;
    let kg = isostate_core::accounts::KG;
    let slots = h.slots(ng);
    assert_eq!((h.n, r.holds.made_towns), (k + 1, slots));
    for j in [0, k / 2, k] {
        let year = h.goods_of(j).expect("a year put away");
        for t in 0..slots {
            for g in 0..ng {
                let want = year[(t * ng + g) * kg];
                assert_eq!(r.holds.made(j, t, g, ng).map(f32::to_bits), Some(want.to_bits()), "year {j}, town {t}, good {g}");
            }
        }
    }
    // every good made that year draws a map, and only those say nobody made any
    let mut drawn = 0;
    for g in 0..ng {
        let made: f32 = (0..slots).filter_map(|t| r.holds.made(k, t, g, ng)).sum();
        let w = overlay::wash(r, k, M::MADE, g, None, overlay::Scaling { range: crate::ranges::Range::Year, ends: overlay::year_ends(r, k, M::MADE, g), log: true });
        let lit = (0..r.n).filter(|&c| w.cells[c * 4..c * 4 + 3] != [0xd9, 0xd3, 0xc4] && w.cells[c * 4 + 3] != 0).count();
        if made > 0.0 {
            assert!(w.legend.range.is_some() && lit > 0, "{} was made ({made}) and drew no map: {}", r.header.goods[g].name, w.legend.note);
            drawn += 1;
        } else {
            assert!(w.legend.note.starts_with("Nobody made any"), "{}: {}", r.header.goods[g].name, w.legend.note);
        }
    }
    assert!(drawn >= 10, "only {drawn} goods were made");
    // the timber standing and what is left of the deposits, year by year
    assert_eq!(r.holds.cover.len(), r.ny * r.n);
    assert_eq!(&r.holds.cover[k * r.n..(k + 1) * r.n], &isostate_core::record::field_bytes(&st.cover)[..]);
    assert!(r.holds.left.get(k).is_some_and(|l| !l.is_empty()), "no deposit was worked in eighty years");
    let coal = overlay::ground_map(r, k, 0).unwrap();
    assert!(coal.share_left.is_some_and(|s| s > 0.0 && s < 1.0), "{:?}", coal.share_left);
    eprintln!("{drawn} goods made in {} drew their maps; {:.1}% of the coal is left", game.last_year(), coal.share_left.unwrap() * 100.0);
}

#[test]
fn a_games_traffic_and_trade_between_towns_are_its_recordings() {
    // The traffic record (the core's docs/rules/traffic.md): what a game's thread
    // hands over each year (`LiveYear::traffic` and `pairs`) is what the same game's
    // `run.bin` holds, the one as the bytes of the record and the other summed by the
    // viewer from the books' tables (`traffic::pairs_of_books`). Island 7 under the
    // game's rules, which keep the traffic and the books, ten years; it leans on no
    // history, only on both being kept.
    let mut game = isostate_core::save::Game::small(7, 0);
    let p = &game.sim.params;
    assert!(p.traffic.enabled && p.accounts.enabled, "the case is played with the traffic and the books kept");
    let mut board = Board::new(&game.sim);
    for _ in 0..10 {
        game.year().unwrap();
        board.year(&game.sim);
        game.turn();
    }
    let s = &game.sim;
    let bytes = isostate_core::record::pack(&s.st, &s.content, &s.params, &s.events, &s.rec, "test", false);
    let rec = replay::parse("test.bin", &bytes).expect("the game's record reads");
    let (a, b) = (&board.r.traffic, &rec.traffic);
    let k = (game.last_year() - s.content.start_year) as usize;
    let (n, ny) = (board.r.n, board.r.ny);
    assert_eq!((a.goods.len(), b.goods.len(), a.mode.len()), (ny * n * 4, ny * n * 4, ny * n));
    assert!(a.goods[..(k + 1) * n * 4] == b.goods[..(k + 1) * n * 4] && a.mode[..(k + 1) * n] == b.mode[..(k + 1) * n], "the ways' traffic differs");
    let busy = (0..n * 4).filter(|&l| a.goods[k * n * 4 + l] > 0).count();
    assert!(busy > 1000, "only {busy} links carried anything in the tenth year");
    for j in 0..=k {
        assert!(!a.pairs[j].is_empty(), "year {j}: no trade between towns");
        // (the weight to a part in a hundred thousand: a recording's goods' weights are its
        // header's, written to five places, and the game's are the content's own)
        assert_eq!(a.pairs[j].len(), b.pairs[j].len(), "year {j}: pairs of towns that traded");
        for (x, y) in a.pairs[j].iter().zip(&b.pairs[j]) {
            assert_eq!((x.from, x.to, x.value.to_bits(), x.lead), (y.from, y.to, y.value.to_bits(), y.lead), "year {j}: the trade between towns differs");
            assert!((x.weight - y.weight).abs() <= 1e-5 * x.weight.abs().max(1.0), "year {j}: {x:?} against {y:?}");
        }
    }
    // a town's card names five partners, the largest first
    let nt = board.r.n_towns;
    let t = (0..nt).max_by(|&x, &y| board.r.town_urban[k * nt + x].total_cmp(&board.r.town_urban[k * nt + y])).unwrap();
    let ps = crate::traffic::partners(&board.r, k, t, crate::traffic::PARTNERS);
    assert_eq!(ps.len(), crate::traffic::PARTNERS);
    assert!(ps.windows(2).all(|w| w[0].worth() >= w[1].worth()));
    // (the town's page draws each as a row of bars, with the goods worth most each way: town_page.rs)
    assert!(ps.iter().all(|p| [p.sold, p.bought].iter().flatten().any(|q| q.value > 0.0 && q.lead[0] != isostate_core::traffic::NO_GOOD)), "a partner with nothing named: {:?}", ps.iter().map(|p| p.town).collect::<Vec<_>>());
}

#[test]
fn a_goods_arcs_add_up_to_each_towns_sent_and_received_in_the_books() {
    // The Trade measure's arcs (arcs.rs) are the books' flows between towns: for each good and
    // year, a town's arcs out sum to what its books say it sent, its arcs in to what it received;
    // a game watched and its recording hold the same flows. Island 7 under the game's rules,
    // played to 1770.
    let mut game = isostate_core::save::Game::small(7, 0);
    let mut board = Board::new(&game.sim);
    while game.last_year() < 1770 {
        game.year().unwrap();
        board.year(&game.sim);
        game.turn();
    }
    let s = &game.sim;
    let bytes = isostate_core::record::pack(&s.st, &s.content, &s.params, &s.events, &s.rec, "test", false);
    let rec = replay::parse("test.bin", &bytes).expect("the game's record reads");
    let r = &board.r;
    let (k, ng) = ((game.last_year() - s.content.start_year) as usize, r.header.goods.len());
    let mut checked = 0;
    for j in k.saturating_sub(5)..=k {
        assert_eq!(r.holds.flows[j], rec.holds.flows[j], "year {j}: the flows the game handed over and those recorded");
        for g in 0..ng {
            let sums = crate::arcs::sums(r, j, g);
            for (t, &(out, got)) in sums.iter().enumerate() {
                let Some((sent, received)) = r.holds.sent(j, t, g, ng) else { continue };
                let close = |a: f64, b: f32| (a - b as f64).abs() <= 1e-3 * (b as f64).abs().max(1.0);
                assert!(close(out, sent) && close(got, received), "year {j}, {}, town {t}: arcs {out} out and {got} in, the books {sent} and {received}", r.header.goods[g].name);
                checked += (sent > 0.0) as usize;
            }
        }
    }
    assert!(checked > 100, "only {checked} towns' goods were sent anywhere");
}

#[test]
fn a_games_routes_are_its_recordings_and_lay_its_trade_on_its_traffic() {
    // The routes of a good (routes.rs): the steps of the towns' trees a game's thread hands
    // over each year (`LiveYear::routes`) are what its recording keeps; on every link that
    // carried trade alone, the books' trade laid on them is the traffic record to the byte's
    // step; and a good's year laid on them reaches its towns. Island 7 under the game's rules,
    // played to 1770.
    let mut game = isostate_core::save::Game::small(7, 0);
    let mut board = Board::new(&game.sim);
    while game.last_year() < 1770 {
        game.year().unwrap();
        board.year(&game.sim);
        game.turn();
    }
    let s = &game.sim;
    let bytes = isostate_core::record::pack(&s.st, &s.content, &s.params, &s.events, &s.rec, "test", false);
    let rec = replay::parse("test.bin", &bytes).expect("the game's record reads");
    let r = &board.r;
    let k = (game.last_year() - s.content.start_year) as usize;
    assert!(r.traffic.routes.kept() && rec.traffic.routes.kept());
    for j in 0..=k {
        let (a, b) = (r.traffic.routes.bytes(j).unwrap(), rec.traffic.routes.bytes(j).unwrap());
        assert!(a.1 == b.1, "year {j}: the routes the game handed over and those recorded");
    }
    for j in [k / 2, k] {
        let c = crate::routes::check(&rec, j).expect("the year's routes and traffic are kept");
        assert!(c.lost == 0.0 && c.laid > 0.0, "year {j}: {c:?}");
        assert!(c.alone > 50 && c.agree == c.alone, "year {j}: {c:?}");
    }
    // a crop's year: from its fields to the markets, and on between towns
    let most = (0..r.header.goods.len()).map(|g| crate::routes::carried(r, k, g).expect("routes").0.len()).max().unwrap_or(0);
    assert!(most > 100, "no good went over more than {most} links");
}

#[test]
fn the_settlers_arcs_from_the_sea_add_up_to_the_settlers_counted_and_who_moved_is_recorded() {
    // Migration (arcs.rs `moves`): in a landfall game's first ten years, the settlers' arcs
    // from the sea to the harbour add up, year by year, to the settlers the game counted
    // (`ImmigrationState::years`); and who moved from town to town, as the thread hands it
    // over each year, is what the recording keeps. Island 7 at landfall, on the tests' land.
    let mut game = Game::on_test_land(iso::params::Rules::Game, 7, 0, 1900, true, Default::default(), &Default::default()).unwrap();
    assert!(game.sim.params.immigration.enabled, "settlers come by sea at landfall");
    let mut board = Board::new(&game.sim);
    for _ in 0..10 {
        game.year().unwrap();
        board.year(&game.sim);
        game.turn();
    }
    let s = &game.sim;
    let bytes = iso::record::pack(&s.st, &s.content, &s.params, &s.events, &s.rec, "test", false);
    let rec = replay::parse("test.bin", &bytes).expect("the game's record reads");
    let y0 = s.content.start_year;
    let (mut arcs, mut counted) = (0.0f64, 0.0f64);
    for k in 0..10 {
        assert_eq!(board.r.holds.moves[k], rec.holds.moves[k], "year {k}: who moved, as handed over and as recorded");
        let by_sea: f64 = crate::arcs::moves(&rec, k).iter().filter(|m| m.0.is_none()).map(|m| m.2 as f64).sum();
        let came: f64 = s.st.immigration.years.iter().filter(|y| y.0 == y0 + k as i64).map(|y| y.1).sum();
        assert!((by_sea - came).abs() <= 1e-4 * came.max(1.0), "{}: the arcs from the sea carry {by_sea}, the game counted {came}", y0 + k as i64);
        (arcs, counted) = (arcs + by_sea, counted + came);
    }
    assert!(counted > 100.0, "only {counted} settlers came in ten years");
    // every settler came to a harbour: a town on the coast, from where its arc begins at sea
    let ports: std::collections::BTreeSet<usize> = (0..10).flat_map(|k| crate::arcs::moves(&rec, k)).filter(|m| m.0.is_none()).map(|m| m.1).collect();
    let cen: Vec<(f32, f32)> = (0..rec.n).map(|c| ((c % rec.w) as f32 + 0.5, (c / rec.w) as f32 + 0.5)).collect();
    for t in ports {
        assert!(s.st.world.coast[s.st.town_node[t]], "settlers to {t}, not on the coast");
        // (the arc begins on the water off the port)
        let p = crate::arcs::offshore(&rec, &cen, t).expect("the sea off a port");
        let c = (p.y.clamp(0.0, rec.h as f32 - 1.0) as usize) * rec.w + p.x.clamp(0.0, rec.w as f32 - 1.0) as usize;
        assert!(!crate::overlay::land(&rec, c), "the arc to {t} begins on land at {p}");
    }
    eprintln!("{arcs:.0} settlers by sea in ten years, {counted:.0} counted");
}

#[test]
fn the_roads_drawn_are_those_the_carts_wore_and_close_few_squares() {
    // The roads the carts wore (`network::drawn_links`), measured on a recorded run:
    // island 7 under the game's rules, which keep the traffic, played forty years and
    // read back from its `run.bin`. It leans on no history but the traffic being kept:
    // a road once drawn stays drawn while its squares are made roads, until twenty years
    // go by in which it never carries what wears it; the drawn roads close fewer squares
    // than every road between road squares does, and carry most of the year's carting;
    // and with the rule off the picture is the one before. (The simulation's own log
    // keeps a made road drawn while it stays made, since 10 December 2026, so it is not
    // the carts' rule alone and is not set beside it.)
    let mut game = isostate_core::save::Game::small(7, 0);
    assert!(game.sim.params.traffic.enabled, "the case is played with the traffic kept");
    for _ in 0..40 {
        game.year().unwrap();
        game.turn();
    }
    let s = &game.sim;
    let bytes = isostate_core::record::pack(&s.st, &s.content, &s.params, &s.events, &s.rec, "test", false);
    let r = replay::parse("test.bin", &bytes).expect("the game's record reads");
    // (the viewer's own rule, as for a record that keeps no ways' log: the record does, and is
    // drawn by it, so the rule is set beside it at the end)
    crate::network::WEAR_IN_TEST.with(|a| a.set(true));
    let worn = crate::network::Worn::default();
    let last = (game.last_year() - s.content.start_year) as usize;
    let mut before: Vec<(usize, usize, u8)> = Vec::new();
    // which links have the load of a road and of a path, held from year to year
    let mut held: std::collections::HashMap<(usize, usize), (bool, bool)> = Default::default();
    for k in 0..=last {
        let drawn = crate::network::worn_links(&r, &worn, k);
        let made = |c: usize| r.trans[k * r.n + c] & 3 >= 2;
        for l in &before {
            if made(l.0) && made(l.1) && !drawn.iter().any(|d| (d.0, d.1) == (l.0, l.1)) {
                // gone back to grass: twenty quiet years
                let (o, s) = isostate_core::traffic::link(r.w, l.0, l.1).unwrap();
                let quiet = k + 1 >= crate::network::WORN_WINDOW as usize
                    && (k + 1 - crate::network::WORN_WINDOW as usize..=k).all(|y| r.traffic.mode(r.n, y, o, s) != isostate_core::traffic::CART || r.traffic.weight(r.n, y, o, s) < crate::network::WORN_WEIGHT);
                assert!(quiet, "year {k}: the road {l:?} drawn before is gone, though the carts wore it in the last twenty years");
            }
        }
        // and of those, a road where enough goes along it by cart, a path where less, and nothing
        // where least (a street between two squares of town ground, and a state's road, always a road)
        let kinds: std::collections::HashMap<(usize, usize), u8> = crate::network::drawn_links(&r, &worn, k).into_iter().map(|(a, b, lv)| ((a, b), lv)).collect();
        for &(a, b, lv) in &drawn {
            let carries = crate::network::carted(&r, k, a, b);
            let town = crate::network::town_ground(&r, k, a) && crate::network::town_ground(&r, k, b);
            let state = r.trans[k * r.n + a] & r.trans[k * r.n + b] & (64 | 128) != 0;
            use crate::network::{PATH, PATH_CARRIES, PATH_KEEPS, ROAD_CARRIES, ROAD_KEEPS};
            // (between a kind's two bounds it is what it was the year before)
            let was = held.get(&(a, b)).copied().unwrap_or((false, false));
            let road = carries >= ROAD_CARRIES || (was.0 && carries >= ROAD_KEEPS);
            let path = carries >= PATH_CARRIES || (was.1 && carries >= PATH_KEEPS);
            let want = if town || state || road { Some(lv) } else if path { Some(PATH) } else { None };
            assert_eq!(kinds.get(&(a, b)).copied(), want, "year {k}: the link {a} to {b} carries {carries}, and was {was:?}");
        }
        assert!(kinds.len() <= drawn.len());
        for c in 0..r.n {
            for m in isostate_core::traffic::SLOTS.iter().enumerate().filter_map(|(s, _)| isostate_core::traffic::other_end(r.w, r.h, c, s)) {
                let carries = crate::network::carted(&r, k, c, m);
                let was = held.get(&(c, m)).copied().unwrap_or((false, false));
                let now = (carries >= crate::network::ROAD_CARRIES || (was.0 && carries >= crate::network::ROAD_KEEPS), carries >= crate::network::PATH_CARRIES || (was.1 && carries >= crate::network::PATH_KEEPS));
                if now == (false, false) { held.remove(&(c, m)); } else { held.insert((c, m), now); }
            }
        }
        before = drawn;
    }
    let m = crate::network::measure(&r, &worn, last);
    eprintln!("{m:?}");
    // (the tests' land is a quarter of a region: 375 drawn in 1789 where the island drew over 500)
    assert!(m.drawn > 300 && m.closed * 2 <= m.today_closed, "{m:?}");
    let all = m.carted_drawn + m.carted_road_not_drawn + m.carted_track;
    assert!(m.carted_drawn >= 0.7 * all && m.carted_road_not_drawn <= 0.1 * all, "{m:?}");
    crate::network::ALL_IN_TEST.with(|a| a.set(true));
    let off = crate::network::drawn_links(&r, &worn, last);
    crate::network::ALL_IN_TEST.with(|a| a.set(false));
    assert_eq!(off, crate::network::road_segments(&r, last));
    crate::network::WEAR_IN_TEST.with(|a| a.set(false));
}

#[test]
fn a_games_squares_are_its_recordings_and_the_books() {
    // The squares (the core's docs/rules/squares.md, "In the record"): what a game's
    // thread hands over each year (`LiveYear::squares`) makes, in the viewer, the
    // squares the same game's `run.bin` makes when it is read, in every year, and those
    // of the last year are the simulation's own. Island 5 under the game's rules, which
    // keep the squares, twelve years; it leans on no history, only on something being built.
    let mut game = isostate_core::save::Game::small(5, 0);
    assert!(game.sim.params.squares.enabled, "the case is played with the squares kept");
    let mut board = Board::new(&game.sim);
    for _ in 0..12 {
        game.year().unwrap();
        board.year(&game.sim);
        game.turn();
    }
    let s = &game.sim;
    let bytes = isostate_core::record::pack(&s.st, &s.content, &s.params, &s.events, &s.rec, "test", false);
    let rec = replay::parse("test.bin", &bytes).expect("the game's record reads");
    let (a, b) = (&board.r.builds.squares, &rec.builds.squares);
    let k = (game.last_year() - s.content.start_year) as usize;
    for j in 0..=k {
        let (live, kept) = (a.year(j), b.year(j));
        assert!(live.len() > 100, "year {j}: only {} cells with squares", live.len());
        assert!(live == kept, "year {j}: the game holds the squares of {} cells and its record {}", live.len(), kept.len());
    }
    // the last year's are the simulation's own, square by square
    let last = a.year(k);
    let mut held = 0;
    for (&c, cell) in &last {
        assert_eq!(a.cell(k, c).as_deref(), Some(&**cell));
        for (q, sq) in cell.iter().enumerate() {
            let (tenant, year) = s.st.sq.at(c, q);
            assert_eq!((sq.tenant, sq.year), (tenant, if tenant == isostate_core::squares::Tenant::None { 0 } else { year }), "cell {c}, square {q}");
            held += (tenant != isostate_core::squares::Tenant::None) as usize;
        }
    }
    let tables = s.st.sq.index.iter().filter(|&&i| i > 0).count();
    assert_eq!(last.len(), tables, "a cell with a table is a cell with squares");
    eprintln!("{} cells, {held} squares held in {}", last.len(), game.last_year());
}

/// A square near the first town whose hand's list has a works allowed, and
/// the method that promises most there (as the Works tool offers it).
fn a_square_for_a_works(a: &Table) -> (usize, String) {
    let (k, w, n) = (a.r.filled - 1, a.r.w as i64, a.r.n);
    let node = a.r.header.towns[0].node as i64;
    let mut near: Vec<usize> = (-5..=5i64)
        .flat_map(|dz| (-5..=5i64).map(move |dx| node + dz * w + dx))
        .filter(|&c| c >= 0 && (c as usize) < n && c != node)
        .map(|c| c as usize)
        .filter(|&c| a.r.catch[k * n + c] == 1)
        .collect();
    near.sort_by_key(|&c| ((c as i64 % w - node % w).pow(2) + (c as i64 / w - node / w).pow(2), c));
    near.iter()
        .find_map(|&c| {
            let hand = a.site(c).hand.ok()?;
            let best = hand.into_iter().filter(|o| o.allowed.is_ok()).filter_map(|o| o.sums.ok().map(|s| (o.name, s.expected_return))).max_by(|x, y| x.1.total_cmp(&y.1))?;
            Some((c, best.0))
        })
        .expect("a square near the first town takes a works")
}

/// What the island holds as its save says: its `save::check`, once every
/// save `t`'s game has asked for is written (`Table::saved`), opened. The save
/// is of the year and month given.
fn check_of_save(t: &Table, file: &std::path::Path, year: i64, month: usize) -> String {
    t.saved();
    assert_eq!(saved_at(file), Some((year, month)), "the save of {month} months into {}", year + 1);
    isostate_core::save::check(&opened(file).sim)
}

/// The game a save holds, opened.
fn opened(file: &std::path::Path) -> isostate_core::save::Game {
    isostate_core::save::open_file(file).expect("the save opens").1
}

/// The year and month a save stands at, as its head says; None if it cannot be read.
fn saved_at(file: &std::path::Path) -> Option<(i64, usize)> {
    saves::read(file).ok().map(|s| (s.year, s.month))
}

/// A take back over more than a year of play keeps the game as it stood first, as a save of its
/// own in the Load page's list, which opens as that game; within a year it keeps nothing, as before
/// (a playtester lost 25 years to one press, 21 December 2026).
#[test]
fn a_take_back_over_more_than_a_year_keeps_the_game_as_it_stood_in_the_load_list() {
    let dir = saves::test_dir("kept-before-take-back");
    let _named = saves::SavesNamed::new(Some(&dir));
    let mut a = Table::open(&Opening { seed: 7, fresh: true, ..default() });
    assert!(a.live.kept);
    let town = a.towns()[0];
    let copies = || saves::listed_in(&dir).into_iter().filter(|l| l.copy).collect::<Vec<_>>();
    // within a year: taken back at once, and nothing kept
    assert!(a.edit("people", Edit::People { town, factor: 0.5 }), "{}", a.said);
    for _ in 0..3 {
        a.month();
    }
    assert_eq!(a.take_back().expect("taken back").kept_as, None);
    assert!(copies().is_empty(), "nothing is kept within a year");
    // past a year: the game as it stands is kept under its name, and then taken back
    assert!(a.edit("people", Edit::People { town, factor: 0.5 }), "{}", a.said);
    a.step();
    a.step();
    let (year, edits) = (a.year() as i64, 1);
    let to = a.take_back().expect("taken back");
    let name = crate::take_back::kept_name((year, 0));
    assert_eq!(to.kept_as.as_deref(), Some(name.as_str()));
    assert_eq!(a.year() as i64, year - 2, "the game went back");
    let kept = copies();
    assert_eq!(kept.iter().map(|l| (l.name.as_str(), l.year, l.month)).collect::<Vec<_>>(), [(name.as_str(), year, 0)], "the kept save is in the list by its name");
    let game = opened(&kept[0].path);
    assert_eq!((game.last_year(), game.month, game.orders.len()), (year, 0, edits), "it opens as the game of {}", year + 1);
    drop(a);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn taking_back_a_rename_shows_the_original_town_name() {
    let mut a = Table::open(&Opening { seed: 7, fresh: true, shots: true, ..default() });
    let town = (0..a.r.n_towns).find(|&t| a.r.town_active[(a.r.filled - 1) * a.r.n_towns + t] != 0).unwrap();
    let old = a.live.standing.town_names[town].clone();
    assert!(a.order("by_hand", Cmd::ByHand(isostate_core::edits::Edit::RenameTown { town, name: "Newford".into() })), "{}", a.said);
    assert_eq!(a.live.standing.town_names[town], "Newford");
    assert_eq!(a.live.standing.last.as_ref().unwrap().before, format!("{old} was renamed Newford"));
    assert_eq!(a.take_back().unwrap().standing.town_names[town], old);
}

// MAKING (town_flow.rs): a town's making comes from the game's thread as a
// card does, and is the plain game's; a year on, it is of the year after.
#[test]
fn a_towns_making_comes_from_the_thread_and_follows_the_year() {
    use isostate_core::inspect::Thing;
    let mut a = Table::open(&Opening { seed: 7, fresh: true, shots: true, advance: 9, ..default() });
    let rules = isostate_core::params::Rules::Game;
    let mut b = isostate_core::save::Game::under_to(rules, 7, 0, isostate_core::save::content_last_year(rules)).unwrap();
    for _ in 0..10 {
        b.year().unwrap();
        b.turn();
    }
    let k = a.r.filled - 1;
    let towns: Vec<usize> = (0..a.r.n_towns).filter(|&t| a.r.town_active[k * a.r.n_towns + t] != 0).collect();
    for &t in &towns {
        let told = a.ask(Thing::Making(t)).expect("a town that stands has a making");
        assert_eq!(told.making.as_ref().map(|m| (m.town, m.year)), Some((t, 1759)), "{}", a.r.header.towns[t].name);
        assert_eq!(Ok(told), isostate_core::inspect::tell(&b.sim, Thing::Making(t)));
    }
    a.step();
    let m = a.ask(Thing::Making(towns[0])).unwrap().making.unwrap();
    assert_eq!(m.year, 1760);
}

// TOWN-FLOW-HAND (town_flow.rs): the hand on a town's making. On island 7 at
// the turn into 1790, under the game's rules as they stand,
// nobody at the first: in the town whose making has most hands, the panel's
// menu of a kind with works standing and one offered builds another, closes
// one and turns a way of making it off; sent through the thread they are
// carried out in the lines they write in the news, and a game given the Works
// tool's own edits for the same (and the same way turned off, which no tool
// of the tray makes) holds everything the same to the last digit a year on.
// It looks for its kind rather than naming one.
#[test]
fn the_making_panels_edits_go_through_the_thread_and_give_the_trays_island() {
    use isostate_core::inspect::Thing;
    let open = || Table::open(&Opening { seed: 7, fresh: true, shots: true, advance: 40, ..default() });
    let (mut a, mut b) = (open(), open());
    assert_eq!(a.year(), 1790);
    let k = a.r.filled - 1;
    let towns: Vec<usize> = (0..a.r.n_towns).filter(|&t| a.r.town_active[k * a.r.n_towns + t] != 0).collect();
    let makings: Vec<isostate_core::making::Making> = towns.iter().map(|&t| a.ask(Thing::Making(t)).unwrap().making.unwrap()).collect();
    // the town with most hands that has a kind with works standing, one offered and a way in use
    let mut by_hands: Vec<&isostate_core::making::Making> = makings.iter().collect();
    by_hands.sort_by(|x, y| y.hands.total_cmp(&x.hands));
    let (m, kind) = by_hands
        .iter()
        .find_map(|m| m.hand.iter().find(|k| k.build.is_ok() && !k.standing.is_empty()).map(|k| (*m, k)))
        .expect("a kind with works standing and one offered");
    eprintln!("{}: {} works making {}, one more offered", m.name, kind.standing.len(), m.good_label[kind.good]);
    let menu = crate::town_flow::menu_for(m, kind.good, false, a.r.w).unwrap();
    let edit = |label: &str| menu.items.iter().find(|i| i.label == label).unwrap().edit.clone().unwrap();
    let (build, close) = (edit("Build another here"), edit("Close one"));
    let off = menu.ways.iter().find(|w| w.0.contains("in use")).and_then(|w| w.1.clone()).unwrap().edit.unwrap();
    let isostate_core::edits::Edit::BuildWorks { method, cell } = build.clone() else { panic!("{build:?}") };
    let isostate_core::edits::Edit::CloseWorks { works } = close.clone() else { panic!("{close:?}") };
    let (tray_build, tray_close) = crate::sandbox::works_tool_edits(cell, &method, works);
    assert_eq!((&build, &close), (&tray_build, &tray_close), "the panel's are the Works tool's edits");
    for (e, starts) in [(build, "built for"), (close, "closed"), (off.clone(), "turned off in")] {
        assert!(a.order("by_hand", Cmd::ByHand(e)), "{}", a.said);
        assert!(a.said.starts_with("By hand: ") && a.said.contains(starts), "{}", a.said);
    }
    for e in [tray_build, tray_close, off] {
        assert!(b.order("by_hand", Cmd::ByHand(e)), "{}", b.said);
    }
    // the panel asked again has the hand's lines on the kind
    let again = a.ask(Thing::Making(m.town)).unwrap().making.unwrap();
    let hand = again.hand_of(kind.good).unwrap();
    assert!(hand.by_hand.len() >= 3 && hand.methods.iter().any(|x| x.forbidden), "{:?}", hand.by_hand);
    a.step();
    b.step();
    same(&a, &b, "a year after the panel's edits and the tray's");
}

// IDEAS-PLATE (ideas_plate.rs): the island's ideas come from the game's thread
// as a card does; a drag's hold goes through the thread as an edit by hand, is
// on the panel's row with its year, holds the idea back, and taken back leaves
// the island that never had it. Island 7, the game's rules as
// they stand; each case is set beside the same island played with no edit, so
// it leans on no one island's history and sets no rule by name.
#[test]
fn a_drag_on_the_ideas_timeline_goes_through_the_thread_and_taken_back_leaves_the_untouched_island() {
    use isostate_core::edits::PinWhen;
    use isostate_core::inspect::Thing;
    use isostate_core::island_ideas::drop_choices;
    let dir = saves::test_dir("ideas-plate-test");
    let game_at = |name: &str| {
        let file = dir.join(format!("{name}.json"));
        (Opening { seed: 7, fresh: true, shots: true, advance: 40, save: Some(file.to_string_lossy().into_owned()), ..default() }, file)
    };
    let (o, untouched) = game_at("untouched");
    let mut u = Table::open(&o);
    let (o, file) = game_at("held");
    let mut a = Table::open(&o);
    assert_eq!(a.year(), 1790);
    let told = a.ask(Thing::Ideas).expect("the island's ideas are told");
    let ideas = told.timeline.expect("a timeline");
    assert_eq!(ideas.now, 1791);
    // every idea not yet found that a drag may move, held back ten years past the run asked of here
    let row = ideas.rows().find(|r| r.kind != "use" && r.found.is_none() && r.drag.is_ok()).expect("an idea not yet found").clone();
    let offers = drop_choices(&row, 1880, ideas.end).unwrap();
    let hold = offers.iter().find(|o| o.label == "Hold it back until 1880").expect("a hold").edit.clone();
    assert!(a.order("by_hand", Cmd::ByHand(hold.clone())), "{}", a.said);
    assert_eq!(a.said, format!("By hand: {} held back until 1880", row.label));
    assert_eq!(a.live.standing.back, Some((1790, 0)), "it can be taken back as any edit");
    let again = a.ask(Thing::Ideas).unwrap().timeline.unwrap();
    assert_eq!(again.row(&row.name).unwrap().pin, Some((1880, PinWhen::NotBefore)), "the row carries the hold and its year");
    for _ in 0..5 {
        a.step();
        u.step();
    }
    let k = a.ask(Thing::Ideas).unwrap().timeline.unwrap();
    assert!(k.row(&row.name).unwrap().found.is_none(), "{} is not found before 1880", row.label);
    let to = a.take_back().expect("the hold is taken back");
    assert_eq!((to.year, to.months), (1790, 0));
    // the five years gone back over are kept beside this game's own file, not in the folder
    // ISOSTATE_SAVES names at that moment, which is another test's or the player's
    let name = crate::take_back::kept_name((1795, 0));
    assert_eq!(to.kept_as.as_deref(), Some(name.as_str()));
    assert!(saves::listed_in(&dir).iter().any(|l| l.copy && l.name == name), "the copy is beside the game's own file");
    for _ in 0..5 {
        a.step();
    }
    same(&a, &u, "five years after the hold was taken back");
    assert_eq!(crate::back::differ(&a.r, &u.r), Vec::<&str>::new());
    assert_eq!(check_of_save(&a, &file, 1795, 0), check_of_save(&u, &untouched, 1795, 0), "the save five years after the take back");
    // the panel says why a find cannot be moved
    let back = a.ask(Thing::Ideas).unwrap().timeline.unwrap();
    let found = back.rows().find(|r| r.found.is_some() && !r.at_start && r.kind != "use").unwrap();
    assert!(drop_choices(found, 1800, back.end).unwrap_err().contains("cannot be unmade but by taking it back"));
    drop(a);
    drop(u);
    let _ = std::fs::remove_dir_all(&dir);
}

// GROUND-BRUSH (ground.rs): a stroke of the brush goes through the thread as one
// edit, the year after it holds the squares it changed (`Holds::now`), and taken
// back the island is the one never painted.
#[test]
fn a_stroke_of_the_brush_shows_in_the_years_ground_and_taken_back_leaves_the_untouched_island() {
    use isostate_core::edits::{Edit, Ground};
    // island 7, the game's rules as they stand, played to January 1791
    // through the thread, set beside the same island with no edit: it leans on no
    // one island's history. The game's own start, as full as England: until
    // 21 December 2026 the preview reckoned on the ground the pits had worn and the core on the ground as
    // made, so where the richest coal had been dug the preview laid poorer than the year did
    let o = Opening { seed: 7, fresh: true, shots: true, advance: 40, ..default() };
    let mut u = Table::open(&o);
    let mut a = Table::open(&o);
    let k = a.r.filled - 1;
    // two squares of land with no coal under them, side by side, the first the viewer finds
    let coal = a.r.holds.field("coal").expect("the ground's coal").to_vec();
    let w = a.r.w;
    let square = (w..a.r.n - w).find(|&c| (0..4).all(|d| a.r.terrain[c + d] > 0 && coal[c + d] == 0)).expect("land with no coal");
    let edit = Edit::Ground { kind: Ground::Coal, lay: true, size: 1, squares: vec![square + 1, square + 2] };
    // the preview the viewer paints is what the island then holds, to the fields' 256 steps
    let (preview, rich) = crate::overlay::preview_stroke(&a.r, k, 0, &Default::default(), true, 1, &[square + 1, square + 2], None).unwrap();
    assert!(a.order("by_hand", Cmd::ByHand(edit)), "{}", a.said);
    assert!(a.said.starts_with(&format!("By hand: coal laid down on {} squares", preview.len())), "the preview reaches the squares the stroke did: {} against {}", preview.len(), a.said);
    a.step();
    let k = a.r.filled - 1;
    let now = &a.r.holds.now[k];
    assert_eq!(now.len(), preview.len(), "the year holds every square the stroke changed");
    let g = crate::overlay::ground_map(&a.r, k, 0).unwrap();
    for &(c, v) in &preview {
        assert!((g.cells[c] - v).abs() <= 0.02 + 0.02 * rich as f32, "square {c}: the preview said {v}, the year holds {}", g.cells[c]);
    }
    assert!(g.by_hand && crate::overlay::ground_map(&u.r, u.r.filled - 1, 0).is_some_and(|g| !g.by_hand));
    // taken back, the island that was never painted
    a.take_back().expect("the stroke is taken back");
    same(&a, &u, "the stroke taken back");
    assert_eq!(crate::back::differ(&a.r, &u.r), Vec::<&str>::new(), "the run taken back is the run never painted");
    a.step();
    u.step();
    same(&a, &u, "a year after the stroke was taken back");
    assert!(a.r.holds.now.is_empty());
}

/// A game opened from a save says what its region's ground lacks, as the same game played does.
#[test]
fn a_game_opened_from_a_save_says_what_its_ground_lacks() {
    // (planet 7 with the game's own goods: the tests' few goods want no ground its land lacks)
    let game = isostate_core::save::Game::begin_with(isostate_core::params::Rules::Game, 7, 0, 1900, "half", Default::default(), &Default::default()).expect("a start");
    let (played, opened) = (Board::new(&game.sim), Board::opened(&game.sim).expect("the record reads"));
    assert!(played.r.holds.wanting.iter().any(|w| w.is_some()) && played.r.holds.missing.iter().any(|m| m.0 == "gas"), "it lacks gas: {:?}", played.r.holds.missing);
    assert_eq!(opened.r.holds.wanting, played.r.holds.wanting);
    assert_eq!(opened.r.holds.missing, played.r.holds.missing);
}

/// The goods list's figures (goods_list.rs) are the same whether a game hands
/// them over year by year from its thread's books or its recording is read:
/// for every year, good, goods group and section. Island 7 under the game's
/// rules, played to 1760 (the books kept, as the game keeps them).
#[test]
fn a_games_goods_figures_are_its_recordings() {
    let mut game = isostate_core::save::Game::small(7, 0);
    assert!(game.sim.params.accounts.enabled, "the case is played with the books kept");
    let mut board = Board::new(&game.sim);
    while game.last_year() < 1760 {
        game.year().unwrap();
        board.year(&game.sim);
        game.turn();
    }
    let s = &game.sim;
    let bytes = isostate_core::record::pack(&s.st, &s.content, &s.params, &s.events, &s.rec, "test", false);
    let rec = replay::parse("test.bin", &bytes).expect("the game's record reads");
    let (a, b) = (&board.r.goods, &rec.goods);
    assert_eq!(a.key, b.key, "the key the game has and the key its header carries");
    let k = (game.last_year() - s.content.start_year) as usize;
    for j in 0..=k {
        let (x, y) = (a.years[j].as_ref().expect("a year the game handed over"), b.years[j].as_ref().expect("a year the recording holds"));
        assert_eq!(x, y, "year {j}: the figures differ");
        assert!(x.goods.iter().any(|f| f.output > 0.0));
    }
    use isostate_core::{goods_groups::Set, inspect::{tell, Thing}};
    let g = a.names.iter().position(|name| name == "steel").unwrap();
    let group = Set::Group(a.key.group_of[g]);
    eprintln!("goods card replay index: {} bytes for {} goods", b.record.as_ref().unwrap().bytes(), b.names.len());
    for set in [group, Set::Good(g)] {
        let card = tell(s, Thing::Goods(set, k)).unwrap().card.unwrap();
        // (what a unit costs its firms is the present's, which a recording does not hold)
        assert_eq!(card.unit_cost.is_some(), matches!(set, Set::Good(_)) && card.output > 0.0, "{set:?}");
        let books = isostate_core::goods_groups::Card { unit_cost: None, ..*card };
        assert_eq!(books, crate::goods_card::from_bytes(&bytes, &rec, k, set));
    }
    let t = std::time::Instant::now();
    for _ in 0..20 {
        std::hint::black_box(tell(s, Thing::Goods(group, k)).unwrap());
    }
    eprintln!("goods card: {:.3} ms an answer", t.elapsed().as_secs_f64() * 50.0);
    // one year side by side, for the notes: the groups' output, demand and unmet
    let y = a.years[k].as_ref().unwrap();
    for (gr, f) in y.groups.iter().enumerate() {
        eprintln!("{:<20} output {:>12.2} demand {:>12.2} unmet {:>10.2} (recorded {:>12.2} {:>12.2} {:>10.2})", a.key.groups[gr].label, f.output, f.demand, f.unmet, b.years[k].as_ref().unwrap().groups[gr].output, b.years[k].as_ref().unwrap().groups[gr].demand, b.years[k].as_ref().unwrap().groups[gr].unmet);
    }
    // what the replay keeps of them, a year
    eprintln!("kept: {} bytes for {} years, {} a year", a.bytes(), k + 1, b.bytes() / rec.ny.max(1));
    // and what working out a year costs on the game's thread
    let t = std::time::Instant::now();
    for _ in 0..20 {
        std::hint::black_box(goods_year(s));
    }
    eprintln!("goods_year: {:.3} ms a year", t.elapsed().as_secs_f64() * 1000.0 / 20.0);
}

/// The months' figures keep the last ten years, the oldest year going as a new one comes past
/// them; a month gone gives none, and the newest are as they came (docs/designs/memory.md).
#[test]
fn the_months_keep_the_last_ten_years() {
    let mut months = Months::default();
    let (nt, ng) = (3, 2);
    for t in 0..MONTHS_KEPT + 30 {
        let m = isostate_core::LiveMonth {
            year: 1750 + (t / 12) as i64,
            month: t % 12,
            index: t,
            series: Vec::new(),
            wage: vec![t as f32; nt],
            price: (0..nt * ng).map(|k| (t * 100 + k) as f32).collect(),
            events: Vec::new(),
        };
        months.add(&m);
    }
    let last = MONTHS_KEPT + 29;
    assert_eq!(months.wage(last, 1), Some(last as f32));
    assert_eq!(months.price(last, 2, 1), Some((last * 100 + 5) as f32));
    assert_eq!(months.wage(0, 0), None, "1750's months are no longer held");
    assert!(months.wage(last + 1 - MONTHS_KEPT, 0).is_some(), "the last ten years are");
    assert!(months.bytes() <= ((MONTHS_KEPT + 12) * nt * (ng + 1) * 4 * 2) as u64);
    assert_eq!(months.town_tail(0, 0, 5).last().map(|m| m.0), Some(last));
}
