//! Towns that hang on one wire or pipe are one market for what goes through it
//! (`TREATIES.md`, 14), and all towns are one for what is sent out to everybody: a broadcast,
//! an hour of a computer that stands somewhere else (`Travels::Signal`).
//!
//! Nobody carts electricity. A power station sells into the wire, and whoever is on the
//! wire buys from it, in whichever town. So the asks and bids of all joined towns stand at
//! one stall, and one price comes of it.
//!
//! **What the wire is paid.** Its owner asks a toll for each load and kilometre. Nobody can
//! say through which wire one's own current came, so all sellers on a net pay the same for
//! each measure sold, near or far, as on real nets. They know about how much that is from
//! what passed in the last month, and ask so much more. When the market is over, what went
//! through each stretch is known, the tolls are added up and shared out among the sellers.
//!
//! **What the wire keeps** is lost, and every buyer gets less by the same share. What a
//! buyer hears of is what arrived.
//!
//! **Which way it goes.** Of several ways round only the shortest is used: the net is taken
//! for a tree. Then what goes through a stretch is simply what the towns behind it have too
//! much or too little.

use crate::market_day::{Coins, Hall, Square, Stalls};
use crate::wares::{Figures, Flow, Met};
use base::*;
use board::{Look, TradeDone};
use books::{BookAct, BookDone, Books, Why};
use facts::{Catalogue, Medium, Travels};
use market::{Ask, Bid};
use std::collections::VecDeque;
use ways::{NodeWhat, WayAct, Ways};

/// Towns joined by standing links, and the tree they hang on.
pub(crate) struct Net {
    travels: Travels,
    /// Sorted, each with its place in the tree.
    towns: Vec<(TownId, usize)>,
    /// From the outermost to the root.
    steps: Vec<Step>,
    places: usize,
}

/// From one place of the tree to the one before it on the way to the root.
struct Step {
    at: usize,
    to: usize,
    /// The link between, and whether going to the root is going from its first end to its
    /// second. None within a town.
    link: Option<(LinkId, bool)>,
}

/// One ware that meets today in several towns of one net.
pub(crate) struct Joint {
    pub net: usize,
    pub ware: WareId,
    pub towns: Vec<TownId>,
    good: GoodId,
}

/// Every wire and pipe that stands. Read from the list of links as it grows, so that the
/// thousands of roads are not gone through every day.
#[derive(Clone, Debug, Default)]
pub(crate) struct Lines { read_to: usize, links: Vec<LinkId> }

fn through(all: &Catalogue, kind: WayKindId) -> Option<Travels> {
    match all.way_kinds.get(kind)?.medium {
        Medium::Wire => Some(Travels::Wire),
        Medium::Pipe => Some(Travels::Pipe),
        _ => None,
    }
}

/// The town that a wire serves where it ends: the one whose middle it is, or in which the
/// ground there sells what it bears.
fn town_at(look: &Look, node: NodeId) -> Option<TownId> {
    let node = look.ways.nodes.get(node)?;
    let town = match node.what {
        NodeWhat::Town(town) => Some(town),
        _ => look.land.tract_at(node.at).and_then(|t| look.board.tracts.get(t)).and_then(|t| t.market),
    }?;
    look.board.towns.get(town).filter(|t| t.gone.is_none()).map(|_| town)
}

fn root(up: &mut [usize], mut at: usize) -> usize {
    while up[at] != at {
        up[at] = up[up[at]];
        at = up[at];
    }
    at
}

impl Lines {
    pub fn nets(&mut self, look: &Look) -> Vec<Net> {
        let links = &look.ways.links;
        self.links.extend((self.read_to..links.len()).map(LinkId::new).filter(|id| through(look.facts, links[*id].kind).is_some()));
        self.read_to = links.len();
        self.links.retain(|id| links[*id].closed.is_none());
        let mut nets = Vec::new();
        for travels in [Travels::Wire, Travels::Pipe] {
            let mine: Vec<LinkId> = self.links.iter().copied().filter(|id| through(look.facts, links[*id].kind) == Some(travels)).collect();
            if !mine.is_empty() {
                nets_of(look, travels, &mine, &mut nets);
            }
        }
        // What is sent out to everybody asks for no line: the whole region hangs on it, nobody
        // is paid for the way and nothing is lost on it.
        let towns: Vec<(TownId, usize)> = look.board.towns_alive().enumerate().map(|(n, (town, _))| (town, n)).collect();
        if towns.len() > 1 {
            nets.push(Net { travels: Travels::Signal, places: towns.len(), towns, steps: Vec::new() });
        }
        nets
    }
}

fn nets_of(look: &Look, travels: Travels, links: &[LinkId], nets: &mut Vec<Net>) {
    // Places of the tree: first the ends of the links, then the towns.
    let mut nodes: Vec<NodeId> = links.iter().flat_map(|id| look.ways.links[*id].ends).collect();
    nodes.sort_unstable();
    nodes.dedup();
    let towns_of: Vec<Option<TownId>> = nodes.iter().map(|n| town_at(look, *n)).collect();
    let mut towns: Vec<TownId> = towns_of.iter().copied().flatten().collect();
    towns.sort_unstable();
    towns.dedup();
    if towns.len() < 2 {
        return;
    }
    let places = nodes.len() + towns.len();
    let node_at = |n: NodeId| nodes.binary_search(&n).unwrap_or(0);
    let town_at = |t: TownId| nodes.len() + towns.binary_search(&t).unwrap_or(0);

    let mut pairs: Vec<(f64, usize, usize, Option<LinkId>)> = Vec::with_capacity(links.len() + nodes.len());
    for id in links {
        let link = &look.ways.links[*id];
        pairs.push((link.length_m, node_at(link.ends[0]), node_at(link.ends[1]), Some(*id)));
    }
    for (n, town) in towns_of.iter().enumerate() {
        if let Some(town) = town {
            pairs.push((0.0, n, town_at(*town), None));
        }
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.3, a.1, a.2).cmp(&(b.3, b.1, b.2))));

    // The shortest tree that joins whatever can be joined.
    let mut up: Vec<usize> = (0..places).collect();
    let mut beside: Vec<Vec<(usize, Option<(LinkId, bool)>)>> = vec![Vec::new(); places];
    for (_, a, b, link) in pairs {
        let (x, y) = (root(&mut up, a), root(&mut up, b));
        if x != y {
            up[x] = y;
            // Seen from the far end: how one comes back to this one.
            beside[a].push((b, link.map(|l| (l, false))));
            beside[b].push((a, link.map(|l| (l, true))));
        }
    }

    let mut seen = vec![false; places];
    for first in nodes.len()..places {
        if seen[first] {
            continue;
        }
        seen[first] = true;
        let mut net = Net { travels, towns: Vec::new(), steps: Vec::new(), places };
        let mut next = VecDeque::from([first]);
        while let Some(at) = next.pop_front() {
            if at >= nodes.len() {
                net.towns.push((towns[at - nodes.len()], at));
            }
            for (other, back) in &beside[at] {
                if !seen[*other] {
                    seen[*other] = true;
                    net.steps.push(Step { at: *other, to: at, link: *back });
                    next.push_back(*other);
                }
            }
        }
        if net.towns.len() > 1 {
            net.towns.sort_unstable();
            net.steps.reverse();
            nets.push(net);
        }
    }
}

/// What meets today in more than one town of a net.
pub(crate) fn meeting_today(nets: &[Net], stalls: &Stalls, all: &Catalogue, day: Day) -> Vec<Joint> {
    let mut out = Vec::new();
    for (n, net) in nets.iter().enumerate() {
        for (good, _) in all.goods.iter().filter(|(_, g)| g.travels == net.travels) {
            let ware = all.find.good_ware[good];
            let towns: Vec<TownId> = net.towns.iter().map(|t| t.0).filter(|t| stalls.meets(*t, ware, day)).collect();
            if towns.len() > 1 {
                out.push(Joint { net: n, ware, towns, good });
            }
        }
    }
    out
}

/// Tonnes that a measure stands for on its way. What weighs nothing counts as one.
fn weighs(all: &Catalogue, good: GoodId) -> f64 {
    let t = all.goods[good].weight_t;
    if t > 0.0 { t } else { 1.0 }
}

/// Measures of a good that a kind of way keeps of each tonne in each kilometre.
fn keeps(sq: &Square, kind: WayKindId, good: GoodId) -> f64 {
    let Some(way) = sq.facts.way_kinds.get(kind) else { return 0.0 };
    let now = sq.board.rates.by_kind.get(kind).map_or(0, |r| r.carrier as usize);
    let Some(c) = way.carriers.get(now).or_else(|| way.carriers.first()).filter(|c| c.carries_t > 0.0) else { return 0.0 };
    c.burns.iter().find(|b| b.0 == good).map_or(0.0, |b| b.1.max(0.0) / c.carries_t)
}

impl Net {
    fn seat(&self, town: TownId) -> Option<usize> { self.towns.binary_search_by_key(&town, |t| t.0).ok().map(|n| self.towns[n].1) }

    /// Pounds of toll for each tonne sold on this net, by the last month.
    fn usual_toll(&self, sq: &Square, ways: &Ways) -> f64 {
        let a_day: f64 = self
            .steps
            .iter()
            .filter_map(|s| ways.links.get(s.link?.0))
            .map(|l| (l.tonnes[0] + l.tonnes[1]) as f64 * l.toll[0].to_f64() * l.length_m / 1000.0)
            .sum();
        let mut tonnes = 0.0;
        for (good, _) in sq.facts.goods.iter().filter(|(_, g)| g.travels == self.travels) {
            let ware = sq.facts.find.good_ware[good];
            for (town, _) in &self.towns {
                let line = &sq.board.wares[(*town, ware)];
                tonnes += (line.sold - line.went).at_least_none().to_f64() * weighs(sq.facts, good) / 30.0;
            }
        }
        if tonnes > 0.0 { a_day / tonnes } else { 0.0 }
    }
}

/// How much of a list stands at a price or above it, as far as the coin goes; all of it where
/// there was no price.
fn wanted(bid: &Bid, price: Option<Price>) -> f64 {
    let much: Amount = bid.steps.iter().filter(|s| price.is_none_or(|p| s.0 >= p)).map(|s| s.1.at_least_none()).sum();
    price.map_or(much, |p| much.min(p.buys(bid.spend))).to_f64()
}

/// What each town wanted at a price beyond what it got, as shares of what all of them did.
fn without(bids: &[Bid], bids_in: &[usize], price: Option<Price>, bought: &[Amount]) -> Vec<f64> {
    let mut out = vec![0.0f64; bought.len()];
    for (bid, n) in bids.iter().zip(bids_in) {
        out[*n] += wanted(bid, price);
    }
    for (w, b) in out.iter_mut().zip(bought) {
        *w = (*w - b.to_f64()).max(0.0);
    }
    let all: f64 = out.iter().sum();
    if all > 0.0 {
        out.iter_mut().for_each(|w| *w /= all);
    }
    out
}

/// One stall for all towns of a net. The books are written to directly, because a desk
/// serves one town only.
pub(crate) fn hold(j: &Joint, net: &Net, halls: &mut [Hall], sq: &Square, books: &mut Books, ways: &mut Ways, figures: &mut Figures) {
    let (day, good, ware, many) = (sq.day, j.good, j.ware, j.towns.len());
    // Whoever brings a slip may name a store that never was.
    let stands_in = |books: &Books, store: StoreId, town: TownId| books.get_store(store).is_some_and(|s| !s.closed && s.town == town);
    let weight = weighs(sq.facts, good);
    let stamp = Price::from_f64(net.usual_toll(sq, ways) * weight);

    let (mut asks, mut bids): (Vec<Ask>, Vec<Bid>) = (Vec::new(), Vec::new());
    // In which of the towns each of them stands.
    let (mut asks_in, mut bids_in): (Vec<usize>, Vec<usize>) = (Vec::new(), Vec::new());
    for (n, town) in j.towns.iter().enumerate() {
        for mut ask in sq.asks_for(*town, ware) {
            let Some(store) = ask.store.filter(|s| stands_in(books, *s, *town)) else { continue };
            let before: Amount = asks.iter().filter(|a| a.store == ask.store).map(|a| a.amount).sum();
            ask.amount = ask.amount.min(books.has(store, good) - before);
            if ask.amount.is_some() {
                ask.least = Price(ask.least.0.saturating_add(stamp.0));
                asks.push(ask);
                asks_in.push(n);
            }
        }
        for mut bid in sq.bids_for(*town, ware) {
            if !bid.store.is_some_and(|s| stands_in(books, s, *town)) {
                continue;
            }
            bid.spend = bid.spend.min(books.can_pay(bid.purse));
            bids.push(bid);
            bids_in.push(n);
        }
    }

    let first = sq.board.towns[j.towns[0]].key;
    let meeting = crate::market_day::meet(sq.facts, facts::Ware::Good(good), &asks, &bids, Default::default(), sq.luck.who(first).who(sq.facts.ware_key(ware)).why("market"));
    let (mut sold, mut bought) = (vec![Amount::NONE; many], vec![Amount::NONE; many]);
    let mut sales: Vec<(usize, usize, Amount, Coin)> = Vec::with_capacity(meeting.trades.len());
    for t in &meeting.trades {
        let (ask, bid) = (&asks[t.ask], &bids[t.bid]);
        let (Some(from), Some(to)) = (ask.store, bid.store) else { continue };
        let mut moved = shift(books, from, to, good, t.amount, day);
        let costs = t.price.of(moved);
        let paid = pay(books, bid.purse, ask.purse, costs, Why::Bought(ware), day);
        if paid < costs {
            let worth = t.price.buys(paid).min(moved);
            shift(books, to, from, good, moved - worth, day);
            moved = worth;
        }
        if moved.is_some() {
            sold[asks_in[t.ask]] += moved;
            bought[bids_in[t.bid]] += moved;
            sales.push((t.ask, t.bid, moved, paid));
        }
    }

    // What goes through each stretch, what it asks and what it keeps.
    let mut over = vec![0.0f64; net.places];
    for (n, town) in j.towns.iter().enumerate() {
        if let Some(seat) = net.seat(*town) {
            over[seat] = (sold[n] - bought[n]).to_f64() * weight;
        }
    }
    let mut lost = 0.0;
    let mut tolls: Vec<(Party, f64)> = Vec::new();
    for step in &net.steps {
        let flow = over[step.at];
        over[step.to] += flow;
        let Some((id, to_root)) = step.link else { continue };
        let Some(link) = ways.links.get(id).filter(|_| flow != 0.0) else { continue };
        let tonne_km = flow.abs() * link.length_m / 1000.0;
        lost += keeps(sq, link.kind, good) * tonne_km;
        let toll = link.toll[0].to_f64() * tonne_km;
        if toll > 0.0 && link.owner != Party::Nobody {
            match tolls.iter_mut().find(|t| t.0 == link.owner) {
                Some(t) => t.1 += toll,
                None => tolls.push((link.owner, toll)),
            }
        }
        // A link that is gone since this morning refuses, and nothing is lost by it.
        let _ = ways.act(WayAct::Pass { link: id, forth: (flow > 0.0) == to_root, tonnes: flow.abs() as f32, people: 0.0, near: false }, day);
    }

    let all: f64 = sales.iter().map(|s| s.2.to_f64()).sum();
    let share = if all > 0.0 { (lost / all).min(1.0) } else { 0.0 };
    let mut coins = Coins::default();
    let mut by_ask = vec![0.0f64; asks.len()];
    for (a, b, moved, paid) in sales {
        let (ask, bid, town) = (&asks[a], &bids[b], j.towns[bids_in[b]]);
        by_ask[a] += moved.to_f64();
        let gone = moved.share(share);
        if let Some(store) = bid.store.filter(|_| gone.is_some()) {
            books.act(BookAct::Run { store, takes: vec![(good, gone)], gives: Vec::new(), why: Why::Lost, rest: books::Rest::Usual }, day);
            figures.flow(town, good, Flow::Used, gone.0);
        }
        let hall = &mut halls[town.index()];
        hall.trades.push(TradeDone { town, ware, buyer: bid.who, seller: ask.who, amount: moved - gone, coin: paid, later: Coin::NONE, deal: None });
        hall.paid(ask.who, ask.purse, bid.who, Why::Bought(ware), paid, sq.crowd, &mut coins);
    }
    for (owner, toll) in tolls {
        let Some(purse) = books.purses_of(owner).first().copied() else { continue };
        for (a, much) in by_ask.iter().enumerate().filter(|(a, much)| **much > 0.0 && asks[*a].who != owner) {
            let paid = pay(books, asks[a].purse, purse, Coin::from_f64(toll * much / all), Why::Toll, day);
            let hall = &mut halls[j.towns[asks_in[a]].index()];
            hall.paid(owner, purse, asks[a].who, Why::Toll, paid, sq.crowd, &mut coins);
        }
    }
    halls[j.towns[0].index()].coin.append(&mut coins.0);

    // Each town's own line: what was sold or bought there, whichever is more, as if a
    // merchant had brought or fetched the difference. What was lacking is shared out by who
    // went without it, and at the old cost those are more than at the price it came to: the
    // old cost is what the dearest of the sellers asks who sold.
    let cost = meeting.trades.iter().map(|t| asks[t.ask].least).max();
    let (at_price, at_cost) = (without(&bids, &bids_in, meeting.price, &bought), without(&bids, &bids_in, cost, &bought));
    for (n, town) in j.towns.iter().enumerate() {
        let more = sold[n] - bought[n];
        figures.flow(*town, good, if more.0 > 0 { Flow::Went } else { Flow::Came }, more.0.abs());
        halls[town.index()].met.push((
            ware,
            Met {
                price: meeting.price,
                sold: sold[n].max(bought[n]),
                unmet: meeting.unmet.share(at_price[n]),
                // What travels by a wire or a pipe lies nowhere.
                kept: Amount::NONE,
                to_keep: Amount::NONE,
                short: meeting.short.share(at_cost[n]),
                offered: asks.iter().zip(&asks_in).filter(|(_, at)| **at == n).map(|(a, _)| a.amount).sum(),
                next: meeting.next,
                turned_away: meeting.turned_away,
                ..Met::default()
            }
            .all_used(),
        ));
    }
}

fn shift(books: &mut Books, from: StoreId, to: StoreId, good: GoodId, most: Amount, day: Day) -> Amount {
    match books.act(BookAct::Move { from, to, good, most, why: Why::Sold }, day) {
        BookDone::Moved(amount) => amount,
        _ => Amount::NONE,
    }
}

fn pay(books: &mut Books, from: PurseId, to: PurseId, most: Coin, why: Why, day: Day) -> Coin {
    match books.act(BookAct::Pay { from, to, most, why }, day) {
        BookDone::Paid(coin) => coin,
        _ => Coin::NONE,
    }
}
