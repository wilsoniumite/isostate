//! The look: every colour the scenery is built in, and the light and the lens
//! it is seen through, read from one file. The standard look is
//! `assets/look.toml`, built into the viewer as the font is; `--look FILE`
//! lays another file over it, which need name only what it changes.
//!
//! The scenery code takes the look as an argument and never keeps colours of
//! its own, so trying a direction is a change of data. The look is shared in
//! an `Arc`, as a year's scenery is built off the main thread.
//!
//! The look has two halves. The named colours of the scenery are the palette,
//! which belongs to the generators (the isostate-gen crate, which has no Bevy
//! in it) and is read out of the same file. The land's and the sea's paints,
//! the light and the lens are the viewer's, and are here.
//!
//! The ground and the sea are painted by shaders; their colours are tables of
//! the look like any other, handed to the shaders as uniforms (`Land`, `Sea`).
//!
//! Not here: the interface's colours (ui.rs, game.rs, icons.rs).

use std::sync::Arc;

use bevy::prelude::{Color, Deref, Resource};
use serde::Deserialize;

/// The standard look, as the file in the source tree has it.
pub const STANDARD: &str = include_str!("../assets/look.toml");

/// The water x-ray (`--xray`; Lexi, 2 December 2026): every water the sea's shader draws, the sea
/// and the lakes, solid red, and the rivers solid blue, so that a picture says at a glance what is
/// water and what is ground painted like it. Laid over the look, and over a look file.
pub const XRAY: &str = "[sea]\nshallows = \"#ff0000\"\nshelf = \"#ff0000\"\ndeep = \"#ff0000\"\nopen = \"#ff0000\"\n\n[water_surface]\nopacity_shallows = 1.0\nopacity_deep = 1.0\n\n[water]\nriver = \"#0000ff\"\n";

/// The look in use, where systems can reach it.
#[derive(Resource, Clone, Deref)]
pub struct TheLook(pub Arc<Look>);

// ------------------------------------------------------------------ a colour

/// A colour token and the palette of the scenery are the generators', which
/// have no Bevy in them (isostate-gen); the look is that palette and, beside
/// it, what the viewer alone needs.
pub use isostate_gen::{Colour, Palette};

/// A look token as a Bevy colour, for a light or a material
/// (`look.sky.light.color()`).
pub trait ToColor {
    fn color(self) -> Color;
}

impl ToColor for Colour {
    fn color(self) -> Color {
        let s = self.srgb();
        Color::srgb(s[0], s[1], s[2])
    }
}

// ------------------------------------------------------------------ what the shaders paint

/// A table of colours for a shader: the table as the look file has it, and the
/// same colours laid out as the shader's uniform, field for field. The shader
/// declares a struct with the same fields in the same order (a test checks it).
macro_rules! shader_paint {
    ($(#[$doc:meta])* $table:ident as $uniform:ident { $($name:ident),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Deserialize, Clone, Debug)]
        #[serde(deny_unknown_fields)]
        pub struct $table {
            $(pub $name: Colour,)*
        }

        #[derive(Clone, Copy, Debug, bevy::reflect::Reflect, bevy::render::render_resource::ShaderType)]
        pub struct $uniform {
            $(pub $name: bevy::math::Vec4,)*
        }

        impl $table {
            /// The fields, in the order the shader must declare them.
            #[allow(dead_code)]
            pub const NAMES: &'static [&'static str] = &[$(stringify!($name)),*];

            pub fn uniform(&self) -> $uniform {
                $uniform { $($name: self.$name.srgb4(),)* }
            }
        }
    };
}

shader_paint! {
    /// The land itself, as terrain.wesl paints it.
    Land as LandUniform {
        soil,
        soil_winter,
        stubble,
        corn_green,
        wheat_ripe,
        barley_ripe,
        oats_ripe,
        roots,
        roots_winter,
        hay,
        hay_spring,
        hay_tall,
        hay_drying,
        hay_winter,
        fallow_weeds,
        pasture,
        pasture_light,
        pasture_deep,
        pasture_pale,
        grass_dry,
        grass_autumn,
        grass_winter,
        balk,
        headland,
        water_meadow,
        rock,
        snow,
        frost,
        hedge,
        hedge_autumn,
        hedge_winter,
        field_wall,
        wood,
        wood_shade,
        wood_spring,
        wood_autumn,
        wood_winter,
        heath,
        heath_hill,
        heath_mountain,
        heath_brown,
        heather_drift,
        heather_drift_bloom,
        heather,
        heather_bloom,
        gorse,
        gorse_flower,
        town_earth,
        garden,
        garden_dug,
        cobbles,
        town_far,
        yard,
        yard_cinder,
        yard_gravel,
        yard_lane,
        derelict,
        derelict_weeds,
        quarry,
        clay_pit,
        iron_mine,
        colliery,
        seabed_sand,
        seabed_shelf,
        seabed_deep,
        beach_wet,
        beach,
        shingle,
        soil_light,
        soil_red,
        rough_grass,
        river_thread,
        shore_far,
        moor_grass,
        bracken,
        bracken_autumn,
        rushes,
        close_grass,
        orchard,
        orchard_blossom,
        town_roofs_far,
        town_roofs_far_hills,
        close_grass_hills,
        marsh_reed,
        marsh_reed_winter,
        marsh_sedge,
        marsh_pool,
        marsh_ice,
        saltmarsh,
        saltmarsh_winter,
        saltmarsh_bloom,
        mud,
    }
}

/// What covers the ground where the showcase works it out from the land's conditions (living.rs
/// `Cover`, `Catalogue::covering`): each cover's colour as it grows and as it rests (`_rest`),
/// the bare face of each rock of the catalogue of living things, and the colour of each of its
/// flowers. Mixed by the shares a spot's conditions give each (conditions.rs), and never by what
/// biome or place the spot is (Lexi, 7 December 2026), so the shader has no colours of its own
/// for any biome or place.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct GroundCover {
    pub meadow: Colour,
    pub meadow_rest: Colour,
    pub dry_grass: Colour,
    pub dry_grass_rest: Colour,
    pub tundra: Colour,
    pub tundra_rest: Colour,
    pub woodland: Colour,
    pub woodland_rest: Colour,
    pub forest: Colour,
    pub forest_rest: Colour,
    pub moss: Colour,
    pub moss_rest: Colour,
    pub heath: Colour,
    pub heath_rest: Colour,
    pub mire: Colour,
    pub mire_rest: Colour,
    pub fen: Colour,
    pub fen_rest: Colour,
    pub damp: Colour,
    pub damp_rest: Colour,
    pub earth_grey: Colour,
    pub earth_pale: Colour,
    pub earth_brown: Colour,
    pub earth_red: Colour,
    pub ice: Colour,
    pub ice_rest: Colour,
    pub mud: Colour,
    pub reeds: Colour,
    pub reeds_rest: Colour,
    pub glasswort: Colour,
    pub glasswort_rest: Colour,
    pub rocks: std::collections::BTreeMap<String, Colour>,
    pub flowers: std::collections::BTreeMap<String, Colour>,
}

impl GroundCover {
    /// A cover's colour as it grows and as it rests (a rock's is its own, from `rocks`: the
    /// catalogue's "stone" where the rock has none here).
    pub fn of(&self, cover: crate::living::Cover, rock: &str) -> [Colour; 2] {
        use crate::living::Cover;
        match cover {
            Cover::Meadow => [self.meadow, self.meadow_rest],
            Cover::DryGrass => [self.dry_grass, self.dry_grass_rest],
            Cover::Tundra => [self.tundra, self.tundra_rest],
            Cover::Woodland => [self.woodland, self.woodland_rest],
            Cover::Forest => [self.forest, self.forest_rest],
            Cover::Moss => [self.moss, self.moss_rest],
            Cover::Heath => [self.heath, self.heath_rest],
            Cover::Mire => [self.mire, self.mire_rest],
            Cover::Fen => [self.fen, self.fen_rest],
            Cover::Damp => [self.damp, self.damp_rest],
            Cover::EarthGrey => [self.earth_grey; 2],
            Cover::EarthPale => [self.earth_pale; 2],
            Cover::EarthBrown => [self.earth_brown; 2],
            Cover::EarthRed => [self.earth_red; 2],
            Cover::Ice => [self.ice, self.ice_rest],
            Cover::Rock => [self.rock(rock); 2],
            Cover::Mud => [self.mud; 2],
            Cover::Reeds => [self.reeds, self.reeds_rest],
            Cover::Glasswort => [self.glasswort, self.glasswort_rest],
        }
    }

    /// A rock's bare face: its own colour, or the stone's where it has none here.
    pub fn rock(&self, name: &str) -> Colour {
        self.rocks.get(name).or_else(|| self.rocks.get(crate::living::STONE)).copied().unwrap_or(self.earth_grey)
    }
}

shader_paint! {
    /// The sea's surface, as sea.wesl paints it.
    Sea as SeaUniform {
        shallows,
        shelf,
        deep,
        open,
        foam,
    }
}

/// A table of numbers for a shader: the table as the look file has it, and the same numbers laid
/// out as the shader's uniform, field for field, with what the viewer sets after them. The shader
/// declares a struct with the same fields in the same order (a test checks it).
macro_rules! shader_numbers {
    ($(#[$doc:meta])* $table:ident as $uniform:ident { $($name:ident),* $(,)? } then { $($(#[$xdoc:meta])* $extra:ident),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Deserialize, Clone, Copy, Debug)]
        #[serde(deny_unknown_fields)]
        pub struct $table {
            $(pub $name: f32,)*
        }

        #[derive(Clone, Copy, Debug, bevy::reflect::Reflect, bevy::render::render_resource::ShaderType)]
        pub struct $uniform {
            $(pub $name: f32,)*
            $($(#[$xdoc])* pub $extra: f32,)*
        }

        impl $table {
            /// The fields, in the order the shader must declare them.
            #[allow(dead_code)]
            pub const NAMES: &'static [&'static str] = &[$(stringify!($name),)* $(stringify!($extra)),*];

            pub fn uniform(&self, $($extra: f32),*) -> $uniform {
                $uniform { $($name: self.$name,)* $($extra,)* }
            }
        }
    };
}

shader_numbers! {
    /// How the water moves and froths and how clear it is, as sea.wesl draws it (and terrain.wesl,
    /// where the ground paints the water by the sea's own functions). These were numbers written
    /// into the shaders; in the look they are tuned with no build (Lexi, 2 December 2026, on making
    /// the water cheaper to tweak). Each is said in the look file.
    WaterSurface as WaterSurfaceUniform {
        steps_per_second,
        froth_grain,
        froth_threshold,
        froth_far,
        froth_white,
        froth_band,
        froth_band_most,
        caps_grain,
        caps_threshold,
        caps_white,
        surf_speed,
        surf_spacing,
        surf_white,
        ripple_grain,
        ripple_speed,
        ripple_strength,
        opacity_shallows,
        opacity_deep,
    } then {
        /// the clock the water moves by, in seconds: below nought it is the game's own
        /// (`globals.time`); at nought or more the water stands still at that moment (`--time`,
        /// main.rs `WaterClock`)
        clock,
    }
}

/// The water's clock as it follows the game's: any number below nought.
pub const FOLLOW_THE_GAME: f32 = -1.0;

// ------------------------------------------------------------------ the light and the lens

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Sun {
    pub turn: f32,
    pub height_winter: f32,
    pub height_summer_adds: f32,
    pub strength_winter: f32,
    pub strength_summer_adds: f32,
    pub colour_winter: [f32; 3],
    pub colour_summer_adds: [f32; 3],
}

impl Sun {
    /// The sun's height above the horizon, in radians; `summer` runs from 0 at midwinter to 1 at midsummer.
    pub fn height(&self, summer: f32) -> f32 {
        self.height_winter + self.height_summer_adds * summer
    }

    pub fn strength(&self, summer: f32) -> f32 {
        self.strength_winter + self.strength_summer_adds * summer
    }

    pub fn colour(&self, summer: f32) -> Color {
        let (w, a) = (self.colour_winter, self.colour_summer_adds);
        Color::srgb(w[0] + a[0] * summer, w[1] + a[1] * summer, w[2] + a[2] * summer)
    }
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Shadows {
    pub cascades: usize,
    pub first_far: f32,
    pub max_distance: f32,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Sky {
    pub background: Colour,
    pub light: Colour,
    pub brightness: f32,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Haze {
    pub colour: Colour,
    pub sun_glow: Colour,
    pub sun_glow_strength: f32,
    pub sun_glow_tightness: f32,
    pub start: f32,
    pub end: f32,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Tonemap {
    None,
    Linear,
    Reinhard,
    ReinhardLuminance,
    AcesFitted,
    Agx,
    SomewhatBoringDisplayTransform,
    TonyMcMapface,
    BlenderFilmic,
    KhronosPbrNeutral,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Post {
    pub tonemapping: Tonemap,
    pub exposure: f32,
    pub bloom: f32,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Quality {
    Low,
    Medium,
    High,
    Ultra,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct AmbientOcclusion {
    pub on: bool,
    pub quality: Quality,
    pub radius: f32,
    pub thickness: f32,
    /// The grain smoothed over frames: the view camera's temporal anti-aliasing,
    /// with its jitter, in place of SMAA (main.rs `spawn_view_camera`)
    pub temporal: bool,
    /// With `temporal`, how much the picture is sharpened again, 0 to 1 (Bevy's contrast-adaptive
    /// sharpening; 0 leaves it out)
    pub temporal_sharpening: f32,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct TiltShift {
    pub on: bool,
    pub focus: f32,
    pub widest: f32,
    pub narrowest: f32,
}

impl TiltShift {
    /// The lens opening at a camera distance: shallow focus when far away, gentler up close.
    /// Nearer than the close view (`shots::CLOSE_DIST`) it narrows in step with the distance:
    /// a thing a given share nearer or further than the spot looked at is blurred as the opening
    /// over the distance (the lens's own length is small beside it), which this holds where it
    /// is at the close view. Kept between `widest` and `narrowest` all the way in, the blur grew
    /// as the camera came nearer, four times as much at 0.4 as at 1.5 (round 47).
    pub fn f_stops(&self, dist: f32) -> f32 {
        (self.focus / dist).clamp(self.widest, self.narrowest) / crate::shots::near_scale(dist)
    }
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Surfaces {
    pub buildings: f32,
    pub paths: f32,
    pub foliage: f32,
    pub boats_and_marks: f32,
    pub painted_reflectance: f32,
    pub ground: f32,
    pub ground_reflectance: f32,
    pub river: f32,
    pub river_reflectance: f32,
    pub sea: f32,
    pub sea_reflectance: f32,
    pub smoke_translucence: f32,
    pub bare_limb_translucence: f32,
}

/// How a planet's woods stand (woods.rs `stand_at`; Lexi, 13 December 2026: "some forests are
/// uniform and others mix at most two kinds of trees").
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct Stands {
    /// how far apart the stands' middles are, in cells (a cell is 2 km)
    pub apart: f32,
    /// how far, in all, a tree may stand over its stand's edge into the next, in cells
    pub blend: f32,
    /// the shares of the stands of one kind of tree, of two and of three
    pub kinds: [f32; 3],
}

/// Winter on what is built (`built.rs`, built.wesl); the land's own snow and
/// frost are among its paints.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Winter {
    pub snow: Colour,
    pub snow_bright: f32,
    pub snow_cover: f32,
    pub frost: Colour,
    pub frost_cover: f32,
    pub ice: Colour,
    pub bare_earth: Colour,
    pub winter_grass: Colour,
    pub smoke_fuller: f32,
}

// ------------------------------------------------------------------ the whole look

/// The whole look. The scenery's named colours are the palette, which the
/// generators take; the look stands for it (`look.brick.red` is the
/// palette's brick), so the scenery code reads its colours as it always has.
#[derive(Clone, Debug)]
pub struct Look {
    pub palette: Palette,
    pub land: Land,
    pub ground_cover: GroundCover,
    pub sea: Sea,
    pub water_surface: WaterSurface,
    pub winter: Winter,
    pub sun: Sun,
    pub shadows: Shadows,
    pub sky: Sky,
    pub haze: Haze,
    pub post: Post,
    pub ambient_occlusion: AmbientOcclusion,
    pub tilt_shift: TiltShift,
    pub surfaces: Surfaces,
    pub stands: Stands,
}

impl std::ops::Deref for Look {
    type Target = Palette;
    fn deref(&self) -> &Palette {
        &self.palette
    }
}

/// The viewer's half of the look file: what is left once the palette's
/// tables are taken out.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ViewerHalf {
    land: Land,
    ground_cover: GroundCover,
    sea: Sea,
    water_surface: WaterSurface,
    winter: Winter,
    sun: Sun,
    shadows: Shadows,
    sky: Sky,
    haze: Haze,
    post: Post,
    ambient_occlusion: AmbientOcclusion,
    tilt_shift: TiltShift,
    surfaces: Surfaces,
    stands: Stands,
}

impl Look {
    /// The look built into the viewer.
    pub fn standard() -> Look {
        // the file is part of the program: if it is wrong the program is, and the tests say so
        Look::from_layers(&[("the built-in look", STANDARD)]).unwrap_or_else(|e| panic!("{e}"))
    }

    /// The standard look, with a file laid over it if one is named, and over that the water x-ray
    /// if it is asked for (`--xray`). The file may name only what it changes; a name the standard
    /// look does not have is an error.
    pub fn with(path: Option<&str>, xray: bool) -> Result<Look, String> {
        let text = match path {
            Some(p) => Some(std::fs::read_to_string(p).map_err(|e| format!("cannot read the look file {p}: {e}"))?),
            None => None,
        };
        let mut layers = vec![("the built-in look", STANDARD)];
        if let (Some(p), Some(t)) = (path, text.as_deref()) {
            layers.push((p, t));
        }
        if xray {
            layers.push(("--xray", XRAY));
        }
        Look::from_layers(&layers)
    }

    /// Lay each text over the ones before it, then read the result. The first
    /// must be whole; the others may be partial.
    fn from_layers(layers: &[(&str, &str)]) -> Result<Look, String> {
        let mut whole = toml::Table::new();
        for (i, (name, text)) in layers.iter().enumerate() {
            let table: toml::Table = toml::from_str(text).map_err(|e| format!("{name}: {e}"))?;
            if i == 0 {
                whole = table;
            } else {
                overlay(&mut whole, table, "").map_err(|e| format!("{name}: {e}"))?;
            }
        }
        let name = layers.last().map_or("the look", |l| l.0);
        // TOML has nan and inf for numbers; a light or a lens set to one draws nothing, or stops the viewer
        if let Some(path) = not_a_number(&whole, "") {
            return Err(format!("{name}: `{path}` must be a number, not nan or inf"));
        }
        // the palette's tables first, then what is left, which is the viewer's
        let palette = Palette::take_from(&mut whole).map_err(|e| format!("{name}: {}", e.trim_end()))?;
        let v: ViewerHalf = whole.try_into().map_err(|e: toml::de::Error| format!("{name}: {}", e.to_string().trim_end()))?;
        let look = Look {
            palette,
            land: v.land,
            ground_cover: v.ground_cover,
            sea: v.sea,
            water_surface: v.water_surface,
            winter: v.winter,
            sun: v.sun,
            shadows: v.shadows,
            sky: v.sky,
            haze: v.haze,
            post: v.post,
            ambient_occlusion: v.ambient_occlusion,
            tilt_shift: v.tilt_shift,
            surfaces: v.surfaces,
            stands: v.stands,
        };
        look.check().map_err(|e| format!("{name}: {e}"))?;
        Ok(look)
    }

    /// What the types cannot say (the palette checks its own lists of tints).
    /// These are the settings that would otherwise stop the viewer part way
    /// in, where Bevy or the lens arithmetic refuses them.
    fn check(&self) -> Result<(), String> {
        let s = &self.shadows;
        if s.cascades == 0 || s.cascades > 4 {
            return Err("`shadows.cascades` must be from 1 to 4".into());
        }
        // Bevy's shadows begin 0.1 from the camera
        if s.first_far <= 0.1 || s.max_distance < s.first_far {
            return Err("`shadows.first_far` must be more than 0.1, and `shadows.max_distance` no less than it".into());
        }
        let t = &self.tilt_shift;
        if t.widest <= 0.0 || t.narrowest < t.widest {
            return Err("`tilt_shift.widest` must be more than 0, and `tilt_shift.narrowest` no less than it".into());
        }
        if self.haze.end <= self.haze.start {
            return Err("`haze.end` must be more than `haze.start`".into());
        }
        let st = &self.stands;
        if st.apart <= 0.0 || st.blend < 0.0 || st.kinds.iter().any(|&k| k < 0.0) || st.kinds.iter().sum::<f32>() <= 0.0 {
            return Err("`stands.apart` must be more than 0, `stands.blend` no less than 0, and `stands.kinds` no less than 0 each and more than 0 together".into());
        }
        if self.ambient_occlusion.radius <= 0.0 {
            return Err("`ambient_occlusion.radius` must be more than 0".into());
        }
        if !(0.0..=1.0).contains(&self.ambient_occlusion.temporal_sharpening) {
            return Err("`ambient_occlusion.temporal_sharpening` runs from 0 to 1".into());
        }
        let w = &self.winter;
        if !(0.0..=1.0).contains(&w.snow_cover) || !(0.0..=1.0).contains(&w.frost_cover) {
            return Err("`winter.snow_cover` and `winter.frost_cover` each run from 0 to 1".into());
        }
        if !(1.0..=3.0).contains(&w.snow_bright) {
            return Err("`winter.snow_bright` runs from 1 (as bright as a paint of its colour) to 3".into());
        }
        // a plume is 0.85 solid where it leaves the flue, and more than solid is not a colour
        if !(0.0..=0.17).contains(&w.smoke_fuller) {
            return Err("`winter.smoke_fuller` runs from 0 to 0.17".into());
        }
        let ws = &self.water_surface;
        // a grain of nought draws one blob over the whole sea, and less than nought the same turned
        if ws.froth_grain <= 0.0 || ws.caps_grain <= 0.0 || ws.ripple_grain <= 0.0 || ws.surf_spacing <= 0.0 {
            return Err("`water_surface.froth_grain`, `caps_grain`, `ripple_grain` and `surf_spacing` must each be more than 0".into());
        }
        if ws.steps_per_second < 0.0 || ws.surf_speed < 0.0 || ws.ripple_speed < 0.0 {
            return Err("`water_surface.steps_per_second`, `surf_speed` and `ripple_speed` may not be less than 0 (0 holds it still)".into());
        }
        for (name, v) in [("froth_far", ws.froth_far), ("froth_white", ws.froth_white), ("caps_white", ws.caps_white), ("surf_white", ws.surf_white), ("opacity_shallows", ws.opacity_shallows), ("opacity_deep", ws.opacity_deep)] {
            if !(0.0..=1.0).contains(&v) {
                return Err(format!("`water_surface.{name}` runs from 0 to 1"));
            }
        }
        if ws.froth_band < 0.0 || ws.froth_band_most < ws.froth_band {
            return Err("`water_surface.froth_band` may not be less than 0, and `froth_band_most` no less than it".into());
        }
        Ok(())
    }
}

/// The first number in a table that is nan or inf, by its path ("sun.turn").
fn not_a_number(table: &toml::Table, at: &str) -> Option<String> {
    fn bad(v: &toml::Value) -> bool {
        match v {
            toml::Value::Float(f) => !f.is_finite(),
            toml::Value::Array(a) => a.iter().any(bad),
            _ => false,
        }
    }
    for (key, value) in table {
        let path = if at.is_empty() { key.clone() } else { format!("{at}.{key}") };
        match value {
            toml::Value::Table(t) => {
                if let Some(p) = not_a_number(t, &path) {
                    return Some(p);
                }
            }
            v if bad(v) => return Some(path),
            _ => {}
        }
    }
    None
}

/// Lay `over` on `base`, key by key. Every key laid over must be there already
/// and be of the same kind (a table over a table, a value over a value).
fn overlay(base: &mut toml::Table, over: toml::Table, at: &str) -> Result<(), String> {
    for (key, value) in over {
        let path = if at.is_empty() { key.clone() } else { format!("{at}.{key}") };
        let Some(slot) = base.get_mut(&key) else {
            let near = base.keys().map(|k| (distance(k, &key), k)).filter(|(d, _)| *d <= 3).min();
            let hint = match near {
                Some((_, k)) => format!(" (did you mean `{k}`?)"),
                None => String::new(),
            };
            let what = if at.is_empty() { "the look has no table".to_string() } else { format!("`{at}` has no") };
            return Err(format!("{what} `{key}`{hint}"));
        };
        match (slot, value) {
            (toml::Value::Table(b), toml::Value::Table(o)) => overlay(b, o, &path)?,
            (toml::Value::Table(_), _) => return Err(format!("`{path}` is a table of settings, not one value")),
            (_, toml::Value::Table(_)) => return Err(format!("`{path}` is one value, not a table")),
            (slot, value) => *slot = value,
        }
    }
    Ok(())
}

/// How many letters must change to turn one word into another.
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut prev = row[0];
        row[0] = i;
        for j in 1..=b.len() {
            let cur = row[j];
            row[j] = (prev + (a[i - 1] != b[j - 1]) as usize).min(row[j] + 1).min(row[j - 1] + 1);
            prev = cur;
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_standard_look_reads() {
        let look = Look::standard();
        // a hex colour is the same linear colour meshkit::hex gives
        assert_eq!(*look.brick.red, crate::meshkit::hex(0xb5634c));
        assert_eq!(look.sky.light.color(), Color::srgb(0.78, 0.86, 1.0));
        assert_eq!(look.post.tonemapping, Tonemap::TonyMcMapface);
    }

    #[test]
    fn close_up_the_lens_blurs_no_more_than_from_the_close_view() {
        let t = Look::standard().tilt_shift;
        // from the close view out, as it was
        for d in [1.5, 3.0, 14.0, 70.0, 220.0] {
            assert_eq!(t.f_stops(d), (t.focus / d).clamp(t.widest, t.narrowest), "{d}");
        }
        // nearer, the opening times the distance, which the blur goes by, held where it is at 1.5
        let held = t.f_stops(crate::shots::CLOSE_DIST) * crate::shots::CLOSE_DIST;
        for d in [crate::shots::NEAREST_DIST, 0.6, 1.0, 1.4] {
            assert!((t.f_stops(d) * d - held).abs() < 1e-4, "{d}: {}", t.f_stops(d));
        }
    }

    #[test]
    fn a_partial_file_changes_only_what_it_names() {
        let look = Look::from_layers(&[("standard", STANDARD), ("mine", "[brick]\nred = \"#000000\"\n[sun]\nturn = 1.0\n")]).unwrap();
        assert_eq!(*look.brick.red, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(look.sun.turn, 1.0);
        let standard = Look::standard();
        assert_eq!(look.brick.dark, standard.brick.dark);
        assert_eq!(look.sun.height_winter, standard.sun.height_winter);
    }

    #[test]
    fn an_unknown_name_is_an_error() {
        let e = Look::from_layers(&[("standard", STANDARD), ("mine", "[roofs]\ntile_rde = \"#ff0000\"\n")]).unwrap_err();
        assert!(e.contains("`roofs` has no `tile_rde`") && e.contains("tile_red"), "{e}");
        let e = Look::from_layers(&[("standard", STANDARD), ("mine", "[rooves]\ntile_red = \"#ff0000\"\n")]).unwrap_err();
        assert!(e.contains("no table `rooves`") && e.contains("roofs"), "{e}");
    }

    #[test]
    fn a_bad_value_is_an_error() {
        for bad in [
            "[brick]\nred = \"red\"\n",
            "[brick]\nred = \"#+f+f+f\"\n",
            "[brick]\nred = [1.0, 0.5]\n",
            "[brick]\nred = [1.5, 0.5, 0.0]\n",
            "[brick]\nred = 3\n",
            "[post]\ntonemapping = \"film\"\n",
            "[foliage]\nconifer = []\n",
            "[brick.red]\nx = 1\n",
            "brick = 1\n",
        ] {
            assert!(Look::from_layers(&[("standard", STANDARD), ("mine", bad)]).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_setting_that_would_stop_the_viewer_is_an_error() {
        let read = |over: &str| Look::from_layers(&[("standard", STANDARD), ("mine", over)]);
        // the lens opening is kept between widest and narrowest, which must be that way round
        assert!(read("[tilt_shift]\nwidest = 5.0\nnarrowest = 1.0\n").unwrap_err().contains("tilt_shift.widest"));
        assert!(read("[haze]\nstart = 4.0\nend = 1.0\n").unwrap_err().contains("haze.end"));
        assert!(read("[shadows]\ncascades = 9\n").unwrap_err().contains("shadows.cascades"));
        assert!(read("[shadows]\nmax_distance = 0.0\n").unwrap_err().contains("shadows.first_far"));
        assert!(read("[ambient_occlusion]\nradius = 0.0\n").unwrap_err().contains("ambient_occlusion.radius"));
        assert!(read("[ambient_occlusion]\ntemporal_sharpening = 1.5\n").unwrap_err().contains("ambient_occlusion.temporal_sharpening"));
        // nan and inf are numbers to TOML
        assert!(read("[sun]\nstrength_winter = nan\n").unwrap_err().contains("`sun.strength_winter`"));
        assert!(read("[foliage]\ntint_winter = [1.0, inf, 1.0]\n").unwrap_err().contains("`foliage.tint_winter`"));
        // and an error says where, without a tail of blank lines
        let e = read("[sun]\nturn = \"west\"\n").unwrap_err();
        assert!(e.contains("sun.turn") && !e.ends_with('\n'), "{e:?}");
    }

    /// The names of a struct's fields in a shader's source, in order.
    fn shader_fields(source: &str, name: &str) -> Vec<String> {
        let start = source.find(&format!("struct {name} {{")).unwrap_or_else(|| panic!("no struct {name}"));
        let body = &source[start..];
        let body = &body[body.find('{').unwrap() + 1..body.find('}').unwrap()];
        body.lines().filter_map(|l| l.trim().split_once(':')).map(|(n, _)| n.trim().to_string()).collect()
    }

    #[test]
    fn the_shaders_declare_the_same_colours_in_the_same_order() {
        assert_eq!(shader_fields(include_str!("terrain.wesl"), "LandPaint"), Land::NAMES);
        assert_eq!(shader_fields(include_str!("sea.wesl"), "SeaPaint"), Sea::NAMES);
        // (the ground paints the sea's water where the sea's smooth shore lies over it)
        assert_eq!(shader_fields(include_str!("terrain.wesl"), "SeaPaint"), Sea::NAMES);
        // and the water's numbers, in each
        assert_eq!(shader_fields(include_str!("sea.wesl"), "WaterSurface"), WaterSurface::NAMES);
        assert_eq!(shader_fields(include_str!("terrain.wesl"), "WaterSurface"), WaterSurface::NAMES);
    }

    /// The water's numbers came out of the shaders into the look: the standard look holds the ones
    /// the shaders had, so the water is drawn as it was, and a file may change any one of them.
    /// (But for the shallows' clearness, 0.5 there, which went to 0.7 with the swimming pool's
    /// mend of 19 December 2026: the pale sand showed through too brightly.)
    #[test]
    fn the_water_s_numbers_are_the_look_s_and_the_standard_ones_are_those_the_shaders_had() {
        let w = Look::standard().water_surface;
        let had = [
            (w.steps_per_second, 1.2), (w.froth_grain, 30.0), (w.froth_threshold, 0.08), (w.froth_far, 0.41), (w.froth_white, 0.9), (w.froth_band, 0.04), (w.froth_band_most, 0.06),
            (w.caps_grain, 20.0), (w.caps_threshold, 0.64), (w.caps_white, 0.65), (w.surf_speed, 0.12), (w.surf_spacing, 34.0), (w.surf_white, 0.7),
            (w.ripple_grain, 22.0), (w.ripple_speed, 1.0), (w.ripple_strength, 0.06), (w.opacity_shallows, 0.7), (w.opacity_deep, 0.92),
        ];
        for (i, (now, then)) in had.iter().enumerate() {
            assert_eq!(now, then, "{}", WaterSurface::NAMES[i]);
        }
        let read = |over: &str| Look::from_layers(&[("standard", STANDARD), ("mine", over)]);
        let mine = read("[water_surface]\nsteps_per_second = 3.0\nopacity_deep = 0.8\n").unwrap().water_surface;
        assert_eq!((mine.steps_per_second, mine.opacity_deep, mine.froth_grain), (3.0, 0.8, 30.0));
        assert_eq!(mine.uniform(FOLLOW_THE_GAME).clock, -1.0);
        assert!(read("[water_surface]\nfroth_grain = 0.0\n").unwrap_err().contains("froth_grain"));
        assert!(read("[water_surface]\nopacity_deep = 1.5\n").unwrap_err().contains("opacity_deep"));
        assert!(read("[water_surface]\nfroth_band = 0.1\n").unwrap_err().contains("froth_band_most"));
        assert!(read("[water_surface]\nwaves = 2.0\n").is_err());
    }

    /// A function of a shader, from its line `fn name(` to the closing brace at the line's start.
    fn shader_fn<'a>(source: &'a str, name: &str) -> &'a str {
        let start = source.find(&format!("fn {name}(")).unwrap_or_else(|| panic!("no fn {name}"));
        let body = &source[start..];
        &body[..body.find("\n}").unwrap() + 2]
    }

    #[test]
    fn the_ground_paints_the_sea_s_foam_and_froth_as_the_sea_draws_them() {
        // (where the sea's smooth shore lies over ground above the tide, the ground paints the water,
        // with the sea's own functions, word for word: sea.wesl's head)
        let (sea, ground) = (include_str!("sea.wesl").replace("\r\n", "\n"), include_str!("terrain.wesl").replace("\r\n", "\n"));
        for name in ["hash2", "vnoise", "edge_foam", "froth_at"] {
            assert_eq!(shader_fn(&sea, name), shader_fn(&ground, name), "{name} differs between sea.wesl and terrain.wesl");
        }
    }

    #[test]
    fn the_xray_makes_the_water_solid_red_and_the_rivers_blue() {
        let x = Look::with(None, true).unwrap();
        assert_eq!(x.sea.open.color(), Color::srgb(1.0, 0.0, 0.0));
        assert_eq!((x.water_surface.opacity_shallows, x.water_surface.opacity_deep), (1.0, 1.0));
        assert_eq!(x.water.river.color(), Color::srgb(0.0, 0.0, 1.0));
        // and the rest of the look as it was
        assert_eq!(x.water_surface.froth_grain, Look::standard().water_surface.froth_grain);
    }

    #[test]
    fn colours_may_be_numbers() {
        let c: Colour = toml::from_str::<toml::Table>("c = [1.0, 0.5, 0.0]").unwrap()["c"].clone().try_into().unwrap();
        assert_eq!(c.color(), Color::srgb(1.0, 0.5, 0.0));
        assert_eq!(c[3], 1.0);
    }
}
