//! Offscreen rendering + readback: render one frame into an RGBA8 texture and
//! return the pixels as a tightly packed RGBA8 buffer (used by the GIF
//! recorder).

use super::pipeline::{Renderer, Vertex};

/// Render one frame into an offscreen RGBA8 texture and read the pixels back.
/// Used by the GIF recorder.
pub(crate) fn render_to_rgba(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer,
    size: (u32, u32),
    clear: wgpu::Color,
    fills: &[Vertex],
    strokes: &[Vertex],
) -> Result<Vec<u8>, String> {
    let (width, height) = size;
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("trcc-offscreen-target"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("trcc-offscreen-encoder"),
    });
    renderer.render(device, queue, &mut encoder, &view, size, clear, fills, strokes);

    // texture-to-buffer copies require rows padded to 256-byte alignment
    let bytes_per_row =
        (width * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("trcc-readback"),
        size: (bytes_per_row * height) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
    );
    queue.submit([encoder.finish()]);

    // map the readback buffer: async callback + channel, then block the device
    // until the callback fired
    let slice = buffer.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |res| {
        let _ = tx.send(res);
    });
    let _ = device.poll(wgpu::PollType::Wait);
    rx.recv()
        .map_err(|e| format!("map channel closed: {e}"))?
        .map_err(|e| format!("buffer map failed: {e}"))?;

    // copy row by row, dropping the 256-byte row padding
    let mapped = slice.get_mapped_range();
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    for row in 0..height as usize {
        let src = &mapped[row * bytes_per_row as usize..row * bytes_per_row as usize + width as usize * 4];
        pixels[row * width as usize * 4..(row + 1) * width as usize * 4].copy_from_slice(src);
    }
    drop(mapped);
    buffer.unmap();

    Ok(pixels)
}
