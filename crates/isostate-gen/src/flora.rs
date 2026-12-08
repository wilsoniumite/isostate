//! The wild plants of other climates: the rainforest's giants, palms, the
//! savanna's flat-topped acacias, cacti and the low grey shrubs of the
//! deserts, the olive and the cypress of the Mediterranean, spruce, larch and
//! birch of the boreal forest, and the dwarf shrubs of the tundra; and the
//! trees of the Swedish High Coast at Örnsköldsvik, the first real place given
//! its own (Lexi, 4 December 2026): the Scots pine, the aspen, the grey alder,
//! the rowan and the juniper, beside the spruce and the birch. The woods' own
//! broadleaf (`trees::tree`) stands for the temperate forest's oak.
//!
//! Then two more real places (Lexi, 7 December 2026: "go for Coalbrookdale
//! and Ouro Preto"). The Severn's gorge at Coalbrookdale has the ash, the
//! willow and the alder by its water, the yew on its limestone, the holly
//! and the hawthorn, and the hazel under the oaks. Ouro Preto, high in Minas
//! Gerais, has the Atlantic forest in its valleys (the rainforest giant), and
//! in it the ipê, which flowers yellow while it is bare in the dry season,
//! the embaúba with its silver leaves, and the tree fern; the candeia on its
//! stony slopes, the twisted trees of the cerrado, and on its quartzite
//! ridges the canela-de-ema, a fibrous stem with tufts of stiff leaves.
//!
//! And Pittsburgh's (Lexi, 7 December 2026: "Add Pittsburgh next"), the broadleaf woods of the
//! Allegheny plateau's hills and ravines, beside the oak (its oaks and hickories) and the willow
//! (the black willow of its rivers' banks): the maple, the sugar, the red and the silver, with the
//! beech and the black cherry drawn as it; the tulip tree, the tallest of them, in the coves; the
//! eastern hemlock, dark in the ravines; and the sycamore, its white limbs along the rivers.
//!
//! And the Sundarbans' (Lexi, 7 December 2026: "go for 2 and 7 from list one"), the mangrove
//! forest of the Ganges' delta, where the tides come up the channels twice a day: the sundari, the
//! forest's own tree, buttressed and dense, its leaves silver underneath; the keora, the pioneer of
//! the new mudbanks, its branchlets hanging; the baen, grey-green and spreading, by the sea; the
//! gewa, the commonest, which sheds its leaves in the dry season; the golpata, the nipa palm, its
//! fronds rising straight from the mud with no stem; the hental, a clump of short spiny palms on the
//! higher ground; and the goran, a thicket of shrubs on their stilt roots. Their breathing roots
//! stand a hand or two out of the mud, finer than any view draws, and are not drawn.
//!
//! And Ballarat's (Lexi, 7 December 2026: "go for 2 and 7 from list one"), the eucalypt woods of
//! the Victorian goldfields' hills and the grassy woodland of the basalt plain: the manna gum,
//! smooth and white above a rough grey stocking, its bark hanging in ribbons from the forks, the
//! koala's tree; the messmate, rough and stringy to its small branches; the peppermint, grey and
//! fibrous under a soft, weeping crown; the swamp gum of the wet flats, dense and dark; the
//! blackwood, a dark, dense wattle; the silver wattle, feathery and grey-green, and gold with its
//! flowers in late winter (`Greenery::blossom`); and the drooping sheoak of the stony rises.
//! Every one of them is evergreen. A koala sits in a eucalypt's fork (`Form::fork`).
//!
//! And Cairo's (Lexi, 7 December 2026: "and Cairo from the second one"), the Nile's valley at the
//! head of its delta, where no rain to speak of falls and only the river waters the land: the date
//! palm, the valley's commonest tree, in lines along the canals and the fields' edges and in
//! groves, a slender stem rough with the old leaves' bases under a dense head of stiff, grey-green
//! feather-leaves, its dates hanging under the head on orange stalks while they ripen, from the
//! middle of August to the middle of October, red or yellow as the kind is (`Greenery::blossom`);
//! the sunt, the Nile acacia, dark and dense by the canals; and the tamarisk of the banks and the
//! salty ground, a big shrub of fine grey-green twigs. The willow by the water stands for the
//! safsaf willow of the banks. All of them are evergreen there, the river watering them through
//! the year.
//!
//! Which of them grows where is not decided here: the viewer's catalogue of
//! living things (`isostate-viewer/assets/living.toml`, `living.rs`) reads a
//! place's climate and names a form by its `name` (Lexi, 4 December 2026: a
//! head start on the flora and fauna of the globe, made so it slots into it).
//!
//! The sizes are the woods' trees': a form of size 1 is about as tall as the
//! broadleaf of size 1 (0.11 units) where it is a tree, and as low as the
//! heath's bushes where it is a shrub. Like the woods' trees, a form that
//! sheds its leaves builds its crown into `leaves` and its bare limbs into
//! `bare`, so that the viewer turns it with the seasons; the rest are
//! evergreen. Their colours are the look file's `[flora]`.

use glam::Vec3;

use crate::colour::{shade, Rgba};
use crate::palette::Palette;
use crate::site::Site;
use crate::trees::{limb_tips, limbs, tree, Greenery, Species, Tree};

/// A plant's form: what it is built as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    /// the woods' broadleaf, as the temperate forest's oak and beech
    Oak,
    /// the woods' conifer, as the pine of the temperate and boreal forests
    Pine,
    /// a rainforest tree that stands over the canopy, its crown in layers
    RainforestGiant,
    /// a palm: a slim leaning stem and a head of fronds
    Palm,
    /// a flat-topped acacia of the savanna
    Acacia,
    /// a column cactus with two arms
    Cactus,
    /// a low grey bush of the deserts (saltbush, creosote)
    DryShrub,
    /// the olive and the holm oak: a short trunk under a round grey-green crown
    Olive,
    /// a cypress: a tall dark column
    Cypress,
    /// the spruce of the boreal forest: narrow, in tiers
    Spruce,
    /// the larch, a conifer that turns gold and sheds its needles
    Larch,
    /// the birch: a white stem and a light crown, bare in winter
    Birch,
    /// the dwarf willow and birch of the tundra, in low mats
    DwarfShrub,
    /// the Scots pine: a tall bare stem, orange above, under a high flat crown
    ScotsPine,
    /// the aspen: a slim pale stem and a narrow crown high on it, bare in winter
    Aspen,
    /// the grey alder of shores and streams: a few grey stems and a dark round crown
    GreyAlder,
    /// the rowan: a small tree with a light crown and bunches of red berries
    Rowan,
    /// the juniper: a dark upright bush of the dry pine heaths and the shore's rocks
    Juniper,
    /// the ash: a tall pale stem under a high, open crown, bare in winter
    Ash,
    /// a willow by the water: a short leaning trunk and a round grey-green head, bare in winter
    Willow,
    /// the yew: a short red-brown trunk under a broad crown, nearly black
    Yew,
    /// the holly: a dark, glossy cone, with red berries
    Holly,
    /// the hawthorn: a small crooked tree with a dense crown and dark red haws, bare in winter
    Hawthorn,
    /// the hazel: a fountain of straight stems from one root, bare in winter
    Hazel,
    /// the ipê: bare in the dry season, and then in flower, yellow or pink
    Ipe,
    /// the embaúba (Cecropia): a pale ringed stem, a few arms, each with an umbrella of silver leaves
    Cecropia,
    /// the candeia of the stony slopes: a twisted stem and an open grey-green crown
    Candeia,
    /// a twisted tree of the cerrado, its crooked limbs under a sparse crown, bare late in the dry season
    CerradoTree,
    /// a tree fern: a dark stem and a crown of arching fronds
    TreeFern,
    /// the canela-de-ema (Vellozia) of the quartzite ridges: a forked fibrous stem with a tuft of stiff leaves on each arm
    Vellozia,
    /// a maple (the sugar, the red and the silver): a straight grey stem and a dense crown, taller than it is wide, bare in winter
    Maple,
    /// the tulip tree: the tallest of the broadleaves, a long straight stem clear to a high narrow crown, bare in winter
    TulipTree,
    /// the eastern hemlock: a broad dark cone, soft-edged, its leader nodding at the top
    Hemlock,
    /// the sycamore of the riversides: a massive stem, brown below and white above, and white limbs under a broad open crown, bare in winter
    Sycamore,
    /// the sundari of the Sundarbans: a grey stem on plank buttresses under a dense round crown, dark green and silver underneath
    Sundari,
    /// the keora, the pioneer of the delta's new mud: a tall pale crown with its branchlets hanging
    Keora,
    /// the baen (Avicennia) of the mudbanks by the sea: a short crooked stem under a broad grey-green crown
    Baen,
    /// the gewa: a grey stem and an open crown, bare for a while in the dry season
    Gewa,
    /// the golpata, the nipa palm: no stem, its long fronds rising straight from the mud
    Golpata,
    /// the hental, the mangrove's date palm: a clump of short spiny stems, each with a head of stiff fronds
    Hental,
    /// the goran: a dense bush on a cone of small stilt roots, in thickets
    Goran,
    /// a smooth-barked gum (the manna gum, the candlebark): a tall stem, rough and grey at its
    /// foot and smooth and white above, forking into pale limbs, each with a clump of hanging
    /// leaves, the sky through the crown between them; ribbons of shed bark hang from the forks
    SmoothGum,
    /// a stringybark (the messmate, the scentbark): a straight stem in thick, rough, brown-grey bark
    /// up into its limbs, and a denser, darker crown than the smooth gum's
    Stringybark,
    /// a peppermint (the narrow-leaf and the broad-leaved): a grey, fibrous stem and a soft crown
    /// of fine, dull green leaves, its clumps hanging
    Peppermint,
    /// the swamp gum of the wet flats: a smooth, pale grey stem over a rough foot, and a dense,
    /// dark, glossy crown, lower than the manna gum's
    SwampGum,
    /// the blackwood: a straight, dark, furrowed stem and a dense, dark crown, taller than it is
    /// broad
    Blackwood,
    /// a wattle (the silver, the black): a slender stem forking low under a rounded crown of
    /// feathery, silvery grey-green leaves, gold all over with its flowers in late winter
    Wattle,
    /// the drooping sheoak of the stony rises: a short dark stem and a crown of fine grey-green
    /// branchlets hanging round it
    Sheoak,
    /// the date palm: a slender stem, rough with the old leaves' bases, leaning a little under a
    /// dense round head of stiff, grey-green feather-leaves, the young rising, the grown spreading
    /// and the oldest hanging; its dates hang under the head on orange stalks while they ripen
    DatePalm,
    /// the sunt, the Nile acacia of the canals' banks: a short, near-black, fissured stem forking
    /// low into dark limbs under a dense, dark crown, broader than it is tall and flat on top
    Sunt,
    /// a tamarisk of the banks and the salty ground: a few thin reddish-brown stems from one root,
    /// leaning out, each under a soft plume of fine grey-green twigs
    Tamarisk,
}

impl Form {
    pub const ALL: [Form; 51] = [
        Form::Oak,
        Form::Pine,
        Form::RainforestGiant,
        Form::Palm,
        Form::Acacia,
        Form::Cactus,
        Form::DryShrub,
        Form::Olive,
        Form::Cypress,
        Form::Spruce,
        Form::Larch,
        Form::Birch,
        Form::DwarfShrub,
        Form::ScotsPine,
        Form::Aspen,
        Form::GreyAlder,
        Form::Rowan,
        Form::Juniper,
        Form::Ash,
        Form::Willow,
        Form::Yew,
        Form::Holly,
        Form::Hawthorn,
        Form::Hazel,
        Form::Ipe,
        Form::Cecropia,
        Form::Candeia,
        Form::CerradoTree,
        Form::TreeFern,
        Form::Vellozia,
        Form::Maple,
        Form::TulipTree,
        Form::Hemlock,
        Form::Sycamore,
        Form::Sundari,
        Form::Keora,
        Form::Baen,
        Form::Gewa,
        Form::Golpata,
        Form::Hental,
        Form::Goran,
        Form::SmoothGum,
        Form::Stringybark,
        Form::Peppermint,
        Form::SwampGum,
        Form::Blackwood,
        Form::Wattle,
        Form::Sheoak,
        Form::DatePalm,
        Form::Sunt,
        Form::Tamarisk,
    ];

    /// The name the catalogue knows it by.
    pub fn name(self) -> &'static str {
        match self {
            Form::Oak => "oak",
            Form::Pine => "pine",
            Form::RainforestGiant => "rainforest giant",
            Form::Palm => "palm",
            Form::Acacia => "acacia",
            Form::Cactus => "cactus",
            Form::DryShrub => "dry shrub",
            Form::Olive => "olive",
            Form::Cypress => "cypress",
            Form::Spruce => "spruce",
            Form::Larch => "larch",
            Form::Birch => "birch",
            Form::DwarfShrub => "dwarf shrub",
            Form::ScotsPine => "scots pine",
            Form::Aspen => "aspen",
            Form::GreyAlder => "grey alder",
            Form::Rowan => "rowan",
            Form::Juniper => "juniper",
            Form::Ash => "ash",
            Form::Willow => "willow",
            Form::Yew => "yew",
            Form::Holly => "holly",
            Form::Hawthorn => "hawthorn",
            Form::Hazel => "hazel",
            Form::Ipe => "ipe",
            Form::Cecropia => "cecropia",
            Form::Candeia => "candeia",
            Form::CerradoTree => "cerrado tree",
            Form::TreeFern => "tree fern",
            Form::Vellozia => "vellozia",
            Form::Maple => "maple",
            Form::TulipTree => "tulip tree",
            Form::Hemlock => "hemlock",
            Form::Sycamore => "sycamore",
            Form::Sundari => "sundari",
            Form::Keora => "keora",
            Form::Baen => "baen",
            Form::Gewa => "gewa",
            Form::Golpata => "golpata",
            Form::Hental => "hental",
            Form::Goran => "goran",
            Form::SmoothGum => "smooth gum",
            Form::Stringybark => "stringybark",
            Form::Peppermint => "peppermint",
            Form::SwampGum => "swamp gum",
            Form::Blackwood => "blackwood",
            Form::Wattle => "wattle",
            Form::Sheoak => "sheoak",
            Form::DatePalm => "date palm",
            Form::Sunt => "sunt",
            Form::Tamarisk => "tamarisk",
        }
    }

    pub fn named(name: &str) -> Option<Form> {
        Form::ALL.into_iter().find(|f| f.name() == name)
    }

    /// Whether it sheds its leaves in winter, or in the dry season where that is the year's
    /// hard time (its crown in `leaves`, its limbs in `bare`).
    pub fn sheds(self) -> bool {
        matches!(
            self,
            Form::Oak
                | Form::Larch
                | Form::Birch
                | Form::Aspen
                | Form::GreyAlder
                | Form::Rowan
                | Form::Ash
                | Form::Willow
                | Form::Hawthorn
                | Form::Hazel
                | Form::Ipe
                | Form::CerradoTree
                | Form::Maple
                | Form::TulipTree
                | Form::Sycamore
                | Form::Gewa
        )
    }

    /// Whether it is drawn with its flowers over its crown, or its fruit (`Greenery::blossom`),
    /// which the viewer shows only in the weeks it is in flower or its fruit ripens (the
    /// catalogue's `blooms`): the wattle's gold, the date palm's bunches of dates (`fruits`).
    pub fn blossoms(self) -> bool {
        matches!(self, Form::Wattle | Form::DatePalm)
    }

    /// Whether what it shows in its weeks (`blossoms`) is its fruit and not its flowers: the date
    /// palm's dates, which hang on it while they ripen, as the months cool after the summer.
    pub fn fruits(self) -> bool {
        self == Form::DatePalm
    }

    /// Where a koala sits in it (`Perch`), for the eucalypts it lives in and eats (the manna gum
    /// most, and the messmate, the peppermint and the swamp gum): in the fork, where the stem
    /// divides into its limbs, out of the wind and the sun under the crown.
    pub fn perch(self) -> Option<Perch> {
        let (high, stem, facing) = match self {
            // (between the limbs that go up behind and to the far side, clear of the ribbons of
            // bark that hang either side of the fork and of the lower limb's clump)
            Form::SmoothGum => (SMOOTH_GUM_FORK, 0.004, 3.38),
            Form::Stringybark => (STRINGYBARK_FORK, 0.0048, 1.14),
            Form::Peppermint => (PEPPERMINT_FORK, 0.00433, 2.22),
            Form::SwampGum => (SWAMP_GUM_FORK, 0.00452, 1.64),
            _ => return None,
        };
        Some(Perch { high, stem, facing })
    }
}

/// Where a koala sits in a eucalypt's fork, at the tree's size 1 (`Form::perch`): how high the
/// fork is, how far the stem's side stands from its middle there (between its corners and its
/// flats: its back against it), and which way from the stem it sits, from the way the tree is
/// turned (`Plant::turn`): in the widest gap between the limbs that go up from the fork, facing
/// out of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Perch {
    pub high: f32,
    pub stem: f32,
    pub facing: f32,
}

/// The heights of the eucalypts' forks, at size 1 (`Form::perch`).
const SMOOTH_GUM_FORK: f32 = 0.066;
const STRINGYBARK_FORK: f32 = 0.064;
const PEPPERMINT_FORK: f32 = 0.052;
const SWAMP_GUM_FORK: f32 = 0.05;

/// One plant.
#[derive(Clone, Copy, Debug)]
pub struct Plant {
    pub form: Form,
    /// 1 is the size of the woods' trees, about 0.6 to 1.3 as they stand
    pub size: f32,
    /// a number of its own from 0 to 1: which of its greens, how it leans
    pub tint: f32,
    /// how it is turned about the upright, in radians
    pub turn: f32,
}

/// Build a plant standing at the site's origin.
pub fn plant(green: &mut Greenery, site: &Site, pl: &Plant, pal: &Palette) {
    let (p, s, t) = (site.origin, pl.size, pl.turn);
    let f = &pal.flora;
    // a lean of its own, for what leans
    let (sin, cos) = t.sin_cos();
    let lean = Vec3::new(cos, 0.0, sin);
    let var = |c: Rgba, k: f32| shade(c, 0.9 + 0.2 * ((pl.tint * k).fract()));
    match pl.form {
        Form::Oak => tree(green, site, &Tree { species: Species::Broadleaf, size: s, tint: pl.tint, turn: t }, pal),
        Form::Pine => tree(green, site, &Tree { species: Species::Conifer, size: s, tint: pl.tint, turn: t }, pal),
        Form::RainforestGiant => {
            let b = &mut green.evergreen;
            let crown = var(*f.rainforest, 7.3);
            b.frustum(p, 0.011 * s, 0.006 * s, 0.13 * s, 4, *f.rainforest_bark, None);
            // a lower layer off to one side, and the broad top over it
            b.ball(p + Vec3::Y * 0.092 * s + lean * 0.02 * s, 0.05 * s, 0.024 * s, 6, 3, shade(crown, 0.85), t);
            b.ball(p + Vec3::Y * 0.132 * s, 0.072 * s, 0.03 * s, 7, 3, crown, t + 1.1);
        }
        Form::Palm => {
            let b = &mut green.evergreen;
            // the stem bends as it rises: three lengths, each leaning further
            let pts = [p, p + Vec3::Y * 0.04 * s + lean * 0.006 * s, p + Vec3::Y * 0.078 * s + lean * 0.018 * s, p + Vec3::Y * 0.105 * s + lean * 0.034 * s];
            for w in pts.windows(2) {
                b.beam(w[0], w[1], 0.007 * s, *f.palm_stem);
            }
            let top = pts[3];
            let frond = var(*f.palm, 5.1);
            for i in 0..7 {
                let a = t + i as f32 * std::f32::consts::TAU / 7.0;
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let side = Vec3::new(-a.sin(), 0.0, a.cos()) * 0.009 * s;
                let mid = top + out * 0.028 * s + Vec3::Y * 0.006 * s;
                let tip = top + out * 0.055 * s - Vec3::Y * 0.022 * s;
                let k = shade(frond, 0.9 + 0.1 * (i % 3) as f32);
                two_sided(b, [top - side * 0.4, mid - side, mid + side, top + side * 0.4], k);
                two_sided_tri(b, [mid - side, tip, mid + side], shade(k, 0.92));
            }
        }
        Form::Acacia => {
            let b = &mut green.evergreen;
            let bark = *f.acacia_bark;
            let fork = p + Vec3::Y * 0.035 * s + lean * 0.006 * s;
            b.beam(p, fork, 0.009 * s, bark);
            // three limbs spread up and out to the flat crown
            for i in 0..3 {
                let a = t + i as f32 * 2.1;
                let to = fork + Vec3::new(a.cos() * 0.035 * s, 0.035 * s, a.sin() * 0.035 * s);
                b.beam(fork, to, 0.005 * s, bark);
            }
            b.ball(p + Vec3::Y * 0.075 * s + lean * 0.006 * s, 0.07 * s, 0.011 * s, 8, 2, var(*f.acacia, 3.7), t);
        }
        Form::Cactus => {
            let b = &mut green.evergreen;
            let c = var(*f.cactus, 2.9);
            b.frustum(p, 0.0065 * s, 0.006 * s, 0.062 * s, 6, c, None);
            b.ball(p + Vec3::Y * 0.062 * s, 0.006 * s, 0.005 * s, 6, 2, c, t);
            // an arm each side, out and up, at heights of their own
            for (k, (h, up)) in [(0.022, 0.024), (0.032, 0.018)].into_iter().enumerate() {
                let a = t + k as f32 * std::f32::consts::PI;
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let elbow = p + Vec3::Y * h * s + out * 0.016 * s;
                b.beam(p + Vec3::Y * h * s, elbow, 0.008 * s, shade(c, 0.95));
                b.frustum(elbow - Vec3::Y * 0.003 * s, 0.0045 * s, 0.004 * s, up * s, 6, c, None);
                b.ball(elbow + Vec3::Y * (up - 0.003) * s, 0.004 * s, 0.0035 * s, 5, 2, c, t);
            }
        }
        Form::DryShrub => {
            let b = &mut green.evergreen;
            let c = var(*f.dry_shrub, 4.3);
            b.ball(p + Vec3::Y * 0.007 * s, 0.02 * s, 0.009 * s, 5, 2, c, t);
            b.ball(p + Vec3::Y * 0.005 * s + lean * 0.016 * s, 0.012 * s, 0.006 * s, 5, 2, shade(c, 1.08), t + 2.0);
        }
        Form::Olive => {
            let b = &mut green.evergreen;
            b.frustum(p, 0.009 * s, 0.006 * s, 0.034 * s, 4, *f.olive_bark, None);
            b.ball(p + Vec3::Y * 0.048 * s + lean * 0.004 * s, 0.042 * s, 0.026 * s, 6, 3, var(*f.olive, 6.1), t);
        }
        Form::Cypress => {
            let b = &mut green.evergreen;
            b.frustum(p, 0.004 * s, 0.003 * s, 0.012 * s, 3, *pal.foliage.trunk, None);
            b.frustum(p + Vec3::Y * 0.008 * s, 0.013 * s, 0.002 * s, 0.12 * s, 6, var(*f.cypress, 3.3), None);
        }
        Form::Spruce => {
            let b = &mut green.evergreen;
            let c = var(*f.spruce, 4.7);
            b.frustum(p, 0.005 * s, 0.003 * s, 0.03 * s, 3, *pal.foliage.trunk, None);
            for (i, (y, r, h)) in [(0.012, 0.034, 0.055), (0.045, 0.026, 0.05), (0.078, 0.017, 0.048)].into_iter().enumerate() {
                b.frustum(p + Vec3::Y * y * s, r * s, 0.0, h * s, 6, shade(c, 1.0 + 0.06 * i as f32), None);
            }
        }
        Form::Larch => {
            green.evergreen.frustum(p, 0.006 * s, 0.0, 0.11 * s, 3, *f.larch_bark, None);
            green.leaves.frustum(p + Vec3::Y * 0.018 * s, 0.036 * s, 0.0, 0.088 * s, 6, var(*f.larch, 5.9), None);
            limbs(&mut green.bare, p, s * 0.85, t, *f.larch_bark);
        }
        Form::Birch => {
            green.evergreen.frustum(p, 0.0055 * s, 0.0, 0.1 * s, 4, *f.birch_bark, None);
            green.leaves.ball(p + Vec3::Y * 0.07 * s, 0.032 * s, 0.04 * s, 5, 3, var(*f.birch, 6.7), t);
            limbs(&mut green.bare, p, s * 0.8, t, *f.birch_bark);
        }
        Form::DwarfShrub => {
            let b = &mut green.evergreen;
            let c = var(*f.dwarf_shrub, 3.1);
            for i in 0..3 {
                let a = t + i as f32 * 2.2;
                let at = p + Vec3::new(a.cos(), 0.0, a.sin()) * 0.009 * s * i as f32;
                b.ball(at + Vec3::Y * 0.003 * s, 0.011 * s, 0.004 * s, 5, 2, shade(c, 0.92 + 0.08 * i as f32), t);
            }
        }
        Form::ScotsPine => {
            let b = &mut green.evergreen;
            // the stem grey-brown low down and orange where the bark thins, bare to the crown
            b.frustum(p, 0.0065 * s, 0.0045 * s, 0.05 * s, 4, *f.scots_pine_bark, None);
            b.frustum(p + Vec3::Y * 0.05 * s, 0.0045 * s, 0.0025 * s, 0.05 * s, 4, shade(*f.scots_pine_bark, 1.25), None);
            // the crown: flat, uneven clumps on the top third, one leaning off to a side
            let c = var(*f.scots_pine, 5.3);
            let side = Vec3::new(-sin, 0.0, cos);
            b.ball(p + Vec3::Y * 0.102 * s + lean * 0.004 * s, 0.021 * s, 0.0075 * s, 6, 2, c, t);
            b.ball(p + Vec3::Y * 0.09 * s + lean * 0.015 * s + side * 0.005 * s, 0.014 * s, 0.006 * s, 6, 2, shade(c, 0.9), t + 1.3);
            b.ball(p + Vec3::Y * 0.082 * s - lean * 0.011 * s - side * 0.007 * s, 0.011 * s, 0.005 * s, 5, 2, shade(c, 0.95), t + 2.1);
        }
        Form::Aspen => {
            green.evergreen.frustum(p, 0.0048 * s, 0.002 * s, 0.105 * s, 4, *f.aspen_bark, None);
            green.leaves.ball(p + Vec3::Y * 0.08 * s + lean * 0.002 * s, 0.017 * s, 0.03 * s, 6, 3, var(*f.aspen, 4.9), t);
            limbs(&mut green.bare, p, s * 0.85, t, *f.aspen_bark);
        }
        Form::GreyAlder => {
            // two or three stems from one root, each leaning a little out
            let bark = *f.alder_bark;
            let stems = 2 + (pl.tint * 7.0) as usize % 2;
            for i in 0..stems {
                let a = t + i as f32 * std::f32::consts::TAU / stems as f32;
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                green.evergreen.beam(p, p + Vec3::Y * 0.05 * s + out * 0.008 * s, 0.006 * s, bark);
            }
            let c = var(*f.alder, 3.9);
            green.leaves.ball(p + Vec3::Y * 0.056 * s, 0.025 * s, 0.026 * s, 6, 3, c, t);
            green.leaves.ball(p + Vec3::Y * 0.066 * s + lean * 0.011 * s, 0.016 * s, 0.016 * s, 5, 2, shade(c, 1.07), t + 1.7);
            limbs(&mut green.bare, p, s * 0.7, t, bark);
        }
        Form::Rowan => {
            green.evergreen.frustum(p, 0.004 * s, 0.0025 * s, 0.036 * s, 4, *f.rowan_bark, None);
            let crown = p + Vec3::Y * 0.052 * s;
            green.leaves.ball(crown, 0.024 * s, 0.02 * s, 6, 3, var(*f.rowan, 6.3), t);
            // bunches of berries on the crown's outside, which go with its leaves
            for i in 0..5 {
                let a = t + i as f32 * 1.26;
                let up = 0.004 * s * (i % 3) as f32;
                let at = crown + Vec3::new(a.cos() * 0.02 * s, up - 0.004 * s, a.sin() * 0.02 * s);
                green.leaves.ball(at, 0.0045 * s, 0.0035 * s, 4, 2, *f.rowan_berries, t + i as f32);
            }
            limbs(&mut green.bare, p, s * 0.6, t, *f.rowan_bark);
        }
        Form::Juniper => {
            let b = &mut green.evergreen;
            let c = var(*f.juniper, 2.7);
            b.frustum(p, 0.0095 * s, 0.0022 * s, 0.042 * s, 5, c, None);
            b.frustum(p + lean * 0.008 * s, 0.0065 * s, 0.0018 * s, 0.028 * s, 5, shade(c, 1.1), None);
        }
        Form::Ash => {
            // a tall pale stem, and the crown high and open: a broad dome and two lesser clumps off it
            let bark = *f.ash_bark;
            let side = Vec3::new(-sin, 0.0, cos);
            green.evergreen.frustum(p, 0.0065 * s, 0.0025 * s, 0.1 * s, 4, bark, None);
            let c = var(*f.ash, 5.7);
            green.leaves.ball(p + Vec3::Y * 0.09 * s, 0.034 * s, 0.024 * s, 6, 3, c, t);
            green.leaves.ball(p + Vec3::Y * 0.078 * s + lean * 0.026 * s, 0.02 * s, 0.016 * s, 5, 2, shade(c, 1.06), t + 1.4);
            green.leaves.ball(p + Vec3::Y * 0.072 * s - lean * 0.018 * s + side * 0.016 * s, 0.017 * s, 0.014 * s, 5, 2, shade(c, 0.94), t + 2.6);
            limbs(&mut green.bare, p, s, t, bark);
        }
        Form::Willow => {
            // a short thick trunk leaning out over the water and a round grey-green head on it;
            // bare, the head is a fan of straight whips
            let bark = *f.willow_bark;
            let top = p + Vec3::Y * 0.032 * s + lean * 0.01 * s;
            green.evergreen.beam(p, top, 0.012 * s, bark);
            let c = var(*f.willow, 4.1);
            green.leaves.ball(top + Vec3::Y * 0.022 * s + lean * 0.004 * s, 0.036 * s, 0.026 * s, 7, 3, c, t);
            green.leaves.ball(top + Vec3::Y * 0.012 * s - lean * 0.02 * s, 0.02 * s, 0.016 * s, 5, 2, shade(c, 0.92), t + 1.9);
            for i in 0..7 {
                let a = t + i as f32 * std::f32::consts::TAU / 7.0;
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let reach = (0.016 + 0.005 * (i % 2) as f32) * s;
                green.bare.beam(top, top + out * reach + Vec3::Y * 0.034 * s, 0.004 * s, shade(bark, 1.0 + 0.05 * (i % 3) as f32));
            }
        }
        Form::Yew => {
            // a short, thick red-brown trunk under a broad crown that comes down low, nearly
            // black: the churchyard yew's colour
            let b = &mut green.evergreen;
            b.frustum(p, 0.01 * s, 0.007 * s, 0.026 * s, 5, *f.yew_bark, None);
            let c = var(*pal.foliage.yew, 3.7);
            b.ball(p + Vec3::Y * 0.046 * s, 0.042 * s, 0.03 * s, 7, 3, c, t);
            b.ball(p + Vec3::Y * 0.03 * s + lean * 0.026 * s, 0.024 * s, 0.018 * s, 6, 2, shade(c, 0.92), t + 1.2);
        }
        Form::Holly => {
            // a narrow dark cone, glossy, and a few red berries on its outside
            let b = &mut green.evergreen;
            b.frustum(p, 0.004 * s, 0.003 * s, 0.014 * s, 4, *pal.foliage.trunk, None);
            let c = var(*f.holly, 4.4);
            let (foot, high, r0, r1) = (0.01, 0.05, 0.021, 0.006);
            b.frustum(p + Vec3::Y * foot * s, r0 * s, r1 * s, high * s, 6, c, None);
            b.ball(p + Vec3::Y * (foot + high) * s, 0.009 * s, 0.01 * s, 5, 2, shade(c, 1.06), t);
            for i in 0..4 {
                let a = t + 0.4 + i as f32 * std::f32::consts::FRAC_PI_2;
                let h = 0.018 + 0.01 * (i % 3) as f32;
                // just outside the cone where it is at that height
                let r = r0 + (r1 - r0) * (h - foot) / high + 0.0015;
                b.ball(p + Vec3::new(a.cos() * r * s, h * s, a.sin() * r * s), 0.003 * s, 0.0028 * s, 4, 2, *f.holly_berries, t + i as f32);
            }
        }
        Form::Hawthorn => {
            // a short crooked stem, a dense crown wider than it is tall, and dark red haws
            let bark = *pal.foliage.bare_limb;
            let knee = p + Vec3::Y * 0.016 * s + lean * 0.005 * s;
            let fork = knee + Vec3::Y * 0.014 * s - lean * 0.004 * s;
            green.evergreen.beam(p, knee, 0.0075 * s, bark);
            green.evergreen.beam(knee, fork, 0.006 * s, bark);
            let c = var(*f.hawthorn, 3.3);
            let crown = fork + Vec3::Y * 0.016 * s;
            green.leaves.ball(crown, 0.03 * s, 0.02 * s, 6, 3, c, t);
            green.leaves.ball(crown + lean * 0.016 * s - Vec3::Y * 0.006 * s, 0.018 * s, 0.013 * s, 5, 2, shade(c, 0.93), t + 2.3);
            for i in 0..6 {
                let a = t + i as f32 * 1.05;
                let at = crown + Vec3::new(a.cos() * 0.028 * s, (0.004 * (i % 3) as f32 - 0.006) * s, a.sin() * 0.028 * s);
                green.leaves.ball(at, 0.0035 * s, 0.003 * s, 4, 2, *f.haws, t + i as f32);
            }
            limbs(&mut green.bare, p, s * 0.55, t, bark);
        }
        Form::Hazel => {
            // a fountain of straight stems from one root, each leaning out, under a low round
            // crown; bare, the twigs at their ends
            let bark = *f.hazel_bark;
            let stems = 5 + (pl.tint * 11.0) as usize % 3;
            for i in 0..stems {
                let a = t + i as f32 * std::f32::consts::TAU / stems as f32;
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let tip = p + Vec3::Y * (0.036 + 0.004 * (i % 2) as f32) * s + out * 0.014 * s;
                green.evergreen.beam(p, tip, 0.0032 * s, bark);
                green.bare.beam(tip, tip + out * 0.006 * s + Vec3::Y * 0.01 * s, 0.0022 * s, bark);
            }
            let c = var(*f.hazel, 6.9);
            green.leaves.ball(p + Vec3::Y * 0.038 * s, 0.03 * s, 0.017 * s, 6, 3, c, t);
            green.leaves.ball(p + Vec3::Y * 0.03 * s + lean * 0.02 * s, 0.018 * s, 0.013 * s, 5, 2, shade(c, 1.07), t + 0.8);
        }
        Form::Ipe => {
            // a straight stem forking into an open crown. In the dry season it is bare, and then
            // it flowers: yellow, or pink for some (the ipê-roxo), a cluster at the end of each limb
            let bark = *f.ipe_bark;
            let side = Vec3::new(-sin, 0.0, cos);
            green.evergreen.frustum(p, 0.006 * s, 0.003 * s, 0.07 * s, 4, bark, None);
            let c = var(*f.ipe, 4.6);
            green.leaves.ball(p + Vec3::Y * 0.085 * s + lean * 0.01 * s, 0.03 * s, 0.018 * s, 6, 3, c, t);
            green.leaves.ball(p + Vec3::Y * 0.078 * s - lean * 0.016 * s + side * 0.01 * s, 0.022 * s, 0.015 * s, 5, 2, shade(c, 0.94), t + 1.7);
            let reach = s * 0.95;
            limbs(&mut green.bare, p, reach, t, bark);
            let bloom = if (pl.tint * 13.0).fract() < 0.2 { *f.ipe_pink } else { *f.ipe_flowers };
            for (i, tip) in limb_tips(p, reach, t).into_iter().enumerate() {
                green.bare.ball(tip, 0.012 * s, 0.009 * s, 5, 2, shade(bloom, 0.94 + 0.04 * (i % 3) as f32), t + i as f32);
            }
            green.bare.ball(p + Vec3::Y * 0.088 * s, 0.02 * s, 0.012 * s, 6, 2, shade(bloom, 0.9), t);
        }
        Form::Cecropia => {
            // a slim pale stem that forks high into a few upturned arms, each holding an umbrella
            // of big leaves, silver as the embaúba-prateada's are
            let b = &mut green.evergreen;
            let stem = *f.cecropia_stem;
            let fork = p + Vec3::Y * 0.07 * s;
            b.frustum(p, 0.0045 * s, 0.0032 * s, 0.07 * s, 4, stem, None);
            let c = var(*f.cecropia, 3.9);
            let arms = 3 + (pl.tint * 5.0) as usize % 2;
            for i in 0..arms {
                let a = t + i as f32 * std::f32::consts::TAU / arms as f32;
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let elbow = fork + out * 0.014 * s + Vec3::Y * 0.004 * s;
                let tip = elbow + out * 0.004 * s + Vec3::Y * 0.014 * s;
                b.beam(fork - Vec3::Y * 0.002 * s, elbow, 0.0035 * s, stem);
                b.beam(elbow, tip, 0.003 * s, stem);
                b.ball(tip + Vec3::Y * 0.002 * s, 0.017 * s, 0.005 * s, 7, 2, shade(c, 0.94 + 0.05 * (i % 2) as f32), t + i as f32);
            }
        }
        Form::Candeia => {
            // a short stem twisting up to an open, uneven crown, grey-green (its leaves are felted
            // white underneath)
            let bark = *f.candeia_bark;
            let side = Vec3::new(-sin, 0.0, cos);
            let knee = p + Vec3::Y * 0.02 * s + lean * 0.006 * s;
            let fork = knee + Vec3::Y * 0.018 * s - lean * 0.002 * s + side * 0.005 * s;
            let b = &mut green.evergreen;
            b.beam(p, knee, 0.0065 * s, bark);
            b.beam(knee, fork, 0.0055 * s, bark);
            let c = var(*f.candeia, 5.2);
            b.ball(fork + Vec3::Y * 0.014 * s + lean * 0.008 * s, 0.024 * s, 0.012 * s, 6, 2, c, t);
            b.ball(fork + Vec3::Y * 0.006 * s - lean * 0.014 * s - side * 0.006 * s, 0.017 * s, 0.009 * s, 5, 2, shade(c, 0.92), t + 1.5);
            b.ball(fork + Vec3::Y * 0.02 * s - lean * 0.004 * s + side * 0.012 * s, 0.014 * s, 0.008 * s, 5, 2, shade(c, 1.06), t + 2.8);
        }
        Form::CerradoTree => {
            // a crooked stem in thick corky bark and crooked limbs off it, under a sparse crown of
            // stiff leaves in clumps; late in the dry season it stands bare
            let bark = *f.cerrado_bark;
            let side = Vec3::new(-sin, 0.0, cos);
            let a1 = p + Vec3::Y * 0.014 * s + lean * 0.006 * s;
            let a2 = a1 + Vec3::Y * 0.012 * s - lean * 0.008 * s + side * 0.003 * s;
            let a3 = a2 + Vec3::Y * 0.01 * s + lean * 0.004 * s;
            for (from, to, w) in [(p, a1, 0.0085), (a1, a2, 0.0075), (a2, a3, 0.006)] {
                green.evergreen.beam(from, to, w * s, bark);
            }
            let ends = [
                (a3, a3 + lean * 0.022 * s + side * 0.004 * s + Vec3::Y * 0.014 * s),
                (a2, a2 - lean * 0.02 * s - side * 0.01 * s + Vec3::Y * 0.016 * s),
                (a3, a3 + side * 0.016 * s + Vec3::Y * 0.018 * s),
            ];
            let c = var(*f.cerrado, 4.8);
            for (i, (from, end)) in ends.into_iter().enumerate() {
                // each limb jogs aside halfway out
                let jog = if i % 2 == 0 { side } else { -side };
                let mid = (from + end) * 0.5 + jog * 0.004 * s;
                green.evergreen.beam(from, mid, 0.004 * s, bark);
                green.evergreen.beam(mid, end, 0.0032 * s, bark);
                green.leaves.ball(end + Vec3::Y * 0.004 * s, (0.016 - 0.002 * i as f32) * s, 0.008 * s, 5, 2, shade(c, 0.93 + 0.06 * (i % 2) as f32), t + i as f32);
                for k in 0..2 {
                    let a = t + i as f32 * 2.1 + k as f32 * 2.6;
                    let out = Vec3::new(a.cos(), 0.0, a.sin());
                    green.bare.beam(end, end + out * 0.008 * s + Vec3::Y * 0.007 * s, 0.002 * s, bark);
                }
            }
        }
        Form::TreeFern => {
            // a dark fibrous stem and a crown of fronds arching out from its top, the young ones
            // uncurling in the middle
            let b = &mut green.evergreen;
            b.frustum(p, 0.0055 * s, 0.0045 * s, 0.06 * s, 5, *f.tree_fern_stem, None);
            let top = p + Vec3::Y * 0.06 * s;
            let frond = var(*f.tree_fern, 4.2);
            for i in 0..9 {
                let a = t + i as f32 * std::f32::consts::TAU / 9.0;
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let side = Vec3::new(-a.sin(), 0.0, a.cos()) * 0.007 * s;
                let mid = top + out * 0.02 * s + Vec3::Y * 0.009 * s;
                let tip = top + out * 0.04 * s - Vec3::Y * 0.006 * s;
                let k = shade(frond, 0.9 + 0.06 * (i % 3) as f32);
                two_sided(b, [top - side * 0.3, mid - side, mid + side, top + side * 0.3], k);
                two_sided_tri(b, [mid - side, tip, mid + side], shade(k, 0.94));
            }
            b.ball(top + Vec3::Y * 0.004 * s, 0.006 * s, 0.005 * s, 5, 2, shade(frond, 1.1), t);
        }
        Form::Vellozia => {
            // a thick fibrous stem, dark as if burnt, forking into two or three short arms, each
            // with a tuft of stiff grey-green leaves at its end
            let b = &mut green.evergreen;
            let stem = *f.vellozia_stem;
            let fork = p + Vec3::Y * 0.009 * s + lean * 0.002 * s;
            b.beam(p, fork, 0.005 * s, stem);
            let c = var(*f.vellozia, 3.6);
            let arms = 2 + (pl.tint * 9.0) as usize % 2;
            for i in 0..arms {
                let a = t + 0.5 + i as f32 * std::f32::consts::TAU / arms as f32;
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let tip = fork + out * 0.006 * s + Vec3::Y * (0.008 + 0.003 * (i % 2) as f32) * s;
                b.beam(fork, tip, 0.0035 * s, stem);
                b.ball(tip + Vec3::Y * 0.003 * s, 0.0065 * s, 0.0045 * s, 5, 2, shade(c, 0.95 + 0.06 * (i % 2) as f32), t + i as f32);
            }
        }
        Form::Maple => {
            // a straight grey stem to a dense crown, taller than it is wide: an egg, and a dome on it
            let bark = *f.maple_bark;
            green.evergreen.frustum(p, 0.008 * s, 0.0, 0.1 * s, 4, bark, None);
            let c = var(*f.maple, 5.4);
            green.leaves.ball(p + Vec3::Y * 0.064 * s, 0.042 * s, 0.04 * s, 6, 3, c, t);
            green.leaves.ball(p + Vec3::Y * 0.088 * s + lean * 0.004 * s, 0.026 * s, 0.018 * s, 6, 2, shade(c, 1.06), t + 1.2);
            limbs(&mut green.bare, p, s * 0.9, t, bark);
        }
        Form::TulipTree => {
            // a long straight stem, clear of limbs for half its height, and a high, narrow crown
            // over the woods' others
            let bark = *f.tulip_tree_bark;
            green.evergreen.frustum(p, 0.0085 * s, 0.002 * s, 0.14 * s, 4, bark, None);
            let c = var(*f.tulip_tree, 6.2);
            green.leaves.ball(p + Vec3::Y * 0.1 * s, 0.032 * s, 0.04 * s, 6, 3, c, t);
            green.leaves.ball(p + Vec3::Y * 0.128 * s - lean * 0.004 * s, 0.02 * s, 0.018 * s, 5, 2, shade(c, 1.07), t + 0.9);
            green.leaves.ball(p + Vec3::Y * 0.088 * s + lean * 0.018 * s, 0.016 * s, 0.014 * s, 5, 2, shade(c, 0.93), t + 2.2);
            limbs(&mut green.bare, p + Vec3::Y * 0.04 * s, s * 0.9, t, bark);
        }
        Form::Hemlock => {
            // a broad cone of soft tiers, each over the last, nearly black-green, and the leader
            // nodding over at the top
            let b = &mut green.evergreen;
            let c = var(*f.hemlock, 4.1);
            b.frustum(p, 0.0065 * s, 0.004 * s, 0.022 * s, 4, *pal.foliage.trunk, None);
            let tiers = [(0.01, 0.042, 0.25, 0.05), (0.034, 0.034, 0.25, 0.046), (0.058, 0.025, 0.25, 0.04), (0.08, 0.015, 0.0, 0.03)];
            for (i, (y, r, narrows, h)) in tiers.into_iter().enumerate() {
                b.frustum(p + Vec3::Y * y * s, r * s, r * narrows * s, h * s, 7, shade(c, 0.94 + 0.05 * i as f32), None);
            }
            let top = p + Vec3::Y * 0.104 * s;
            b.beam(top, top + lean * 0.005 * s + Vec3::Y * 0.004 * s, 0.0025 * s, c);
        }
        Form::Sycamore => {
            // a massive stem, brown low down and white above, where the bark flakes away, forking
            // into two great white limbs under a broad, open crown; bare, the limbs are white too
            let (bark, white) = (*f.sycamore_bark, *f.sycamore_white);
            let side = Vec3::new(-sin, 0.0, cos);
            green.evergreen.frustum(p, 0.011 * s, 0.009 * s, 0.03 * s, 5, bark, None);
            green.evergreen.frustum(p + Vec3::Y * 0.03 * s, 0.0088 * s, 0.006 * s, 0.028 * s, 5, white, None);
            let fork = p + Vec3::Y * 0.056 * s;
            let (l1, l2) = (fork + Vec3::Y * 0.03 * s + lean * 0.026 * s, fork + Vec3::Y * 0.034 * s - lean * 0.02 * s + side * 0.012 * s);
            green.evergreen.beam(fork - Vec3::Y * 0.004 * s, l1, 0.0065 * s, white);
            green.evergreen.beam(fork - Vec3::Y * 0.004 * s, l2, 0.006 * s, white);
            let c = var(*f.sycamore, 4.4);
            green.leaves.ball(p + Vec3::Y * 0.094 * s, 0.05 * s, 0.024 * s, 7, 3, c, t);
            green.leaves.ball(l1 + Vec3::Y * 0.004 * s, 0.03 * s, 0.02 * s, 6, 2, shade(c, 0.94), t + 1.6);
            green.leaves.ball(l2 + Vec3::Y * 0.006 * s, 0.026 * s, 0.018 * s, 6, 2, shade(c, 1.05), t + 2.7);
            limbs(&mut green.bare, p + Vec3::Y * 0.02 * s, s, t, white);
        }
        Form::Sundari => {
            // a grey stem standing on plank buttresses, and a dense round crown, dark green over the
            // silver of its leaves' undersides, which shows where the crown is lifted
            let bark = *f.sundari_bark;
            let side = Vec3::new(-sin, 0.0, cos);
            let b = &mut green.evergreen;
            b.frustum(p, 0.0075 * s, 0.0038 * s, 0.078 * s, 5, bark, None);
            for i in 0..4 {
                let a = t + 0.4 + i as f32 * std::f32::consts::FRAC_PI_2;
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                two_sided_tri(b, [p + out * 0.006 * s + Vec3::Y * 0.016 * s, p + out * 0.006 * s, p + out * 0.017 * s - Vec3::Y * 0.001 * s], shade(bark, 0.92));
            }
            let c = var(*f.sundari, 4.3);
            b.ball(p + Vec3::Y * 0.058 * s + lean * 0.004 * s, 0.054 * s, 0.012 * s, 7, 2, *f.sundari_under, t + 0.6);
            b.ball(p + Vec3::Y * 0.08 * s, 0.06 * s, 0.036 * s, 7, 3, c, t);
            b.ball(p + Vec3::Y * 0.074 * s + lean * 0.04 * s + side * 0.014 * s, 0.03 * s, 0.022 * s, 6, 2, shade(c, 1.06), t + 1.4);
        }
        Form::Keora => {
            // a slim stem up into a tall crown of pale, narrow leaves whose branchlets hang down
            // round it as a weeping tree's do: a bell, open beneath, its hem level where the deer
            // reach up to browse it, and a bough's fall to one side lower
            let bark = *f.keora_bark;
            let side = Vec3::new(-sin, 0.0, cos);
            let b = &mut green.evergreen;
            b.frustum(p, 0.0062 * s, 0.003 * s, 0.09 * s, 4, bark, None);
            let c = var(*f.keora, 5.6);
            b.frustum_turned(p + Vec3::Y * 0.046 * s, 0.027 * s, 0.017 * s, 0.04 * s, 7, t, 0.0, shade(c, 0.93), None);
            b.ball(p + Vec3::Y * 0.05 * s, 0.024 * s, 0.006 * s, 7, 2, shade(c, 0.72), t + 0.3);
            let bough = p + Vec3::Y * 0.052 * s + lean * 0.014 * s + side * 0.006 * s;
            b.frustum_turned(bough, 0.016 * s, 0.01 * s, 0.026 * s, 6, t + 0.5, 0.0, shade(c, 0.98), None);
            b.ball(p + Vec3::Y * 0.09 * s, 0.021 * s, 0.022 * s, 6, 3, c, t);
            b.ball(p + Vec3::Y * 0.105 * s + lean * 0.004 * s, 0.012 * s, 0.011 * s, 5, 2, shade(c, 1.06), t + 0.9);
        }
        Form::Baen => {
            // a crooked stem, smooth and grey, forking under a broad, flat crown, grey-green (its
            // leaves are pale beneath), wider than it is tall
            let bark = *f.baen_bark;
            let side = Vec3::new(-sin, 0.0, cos);
            let knee = p + Vec3::Y * 0.022 * s + lean * 0.006 * s;
            let fork = knee + Vec3::Y * 0.016 * s - lean * 0.003 * s;
            let b = &mut green.evergreen;
            b.beam(p, knee, 0.0075 * s, bark);
            b.beam(knee, fork, 0.0065 * s, bark);
            for (out, up) in [(lean * 0.018 + side * 0.004, 0.016), (-lean * 0.012 - side * 0.012, 0.018)] {
                b.beam(fork, fork + out * s + Vec3::Y * up * s, 0.0045 * s, bark);
            }
            let c = var(*f.baen, 3.8);
            b.ball(fork + Vec3::Y * 0.026 * s, 0.058 * s, 0.024 * s, 7, 2, c, t);
            b.ball(fork + Vec3::Y * 0.02 * s + lean * 0.04 * s, 0.03 * s, 0.016 * s, 6, 2, shade(c, 0.93), t + 1.2);
            b.ball(fork + Vec3::Y * 0.034 * s - lean * 0.012 * s - side * 0.02 * s, 0.028 * s, 0.015 * s, 5, 2, shade(c, 1.07), t + 2.5);
        }
        Form::Gewa => {
            // a grey stem leaning a little, and a spreading crown of a few clumps, as broad as a
            // maple's though lower; it sheds its leaves in the dry season, red and yellow as they go
            let bark = *f.gewa_bark;
            let side = Vec3::new(-sin, 0.0, cos);
            green.evergreen.frustum(p, 0.006 * s, 0.0028 * s, 0.062 * s, 4, bark, None);
            let c = var(*f.gewa, 6.4);
            green.leaves.ball(p + Vec3::Y * 0.064 * s + lean * 0.004 * s, 0.048 * s, 0.027 * s, 6, 2, c, t);
            green.leaves.ball(p + Vec3::Y * 0.054 * s + lean * 0.04 * s - side * 0.012 * s, 0.03 * s, 0.02 * s, 5, 2, shade(c, 0.93), t + 1.1);
            green.leaves.ball(p + Vec3::Y * 0.058 * s - lean * 0.028 * s + side * 0.03 * s, 0.029 * s, 0.02 * s, 5, 2, shade(c, 1.06), t + 2.3);
            limbs(&mut green.bare, p, s * 0.75, t, bark);
        }
        Form::Golpata => {
            // no stem: its long fronds rise steeply straight out of the mud and arch over, and in
            // their midst a round head of brown fruit
            let b = &mut green.evergreen;
            let frond = var(*f.golpata, 4.9);
            for i in 0..8 {
                let a = t + i as f32 * std::f32::consts::TAU / 8.0 + 0.2 * (i % 2) as f32;
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let side = Vec3::new(-a.sin(), 0.0, a.cos()) * 0.0045 * s;
                let reach = (0.9 + 0.12 * (i % 3) as f32) * s;
                let mid = p + out * 0.01 * reach + Vec3::Y * 0.03 * reach;
                let tip = p + out * 0.03 * reach + Vec3::Y * 0.036 * reach;
                let k = shade(frond, 0.9 + 0.07 * (i % 3) as f32);
                two_sided(b, [p - side * 0.5, mid - side, mid + side, p + side * 0.5], k);
                two_sided_tri(b, [mid - side, tip, mid + side], shade(k, 0.94));
            }
            b.ball(p + Vec3::Y * 0.004 * s, 0.006 * s, 0.005 * s, 5, 2, *f.golpata_fruit, t);
        }
        Form::Hental => {
            // a clump of short stems, rough with old leaf bases, each with a head of stiff,
            // yellowish fronds, spined
            let b = &mut green.evergreen;
            let (stem, c) = (*f.hental_stem, var(*f.hental, 3.4));
            let stems = 3 + (pl.tint * 7.0) as usize % 2;
            for i in 0..stems {
                let a = t + i as f32 * std::f32::consts::TAU / stems as f32;
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let high = (0.02 + 0.007 * ((i + 1) % 3) as f32) * s;
                let top = p + out * (0.004 + 0.003 * (i % 2) as f32) * s + Vec3::Y * high;
                b.beam(p + out * 0.002 * s, top, 0.0036 * s, stem);
                for k in 0..6 {
                    let fa = a + k as f32 * std::f32::consts::TAU / 6.0;
                    let fo = Vec3::new(fa.cos(), 0.0, fa.sin());
                    let fs = Vec3::new(-fa.sin(), 0.0, fa.cos()) * 0.0028 * s;
                    let mid = top + fo * 0.007 * s + Vec3::Y * 0.006 * s;
                    let tip = top + fo * 0.015 * s + Vec3::Y * 0.002 * s;
                    let kc = shade(c, 0.9 + 0.06 * (k % 3) as f32);
                    two_sided(b, [top - fs * 0.5, mid - fs, mid + fs, top + fs * 0.5], kc);
                    two_sided_tri(b, [mid - fs, tip, mid + fs], shade(kc, 0.94));
                }
            }
        }
        Form::Goran => {
            // a thicket: three bushes close together, each a cone of small stilt roots under a
            // dense, glossy crown, so that where it grows the ground is shut in under it
            let b = &mut green.evergreen;
            let c = var(*f.goran, 4.6);
            for i in 0..3 {
                let a = t + 0.3 + i as f32 * std::f32::consts::TAU / 3.0;
                let at = p + Vec3::new(a.cos(), 0.0, a.sin()) * (0.02 + 0.005 * (i % 2) as f32) * s;
                let k = 1.0 - 0.12 * (i % 2) as f32;
                b.frustum(at, 0.007 * k * s, 0.002 * k * s, 0.007 * k * s, 5, *f.goran_bark, None);
                b.ball(at + Vec3::Y * 0.015 * k * s, 0.022 * k * s, 0.009 * k * s, 6, 2, shade(c, 0.96 + 0.05 * i as f32), t + i as f32);
                b.ball(at + Vec3::Y * 0.013 * k * s + lean * 0.012 * k * s, 0.011 * k * s, 0.007 * k * s, 5, 2, shade(c, 1.07), t + 1.7 + i as f32);
            }
        }
        Form::SmoothGum => {
            // a tall stem, rough and grey at its foot (the manna gum's stocking) and smooth and
            // white above, where the old bark has peeled away; it forks into three pale limbs,
            // each ending in a clump of hanging leaves, the clumps apart, so that the sky shows
            // through the crown and the white limbs show in it; and a lower clump on a limb of
            // its own
            let (stocking, white) = (*f.smooth_gum_stocking, *f.smooth_gum_bark);
            let side = Vec3::new(-sin, 0.0, cos);
            let b = &mut green.evergreen;
            b.frustum(p, 0.0085 * s, 0.0068 * s, 0.022 * s, 5, stocking, None);
            b.frustum(p + Vec3::Y * 0.02 * s, 0.0068 * s, 0.0042 * s, 0.05 * s, 5, white, None);
            let fork = p + Vec3::Y * SMOOTH_GUM_FORK * s;
            let c = var(*f.smooth_gum, 5.3);
            let ends = [
                fork + Vec3::Y * 0.036 * s + lean * 0.024 * s + side * 0.006 * s,
                fork + Vec3::Y * 0.044 * s - lean * 0.014 * s + side * 0.016 * s,
                fork + Vec3::Y * 0.03 * s - lean * 0.006 * s - side * 0.024 * s,
            ];
            for (i, &end) in ends.iter().enumerate() {
                b.beam(fork - Vec3::Y * 0.004 * s, end, (0.0034 - 0.0004 * i as f32) * s, white);
                b.ball(end + Vec3::Y * 0.006 * s, (0.024 - 0.002 * i as f32) * s, 0.013 * s, 6, 2, shade(c, 0.94 + 0.06 * i as f32), t + i as f32 * 1.3);
            }
            let low = p + Vec3::Y * 0.05 * s;
            let low_end = low + lean * 0.022 * s - side * 0.006 * s + Vec3::Y * 0.012 * s;
            b.beam(low, low_end, 0.0022 * s, white);
            b.ball(low_end + Vec3::Y * 0.004 * s, 0.015 * s, 0.009 * s, 5, 2, shade(c, 0.9), t + 4.1);
            // the ribbons of shed bark hanging from the fork (as broad as the far view draws)
            for k in [-1.0f32, 1.0] {
                let at = fork - Vec3::Y * 0.002 * s + side * 0.0042 * k * s + lean * 0.002 * s;
                two_sided(b, [at, at + side * 0.0026 * k * s, at + side * 0.0022 * k * s - Vec3::Y * 0.016 * s, at - Vec3::Y * 0.018 * s], shade(stocking, 1.1));
            }
        }
        Form::Stringybark => {
            // a straight stem in thick, rough, brown-grey bark up into its limbs, and a denser,
            // darker crown than the smooth gum's, its clumps closer together
            let bark = *f.stringybark_bark;
            let side = Vec3::new(-sin, 0.0, cos);
            let b = &mut green.evergreen;
            b.frustum(p, 0.009 * s, 0.005 * s, 0.07 * s, 5, bark, None);
            let fork = p + Vec3::Y * STRINGYBARK_FORK * s;
            let c = var(*f.stringybark, 4.4);
            let ends = [
                fork + Vec3::Y * 0.032 * s + lean * 0.02 * s,
                fork + Vec3::Y * 0.038 * s - lean * 0.012 * s + side * 0.014 * s,
                fork + Vec3::Y * 0.028 * s - lean * 0.008 * s - side * 0.018 * s,
            ];
            for (i, &end) in ends.iter().enumerate() {
                b.beam(fork - Vec3::Y * 0.004 * s, end, 0.003 * s, shade(bark, 0.95));
                b.ball(end + Vec3::Y * 0.004 * s, 0.027 * s, 0.016 * s, 6, 2, shade(c, 0.95 + 0.05 * i as f32), t + i as f32 * 1.7);
            }
            b.ball(fork + Vec3::Y * 0.044 * s, 0.03 * s, 0.017 * s, 6, 2, shade(c, 1.04), t + 0.4);
        }
        Form::Peppermint => {
            // a grey, fibrous stem forking into a soft crown of fine, dull leaves, its clumps
            // hanging: each a bell open beneath under a rounded top, the one over the fork the
            // largest
            let bark = *f.peppermint_bark;
            let side = Vec3::new(-sin, 0.0, cos);
            let b = &mut green.evergreen;
            b.frustum(p, 0.0075 * s, 0.0045 * s, 0.058 * s, 5, bark, None);
            let fork = p + Vec3::Y * PEPPERMINT_FORK * s;
            let c = var(*f.peppermint, 3.1);
            let clumps = [(Vec3::ZERO, 0.03, 0.03), (lean * 0.026 + side * 0.008, 0.024, 0.02), (-lean * 0.014 - side * 0.022, 0.022, 0.024)];
            for (i, &(off, r, up)) in clumps.iter().enumerate() {
                let at = fork + off * s + Vec3::Y * up * s;
                if i > 0 {
                    b.beam(fork - Vec3::Y * 0.003 * s, at, 0.0026 * s, bark);
                }
                let k = shade(c, 0.95 + 0.05 * i as f32);
                b.frustum_turned(at - Vec3::Y * 0.014 * s, r * 1.05 * s, r * 0.8 * s, 0.016 * s, 7, t + i as f32, 0.0, shade(k, 0.92), None);
                b.ball(at + Vec3::Y * 0.004 * s, r * s, 0.013 * s, 6, 2, k, t + i as f32 * 1.9);
            }
        }
        Form::SwampGum => {
            // a rough grey foot, a smooth pale stem mottled where its bark has shed in patches,
            // and a dense, dark, glossy crown, lower and rounder than the manna gum's
            let (foot, pale) = (*f.swamp_gum_base, *f.swamp_gum_bark);
            let side = Vec3::new(-sin, 0.0, cos);
            let b = &mut green.evergreen;
            b.frustum(p, 0.0085 * s, 0.007 * s, 0.016 * s, 5, foot, None);
            b.frustum(p + Vec3::Y * 0.014 * s, 0.007 * s, 0.0048 * s, 0.04 * s, 5, pale, None);
            let fork = p + Vec3::Y * SWAMP_GUM_FORK * s;
            let c = var(*f.swamp_gum, 4.9);
            for (i, (out, up)) in [(lean * 0.02 + side * 0.01, 0.026), (-lean * 0.018 + side * 0.006, 0.03), (-side * 0.02, 0.022)].into_iter().enumerate() {
                b.beam(fork - Vec3::Y * 0.004 * s, fork + out * s + Vec3::Y * up * s, 0.0032 * s, pale);
                b.ball(fork + out * s + Vec3::Y * (up + 0.006) * s, 0.026 * s, 0.017 * s, 6, 2, shade(c, 0.94 + 0.05 * i as f32), t + i as f32 * 1.4);
            }
            b.ball(fork + Vec3::Y * 0.042 * s, 0.03 * s, 0.016 * s, 6, 2, shade(c, 1.05), t + 0.7);
        }
        Form::Blackwood => {
            // a straight, dark, furrowed stem and a dense, dark crown, taller than it is broad
            let b = &mut green.evergreen;
            b.frustum(p, 0.006 * s, 0.003 * s, 0.06 * s, 4, *f.blackwood_bark, None);
            let c = var(*f.blackwood, 4.8);
            b.ball(p + Vec3::Y * 0.058 * s, 0.03 * s, 0.034 * s, 6, 3, c, t);
            b.ball(p + Vec3::Y * 0.086 * s + lean * 0.003 * s, 0.018 * s, 0.016 * s, 5, 2, shade(c, 1.07), t + 0.8);
        }
        Form::Wattle => {
            // a small tree, a slender stem forking low under a rounded crown of feathery,
            // silvery grey-green leaves; in late winter gold all over with its flowers, drawn just
            // over the leaves (`blossom`, shown in its weeks)
            let bark = *f.wattle_bark;
            let side = Vec3::new(-sin, 0.0, cos);
            let b = &mut green.evergreen;
            b.frustum(p, 0.0042 * s, 0.0026 * s, 0.03 * s, 4, bark, None);
            let c = var(*f.wattle, 5.7);
            let top = p + Vec3::Y * 0.05 * s;
            let second = top + lean * 0.022 * s - side * 0.008 * s - Vec3::Y * 0.006 * s;
            b.ball(top, 0.034 * s, 0.024 * s, 7, 3, c, t);
            b.ball(second, 0.02 * s, 0.015 * s, 6, 2, shade(c, 1.06), t + 1.3);
            let gold = *f.wattle_flowers;
            green.blossom.ball(top + Vec3::Y * 0.001 * s, 0.0355 * s, 0.0252 * s, 7, 3, gold, t);
            green.blossom.ball(second + Vec3::Y * 0.001 * s, 0.0212 * s, 0.016 * s, 6, 2, shade(gold, 1.05), t + 1.3);
        }
        Form::Sheoak => {
            // a short dark stem and a rounded crown of fine grey-green branchlets that hang down
            // round it, as a weeping tree's do
            let b = &mut green.evergreen;
            b.frustum(p, 0.005 * s, 0.003 * s, 0.034 * s, 4, *f.sheoak_bark, None);
            let c = var(*f.sheoak, 3.6);
            b.frustum_turned(p + Vec3::Y * 0.02 * s, 0.026 * s, 0.018 * s, 0.028 * s, 7, t, 0.0, shade(c, 0.92), None);
            b.ball(p + Vec3::Y * 0.05 * s, 0.024 * s, 0.018 * s, 6, 3, c, t + 0.6);
        }
        Form::DatePalm => {
            // a slender stem, rough with the bases of the old leaves in rings, leaning a little and
            // bending up as it rises; a dense, round head of stiff, grey-green feather-leaves, the
            // young rising out of its middle, the grown spreading and the oldest hanging, duller;
            // and, while they ripen, its dates in heavy bunches on orange stalks under the head,
            // red or yellow as the kind is (`blossom`, shown in their weeks)
            let b = &mut green.evergreen;
            let bark = *f.date_palm_stem;
            let mut at = p;
            for i in 0..DATE_PALM_RINGS {
                let k = (i + 1) as f32 / DATE_PALM_RINGS as f32;
                let next = p + Vec3::Y * DATE_PALM_HEAD * s * k + lean * 0.014 * s * k * k;
                b.beam(at, next, (0.0074 - 0.0016 * k) * s, shade(bark, if i % 2 == 0 { 1.0 } else { 0.84 }));
                at = next;
            }
            let top = at;
            let (c, old) = (var(*f.date_palm, 4.7), *f.date_palm_old);
            // (each tier: how many, turned how far, reaching how far out and how high at its middle
            // and its tip, how broad, and its green)
            let tiers = [
                (5, 0.3, [0.008, 0.02], [0.018, 0.034], 0.0045, shade(c, 1.07)),
                (8, 0.0, [0.018, 0.011], [0.036, 0.005], 0.007, c),
                (7, 0.45, [0.016, -0.002], [0.027, -0.022], 0.006, old),
            ];
            for (n, turned, [out_mid, up_mid], [out_tip, up_tip], broad, k) in tiers {
                for i in 0..n {
                    let a = t + turned + i as f32 * std::f32::consts::TAU / n as f32;
                    let out = Vec3::new(a.cos(), 0.0, a.sin());
                    let side = Vec3::new(-a.sin(), 0.0, a.cos()) * broad * s;
                    let mid = top + out * out_mid * s + Vec3::Y * up_mid * s;
                    let tip = top + out * out_tip * s + Vec3::Y * up_tip * s;
                    let k = shade(k, 0.92 + 0.06 * (i % 3) as f32);
                    two_sided(b, [top - side * 0.4, mid - side, mid + side, top + side * 0.4], k);
                    two_sided_tri(b, [mid - side, tip, mid + side], shade(k, 0.93));
                }
            }
            // the heart of the head, where the leaves come out of the stem
            b.ball(top + Vec3::Y * 0.002 * s, 0.008 * s, 0.006 * s, 6, 2, shade(c, 0.8), t);
            // the bunches, on their stalks arching out from under the head and hanging
            let (stalk, dates) = (*f.date_stalk, if (pl.tint * 17.0).fract() < 0.5 { *f.dates_red } else { *f.dates_yellow });
            for i in 0..DATE_BUNCHES {
                let a = t + 0.2 + i as f32 * std::f32::consts::TAU / DATE_BUNCHES as f32;
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let from = top + out * 0.004 * s - Vec3::Y * 0.004 * s;
                let bend = from + out * 0.008 * s - Vec3::Y * 0.002 * s;
                let end = bend + out * 0.003 * s - Vec3::Y * 0.007 * s;
                green.blossom.beam(from, bend, 0.0019 * s, stalk);
                green.blossom.beam(bend, end, 0.0018 * s, stalk);
                green.blossom.ball(end - Vec3::Y * 0.005 * s, 0.0045 * s, 0.0075 * s, 5, 3, shade(dates, 0.94 + 0.04 * (i % 3) as f32), t + i as f32);
            }
        }
        Form::Sunt => {
            // a short stem, near black and deeply fissured, forking low into a few dark limbs
            // that spread up and out under a dense crown of fine, dark green leaves, broader than
            // it is tall and flat on top: rounder, darker and lower than the savanna's acacia
            let bark = *f.sunt_bark;
            let side = Vec3::new(-sin, 0.0, cos);
            let b = &mut green.evergreen;
            let fork = p + Vec3::Y * 0.02 * s + lean * 0.004 * s;
            b.beam(p, fork, 0.0085 * s, bark);
            let c = var(*f.sunt, 4.2);
            let limbs = [(lean * 0.024 + side * 0.006, 0.022), (-lean * 0.016 + side * 0.02, 0.026), (-lean * 0.01 - side * 0.022, 0.02)];
            for (i, &(out, up)) in limbs.iter().enumerate() {
                let end = fork + out * s + Vec3::Y * up * s;
                b.beam(fork - Vec3::Y * 0.003 * s, end, 0.0045 * s, shade(bark, 1.0 + 0.08 * i as f32));
                b.ball(end + Vec3::Y * 0.007 * s, 0.025 * s, 0.013 * s, 6, 2, shade(c, 0.93 + 0.06 * i as f32), t + i as f32 * 1.6);
            }
            // the crown's flat top over them
            b.ball(fork + Vec3::Y * 0.034 * s, 0.042 * s, 0.013 * s, 7, 2, c, t);
        }
        Form::Tamarisk => {
            // a few thin reddish-brown stems from one root, leaning out, each under a soft plume
            // of fine grey-green twigs hanging a little round it, and the plumes run together over
            // the middle: a big shrub, or a small tree
            let bark = *f.tamarisk_bark;
            let c = var(*f.tamarisk, 5.1);
            let stems = 3 + (pl.tint * 7.0) as usize % 2;
            for i in 0..stems {
                let a = t + i as f32 * std::f32::consts::TAU / stems as f32;
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let tip = p + out * 0.012 * s + Vec3::Y * (0.032 + 0.005 * (i % 2) as f32) * s;
                green.evergreen.beam(p + out * 0.002 * s, tip, 0.003 * s, bark);
                let k = shade(c, 0.92 + 0.05 * (i % 3) as f32);
                green.evergreen.frustum_turned(tip - Vec3::Y * 0.013 * s, 0.015 * s, 0.009 * s, 0.016 * s, 6, a, 0.0, shade(k, 0.9), None);
                green.evergreen.ball(tip + Vec3::Y * 0.005 * s, 0.014 * s, 0.012 * s, 6, 2, k, t + i as f32);
            }
            green.evergreen.ball(p + Vec3::Y * 0.052 * s, 0.017 * s, 0.014 * s, 6, 2, shade(c, 1.05), t + 0.5);
        }
    }
}

/// The date palm's stem, at size 1: how high its head is, and how many rings of old leaves' bases
/// it is drawn in; and how many bunches of dates hang under its head.
const DATE_PALM_HEAD: f32 = 0.1;
const DATE_PALM_RINGS: usize = 8;
const DATE_BUNCHES: usize = 5;

/// A flat quad seen from both sides (a palm's frond).
fn two_sided(b: &mut crate::mesh::MeshBuf, q: [Vec3; 4], c: Rgba) {
    b.quad(q[0], q[1], q[2], q[3], c);
    b.quad(q[3], q[2], q[1], q[0], shade(c, 0.85));
}

fn two_sided_tri(b: &mut crate::mesh::MeshBuf, t: [Vec3; 3], c: Rgba) {
    b.tri(t[0], t[1], t[2], c);
    b.tri(t[2], t[1], t[0], shade(c, 0.85));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_form_is_built_sound_and_sheds_only_if_it_should() {
        let pal = Palette::standard();
        for form in Form::ALL {
            assert_eq!(Form::named(form.name()), Some(form));
            let mut g = Greenery::default();
            plant(&mut g, &Site::level(Vec3::ZERO, 0.0), &Plant { form, size: 1.0, tint: 0.4, turn: 0.7 }, &pal);
            assert!(g.parts().into_iter().all(|b| b.is_sound()), "{}", form.name());
            assert!(!g.evergreen.is_empty(), "{} has nothing that stays", form.name());
            assert_eq!(!g.leaves.is_empty(), form.sheds(), "{}: leaves", form.name());
            assert_eq!(!g.bare.is_empty(), form.sheds(), "{}: bare limbs", form.name());
            assert_eq!(!g.blossom.is_empty(), form.blossoms(), "{}: flowers", form.name());
            // trees stand about as tall as the woods' broadleaf, shrubs low
            // (a column sinks a little below its base, so the height is read from the ground up)
            let tall = g.parts().into_iter().filter_map(|b| b.bounds()).fold(0.0f32, |a, (_, h)| a.max(h.y));
            match form {
                Form::DryShrub | Form::DwarfShrub | Form::Vellozia | Form::Goran => assert!(tall < 0.03, "{} is {tall} tall", form.name()),
                Form::Golpata | Form::Hental => assert!((0.025..0.06).contains(&tall), "{} is {tall} tall", form.name()),
                Form::Cactus => assert!((0.04..0.09).contains(&tall), "{} is {tall} tall", form.name()),
                Form::Juniper => assert!((0.025..0.06).contains(&tall), "{} is {tall} tall", form.name()),
                Form::Hazel => assert!((0.03..0.07).contains(&tall), "{} is {tall} tall", form.name()),
                _ => assert!((0.06..0.2).contains(&tall), "{} is {tall} tall", form.name()),
            }
            // a eucalypt's fork is where its stem divides: the stem reaches up to it, beside the
            // upright through its foot, and its crown is above it (the koala in it: fauna.rs)
            if let Some(Perch { high: fork, .. }) = form.perch() {
                let near = g.evergreen.pos.iter().any(|q| q[0].hypot(q[2]) < 0.006 && (q[1] - fork).abs() < 0.004);
                assert!(near && fork < 0.7 * tall && fork > 0.35 * tall, "{}: its fork at {fork}, {tall} tall", form.name());
            }
        }
        // the wattle's flowers are over its crown, a little larger, so that they hide it while
        // they are out
        let mut g = Greenery::default();
        plant(&mut g, &Site::level(Vec3::ZERO, 0.0), &Plant { form: Form::Wattle, size: 1.0, tint: 0.4, turn: 0.7 }, &pal);
        let (crown, gold) = (g.evergreen.bounds().unwrap(), g.blossom.bounds().unwrap());
        assert!(gold.1.y > crown.1.y && gold.1.x > crown.1.x && gold.0.x < crown.0.x, "{crown:?} {gold:?}");
        // the date palm's dates hang under its head, within its reach and below its heart, and
        // over the most of its stem; both kinds, red and yellow, are drawn
        let mut kinds = std::collections::HashSet::new();
        for tint in [0.1, 0.4, 0.7, 0.95] {
            let mut g = Greenery::default();
            plant(&mut g, &Site::level(Vec3::ZERO, 0.0), &Plant { form: Form::DatePalm, size: 1.0, tint, turn: 0.7 }, &pal);
            let (palm, dates) = (g.evergreen.bounds().unwrap(), g.blossom.bounds().unwrap());
            assert!(dates.1.y < DATE_PALM_HEAD && dates.0.y > 0.6 * DATE_PALM_HEAD, "{palm:?} {dates:?}");
            assert!(dates.0.x > palm.0.x && dates.1.x < palm.1.x && dates.0.z > palm.0.z && dates.1.z < palm.1.z, "{palm:?} {dates:?}");
            // (red: its corners' linear red more than four times their green, where the orange
            // stalks' are under three times and the yellow dates' under two)
            kinds.insert(g.blossom.col.iter().any(|c| c[0] > 4.0 * c[1]));
        }
        assert_eq!(kinds.len(), 2, "{kinds:?}");
        assert_eq!(Form::ALL.into_iter().filter(|f| f.fruits()).collect::<Vec<_>>(), [Form::DatePalm]);
        assert!(Form::ALL.into_iter().all(|f| !f.fruits() || f.blossoms()));
        // the koala's trees are the eucalypts
        assert_eq!(Form::ALL.into_iter().filter(|f| f.perch().is_some()).collect::<Vec<_>>(), [Form::SmoothGum, Form::Stringybark, Form::Peppermint, Form::SwampGum]);
    }
}
