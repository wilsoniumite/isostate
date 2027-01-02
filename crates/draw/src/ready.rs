//! Bringing everything to the card that one picture needs: the land as the stage has it now,
//! what the map views lay over it, the light, and the sheet of the screens.

use crate::above::{Above, Nets};
use crate::card::{DEPTH, LIGHT};
use crate::digest::Digest;
use crate::eye::View;
use crate::face::{self, Face};
use crate::inks::{Palette, light as to_light};
use crate::inside::{FallRow, Inside, PoolRow, STEP, Targets, maps_group, overlay_group, things_group, told_group};
use crate::letters::PAINTED;
use crate::lists::Orders;
use crate::marks::{Mark, Marks};
use crate::names::Names;
use crate::patches::{CELLS, SLOTS};
use crate::pipes::{CHOSEN, bound};
use crate::sun::{self, SHADES};
use crate::told::{self, LookRow};
use crate::{Frame, Shown};
use glam::Vec3;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

/// So dark it has to be before the lamps in the streets are lit.
const LAMPS_FROM: f32 = 0.25;
/// Dots from the middle of a light to its edge, at the least.
const LEAST_LIGHT: f32 = 1.7;

/// What a picture of the region needs once everything lies ready.
pub(crate) struct Region { pub view: View, pub sun: Vec3, pub orders: Orders, pub nets: Option<Nets>, /// Sheets of shadow that are as they were in the last picture.
    pub stays: [bool; SHADES], pub falls: u32, pub bow: bool, pub pools: u32, pub plumes: u32 }

impl Inside {
    pub(crate) fn take_letters(&mut self, frame: &Frame) {
        for l in &frame.sheet.new_letters { self.letters.keep(l.id as u64, l.wide, l.high, l.dots.clone()); }
        for p in &frame.sheet.new_pictures {
            let dots = p.dots.chunks_exact(3).flat_map(|d| [d[0], d[1], d[2], 255]).collect();
            self.pictures.keep(p.id as u64, p.wide, p.high, dots);
        }
        for p in &frame.sheet.new_painted { self.pictures.keep(PAINTED | p.id as u64, p.wide, p.high, p.dots.clone()); }
    }

    /// Follows what is to be shown and works out from where it is seen. The number stands for
    /// everything the picture depends on but the seconds and the sheet.
    pub(crate) fn bring(&mut self, frame: &Frame, dots: [f32; 2], wait: bool) -> (Option<View>, u64) {
        let mut d = Digest::new();
        d.numbers(&dots);
        match &frame.what {
            Shown::Nothing => { d.add(1); (None, d.done()) }
            Shown::Planet { ball, eye, next } => {
                self.globe.follow(&self.card, ball, eye, dots, frame.sheet.scale);
                if let Some((stage, eye, hills)) = next {
                    self.pieces.take_in(&self.card);
                    self.patches.follow(&self.card, &mut self.pieces, stage, &View::of(eye, stage.stands_at() as f32, hills.clamp(0.1, 20.0), dots), wait);
                }
                d.add(2);
                d.add(Arc::as_ptr(ball) as usize as u64);
                for v in [eye.at.lat, eye.at.lon, eye.far_km] { d.long(v); }
                (None, d.done())
            }
            Shown::Region { stage, eye, when, sun, hills, layers, slice, chosen, .. } => {
                self.globe.leave();
                self.pieces.take_in(&self.card);
                let hills = hills.clamp(0.1, 20.0);
                let ground = stage.stands_at() as f32;
                let turns = self.dress.follow(&self.card, &self.layouts, stage, wait);
                self.patches.follow(&self.card, &mut self.pieces, stage, &View::of(eye, ground, hills, dots), wait);
                self.patches.wear(&self.card, stage, &self.dress, turns);
                let view = View::of(eye, ground, hills, dots);

                let scale = if frame.sheet.scale > 0.0 { frame.sheet.scale } else { 1.0 };
                self.layers.follow(&self.card, layers, &view, scale);
                self.above.make_room(&self.card, &self.layouts, &self.even, &self.layers);
                self.face = match slice { Some(s) => Face::follow(self.face.take(), &self.card, s, &view), None => None };

                let (season, strong) = sun.year_here(when.season);
                let inks = Palette::of(season, strong);
                if self.painted_with.as_ref() != Some(&inks) {
                    self.card.queue.write_buffer(&self.inks, 0, inks.bytes());
                    self.painted_with = Some(inks);
                }

                d.add(3);
                for v in [eye.at[0], eye.at[1], eye.far] { d.long(v); }
                d.numbers(&[eye.turn, eye.tip, hills, ground, when.season]);
                d.numbers(&sun.from);
                d.numbers(&[sun.warm, sun.haze, sun.rain, sun.snow, sun.grey, sun.low]);
                d.numbers(&[sun.dark, sun.up, sun.latitude]);
                d.add(self.patches.version);
                d.add(self.pieces.version);
                d.add(self.dress.to.number);
                d.numbers(&[self.dress.share, self.dress.worn]);
                d.add(self.layers.digest());
                d.add(slice.map_or(0, face::digest));
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                chosen.hash(&mut hasher);
                d.add(hasher.finish());
                (Some(view), d.done())
            }
        }
    }

    /// The names on the map, and over them the sheet of the screens.
    pub(crate) fn lay_sheet(&mut self, frame: &Frame, view: Option<&View>, dots: [f32; 2], at_once: bool) -> (Vec<Mark>, bool) {
        let scale = if frame.sheet.scale > 0.0 { frame.sheet.scale } else { 1.0 };
        let mut marks = Marks::new(&self.card, &mut self.letters, &mut self.pictures, scale, dots);
        let mut coming = false;
        if let (Some(view), Shown::Region { labels, slice, chosen, .. }) = (view, &frame.what) {
            let mut fresh = Names::default();
            let names = if at_once { &mut fresh } else { &mut self.names };
            names.at_once = at_once;
            coming = names.write(&mut marks, view, scale, labels, *slice, &self.layers.figures, *chosen, frame.air as f64);
        }
        marks.sheet(frame.sheet);
        (marks.all, coming)
    }

    pub(crate) fn make_targets(&self, size: [u32; 2]) -> Targets {
        let c = &self.card;
        let many = self.pipes.many;
        let (drawn, read) = (wgpu::TextureUsages::RENDER_ATTACHMENT, wgpu::TextureUsages::TEXTURE_BINDING);
        let flat = |t: wgpu::Texture| t.create_view(&Default::default());
        let light = flat(c.texture("light", size, 1, 1, LIGHT, drawn | read));
        let chosen = flat(c.texture("chosen", size, 1, 1, CHOSEN, drawn | read));
        let finish = bound(c, "finish", &self.layouts.finish, &[
            self.finish.as_entire_binding(),
            wgpu::BindingResource::TextureView(&light),
            wgpu::BindingResource::TextureView(&chosen),
            wgpu::BindingResource::Sampler(&self.even),
        ]);
        Targets {
            size,
            many: (many > 1).then(|| flat(c.texture("light, many", size, 1, many, LIGHT, drawn))),
            depth: flat(c.texture("depth", size, 1, many, DEPTH, drawn)),
            light,
            chosen,
            finish,
        }
    }

    /// Works out what is in view and tells the card everything about this one picture.
    /// `whole`: a picture that somebody keeps, in which nothing is a moment old.
    pub(crate) fn ready_region(&mut self, frame: &Frame, view: View, whole: bool) -> Option<Region> {
        let Shown::Region { sun, slice, chosen, .. } = &frame.what else { return None };
        let (seconds, air) = (frame.seconds as f64, frame.air as f64);
        let light = sun::light(sun);
        let shades = (self.quality.shadows > 0).then(|| sun::shades(&view, sun.way(), self.patches.lowest(&view), self.shades.dots));
        let (shades, stays) = self.take_turns(shades, &view, whole);
        let orders = self.lists.gather(&self.card, &self.patches, &mut self.pieces, &view, shades.as_ref(), stays, &self.quality, seconds, sun.dark, *chosen, self.count, &self.dress);
        self.plumes.write(&self.card, bytemuck::cast_slice(&self.lists.plumes));

        // A row for each patch: where its corner lies, and how wide it is. Only of those of which a part is
        // seen the card is told which part.
        let mut slots = vec![[0f32; 4]; SLOTS as usize + 1];
        let mut last = 0;
        let mut cells: Vec<[u32; CELLS * CELLS]> = Vec::new();
        for o in &self.patches.on_card {
            let at = o.corner(&view);
            slots[o.slot as usize] = [at.x, at.y, at.z, o.patch.wide_m.max(1.0)];
            if o.is_in_part() {
                let slot = o.slot as usize;
                if cells.len() <= slot { cells.resize(slot + 1, [0; CELLS * CELLS]); }
                cells[slot] = o.cells();
            }
            last = last.max(o.slot as usize + 1);
        }
        if last > 0 { self.card.queue.write_buffer(&self.slots, 0, bytemuck::cast_slice(&slots[..last])); }
        if !cells.is_empty() { self.card.queue.write_buffer(&self.cells, 0, bytemuck::cast_slice(&cells)); }
        if let Some(f) = &self.face {
            let at = f.corner(&view);
            self.card.queue.write_buffer(&self.slots, SLOTS as u64 * 16, bytemuck::cast_slice(&[at.x, at.y, at.z, 0.0]));
        }

        let scale = if frame.sheet.scale > 0.0 { frame.sheet.scale } else { 1.0 };
        let mut row = told::scene(&view, sun, &light, [seconds, air], shades.as_ref(), self.quality.narrow_focus, self.pipes.many);
        if let Some(s) = slice { row.cut = told::cut_row(&view, s.ends); }
        row.overlay = [(self.layers.origin[0] - view.stands.x) as f32, (self.layers.origin[1] - view.stands.z) as f32, scale, 1.2 * scale];
        if let Some(at) = self.layers.parted { row.focus[2] = at * view.dots[0]; }
        [row.weather_at, row.season] = self.dress.rows(&view);
        row.side = [self.layers.halves[0].row, self.layers.halves[1].row];

        let nets = self.layers.any.then(|| Nets::of(&view, &self.patches, &self.layers));
        let mut looks = vec![LookRow::of(view.to_window, 0.0)];
        match &shades {
            Some(s) => looks.extend(s.iter().map(|s| LookRow::of(s.to_map, 0.0))),
            None => looks.extend([LookRow::of(view.to_window, 0.0); SHADES]),
        }
        if let Some(n) = &nets {
            for i in 0..2 {
                row.above_at[i] = n.land[i].row(&view);
                row.figure_at[i] = n.figures[i].row(&view);
            }
            looks.extend(Above::looks(n, &view));
        }
        let mut bytes = vec![0u8; looks.len() * STEP as usize];
        for (n, l) in looks.iter().enumerate() {
            let at = n * STEP as usize;
            bytes[at..at + size_of::<LookRow>()].copy_from_slice(bytemuck::bytes_of(l));
        }
        self.card.queue.write_buffer(&self.looks, 0, &bytes);
        self.card.queue.write_buffer(&self.scene, 0, bytemuck::bytes_of(&row));

        let falls = self.let_fall(&view, sun, air);
        let pools = if sun.dark > LAMPS_FROM { self.light_lamps(&view, &orders, ((sun.dark - LAMPS_FROM) / 0.3).min(1.0)) } else { 0 };
        self.bind_again();
        Some(Region { view, sun: sun.way(), orders, nets, stays, falls, bow: sun.bow() > 0.01, pools, plumes: self.lists.plumes.len() as u32 })
    }

    /// The two wide sheets take the most to sort and to draw, and hold what is far away. While the eye moves only
    /// one of them is drawn anew for each picture, by turns, and the other is looked at from where the eye has got
    /// to. As soon as the eye rests both are what they would be without that.
    fn take_turns(&mut self, shades: Option<[sun::Shade; SHADES]>, view: &View, whole: bool) -> (Option<[sun::Shade; SHADES]>, [bool; SHADES]) {
        let mut stays = [false; SHADES];
        let Some(mut now) = shades else { self.shades_kept = [None; SHADES]; return (None, stays) };
        let moves = !whole && self.eye_was.is_some_and(|(stands, ahead, far)| stands != view.stands || ahead != view.ahead || far != view.far);
        self.eye_was = Some((view.stands, view.ahead, view.far));
        self.shades_turn = !self.shades_turn;
        if moves { now[1] = now[1].loosened(); }
        for i in 2..SHADES {
            let kept = self.shades_kept[i].map(|(s, stands, hills)| (s.seen_from((view.stands - stands).as_vec3()), hills));
            match kept {
                Some((s, hills)) if moves && (i % 2 == 0) == self.shades_turn && hills == view.hills && s.is_like(&now[i]) => { now[i] = s; stays[i] = true; }
                _ => {
                    if moves { now[i] = now[i].loosened(); }
                    self.shades_kept[i] = Some((now[i], view.stands, view.hills));
                }
            }
        }
        self.shades_old = stays.contains(&true);
        (Some(now), stays)
    }

    /// How many drops are in the air near the eye, and where they have got to.
    pub(crate) fn let_fall(&mut self, view: &View, sun: &crate::Sun, seconds: f64) -> u32 {
        let snows = sun.snow > sun.rain;
        let much = sun.rain.max(sun.snow).clamp(0.0, 1.0);
        // From high above no drop can be seen. Then only the grey light and the haze tell.
        let near = 1.0 - ((view.far - 900.0) / 3600.0).clamp(0.0, 1.0);
        let many = (much * near * if snows { 7000.0 } else { 9000.0 }) as u32;
        if many == 0 { return 0; }
        let side = crate::eye::stepped((view.far * 0.8).clamp(60.0, 900.0), 1.0) as f64;
        let middle = view.ahead * (view.far * 0.8).min(side as f32 * 0.55);
        let pace = if snows { Vec3::new(0.05, -0.13, -0.03) } else { Vec3::new(0.16, -0.95, -0.09) };
        let eye = view.stands;
        // The box is full of drops that belong to the land; the eye moves through them.
        let slid = |own: f64, eye: f64, middle: f32, pace: f32| (0.5 + own * pace as f64 - (eye + middle as f64) / side).rem_euclid(1.0) as f32;
        let way = pace.normalize();
        let row = FallRow {
            middle: [middle.x, middle.y, middle.z, side as f32],
            slid: [
                slid(seconds, eye.x, middle.x, pace.x),
                slid(seconds, eye.y, middle.y, pace.y),
                slid(seconds, eye.z, middle.z, pace.z),
                if snows { 1.0 } else { 0.0 },
            ],
            way: [way.x, way.y, way.z, side as f32 * 0.012],
        };
        self.card.queue.write_buffer(&self.fall, 0, bytemuck::bytes_of(&row));
        many
    }

    /// `bright` is how far they have been turned up, 0 to 1.
    pub(crate) fn light_lamps(&mut self, view: &View, orders: &Orders, bright: f32) -> u32 {
        let mut rows: Vec<PoolRow> = Vec::new();
        for n in &orders.ground {
            let o = &self.patches.on_card[*n];
            let (corner, wide) = (o.corner(view), o.patch.wide_m.max(1.0));
            for p in &o.pools {
                // Over its roof, or nobody who looks down would see it.
                let shines = p.windows || o.patch.key.size > 2;
                let at = corner + Vec3::new(p.at[0], p.at[1] * view.hills + if shines { p.wide * 2.0 } else { 0.25 }, p.at[2]);
                // The further off, the darker is all between the lights, and they shine the more.
                let far = ((at.length() - 1200.0) / 1800.0).clamp(0.0, 1.0);
                let seen = if p.windows { far * 3.0 } else { 1.0 + 2.0 * far };
                let much = seen * o.much_at(p.at[0] / wide, p.at[2] / wide);
                if bright * much <= 0.0 || !view.sees(at, p.wide) { continue; }
                // A light is seen from further off than what it shines on: it never grows smaller than a dot or two, only fainter.
                let dots = p.wide * view.dots_a_metre(at.length());
                if dots < 0.08 { continue; }
                let larger = (LEAST_LIGHT / dots).max(1.0);
                rows.push(PoolRow { at: at.to_array(), wide: p.wide * larger, ink: p.ink.map(|v| to_light(v) * bright * much / larger.sqrt()), shines: if shines { 1.0 } else { 0.0 } });
            }
        }
        self.pools.write(&self.card, bytemuck::cast_slice(&rows));
        rows.len() as u32
    }

    /// Whoever points at a buffer that has been replaced has to be pointed at the new one.
    pub(crate) fn bind_again(&mut self) {
        let (c, l) = (&self.card, &self.layouts);
        if self.dress.version != self.told.1 { self.told = (told_group(c, l, &self.scene, &self.inks, &self.dress, &self.even), self.dress.version); }
        let now = [self.patches.things.version, self.plumes.version, self.layers.tracts.version, self.patches.worn.version];
        if now != self.things.1 { self.things = (things_group(c, l, &self.slots, &self.cells, &self.patches, &self.plumes, &self.layers), now); }
        let now = [self.layers.stretches.version, self.layers.rounds.version];
        if now != self.overlay.1 { self.overlay = (overlay_group(c, l, &self.layers), now); }
        if self.pools.version != self.pooling.1 { self.pooling = (bound(c, "pools", &l.pools, &[self.pools.buffer.as_entire_binding()]), self.pools.version); }
        if self.above.version != self.maps.1 {
            let beyond = c.device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("beyond"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                compare: Some(wgpu::CompareFunction::LessEqual),
                ..Default::default()
            });
            self.maps = (maps_group(c, l, &self.shades, &beyond, &self.even, &self.above), self.above.version);
        }
    }
}
