//! One picture, from what is to be shown to the dots of the window.
//!
//! First everything that has changed is brought to the card, a little at a time (`ready`).
//! Then the maps from above and the shadows are drawn, then the land itself, solid things
//! first, then what is laid over it, and at the end the sheet with the screens.

use crate::card::PICTURE;
use crate::digest::Digest;
use crate::eye::View;
use crate::inks::light as to_light;
use crate::inside::{FinishRow, Inside, Last, STEP, Stirs, Targets, sheet_group};
use crate::lists::Order;
use crate::marks::Mark;
use crate::patches::{OnCard, SLOTS};
use crate::pipes::{Finals, PUFFS};
use crate::ready::Region;
use crate::sun::{self, SHADES};
use crate::{Frame, OfAFilm, Shown};
use std::time::{Duration, Instant};

/// The camera, the shadows, then the maps from above.
const FIRST_ABOVE: u32 = 1 + SHADES as u32;
/// If only the light on the water has moved on, so many pictures a second are enough.
const CALM: Duration = Duration::from_millis(50);

impl Inside {
    // ------------------------------------------------------------ to the window

    pub fn paint(&mut self, frame: &Frame) {
        if self.card.is_lost() { self.reopen(); }
        self.take_letters(frame);
        let [wide, high] = self.card.size();
        if wide == 0 || high == 0 { return; }
        self.letters.begin();
        self.pictures.begin();
        let dots = [wide as f32, high as f32];

        let (view, digest) = self.bring(frame, dots, false);
        let (marks, coming) = self.lay_sheet(frame, view.as_ref(), dots, false);

        // Is there anything to see that was not in the last picture?
        let now = Instant::now();
        let waiting = self.is_waiting();
        if let Some(l) = &self.last
            && l.digest == digest
            && l.marks == marks
            && !waiting
            && !coming
        {
            let gone = now.duration_since(l.at);
            let (goes, blows) = (l.stirs.people && frame.seconds != l.seconds, frame.air != l.air);
            if !goes && !(blows && (l.stirs.smoke || l.stirs.water && gone >= CALM)) { return; }
        }
        // The program itself keeps to the number of pictures the player allows. This only
        // stands in the way of two that come almost at once.
        if let (Some(l), Some(most)) = (&self.last, self.quality.at_most.filter(|m| *m > 0)) {
            let least = Duration::from_secs_f32(0.5 / most as f32);
            let gone = now.duration_since(l.at);
            if gone < least { std::thread::sleep(least - gone); }
        }

        let Some(paper) = self.card.sheet() else { return };
        let size = [paper.texture.width(), paper.texture.height()];
        let onto = paper.texture.create_view(&Default::default());
        let targets = match self.targets.take() {
            Some(t) if t.size == size => t,
            _ => self.make_targets(size),
        };
        let stirs = self.compose(frame, view, &marks, &targets, &onto, self.card.format(), false);
        self.targets = Some(targets);
        if let Some(w) = &self.card.window { w.pre_present_notify(); }
        self.card.queue.present(paper);
        self.last = Some(Last { digest, marks, at: now, seconds: frame.seconds, air: frame.air, stirs: Stirs { smoke: stirs.smoke || coming, ..stirs } });

        // What is still being made on other threads has to come into a picture soon, even if
        // nothing else happens.
        if self.is_waiting() && let Some(w) = &self.card.window { w.request_redraw(); }
        self.count += 1;
        if self.count % 512 == 0 { self.pieces.tidy(self.count, 2400); }
    }

    // ------------------------------------------------------------ to a file

    pub fn picture(&mut self, frame: &Frame, wide: u32, high: u32) -> Vec<u8> {
        if self.card.is_lost() { self.reopen(); }
        self.take_letters(frame);
        self.letters.begin();
        self.pictures.begin();
        // Larger than the card can paint is painted as large as it can, in the same shape.
        let most = self.card.largest() as f32;
        let by = (most / wide.max(1) as f32).min(most / high.max(1) as f32).min(1.0);
        let size = [((wide.max(1) as f32 * by) as u32).max(1), ((high.max(1) as f32 * by) as u32).max(1)];
        let dots = size.map(|v| v as f32);

        // Here one does wait: until every patch and every shape in view is there. Only so many
        // shapes are made at once, and the first picture of a town wants hundreds.
        for _ in 0..200 {
            let (view, _) = self.bring(frame, dots, true);
            if let (Some(view), Shown::Region { chosen, sun, .. }) = (&view, &frame.what) {
                let shades = sun::shades(view, sun.way(), self.patches.lowest(view), self.shades.dots);
                self.lists.gather(&self.card, &self.patches, &mut self.pieces, view, Some(&shades), [false; SHADES], &self.quality, frame.seconds as f64, sun.dark, *chosen, self.count, &self.dress);
            }
            if !self.pieces.is_waiting() { break; }
            self.pieces.wait(&self.card);
        }
        let (view, _) = self.bring(frame, dots, true);
        let (marks, _) = self.lay_sheet(frame, view.as_ref(), dots, true);

        let paper = self.card.texture("picture", size, 1, 1, PICTURE, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
        let onto = paper.create_view(&Default::default());
        let targets = self.make_targets(size);
        self.compose(frame, view, &marks, &targets, &onto, PICTURE, true);
        self.last = None;
        crate::shot::png(&self.card, &paper, size)
    }

    /// One picture as the window would show it, on a sheet nobody sees. Thousandths of a second to
    /// hand the card what is new, to tell it what to draw, and for the card to have done it.
    pub fn one(&mut self, frame: &Frame, wide: u32, high: u32) -> [f32; 3] {
        let size = [wide.max(1), high.max(1)];
        let dots = size.map(|v| v as f32);
        let onto = self.card.texture("one", size, 1, 1, PICTURE, wgpu::TextureUsages::RENDER_ATTACHMENT).create_view(&Default::default());
        let targets = match self.targets.take() {
            Some(t) if t.size == size => t,
            _ => self.make_targets(size),
        };
        let mut at = Instant::now();
        let mut lap = || { let ms = at.elapsed().as_secs_f32() * 1000.0; at = Instant::now(); ms };
        self.letters.begin();
        self.pictures.begin();
        let (view, _) = self.bring(frame, dots, false);
        let (marks, _) = self.lay_sheet(frame, view.as_ref(), dots, false);
        let brought = lap();
        self.compose(frame, view, &marks, &targets, &onto, PICTURE, false);
        let told = lap();
        let _ = self.card.device.poll(wgpu::PollType::wait_indefinitely());
        let drawn = lap();
        self.targets = Some(targets);
        [brought, told, drawn]
    }

    /// The next picture of a film: what a window would show just now, with whatever is still on its way
    /// missing.
    pub fn film(&mut self, frame: &Frame, wide: u32, high: u32) -> OfAFilm {
        let size = [wide.max(1), high.max(1)];
        let dots = size.map(|v| v as f32);
        let onto = self.card.texture("film", size, 1, 1, PICTURE, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
        let targets = match self.targets.take() {
            Some(t) if t.size == size => t,
            _ => self.make_targets(size),
        };
        self.take_letters(frame);
        self.letters.begin();
        self.pictures.begin();
        let (view, digest) = self.bring(frame, dots, false);
        let (marks, coming) = self.lay_sheet(frame, view.as_ref(), dots, false);
        let stirs = self.compose(frame, view, &marks, &targets, &onto.create_view(&Default::default()), PICTURE, false);
        self.targets = Some(targets);
        self.last = Some(Last { digest, marks, at: Instant::now(), seconds: frame.seconds, air: frame.air, stirs: Stirs { smoke: stirs.smoke || coming, ..stirs } });
        self.count += 1;
        OfAFilm {
            dots: crate::shot::read(&self.card, &onto, size),
            stands: view.map_or([0.0; 3], |v| v.stands.to_array()),
            level: if let Shown::Region { stage, hills, .. } = &frame.what { stage.stands_at() as f32 * hills } else { 0.0 },
            to_window: view.map_or([0.0; 16], |v| v.to_window.to_cols_array()),
            patches: self.patches.told(),
        }
    }

    pub fn pace(&mut self, frame: &Frame, wide: u32, high: u32) -> (f32, [u64; 2]) {
        const TIMES: u32 = 20;
        let size = [wide.max(1), high.max(1)];
        let dots = size.map(|v| v as f32);
        let onto = self.card.texture("pace", size, 1, 1, PICTURE, wgpu::TextureUsages::RENDER_ATTACHMENT).create_view(&Default::default());
        let targets = self.make_targets(size);
        let begun = Instant::now();
        for _ in 0..TIMES {
            self.letters.begin();
            self.pictures.begin();
            let (view, _) = self.bring(frame, dots, true);
            let (marks, _) = self.lay_sheet(frame, view.as_ref(), dots, true);
            self.compose(frame, view, &marks, &targets, &onto, PICTURE, true);
            let _ = self.card.device.poll(wgpu::PollType::wait_indefinitely());
        }
        self.last = None;
        let ms = begun.elapsed().as_secs_f32() * 1000.0 / TIMES as f32;
        let (view, _) = self.bring(frame, dots, true);
        let orders = view.and_then(|v| self.ready_region(frame, v, true)).map(|r| r.orders);
        let many = |list: &[Order]| list.iter().map(|o| (o.shape.corners / 3) as u64 * (o.to - o.from) as u64).sum::<u64>();
        (ms, orders.map_or([0; 2], |o| [many(&o.pieces), o.shade_pieces.iter().map(|s| many(s)).sum()]))
    }

    // ------------------------------------------------------------ the picture itself

    /// Gives back whether anything in it moves by itself, and whether water glitters in it.
    #[allow(clippy::too_many_arguments)]
    fn compose(&mut self, frame: &Frame, view: Option<View>, marks: &[Mark], targets: &Targets, onto: &wgpu::TextureView, format: wgpu::TextureFormat, whole: bool) -> Stirs {
        if !self.finals.iter().any(|f| f.format == format) { self.finals.push(Finals::new(&self.card, &self.layouts, format)); }
        let region = view.and_then(|v| self.ready_region(frame, v, whole));
        let dots = targets.size.map(|v| v as f32);
        let encodes = format.has_srgb_suffix();
        let outlined = region.as_ref().is_some_and(|r| !r.orders.chosen.is_empty());
        let scale = if frame.sheet.scale > 0.0 { frame.sheet.scale } else { 1.0 };
        let finish = FinishRow {
            dots: [dots[0], dots[1], if encodes { 1.0 } else { 0.0 }, if self.quality.narrow_focus && region.is_some() { 1.0 } else { 0.0 }],
            // The one orange of the screens: whatever wants attention.
            outline: [to_light(0.93), to_light(0.50), to_light(0.16), if outlined { 2.6 * scale } else { 0.0 }],
            more: [0.0; 4],
        };
        self.card.queue.write_buffer(&self.finish, 0, bytemuck::bytes_of(&finish));
        self.card.queue.write_buffer(&self.sheet, 0, bytemuck::cast_slice(&[dots[0], dots[1], if encodes { 1.0f32 } else { 0.0 }, 0.0]));
        self.marks.write(&self.card, bytemuck::cast_slice(marks));
        // Each only ever goes up, so their sum tells whether either has been replaced.
        let version = self.letters.version + self.pictures.version;
        if version != self.sheet_group.1 {
            self.sheet_group = (sheet_group(&self.card, &self.layouts, &self.sheet, &self.letters, &self.pictures, &self.even), version);
        }

        let mut words = self.card.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("picture") });
        if region.is_some() { self.dress.mix(&self.card, &mut words, &self.pipes); }
        if let Some(r) = &region {
            self.draw_maps(&mut words, r);
            self.draw_shades(&mut words, r, whole);
            if outlined { self.draw_chosen(&mut words, r, targets); }
        }
        self.draw_light(&mut words, frame, region.as_ref(), targets);

        let finals = self.finals.iter().find(|f| f.format == format).unwrap_or(&self.finals[0]);
        {
            let mut run = words.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("finish"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: onto,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            run.set_pipeline(&finals.finish);
            run.set_bind_group(0, &targets.finish, &[]);
            run.draw(0..3, 0..1);
            if !marks.is_empty() {
                run.set_pipeline(&finals.sheet);
                run.set_bind_group(0, &self.sheet_group.0, &[]);
                run.set_vertex_buffer(0, self.marks.buffer.slice(..));
                run.draw(0..6, 0..marks.len() as u32);
            }
        }
        self.card.queue.submit([words.finish()]);
        match &region {
            Some(r) => Stirs { people: r.orders.moves || self.layers.moves, smoke: r.plumes > 0 || r.falls > 0, water: r.orders.water || r.view.far < 60_000.0 },
            None => Stirs::default(),
        }
    }

    fn look(&self, run: &mut wgpu::RenderPass, n: u32) { run.set_bind_group(3, &self.look, &[n * STEP as u32]); }

    fn draw_maps(&self, words: &mut wgpu::CommandEncoder, r: &Region) {
        let Some(nets) = &r.nets else { return };
        self.above.draw(
            &self.card,
            words,
            &self.pipes,
            &self.layers,
            nets,
            &self.patches,
            &self.told.0,
            &self.things.0,
            &self.overlay.0,
            &|run, n| self.look(run, FIRST_ABOVE + n),
        );
    }

    /// The land as the sun sees it, four times. The two wide maps hold nothing that moves, so
    /// as long as neither the eye nor the land has changed they are left as they are.
    fn draw_shades(&mut self, words: &mut wgpu::CommandEncoder, r: &Region, whole: bool) {
        if self.quality.shadows == 0 { return; }
        for i in 0..SHADES {
            if r.stays[i] { continue; }
            let mut d = Digest::new();
            for v in r.view.stands.to_array() { d.long(v); }
            d.numbers(&r.view.ahead.to_array());
            d.numbers(&[r.view.far, r.view.hills, r.view.dots[0], r.view.dots[1]]);
            d.add(self.patches.version);
            d.add(self.pieces.version);
            d.add(self.dress.steps());
            d.numbers(&r.sun.to_array());
            for o in r.orders.shade_pieces[i].iter().chain(&r.orders.shade_passing[i]) { d.add((o.from as u64) << 32 | o.to as u64); }
            for n in &r.orders.shade_whole[i] { d.add(*n as u64); }
            for n in &r.orders.shade_ground[i] {
                let o = &self.patches.on_card[*n];
                if o.is_in_part() { for c in o.cells() { d.add(c as u64); } }
            }
            let done = d.done();
            if i >= 2 && !whole && self.shades_done[i] == done && self.last.is_some() { continue; }
            self.shades_done[i] = done;

            let mut run = words.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadows"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.shades.layers[i],
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            run.set_bind_group(0, &self.told.0, &[]);
            run.set_bind_group(2, &self.things.0, &[]);
            self.look(&mut run, 1 + i as u32);
            self.put_ground(&mut run, &r.orders.shade_ground[i], false, [&self.pipes.shade_ground, &self.pipes.shade_ground_passing]);
            self.put_ground(&mut run, &r.orders.shade_whole[i], false, [&self.pipes.shade_ground; 2]);
            run.set_pipeline(&self.pipes.shade_pieces);
            self.put_pieces(&mut run, &r.orders.shade_pieces[i]);
            if !r.orders.shade_passing[i].is_empty() {
                run.set_pipeline(&self.pipes.shade_pieces_passing);
                self.put_pieces(&mut run, &r.orders.shade_passing[i]);
            }
        }
    }

    fn draw_chosen(&self, words: &mut wgpu::CommandEncoder, r: &Region, targets: &Targets) {
        let mut run = words.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("chosen"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &targets.chosen,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        run.set_bind_group(0, &self.told.0, &[]);
        run.set_bind_group(2, &self.things.0, &[]);
        self.look(&mut run, 0);
        run.set_pipeline(&self.pipes.mark);
        self.put_pieces(&mut run, &r.orders.chosen);
    }

    fn draw_light(&self, words: &mut wgpu::CommandEncoder, frame: &Frame, region: Option<&Region>, targets: &Targets) {
        let (view, resolve) = match &targets.many { Some(m) => (m, Some(&targets.light)), None => (&targets.light, None) };
        let store = if resolve.is_some() { wgpu::StoreOp::Discard } else { wgpu::StoreOp::Store };
        // The page behind the screens when there is nothing else: a warm dark table.
        let table = wgpu::Color { r: 0.050, g: 0.042, b: 0.036, a: 0.0 };
        let mut run = words.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("light"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: resolve,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(table), store },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &targets.depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Discard }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        if let Shown::Planet { .. } = &frame.what { self.globe.draw(&mut run, &self.pipes); }
        let Some(r) = region else { return };
        let p = &self.pipes;
        run.set_bind_group(0, &self.told.0, &[]);
        run.set_bind_group(1, &self.maps.0, &[]);
        run.set_bind_group(2, &self.things.0, &[]);
        self.look(&mut run, 0);

        self.put_ground(&mut run, &r.orders.ground, false, [&p.ground, &p.ground_passing]);
        if let Some(f) = &self.face {
            run.set_vertex_buffer(0, f.points.slice(..));
            run.set_vertex_buffer(1, self.patches.slot_numbers.slice(..));
            run.set_index_buffer(f.corners.slice(..), wgpu::IndexFormat::Uint32);
            run.set_pipeline(&p.face);
            run.draw_indexed(0..f.ground, 0, SLOTS..SLOTS + 1);
            if f.all > f.ground {
                run.set_pipeline(&p.hollow);
                run.draw_indexed(f.ground..f.all, 0, SLOTS..SLOTS + 1);
            }
        }
        run.set_pipeline(&p.pieces);
        self.put_pieces(&mut run, &r.orders.pieces);
        if !r.orders.passing.is_empty() {
            run.set_pipeline(&p.pieces_passing);
            self.put_pieces(&mut run, &r.orders.passing);
        }
        self.put_ground(&mut run, &r.orders.ground, true, [&p.water, &p.water_passing]);
        // Last of the land, for nearly all of it is hidden.
        self.put_ground(&mut run, &r.orders.under, false, [&p.ground_under; 2]);
        self.put_ground(&mut run, &r.orders.under, true, [&p.water_under; 2]);
        run.set_pipeline(&p.beyond);
        run.draw(0..3, 0..1);
        // One sees through it, so it comes after all that may lie behind it.
        if r.plumes > 0 {
            run.set_pipeline(&p.smoke);
            run.set_vertex_buffer(0, self.lump.slice(..));
            run.draw(0..self.lump_corners, 0..r.plumes * PUFFS);
        }

        if r.pools > 0 {
            run.set_pipeline(&p.lamps);
            run.set_bind_group(2, &self.pooling.0, &[]);
            run.draw(0..6, 0..r.pools);
        }
        if self.layers.has_shapes() {
            run.set_bind_group(2, &self.overlay.0, &[]);
            let [wide, high] = targets.size;
            let middle = self.layers.parted.map_or(wide, |at| (at * wide as f32) as u32);
            for (half, (from, to)) in [(0, middle), (middle, wide)].into_iter().enumerate() {
                let own = &self.layers.halves[half];
                if to <= from || (own.lines.is_empty() && own.rounds.is_empty()) { continue; }
                run.set_scissor_rect(from, 0, to - from, high);
                if !own.lines.is_empty() {
                    run.set_pipeline(&p.line);
                    run.draw(0..6, own.lines.clone());
                }
                if !own.rounds.is_empty() {
                    run.set_pipeline(&p.round);
                    run.draw(0..6, own.rounds.clone());
                }
            }
            run.set_scissor_rect(0, 0, wide, high);
        }
        if r.bow {
            run.set_pipeline(&p.rainbow);
            run.draw(0..3, 0..1);
        }
        if r.falls > 0 {
            run.set_pipeline(&p.falling);
            run.set_bind_group(2, &self.falling, &[]);
            run.draw(0..6, 0..r.falls);
        }
    }

    /// The ground of patches, or their water: first of those that are there, and then of those in part.
    fn put_ground(&self, run: &mut wgpu::RenderPass, which: &[usize], water: bool, pipes: [&wgpu::RenderPipeline; 2]) {
        for (passing, pipe) in [false, true].into_iter().zip(pipes) {
            let mut all = which.iter().map(|n| &self.patches.on_card[*n]).filter(|o| o.is_in_part() == passing).peekable();
            if all.peek().is_none() { continue; }
            run.set_pipeline(pipe);
            for o in all { self.patch(run, o, water); }
        }
    }

    /// The ground of one patch, or its water.
    fn patch(&self, run: &mut wgpu::RenderPass, o: &OnCard, water: bool) {
        let corners = if water { o.ground..o.all } else { 0..o.ground };
        if corners.is_empty() { return; }
        run.set_vertex_buffer(0, o.points.slice(..));
        run.set_vertex_buffer(1, self.patches.slot_numbers.slice(..));
        run.set_index_buffer(o.corners.slice(..), wgpu::IndexFormat::Uint32);
        run.draw_indexed(corners, 0, o.slot..o.slot + 1);
    }

    fn put_pieces(&self, run: &mut wgpu::RenderPass, orders: &[Order]) {
        if orders.is_empty() { return; }
        run.set_vertex_buffer(0, self.pieces.points.buffer.slice(..));
        run.set_vertex_buffer(1, self.lists.which().slice(..));
        run.set_index_buffer(self.pieces.corners.buffer.slice(..), wgpu::IndexFormat::Uint32);
        for o in orders { run.draw_indexed(o.shape.first..o.shape.first + o.shape.corners, o.shape.base as i32, o.from..o.to); }
    }
}
