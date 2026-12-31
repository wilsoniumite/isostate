//! Who hears whom (design page 22): the one reckoning by which whatever is told goes from town to town.
//! Each town is gone through on a day of its own every month, for each way of living, and what comes of
//! it stands on the board (`Board::hearing`), where it says how to ask.
//!
//! # How much
//!
//! People hear of a town by those who go to and fro, by the goods that come from there and by whoever has
//! moved ([`meeting`]); and by what they have bought: letters, papers, a telephone, a set. Of the last,
//! the homes themselves say how many hours they have had (`LivingLine::news`), and the facts say of
//! whom such a thing tells (`facts::Good::tells`). A letter goes to whom one knows; a paper and a
//! wireless speak of everybody. Beside that stands the talk at home. All of it together is one whole, so
//! whoever has a set hears less of the neighbours than his father did.
//!
//! # How late
//!
//! By word of mouth: as many days as the way takes, and until somebody comes who tells it, which is the
//! longer the fewer come. By letter: the way, and until the next post. By a wire: at once. Whoever has several
//! has it by the quickest that he really uses. And nobody carries news from the first valley to the last:
//! it goes from market to market, each time as soon as that town has it itself ([`from_market_to_market`]).
//!
//! No rule here knows of mountains, railways or telegraphs. A range makes the road between two towns
//! longer in hours, fewer people and goods pass, and so whoever lives behind it hears little and late. A
//! railway shortens the hours and carries more goods. A wire shortens the wait.

use crate::{Knowing, given::*, seen::ROUND};
use base::*;
use board::{By, Ear, Happening, HearLine, LIVINGS, LivesOn, Look, Thing, Tray, What};
use facts::Tells;

const LIVES: usize = LIVINGS.len();

/// So many of the towns one hears most from are listened to. The rest would add a few in
/// a hundred, and they are heard through the ones between.
const LISTENS_TO: usize = 24;

/// What nobody brings within a year is no news any more: by then that of the next year has come. In days.
const NO_NEWS: f64 = calendar::DAYS_IN_YEAR as f64;

/// What one town has to do with another.
#[derive(Clone, Copy, Debug)]
struct Pair {
    town: TownId,
    /// Talk by the road, with the goods, and by those who came to stay.
    meets: [f64; 3],
    /// Days until somebody is there who has set out from the other, if one can go there at all.
    way: Option<f64>,
    /// Can a wire be hung beside a way from one to the other? Not where every way goes over the sea.
    by_land: bool,
    /// Of all letters and calls that leave this town, the share that goes there, and of all that a paper tells
    /// of others the share that is about them.
    writes: f64,
    is_told_of: f64,
}

impl Pair { fn meeting(&self) -> f64 { self.meets.iter().sum() } }

/// Of all news of one kind in a town, the share that goes in one way.
struct Way { good: GoodId, tells: Tells, share: f64 }

/// How things that tell are made these days, by town, where that says how fast they go.
struct Made(Vec<(GoodId, TownId, Tells, f64)>);

impl Made {
    fn today(look: &Look) -> Made {
        let mut all: Vec<(GoodId, TownId, Tells, f64)> = Vec::new();
        for w in look.board.works.rows() {
            for m in &w.makes {
                let r = &look.facts.recipes[m.recipe];
                let Some(tells) = r.tells.or(look.facts.goods[r.main()].tells).filter(|_| m.a_month.is_some()) else { continue };
                match all.iter_mut().find(|a| a.0 == r.main() && a.1 == w.town && a.2 == tells) {
                    Some(a) => a.3 += m.a_month.to_f64().0,
                    None => all.push((r.main(), w.town, tells, m.a_month.to_f64().0)),
                }
            }
        }
        Made(all)
    }

    /// By which ways the letters of a town go, or its papers come out, the quickest among them. What is made at
    /// home goes as the good says. What is made in one town and read in another counts wherever it was made.
    fn ways(&self, look: &Look, town: TownId, good: GoodId) -> Vec<Way> {
        let g = &look.facts.goods[good];
        let Some(usual) = g.tells else { return Vec::new() };
        let here = |t: TownId| t == town || g.travels != facts::Travels::Never;
        let ware = look.facts.find.good_ware[good];
        let made: f64 = look.board.towns_alive().filter(|t| here(t.0)).filter_map(|(t, _)| crate::row(&look.board.wares, t).get(ware.index())).map(|w| w.made.to_f64().0).sum();
        let mut out: Vec<Way> = Vec::new();
        for (_, _, tells, much) in self.0.iter().filter(|m| m.0 == good && here(m.1)) {
            match out.iter_mut().find(|w| w.tells == *tells) { Some(w) => w.share += much, None => out.push(Way { good, tells: *tells, share: *much }) }
        }
        let known: f64 = out.iter().map(|w| w.share).sum();
        let all = made.max(known);
        if all <= 0.0 { return vec![Way { good, tells: usual, share: 1.0 }]; }
        for w in &mut out { w.share /= all; }
        if known < all { out.push(Way { good, tells: usual, share: 1.0 - known / all }); }
        out
    }

    /// Does anything leave a town in this way? An office at one end of a wire is of no use to anybody.
    fn has(&self, town: TownId, good: GoodId, tells: Tells) -> bool { self.0.iter().any(|m| m.0 == good && m.1 == town && m.2 == tells) }
}

/// The towns whose turn it is, and at once all of whom nobody has reckoned it yet. Before anybody
/// listens to them today.
pub(crate) fn today(k: &mut Knowing, look: &Look, tray: &mut Tray, towns: &[TownId]) {
    k.hears.clear();
    // And a town to which no way led yesterday: on the first morning nobody has looked up the ways.
    let new = |t: &TownId| look.board.hearing.towns.get(*t).is_none_or(|l| l.day.is_none() || !l.from.iter().any(|e| e.days.iter().any(|d| d.is_finite())));
    let mut all: Vec<TownId> = look.board.towns_alive().map(|t| t.0).filter(|t| t.index() < k.known.rows() && (towns.contains(t) || new(t))).collect();
    all.sort_unstable();
    if all.is_empty() { return; }
    let trade = trade_with(k, look, &all);
    let made = Made::today(look);
    let size = look.board.towns.len();
    k.edges.grow_to(size, Vec::new());
    let mut reckoned = Vec::with_capacity(all.len());
    for (&t, trade) in all.iter().zip(&trade) {
        let pairs = pairs(k, look, t, trade);
        let (line, late) = whom(look, t, &pairs, &made);
        let quickest = |s: usize| late.iter().map(|l| l[s]).fold(f32::INFINITY, f32::min);
        k.edges[t] = (0..size).map(quickest).collect();
        reckoned.push((t, line, late));
        // Whoever came is part of the town after a year.
        if towns.contains(&t) && let Some(came) = k.came.get_mut(t) {
            let stay = 1.0 - ROUND as f32 / calendar::DAYS_IN_YEAR as f32;
            came.iter_mut().for_each(|c| c.1 *= stay);
            came.retain(|c| c.1 >= 0.5);
        }
    }
    for (t, mut line, late) in reckoned {
        from_market_to_market(k, look, t, &late, &made, &mut line);
        first_wire(look, tray, t, &line);
        k.hears.push((t, line));
    }
}

/// The day on which a wire first brings news is told, with what it changes for whoever trades: how old the news from
/// the town that is furthest off was a month ago, and how old it is now.
fn first_wire(look: &Look, tray: &mut Tray, t: TownId, line: &HearLine) {
    if line.wired != Some(look.day) || Some(look.day) <= look.board.hearing.began.map(|d| d + ROUND) { return; }
    let trades = LivesOn::Business as usize;
    let before = |ear: &Ear| look.board.news_takes(t, LivesOn::Business, ear.town);
    let gained = line.from.iter().filter_map(|e| Some((e.town, before(e)?, e.days[trades] as f64))).max_by(|a, b| (a.1 - a.2).total_cmp(&(b.1 - b.2)).then(b.0.cmp(&a.0)));
    let Some((from, was, now)) = gained else { return };
    let said = Said::new("knowing.wired").with(Arg::Town(t)).with(Arg::Town(from)).with(Arg::Number(was.round(), Unit::Days)).with(Arg::Number(now.round().max(1.0), Unit::Days));
    let because = line.from.iter().find_map(|e| if let By::Wire(good) = e.by { Some(Said::new("knowing.because.wire").with(Arg::Town(e.town)).with(Arg::Town(t)).with(Arg::Good(good))) } else { None });
    tray.tell(Happening { day: look.day, what: What::NewsQuicker, of: vec![Thing::Town(t), Thing::Town(from)], at: look.board.towns.get(t).map(|l| l.middle), said, because, weight: 1.5 });
}

/// Pounds' worth of goods a month between each of these towns and every other, both ways:
/// whoever sells in a strange town looks about there too. The board counts what went in the last thirty days. In
/// the first month of a game the rest of those days lies before it, and is told by the plan of the first day.
fn trade_with(k: &mut Knowing, look: &Look, towns: &[TownId]) -> Vec<Vec<f64>> {
    let all = look.board.towns.len();
    let mut slot = vec![usize::MAX; all];
    for (n, t) in towns.iter().enumerate() {
        if let Some(s) = slot.get_mut(t.index()) { *s = n; }
    }
    let mut out = vec![vec![0.0; all]; towns.len()];
    let mut goes = |from: TownId, to: TownId, pounds: f64| {
        let (a, b) = (from.index(), to.index());
        if a >= all || b >= all || a == b { return; }
        if slot[b] != usize::MAX { out[slot[b]][a] += pounds; }
        if slot[a] != usize::MAX { out[slot[a]][b] += pounds; }
    };
    for f in &look.board.flows { goes(f.from, f.to, f.coin.to_f64().0); }
    let before = 1.0 - look.board.hearing.began.map_or(0.0, |d| (look.day - d) as f64 / ROUND as f64);
    if before <= 0.0 { k.went.clear(); }
    for (from, to, good, much) in &k.went {
        let line = crate::row(&look.board.wares, *to).get(look.facts.find.good_ware[*good].index());
        let price = line.and_then(|l| l.price.or(l.going).or(l.slow)).map_or(0.0, Price::to_f64);
        goes(*from, *to, *much as f64 * price * before);
    }
    out
}

/// Whom somebody here meets of every other town, and to whom he would write there.
fn pairs(k: &Knowing, look: &Look, t: TownId, trade: &[f64]) -> Vec<Pair> {
    // Whoever settles brings what he can do, to the town or to a farm that sells there.
    let people = look.board.towns[t].everybody().max(1) as f64;
    // Everything it sells and everything it buys from elsewhere.
    let turnover = (k.seen.turnover(t).0 + trade.iter().sum::<f64>()).max(1e-9);
    let kin = look.board.living.get(t).map_or(&[][..], |l| &l.kin);
    let day = look.given(&DAY_ON_THE_ROAD).max(1e-6);
    let mut out: Vec<Pair> = Vec::new();
    for (s, line) in look.board.towns_alive() {
        if s == t || s.index() >= k.known.rows() { continue; }
        let came = k.came.get(t).and_then(|c| c.iter().find(|c| c.0 == s)).map_or(0.0, |c| c.1 as f64);
        let routes = [look.board.person_goes(t, s), look.board.load_goes(t, s)];
        let hours = routes.into_iter().flatten().map(|r| r.hours as f64).min_by(f64::total_cmp);
        let at_sea = |l: LinkId| look.ways.links.get(l).is_some_and(|l| look.facts.way_kinds[l.kind].medium == facts::Medium::Sea);
        let by_land = routes.into_iter().flatten().any(|r| !r.links.iter().any(|(l, _)| at_sea(*l)));
        // Larger towns are visited more, though not in step with their size.
        let road = hours.map_or(0.0, |h| maths::sqrt(line.people as f64 / 10_000.0) * maths::exp(-h / look.given(&VISIT_HOURS).max(1e-6)));
        let meets = [look.given(&TALK_ROAD) * road, look.given(&TALK_TRADE) * trade.get(s.index()).copied().unwrap_or(0.0) / turnover, look.given(&TALK_MOVERS) * came / people];
        let friends = kin.iter().find(|x| x.0 == s).map_or(0.0, |x| x.1 as f64);
        let writes = meets.iter().sum::<f64>() + look.given(&TALK_KIN) * friends / people;
        out.push(Pair { town: s, meets, way: hours.map(|h| h / day), by_land, writes, is_told_of: line.everybody() as f64 });
    }
    let (writes, all) = out.iter().fold((0.0, 0.0), |a, p| (a.0 + p.writes, a.1 + p.is_told_of));
    for p in &mut out {
        p.writes = if writes > 0.0 { p.writes / writes } else { 0.0 };
        p.is_told_of = if all > 0.0 { p.is_told_of / all } else { 0.0 };
    }
    out
}

/// Of all heads of a town, so many live in each way.
fn heads(look: &Look, t: TownId) -> [f64; LIVES] {
    let lives = look.board.living.get(t).map_or([0.0; LIVES], |l| l.lives.map(f64::from));
    let all: f64 = lives.iter().sum();
    // Nobody has counted a new town yet.
    if all > 0.0 { lives.map(|n| n / all) } else { std::array::from_fn(|n| if n == LivesOn::Land as usize { 1.0 } else { 0.0 }) }
}

/// How much more than a labourer somebody hears of other towns from those who pass, by what he lives on.
fn gets_about(look: &Look, lives: LivesOn) -> f64 {
    match lives {
        LivesOn::Business => look.given(&MASTERS_HEAR),
        LivesOn::Property | LivesOn::Office | LivesOn::Study => look.given(&GENTRY_HEARS),
        LivesOn::Land | LivesOn::Shopwork | LivesOn::Savings => 1.0,
    }
}

/// How many of the homes of a town have such a thing, by the hours that they hear by it.
fn have_one(look: &Look, t: TownId, good: GoodId) -> f64 {
    let Some(l) = look.board.living.get(t) else { return 0.0 };
    let Some(hours) = l.news.iter().find(|n| n.0 == good) else { return 0.0 };
    let mean: f64 = heads(look, t).iter().zip(&hours.1).map(|(h, x)| h * x.to_f64().0).sum();
    let each: f64 = look.facts.goods[good].serves.iter().filter(|s| Some(s.0) == look.facts.want(NEWS)).map(|s| s.1 * HOURS_IN_NEWS).sum();
    if each > 0.0 { (mean * look.given(&AROUND_A_SET) / each).min(1.0) } else { 0.0 }
}

/// Whom each of a town hears and how much of them; and how late he hears of every other town if nobody
/// between them told him, by way of living and by town.
fn whom(look: &Look, t: TownId, pairs: &[Pair], made: &Made) -> (HearLine, Vec<Vec<f32>>) {
    let heads = heads(look, t);
    let mean = LIVINGS.iter().map(|l| heads[*l as usize] * gets_about(look, *l)).sum::<f64>().max(1e-9);
    let (hours_of_one, at_home) = (look.given(&TALK_HOURS).max(1e-6), look.given(&TALK_HOME).max(1e-6));
    let none = Vec::new();
    let news = look.board.living.get(t).map_or(&none, |l| &l.news);
    let ways: Vec<(&[ByYear<f32>; LIVES], Way)> = news.iter().flat_map(|(good, hours)| made.ways(look, t, *good).into_iter().map(move |w| (hours, w))).collect();
    // Of what goes by each way, the part that is about each town, or comes from there.
    let part = |w: &Way, p: &Pair| -> f64 {
        let split = if w.tells.to_all { p.is_told_of } else { p.writes };
        let other = if !w.tells.both { 1.0 } else if look.facts.goods[w.good].lasts_years > 0.0 { have_one(look, p.town, w.good) } else if made.has(p.town, w.good, w.tells) { 1.0 } else { 0.0 };
        if !w.tells.by_wire && p.way.is_none() { return 0.0; }
        // Over the sea a wire is laid as a cable, or done without. What is sent out to everybody needs neither.
        let over_sea = |t: TownId| look.board.effects.to(Some(t), "wire.over_sea", None).is_some_and(|x| x >= 1.0);
        if w.tells.by_wire && !w.tells.to_all && !p.by_land && !(over_sea(t) && over_sea(p.town)) { return 0.0; }
        w.share * w.tells.afar * split * other
    };
    let parts: Vec<Vec<f64>> = ways.iter().map(|(_, w)| pairs.iter().map(|p| part(w, p)).collect()).collect();

    let mut ears: Vec<Ear> = pairs.iter().map(|p| Ear { town: p.town, by: By::Road, first: By::Road, talk: 0.0, share: [0.0; LIVES], days: [f32::INFINITY; LIVES] }).collect();
    let mut brings: Vec<Vec<f64>> = pairs.iter().map(|p| p.meets.to_vec()).collect();
    brings.iter_mut().for_each(|b| b.resize(3 + ways.len(), 0.0));
    let mut late = vec![vec![f32::INFINITY; look.board.towns.len()]; LIVES];
    for lives in LIVINGS {
        let l = lives as usize;
        let about = gets_about(look, lives) / mean;
        let mut talk: Vec<f64> = pairs.iter().map(|p| p.meeting() * about).collect();
        for ((hours, _), parts) in ways.iter().zip(&parts) {
            for (talk, part) in talk.iter_mut().zip(parts) { *talk += hours[l].to_f64().0 * part / hours_of_one; }
        }
        // Attention is one whole.
        let whole = at_home + talk.iter().sum::<f64>();
        for (n, p) in pairs.iter().enumerate() {
            ears[n].share[l] = (talk[n] / whole) as f32;
            ears[n].talk += (heads[l] * talk[n] / whole * at_home) as f32;
            for (w, (hours, _)) in ways.iter().enumerate() { brings[n][3 + w] += heads[l] * hours[l].to_f64().0 * parts[w][n] / hours_of_one; }
            // By word of mouth, from whoever comes by.
            let met = p.meeting() * about;
            let mut days = p.way.filter(|_| met > 0.0).map_or(f64::INFINITY, |way| way + look.given(&TOLD_WITHIN) / met);
            // By what he reads and has in the house, the slowest first: who has the quicker one too has it by that.
            let mut read: Vec<(f64, f64, By)> = Vec::new();
            let mut first = if p.meets[1] >= p.meets[0] { By::Trade } else { By::Road };
            for ((hours, w), parts) in ways.iter().zip(&parts) {
                // The paper has it from others itself: see `from_market_to_market`.
                if w.tells.to_all && !w.tells.by_wire { continue; }
                let much = hours[l].to_f64().0 * parts[n];
                let way = if w.tells.by_wire { 0.0 } else { match p.way { Some(way) => way, None => continue } };
                if much > 0.0 { read.push((way + w.tells.waits_days, 1.0 - maths::exp(-much / look.given(&HEARS_IT).max(1e-9)), if w.tells.by_wire { By::Wire(w.good) } else { By::Told(w.good) })); }
            }
            read.sort_by(|a, b| b.0.total_cmp(&a.0));
            for (there, uses, by) in read {
                if there < days && uses >= 0.5 { first = by; }
                if days.is_infinite() { if uses >= 0.5 { days = there; } } else if there < days { days = maths::lerp(days, there, uses); }
            }
            if lives == LivesOn::Business { ears[n].first = first; }
            if days <= NO_NEWS { late[l][p.town.index()] = days as f32; }
        }
    }
    for (ear, brings) in ears.iter_mut().zip(&brings) {
        // Of two that bring as much the one that stands first.
        let most = brings.iter().enumerate().fold(0, |best, (n, x)| if *x > brings[best] { n } else { best });
        ear.by = match most { 0 => By::Road, 1 => By::Trade, 2 => By::Movers, n => { let w = &ways[n - 3].1; if w.tells.by_wire { By::Wire(w.good) } else { By::Told(w.good) } } };
    }
    let beyond = look.given(&BEYOND_THE_DOOR).max(1e-6);
    let bought: f64 = news.iter().map(|(_, hours)| hours.iter().zip(&heads).map(|(x, h)| x.to_f64().0 * h).sum::<f64>()).sum();
    // The same thing heard twice is no news, so it goes by the root.
    let word = maths::sqrt((beyond + bought) / beyond) as f32;
    let had = look.board.hearing.towns.get(t).and_then(|l| l.wired);
    let comes = ways.iter().zip(&parts).any(|((hours, w), parts)| w.tells.by_wire && !w.tells.to_all && hours.iter().any(|h| h.is_some()) && parts.iter().any(|p| *p > 0.0));
    (HearLine { day: Some(look.day), from: ears, wired: had.or(comes.then_some(look.day)), word, knew: knew(look, t) }, late)
}

/// What is known here of each town on this day, whatever becomes of the way there from now on. Whoever lived in a town that is no
/// more lives in the others by now, and all that was known there is known here.
fn knew(look: &Look, t: TownId) -> Vec<[Day; LIVES]> {
    let of = |s: TownId, line: &board::TownLine| LIVINGS.map(|lives| if line.gone.is_some() { look.board.day } else { look.board.heard_until(t, lives, s).unwrap_or(board::NEVER) });
    look.board.towns.iter().map(|(s, line)| of(s, line)).collect()
}

/// From market to market: a town is heard of as soon as anybody on the way has it and tells it on. And
/// what the merchants have by the morning the whole market has within the week, and the paper when it is out.
fn from_market_to_market(k: &Knowing, look: &Look, t: TownId, late: &[Vec<f32>], made: &Made, line: &mut HearLine) {
    let size = look.board.towns.len();
    let edge = |u: usize, s: usize| k.edges.rows().get(u).and_then(|e| e.get(s)).copied().unwrap_or(f32::INFINITY);
    let alive: Vec<usize> = look.board.towns_alive().map(|x| x.0.index()).filter(|s| *s != t.index()).collect();
    let mut all: Vec<Vec<f32>> = Vec::with_capacity(LIVES);
    for direct in late {
        let mut days = direct.clone();
        let mut open = alive.clone();
        while let Some((at, &u)) = open.iter().enumerate().filter(|(_, s)| days[**s].is_finite()).min_by(|a, b| days[*a.1].total_cmp(&days[*b.1]).then(a.1.cmp(b.1))) {
            open.swap_remove(at);
            if days[u] as f64 > NO_NEWS { days[u] = f32::INFINITY; continue; }
            for s in &open { days[*s] = days[*s].min(days[u] + edge(u, *s)); }
        }
        all.push(days);
    }
    let first: Vec<f32> = (0..size).map(|s| all.iter().map(|d| d[s]).fold(f32::INFINITY, f32::min)).collect();
    let news = look.board.living.get(t).map_or(&[][..], |l| &l.news);
    let papers: Vec<(f64, &[ByYear<f32>; LIVES])> = news
        .iter()
        .filter(|(good, _)| look.facts.goods[*good].tells.is_some_and(|x| x.to_all && !x.by_wire))
        .map(|(good, hours)| (made.ways(look, t, *good).iter().map(|w| w.share * w.tells.waits_days).sum(), hours))
        .collect();
    let paper = |l: usize| {
        let of = papers.iter().map(|(waits, hours)| (*waits as f32, (1.0 - maths::exp(-hours[l].to_f64().0 / look.given(&READS_A_PAPER).max(1e-9))) as f32));
        of.max_by(|a, b| a.1.total_cmp(&b.1))
    };
    let market = look.given(&ROUND_THE_TOWN) as f32;
    for (l, days) in all.iter_mut().enumerate() {
        let paper = paper(l);
        for (days, first) in days.iter_mut().zip(&first) {
            *days = days.min(first + market);
            if let Some((waits, reads)) = paper && first + waits < *days { *days += (first + waits - *days) * reads; }
        }
    }
    for ear in &mut line.from {
        for (l, days) in all.iter().enumerate() { ear.days[l] = days[ear.town.index()]; }
        // Whoever has it sooner from a town between hears it there.
        let trades = LivesOn::Business as usize;
        if ear.days[trades] < 0.95 * late[trades][ear.town.index()] { ear.first = By::Passed; }
    }
    line.from.retain(|e| e.talk > 1e-4 || e.days.iter().any(|d| d.is_finite()));
    line.from.sort_by(|a, b| b.talk.total_cmp(&a.talk).then(a.town.cmp(&b.town)));
    // What the rest would have told is heard at home.
    line.from.truncate(LISTENS_TO);
}

/// The want for news and company, and how many hours of it are one unit (`facts/people/wants.toml`).
const NEWS: &str = "news_company";
const HOURS_IN_NEWS: f64 = 100.0;
