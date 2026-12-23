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
fn read(card: &Card, picture: &wgpu::Texture, [wide, high]: [u32; 2]) -> Vec<u8> {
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
