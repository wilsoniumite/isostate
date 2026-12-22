//! A picture from the card, as the bytes of a png file.

use crate::card::Card;

pub(crate) fn png(card: &Card, picture: &wgpu::Texture, size: [u32; 2]) -> Vec<u8> {
    let dots = read(card, picture, size);
    let mut out = Vec::new();
    let mut pen = png::Encoder::new(&mut out, size[0], size[1]);
    pen.set_color(png::ColorType::Rgb);
    pen.set_depth(png::BitDepth::Eight);
    pen.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    let written = pen.write_header().and_then(|mut w| { w.write_image_data(&dots)?; w.finish() });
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
