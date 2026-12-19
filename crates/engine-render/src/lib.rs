mod camera;
mod debug_draw;
mod post;
mod targets;

pub use camera::OrbitCamera;
pub use debug_draw::{DebugDraw, Line};
pub use post::{plan_chain, ChainStep, FullscreenPass, ParamEffect, PostEffect};
pub use targets::{RenderTargets, DEPTH_FORMAT, HDR_FORMAT};

use std::borrow::Cow;

use engine_math::{Mat4, Vec3};
use wgpu::CurrentSurfaceTexture;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct GpuVertex {
    pos: [f32; 4], // clip space
    color: [f32; 3],
}

const VERTEX_ATTRS: [wgpu::VertexAttribute; 2] =
    wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x3];

fn project(vp: &Mat4, p: Vec3, color: [f32; 3]) -> GpuVertex {
    GpuVertex { pos: vp.mul_point(p), color }
}

fn create_vertex_buffer(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("debug lines"),
        size: (capacity * size_of::<GpuVertex>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frame {
    Presented,
    Skipped,
    Reconfigured,
    SurfaceLost,
}

#[derive(Clone, Copy, Debug)]
pub struct RenderSettings {
    /// Linear multiplier applied before tonemapping.
    pub exposure: f32,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self { exposure: 1.0 }
    }
}

pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,

    pending_size: Option<(u32, u32)>,
    targets: RenderTargets,
    effects: Vec<Box<dyn PostEffect>>,
    tonemap: FullscreenPass,
    pub settings: RenderSettings,

    line_pipeline: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    capacity: usize,
    scratch: Vec<GpuVertex>,
}

impl Renderer {
    pub async fn new(
        instance: &wgpu::Instance,
        surface: wgpu::Surface<'static>,
        width: u32,
        height: u32,
    ) -> Self {
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                // Picks the discrete GPU on machines that have two.
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .expect("no suitable GPU adapter");

        log::info!("GPU: {:?}", adapter.get_info());

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("engine device"),
                required_features: wgpu::Features::empty(),
                required_limits: adapter.limits(),
                default_queue: wgpu::QueueDescriptor { label: None },
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                memory_hints: wgpu::MemoryHints::Performance,
                trace: wgpu::Trace::Off,
            })
            .await
            .expect("failed to create device");

        let mut config = surface
            .get_default_config(&adapter, width.max(1), height.max(1))
            .expect("surface not supported by adapter");
        // The tonemap writes linear values and relies on an sRGB surface for the gamma curve.
        if let Some(f) = surface.get_capabilities(&adapter).formats.iter().copied().find(|f| f.has_srgb_suffix()) {
            config.format = f;
        }
        if !config.format.has_srgb_suffix() {
            log::warn!("surface format {:?} is not sRGB: output will look too dark", config.format);
        }
        surface.configure(&device, &config);

        let targets = RenderTargets::new(&device, config.width, config.height);

        // Post chain: effects run in order, HDR to HDR.
        let effects: Vec<Box<dyn PostEffect>> = vec![Box::new(ParamEffect::new(
            &device,
            "vignette",
            include_str!("vignette.wgsl"),
            [0.35, 0.0, 0.0, 0.0],
        ))];
        let tonemap = FullscreenPass::new(&device, "tonemap", include_str!("tonemap.wgsl"), config.format);

        // Debug lines: drawn into the HDR target with depth testing.
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("debug lines"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(include_str!("lines.wgsl"))),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("debug lines"),
            bind_group_layouts: &[],
            immediate_size: 0,
        });
        let line_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("debug lines"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<GpuVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &VERTEX_ATTRS,
                })],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(HDR_FORMAT.into())],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::LineList,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let capacity = 4096;
        let vertex_buffer = create_vertex_buffer(&device, capacity);

        Self {
            device,
            queue,
            surface,
            config,
            pending_size: None,
            targets,
            effects,
            tonemap,
            settings: RenderSettings::default(),
            line_pipeline,
            vertex_buffer,
            capacity,
            scratch: Vec::new(),
        }
    }

    /// Only records the size; swapchain and targets are rebuilt once, just before drawing.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.pending_size = Some((width.max(1), height.max(1)));
    }

    pub fn aspect(&self) -> f32 {
        let (w, h) = self.pending_size.unwrap_or((self.config.width, self.config.height));
        w as f32 / h as f32
    }

    pub fn replace_surface(&mut self, surface: wgpu::Surface<'static>) {
        self.surface = surface;
        self.surface.configure(&self.device, &self.config);
    }

    /// The post chain, in execution order (for the editor).
    pub fn effects_mut(&mut self) -> &mut [Box<dyn PostEffect>] {
        &mut self.effects
    }

    /// Returns false if no effect has that name.
    pub fn set_effect_enabled(&mut self, name: &str, on: bool) -> bool {
        match self.effects.iter_mut().find(|e| e.name() == name) {
            Some(e) => {
                e.set_enabled(on);
                true
            }
            None => false,
        }
    }

    /// Flips an effect and returns its new state, or `None` if it doesn't exist.
    pub fn toggle_effect(&mut self, name: &str) -> Option<bool> {
        let e = self.effects.iter_mut().find(|e| e.name() == name)?;
        let on = !e.enabled();
        e.set_enabled(on);
        Some(on)
    }

    fn ensure_capacity(&mut self, needed: usize) {
        if needed > self.capacity {
            self.capacity = needed.next_power_of_two();
            self.vertex_buffer = create_vertex_buffer(&self.device, self.capacity);
        }
    }

    pub fn render(&mut self, clear: wgpu::Color, view_proj: &Mat4, draw: &DebugDraw) -> Frame {
        if let Some((w, h)) = self.pending_size.take() {
            self.config.width = w;
            self.config.height = h;
            self.surface.configure(&self.device, &self.config);
            self.targets = RenderTargets::new(&self.device, w, h);
        }

        let frame = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(f) => f,
            CurrentSurfaceTexture::Timeout | CurrentSurfaceTexture::Occluded => {
                return Frame::Skipped;
            }
            CurrentSurfaceTexture::Suboptimal(t) => {
                drop(t);
                self.surface.configure(&self.device, &self.config);
                return Frame::Reconfigured;
            }
            CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                return Frame::Reconfigured;
            }
            CurrentSurfaceTexture::Lost => return Frame::SurfaceLost,
            CurrentSurfaceTexture::Validation => return Frame::Skipped,
        };

        // Project every line to clip space and upload.
        self.scratch.clear();
        for l in draw.lines() {
            self.scratch.push(project(view_proj, l.a, l.color));
            self.scratch.push(project(view_proj, l.b, l.color));
        }
        let n = self.scratch.len();
        self.ensure_capacity(n);
        if n > 0 {
            self.queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&self.scratch));
        }

        let swap_view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame") });

        // 1. Scene -> HDR target + depth.
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scene"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: self.targets.hdr_view(0),
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: self.targets.depth_view(),
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if n > 0 {
                pass.set_pipeline(&self.line_pipeline);
                pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
                pass.draw(0..n as u32, 0..1);
            }
        }

        // 2. Post chain (HDR -> HDR), ping-ponging between the two HDR targets.
        let enabled: Vec<bool> = self.effects.iter().map(|e| e.enabled()).collect();
        let (steps, final_src) = plan_chain(&enabled);
        for s in &steps {
            self.effects[s.effect].encode(
                &self.device,
                &self.queue,
                &mut encoder,
                self.targets.hdr_view(s.src),
                self.targets.hdr_view(s.dst),
            );
        }

        // 3. Tonemap -> swapchain.
        self.tonemap.draw(
            &self.device,
            &self.queue,
            &mut encoder,
            self.targets.hdr_view(final_src),
            &swap_view,
            [self.settings.exposure, 0.0, 0.0, 0.0],
        );

        let _ = self.queue.submit(Some(encoder.finish()));
        self.queue.present(frame);
        Frame::Presented
    }
}