//! The land of biomes: an island of its own on the showcase map's `g` ground,
//! set out in a square district for each of the ten biomes Stella's globe
//! draws (Lexi, 4 December 2026: "a separate piece of land on the showcase
//! world and place the biomes there").
//!
//! Each district has the climate of a real place that stands for its biome
//! (the catalogue of living things, `assets/living.toml`, read by `living.rs`):
//! Singapore's for the rainforest, Bamako's for the savanna, and so on. Its
//! ground is worked out from that place's conditions as any land's is
//! (conditions.rs, `lay`: what covers it from its months and its plants, green
//! in a month to grow in, resting where it is too dry or too cold, and snow
//! where it is cold and wet enough to lie), and the plants are placed by the
//! catalogue's rule (`plants`), as they will be on the globe from each spot's
//! own months, but for the plants that would be fewer than one in twenty of a
//! district's, which are left out of it (`living::RARE`). The biome names the
//! district and nothing more. Nothing of the island's own (farms, hedges,
//! woods) grows there (`Fair::keeps_off`).
//!
//! The districts are laid out in the globe's order of its biomes, from the
//! rainforest to the ice, in rows of `ACROSS`, as large as the ground has room
//! for; the map's script sets the ground (`BIOMES` in showcase_map.py).

use bevy::math::{Vec2, Vec3};
use isostate_gen::flora::{plant, Plant};
use isostate_gen::{Greenery, MeshBuf, Model, Palette, Site};

use super::Map;
use crate::living::{Biome, Catalogue};
use crate::woods::Standing;

/// The districts in a row.
pub const ACROSS: usize = 5;
/// The plants' slots along a cell's side, as the woods have them (scatter.rs `grid_slots`).
pub const SLOTS: usize = 7;

/// The first of a slot's numbers by which the plant of the woods' floor under its tree is picked
/// (`Catalogue::under`), each plant by its own after it, apart from those its own plant is picked
/// by (20 on).
pub const UNDER: i32 = 10_000;

/// Where the plant of the woods' floor under a slot's tree stands (`Catalogue::under`): a little
/// way from the trunk, under its crown, in a direction and at a distance by two of the slot's own
/// numbers (`turn`, `out`, 0 to 1), a fifth to a third of the way to the next slot.
pub fn under_at(at: Vec2, turn: f32, out: f32) -> Vec2 {
    let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
    at + Vec2::new(cos, sin) * (0.2 + 0.15 * out) / SLOTS as f32
}

/// The numbers of a slot by which its plant is drawn (its size, tint and turn, and whether that
/// stand keeps its leaves the year round: `stand_of`), and by which the plant of the woods' floor
/// under it is, where one stands there, and where it stands (`under_at`'s turn and how far out).
pub const DRAWN_BY: [i32; 4] = [3, 4, 5, 14];
pub const UNDER_DRAWN_BY: [i32; 4] = [10, 11, 12, 15];
pub const UNDER_AT_BY: [i32; 2] = [8, 9];
/// The slot's number by which a real place's tree is one of its stand's kinds (wilds.rs
/// `each_slot`, woods.rs `Standing::coin_at`), and a district's (`plants`).
pub const STAND: i32 = 16;
/// The slot's number by which a shedding plant picks the year it goes by, where its place has
/// more than one (`living::Leaves::tree`, wilds.rs `plants`): the slot's plant's, and the woods'
/// floor's under it.
pub const YEAR_BY: [i32; 2] = [17, 18];

/// A catalogue's plant as a slot draws it, by four of the slot's numbers (`coin`, `DRAWN_BY` or
/// `UNDER_DRAWN_BY`): its size between the row's two, its tint and its turn; and whether the stand
/// keeps its leaves the year round (`living::Plant::keeps`), for `draw_plant`.
pub fn stand_of(p: &crate::living::Plant, coin: impl Fn(i32) -> f32, [size, tint, turn, keep]: [i32; 4]) -> (Plant, bool) {
    let size = p.size[0] + (p.size[1] - p.size[0]) * coin(size);
    (Plant { form: p.form, size, tint: coin(tint), turn: coin(turn) * std::f32::consts::TAU }, p.keeps(coin(keep)))
}

/// Draws a catalogue's plant into a model's greenery and gives back its flowers or its fruit
/// (`Greenery::blossom`), apart; a stand that keeps its leaves the year round (`kept`:
/// `living::Plant::keeps`, a year of its own where its form sheds them) with its leaves among the
/// evergreens and its bare limbs not drawn.
pub fn draw_plant(green: &mut Greenery, stand: &Site, one: &Plant, pal: &Palette, kept: bool) -> MeshBuf {
    if !kept && !one.form.blossoms() {
        plant(green, stand, one, pal);
        return MeshBuf::default();
    }
    let mut g = Greenery::default();
    plant(&mut g, stand, one, pal);
    let Greenery { evergreen, leaves, bare, blossom } = g;
    green.evergreen.append(evergreen);
    if kept {
        green.evergreen.append(leaves);
    } else {
        green.leaves.append(leaves);
        green.bare.append(bare);
    }
    blossom
}

/// A district: the biome it shows, the place whose climate it has (by its place in the
/// catalogue), and its square, in cells.
#[derive(Clone, Debug)]
pub struct District {
    pub biome: Biome,
    pub place: usize,
    pub lo: Vec2,
    pub hi: Vec2,
}

impl District {
    /// How many slots its plants are tried in along each side (`plants`): its slots, this squared.
    pub fn across(&self) -> usize {
        (self.hi.x - self.lo.x).round() as usize * SLOTS
    }

    /// Its name: "Rainforest, as at Singapore".
    pub fn name(&self, cat: &Catalogue) -> String {
        format!("{}, as at {}", self.biome.title(), cat.places[self.place].name)
    }

    pub fn middle(&self) -> Vec2 {
        (self.lo + self.hi) * 0.5
    }
}

/// The land of biomes, laid out.
#[derive(Clone, Debug, Default)]
pub struct Biomes {
    /// the `g` ground's box, in cells
    pub lo: Vec2,
    pub hi: Vec2,
    /// each district's side, in cells
    #[allow(dead_code)]
    pub side: f32,
    pub districts: Vec<District>,
}

/// Lay the land of biomes out on the map's `g` ground: a district for each biome the catalogue
/// has a place for, in the globe's order, `ACROSS` to a row, each a square of whole cells as large
/// as the ground has room for.
pub fn plan(m: &Map, cat: &Catalogue) -> Biomes {
    let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    for (k, &c) in m.at.iter().enumerate() {
        if c == 'g' {
            let p = Vec2::new((k % m.fw) as f32, (k / m.fw) as f32) / 4.0;
            lo = lo.min(p);
            hi = hi.max(p + 0.25);
        }
    }
    let shown: Vec<(Biome, usize)> = Biome::ALL.into_iter().filter_map(|b| cat.places.iter().position(|p| p.biome == b).map(|i| (b, i))).collect();
    if lo.x >= hi.x || shown.is_empty() {
        return Biomes::default();
    }
    let across = ACROSS.min(shown.len());
    let down = shown.len().div_ceil(across);
    // whole cells: the ground's own cells, so the plants and the ground agree on a district's edge
    let (x0, y0) = (lo.x.ceil(), lo.y.ceil());
    let side = ((hi.x.floor() - x0) / across as f32).min((hi.y.floor() - y0) / down as f32).floor();
    if side < 1.0 {
        return Biomes::default();
    }
    let districts = shown
        .into_iter()
        .enumerate()
        .map(|(i, (biome, place))| {
            let at = Vec2::new(x0 + (i % across) as f32 * side, y0 + (i / across) as f32 * side);
            District { biome, place, lo: at, hi: at + Vec2::splat(side) }
        })
        .collect();
    Biomes { lo: Vec2::new(x0, y0), hi: Vec2::new(x0 + across as f32 * side, y0 + down as f32 * side), side, districts }
}

impl Biomes {
    /// The district a spot of the map is in, if any (as its conditions are laid on the cells: `lay`).
    pub fn at(&self, x: f32, z: f32) -> Option<usize> {
        self.districts.iter().position(|d| x >= d.lo.x && x < d.hi.x && z >= d.lo.y && z < d.hi.y)
    }

    /// Whether a spot is on the land of biomes' ground, where the island's own scenery is kept off.
    pub fn covers(&self, x: f32, z: f32) -> bool {
        !self.districts.is_empty() && x >= self.lo.x - 0.25 && x <= self.hi.x + 0.25 && z >= self.lo.y - 0.25 && z <= self.hi.y + 0.25
    }

    /// Lay each district's place on its cells of the map's conditions (conditions.rs), its
    /// ground all its own; and on the cells round the land, the district's beside each, so that no
    /// ground of the island's own shows between the districts and the sea. The districts meet along
    /// the cells' straight lines, as their plants do.
    pub fn lay(&self, cat: &Catalogue, field: &mut crate::conditions::Field) {
        if self.districts.is_empty() {
            return;
        }
        let (x0, z0) = (self.lo.x as i32 - 1, self.lo.y as i32 - 1);
        let (x1, z1) = (self.hi.x as i32 + 1, self.hi.y as i32 + 1);
        for z in z0.max(0)..z1 {
            for x in x0.max(0)..x1 {
                // the district the cell is, or the one nearest it
                let (cx, cz) = ((x as f32 + 0.5).clamp(self.lo.x + 0.5, self.hi.x - 0.5), (z as f32 + 0.5).clamp(self.lo.y + 0.5, self.hi.y - 0.5));
                if let Some(d) = self.at(cx, cz) {
                    field.lay(x as usize, z as usize, &cat.places[self.districts[d].place], 1.0);
                }
            }
        }
    }
}

/// What stands in a district: its plants built, standing on the ground (`ground` gives its height at
/// a spot of the map), and how many of each of the catalogue's plants there are, in its order.
/// Each slot of the ground (`SLOTS` a side to a cell, a little out of line) is given a plant or
/// none by the catalogue's rule from the district's climate (`Catalogue::pick`), by numbers of the
/// slot's own, so the same land grows the same. A plant that would be fewer than one in twenty of
/// the district's is left out, its share given to the rest (`living::RARE`, `Catalogue::living_kept`).
/// Where the rule gives a slot a tree (`woods::TALL`), its stand picks which of the district's
/// trees it is, each by its share of them, as on the real places (wilds.rs `each_slot`, woods.rs
/// `Standing`, the stands parted where the land between is not of a piece: `land`; Lexi's
/// Considering 4). Under a tree that makes a woods' floor, a plant of the floor's or none by the
/// same rule (`Catalogue::under`), counted with the rest.
pub fn plants(d: &District, cat: &Catalogue, st: &Standing, pal: &Palette, ground: &dyn Fn(f32, f32) -> f32, land: &dyn Fn(Vec2, Vec2) -> bool) -> (Model, Vec<usize>) {
    let mut model = Model::default();
    let mut counts = vec![0; cat.plants.len()];
    // (a district is all ordinary ground)
    let climate = cat.places[d.place].climate();
    let (chances, below) = (cat.living_kept_on(&climate, crate::living::Site::Fresh), cat.under_kept_on(&climate, crate::living::Site::Fresh));
    let [trees, _] = st.tall_and_low(&chances);
    let n = d.across();
    let seed = 400 + d.biome.index() as i32;
    for j in 0..n {
        for i in 0..n {
            let id = (j * n + i) as i32;
            let coin = |k: i32| crate::world::hash2(id, k, seed);
            let Some(picked) = cat.pick(&chances, |p| coin(20 + p as i32)) else { continue };
            let x = d.lo.x + (i as f32 + 0.5 + 0.9 * (coin(1) - 0.5)) / SLOTS as f32;
            let z = d.lo.y + (j as f32 + 0.5 + 0.9 * (coin(2) - 0.5)) / SLOTS as f32;
            let which = if st.tall[picked] { st.pick(land, &trees, (x, z), coin(STAND)).unwrap_or(picked) } else { picked };
            let mut draw = |which: usize, at: Vec2, by: [i32; 4]| {
                let (one, kept) = stand_of(&cat.plants[which], coin, by);
                let gold = draw_plant(&mut model.green, &Site::level(Vec3::new(at.x, ground(at.x, at.y), at.y), 0.0), &one, pal, kept);
                model.green.blossom.append(gold);
                counts[which] += 1;
            };
            let at = Vec2::new(x, z);
            draw(which, at, DRAWN_BY);
            if let Some(u) = cat.under(which, &below, |p| coin(UNDER + p as i32)) {
                draw(u, under_at(at, coin(UNDER_AT_BY[0]), coin(UNDER_AT_BY[1])), UNDER_DRAWN_BY);
            }
        }
    }
    (model, counts)
}

/// What grows in a district, for its label: each plant there and its share of the ground, a line
/// to each, the most first ("rainforest giant 90%" and "palm 1%"), or that nothing does.
pub fn what_grows(cat: &Catalogue, counts: &[usize], slots: usize) -> Vec<String> {
    let mut there: Vec<(usize, usize)> = counts.iter().copied().enumerate().filter(|&(_, n)| n > 0).collect();
    there.sort_by(|a, b| b.1.cmp(&a.1));
    if there.is_empty() {
        return vec!["nothing grows".into()];
    }
    there.iter().map(|&(i, n)| format!("{} {}%", cat.plants[i].name, ((n * 100) as f32 / slots.max(1) as f32).round().max(1.0))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A slot's numbers are each for one thing: where it stands (1, 2), whether the hardpan or
    /// the thinning takes it or the plant under it (6, 7, 13: wilds.rs), how its plant and the
    /// one under it are drawn and where that one stands, its stand's kind, the years they go by,
    /// then its plant picked by one number each (20 on) and the one under it by one each (`UNDER`
    /// on).
    #[test]
    fn a_slot_s_numbers_are_each_for_one_thing() {
        let mut fixed: Vec<i32> = [1, 2, 6, 7, 13, STAND].into_iter().chain(DRAWN_BY).chain(UNDER_DRAWN_BY).chain(UNDER_AT_BY).chain(YEAR_BY).collect();
        let n = fixed.len();
        fixed.sort();
        fixed.dedup();
        assert_eq!(fixed.len(), n, "a number used twice: {fixed:?}");
        assert!(fixed.iter().all(|&k| k < 20), "{fixed:?}");
        assert!(20 + Catalogue::standard().plants.len() as i32 <= UNDER);
    }

    fn standard() -> Biomes {
        let m = super::super::parse(super::super::STANDARD_MAP).unwrap();
        plan(&m, Catalogue::standard())
    }

    #[test]
    fn the_land_of_biomes_has_a_district_for_each_biome_side_by_side() {
        let b = standard();
        let cat = Catalogue::standard();
        assert_eq!(b.districts.len(), Biome::ALL.len());
        assert!(b.side >= 3.0, "districts {} cells a side", b.side);
        for (i, d) in b.districts.iter().enumerate() {
            assert_eq!(d.biome, Biome::ALL[i]);
            assert_eq!(cat.places[d.place].biome, d.biome);
            assert_eq!(b.at(d.middle().x, d.middle().y), Some(i), "{}", d.name(cat));
            // whole cells, and the land's own `g` ground under every one of them
            assert_eq!(d.lo, d.lo.floor());
            assert!(b.covers(d.lo.x, d.lo.y) && b.covers(d.hi.x - 0.01, d.hi.y - 0.01));
        }
        assert_eq!(b.districts[0].name(cat), "Rainforest, as at Singapore");
        // the districts meet along straight lines
        let (a, c) = (&b.districts[0], &b.districts[1]);
        assert_eq!(a.hi.x, c.lo.x);
        assert_eq!(b.at(a.hi.x - 0.001, a.lo.y + 1.0), Some(0));
        assert_eq!(b.at(a.hi.x, a.lo.y + 1.0), Some(1));
        // and the fair's ground is nowhere near it
        let m = super::super::parse(super::super::STANDARD_MAP).unwrap();
        for (k, &ch) in m.at.iter().enumerate() {
            let (x, z) = ((k % m.fw) as f32 / 4.0 + 0.125, (k / m.fw) as f32 / 4.0 + 0.125);
            if b.at(x, z).is_some() {
                assert_eq!(ch, 'g', "{x}, {z}");
            }
        }
    }

    /// Each district's cells have its place's conditions, all its own ground, and so have the cells
    /// round the land; and the ground of two districts of the same months would be the same
    /// whatever biome they stood for.
    #[test]
    fn each_district_s_cells_have_its_place_s_conditions() {
        let b = standard();
        let cat = Catalogue::standard();
        let mut field = crate::conditions::Field::new(60, 80);
        b.lay(cat, &mut field);
        for d in &b.districts {
            let m = d.middle();
            let (place, toned) = field.at(m.x, m.y).unwrap();
            assert_eq!((place, toned), (&cat.places[d.place], 1.0));
            // to its corners
            assert_eq!(field.at(d.lo.x + 0.01, d.lo.y + 0.01).unwrap().0, &cat.places[d.place]);
            assert_eq!(field.at(d.hi.x - 0.01, d.hi.y - 0.01).unwrap().0, &cat.places[d.place]);
        }
        // the ring round the land, the district's beside it
        let first = &b.districts[0];
        assert_eq!(field.at(b.lo.x - 0.5, b.lo.y - 0.5).unwrap().0, &cat.places[first.place]);
        assert!(field.at(b.lo.x - 1.5, b.lo.y + 0.5).is_none());
        assert_eq!(field.places.len(), b.districts.len());
        // none where there is no land of biomes
        let mut none = crate::conditions::Field::new(60, 80);
        Biomes::default().lay(cat, &mut none);
        assert!(none.is_empty());
    }

    #[test]
    fn each_district_grows_what_its_climate_does() {
        let b = standard();
        let cat = Catalogue::standard();
        let pal = Palette::standard();
        let st = Standing::of(cat, &crate::look::Look::standard());
        let plants = |d: &District, cat: &Catalogue, pal: &Palette| plants(d, cat, &st, pal, &|_, _| 0.0, &|_, _| true);
        let count = |d: usize, name: &str| {
            let (_, counts) = plants(&b.districts[d], cat, &pal);
            counts[cat.plants.iter().position(|p| p.name == name).unwrap()]
        };
        let slots = (b.side as usize * SLOTS).pow(2);
        // the rainforest is near closed canopy; the ice bare; the steppe mostly grass, and its
        // wormwoods low over it
        assert!(count(0, "rainforest giant") > slots * 8 / 10);
        let (_, ice) = plants(&b.districts[9], cat, &pal);
        assert!(ice.iter().all(|&n| n == 0));
        let (_, steppe) = plants(&b.districts[4], cat, &pal);
        let wormwood = cat.plants.iter().position(|p| p.name == "desert wormwoods").unwrap();
        assert!(steppe.iter().sum::<usize>() - steppe[wormwood] < slots / 4 && steppe[wormwood] > 0);
        assert!(count(7, "larch") > slots / 2 && count(7, "spruce") == 0);
        // and the same land grows the same
        let (m1, c1) = plants(&b.districts[6], cat, &pal);
        let (m2, c2) = plants(&b.districts[6], cat, &pal);
        assert_eq!(c1, c2);
        assert_eq!(m1.green.leaves.triangles(), m2.green.leaves.triangles());
        assert!(what_grows(cat, &c1, slots)[0].starts_with("oak"));
        assert_eq!(what_grows(cat, &ice, slots), vec!["nothing grows".to_string()]);
    }

    /// A district's trees stand in stands, as the real places' do (`Standing`; Lexi's Considering
    /// 4): London's and Yakutsk's have as many trees as with stands too small to hold two trees,
    /// which pick each tree by itself, and their low plants as many of each, and their trees are
    /// of the same kinds, but not as many of each.
    #[test]
    fn a_district_s_trees_stand_in_stands() {
        let b = standard();
        let cat = Catalogue::standard();
        let (pal, look) = (Palette::standard(), crate::look::Look::standard());
        let st = Standing::of(cat, &look);
        let alone = Standing { stands: crate::look::Stands { apart: 1e-3, blend: 0.0, ..look.stands }, tall: st.tall.clone() };
        for d in [6, 7] {
            let [stood, picked] = [&st, &alone].map(|st| plants(&b.districts[d], cat, st, &pal, &|_, _| 0.0, &|_, _| true).1);
            let of = |counts: &[usize], tall: bool| -> usize { counts.iter().zip(&st.tall).filter(|&(_, &t)| t == tall).map(|(n, _)| n).sum() };
            assert_eq!(of(&stood, true), of(&picked, true));
            for (i, (s, p)) in stood.iter().zip(&picked).enumerate() {
                assert_eq!(*s > 0, *p > 0, "{}", cat.plants[i].name);
                if !st.tall[i] {
                    assert_eq!(s, p, "{}", cat.plants[i].name);
                }
            }
            assert_ne!(stood, picked);
        }
    }

    /// A district leaves out a plant that would be fewer than one in twenty of its plants
    /// (`living::RARE`; Lexi, 7 December 2026: "a few of the trees in some biomes"): London's grows
    /// its oak, beech, ash and birch, the holly and the hazel under them (the woods' floor, judged
    /// among its own plants), and none of the seven kinds that would each be about a hundredth, Singapore's its giant alone (the palm and the tree fern left out, and Brazil's
    /// Atlantic forest and embaúba not of its part of the world: `Plant::realms`),
    /// Rome's its pines, olives and lentisk (its cypress, a twelfth of its trees, would be of some
    /// three of the district's 25 stands, and is of none since they follow the land, the
    /// hundred-and-forty-seventh round), Yakutsk's its larch and birch, Astrakhan's its
    /// camelthorn, its wormwoods and its joint-firs (the sands' saxaul and calligonum too few beside
    /// them since the eighty-first round; the joint-firs since the hundred-and-thirty-ninth); and
    /// each as thickly as with all of them.
    #[test]
    fn each_district_leaves_out_its_rare_plants() {
        let b = standard();
        let cat = Catalogue::standard();
        let pal = Palette::standard();
        let st = Standing::of(cat, &crate::look::Look::standard());
        let slots = (b.side as usize * SLOTS).pow(2) as f32;
        for (d, kinds) in [
            // (under its giants, Asia's treelets and gingers)
            (0, &["rainforest giant", "melastomes and custard apples", "gingers and wild bananas"][..]),
            (4, &["camelthorn", "desert wormwoods", "joint-firs"][..]),
            // (Rome's coast's macchia has Doñana's lentisk)
            (5, &["mediterranean pine", "olive and holm oak", "lentisk"][..]),
            (6, &["oak", "beech", "ash", "birch", "holly", "hazel"][..]),
            (7, &["larch", "birch"][..]),
        ] {
            let name = b.districts[d].name(cat);
            let (_, counts) = plants(&b.districts[d], cat, &st, &pal, &|_, _| 0.0, &|_, _| true);
            let grown: Vec<&str> = cat.plants.iter().zip(&counts).filter(|&(_, &n)| n > 0).map(|(p, _)| p.name.as_str()).collect();
            assert_eq!(grown, kinds, "{name}: {counts:?}");
            // as thickly as all its plants would grow: give or take four times the spread of a
            // count of so many slots
            let share: f32 = cat.shares(&cat.places[b.districts[d].place].climate()).iter().sum();
            // (of the slots' own plants: those under the trees are on top of them)
            let first: usize = counts.iter().zip(&cat.plants).filter(|(_, p)| !p.grows_in.under()).map(|(n, _)| n).sum();
            let (drawn, would) = (first as f32, share * slots);
            let spread = (would * (1.0 - share)).sqrt();
            assert!((drawn - would).abs() < 4.0 * spread + 2.0, "{name}: {drawn} drawn, {would:.0} would be");
        }
    }
}
