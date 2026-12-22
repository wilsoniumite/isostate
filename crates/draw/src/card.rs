//! Opening the graphics card, with a window or without, and handing it things.

use crate::NoCard;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use wgpu::util::DeviceExt;
use winit::window::Window;

/// Depth of the picture and of shadows: enough figures for 300 km.
pub(crate) const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// The picture before it is finished: more light than a screen can show may be in it.
pub(crate) const LIGHT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

pub(crate) struct Card {
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub window: Option<Arc<Window>>,
    surface: Option<wgpu::Surface<'static>>,
    config: Option<wgpu::SurfaceConfiguration>,
    lost: Arc<AtomicBool>,
}

impl Card {
    pub fn open(window: Option<Arc<Window>>) -> Result<Card, NoCard> {
        // Only the three interfaces that computers of the last ten years have. The older one,
        // OpenGL, lacks what the pieces are drawn with.
        let mut wish = wgpu::InstanceDescriptor::new_without_display_handle();
        wish.backends = wgpu::Backends::PRIMARY;
        let instance = wgpu::Instance::new(wish);
        let surface = match &window {
            Some(w) => Some(instance.create_surface(w.clone()).map_err(|e| NoCard(e.to_string()))?),
            None => None,
        };
        let ask = |fallback: bool| {
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                force_fallback_adapter: fallback,
                compatible_surface: surface.as_ref(),
                apply_limit_buckets: false,
            }))
        };
        // A computer without a card may still have a slow stand-in, good enough for pictures.
        let adapter = ask(false).or_else(|_| ask(true)).map_err(|e| NoCard(e.to_string()))?;

        let has = adapter.limits();
        let mut limits = wgpu::Limits::defaults().or_worse_values_from(&has).using_alignment(has.clone());
        limits.max_texture_dimension_2d = has.max_texture_dimension_2d.min(16_384);
        limits.max_buffer_size = has.max_buffer_size.min(1 << 30);
        limits.max_storage_buffer_binding_size = has.max_storage_buffer_binding_size.min(1 << 30);
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("isolated state"),
            required_features: wgpu::Features::empty(),
            required_limits: limits,
            default_queue: Default::default(),
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            trace: wgpu::Trace::Off,
        }))
        .map_err(|e| NoCard(e.to_string()))?;

        // A wrong picture is better than none: say what is amiss and go on.
        device.on_uncaptured_error(Arc::new(|e: wgpu::Error| eprintln!("the graphics card objects: {e}")));
        let lost = Arc::new(AtomicBool::new(false));
        let flag = lost.clone();
        device.set_device_lost_callback(move |why, words| {
            if why != wgpu::DeviceLostReason::Destroyed {
                eprintln!("the graphics card went away: {words}");
                flag.store(true, Ordering::Relaxed);
            }
        });

        let mut card = Card { instance, adapter, device, queue, window, surface, config: None, lost };
        if let Some(size) = card.window.as_ref().map(|w| w.inner_size()) {
            card.configure(size.width, size.height);
        }
        Ok(card)
    }

    /// A laptop that slept, or a new driver, takes the card away with all that lay on it.
    pub fn is_lost(&self) -> bool { self.lost.load(Ordering::Relaxed) }

    /// A window can be drawn on by one card at a time.
    pub fn let_go(&mut self) { self.surface = None; self.config = None; }

    /// The colours a finished picture is written in. Without a window: those of a png.
    pub fn format(&self) -> wgpu::TextureFormat {
        self.config.as_ref().map_or(PICTURE, |c| c.format)
    }

    /// The size of the window in dots; nought while it is folded away.
    pub fn size(&self) -> [u32; 2] { self.config.as_ref().map_or([0, 0], |c| [c.width, c.height]) }

    pub fn largest(&self) -> u32 { self.device.limits().max_texture_dimension_2d }

    pub fn configure(&mut self, wide: u32, high: u32) {
        let Some(surface) = &self.surface else { return };
        if wide == 0 || high == 0 { self.config = None; return; }
        let largest = self.device.limits().max_texture_dimension_2d;
        let (wide, high) = (wide.min(largest), high.min(largest));
        let Some(mut config) = surface.get_default_config(&self.adapter, wide, high) else { return };
        let can = surface.get_capabilities(&self.adapter);
        // Letters and half-solid panels are mixed the way people who draw screens expect, in
        // the numbers of the screen itself, so the card must not change them on the way.
        if let Some(plain) = can.formats.iter().find(|f| matches!(f, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm)) {
            config.format = *plain;
        }
        // In step with the screen: no torn pictures, and no more of them than are seen.
        config.present_mode = wgpu::PresentMode::AutoVsync;
        config.desired_maximum_frame_latency = 2;
        surface.configure(&self.device, &config);
        self.config = Some(config);
    }

    /// The next sheet of the window to draw on. None if nobody could see it.
    pub fn sheet(&mut self) -> Option<wgpu::SurfaceTexture> {
        self.config.as_ref()?;
        for _ in 0..2 {
            match self.surface.as_ref()?.get_current_texture() {
                wgpu::CurrentSurfaceTexture::Success(t) => return Some(t),
                // Still good to draw on. The next `resize` puts it right.
                wgpu::CurrentSurfaceTexture::Suboptimal(t) => return Some(t),
                wgpu::CurrentSurfaceTexture::Outdated => self.again(),
                wgpu::CurrentSurfaceTexture::Lost => {
                    let window = self.window.clone()?;
                    match self.instance.create_surface(window) {
                        Ok(new) => self.surface = Some(new),
                        Err(e) => { eprintln!("the window cannot be drawn on: {e}"); return None; }
                    }
                    self.again();
                }
                wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded | wgpu::CurrentSurfaceTexture::Validation => return None,
            }
        }
        None
    }

    fn again(&mut self) {
        let size = self.window.as_ref().map(|w| w.inner_size());
        if let Some(size) = size { self.configure(size.width, size.height); }
    }

    pub fn buffer(&self, name: &str, bytes: &[u8], usage: wgpu::BufferUsages) -> wgpu::Buffer {
        // The card has no buffers without anything in them.
        let nothing = [0u8; 16];
        let contents = if bytes.is_empty() { &nothing[..] } else { bytes };
        self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(name), contents, usage })
    }

    pub fn room(&self, name: &str, bytes: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
        self.device.create_buffer(&wgpu::BufferDescriptor { label: Some(name), size: bytes.max(16).next_multiple_of(4), usage, mapped_at_creation: false })
    }

    pub fn texture(&self, name: &str, size: [u32; 2], layers: u32, many: u32, format: wgpu::TextureFormat, usage: wgpu::TextureUsages) -> wgpu::Texture {
        self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(name),
            size: wgpu::Extent3d { width: size[0].max(1), height: size[1].max(1), depth_or_array_layers: layers },
            mip_level_count: 1,
            sample_count: many,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }
}

/// What a picture by command is written in.
pub(crate) const PICTURE: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// All layers of a texture as one list, or one of them alone.
pub(crate) fn all_layers(texture: &wgpu::Texture) -> wgpu::TextureView {
    texture.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() })
}
pub(crate) fn one_layer(texture: &wgpu::Texture, layer: u32) -> wgpu::TextureView {
    texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2),
        base_array_layer: layer,
        array_layer_count: Some(1),
        ..Default::default()
    })
}

/// A buffer that is written anew for each picture and grows when it has to.
pub(crate) struct Growing {
    pub buffer: wgpu::Buffer,
    name: &'static str,
    usage: wgpu::BufferUsages,
    /// Goes up when the buffer has been replaced, so that whoever points at it looks again.
    pub version: u64,
}

impl Growing {
    pub fn new(card: &Card, name: &'static str, bytes: u64, usage: wgpu::BufferUsages) -> Growing {
        let usage = usage | wgpu::BufferUsages::COPY_DST;
        Growing { buffer: card.room(name, bytes, usage), name, usage, version: 0 }
    }
    pub fn write(&mut self, card: &Card, bytes: &[u8]) {
        let need = bytes.len() as u64;
        if need > self.buffer.size() {
            self.buffer = card.room(self.name, need + need / 2, self.usage);
            self.version += 1;
        } else if self.buffer.size() > 1 << 20 && need < self.buffer.size() / 8 {
            // A crowded view left it large. Give most of it back.
            self.buffer = card.room(self.name, need * 2, self.usage);
            self.version += 1;
        }
        if !bytes.is_empty() { card.queue.write_buffer(&self.buffer, 0, bytes); }
    }
}
