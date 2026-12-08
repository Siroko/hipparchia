//! WebGPU rendering: one WGSL shader and one triangle-list pipeline
//! ([`pipeline`]), offscreen RGBA rendering with buffer readback
//! ([`readback`]), and headless device creation. Geometry is recorded per
//! frame in pixel coordinates (y down) and converted to clip space in the
//! vertex shader via a resolution uniform. Fills and strokes are both emitted
//! as triangles — strokes as quads around each segment (see `crate::shapes`).

mod blit;
mod pipeline;
mod readback;

pub(crate) use blit::Blit;
pub(crate) use pipeline::{Renderer, Vertex};
pub(crate) use readback::{Offscreen, render_to_rgba};

/// Create a headless WebGPU device/queue (no surface). Falls back to a
/// software adapter (e.g. Lavapipe) when no GPU is available.
pub(crate) fn create_device() -> Result<(wgpu::Device, wgpu::Queue), String> {
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());

    // prefer a real GPU; on failure retry with the forced fallback adapter
    // (software rendering, e.g. Lavapipe)
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
    }))
    .or_else(|_| {
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: None,
            force_fallback_adapter: true,
        }))
    })
    .map_err(|e| format!("no wgpu adapter available: {e}"))?;

    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("hipparchia-device"),
        required_features: wgpu::Features::empty(),
        required_limits: wgpu::Limits::default(),
        memory_hints: wgpu::MemoryHints::default(),
        trace: wgpu::Trace::Off,
    }))
    .map_err(|e| format!("request_device failed: {e}"))?;

    install_error_handler(&device);
    Ok((device, queue))
}

/// Print every uncaptured wgpu error (validation, out-of-memory, internal) to
/// stderr. wgpu reports these through the `log` facade by default, which is
/// silent here because no logger is installed — without this handler GPU-side
/// errors (bad pipeline, buffer misuse, ...) would vanish without a trace.
pub(crate) fn install_error_handler(device: &wgpu::Device) {
    device.on_uncaptured_error(Box::new(|err| match err {
        wgpu::Error::Validation { description, source } => {
            eprintln!("wgpu validation error: {description}\n  caused by: {source}");
        }
        wgpu::Error::OutOfMemory { source } => {
            eprintln!("wgpu out-of-memory error: {source}");
        }
        wgpu::Error::Internal { description, source } => {
            eprintln!("wgpu internal error: {description}\n  caused by: {source}");
        }
    }));
}
