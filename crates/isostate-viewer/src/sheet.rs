//! The sheet of years (docs/designs/map-views.md, piece 9): twelve small maps of the Colour
//! row side by side in a wide card, the years spread from the run's first to the clock's, all
//! on one scale, so a figure is one colour on every map. A click on a map sets the clock to its
//! year. Opened by the legend's Sheet chip; the maps are the tints `overlay::wash` paints, a
//! pixel a square, laid in one go (`laid`, the script's `sheet` step says how long it took).

#![allow(deprecated)]

use bevy::prelude::*;
use bevy::ui::FocusPolicy;

use crate::overlay::{self, MapOverlay, Row, Scaling, Takes, M};
use crate::ranges::{Ends, Range};
use crate::replay::Replay;
use crate::ui::{self, text, INK, MUTED};
use crate::{Data, Timeline, UiFont};

/// How many years the sheet shows, and in how many columns.
pub const YEARS: usize = 12;
const COLUMNS: usize = 6;
const PAD: f32 = 16.0;
const GAP: f32 = 8.0;
/// The sea and land with no figure, on the sheet's small maps.
const SEA: [u8; 3] = [168, 186, 194];
const BARE: [u8; 3] = [236, 229, 214];

#[derive(Component)]
struct SheetCard;
#[derive(Component)]
struct Tile(usize);
#[derive(Component)]
struct TileYear(usize);
#[derive(Component)]
struct Shut;

/// What the sheet was laid for, and how long the last laying took.
#[derive(Resource, Default)]
pub struct Sheet {
    laid: Option<(crate::overlay::stack::Stack, usize, usize, bool)>,
    /// the milliseconds from the chip to the maps in the card, the last time
    pub ms: Option<f64>,
    asked: Option<std::time::Instant>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Sheet>().add_systems(Startup, spawn).add_systems(Update, (lay, press, mark).chain());
}

fn spawn(mut commands: Commands) {
    commands.spawn((
        crate::layout::Place::fill(crate::layout::Slot::Wide),
        Node { padding: UiRect::all(Val::Px(PAD)), flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), border_radius: BorderRadius::all(Val::Px(16.0)), ..default() },
        BackgroundColor(ui::PAPER.with_alpha(1.0)),
        BoxShadow::new(Color::srgba(0.25, 0.18, 0.10, 0.18), Val::Px(0.0), Val::Px(3.0), Val::Px(0.0), Val::Px(10.0)),
        Interaction::default(),
        FocusPolicy::Block,
        GlobalZIndex(12),
        Visibility::Hidden,
        SheetCard,
    ));
}

/// The years on the sheet, as indices: from the first to the last played, `k`, evenly, `YEARS`
/// of them (fewer where fewer have been played).
pub fn years(k: usize) -> Vec<usize> {
    let n = YEARS.min(k + 1);
    if n <= 1 {
        return vec![k];
    }
    (0..n).map(|i| (i * k + (n - 1) / 2) / (n - 1)).collect()
}

/// The small maps of measure `m` in `years`, on one scale from the least of their ends to the
/// greatest: for each, its pixels, a square each, and the scale.
pub fn maps(r: &Replay, m: M, which: usize, log: bool, years: &[usize]) -> (Vec<Vec<u8>>, Option<Ends>) {
    let ends = years.iter().filter_map(|&j| overlay::ends_of(r, j, m, which, None, log)).reduce(|a, b| Ends { lo: a.lo.min(b.lo), hi: a.hi.max(b.hi) });
    let scaling = Scaling { range: Range::Whole, ends, log };
    let land: Vec<bool> = (0..r.n).map(|c| overlay::land(r, c)).collect();
    let one = |j: usize| {
        let w = overlay::wash(r, j, m, which, None, scaling);
        let mut px = vec![255u8; r.n * 4];
        for c in 0..r.n {
            let t = &w.cells[c * 4..c * 4 + 4];
            let rgb = if t[3] != 0 && land[c] { [t[0], t[1], t[2]] } else if land[c] { BARE } else { SEA };
            px[c * 4..c * 4 + 3].copy_from_slice(&rgb);
        }
        px
    };
    // (a year's wash is the work; the years are laid side by side on the task pool's threads)
    let pool = bevy::tasks::ComputeTaskPool::get_or_init(bevy::tasks::TaskPool::default);
    let px = pool.scope(|s| {
        for &j in years {
            let one = &one;
            s.spawn(async move { one(j) });
        }
    });
    (px, ends)
}

fn image(r: &Replay, px: Vec<u8>) -> Image {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let mut img = Image::new(Extent3d { width: r.w as u32, height: r.h as u32, depth_or_array_layers: 1 }, TextureDimension::D2, px, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    img.sampler = bevy::image::ImageSampler::linear();
    img
}

/// Lay the sheet when it is opened, or its measure or good changes, or a year is played; hide
/// it when it is shut.
#[allow(clippy::too_many_arguments)]
fn lay(
    mut commands: Commands,
    mut sheet: ResMut<Sheet>,
    ov: Res<MapOverlay>,
    data: Res<Data>,
    tl: Res<Timeline>,
    font: Res<UiFont>,
    layout: Res<crate::layout::Layout>,
    mut images: ResMut<Assets<Image>>,
    mut card: Query<(Entity, &mut Visibility), With<SheetCard>>,
) {
    let Ok((e, mut vis)) = card.single_mut() else { return };
    let r = &data.r;
    let m = ov.stack.get(Row::Colour).filter(|m| m.scaled());
    let open = ov.sheet && ov.on() && m.is_some();
    vis.set_if_neq(if open { Visibility::Inherited } else { Visibility::Hidden });
    if !open {
        sheet.laid = None;
        sheet.asked = None;
        return;
    }
    let m = m.expect("a measure");
    let k = (tl.t.floor() as usize).min(r.ny - 1);
    let last = r.filled.min(r.ny).saturating_sub(1);
    let which = ov.which(m);
    let log = ov.log(m);
    let key = (ov.stack, which, r.filled, log);
    if sheet.laid == Some(key) {
        return;
    }
    let t0 = sheet.asked.take().unwrap_or_else(std::time::Instant::now);
    sheet.laid = Some(key);
    let ys = years(last);
    let (px, _) = maps(r, m, which, log, &ys);
    let f = font.0.clone();
    let wide = layout.rects.wide;
    let tile_w = ((wide.w - 2.0 * PAD - GAP * (COLUMNS - 1) as f32) / COLUMNS as f32).max(40.0);
    let tile_h = tile_w * r.h as f32 / r.w.max(1) as f32;
    let tiles: Vec<(usize, Handle<Image>)> = ys.iter().zip(px).map(|(&j, px)| (j, images.add(image(r, px)))).collect();
    let term = m.row().term;
    let what = match m.row().takes {
        Takes::Good => r.header.goods.get(which).map(|g| format!("{term} · {}", g.label)),
        _ => None,
    }
    .unwrap_or_else(|| term.to_string());
    commands.entity(e).despawn_children().with_children(|p| {
        p.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(10.0), ..default() }).with_children(|row| {
            row.spawn(text(&f, &what, 19.0, INK));
            row.spawn(text(&f, &format!("{} to {} \u{00b7} one scale", r.y0 + ys[0] as i32, r.y0 + last as i32), 13.0, MUTED));
            row.spawn(Node { flex_grow: 1.0, ..default() });
            ui::small_button(row, &f, "Shut", Shut);
        });
        p.spawn(Node { flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(GAP), row_gap: Val::Px(GAP), ..default() }).with_children(|grid| {
            for (j, img) in tiles {
                grid.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), ..default() }, Interaction::default(), FocusPolicy::Block, Tile(j))).with_children(|t| {
                    t.spawn((ImageNode::new(img), Node { width: Val::Px(tile_w), height: Val::Px(tile_h), border_radius: BorderRadius::all(Val::Px(6.0)), ..default() }));
                    t.spawn((text(&f, &(r.y0 + j as i32).to_string(), 13.0, if j == k { INK } else { MUTED }), TileYear(j)));
                });
            }
        });
    });
    sheet.ms = Some(t0.elapsed().as_secs_f64() * 1e3);
}

/// A map on the sheet sets the clock to its year; Shut shuts it.
fn press(mut ov: ResMut<MapOverlay>, mut tl: ResMut<Timeline>, tiles: Query<(&Interaction, &Tile), Changed<Interaction>>, shuts: Query<&Interaction, (Changed<Interaction>, With<Shut>)>) {
    for (i, t) in &tiles {
        if *i == Interaction::Pressed {
            tl.playing = false;
            tl.t = t.0 as f32;
        }
    }
    if shuts.iter().any(|i| *i == Interaction::Pressed) {
        ov.set_sheet(false);
    }
}

/// The year on the clock's map is in ink, the others muted.
fn mark(data: Res<Data>, tl: Res<Timeline>, mut years: Query<(&TileYear, &mut TextColor)>) {
    let k = (tl.t.floor() as usize).min(data.r.ny - 1);
    for (y, mut c) in &mut years {
        let want = if y.0 == k { INK } else { MUTED };
        if c.0 != want {
            c.0 = want;
        }
    }
}

/// The script's `sheet` step: open the sheet, timed from now.
pub fn ask(world: &mut World) {
    world.resource_mut::<Sheet>().asked = Some(std::time::Instant::now());
    world.resource_mut::<MapOverlay>().set_sheet(true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sheet_spreads_twelve_years_from_the_first_to_the_last_and_lays_them_on_one_scale() {
        assert_eq!(years(150), [0, 14, 27, 41, 55, 68, 82, 95, 109, 123, 136, 150]);
        assert_eq!(years(0), [0]);
        assert_eq!(years(4), [0, 1, 2, 3, 4]);
        assert_eq!(years(11), (0..12).collect::<Vec<_>>());
        // on a strip of land whose rent rises, the maps go from pale to dark on one scale: a
        // square is darker in the later year
        let mut r = crate::overlay::tests::strip_years(3);
        let n = r.n;
        for c in 0..n {
            r.rent[2 * n + c] = if r.rent[c] == 0 { 0 } else { r.rent[c].saturating_add(60) };
        }
        let (px, ends) = maps(&r, M::RENT, 0, true, &[0, 2]);
        assert_eq!(px.len(), 2);
        assert!(ends.is_some());
        let dark = |p: &[u8], c: usize| p[c * 4] as u32 + p[c * 4 + 1] as u32 + p[c * 4 + 2] as u32;
        let c = (0..r.n).find(|&c| crate::overlay::land(&r, c) && dark(&px[0], c) != dark(&px[1], c)).expect("a square whose colour moved");
        assert!(dark(&px[1], c) < dark(&px[0], c), "the later year is darker where its rent is higher");
    }
}
