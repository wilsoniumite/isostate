//! The palette: every colour the scenery is built in, by name. It is the
//! colour half of the look file (the viewer's `assets/look.toml`); the light
//! and the lens are the viewer's half. A generator is handed the palette and
//! takes its colours from it by token (`*pal.brick.red`), never keeping any of
//! its own, so trying a palette is a change of data.
//!
//! Tokens are named for what they are in the world, not for where the code
//! uses them: one brick, wherever it is laid. Where a thing comes in several
//! tints the token is a list, or the palette has a function that picks one by
//! a number of the thing's own (`pal.walls.town_house(v)`).

use serde::Deserialize;

use crate::colour::{Colour, Rgba};

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Ground {
    pub road_gravel: Colour,
    pub lane_dust: Colour,
    pub farm_lane: Colour,
    pub street_earth: Colour,
    pub market_paving: Colour,
    pub farmyard: Colour,
    pub farmyard_edge: Colour,
    pub station_platform: Colour,
    pub churchyard_grass: Colour,
    pub spoil_coal: Colour,
    pub spoil_ironstone: Colour,
    pub spoil_stone: Colour,
    pub spoil_clay: Colour,
    pub charcoal_clamp: Colour,
    pub charcoal_clamp_top: Colour,
    pub yard_cinders: Colour,
    pub yard_setts: Colour,
    pub yard_earth: Colour,
    pub shop_pavement: Colour,
    pub charcoal_hearth: Colour,
    pub yard_weeds: Colour,
    pub clay_face: Colour,
    pub clay_bottom: Colour,
    pub slag: Colour,
    pub furnace_bank: Colour,
    pub garden: Colour,
    pub garden_bed: Colour,
    pub garden_path: Colour,
    pub back_yard: Colour,
    pub tarmac: Colour,
    pub tarmac_worn: Colour,
    pub road_line: Colour,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Walls {
    pub cream: Colour,
    pub limewash: Colour,
    pub ochre: Colour,
    pub rose: Colour,
    pub sage: Colour,
    pub station: Colour,
    pub market_hall: Colour,
    pub weaver_cottage: Colour,
    pub shop_front: Colour,
    pub lighthouse_white: Colour,
    pub lighthouse_red: Colour,
    pub window_frame: Colour,
    pub door_paints: Vec<Colour>,
}

impl Walls {
    /// The wash of a separate house in town, by a number of its own; cream comes round twice.
    pub fn town_house(&self, v: f32) -> Rgba {
        *[self.cream, self.limewash, self.ochre, self.rose, self.sage, self.cream][(v * 6.0) as usize % 6]
    }

    /// The wash of a lowland farmhouse.
    pub fn farmhouse(&self, v: f32) -> Rgba {
        *[self.cream, self.limewash, self.ochre, self.rose, self.sage][(v * 5.0) as usize % 5]
    }
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Roofs {
    pub tile_red: Colour,
    pub tile_dark: Colour,
    pub tile_orange: Colour,
    pub tile_farm: Colour,
    pub moss: Colour,
    pub church_lead: Colour,
    pub barn: Colour,
    pub station_canopy: Colour,
    pub drying_shed: Colour,
    pub coke_ovens: Colour,
    pub stone_slate: Colour,
    pub awnings: Vec<Colour>,
    pub chimney_pot: Colour,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Thatch {
    pub farmhouse: Colour,
    pub weaver_cottage: Colour,
    pub cottage: Colour,
    pub weathered: Colour,
    pub rick: Colour,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Slate {
    pub house: Colour,
    pub town: Colour,
    pub stone: Colour,
    pub works: Colour,
    pub upland_farm: Colour,
    pub upland_barn: Colour,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Timber {
    pub boards: Colour,
    pub scaffold_pole: Colour,
    pub scaffold_board: Colour,
    pub headframe: Colour,
    pub barn_tarred: Colour,
    pub door: Colour,
    pub fence: Colour,
    pub planks: Colour,
    pub logs: Colour,
    pub waterwheel: Colour,
    pub belfry_louvre: Colour,
    pub house_frame: Colour,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Stone {
    pub church: Colour,
    pub church_spire: Colour,
    pub churchyard_wall: Colour,
    pub gravestone: Colour,
    pub market_cross: Colour,
    pub works: Colour,
    pub shed: Colour,
    pub yard_wall: Colour,
    pub limestone: Colour,
    pub upland_farm: Vec<Colour>,
    pub upland_barn: Colour,
    pub sill: Colour,
    pub plinth: Colour,
    pub garden_wall: Colour,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Brick {
    pub red: Colour,
    pub dark: Colour,
    pub shed: Colour,
    pub terrace_brown: Colour,
    pub terrace_orange: Colour,
    pub terrace_sooty: Colour,
    pub chimney: Colour,
    pub barn: Colour,
    pub pale: Colour,
}

impl Brick {
    /// The brick of a terrace (or of a brick house on a high street), from fresh red to sooty brown.
    pub fn terrace(&self, v: f32) -> Rgba {
        *[self.red, self.terrace_brown, self.terrace_orange, self.terrace_sooty][(v * 4.0) as usize % 4]
    }
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Glass {
    pub window: Colour,
    pub mill_lit: Colour,
    pub roof_light: Colour,
    pub lighthouse_lamp: Colour,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Iron {
    pub winding_gear: Colour,
    pub converter: Colour,
    pub plate: Colour,
    pub glow: Colour,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Goods {
    pub coal: Colour,
    pub bales: Colour,
    pub cloth: Colour,
    pub bricks: Colour,
}

/// The wild plants of other climates (`flora.rs`).
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Flora {
    pub rainforest: Colour,
    pub rainforest_bark: Colour,
    pub palm: Colour,
    pub palm_stem: Colour,
    pub acacia: Colour,
    pub acacia_bark: Colour,
    pub cactus: Colour,
    pub dry_shrub: Colour,
    pub olive: Colour,
    pub olive_bark: Colour,
    pub cypress: Colour,
    pub spruce: Colour,
    pub larch: Colour,
    pub larch_bark: Colour,
    pub birch: Colour,
    pub birch_bark: Colour,
    pub dwarf_shrub: Colour,
    pub scots_pine: Colour,
    pub scots_pine_bark: Colour,
    pub aspen: Colour,
    pub aspen_bark: Colour,
    pub alder: Colour,
    pub alder_bark: Colour,
    pub rowan: Colour,
    pub rowan_bark: Colour,
    pub rowan_berries: Colour,
    pub juniper: Colour,
    pub ash: Colour,
    pub ash_bark: Colour,
    pub willow: Colour,
    pub willow_bark: Colour,
    pub yew_bark: Colour,
    pub holly: Colour,
    pub holly_berries: Colour,
    pub hawthorn: Colour,
    pub haws: Colour,
    pub hazel: Colour,
    pub hazel_bark: Colour,
    pub ipe: Colour,
    pub ipe_bark: Colour,
    pub ipe_flowers: Colour,
    pub ipe_pink: Colour,
    pub cecropia: Colour,
    pub cecropia_stem: Colour,
    pub candeia: Colour,
    pub candeia_bark: Colour,
    pub cerrado: Colour,
    pub cerrado_bark: Colour,
    pub tree_fern: Colour,
    pub tree_fern_stem: Colour,
    pub vellozia: Colour,
    pub vellozia_stem: Colour,
    pub maple: Colour,
    pub maple_bark: Colour,
    pub tulip_tree: Colour,
    pub tulip_tree_bark: Colour,
    pub hemlock: Colour,
    pub sycamore: Colour,
    pub sycamore_bark: Colour,
    pub sycamore_white: Colour,
    pub sundari: Colour,
    pub sundari_under: Colour,
    pub sundari_bark: Colour,
    pub keora: Colour,
    pub keora_bark: Colour,
    pub baen: Colour,
    pub baen_bark: Colour,
    pub gewa: Colour,
    pub gewa_bark: Colour,
    pub golpata: Colour,
    pub golpata_fruit: Colour,
    pub hental: Colour,
    pub hental_stem: Colour,
    pub goran: Colour,
    pub goran_bark: Colour,
    pub smooth_gum: Colour,
    pub smooth_gum_bark: Colour,
    pub smooth_gum_stocking: Colour,
    pub stringybark: Colour,
    pub stringybark_bark: Colour,
    pub peppermint: Colour,
    pub peppermint_bark: Colour,
    pub swamp_gum: Colour,
    pub swamp_gum_bark: Colour,
    pub swamp_gum_base: Colour,
    pub blackwood: Colour,
    pub blackwood_bark: Colour,
    pub wattle: Colour,
    pub wattle_bark: Colour,
    pub wattle_flowers: Colour,
    pub sheoak: Colour,
    pub sheoak_bark: Colour,
    pub date_palm: Colour,
    pub date_palm_old: Colour,
    pub date_palm_stem: Colour,
    pub date_stalk: Colour,
    pub dates_red: Colour,
    pub dates_yellow: Colour,
    pub sunt: Colour,
    pub sunt_bark: Colour,
    pub tamarisk: Colour,
    pub tamarisk_bark: Colour,
    pub samauma: Colour,
    pub samauma_bark: Colour,
    pub samauma_kapok: Colour,
    pub angelim: Colour,
    pub angelim_bark: Colour,
    pub matamata: Colour,
    pub matamata_bright: Colour,
    pub matamata_olive: Colour,
    pub matamata_bark: Colour,
    pub buriti: Colour,
    pub buriti_stem: Colour,
    pub buriti_dead: Colour,
    pub buriti_fruit: Colour,
    pub acai: Colour,
    pub acai_stem: Colour,
    pub acai_shaft: Colour,
    pub acai_fruit: Colour,
    pub arapari: Colour,
    pub arapari_bark: Colour,
    pub jauari: Colour,
    pub jauari_under: Colour,
    pub jauari_stem: Colour,
    pub whistling_thorn: Colour,
    pub whistling_thorn_bark: Colour,
    pub fever_tree: Colour,
    pub fever_tree_bark: Colour,
    pub sausage_tree: Colour,
    pub sausage_tree_bark: Colour,
    pub sausage: Colour,
    pub sausage_stalk: Colour,
    pub sycamore_fig: Colour,
    pub sycamore_fig_bark: Colour,
    pub candelabra: Colour,
    pub candelabra_trunk: Colour,
    pub corkwood: Colour,
    pub corkwood_bark: Colour,
    pub wild_date_palm: Colour,
    pub wild_date_palm_stem: Colour,
    pub stone_pine: Colour,
    pub stone_pine_bark: Colour,
    pub cork_oak: Colour,
    pub cork_oak_bark: Colour,
    pub lentisk: Colour,
    pub besom_heath: Colour,
    pub halimium: Colour,
    pub elm: Colour,
    pub elm_bark: Colour,
    pub caragana: Colour,
    pub caragana_bark: Colour,
    pub caragana_flowers: Colour,
    pub desert_poplar: Colour,
    pub desert_poplar_bark: Colour,
    pub saltcedar: Colour,
    pub saltcedar_bark: Colour,
    pub saltcedar_flowers: Colour,
    pub saxaul: Colour,
    pub saxaul_bark: Colour,
    pub cottongrass: Colour,
    pub cottongrass_straw: Colour,
    pub cottongrass_wool: Colour,
    pub bell_heather: Colour,
    pub avens: Colour,
    pub avens_flowers: Colour,
    pub polar_willow: Colour,
    pub polar_willow_stem: Colour,
    pub teak: Colour,
    pub teak_bark: Colour,
    pub teak_flowers: Colour,
    pub ain: Colour,
    pub ain_bark: Colour,
    pub ghost_tree: Colour,
    pub ghost_tree_bark: Colour,
    pub bamboo: Colour,
    pub bamboo_culm: Colour,
    pub semal: Colour,
    pub semal_bark: Colour,
    pub semal_flowers: Colour,
    pub palash: Colour,
    pub palash_bark: Colour,
    pub palash_flowers: Colour,
    pub mahua: Colour,
    pub mahua_bark: Colour,
    pub wormwood: Colour,
    pub wormwood_flowers: Colour,
    pub sagebrush: Colour,
    pub sagebrush_bark: Colour,
    pub gorse: Colour,
    pub gorse_flowers: Colour,
    pub shrub_willow: Colour,
    pub shrub_willow_bark: Colour,
    pub catkins: Colour,
    pub rhododendron: Colour,
    pub rhododendron_bark: Colour,
    pub rhododendron_flowers: Colour,
    pub rhododendron_white: Colour,
    pub bracken: Colour,
    pub wood_fern: Colour,
    pub fern_crown: Colour,
    pub dead_fronds: Colour,
    pub treelet: Colour,
    pub treelet_bark: Colour,
    pub heliconia: Colour,
    pub heliconia_flowers: Colour,
    pub grove_bamboo: Colour,
    pub grove_bamboo_culm: Colour,
    pub dwarf_bamboo: Colour,
    pub reed: Colour,
    pub reed_straw: Colour,
    pub reed_plume: Colour,
    pub reed_seed: Colour,
    pub papyrus: Colour,
    pub papyrus_head: Colour,
    pub papyrus_sheath: Colour,
    pub sedge: Colour,
    pub sedge_straw: Colour,
    pub sedge_tussock: Colour,
    pub sedge_spikes: Colour,
    pub sedge_flowers: Colour,
    pub glasswort: Colour,
    pub glasswort_red: Colour,
    pub glasswort_mat: Colour,
    pub reaumuria: Colour,
    pub reaumuria_twigs: Colour,
    pub reaumuria_bark: Colour,
    pub joint_fir: Colour,
    pub joint_fir_foot: Colour,
    pub joint_fir_cones: Colour,
    pub heather: Colour,
    pub heather_flowers: Colour,
    pub cattail: Colour,
    pub cattail_straw: Colour,
    pub cattail_head: Colour,
    pub cattail_spike: Colour,
    pub cattail_fluff: Colour,
    pub bushwillow: Colour,
    pub bushwillow_bark: Colour,
    pub flatsedge: Colour,
    pub flatsedge_straw: Colour,
    pub flatsedge_heads: Colour,
    pub strawberry_tree: Colour,
    pub strawberry_tree_bark: Colour,
    pub strawberry_tree_fruit: Colour,
    pub bay: Colour,
    pub bay_bark: Colour,
    pub oak_fern: Colour,
}

/// The wild animals' coats (fauna.rs).
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Fauna {
    pub moose: Colour,
    pub moose_winter: Colour,
    pub moose_legs: Colour,
    pub antler: Colour,
    pub roe_deer: Colour,
    pub roe_deer_winter: Colour,
    pub roe_rump: Colour,
    pub fox: Colour,
    pub fox_winter: Colour,
    pub fox_white: Colour,
    pub fox_dark: Colour,
    pub otter: Colour,
    pub otter_pale: Colour,
    pub capybara: Colour,
    pub capybara_muzzle: Colour,
    pub white_tailed_deer: Colour,
    pub white_tailed_deer_winter: Colour,
    pub white_tail: Colour,
    pub raccoon: Colour,
    pub raccoon_mask: Colour,
    pub raccoon_pale: Colour,
    pub chital: Colour,
    pub chital_white: Colour,
    pub chital_dark: Colour,
    pub boar: Colour,
    pub boar_dark: Colour,
    pub boar_snout: Colour,
    pub tusk: Colour,
    pub boar_piglet: Colour,
    pub boar_stripes: Colour,
    pub macaque: Colour,
    pub macaque_rump: Colour,
    pub macaque_face: Colour,
    pub tiger: Colour,
    pub tiger_stripes: Colour,
    pub tiger_white: Colour,
    pub fishing_cat: Colour,
    pub fishing_cat_spots: Colour,
    pub fishing_cat_pale: Colour,
    pub monitor: Colour,
    pub monitor_bands: Colour,
    pub kangaroo: Colour,
    pub kangaroo_pale: Colour,
    pub kangaroo_dark: Colour,
    pub swamp_wallaby: Colour,
    pub swamp_wallaby_belly: Colour,
    pub swamp_wallaby_dark: Colour,
    pub koala: Colour,
    pub koala_white: Colour,
    pub koala_nose: Colour,
    pub wombat: Colour,
    pub wombat_nose: Colour,
    pub echidna: Colour,
    pub echidna_spines: Colour,
    pub rabbit: Colour,
    pub rabbit_white: Colour,
    pub golden_wolf: Colour,
    pub golden_wolf_saddle: Colour,
    pub golden_wolf_legs: Colour,
    pub golden_wolf_pale: Colour,
    pub golden_wolf_dark: Colour,
    pub mongoose: Colour,
    pub mongoose_dark: Colour,
    pub cape_hare: Colour,
    pub cape_hare_white: Colour,
    pub cape_hare_dark: Colour,
    pub tamarin: Colour,
    pub tamarin_white: Colour,
    pub tamarin_face: Colour,
    pub howler: Colour,
    pub howler_face: Colour,
    pub squirrel_monkey: Colour,
    pub squirrel_monkey_limbs: Colour,
    pub squirrel_monkey_face: Colour,
    pub squirrel_monkey_dark: Colour,
    pub sloth: Colour,
    pub sloth_face: Colour,
    pub agouti: Colour,
    pub agouti_rump: Colour,
    pub peccary: Colour,
    pub peccary_dark: Colour,
    pub peccary_collar: Colour,
    pub caiman: Colour,
    pub caiman_bands: Colour,
    pub wildebeest: Colour,
    pub wildebeest_dark: Colour,
    pub wildebeest_beard: Colour,
    pub horn: Colour,
    pub zebra: Colour,
    pub zebra_stripes: Colour,
    pub thomsons_gazelle: Colour,
    pub thomsons_band: Colour,
    pub thomsons_white: Colour,
    pub impala: Colour,
    pub impala_flank: Colour,
    pub impala_white: Colour,
    pub impala_dark: Colour,
    pub buffalo: Colour,
    pub buffalo_cow: Colour,
    pub buffalo_calf: Colour,
    pub giraffe: Colour,
    pub giraffe_patch: Colour,
    pub giraffe_dark: Colour,
    pub elephant: Colour,
    pub warthog: Colour,
    pub warthog_mane: Colour,
    pub warthog_snout: Colour,
    pub hippo: Colour,
    pub hippo_pink: Colour,
    pub lion: Colour,
    pub lion_pale: Colour,
    pub lion_mane: Colour,
    pub lion_dark: Colour,
    pub hyena: Colour,
    pub hyena_spots: Colour,
    pub hyena_dark: Colour,
    pub ostrich: Colour,
    pub ostrich_white: Colour,
    pub ostrich_pink: Colour,
    pub ostrich_hen: Colour,
    pub ostrich_hen_neck: Colour,
    pub red_deer: Colour,
    pub red_deer_winter: Colour,
    pub red_deer_neck: Colour,
    pub red_deer_rump: Colour,
    pub fallow_deer: Colour,
    pub fallow_deer_winter: Colour,
    pub fallow_white: Colour,
    pub fallow_dark: Colour,
    pub lynx: Colour,
    pub lynx_spots: Colour,
    pub lynx_pale: Colour,
    pub badger: Colour,
    pub badger_black: Colour,
    pub badger_white: Colour,
    pub takhi: Colour,
    pub takhi_winter: Colour,
    pub takhi_dark: Colour,
    pub takhi_pale: Colour,
    pub maral: Colour,
    pub maral_winter: Colour,
    pub maral_neck: Colour,
    pub maral_rump: Colour,
    pub marmot: Colour,
    pub marmot_dark: Colour,
    pub marmot_pale: Colour,
    pub mongolian_gazelle: Colour,
    pub mongolian_gazelle_winter: Colour,
    pub mongolian_gazelle_white: Colour,
    pub corsac: Colour,
    pub corsac_winter: Colour,
    pub corsac_pale: Colour,
    pub corsac_dark: Colour,
    pub yarkand_deer: Colour,
    pub yarkand_deer_winter: Colour,
    pub yarkand_deer_neck: Colour,
    pub yarkand_deer_rump: Colour,
    pub goitered_gazelle: Colour,
    pub goitered_gazelle_winter: Colour,
    pub goitered_gazelle_white: Colour,
    pub goitered_gazelle_tail: Colour,
    pub reindeer: Colour,
    pub reindeer_winter: Colour,
    pub reindeer_pale: Colour,
    pub reindeer_face: Colour,
    pub reindeer_velvet: Colour,
    pub arctic_fox: Colour,
    pub arctic_fox_winter: Colour,
    pub arctic_fox_pale: Colour,
    pub ptarmigan: Colour,
    pub ptarmigan_winter: Colour,
    pub ptarmigan_white: Colour,
    pub ptarmigan_tail: Colour,
    pub barnacle_goose: Colour,
    pub barnacle_goose_pale: Colour,
    pub barnacle_goose_black: Colour,
    pub barnacle_goose_white: Colour,
    pub sambar: Colour,
    pub sambar_neck: Colour,
    pub sambar_rump: Colour,
    pub gaur: Colour,
    pub gaur_cow: Colour,
    pub gaur_calf: Colour,
    pub gaur_socks: Colour,
    pub gaur_pale: Colour,
    pub gaur_horn: Colour,
    pub sloth_bear: Colour,
    pub sloth_bear_muzzle: Colour,
    pub sloth_bear_chest: Colour,
    pub langur: Colour,
    pub langur_pale: Colour,
    pub langur_dark: Colour,
    pub bactrian: Colour,
    pub bactrian_winter: Colour,
    pub bactrian_wool: Colour,
    pub bactrian_pale: Colour,
    pub dromedary: Colour,
    pub dromedary_pale: Colour,
    pub bison: Colour,
    pub bison_winter: Colour,
    pub bison_cape: Colour,
    pub bison_calf: Colour,
    pub bison_horn: Colour,
    pub wisent: Colour,
    pub wisent_winter: Colour,
    pub wisent_cape: Colour,
    pub musk_ox: Colour,
    pub musk_ox_saddle: Colour,
    pub musk_ox_legs: Colour,
    pub musk_ox_horn: Colour,
    pub guanaco: Colour,
    pub guanaco_white: Colour,
    pub guanaco_face: Colour,
    pub vicuna: Colour,
    pub wolf: Colour,
    pub wolf_winter: Colour,
    pub wolf_saddle: Colour,
    pub wolf_legs: Colour,
    pub wolf_pale: Colour,
    pub wolf_dark: Colour,
    pub brown_bear: Colour,
    pub brown_bear_pale: Colour,
    pub brown_bear_dark: Colour,
    pub black_bear: Colour,
    pub black_bear_muzzle: Colour,
    pub puma: Colour,
    pub puma_pale: Colour,
    pub puma_dark: Colour,
    pub mountain_hare: Colour,
    pub mountain_hare_winter: Colour,
    pub mountain_hare_dark: Colour,
    pub snowshoe_hare: Colour,
    pub snowshoe_hare_winter: Colour,
    pub snowshoe_hare_feet: Colour,
    pub snowshoe_hare_dark: Colour,
    pub lemming: Colour,
    pub lemming_head: Colour,
    pub norway_lemming: Colour,
    pub norway_lemming_black: Colour,
    pub collared_lemming: Colour,
    pub collared_lemming_winter: Colour,
    pub collared_lemming_stripe: Colour,
    pub collared_lemming_collar: Colour,
    pub crane: Colour,
    pub crane_black: Colour,
    pub crane_white: Colour,
    pub crane_red: Colour,
    pub crane_bill: Colour,
    pub crane_bill_dark: Colour,
    pub sandhill_crane: Colour,
    pub sandhill_crane_winter: Colour,
    pub sarus: Colour,
    pub sarus_red: Colour,
    pub sarus_crown: Colour,
    pub sarus_legs: Colour,
    pub demoiselle_crane: Colour,
    pub demoiselle_crane_tips: Colour,
    pub crowned_crane: Colour,
    pub crowned_crane_white: Colour,
    pub crowned_crane_tertials: Colour,
    pub crowned_crane_neck: Colour,
    pub crowned_crane_gold: Colour,
    pub stork_white: Colour,
    pub stork_black: Colour,
    pub white_stork_red: Colour,
    pub marabou: Colour,
    pub marabou_pink: Colour,
    pub marabou_pouch: Colour,
    pub marabou_bill: Colour,
    pub marabou_legs: Colour,
    pub jabiru_red: Colour,
    pub great_bustard: Colour,
    pub great_bustard_neck: Colour,
    pub great_bustard_breast: Colour,
    pub great_bustard_tail: Colour,
    pub kori_bustard: Colour,
    pub kori_bustard_neck: Colour,
    pub kori_bustard_legs: Colour,
    pub bustard_legs: Colour,
    pub bustard_white: Colour,
    pub bustard_black: Colour,
    pub bustard_bill: Colour,
    pub houbara: Colour,
    pub houbara_neck: Colour,
    pub rhea: Colour,
    pub rhea_neck: Colour,
    pub rhea_black: Colour,
    pub rhea_legs: Colour,
    pub lesser_rhea: Colour,
    pub lesser_rhea_neck: Colour,
    pub lesser_rhea_spots: Colour,
    pub emu: Colour,
    pub emu_neck: Colour,
    pub emu_throat: Colour,
    pub emu_legs: Colour,
    pub turkey: Colour,
    pub turkey_hen: Colour,
    pub turkey_tip: Colour,
    pub turkey_wing: Colour,
    pub turkey_bar: Colour,
    pub turkey_head: Colour,
    pub turkey_hen_head: Colour,
    pub turkey_red: Colour,
    pub turkey_beard: Colour,
    pub turkey_bill: Colour,
    pub turkey_legs: Colour,
    pub fowl_red: Colour,
    pub fowl_white: Colour,
    pub fowl_legs: Colour,
    pub fowl_bill: Colour,
    pub pheasant: Colour,
    pub pheasant_flank: Colour,
    pub pheasant_rump: Colour,
    pub pheasant_green: Colour,
    pub pheasant_collar: Colour,
    pub pheasant_tail: Colour,
    pub pheasant_hen: Colour,
    pub peacock_blue: Colour,
    pub peacock_back: Colour,
    pub peacock_bar: Colour,
    pub peacock_chestnut: Colour,
    pub peacock_train: Colour,
    pub peacock_eye: Colour,
    pub peahen: Colour,
    pub peahen_green: Colour,
    pub peafowl_legs: Colour,
    pub junglefowl: Colour,
    pub junglefowl_hackles: Colour,
    pub junglefowl_wing: Colour,
    pub junglefowl_saddle: Colour,
    pub junglefowl_black: Colour,
    pub junglefowl_tail: Colour,
    pub junglefowl_hen: Colour,
    pub junglefowl_hen_neck: Colour,
    pub beaver: Colour,
    pub beaver_dark: Colour,
    pub beaver_tail: Colour,
    pub ring_tailed_lemur: Colour,
    pub ring_tailed_lemur_white: Colour,
    pub ring_tailed_lemur_black: Colour,
    pub ring_tailed_lemur_crown: Colour,
    pub brown_lemur: Colour,
    pub brown_lemur_face: Colour,
    pub brown_lemur_cheeks: Colour,
    pub huemul: Colour,
    pub huemul_winter: Colour,
    pub huemul_mark: Colour,
    pub huemul_white: Colour,
    pub pudu: Colour,
    pub goose_white: Colour,
    pub greylag: Colour,
    pub greylag_pale: Colour,
    pub greylag_bill: Colour,
    pub greylag_legs: Colour,
    pub canada_goose: Colour,
    pub canada_goose_pale: Colour,
    pub canada_goose_black: Colour,
    pub swan_goose: Colour,
    pub swan_goose_pale: Colour,
    pub swan_goose_neck: Colour,
    pub swan_goose_dark: Colour,
    pub swan_goose_bill: Colour,
    pub swan_goose_legs: Colour,
    pub capercaillie: Colour,
    pub capercaillie_breast: Colour,
    pub capercaillie_wing: Colour,
    pub capercaillie_hen: Colour,
    pub capercaillie_hen_breast: Colour,
    pub black_grouse: Colour,
    pub black_grouse_hen: Colour,
    pub hazel_grouse: Colour,
    pub hazel_grouse_pale: Colour,
    pub hazel_grouse_wing: Colour,
    pub ruffed_grouse: Colour,
    pub ruffed_grouse_pale: Colour,
    pub spruce_grouse: Colour,
    pub spruce_grouse_hen: Colour,
    pub grouse_black: Colour,
    pub grouse_white: Colour,
    pub grouse_red: Colour,
    pub grouse_bill: Colour,
    pub red_crowned_crane: Colour,
    pub red_crowned_crane_bill: Colour,
    pub blue_crane: Colour,
    pub blue_crane_tertials: Colour,
    pub blue_crane_crown: Colour,
    pub blue_crane_bill: Colour,
    pub khulan: Colour,
    pub khulan_winter: Colour,
    pub khulan_dark: Colour,
    pub kiang: Colour,
    pub kiang_winter: Colour,
    pub kiang_dark: Colour,
    pub wild_ass_white: Colour,
    pub sheep_shorn: Colour,
    pub sheep_fleece: Colour,
    pub sheep_face: Colour,
    pub sheep_dark: Colour,
    pub cattle_red: Colour,
    pub cattle_black: Colour,
    pub cattle_white: Colour,
    pub cattle_muzzle: Colour,
    pub cattle_horn: Colour,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Foliage {
    pub trunk: Colour,
    pub bare_limb: Colour,
    pub broadleaf: Vec<Colour>,
    pub conifer: Vec<Colour>,
    pub yew: Colour,
    pub gorse: Colour,
    pub broom: Colour,
    pub hedge: Colour,
    pub vegetables: Colour,
    pub tint_winter: [f32; 3],
    pub tint_spring: [f32; 3],
    pub tint_summer: [f32; 3],
    pub tint_autumn: [f32; 3],
}

impl Foliage {
    /// What the leaves are multiplied by at a phase of the year: 0 midwinter,
    /// 0.25 spring, summer from 0.4 to 0.66, autumn at 0.78, and round to
    /// winter again. The leaves hold their summer green until late August
    /// and turn in a few weeks.
    pub fn tint(&self, phase: f32) -> [f32; 3] {
        let keys: [(f32, [f32; 3]); 6] =
            [(0.0, self.tint_winter), (0.25, self.tint_spring), (0.4, self.tint_summer), (0.66, self.tint_summer), (0.78, self.tint_autumn), (1.0, self.tint_winter)];
        let i = keys.iter().position(|k| k.0 > phase).unwrap_or(5).max(1);
        let (a, b) = (keys[i - 1], keys[i]);
        let t = ((phase - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
        [a.1[0] + (b.1[0] - a.1[0]) * t, a.1[1] + (b.1[1] - a.1[1]) * t, a.1[2] + (b.1[2] - a.1[2]) * t]
    }
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Water {
    pub river: Colour,
    pub river_bank: Colour,
    pub river_tint_winter: [f32; 3],
    pub sea_floor: Colour,
}

impl Water {
    /// What the rivers are multiplied by at a phase of the year (0
    /// midwinter, 0.5 midsummer): the winter tint in the depth of winter,
    /// fading out by the end of February and in again from November.
    pub fn river_tint(&self, phase: f32) -> [f32; 3] {
        let winter = (((phase * std::f32::consts::TAU).cos() - 0.45) / 0.55).clamp(0.0, 1.0);
        self.river_tint_winter.map(|t| 1.0 + (t - 1.0) * winter)
    }
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Smoke {
    pub puff: Colour,
    pub steam: Colour,
    pub soot: Colour,
    pub stack_top: Colour,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Rail {
    pub ballast: Colour,
    pub rails: Colour,
    pub earthworks: Colour,
    pub bank_top: Colour,
    pub bank_grass: Colour,
    pub bank_grass_shade: Colour,
    pub sea_wall: Colour,
    pub bank_scree: Colour,
    pub stone: Colour,
    pub viaduct_brick: Colour,
    pub tunnel_mouth: Colour,
    pub girder: Colour,
    pub rope: Colour,
    pub buffer: Colour,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Bridges {
    pub road_stone: Colour,
    pub lane_stone: Colour,
    pub arch_shadow: Colour,
    pub causeway: Colour,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Vehicles {
    /// the engine's cab and its tender
    pub engine: Colour,
    pub engine_black: Colour,
    /// the iron jacket of the engine's boiler, its brass, and its red (the wheels, the cowcatcher)
    pub engine_jacket: Colour,
    pub engine_brass: Colour,
    pub engine_red: Colour,
    /// the goods vans, each in one of these
    pub wagons: Vec<Colour>,
    pub van_roof: Colour,
    /// the coal wagons' wood, and coal
    pub coal_wagon: Colour,
    pub coal: Colour,
    /// the passenger carriages: their paint, their gold lining, their roofs
    pub carriage: Colour,
    pub carriage_lining: Colour,
    pub carriage_roof: Colour,
    /// windows, and the headlamp's lens
    pub window: Colour,
    pub window_lit: Colour,
    pub cart_wood: Colour,
    pub cart_canvas: Colour,
    pub cart_wheels: Colour,
    pub horse: Colour,
    pub boat_hull: Colour,
    pub boat_deck: Colour,
    pub boat_mast: Colour,
    pub sail: Colour,
    pub jib: Colour,
    pub cars: Vec<Colour>,
}

/// The materials of the twentieth century and after: the building forms of
/// the run to 2050 (`forms`) take their colours from here.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Modern {
    pub concrete: Colour,
    pub render: Colour,
    pub portland: Colour,
    pub spandrel: Colour,
    pub mullion: Colour,
    pub curtain_glass: Colour,
    pub tower_glass: Colour,
    pub sky_glass: Colour,
    pub bronze_glass: Colour,
    pub green_glass: Colour,
    pub stone_panel: Colour,
    pub terracotta: Colour,
    pub copper: Colour,
    pub cladding_blue: Colour,
    pub cladding_green: Colour,
    pub cladding_white: Colour,
    pub cladding_timber: Colour,
    pub shed_roof: Colour,
    pub felt: Colour,
    pub gravel: Colour,
    pub green_roof: Colour,
    pub solar_panel: Colour,
    pub panels: Vec<Colour>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Marks {
    pub pole: Colour,
    pub finial: Colour,
    pub cloth_pale: Colour,
    pub fence_timber: Colour,
    pub post_shade: Colour,
    pub peg: Colour,
    pub hover: Colour,
    pub hover_alpha: f32,
    pub outline_plain: Colour,
    pub outline_alpha: f32,
}

/// Every named colour of the scenery, a table for each material or kind of thing.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Palette {
    pub ground: Ground,
    pub walls: Walls,
    pub roofs: Roofs,
    pub thatch: Thatch,
    pub slate: Slate,
    pub timber: Timber,
    pub stone: Stone,
    pub brick: Brick,
    pub glass: Glass,
    pub iron: Iron,
    pub goods: Goods,
    pub foliage: Foliage,
    pub flora: Flora,
    pub fauna: Fauna,
    pub water: Water,
    pub smoke: Smoke,
    pub rail: Rail,
    pub bridges: Bridges,
    pub vehicles: Vehicles,
    pub marks: Marks,
    pub modern: Modern,
}

/// The look file as it stands in the source tree. The palette's tables are
/// read out of it; the rest of it is the viewer's.
const LOOK_FILE: &str = include_str!("../../isostate-viewer/assets/look.toml");

impl Palette {
    /// The tables of the look file that are the palette's.
    pub const TABLES: &'static [&'static str] =
        &["ground", "walls", "roofs", "thatch", "slate", "timber", "stone", "brick", "glass", "iron", "goods", "foliage", "flora", "fauna", "water", "smoke", "rail", "bridges", "vehicles", "marks", "modern"];

    /// The walls of a shed in a works yard: brick of one sort or another, or stone.
    pub fn yard_shed_wall(&self, v: f32) -> Rgba {
        *[self.brick.red, self.brick.shed, self.stone.shed, self.brick.dark][(v * 4.0) as usize % 4]
    }

    /// The palette of the standard look, as the file in the source tree has it.
    pub fn standard() -> Palette {
        // the file is part of the program: if it is wrong the program is, and the tests say so
        let mut look: toml::Table = toml::from_str(LOOK_FILE).unwrap_or_else(|e| panic!("the built-in look: {e}"));
        Palette::take_from(&mut look).unwrap_or_else(|e| panic!("the built-in look: {e}"))
    }

    /// Take the palette's tables out of a look file that has been read, leaving
    /// the viewer's tables behind.
    pub fn take_from(look: &mut toml::Table) -> Result<Palette, String> {
        let mut mine = toml::Table::new();
        for name in Palette::TABLES {
            if let Some(t) = look.remove(*name) {
                mine.insert((*name).to_string(), t);
            }
        }
        let mut palette: Palette = mine.try_into().map_err(|e| e.to_string())?;
        palette.check()?;
        palette.mark_for_winter();
        Ok(palette)
    }

    /// (Winter, task D.) Mark the tokens that winter does not simply lay snow
    /// on (`colour::settles`): what is ground or grows on it takes frost,
    /// standing water freezes, and nothing settles on a fire or the mouth of
    /// a flue. Every other token is something snow lies on where it faces the
    /// sky. The viewer's material for buildings reads the mark; a generator
    /// has only to use each token for what it is named for.
    fn mark_for_winter(&mut self) {
        use crate::colour::settles::{FROST, ICE, NOTHING};
        let mark = |list: &mut [&mut Colour], how: f32| list.iter_mut().for_each(|c| **c = c.settling(how));
        // every token of the ground is named here, so that a new one cannot be left out
        let Ground {
            road_gravel,
            lane_dust,
            farm_lane,
            street_earth,
            market_paving,
            farmyard,
            farmyard_edge,
            station_platform,
            churchyard_grass,
            spoil_coal,
            spoil_ironstone,
            spoil_stone,
            spoil_clay,
            charcoal_clamp,
            charcoal_clamp_top,
            yard_cinders,
            yard_setts,
            yard_earth,
            shop_pavement,
            charcoal_hearth,
            yard_weeds,
            clay_face,
            clay_bottom,
            slag,
            furnace_bank,
            garden,
            garden_bed,
            garden_path,
            back_yard,
            tarmac,
            tarmac_worn,
            road_line,
        } = &mut self.ground;
        mark(
            &mut [
                farm_lane,
                street_earth,
                market_paving,
                farmyard,
                farmyard_edge,
                station_platform,
                churchyard_grass,
                spoil_coal,
                spoil_ironstone,
                spoil_stone,
                spoil_clay,
                yard_cinders,
                yard_setts,
                yard_earth,
                shop_pavement,
                charcoal_hearth,
                yard_weeds,
                clay_face,
                clay_bottom,
                slag,
                furnace_bank,
                garden,
                garden_bed,
                garden_path,
                back_yard,
            ],
            FROST,
        );
        // what grows round a house, the wet bank of a river, and a railway's own ground
        let (f, w) = (&mut self.foliage, &mut self.water);
        mark(&mut [&mut f.hedge, &mut f.vegetables, &mut w.river_bank, &mut self.bridges.causeway, &mut self.modern.green_roof], FROST);
        // the railway's tokens are all named here too, as the ground's are: its banks (of
        // grass, of scree on the fells, pitched with stone by the sea) take frost; its track
        // is run over every day and keeps clear, with the rope of an inclined plane between
        // the rails; and snow lies on what is built of stone, brick and iron along it
        let Rail { ballast, rails, earthworks, bank_top, bank_grass, bank_grass_shade, sea_wall, bank_scree, stone: _, viaduct_brick: _, tunnel_mouth, girder: _, rope, buffer: _ } = &mut self.rail;
        mark(&mut [bank_top, bank_grass, bank_grass_shade, sea_wall, bank_scree], FROST);
        // a mill pond, a water butt
        mark(&mut [&mut w.river], ICE);
        // fires, and what is hot over one: a smouldering clamp, the top of a bank of coke ovens,
        // the mouth of a flue and the top of a house's stack, the iron plate of a furnace's shell,
        // a stove, a boiler or a converter (pig iron in the stack is drawn in the same plate, and
        // goes without its snow for that); the dark of a tunnel or under an arch; and what is
        // trodden and run over every day, the roads and the railway's track, which keep clear
        // and so stay as easy to follow in winter as in summer
        mark(
            &mut [
                road_gravel,
                lane_dust,
                tarmac,
                tarmac_worn,
                road_line,
                ballast,
                rails,
                rope,
                earthworks,
                charcoal_clamp,
                charcoal_clamp_top,
                &mut self.roofs.coke_ovens,
                &mut self.iron.glow,
                &mut self.iron.plate,
                &mut self.iron.converter,
                &mut self.glass.lighthouse_lamp,
                &mut self.smoke.soot,
                &mut self.smoke.stack_top,
                tunnel_mouth,
                &mut self.bridges.arch_shadow,
            ],
            NOTHING,
        );
    }

    /// What the types cannot say: a list of tints needs a tint in it.
    fn check(&self) -> Result<(), String> {
        for (name, list) in [
            ("foliage.broadleaf", &self.foliage.broadleaf),
            ("foliage.conifer", &self.foliage.conifer),
            ("stone.upland_farm", &self.stone.upland_farm),
            ("vehicles.wagons", &self.vehicles.wagons),
            ("roofs.awnings", &self.roofs.awnings),
            ("walls.door_paints", &self.walls.door_paints),
            ("vehicles.cars", &self.vehicles.cars),
            ("modern.panels", &self.modern.panels),
        ] {
            if list.is_empty() {
                return Err(format!("`{name}` needs at least one colour"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colour::hex;

    #[test]
    fn the_standard_palette_reads() {
        let pal = Palette::standard();
        assert_eq!(*pal.brick.red, hex(0xb5634c));
        assert_eq!(pal.foliage.broadleaf.len(), 5);
        assert_eq!(pal.walls.town_house(0.0), *pal.walls.cream);
        assert_eq!(pal.walls.town_house(0.99), *pal.walls.cream);
    }

    #[test]
    fn the_palette_says_what_winter_does_to_each_thing() {
        use crate::colour::settles::{FROST, ICE, NOTHING, SNOW};
        let pal = Palette::standard();
        // snow lies on roofs, walls and goods
        for c in [pal.roofs.tile_red, pal.slate.house, pal.thatch.cottage, pal.stone.yard_wall, pal.brick.red, pal.goods.coal, pal.timber.planks, pal.bridges.road_stone, pal.roofs.church_lead] {
            assert_eq!(c[3], SNOW);
        }
        // the ground round a house, its garden and what grows in it take frost, as the land does
        for c in [pal.ground.garden, pal.ground.garden_bed, pal.ground.back_yard, pal.ground.farm_lane, pal.ground.yard_cinders, pal.foliage.hedge, pal.foliage.vegetables, pal.rail.bank_grass, pal.rail.sea_wall] {
            assert_eq!(c[3], FROST);
        }
        assert_eq!(pal.water.river[3], ICE);
        // and nothing settles on a fire, a flue's mouth, a house's stack or hot iron
        for c in [pal.iron.glow, pal.iron.plate, pal.smoke.soot, pal.smoke.stack_top, pal.roofs.coke_ovens, pal.ground.charcoal_clamp] {
            assert_eq!(c[3], NOTHING);
        }
        // nor on a road or the railway's track, which are trodden clear
        for c in [pal.ground.road_gravel, pal.ground.lane_dust, pal.rail.ballast, pal.rail.rails] {
            assert_eq!(c[3], NOTHING);
        }
        // smoke is drawn thin by its alpha, which is not a mark
        assert_eq!((pal.smoke.puff[3], pal.smoke.steam[3]), (1.0, 1.0));
    }

    #[test]
    fn the_look_file_keeps_its_other_tables() {
        let mut look: toml::Table = toml::from_str(LOOK_FILE).unwrap();
        Palette::take_from(&mut look).unwrap();
        // what is left is the viewer's: the land and sea paints, the light and the lens
        for name in Palette::TABLES {
            assert!(!look.contains_key(*name));
        }
        assert!(look.contains_key("sun") && look.contains_key("land"));
    }

    #[test]
    fn a_missing_or_misnamed_colour_is_an_error() {
        let mut look: toml::Table = toml::from_str(LOOK_FILE).unwrap();
        look["brick"].as_table_mut().unwrap().remove("red");
        assert!(Palette::take_from(&mut look).unwrap_err().contains("red"));
        let mut look: toml::Table = toml::from_str(LOOK_FILE).unwrap();
        look["brick"].as_table_mut().unwrap().insert("rde".into(), toml::Value::String("#000000".into()));
        assert!(Palette::take_from(&mut look).is_err());
        let mut look: toml::Table = toml::from_str(LOOK_FILE).unwrap();
        look["foliage"].as_table_mut().unwrap().insert("conifer".into(), toml::Value::Array(vec![]));
        assert!(Palette::take_from(&mut look).unwrap_err().contains("foliage.conifer"));
    }

    #[test]
    fn the_rivers_are_steel_in_midwinter_only() {
        let w = Palette::standard().water;
        assert_eq!(w.river_tint(0.0), w.river_tint_winter);
        assert_eq!(w.river_tint(0.5), [1.0; 3]);
        assert_eq!(w.river_tint(0.25), [1.0; 3]);
        assert_eq!(w.river_tint(0.8), [1.0; 3]);
        assert!(w.river_tint(0.95)[0] < 1.0 && w.river_tint(0.95)[0] > w.river_tint_winter[0]);
    }

    #[test]
    fn the_leaves_turn_through_the_year() {
        let f = Palette::standard().foliage;
        assert_eq!(f.tint(0.0), f.tint_winter);
        assert_eq!(f.tint(0.5), f.tint_summer);
        assert_eq!(f.tint(0.25), f.tint_spring);
        let between = f.tint(0.125);
        assert!((between[1] - (f.tint_winter[1] + f.tint_spring[1]) * 0.5).abs() < 1e-6);
        // green through the summer, gold in October
        assert_eq!(f.tint(0.64), f.tint_summer);
        assert_eq!(f.tint(0.78), f.tint_autumn);
        assert!(f.tint(0.72)[0] > 1.2 && f.tint(0.78)[0] > f.tint(0.78)[1] * 1.5);
    }
}
