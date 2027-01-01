//! How a region begins (design page 15).
//!
//! The land is cut, and `towns` says where the towns of the old country stand. Then one plan is
//! worked out for its first day, with the prices that belong to it (`think_out`), and the parts open
//! to that. After it the region lives for some years unseen, if it is asked to, until its own rules
//! have put right what the plan has wrong.
//!
//! The day on which it is laid out is no day like others: nobody acts and no market meets.
//! What the parts ask for as they open (purses, streets, the first churches) is carried out
//! and heard, and the board is written for the first time. An old country is a going concern, so
//! its evening goes on until purses are full, houses have owners and tenants, and everybody is
//! at work for whom the plan has a place (`standing`, `TREATIES.md`, 112).

use crate::given::OPEN_SEA;
use crate::laid::{lay_quays_of_old, lay_ways_since};
use crate::standing::standing_jobs;
use crate::usual::OldYear;
use crate::{Drawn, Eve, Evening, LetGo, Waiting};
use base::*;
use board::{Beginning, Board, Opening};
use facts::{Catalogue, Ware};
use land::Land;
use planet::{Planet, Region};
use std::sync::Arc;
use ways::Ways;

/// How far along each piece of the work is when it begins. Only for the bar on the screen: about how
/// the time divided over a whole region of fourteen towns, on ten threads.
const CUTTING: f32 = 0.0;
const WATER: f32 = 0.29;
const PLANNING: f32 = 0.30;
const PRICES: f32 = 0.46;
const OPENING: f32 = 0.93;

/// How often households, makers and farmers are asked at the most what they would use and grow, and how far what is wanted goes to the last answer.
///
/// It ends when it first stands still: while every farmer was asked once ([`fields::ASKED`] rounds) all that comes off the land was grown to a seventh as it was wanted, by worth, and
/// nothing else moved by more than a twentieth. Mostly that is after some thirty rounds, and it stays there: after a hundred more the cool country and planet 3 had the same fields under
/// the plough within five in a hundred, and corn at the same price within a tenth.
const TRIED: usize = 80;
const STILL: f64 = 0.15;
const CLOSE: f64 = 0.05;
/// And where there is nothing to search for, since prices were brought along: until who does what and who buys what agree.
const LANDED: usize = 12;
const LAST: f64 = 0.6;
/// How far the price of something of which there is only so much goes at once to where as much of
/// it is wanted as there is; half as far each time that it went too far, and a little farther again when it did not go far enough.
const SCARCE: f64 = 0.5;
const TOO_FAR: f64 = 0.5;
const NOT_YET: f64 = 1.2;
/// And never less far than this: what has once swung may have a long way to go when others have moved.
const A_LITTLE: f64 = 0.03;
/// And no price moves by more than about a fifth from one round to the next: with a pace of a half alone the first rounds threw barley from 300 hours a tonne to
/// 3,000 and back to 200, and the ground went over with it each time.
const AT_ONCE: f64 = 0.2;
/// So many rounds running the ground has borne less than one measure for so many that were wanted, while the price climbed to some
/// hundred times what it had been: then nobody here lives by having it.
const IN_VAIN: u32 = 5;
const FOR_ONE: f64 = 100.0;
/// How far what corn costs more in one town than in another goes at once to where each town has what it eats.
const APART: f64 = 0.3;
/// How often the year goes round its ring each time that prices have moved, and how often all of it is done once more when they stand. When it went round three times it had not
/// yet heard what they mean: prices came to rest beside a year that went on moving, and in the end a fifth more was asked of the land of the cool country than it gave.
const CLOSES: usize = 10;
const CLOSED: usize = 3;

/// Whoever waits, and what they are told.
struct Told<'a> { waiting: &'a dyn Waiting }

impl Told<'_> {
    /// Says what comes next, and how far along the laying out is. An error if nobody waits any more.
    fn laying(&self, said: Said, share: f32) -> Result<(), LetGo> {
        if self.waiting.stop() { return Err(LetGo); }
        self.waiting.stage(said, share);
        Ok(())
    }
}

/// Cuts the land, draws the old country, thinks its first day out and lays it out. `W` lives on from there.
pub fn begin<W: Evening>(planet: &Planet, region: &Region, facts: Arc<Catalogue>, beginning: &Beginning, givens: Givens, waiting: &dyn Waiting) -> Result<W, LetGo> {
    // The day before the first that is lived.
    let day = beginning.eve();
    let told = Told { waiting };

    told.laying(Said::new("world.begin.cutting"), CUTTING)?;
    let land = { let _step = watch!("land cut"); Land::cut(planet, region, &facts) };
    told.laying(Said::new("world.begin.water"), WATER)?;
    let ways = {
        let _step = watch!("water ways");
        let mut ways = Ways::from_water(&land, &facts);
        ways.widen_sea(&land, givens.get(&OPEN_SEA));
        ways
    };
    told.laying(Said::new("world.begin.planning"), PLANNING)?;
    let chance = Chance::new(beginning.seed);
    let drawn = watch!("old country drawn");
    let mut opening = towns::plan(&land, &ways, &facts, &givens, beginning, chance);
    if beginning.is_later() { told.laying(Said::new("world.begin.between").with(Arg::Year(beginning.as_of())), PLANNING)?; }
    let (harvest, peopled) = crate::between::lived(&land, &facts, &givens, &mut opening, chance);
    // Whoever lands on empty land in a later year begins there as others did before him.
    let later = beginning.is_later() && beginning.start != board::Start::NewLand;
    if later {
        towns::later(&land, &facts, &givens, chance, &mut opening);
        towns::settle_later(&land, &facts, &givens, &harvest, chance, first_guess(&givens, beginning.as_of()), &[], &mut opening);
    }
    drop(drawn);

    let towns = opening.towns.len();
    let mut world = W::of(Drawn {
        seed: beginning.seed,
        day,
        board: Board {
            // As if it had been written last night, though there is little on it yet.
            day: day - 1i32,
            wares: Cross::new(towns, facts.wares.len()),
            costs: Cross::new(towns, facts.goods.len()),
            ..Board::default()
        },
        facts,
        givens,
        land,
        ways,
    });
    let mut eve = world.eve();
    // While the first day is being thought out its towns stand on the board already, with what is
    // known in them, so that everybody's sums are those of later days.
    eve.board.towns = Table::from_vec(towns::lines(&eve.land, &opening));
    eve.what_is_known(&opening);
    // The mint stood long before the first day, and its price is known to everybody who has silver or thinks of digging some.
    if beginning.start != board::Start::NewLand { eve.board.treasury.mint = state::mints(&eve.givens, &eve.facts); }
    eve.dig_of_old(&mut opening);
    if later {
        // How many hands the land needs is known only when the year has been thought through once, and
        // so is how many live in towns. Through to its end: while the fields do not feed the country yet they
        // need hardly a hand, and everybody would be sent to town. Then the towns are drawn, and the plan goes on
        // for those from where it stood.
        let half = maths::lerp(PRICES as f64, OPENING as f64, 0.4) as f32;
        let found = eve.think_out(&mut opening, &peopled, None, [PRICES, half], &told)?;
        told.laying(Said::new("world.begin.moving"), half)?;
        // How dangerous life is there is known only now, and with it how many people the years between have left.
        opening.past.people = peopled.with(&eve.givens, found.danger).1;
        let (in_towns, pits) = eve.who_goes_to_town(&opening);
        towns::settle_later(&eve.land, &eve.facts, &eve.givens, &harvest, chance, in_towns, &pits, &mut opening);
        eve.board.towns = Table::from_vec(towns::lines(&eve.land, &opening));
        eve.draw_towns(&mut opening);
        // By now it is known what a house costs, and so what a room lets for. The rest of the plan is made for those rents.
        eve.rooms_let_for(&opening);
        eve.think_out(&mut opening, &peopled, Some(found), [half, OPENING], &told)?;
    } else {
        eve.draw_towns(&mut opening);
        eve.think_out(&mut opening, &peopled, None, [PRICES, OPENING], &told)?;
    }

    told.laying(Said::new("world.begin.opening").with(Arg::Number(towns as f64, Unit::Count)), OPENING)?;
    lay_out(&mut world, &opening);
    world.eve().lay_ways_of_old();
    if beginning.is_later() {
        world.eve().date_the_fields(&opening);
        told.laying(Said::new("world.begin.ways"), OPENING + (1.0 - OPENING) * 0.4)?;
        lay_ways_since(&mut world, &opening);
    } else {
        lay_quays_of_old(&mut world, &opening);
    }
    let eve = world.eve();
    (*eve.planned, *eve.past) = (std::mem::take(&mut opening.year), std::mem::take(&mut opening.past));
    Ok(world)
}

/// The part of a country's people that lives in towns in a later year, before anybody has reckoned how
/// many hands its fields take: as in England, from one in eight as the calendar began to four in five
/// about 1900. It is asked again when the plan has said so.
fn first_guess(givens: &Givens, year: i32) -> f64 { maths::lerp(givens.get(&towns::IN_TOWNS), 0.8, ((year - calendar::FIRST_YEAR) as f64 / 150.0).clamp(0.0, 1.0)) }

/// How far the plan has got: by how many hours a tonne off the land is dearer in each town than in the middle of them; what the
/// things fetch, in hours, that nobody can have more of by making more of them, and what one of them costs of
/// which there is only so much, but as many as anybody asked for; what is wanted of the land; by town and good, the pounds for which it is made there ([`Eve::put_made`]); and how much
/// likelier than in the best conditions the small, the grown and the old die.
struct Found { apart: Vec<f64>, fetch: Vec<Option<f64>>, alone: Vec<f64>, wanted: Vec<f64>, made: Vec<Vec<f64>>, danger: [f64; 3] }

/// How far apart two tables of ages are: the part of the people who would have to be of another age.
fn differ(a: &[f64], b: &[f64]) -> f64 {
    let (x, y) = (a.iter().sum::<f64>().max(1e-9), b.iter().sum::<f64>().max(1e-9));
    a.iter().zip(b).map(|(a, b)| (a / x - b / y).abs()).sum::<f64>() / 2.0
}

/// What each part says of a usual year, at one set of prices.
struct Asks { folk: people::Folk, land: Vec<board::LandYear>, upkeep: Vec<board::Takes>, mended: Vec<board::Takes>, carts: board::Takes<f64> }

impl Asks {
    fn with(&self) -> board::YearAsks<'_> { board::YearAsks { folk: &self.folk, land: &self.land, upkeep: &self.upkeep, mended: &self.mended, carts: &self.carts } }
}

/// Is it carted to town, so that a tonne of it is dearer where corn is?
fn goes_by_cart(good: &facts::Good) -> bool { !matches!(good.travels, facts::Travels::OnFoot | facts::Travels::Never) }

/// How far each price goes at once to where it ought to be, and which way it was to go last.
struct Paces { pace: Vec<f64>, went: Vec<f64> }

impl Paces {
    fn of(goods: usize) -> Paces { Paces { pace: vec![SCARCE; goods], went: vec![0.0; goods] } }

    /// What part of the way a price goes that is so far `off`, by ratio.
    fn part(&mut self, g: usize, off: f64) -> f64 {
        let (pace, went) = (&mut self.pace[g], &mut self.went[g]);
        *pace = (*pace * if off * *went < 0.0 { TOO_FAR } else { NOT_YET }).clamp(A_LITTLE, SCARCE);
        *went = off;
        *pace
    }

    /// How many times as dear something is to be next, of which so many times what there is were wanted: by no more than so much `at_once`, as a power of e.
    fn goes(&mut self, g: GoodId, over: f64, at_once: f64) -> f64 {
        let off = maths::ln(over.clamp(0.1, 10.0));
        maths::exp((off * self.part(g.index(), off)).clamp(-at_once, at_once))
    }
}

/// Goes a part of the way to what each thing costs as the plan makes it (`made`, in pounds by town and good), since that was reckoned with the last prices of all that goes into it (`was`, in the
/// middle of the country), and all the way with what has got dearer since (`said`): bread is as dear as the corn of today. A step behind, people heard of a dearth when it was over.
/// Tells how far off they were: by worth, on the mean of all that is wanted.
fn made_for(made: &mut [Vec<f64>], year: &OldYear, was: &[f64], said: &[Option<f64>], paces: &mut Paces) -> f64 {
    let (wanted, towns) = (year.wanted(), made.len() as f64);
    // Copper pays for the gold in it or the gold for the copper, and from one to the other is a long way: whoever went most of it at once went to and fro without end.
    let mean = |rows: &[Vec<f64>], g: usize| rows.iter().map(|t| t[g]).sum::<f64>();
    let parts: Vec<f64> = (0..was.len()).map(|g| { let (now, costs) = (mean(made, g), mean(year.costs(), g)); if now > 0.0 && costs > 0.0 { paces.part(g, maths::ln(costs / now)) } else { SCARCE } }).collect();
    let (mut off, mut all) = (0.0, 0.0);
    for (row, costs) in made.iter_mut().zip(year.costs()) {
        for ((((now, costs), wanted), said), part) in row.iter_mut().zip(costs).zip(&wanted).zip(said).zip(&parts) {
            if *now <= 0.0 || *costs <= 0.0 { *now = *costs; continue; }
            let step = maths::ln(costs / *now);
            *now *= maths::exp(step * part);
            if said.is_none() { (off, all) = (off + step.abs().min(1.0) * *now * wanted / towns, all + *now * wanted / towns); }
        }
    }
    let mut by: Vec<f64> = (0..was.len()).map(|g| said[g].or_else(|| Some(made.iter().map(|t| t[g]).sum::<f64>() / towns).filter(|x| *x > 0.0)).filter(|_| was[g] > 0.0).map_or(0.0, |x| x - was[g])).collect();
    let first = by.clone();
    year.dearer_with(&mut by, &said.iter().map(|f| f.is_some()).collect::<Vec<_>>());
    for row in made.iter_mut() {
        // So much dearer in parts of what it is: a town where it costs less pays less for what goes into it too.
        for (g, now) in row.iter_mut().enumerate().filter(|(g, _)| said[*g].is_none() && was[*g] > 0.0) {
            let by = (by[g] - first[g]) / (was[g] + first[g]);
            *now *= if by > 0.0 { 1.0 + by } else { maths::exp(by) };
        }
    }
    if all > 0.0 { off / all } else { 0.0 }
}

impl Eve<'_> {
    /// Of what somebody always pays for, at one price however much is brought, an old country has long dug all that lies where it pays
    /// ([`works::dug_of_old`]): at the prices of the first day, before the plan of the year goes into every town and season. What is gone is gone from
    /// the land before anybody plans anything.
    fn dig_of_old(&mut self, opening: &mut Opening) {
        if opening.beginning.start == board::Start::NewLand { return; }
        let _step = watch!("first day thought out/what was dug of old");
        let Some(mint) = self.board.treasury.mint else { return };
        let (goods, last_night, facts) = (self.facts.goods.len(), self.board.day, Arc::clone(&self.facts));
        self.put_worth(&facts, &vec![0.0; opening.towns.len()], &vec![false; goods], &vec![None; goods], &[]);
        opening.dug = {
            let look = look!(self);
            works::dug_of_old(&look, opening, &trade::usual_carts(&look), &[mint])
        };
        self.board.day = last_night;
        for d in &opening.dug { let _ = self.land.act(land::GroundAct::Dig { bed: d.bed, tonnes: d.tonnes }, self.day); }
    }

    /// Thinks out the first day: what everything fetches in each town of the old country, and what
    /// is grown, made and used there in a usual year ([`board::TownYear`]).
    ///
    /// Neither can be known without the other. A country that has lived so for centuries has long
    /// found out how much of everything there is a market for. What is made costs the hours in it, the waiting and what goes into it. What
    /// comes off the land fetches as much as makes its farmers grow what is wanted of it: each of them is asked what he would sow and keep at a
    /// price, as on any later evening ([`fields::Country::year`]), and what there is too little of grows dearer. Where people are many
    /// beside the good land bread is dear, and beef still dearer, poorer fields
    /// pay for the plough, people want less of what takes much ground, and in the end there is as
    /// much of it as is wanted. What the ground is let for is what it then leaves.
    ///
    /// What nobody can have in this country, because it does not grow in its climate or lies in no
    /// hill of it, has no price, and nobody asks for it (design page 10).
    ///
    /// How old they are follows from how they live, for people marry and die by that; and how many hands there are to a head goes by their
    /// ages. So those are looked for with the rest (`peopled`).
    ///
    /// `from` is where the plan stood when it was thought out before the people were parted between the
    /// towns and the land.
    fn think_out(&mut self, opening: &mut Opening, peopled: &crate::between::Peopled, from: Option<Found>, bar: [f32; 2], told: &Told) -> Result<Found, LetGo> {
        told.laying(Said::new("world.begin.prices"), bar[0])?;
        let _step = watch!("first day thought out");
        let goods = self.facts.goods.len();
        // Every sum of a day goes by one sheet of prices (`cost`). Here they are tried one after
        // another on the same day, so each trial is a night of its own, and the last of them is the
        // night before the first day.
        let last_night = self.board.day;
        self.board.day = last_night - (3 * TRIED + 40) as i32;
        let on_table = cost::food_in(&self.facts);
        let found = from.filter(|f| f.apart.len() == opening.towns.len());
        let known = found.is_some();
        let Found { mut apart, mut fetch, mut alone, mut wanted, mut made, .. } = found.unwrap_or_else(|| Found {
            apart: vec![0.0; opening.towns.len()],
            fetch: vec![None; goods],
            alone: vec![0.0; goods],
            wanted: vec![0.0; goods],
            made: vec![vec![0.0; goods]; opening.towns.len()],
            danger: people::USUAL,
        });
        let mut never = vec![false; goods];
        // The facts as they hold on this ground.
        let mut here = (*self.facts).clone();
        self.put_worth(&here, &apart, &never, &fetch, &[]);
        if opening.past.ages.is_empty() { opening.past.ages = peopled.with(&self.givens, people::USUAL).0.ages(); }
        let (mut country, mut year) = {
            let look = look!(self);
            (fields::Country::draw(&look, opening), OldYear::begin(&look, opening, &people::Folk::of(&look, opening)))
        };
        // Nobody digs an ore that lies nowhere here. If it comes out of another ore it costs the sorting of
        // that one, however little of it there is, and not what a pit would cost that nobody has: at
        // such a price a whole country asked for chromite, and for all the platinum sand it can be
        // sorted out of.
        let ores = year.ores(&look!(self));
        // Nor does anything cost what it would cost by a way that this plan leaves out.
        for r in here.recipes.rows_mut() { if r.digs.is_some_and(|ore| !ores[ore.index()]) || crate::usual::sours_first(&self.facts, r) { r.forbidden = true; } }
        // Whoever works up what is reaped once a year lays in what goes bad before he comes to it.
        year.harvests.write_into(&mut here);
        // Yarn that is spun between meals fetches what those hours are worth and not a day's wage. At that a
        // weaver would spin his own, and no spinner found a buyer from the first market day on.
        let at_home = {
            let look = look!(self);
            year.at_home(&look, &people::Folk::of(&look, opening))
        };
        for (r, trade, hours) in at_home {
            let list = &mut here.recipes[r].hours;
            list.retain(|h| h.trade == trade);
            if let Some(h) = list.first_mut() { h.hours = hours; }
            list.truncate(1);
        }
        let ground = country.by_the_ground(&look!(self));
        self.put_worth(&here, &apart, &never, &fetch, &ground);
        let mut vain = vec![0u32; goods];
        self.leave_out(&mut country, &year, opening, &vain, &here, &apart, &mut never, &fetch, &ground);
        // Of what there is only so much, and of what is made.
        let (mut paces, mut made_at) = (Paces::of(goods), Paces::of(goods));
        let sums = |year: &OldYear| year.asks_of_the_land().into_iter().fold(vec![0.0f64; goods], |mut all, t| { all.iter_mut().zip(t).for_each(|(a, x)| *a += x); all });
        let caught = country.caught(&look!(self));
        // What an hour's pay was worth, in such a year, to those of whom it was read what an hour of rest is.
        let was = people::an_hour_was_worth(opening.beginning.as_of() as f64);
        // How much too much or too little of all that comes off the land there was in each round.
        let mut lately: Vec<f64> = Vec::new();
        // What is made of coal and ore pays for the pits of this country, and not for the shaft that the facts have in mind: by that one coal cost half of
        // what the black coal did that it was sorted out of.
        let mut at_the_pit = vec![0.0; goods];
        // And what is made of anything pays for that as the plan makes it. Only what nobody here can make or dig has the price that the facts alone would give it.
        let hour = self.givens.get(&cost::FIRST_WAGE);
        let in_all = |fetch: &[Option<f64>], pits: &[f64], made: &[Vec<f64>], year: &OldYear| -> Vec<Option<f64>> {
            let each = |g: usize| made.iter().map(|t| t[g]).sum::<f64>() / made.len().max(1) as f64 / hour;
            fetch.iter().zip(pits).enumerate().map(|(g, (f, pit))| if *pit > 0.0 { Some(f.unwrap_or(if year.makes(g) { each(g) } else { 0.0 }).max(*pit)) } else { f.or_else(|| Some(each(g)).filter(|x| *x > 0.0)) }).collect()
        };
        for tried in 0..TRIED {
            told.laying(Said::new("world.begin.prices"), bar[0] + (bar[1] - bar[0]) * maths::sqrt(tried as f64 / TRIED as f64) as f32)?;
            self.put_worth(&here, &apart, &never, &in_all(&fetch, &at_the_pit, &made, &year), &ground);
            self.put_made(&made, &fetch);
            at_the_pit = self.put_dug(&year, opening, &fetch, &made);
            let asks = self.asks(opening, &mut country, &wanted, false);
            // The people were parted anew, and first have to find what they lived from.
            year.go_on(&look!(self), opening, &asks.with(), CLOSES);
            // Rest and a clean house are weighed against an hour's pay in this country, and how much people work and
            // earn for it goes by that in its turn: so the two are looked for together until they agree.
            let own = year.an_hour_is_worth(self.givens.get(&cost::FIRST_WAGE), opening).map_or(self.board.measure.hour, |now| now / was);
            let off = maths::ln(own / self.board.measure.hour);
            self.board.measure.hour *= maths::exp(off * LAST);
            // And the people are the children of the marriages and dangers that they have. Whoever lands where nobody has lived was born
            // elsewhere, and of the dangers there nobody here knows more than what is usual.
            let (now, _) = peopled.with(&self.givens, if opening.beginning.start == board::Start::NewLand { people::USUAL } else { year.dangers(opening) });
            let older = differ(&opening.past.ages, &now.ages());
            (opening.past.ages, opening.past.lives, opening.past.plans) = (now.ages(), now.expect(), now.plans());
            // How long people work by now goes by what they are paid, and what they are paid in a year by how long they work.
            if opening.beginning.is_later() { self.keep_customs(year.customs(&look!(self), &asks.with())); }
            let last = if tried == 0 && !known { 1.0 } else { LAST };
            wanted.iter_mut().zip(sums(&year)).for_each(|(w, now)| *w += (now - *w) * last);
            // Nobody has met at a market yet where everybody has only just landed. They go by what a thing fetched at home, where ground was let
            // for the usual rent; and what there is too little of here says nothing yet. Looked for as in an old country, a tonne of wool
            // came to seven hundred thousand pounds, since nobody could have more sheep than had come with the ships.
            if opening.beginning.start == board::Start::NewLand { if tried + 1 < LANDED { continue } else { break } }
            let was: Vec<f64> = in_all(&fetch, &at_the_pit, &made, &year).into_iter().zip(self.facts.goods.ids()).map(|(h, g)| h.unwrap_or_else(|| self.in_the_middle(g, &[], &[])) * hour).collect();
            // What somebody can make costs what making it takes, unless some of it falls off or grows as well: the honey of the first rounds had set a price for sugar that stood when
            // there was no hive left and all of it was boiled of beets, whatever those cost.
            let falls = year.falls_beside(&asks.with());
            let scarce = year.wanted_over(&asks.with(), &ground, &caught);
            let to_make: Vec<f64> = (0..goods).map(|g| year.costs().iter().map(|t| t[g]).sum::<f64>() / opening.towns.len() as f64 / hour).collect();
            for g in (0..goods).filter(|g| to_make[*g] > 0.0) { if !falls.iter().chain(&scarce).any(|f| f.0.index() == g) { fetch[g] = None; } }
            let (mut lacks, mut worth) = (0.0, 0.0);
            for (g, over) in scarce {
                vain[g.index()] = if over > FOR_ONE && ground.contains(&g) { vain[g.index()] + 1 } else { 0 };
                let now = self.in_the_middle(g, &ground, &fetch);
                // What can be dug or caught by whoever will pay for the work is worth no less than that.
                // And wood that stands in anybody's way no less than the axe.
                let axe = asks.land.first().and_then(|l| l.felled.iter().find(|f| f.0 == g)).map_or(0.0, |f| f.1);
                let least = at_the_pit[g.index()].max(to_make[g.index()]);
                // What is dug, caught or felled in plenty is dug, caught or felled no faster. Of what is sown and kept too much is as wrong as too little.
                let off = maths::ln(if ground.contains(&g) { over } else { over.max(1.0) }.clamp(0.1, 10.0));
                (lacks, worth) = (lacks + now * wanted[g.index()] * off.abs().min(1.0), worth + now * wanted[g.index()]);
                if now > 0.0 { fetch[g.index()] = Some(now * paces.goes(g, over, AT_ONCE)).map(|x| x.max(axe)).filter(|x| axe > 0.0 || *x > least); }
            }
            // What falls off in plenty fetches less than it would cost to make, until somebody finds a use for it. In the plan of 1950 three
            // times as much coke fell off the gas works as anybody wanted. It was sold at what an oven of its own would cost, twice as dear as coal, and paid for the gas:
            // so a third of all current came of boilers under which town gas burned.
            for (g, over) in falls {
                let now = self.in_the_middle(g, &ground, &fetch);
                // What it costs today to make some, and not what that cost when somebody first had some over: millers' bran once stood at a price of the first
                // rounds while the barley that was ground into feed beside it went up a hundredfold, and went up because of it.
                // It is never dearer than that. As far as it goes up at once it can come down: when it went most of the way to what making it takes as soon as too little fell off, and came
                // down by a fifth a round, petrol went to and fro without end in the plan of 1900. For next to nothing every engine burned it, so spirit had to be made into it out
                // of four times the maize that there was; and at that price nobody wanted any.
                let times = paces.goes(g, over, f64::INFINITY);
                if now > 0.0 { fetch[g.index()] = Some(now * times).filter(|x| *x > 0.0 && *x < to_make[g.index()]); }
            }
            year.leave_unmade(fetch.iter().zip(year.costs().first().into_iter().flatten()).map(|(f, costs)| f.is_some() && *costs > 0.0).collect());
            // What is scarce or dug has its price by that, whatever it would cost to make.
            let said: Vec<Option<f64>> = in_all(&fetch, &at_the_pit, &made, &year).into_iter().enumerate().map(|(g, h)| h.filter(|_| fetch[g].is_some() || at_the_pit[g] > 0.0).map(|h| h * hour)).collect();
            let moved = made_for(&mut made, &year, &was, &said, &mut made_at);
            // A beast is worth no less than its meat and its hide.
            for (g, hours) in country.killed_for(&look!(self), &|g| fetch[g.index()].unwrap_or_else(|| self.in_the_middle(g, &[], &[])), 1.0) {
                // Those that draw are as dear as makes farmers rear as many as are wanted, and never less than that.
                if ground.contains(&g) { fetch[g.index()] = fetch[g.index()].map(|f| f.max(hours)); continue; }
                if fetch[g.index()].is_none() { alone[g.index()] = self.in_the_middle(g, &[], &[]); }
                fetch[g.index()] = Some(hours).filter(|h| *h > alone[g.index()]);
            }
            // The rubber tree bears a little on the warmest slope of a cold country. For whoever wants a tyre that is none, but its price went on
            // climbing as long as anybody counted on one: a tonne stood at 87 million pounds on the first day of 1900, orchards were let by that, and
            // the ground for a quarry came to 250 million.
            if vain.iter().zip(&never).any(|(n, never)| *n == IN_VAIN && !never) { self.leave_out(&mut country, &year, opening, &vain, &here, &apart, &mut never, &fetch, &ground); }
            if tried == 0 { continue; }
            let grown: Vec<f64> = asks.land.iter().map(|l| l.gives.iter().map(|(g, n)| n.0 * on_table[g.index()]).sum()).collect();
            let eats = self.givens.get(&cost::EATS);
            let eaten: Vec<f64> = opening.towns.iter().map(|t| (t.people + t.country_people) as f64 * eats).collect();
            lately.push(if worth > 0.0 { lacks / worth } else { 0.0 });
            let all_asked = &lately[lately.len().saturating_sub(fields::ASKED)..];
            if all_asked.len() == fields::ASKED && all_asked.iter().sum::<f64>() < STILL * fields::ASKED as f64 && off.abs() < CLOSE && moved < CLOSE && older < CLOSE * CLOSE { break; }
            // Between the towns corn is dearer where the land round about does not feed the people.
            let corn = self.corn_costs(&never, &fetch);
            apart = country.dearer(&apart, corn, &grown, &eaten, APART);
        }
        self.put_worth(&here, &apart, &never, &in_all(&fetch, &at_the_pit, &made, &year), &ground);
        self.put_made(&made, &fetch);
        self.put_dug(&year, opening, &fetch, &made);
        self.board.day = last_night;
        for _ in 0..CLOSED {
            let asks = self.asks(opening, &mut country, &wanted, false);
            year.go_on(&look!(self), opening, &asks.with(), CLOSES);
            wanted = sums(&year);
        }
        // In the end nobody answers for anybody else.
        let asks = self.asks(opening, &mut country, &wanted, true);
        let look = look!(self);
        year.go_on(&look, opening, &asks.with(), CLOSES);
        let (mut off, mut all) = (0.0, 0.0);
        for (g, over) in year.wanted_over(&asks.with(), &ground, &caught).into_iter().filter(|x| ground.contains(&x.0)) {
            let worth = wanted[g.index()] * fetch[g.index()].unwrap_or(0.0);
            (off, all) = (off + worth * maths::ln(over.clamp(0.1, 10.0)).abs(), all + worth);
        }
        opening.past.off = if all > 0.0 { off / all } else { 0.0 };
        let years = year.write(&look, opening, &asks.with());
        (opening.year, opening.holds) = (years, country.holds());
        Ok(Found { apart, fetch, alone, wanted, made, danger: year.dangers(opening) })
    }

    /// Says of every good that nobody here can have that it has no price: what no ground bears, or next to none (`vain`), and no pit gives; and what hangs
    /// from that, for it is not to be had either.
    #[allow(clippy::too_many_arguments)]
    fn leave_out(&mut self, country: &mut fields::Country, year: &OldYear, opening: &Opening, vain: &[u32], here: &Catalogue, apart: &[f64], never: &mut [bool], fetch: &[Option<f64>], ground: &[GoodId]) {
        loop {
            let bears: Vec<bool> = country.bears(&look!(self)).into_iter().zip(vain).map(|(bears, vain)| bears && *vain < IN_VAIN).collect();
            let lost = {
                let asks = self.asks(opening, country, &vec![0.0; vain.len()], false);
                year.not_to_be_had(&look!(self), opening, &asks.with(), &bears)
            };
            if lost.is_empty() { break; }
            lost.into_iter().for_each(|g| never[g.index()] = true);
            self.put_worth(here, apart, never, fetch, ground);
        }
    }

    /// Puts the year of work of each town on the board, where everybody asks for it.
    fn keep_customs(&mut self, years: Vec<board::YearOfWork>) {
        self.board.living.grow_to(years.len(), board::LivingLine::default());
        for (t, year) in years.into_iter().enumerate() { self.board.living[TownId::new(t)].year = year; }
    }

    /// Everybody who knows a part of a usual year says it, at the prices on the board: some of the farmers for the others, or `all` of them.
    fn asks(&self, opening: &Opening, country: &mut fields::Country, wanted: &[f64], all: bool) -> Asks {
        let _step = watch!("first day thought out/a usual year asked for");
        let look = look!(self);
        cost::make_ready(&look);
        // Farmers need no answer from the others, and theirs takes as long as all of those together.
        let (land, ((mut upkeep, mended), folk)) = rayon::join(
            || country.year(&look, wanted, all),
            || rayon::join(|| rayon::join(|| state::usual(&look, opening), || building::usual(&look, opening)), || people::Folk::of(&look, opening)),
        );
        for (all, more) in upkeep.iter_mut().zip(&mended) {
            all.goods.extend(&more.goods);
            all.hours.extend(&more.hours);
        }
        let carts = trade::usual_carts(&look);
        for (all, town) in upkeep.iter_mut().zip(&opening.towns) {
            let km = trade::usual_rounds(&look, town.country_people as f64);
            all.goods.extend(carts.goods.iter().map(|(g, n)| (*g, ByYear::of(n * km))));
            all.hours.extend(carts.hours.iter().map(|(t, n)| (*t, ByYear::of(n * km))));
        }
        Asks { folk, land, upkeep, mended, carts }
    }

    /// What is dug costs in each town what it costs to bring it there.
    /// Where there is too little of it for everybody it costs what they will give. Tells what the
    /// digging and the cart alone come to, in hours, on the mean of the towns; nought for the rest.
    fn put_dug(&mut self, year: &OldYear, opening: &Opening, fetch: &[Option<f64>], made: &[Vec<f64>]) -> Vec<f64> {
        let _step = watch!("first day thought out/what is dug");
        let dug = {
            let look = look!(self);
            year.dug_for(&look, opening, &trade::usual_carts(&look))
        };
        self.board.day = self.board.day + 1;
        let hour = self.givens.get(&cost::FIRST_WAGE);
        let mut least = vec![0.0; self.facts.goods.len()];
        for (t, list) in dug.into_iter().enumerate() {
            for (g, pounds) in list {
                least[g.index()] += pounds / hour / opening.towns.len() as f64;
                let line = &mut self.board.wares[(TownId::new(t), self.facts.find.good_ware[g])];
                if line.price.is_none() { continue; }
                // Where the pits do not give enough the rest is made, and that is what all of it costs.
                let else_made = if year.makes(g.index()) { made[t][g.index()] } else { 0.0 };
                let price = Price::from_f64(pounds.max(fetch[g.index()].map_or(else_made, |h| h * hour))).max(Price(1));
                (line.price, line.slow) = (Some(price), Some(price));
                self.figures.guess(TownId::new(t), self.facts.find.good_ware[g], price);
            }
        }
        least
    }

    /// What is made fetches in each town what it costs there by the ways in which the plan makes it ([`OldYear::costs`]), but for that of which so much falls off or grows that it is
    /// worth less.
    fn put_made(&mut self, made: &[Vec<f64>], fetch: &[Option<f64>]) {
        self.board.day = self.board.day + 1;
        for (t, row) in made.iter().enumerate() {
            for (g, costs) in row.iter().enumerate().filter(|(g, x)| **x > 0.0 && fetch[*g].is_none()) {
                let (town, ware) = (TownId::new(t), self.facts.find.good_ware[GoodId::new(g)]);
                let line = &mut self.board.wares[(town, ware)];
                // What is not to be had here has no price, whoever would know how to make it.
                if line.price.is_none() { continue; }
                let price = Price::from_f64(*costs).max(Price(1));
                (line.price, line.slow) = (Some(price), Some(price));
                self.figures.guess(town, ware, price);
            }
        }
    }

    /// Puts on the board what everything fetches in each town where a tonne off the land (`ground`) is dearer than in the middle by so many hours
    /// (`apart`), when some of it is not to be had. It is another night then.
    fn put_worth(&mut self, here: &Catalogue, apart: &[f64], never: &[bool], fetch: &[Option<f64>], ground: &[GoodId]) {
        let _step = watch!("first day thought out/what all is worth");
        self.board.day = self.board.day + 1;
        let (low, high) = apart.iter().fold((0.0f64, 0.0f64), |(a, b), x| (a.min(*x), b.max(*x)));
        // Whoever has something for which somebody always pays so much asks no less, on the first day as on every other.
        let mut fetch = fetch.to_vec();
        if let Some((good, price)) = self.board.treasury.mint {
            let least = price.to_f64() / self.givens.get(&cost::FIRST_WAGE);
            fetch[good.index()] = Some(fetch[good.index()].map_or(least, |f| f.max(least)));
        }
        let there = |more: f64| -> Vec<Option<f64>> {
            let mut out = fetch.clone();
            for g in ground.iter().filter(|g| goes_by_cart(&here.goods[**g])) { if let Some(x) = &mut out[g.index()] { *x = (*x + more * here.goods[*g].weight_t).max(0.1 * *x); } }
            out
        };
        // All that is made of it is dearer with it. So everything is followed back in the cheapest town and in the dearest, and the others lie between them.
        let world = &*self;
        let (cheap, dear) = rayon::join(|| world.first_prices(here, never, &there(low)), || world.first_prices(here, never, &there(high)));
        for (t, at) in apart.iter().enumerate() { self.put_prices(TownId::new(t), &cheap, &dear, if high > low { (at - low) / (high - low) } else { 0.0 }); }
    }

    /// Hours for which a measure of something is to be had in the middle of the country: the mean of its towns. What comes off the land (`ground`) goes by what it
    /// `fetch`es there: the towns between the cheapest and the dearest lie a little under that, and by their mean everything grew cheaper from round to round.
    fn in_the_middle(&self, g: GoodId, ground: &[GoodId], fetch: &[Option<f64>]) -> f64 {
        if ground.contains(&g) && let Some(h) = fetch[g.index()] { return h; }
        let towns = self.board.wares.rows();
        (0..towns).filter_map(|t| self.board.wares[(TownId::new(t), self.facts.find.good_ware[g])].price).map(Price::to_f64).sum::<f64>() / towns.max(1) as f64 / self.givens.get(&cost::FIRST_WAGE)
    }

    /// Hours that a tonne of corn costs in the middle of the country: of a kind that costs little for what there is to eat in it.
    fn corn_costs(&self, never: &[bool], fetch: &[Option<f64>]) -> f64 {
        let on_table = cost::eaten_at_home(&self.facts);
        let mut all: Vec<(f64, f64)> = self.facts.crops.rows().iter().filter(|c| c.waits_years <= 0.0).filter_map(|c| c.gives.first()).map(|g| g.0).filter(|g| on_table[g.index()] > 0.0 && !never[g.index()]).filter_map(|g| fetch[g.index()].map(|h| (h / on_table[g.index()], h / self.facts.goods[g].weight_t.max(1e-9)))).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.get(all.len() / 4).map_or(0.0, |x| x.1)
    }

    /// Of the people of a later country, the part that is not needed on the land and does not live by
    /// serving those who are; and people who have to live in each town because ore is dug there. By the
    /// plan as it stands.
    fn who_goes_to_town(&self, opening: &Opening) -> (f64, Vec<f64>) {
        let field = self.facts.trade("farmhand");
        let of = |hours: &[ByYear<f64>]| field.and_then(|k| hours.get(k.index())).map_or(0.0, |h| h.0);
        let (mut needed, mut had, mut there, mut all) = (0.0, 0.0, 0.0, 0.0);
        for (t, year) in opening.towns.iter().zip(&opening.year) {
            let people = (t.people + t.country_people) as f64;
            all += people;
            there += year.folk.iter().filter(|f| f.lives == board::LivesOn::Land).map(|f| f.share * people).sum::<f64>();
            needed += of(&year.wanted);
            had += of(&year.had);
        }
        // An hour of common work where nobody lives from the land yet.
        let each = if had > 0.0 && there > 0.0 { had / there } else { self.givens.get(&cost::YEAR_HOURS) / self.givens.get(&towns::HEADS_A_HAND) };
        let farm = needed / each.max(1.0) / f64::max(all, 1.0);
        let country = (farm / self.givens.get(&crate::given::LIVE_FROM_LAND)).min(1.0 - self.givens.get(&towns::IN_TOWNS));
        // What one of the people of a pit town works in a year for hire, children and old people counted
        // in.
        let each = self.givens.get(&cost::YEAR_HOURS) / self.givens.get(&towns::HEADS_A_HAND);
        let digs = |y: &board::TownYear| y.work.iter().filter(|w| matches!(w.place, board::WorkPlace::Pit { .. })).map(|w| w.runs.0 * w.hours.iter().map(|h| h.1).sum::<f64>()).sum::<f64>() / each.max(1.0);
        (1.0 - country, opening.year.iter().map(digs).collect())
    }

    /// Fields, meadows and woods have been held since somebody took them up, and not since last night.
    fn date_the_fields(&mut self, opening: &Opening) {
        let mut since: Vec<Option<Day>> = vec![None; self.land.tracts.len()];
        for t in &opening.old_country { since[t.index()] = Some(Day::FIRST - 1); }
        for (t, year) in &opening.past.settled { since[t.index()] = Some(Day::of(*year, Month(3), 1)); }
        for (id, t) in self.land.tracts.iter_mut() {
            let Some(day) = since[id.index()] else { continue };
            for h in t.held.iter_mut().filter(|h| h.since == self.day && matches!(h.what, land::Use::Plough | land::Use::Meadow | land::Use::Pasture | land::Use::Orchard | land::Use::Wood | land::Use::Common)) { h.since = day; }
        }
    }

    /// What each town keeps for everybody, and its streets with the ground for that among them.
    fn draw_towns(&self, opening: &mut Opening) {
        let keeps = state::keeps(&look!(self), opening);
        for (t, (public, nets)) in opening.towns.iter_mut().zip(keeps) { (t.public, t.nets) = (public, nets); }
        if opening.beginning.is_later() { for (t, more) in works::among_the_houses(&look!(self), opening).into_iter().enumerate() { opening.towns[t].public.extend(more); } }
        towns::streets(&self.land, &self.facts, &self.givens, Chance::new(self.seed), opening);
    }

    /// What each town has always known, on the board before anybody asks what a thing costs. With it the
    /// laws of the day.
    fn what_is_known(&mut self, opening: &Opening) {
        let knowing = {
            let look = look!(self);
            knowing::Knowing::open(&look, opening, &mut board::Tray::new())
        };
        let night = board::Night {
            day: self.day,
            facts: &self.facts,
            givens: &self.givens,
            books: &self.books,
            land: &self.land,
            ways: &self.ways,
            chance: Chance::new(self.seed),
        };
        // Nobody else is there yet, so nobody trusts anybody and nobody has ended.
        let mut pages = self.board.taken_apart();
        knowing.post(&night, &mut pages.knowing, pages.effects.of_ideas(), pages.towns.towns.len());
        pages.put_together();
        let laws = state::laws_of(&look!(self), opening.beginning.start);
        self.board.effects.region.retain(|l| !board::is_law(&l.0));
        self.board.effects.region.extend(laws);
        self.board.effects.region.sort_by(|a, b| a.0.cmp(&b.0));
    }

    /// Puts on the board what a room lets for in each town of a country that opens in a later year. With the rent of 1750 a room of 1950
    /// brought more than half of what it cost to build every year, and in the first two weeks 8,200 houses were begun, for one in eight that stood
    /// empty and a country that had been laid out to build none.
    fn rooms_let_for(&mut self, opening: &Opening) {
        let rents = towns::rooms_bring(&look!(self), opening);
        let ware = self.facts.ware(Ware::Room(facts::RoomKind::Home));
        for (t, rent) in rents.into_iter().enumerate() {
            let Some(rent) = rent else { continue };
            let line = &mut self.board.wares[(TownId::new(t), ware)];
            let price = Price::from_f64(rent / 12.0).max(Price(1));
            (line.price, line.slow) = (Some(price), Some(price));
        }
    }

    /// What everybody goes by until the first markets have met: every good at the hours in it
    /// by the cheapest way known to anybody here, everything followed back to land and
    /// hands, and every hour at what common work is paid and learning adds.
    ///
    /// Rooms, ground and loans have no price until somebody lets or lends. Their owners know
    /// what they would take, and what cannot be made with what is known has no price either.
    ///
    /// `never` says what is not to be had.
    /// `fetch` are goods whose price is known already, in hours, because there is only so much of
    /// them. What comes off the land has none only in the first round, and costs then what it does where a hectare is let for the usual rent.
    fn first_prices(&self, facts: &Catalogue, never: &[bool], fetch: &[Option<f64>]) -> Vec<(WareId, Price)> {
        let (hour, learning) = (self.givens.get(&cost::FIRST_WAGE), self.givens.get(&cost::LEARNING));
        // A machine stands still as long as those who mind it are at home.
        let of_1750 = self.givens.get(&cost::YEAR_HOURS);
        let now = if self.board.living.is_empty() { of_1750 } else { cost::usual_day(&self.givens, &*self.board) * cost::WORK_DAYS };
        let (patience, year_hours) = (self.givens.get(&cost::WAITING), now.max(1.0));
        let terms = matter::Terms { learning, patience, year_hours, ..matter::Terms::default() };
        let known = |idea: IdeaId| (0..self.board.known.rows()).any(|t| self.board.knows(TownId::new(t), idea));
        let set: Vec<(GoodId, f64)> = facts.goods.ids().filter_map(|g| if never[g.index()] { Some((g, f64::INFINITY)) } else { Some((g, fetch[g.index()]?)) }).collect();
        let hours = matter::costs_beside(facts, &known, &terms, &set);
        let years = |t: &facts::Trade| t.school_years + t.work_years;
        let least = facts.trades.rows().iter().map(years).fold(f64::INFINITY, f64::min);
        let one = |(id, ware): (WareId, &Ware)| {
            let pounds = match ware {
                Ware::Good(good) if never[good.index()] => return Some((id, Price(0))),
                Ware::Good(good) => hours.get(*good).copied().flatten()? * hour,
                Ware::Hours(trade) => hour * maths::pow(1.0 + learning, years(&facts.trades[*trade]) - least),
                Ware::Room(_) | Ware::Ground(_) | Ware::Loan(_) => return None,
            };
            Some((id, Price::from_f64(pounds).max(Price(1))))
        };
        facts.wares.iter().filter_map(one).collect()
    }

    /// Writes on a town's page what stands between two steps, `share` of the way from the one to
    /// the other.
    fn put_prices(&mut self, town: TownId, low: &[(WareId, Price)], high: &[(WareId, Price)], share: f64) {
        for ((ware, a), (_, b)) in low.iter().zip(high) {
            if a.0 <= 0 {
                // Not to be had in this country.
                let line = &mut self.board.wares[(town, *ware)];
                (line.price, line.slow) = (None, None);
                self.figures.forget(town, *ware);
                continue;
            }
            let price = Price::from_f64(a.to_f64() * maths::pow(b.to_f64() / a.to_f64(), share)).max(Price(1));
            let line = &mut self.board.wares[(town, *ware)];
            line.price = Some(price);
            line.slow = Some(price);
            line.met = self.day;
            self.figures.guess(town, *ware, price);
        }
    }
}

/// Opens every part, carries out what they ask for and lets them hear of it.
fn lay_out<W: Evening>(world: &mut W, opening: &Opening) {
    let _all = watch!("laying out");
    let trays = {
        let _step = watch!("laying out/parts opened");
        world.open(opening)
    };
    let _step = watch!("laying out/first evening");
    let mut eve = world.eve();
    eve.usual_months(opening);
    // From tonight on `towns` writes them itself.
    eve.board.towns = Table::default();
    let mut news = Vec::new();
    world.round(trays, Vec::new(), &mut news);
    // The purses are open now. What everybody puts into them, and the houses and yards that
    // were asked for when the streets lay there, is carried out on the same evening.
    world.round(Vec::new(), Vec::new(), &mut news);
    // Then it is known who lives from property, and the houses that belong to them go up. The small shops have their masters now, and on
    // the round after that these are in them, so that hands are hired only for what they do not do themselves.
    world.round(Vec::new(), Vec::new(), &mut news);
    world.round(Vec::new(), Vec::new(), &mut news);
    standing_jobs(world, opening, &mut news);
    *world.eve().before = news;
}
