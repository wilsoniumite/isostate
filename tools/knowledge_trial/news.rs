//! Only the experiments install this module. The game state starts with news off.
use crate::{content::Content, mat::Mat, params::Params, state::State};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Policy {
    #[default]
    Game,
    Mirror,
    Carrier,
    Post,
    Wire,
    Prices,
    Skills,
    Reports,
    Reread,
    Local,
    Upgrade,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Topic {
    Price,
    Skill,
    Ground,
}

/// One origin's cumulative *own* observations. A newer issue replaces the older one.
type Log = [[u32; 2]; 7];

#[derive(Clone, Debug)]
struct Issue {
    prices: Mat,
    skills: Mat,
    logs: Vec<Log>,
}

#[derive(Clone, Debug, Default)]
struct Link {
    pending: VecDeque<(usize, usize)>,
    latest: Option<usize>,
    connected: bool,
    contacts: usize,
}

impl Link {
    fn advance(&mut self, now: usize, cost: f64, distance: f64, post: bool, wire: bool) {
        if !cost.is_finite() {
            *self = Self::default();
            return;
        }
        self.connected = true;
        if now % 12 == 0 {
            self.contacts = 0;
        }
        if wire || post || now % 3 == 0 {
            let delay = if wire {
                0
            } else if post {
                1
            } else {
                (cost / distance).ceil().clamp(1., 4.) as usize
            };
            self.pending.push_back((now, now + delay));
        }
        let was = self.latest;
        self.pending.retain(|&(date, due)| {
            if due > now {
                return true;
            }
            self.latest = self.latest.max(Some(date));
            false
        });
        // At most one meeting per month, even if editions arrive together.
        self.contacts += usize::from(was != self.latest);
    }
}

#[derive(Clone, Debug, Default)]
pub struct Readings {
    pub value: f64,
    pub wrong: f64,
    pub age_value: f64,
    pub crossed: usize,
    pub needed: usize,
    pub searches: usize,
    pub redirected: usize,
    pub hits: usize,
    pub gained: usize,
    pub missed: usize,
    pub old_sites: usize,
    pub coal: usize,
    pub ore: usize,
}

#[derive(Clone, Debug)]
struct Mineral {
    row: usize,
    known: Vec<bool>,
    // A retired lease can still have historical extraction in the warm-up.
    discovered: Vec<(usize, f64)>,
    coal: bool,
}

#[derive(Clone, Debug, Default)]
pub struct News {
    policy: Policy,
    towns: usize,
    elapsed: usize,
    issues: VecDeque<Issue>,
    links: Vec<Link>,
    logs: Vec<Log>,
    minerals: Vec<Mineral>,
    rock: Vec<usize>,
    surveyed: Vec<bool>,
    pub readings: Readings,
}

pub fn install(st: &mut State, c: &Content, policy: Policy) {
    let n = st.T_max;
    let mut news = News {
        policy,
        towns: n,
        links: vec![Link::default(); n * n],
        logs: vec![Log::default(); n],
        ..News::default()
    };
    if !matches!(policy, Policy::Game | Policy::Mirror) {
        let lf = st.world.landform.as_ref().unwrap();
        let ds = &lf.deposits;
        news.rock = (0..st.N)
            .map(|cell| {
                let mut count = [0; 7];
                for k in ds.nodes(cell, st.world.W) {
                    if lf.height[k] > 0. && lf.lake_id[k] == 0 {
                        count[lf.rock[k] as usize] += 1;
                    }
                }
                (0..7).max_by_key(|&r| count[r]).unwrap()
            })
            .collect();
        news.surveyed = vec![false; st.N];
        for (row, &s) in st.mine_sectors.iter().enumerate() {
            let coal = match c.sector_field[s].as_str() {
                "coal" => true,
                "ore" => false,
                _ => continue,
            };
            let deposit = if coal { &ds.coal } else { &ds.ore };
            let known = (0..st.N)
                .map(|cell| {
                    let idx = row * st.N + cell;
                    if st.mine_opened[idx] == 0 {
                        st.mine_promise[(row, cell)] = 0.;
                    }
                    st.mine_head[idx] >= 0 || ds.nodes(cell, st.world.W).any(|k| deposit.shows(k))
                })
                .collect();
            news.minerals.push(Mineral {
                row,
                known,
                discovered: vec![],
                coal,
            });
        }
        assert_eq!(news.minerals.len(), 2);
    }
    st.news = news;
}

pub fn exchange(st: &mut State, p: &Params) {
    if st.news.policy == Policy::Game {
        return;
    }
    let mut news = std::mem::take(&mut st.news);
    news.publish(st, p);
    if !news.minerals.is_empty() {
        news.survey(st);
    }
    st.news = news;
}

impl News {
    fn wire(&self) -> bool {
        matches!(self.policy, Policy::Wire | Policy::Mirror)
            || self.policy == Policy::Upgrade && self.elapsed > 120
    }
    fn publish(&mut self, st: &State, p: &Params) {
        let now = self.elapsed;
        self.elapsed += 1;
        let wire = self.wire();
        self.issues.push_back(Issue {
            prices: st.price.clone(),
            skills: st.know.clone(),
            logs: self.logs.clone(),
        });
        // Maximum delay of four months plus two months between issues.
        if self.issues.len() > 7 {
            self.issues.pop_front();
        }
        for i in 0..self.towns {
            for j in 0..self.towns {
                if i == j {
                    continue;
                }
                let dist = if st.town_active[i] && st.town_active[j] {
                    st.town_cost[(i, j)]
                } else {
                    f64::INFINITY
                };
                self.links[i * self.towns + j].advance(
                    now,
                    dist,
                    p.diffusion_dist,
                    self.policy == Policy::Post,
                    wire,
                );
            }
        }
    }

    /// The one read path for all three decisions. The topic-specific arms isolate
    /// individual effects by letting just one reader see today's issue.
    fn read(&self, receiver: usize, origin: usize, topic: Topic) -> Option<(&Issue, usize, usize)> {
        let link = &self.links[receiver * self.towns + origin];
        if !link.connected {
            return None;
        }
        use Policy::*;
        if matches!((self.policy, topic), (Local, Topic::Ground)) {
            return None;
        }
        if matches!(
            (self.policy, topic),
            (Prices, Topic::Price) | (Skills, Topic::Skill) | (Reports, Topic::Ground)
        ) {
            return Some((self.issues.back().unwrap(), 0, 12));
        }
        let age = self.elapsed - 1 - link.latest?;
        Some((
            &self.issues[self.issues.len() - 1 - age],
            age,
            link.contacts,
        ))
    }
    pub fn price(&self, i: usize, j: usize, g: usize, current: f64) -> Option<f64> {
        if self.policy == Policy::Game || i == j {
            return Some(current);
        }
        self.read(i, j, Topic::Price)
            .map(|(issue, _, _)| issue.prices[(j, g)])
    }
    pub fn observe(
        &mut self,
        towns: &[usize],
        goods: &[usize],
        ng: usize,
        qt: &[f64],
        tau: &[f64],
        p: &Mat,
    ) {
        for (a, &i) in towns.iter().enumerate() {
            for (b, &j) in towns.iter().enumerate() {
                let age = if self.policy == Policy::Game {
                    Some(0)
                } else {
                    self.read(i, j, Topic::Price).map(|x| x.1)
                };
                for &g in goods {
                    let k = (a * towns.len() + b) * ng + g;
                    if qt[k] <= 0. {
                        continue;
                    }
                    let value = qt[k] * p[(i, g)];
                    self.readings.value += value;
                    self.readings.age_value += value * age.unwrap() as f64;
                    if p[(j, g)] - p[(i, g)] - tau[k] <= 0. {
                        self.readings.wrong += value;
                    }
                }
            }
        }
    }

    // December closes after discovery. A zero-delay reader can see this year's announcements.
    pub fn announcements(&mut self, k: &Mat) {
        if let Some(issue) = self.issues.back_mut() {
            issue.skills = k.clone();
        }
    }
    pub fn skill(&self, i: usize, j: usize, t: usize, current: f64) -> f64 {
        if self.policy == Policy::Game || i == j {
            return current;
        }
        self.read(i, j, Topic::Skill)
            .map_or(0., |(issue, _, meetings)| {
                let exposure = if self.policy == Policy::Reread {
                    1.
                } else {
                    meetings as f64 / 12.
                };
                issue.skills[(j, t)] * exposure
            })
    }

    pub fn proved(&self, row: usize, cell: usize) -> bool {
        self.minerals
            .iter()
            .find(|m| m.row == row)
            .is_none_or(|m| m.known[cell])
    }
    pub fn workings(&self, st: &State) -> (usize, usize) {
        let (mut leased, mut dug) = (0, 0);
        for m in &self.minerals {
            for &(cell, at_find) in &m.discovered {
                leased += usize::from(st.mine_head[m.row * st.N + cell] >= 0);
                dug += usize::from(st.mine_dug[(m.row, cell)] > at_find);
            }
        }
        (leased, dug)
    }

    fn survey(&mut self, st: &State) {
        let mut pooled = self.logs.clone();
        for (i, total) in pooled.iter_mut().enumerate() {
            if !st.town_active[i] {
                continue;
            }
            for j in 0..self.towns {
                if let Some((issue, _, _)) = self.read(i, j, Topic::Ground) {
                    for (dst, src) in total.iter_mut().zip(issue.logs[j]) {
                        dst[0] += src[0];
                        dst[1] += src[1];
                    }
                }
            }
        }
        // Rank once with incoming reports and once without, on the very same ground.
        let mut picks = vec![[(0., 0); 2]; self.towns];
        for cell in 0..st.N {
            if st.catch[cell] < 0
                || !st.world.land[cell]
                || st.urban[cell]
                || self.surveyed[cell]
                || self.minerals.iter().all(|m| m.known[cell])
            {
                continue;
            }
            let i = st.catch[cell] as usize;
            if !st.town_active[i] {
                continue;
            }
            let r = self.rock[cell];
            for (slot, [tests, hits]) in [pooled[i][r], self.logs[i][r]].into_iter().enumerate() {
                let score = (1. + hits as f64) / (2. + tests as f64) / (1. + st.dcatch[cell] / 10.);
                if score > picks[i][slot].0 {
                    picks[i][slot] = (score, cell);
                }
            }
        }
        let ds = &st.world.landform.as_ref().unwrap().deposits;
        for (i, [(score, cell), (_, own)]) in picks.into_iter().enumerate() {
            if score <= 0. {
                continue;
            }
            assert!(!self.surveyed[cell]);
            self.surveyed[cell] = true;
            self.readings.searches += 1;
            self.readings.redirected += usize::from(cell != own);
            // Both choices are locked in. Price the alternative without adding
            // it to the log, reserving the square or revealing anything to miners.
            let mut local_hit = false;
            let mut hit = false;
            for m in &mut self.minerals {
                let (d, field) = if m.coal {
                    (&ds.coal, &st.world.coal)
                } else {
                    (&ds.ore, &st.world.ore)
                };
                let test = |c: usize| {
                    !m.known[c]
                        && field[c] > 0.
                        && ds
                            .nodes(c, st.world.W)
                            .any(|k| d.holds(k) && d.top_m[k] <= 150.)
                };
                local_hit |= test(own);
                if test(cell) {
                    m.known[cell] = true;
                    let at_find = st.mine_dug[(m.row, cell)];
                    self.readings.old_sites += usize::from(at_find > 0.);
                    m.discovered.push((cell, at_find));
                    if m.coal {
                        self.readings.coal += 1;
                    } else {
                        self.readings.ore += 1;
                    }
                    hit = true;
                }
            }
            let counts = &mut self.logs[i][self.rock[cell]];
            counts[0] += 1;
            counts[1] += u32::from(hit);
            self.readings.hits += usize::from(hit);
            self.readings.gained += usize::from(hit && !local_hit);
            self.readings.missed += usize::from(!hit && local_hit);
            assert!(cell != own || hit == local_hit);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn towns(policy: Policy) -> (State, Params, News) {
        let st = State {
            T_max: 2,
            town_active: vec![true, true],
            town_cost: Mat::zeros(2, 2),
            price: Mat::zeros(2, 1),
            know: Mat::zeros(2, 1),
            ..State::default()
        };
        let mut news = News {
            policy,
            towns: 2,
            links: vec![Link::default(); 4],
            logs: vec![Log::default(); 2],
            ..News::default()
        };
        news.logs[1][0] = [4, 1];
        (st, Params::default(), news)
    }

    #[test]
    fn arrival_is_shared_and_never_uses_future_values() {
        let (mut st, p, mut n) = towns(Policy::Post);
        st.price[(1, 0)] = 7.;
        st.know[(1, 0)] = 0.5;
        n.publish(&st, &p);
        assert!(n.price(0, 1, 0, 9.).is_none());
        assert_eq!(n.price(1, 1, 0, 7.), Some(7.));
        assert_eq!(n.skill(0, 1, 0, 0.5), 0.);
        assert!(n.read(0, 1, Topic::Ground).is_none());
        n.logs[1][0] = [5, 2];
        st.price[(1, 0)] = 9.;
        st.know[(1, 0)] = 0.75;
        n.publish(&st, &p);
        assert_eq!(n.price(0, 1, 0, 9.), Some(7.));
        assert_eq!(n.skill(0, 1, 0, 0.75), 0.5 / 12.);
        assert_eq!(n.read(0, 1, Topic::Ground).unwrap().0.logs[1][0], [4, 1]);
        for _ in 0..15 {
            n.publish(&st, &p);
        }
        assert_eq!(n.read(0, 1, Topic::Ground).unwrap().0.logs[1][0], [5, 2]);
        assert_eq!(n.issues.len(), 7);
    }

    #[test]
    fn unreachable_towns_do_not_send_or_retain_orders() {
        let (mut st, p, mut n) = towns(Policy::Wire);
        n.publish(&st, &p);
        assert!(n.read(0, 1, Topic::Ground).is_some());
        st.town_cost[(0, 1)] = f64::INFINITY;
        n.publish(&st, &p);
        for topic in [Topic::Price, Topic::Skill, Topic::Ground] {
            assert!(n.read(0, 1, topic).is_none());
        }
        assert!(n.read(1, 0, Topic::Price).is_some());
    }

    #[test]
    fn a_faster_edition_overtakes_a_slow_one() {
        let mut link = Link::default();
        for now in 0..=4 {
            link.advance(now, 400., 35., false, now == 3);
        }
        assert_eq!(link.latest, Some(3));
        assert_eq!(link.contacts, 1);
        assert!(link.pending.is_empty());
    }

    #[test]
    fn a_same_day_announcement_reaches_only_instant_readers() {
        for policy in [Policy::Wire, Policy::Post] {
            let (mut st, p, mut n) = towns(policy);
            for _ in 0..12 {
                n.publish(&st, &p);
            }
            st.know[(1, 0)] = 0.25;
            n.announcements(&st.know);
            assert_eq!(
                n.skill(0, 1, 0, 0.25),
                if policy == Policy::Wire { 0.25 } else { 0. }
            );
        }
    }

    #[test]
    fn a_mine_cannot_bid_on_concealed_ground() {
        let n = News {
            minerals: vec![Mineral {
                row: 2,
                known: vec![false, true],
                discovered: vec![],
                coal: true,
            }],
            ..News::default()
        };
        assert!(!n.proved(2, 0));
        assert!(n.proved(2, 1));
        assert!(n.proved(3, 0));
    }

    #[test]
    fn earlier_extraction_does_not_count_as_new_output() {
        let n = News {
            minerals: vec![Mineral {
                row: 0,
                known: vec![true],
                discovered: vec![(0, 42.)],
                coal: true,
            }],
            ..News::default()
        };
        let mut st = State {
            N: 1,
            mine_dug: Mat::zeros(1, 1),
            mine_head: vec![0],
            ..State::default()
        };
        st.mine_dug[(0, 0)] = 42.;
        assert_eq!(n.workings(&st), (1, 0));
        st.mine_dug[(0, 0)] += 0.5;
        assert_eq!(n.workings(&st), (1, 1));
    }
}
