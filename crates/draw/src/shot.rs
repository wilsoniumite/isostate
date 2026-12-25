//! A picture from the card, as the bytes of a png file.

use crate::card::Card;

pub(crate) fn png(card: &Card, picture: &wgpu::Texture, size: [u32; 2]) -> Vec<u8> { written(&read(card, picture, size), size) }

/// Red, green and blue of every dot, row by row, as the bytes of a png file. For pictures that
/// are no view of the game, such as the sheets on which sounds are looked at.
pub fn written(dots: &[u8], size: [u32; 2]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut pen = png::Encoder::new(&mut out, size[0], size[1]);
    pen.set_color(png::ColorType::Rgb);
    pen.set_depth(png::BitDepth::Eight);
    pen.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    let written = pen.write_header().and_then(|mut w| { w.write_image_data(dots)?; w.finish() });
    if let Err(e) = written { eprintln!("the picture could not be written: {e}"); }
    out
}

/// Red, green and blue of every dot, row by row.
pub(crate) fn read(card: &Card, picture: &wgpu::Texture, [wide, high]: [u32; 2]) -> Vec<u8> {
    // The card hands over rows of a length it finds easy; what is too much is left out.
    let row = (wide * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = card.room("dots of a picture", row as u64 * high as u64, wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ);
    let mut words = card.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("taking a picture") });
    words.copy_texture_to_buffer(
        picture.as_image_copy(),
        wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(high) } },
        wgpu::Extent3d { width: wide, height: high, depth_or_array_layers: 1 },
    );
    card.queue.submit([words.finish()]);
    let (say, hear) = std::sync::mpsc::channel();
    buffer.map_async(wgpu::MapMode::Read, .., move |done| { let _ = say.send(done.is_ok()); });
    if card.device.poll(wgpu::PollType::wait_indefinitely()).is_err() || !hear.recv().unwrap_or(false) {
        eprintln!("the card did not hand over the picture");
        return vec![0; (wide * high * 3) as usize];
    }
    let mut out = Vec::with_capacity((wide * high * 3) as usize);
    if let Ok(bytes) = buffer.get_mapped_range(..) {
        for line in bytes.chunks_exact(row as usize) {
            for dot in line[..wide as usize * 4].chunks_exact(4) { out.extend_from_slice(&dot[..3]); }
        }
    }
    out.resize((wide * high * 3) as usize, 0);
    out
}

/// What there is on a picture, for whoever cannot look at it: how large it is, how many colours
/// it has, and which share of it is of the commonest one. A picture on which nothing came out
/// has one or two.
#[derive(Clone, Copy, Debug)]
pub struct OnPicture { pub size: [u32; 2], pub colours: usize, pub commonest: f32 }

/// Reads a picture as [`crate::Painter::picture`] gives it.
pub fn look_through(bytes: &[u8]) -> Result<OnPicture, String> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().map_err(|e| e.to_string())?;
    let mut dots = vec![0; reader.output_buffer_size().ok_or("it is too large")?];
    let info = reader.next_frame(&mut dots).map_err(|e| e.to_string())?;
    let each = info.color_type.samples().max(1);
    let mut colours: std::collections::BTreeMap<[u8; 3], usize> = std::collections::BTreeMap::new();
    for dot in dots[..info.buffer_size()].chunks_exact(each) {
        let at = |n: usize| dot.get(n).copied().unwrap_or(0);
        *colours.entry([at(0), at(1), at(2)]).or_default() += 1;
    }
    let all: usize = colours.values().sum();
    let most = colours.values().copied().max().unwrap_or(0);
    Ok(OnPicture { size: [info.width, info.height], colours: colours.len(), commonest: most as f32 / all.max(1) as f32 })
}

/// A picture that was kept as a png file, made small enough for a place on a page: every dot is
/// the mean of those it stands for. None if it is no picture.
pub fn small(bytes: &[u8], id: u32, most: [u32; 2]) -> Option<crate::Picture> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    let mut dots = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut dots).ok()?;
    let each = info.color_type.samples();
    let [wide, high] = [info.width, info.height];
    if wide == 0 || high == 0 || wide > 1 << 14 || high > 1 << 14 { return None; }
    let by = (most[0] as f64 / wide as f64).max(most[1] as f64 / high as f64).min(1.0);
    let size = [((wide as f64 * by).round() as u32).max(1), ((high as f64 * by).round() as u32).max(1)];
    let at = |x: u32, y: u32, c: usize| -> f32 {
        let n = (y as usize * wide as usize + x as usize) * each + if each >= 3 { c } else { 0 };
        dots.get(n).copied().unwrap_or(0) as f32
    };
    let mut out = Vec::with_capacity((size[0] * size[1] * 3) as usize);
    for y in 0..size[1] {
        let (y0, y1) = ((y as u64 * high as u64 / size[1] as u64) as u32, (((y as u64 + 1) * high as u64).div_ceil(size[1] as u64) as u32).min(high));
        for x in 0..size[0] {
            let (x0, x1) = ((x as u64 * wide as u64 / size[0] as u64) as u32, (((x as u64 + 1) * wide as u64).div_ceil(size[0] as u64) as u32).min(wide));
            let n = ((x1 - x0) * (y1 - y0)).max(1) as f32;
            for c in 0..3 {
                let sum: f32 = (y0..y1).flat_map(|v| (x0..x1).map(move |u| (u, v))).map(|(u, v)| at(u, v, c)).sum();
                out.push((sum / n).round() as u8);
            }
        }
    }
    Some(crate::Picture { id, wide: size[0], high: size[1], dots: std::sync::Arc::new(out) })
}
