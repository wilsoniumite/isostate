//! Letters and small pictures on the card, all on one sheet that grows downward.

use crate::card::Card;
use crate::hand::Inked;
use crate::sheet::Picture;
use std::collections::BTreeMap;

const WIDE: u32 = 2048;
const FIRST: u32 = 512;
const TALLEST: u32 = 4096;

/// Pictures in colours are kept under numbers that no letter can have.
pub(crate) const PICTURE: u64 = 1 << 49;

struct Kept { wide: u32, high: u32, dots: Vec<u8>, place: Option<[u32; 2]> }

/// Where a letter lies on the sheet, in dots.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Found { pub at: [f32; 2], pub size: [f32; 2] }

pub(crate) struct Letters {
    texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    kept: BTreeMap<u64, Kept>,
    /// Of letters in our own hand: how far left of its place and above its line each begins.
    corners: BTreeMap<u64, [i32; 2]>,
    /// Where the next one goes, and how high the row is that it goes into.
    next: [u32; 2],
    row: u32,
    full: bool,
    /// Goes up when the sheet has been replaced by a larger one.
    pub version: u64,
}

fn sheet(card: &Card, high: u32) -> (wgpu::Texture, wgpu::TextureView) {
    let usage = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC;
    let texture = card.texture("letters", [WIDE, high], 1, 1, wgpu::TextureFormat::R8Unorm, usage);
    let view = texture.create_view(&Default::default());
    (texture, view)
}

impl Letters {
    pub fn new(card: &Card) -> Letters {
        let (texture, view) = sheet(card, FIRST);
        Letters { texture, view, kept: BTreeMap::new(), corners: BTreeMap::new(), next: [1, 1], row: 0, full: false, version: 0 }
    }

    /// The same letters on another card, when the first one went away.
    pub fn moved(self, card: &Card) -> Letters {
        let mut new = Letters::new(card);
        new.kept = self.kept;
        new.corners = self.corners;
        for k in new.kept.values_mut() { k.place = None; }
        new.version = self.version + 1;
        new
    }

    pub fn keep(&mut self, id: u64, wide: u32, high: u32, dots: Vec<u8>) {
        if dots.len() < (wide * high) as usize { return; }
        self.kept.insert(id, Kept { wide, high, dots, place: None });
    }
    /// The sheet has one number to a dot. So a picture in colours lies on it as four squares side by
    /// side: how red, how green, how blue, how solid.
    pub fn keep_picture(&mut self, p: &Picture) {
        let (wide, high) = (p.wide as usize, p.high as usize);
        if p.dots.len() < wide * high * 4 { return; }
        let dots = (0..high).flat_map(|y| (0..4).flat_map(move |k| (0..wide).map(move |x| (y * wide + x) * 4 + k))).map(|i| p.dots[i]).collect();
        self.keep(PICTURE | p.id as u64, p.wide * 4, p.high, dots);
    }
    pub fn corner(&self, id: u64) -> Option<[i32; 2]> { self.corners.get(&id).copied() }
    pub fn keep_own(&mut self, id: u64, inked: Inked) -> [i32; 2] {
        let corner = [inked.left, inked.up];
        self.corners.insert(id, corner);
        self.keep(id, inked.wide, inked.high, inked.dots);
        corner
    }

    /// Once the sheet was full, everything that is still wanted is put on it afresh.
    pub fn begin(&mut self) {
        if !self.full { return; }
        self.full = false;
        self.next = [1, 1];
        self.row = 0;
        for k in self.kept.values_mut() { k.place = None; }
    }

    pub fn find(&mut self, card: &Card, id: u64) -> Option<Found> {
        let k = self.kept.get(&id)?;
        let (wide, high) = (k.wide, k.high);
        if wide == 0 || high == 0 { return None; }
        let place = match k.place { Some(p) => p, None => self.put_down(card, id, wide, high)? };
        Some(Found { at: place.map(|v| v as f32), size: [wide as f32, high as f32] })
    }

    fn put_down(&mut self, card: &Card, id: u64, wide: u32, high: u32) -> Option<[u32; 2]> {
        if wide + 2 > WIDE || high + 2 > TALLEST { return None; }
        if self.next[0] + wide + 1 > WIDE {
            self.next = [1, self.next[1] + self.row + 1];
            self.row = 0;
        }
        let need = self.next[1] + high + 1;
        if need > self.texture.height() {
            if need > TALLEST { self.full = true; return None; }
            self.grow(card, need.next_power_of_two());
        }
        let place = self.next;
        self.next[0] += wide + 1;
        self.row = self.row.max(high);
        let k = self.kept.get_mut(&id)?;
        k.place = Some(place);
        card.queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &self.texture, mip_level: 0, origin: wgpu::Origin3d { x: place[0], y: place[1], z: 0 }, aspect: wgpu::TextureAspect::All },
            &k.dots[..(wide * high) as usize],
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(wide), rows_per_image: Some(high) },
            wgpu::Extent3d { width: wide, height: high, depth_or_array_layers: 1 },
        );
        Some(place)
    }

    /// What lies on the sheet keeps its place.
    fn grow(&mut self, card: &Card, high: u32) {
        let (texture, view) = sheet(card, high);
        let mut words = card.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("more room for letters") });
        words.copy_texture_to_texture(
            self.texture.as_image_copy(),
            texture.as_image_copy(),
            wgpu::Extent3d { width: WIDE, height: self.texture.height(), depth_or_array_layers: 1 },
        );
        card.queue.submit([words.finish()]);
        self.texture = texture;
        self.view = view;
        self.version += 1;
    }
}
