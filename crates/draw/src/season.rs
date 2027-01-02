//! What the land wears on the card: the map of the weather, and the lists of what its fields wear.
//!
//! The stage says what the whole land wears now and how long it takes to come to that ([`scene::Season`]). Both the last of them and
//! this one lie on the card, and before each picture they are mixed once, as far as the change has come, into the one map that
//! every shader looks up. So snow comes evenly and everywhere at once, and costs the same however many patches are in view. The next one
//! waits until this one has come all the way.

use crate::card::{Card, all_layers, one_layer};
use crate::eye::View;
use crate::pipes::{Layouts, Pipes, SEASON, bound};
use scene::season::{HOW_MANY, SNOW_A_METRE};
use scene::{Airs, Season, Stage};
use std::sync::Arc;
use std::time::Instant;

/// Four numbers of a spot lie in each layer.
const LAYERS: u32 = (HOW_MANY / 4) as u32;

pub(crate) struct Dress {
    /// What it was, and what it comes to.
    pub from: Arc<Season>,
    pub to: Arc<Season>,
    /// How far it has come, 0 to 1.
    pub share: f32,
    /// The same of what is worn in the fields: which number it comes to, in how many seconds, and how far that has come.
    pub fields: (u64, f32),
    pub worn: f32,
    last: Instant,
    /// Both, in turn: the first layers hold the one and the last the other. Which of them is the new one.
    both: wgpu::Texture,
    new_is_first: bool,
    mixed: wgpu::Texture,
    onto: Vec<wgpu::TextureView>,
    /// Where trees come first ([`scene::Grain`]), which never changes.
    grain: wgpu::TextureView,
    how: wgpu::Buffer,
    mixing: wgpu::BindGroup,
    /// The share at which it was last mixed. Nothing has to be done again for one that has come.
    done: Option<(u64, f32)>,
    /// Goes up when the map has been replaced, so that whoever points at it looks again.
    pub version: u64,
}

impl Dress {
    pub fn new(card: &Card, layouts: &Layouts) -> Dress {
        let nothing = Arc::new(Season { number: 0, ..Season::even(0.0, 0.5) });
        let d = Dress::sized(card, layouts, &nothing.airs, nothing.clone());
        d.put(card, &nothing.airs);
        d
    }

    fn sized(card: &Card, layouts: &Layouts, airs: &Airs, season: Arc<Season>) -> Dress {
        let g = &season.grain;
        let grain = card.texture("order of trees", [g.wide as u32, g.high as u32], 1, 1, wgpu::TextureFormat::R8Unorm, wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST);
        card.queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &grain, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            &g.spots,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(g.wide as u32), rows_per_image: Some(g.high as u32) },
            wgpu::Extent3d { width: g.wide as u32, height: g.high as u32, depth_or_array_layers: 1 },
        );
        let grain = grain.create_view(&Default::default());
        let size = [airs.wide as u32, airs.high as u32];
        let both = card.texture("weather, last and next", size, LAYERS * 2, 1, SEASON, wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST);
        let mixed = card.texture("weather", size, LAYERS, 1, SEASON, wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT);
        let how = card.room("how far it has come", 16, wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST);
        let mixing = bound(card, "mixing", &layouts.mixing, &[how.as_entire_binding(), wgpu::BindingResource::TextureView(&all_layers(&both))]);
        let onto = (0..LAYERS).map(|n| one_layer(&mixed, n)).collect();
        Dress { from: season.clone(), to: season, share: 1.0, fields: (0, 0.0), worn: 1.0, last: Instant::now(), both, new_is_first: false, mixed, onto, grain, how, mixing, done: None, version: 0 }
    }

    pub fn map(&self) -> wgpu::TextureView { all_layers(&self.mixed) }
    pub fn grain(&self) -> &wgpu::TextureView { &self.grain }

    /// Follows the stage. Says whether another weather has begun to come, and another dress of the fields: then the patches have to change as well.
    pub fn follow(&mut self, card: &Card, layouts: &Layouts, stage: &Stage, at_once: bool) -> [bool; 2] {
        // After a long picture it goes on from where it was, and does not leap.
        let gone = self.last.elapsed().as_secs_f32().min(0.1);
        self.last = Instant::now();
        // If the next one is there already this one hurries: it came while the years ran slower.
        const HURRIES: f32 = 3.0;
        let of = |waits: bool| if waits { gone * HURRIES } else { gone };
        let weather = self.change(card, layouts, stage.season(), of(!Arc::ptr_eq(stage.season(), &self.to)), at_once);
        let gone = of(stage.fields().0 != self.fields.0);
        let whole = |over_s: f32| at_once || over_s <= 0.0;
        self.worn = if whole(self.fields.1) { 1.0 } else { (self.worn + gone / self.fields.1).min(1.0) };
        let fields = stage.fields().0 != self.fields.0 && (self.worn >= 1.0);
        if fields {
            self.fields = stage.fields();
            self.worn = if whole(self.fields.1) { 1.0 } else { 0.0 };
        }
        [weather, fields]
    }

    fn change(&mut self, card: &Card, layouts: &Layouts, season: &Arc<Season>, gone: f32, at_once: bool) -> bool {
        self.share = if self.to.over_s <= 0.0 || at_once { 1.0 } else { (self.share + gone / self.to.over_s).min(1.0) };
        if Arc::ptr_eq(season, &self.to) || (self.share < 1.0 && !at_once) { return false; }
        let (a, b) = (&season.airs, &self.to.airs);
        if (a.wide, a.high, a.from, a.step_m) != (b.wide, b.high, b.from, b.step_m) || !Arc::ptr_eq(&season.grain, &self.to.grain) {
            // Another region: nothing goes over into anything.
            *self = Dress { version: self.version + 1, fields: self.fields, worn: self.worn, ..Dress::sized(card, layouts, a, season.clone()) };
        } else {
            self.from = std::mem::replace(&mut self.to, season.clone());
            self.share = if at_once || season.over_s <= 0.0 { 1.0 } else { 0.0 };
        }
        self.new_is_first = !self.new_is_first;
        self.put(card, &season.airs);
        self.done = None;
        true
    }

    fn put(&self, card: &Card, airs: &Airs) {
        let first = if self.new_is_first { 0 } else { LAYERS };
        for layer in 0..LAYERS {
            let at = layer as usize * 4;
            let dots: Vec<u16> = airs.spots.iter().flat_map(|s| [s[at], s[at + 1], s[at + 2], s[at + 3]]).map(half).collect();
            card.queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture: &self.both, mip_level: 0, origin: wgpu::Origin3d { x: 0, y: 0, z: first + layer }, aspect: wgpu::TextureAspect::All },
                bytemuck::cast_slice(&dots),
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(airs.wide as u32 * 8), rows_per_image: Some(airs.high as u32) },
                wgpu::Extent3d { width: airs.wide as u32, height: airs.high as u32, depth_or_array_layers: 1 },
            );
        }
    }

    /// Mixes the two into the one that is looked up. Before anything else is drawn.
    pub fn mix(&mut self, card: &Card, words: &mut wgpu::CommandEncoder, pipes: &Pipes) {
        let now = (self.to.number, self.share);
        if self.done == Some(now) { return; }
        self.done = Some(now);
        // What is in the last layers counts for so much.
        let last = if self.new_is_first { 1.0 - self.share } else { self.share };
        card.queue.write_buffer(&self.how, 0, bytemuck::cast_slice(&[last, 0.0, 0.0, 0.0]));
        let targets: Vec<_> = self
            .onto
            .iter()
            .map(|view| Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store } }))
            .collect();
        let mut run = words.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("weather"), color_attachments: &targets, ..Default::default() });
        run.set_pipeline(&pipes.mix);
        run.set_bind_group(0, &self.mixing, &[]);
        run.draw(0..3, 0..1);
    }

    /// For the card: where the map lies, measured from the eye, and by how much one goes across it in a metre; and how far the change has
    /// come, which month it is, and by how much the land is nearer to snow with each metre up.
    pub fn rows(&self, view: &View) -> [[f32; 4]; 2] {
        let a = &self.to.airs;
        let corner = view.from_eye(a.from[0], 0.0, a.from[1]);
        let off = (self.to.month - self.from.month + 6.0).rem_euclid(12.0) - 6.0;
        let month = (self.from.month + off * self.share).rem_euclid(12.0);
        [[corner.x, corner.z, (1.0 / (a.step_m * a.wide as f64)) as f32, (1.0 / (a.step_m * a.high as f64)) as f32], [self.worn, month, SNOW_A_METRE, if self.to.south { -1.0 } else { 1.0 }]]
    }

    pub fn is_changing(&self) -> bool { self.share < 1.0 || self.worn < 1.0 }
    /// In steps that are seen in the shadow of a wood. The wide sheets are not drawn anew for each leaf.
    pub fn steps(&self) -> u64 { self.to.number << 32 | self.fields.0 << 8 | ((self.share * 8.0) as u64) << 4 | (self.worn * 8.0) as u64 }
    /// A number of the map at a spot, metres east and north, as it is in this picture.
    pub fn at(&self, p: [f64; 2], what: usize) -> f32 {
        let (a, b) = (self.from.airs.at(p)[what], self.to.airs.at(p)[what]);
        a + (b - a) * self.share
    }
}

/// A number in half the bits, as the card keeps them.
fn half(v: f32) -> u16 {
    let bits = v.to_bits();
    let (sign, up, rest) = ((bits >> 16) as u16 & 0x8000, (bits >> 23 & 0xFF) as i32 - 112, bits & 0x7F_FFFF);
    if up >= 31 { return sign | 0x7BFF; }
    if up <= 0 {
        // Smaller than can be written in full.
        if up < -10 { return sign; }
        let whole = rest | 0x80_0000;
        return sign | (whole + (1 << (13 - up)) >> (14 - up)) as u16;
    }
    sign | (((up as u32) << 10 | rest >> 13) + (rest >> 12 & 1)) as u16
}

#[cfg(test)]
mod tests {
    use super::half;

    fn whole(h: u16) -> f32 {
        let (sign, up, rest) = (if h & 0x8000 != 0 { -1.0 } else { 1.0 }, (h >> 10 & 31) as i32, (h & 1023) as f32);
        sign * if up == 0 { rest * 2f32.powi(-24) } else { (1.0 + rest / 1024.0) * 2f32.powi(up - 15) }
    }
    #[test]
    fn numbers_come_out_nearly_as_they_went_in() {
        for v in [0.0, 1.0, -1.0, 0.1, -0.333, 2.0, 15.5, 1234.5, 5000.0, 1e-5, -0.75, 0.9999] { assert!((whole(half(v)) - v).abs() <= v.abs() * 0.0006 + 1e-7, "{v}"); }
    }
}
