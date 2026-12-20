//! The trees far off fade into the woods' canopy (Lexi's note 86, on her
//! branch `contrib/lexi`: "some kind of LOD would be useful in general,
//! fading individual trees in a forest into just a forest cover for example,
//! keep it soft though with nice fading"; and after: "looking closely at the
//! forests and seeing pixely bits of brown of the barren trees just doesn't
//! look pretty").
//!
//! A tree a long way off is a pixel or two, and a wood of them a speckle that
//! crawls as the view moves. The ground already paints a wood far off by its
//! canopy, its colour going with the seasons (terrain.wesl, `wood`), so the
//! trees can go: as a tree comes down to some three pixels across it begins to
//! go, and by about one it is gone. They go a wood's patch at a time, by a
//! slow noise over the map with a little of the pixel's own in it, so that a
//! wood thins as it goes away rather than ending at a line.
//!
//! The trees' three materials (the evergreens, the broadleaves' leaves, their
//! bare limbs) are Bevy's StandardMaterial with this added (`TreeMaterial`).
//! A tree gone is gone from every pass the camera draws with, the depth and
//! normals the shading reads and the shadows too, or the ground behind it would
//! be hidden by what is not drawn: so the fade is reckoned from the main
//! camera, whose place and scale go to the material every frame
//! (`follow_camera`), and not from the view a pass draws.

use bevy::asset::embedded_asset;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

pub type TreeMaterial = ExtendedMaterial<StandardMaterial, Fade>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct Fade {
    #[uniform(100)]
    pub params: FadeParams,
    /// the cut (cut.rs `Cut::uniform`): nothing is drawn on the side it takes away
    #[uniform(130)]
    pub cut: Vec4,
}

#[derive(Clone, Copy, Debug, Default, Reflect, ShaderType)]
pub struct FadeParams {
    /// the main camera: xyz where it stands, w how wide a pixel is on the map for each cell of
    /// distance from it (0 while there is no camera, and nothing fades)
    pub camera: Vec4,
    /// x and y: how wide a pixel is on the map, in cells, where the trees begin to go and where
    /// they are gone; z: the noise's cells in a cell of the map
    pub band: Vec4,
}

/// How wide a pixel is on the map, in cells, where the trees begin to go (a tree, some 0.05 of
/// a cell across, is then nearly three pixels) and where they are gone (one pixel and a bit).
pub const FADE_FROM: f32 = 0.018;
pub const FADE_TO: f32 = 0.04;
/// The noise the woods go by, in its cells to a cell of the map: patches of half a cell.
pub const PATCHES: f32 = 2.0;

impl MaterialExtension for Fade {
    fn fragment_shader() -> ShaderRef {
        "embedded://isostate_viewer/tree_fade.wesl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        "embedded://isostate_viewer/tree_fade_prepass.wesl".into()
    }
}

pub fn register(app: &mut App) {
    embedded_asset!(app, "tree_fade.wesl");
    embedded_asset!(app, "tree_fade_prepass.wesl");
    app.add_plugins(MaterialPlugin::<TreeMaterial>::default());
}

/// A tree material: `base` as it was, which may discard (so that the shadows' pass runs the
/// fade too), with the fade.
pub fn material(mut base: StandardMaterial) -> TreeMaterial {
    // (a tree's colours are solid, so the mask cuts nothing of its own: it is there so that every
    // pass runs the fragment's fade)
    base.alpha_mode = AlphaMode::Mask(0.5);
    TreeMaterial { base, extension: Fade { params: FadeParams { camera: Vec4::ZERO, band: Vec4::new(FADE_FROM, FADE_TO, PATCHES, 0.0) }, cut: Vec4::ZERO } }
}

/// How wide a pixel is on the map, for each cell of distance from a camera of this vertical field
/// of view (radians) on a picture this many pixels high.
pub fn pixel_per_cell(fov: f32, height: f32) -> f32 {
    2.0 * (0.5 * fov).tan() / height.max(1.0)
}

/// A camera's field of view up and down, in radians: 30 degrees where it does not draw in
/// perspective.
pub fn fov_of(proj: &Projection) -> f32 {
    match proj {
        Projection::Perspective(p) => p.fov,
        _ => 30f32.to_radians(),
    }
}

/// How wide a pixel is on the map for each cell of distance from a camera, on its picture as many
/// logical pixels high as it has (`pixel_per_cell`), for a click's ray (follow.rs, showcase/what.rs).
pub fn pixel_of(cam: &Camera, proj: &Projection) -> f32 {
    pixel_per_cell(fov_of(proj), cam.logical_viewport_size().map_or(1000.0, |s| s.y))
}

/// How far from a camera of this vertical field of view (radians), on a picture this many pixels
/// high, every tree has gone (`FADE_TO`): a tree further off is never drawn, in any pass.
pub fn gone_beyond(fov: f32, height: f32) -> f32 {
    FADE_TO / pixel_per_cell(fov, height)
}

/// Whether trees in a box are all too far from a camera at `at` to be drawn (`gone_beyond`
/// `gone`): its nearest point is further off. So a square of the trees far off is left out of the
/// drawing altogether (`show_trees`), not drawn and faded to nothing in every pass (Lexi 110).
pub fn out_of_reach(at: Vec3, aabb: &bevy::camera::primitives::Aabb, gone: f32) -> bool {
    let nearest = at.clamp(Vec3::from(aabb.min()), Vec3::from(aabb.max()));
    nearest.distance_squared(at) > gone * gone
}

/// The trees' materials, so the camera's place can be given to them.
#[derive(Resource, Clone)]
pub struct TreeMats(pub Vec<Handle<TreeMaterial>>);

/// The main camera's place and scale go to the trees' materials every frame it has moved.
pub fn follow_camera(cams: Query<(&GlobalTransform, &Projection, &Camera), With<crate::MainCam>>, handles: Option<Res<TreeMats>>, mut mats: ResMut<Assets<TreeMaterial>>, mut last: Local<Vec4>) {
    let Some(handles) = handles else { return };
    let Some((tf, proj, cam)) = cams.iter().next() else { return };
    let Projection::Perspective(p) = proj else { return };
    let height = cam.physical_viewport_size().map_or(1000.0, |s| s.y as f32);
    let at = tf.translation();
    let now = at.extend(pixel_per_cell(p.fov, height));
    if *last == now {
        return;
    }
    *last = now;
    for h in &handles.0 {
        if let Some(mut m) = mats.get_mut(h) {
            m.extension.params.camera = now;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shaders_declare_the_uniform_as_the_material_has_it_and_fade_alike() {
        // (as git checks them out on Windows, with CRLF, or elsewhere, with LF)
        let plain = |src: &str| src.replace("\r\n", "\n");
        let (main, pre) = (plain(include_str!("tree_fade.wesl")), plain(include_str!("tree_fade_prepass.wesl")));
        for src in [main.as_str(), pre.as_str()] {
            let body = src.split("struct FadeParams {").nth(1).expect("the shader declares FadeParams").split('}').next().unwrap();
            let fields: Vec<&str> = body.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//")).map(|l| l.split(':').next().unwrap()).collect();
            assert_eq!(fields, ["camera", "band"]);
        }
        // the two passes go by one rule: the same function, word for word
        let rule = |src: &str| src.split("fn faded(").nth(1).expect("the shader has faded").split("\n}\n").next().unwrap().to_string();
        assert_eq!(rule(&main), rule(&pre));
    }

    #[test]
    fn the_trees_go_between_three_pixels_and_one_seen_from_the_usual_distance() {
        // the game's camera (30 degrees) on a picture 1000 high: a pixel is 0.00054 of a cell a cell off
        let k = pixel_per_cell(30f32.to_radians(), 1000.0);
        assert!((k - 0.000536).abs() < 1e-5, "{k}");
        let (from, to) = (FADE_FROM / k, FADE_TO / k);
        // the trees near the usual view (14 cells back) are all there; they go between 34 and 75 cells off
        assert!(from > 30.0 && from < 40.0 && to > 70.0 && to < 80.0, "{from} {to}");
        // a tree 0.05 across: three pixels where it begins to go, a pixel and a bit where it is gone
        assert!(0.05 / FADE_FROM > 2.5 && 0.05 / FADE_TO < 1.5);
    }

    #[test]
    fn a_square_of_trees_is_left_out_only_where_all_of_it_is_past_where_the_trees_have_gone() {
        let gone = gone_beyond(30f32.to_radians(), 1000.0);
        assert!(gone > 70.0 && gone < 80.0, "{gone}");
        // and there, by the shader's rule, not a pixel of a tree is drawn: the fade is whole and
        // above the most the noise asks (`faded`: f > 0.04 + 0.92)
        assert!(FADE_TO / pixel_per_cell(30f32.to_radians(), 1000.0) <= gone + 1e-3);
        let square = |x0: f32| bevy::camera::primitives::Aabb::from_min_max(Vec3::new(x0, 0.0, 0.0), Vec3::new(x0 + 16.0, 0.2, 16.0));
        let at = Vec3::new(0.0, 10.0, 8.0);
        // the square under the camera, one whose near edge is just inside the reach, and one
        // just past it
        assert!(!out_of_reach(at, &square(-8.0), gone));
        assert!(!out_of_reach(at, &square(gone - 2.0), gone));
        assert!(out_of_reach(at, &square(gone + 1.0), gone));
        // the height counts: from high up, nothing below is near
        assert!(out_of_reach(Vec3::new(0.0, gone + 1.0, 8.0), &square(-8.0), gone));
    }

    #[test]
    fn the_ground_paints_the_canopy_as_far_as_the_trees_have_gone() {
        // terrain.wesl holds the numbers the trees go by
        let src = include_str!("terrain.wesl").replace("\r\n", "\n");
        let num = |name: &str| src.split(&format!("const {name}: f32 = ")).nth(1).and_then(|r| r.split(';').next()).and_then(|v| v.parse::<f32>().ok());
        assert_eq!((num("TREES_GO_FROM"), num("TREES_GONE"), num("TREE_PATCHES")), (Some(FADE_FROM), Some(FADE_TO), Some(PATCHES)));
        // and paints the canopy the trees were as far as they have gone (canopy.rs), nowhere
        // else (worked out only where it shows: Lexi 111); its share gone is `faded`'s rule undone,
        // which the shader's twin checks (shader_twin.rs `the_ground_paints_over_as_many_of_the_
        // trees_as_have_gone`)
        assert!(src.contains("if (ground.trees_hidden <= 0.5) {\n                went = 0.0;\n                if (gone > 0.04) {\n                    went = trees_gone(p, gone);") && src.contains("if (went > 0.0) {"));
        assert!(src.contains("return clamp((fade - 0.04 - 0.69 * clump) / 0.23, 0.0, 1.0);"), "none gone at 0.04 and less, as the ground reads it");
        let trees = include_str!("tree_fade.wesl").replace("\r\n", "\n");
        assert!(trees.contains("let clump = vnoise(p.x * fade.band.z, p.z * fade.band.z, 86);") && trees.contains("return f > 0.04 + 0.92 * (0.75 * clump + 0.25 * grain);"));
    }
}
