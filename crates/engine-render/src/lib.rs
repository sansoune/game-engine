mod camera;
mod debug_draw;
mod mesh;
mod post;
mod targets;

pub use camera::OrbitCamera;
pub use debug_draw::{DebugDraw, Line};
use mesh::GpuInstance;
pub use mesh::{MeshBatch, MeshData, MeshId, MeshInstance, Vertex};
pub use post::{ChainStep, FullscreenPass, ParamEffect, PostEffect, plan_chain};
pub use targets::{DEPTH_FORMAT, HDR_FORMAT, RenderTargets};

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
    let mut pos = vp.mul_point(p);
    pos[2] -= LINE_DEPTH_NUDGE * pos[3];
    GpuVertex { pos, color }
}

fn create_vertex_buffer(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("debug lines"),
        size: (capacity * size_of::<GpuVertex>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

const LINE_DEPTH_NUDGE: f32 = 2.0e-5;

const MESH_ATTRS: [wgpu::VertexAttribute; 2] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3];

const INSTANCE_ATTRS: [wgpu::VertexAttribute; 8] = wgpu::vertex_attr_array![
    2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4,
    6 => Float32x4, 7 => Float32x4, 8 => Float32x4, 9 => Float32x4
];

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Globals {
    view_proj: [[f32; 4]; 4],
    camera_pos: [f32; 4],
    sun_dir: [f32; 4],
    sun_color: [f32; 4],
    sky_color: [f32; 4],
    ground_color: [f32; 4],
}

struct GpuMesh {
    vertex: wgpu::Buffer,
    index: wgpu::Buffer,
    index_count: u32,
}

fn create_instance_buffer(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("mesh instances"),
        size: (capacity * size_of::<GpuInstance>()) as u64,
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
    pub sun_direction: Vec3,
    pub sun_color: [f32; 3],
    pub sky_color: [f32; 3],
    pub ground_color: [f32; 3],
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            exposure: 1.0,
            sun_direction: Vec3::new(0.4, 0.8, 0.3),
            sun_color: [2.6, 2.4, 2.1],
            sky_color: [0.35, 0.45, 0.65],
            ground_color: [0.15, 0.12, 0.10],
        }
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

    globals_buffer: wgpu::Buffer,
    globals_bind_group: wgpu::BindGroup,
    mesh_pipeline: wgpu::RenderPipeline,
    meshes: Vec<GpuMesh>,
    instance_buffer: wgpu::Buffer,
    instance_capacity: usize,
    instance_scratch: Vec<GpuInstance>,
    sorted: Vec<MeshInstance>,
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
        if let Some(f) = surface
            .get_capabilities(&adapter)
            .formats
            .iter()
            .copied()
            .find(|f| f.has_srgb_suffix())
        {
            config.format = f;
        }
        if !config.format.has_srgb_suffix() {
            log::warn!(
                "surface format {:?} is not sRGB: output will look too dark",
                config.format
            );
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
        let tonemap = FullscreenPass::new(
            &device,
            "tonemap",
            include_str!("tonemap.wgsl"),
            config.format,
        );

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

        let globals_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("globals"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let globals_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("globals"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals_buffer.as_entire_binding(),
            }],
        });

        let mesh_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("mesh"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(include_str!("mesh.wgsl"))),
        });
        let mesh_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("mesh"),
            bind_group_layouts: &[Some(&globals_layout)],
            immediate_size: 0,
        });
        let mesh_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("mesh"),
            layout: Some(&mesh_layout),
            vertex: wgpu::VertexState {
                module: &mesh_shader,
                entry_point: Some("vs_main"),
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: size_of::<Vertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &MESH_ATTRS,
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: size_of::<GpuInstance>() as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &INSTANCE_ATTRS,
                    }),
                ],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &mesh_shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(HDR_FORMAT.into())],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: Some(wgpu::Face::Back),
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

        let instance_capacity = 256;
        let instance_buffer = create_instance_buffer(&device, instance_capacity);

        let capacity = 4096;
        let vertex_buffer = create_vertex_buffer(&device, capacity);

        let mut renderer = Self {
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
            globals_buffer,
            globals_bind_group,
            mesh_pipeline,
            meshes: Vec::new(),
            instance_buffer,
            instance_capacity,
            instance_scratch: Vec::new(),
            sorted: Vec::new(),
        };
        let cube = renderer.add_mesh(&MeshData::cuboid(Vec3::new(0.5, 0.5, 0.5)));
        debug_assert_eq!(cube, MeshId::CUBE);
        renderer
    }

    /// Only records the size; swapchain and targets are rebuilt once, just before drawing.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.pending_size = Some((width.max(1), height.max(1)));
    }

    pub fn aspect(&self) -> f32 {
        let (w, h) = self
            .pending_size
            .unwrap_or((self.config.width, self.config.height));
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

    pub fn add_mesh(&mut self, data: &MeshData) -> MeshId {
        let vertex = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mesh vertices"),
            size: (data.vertices.len() * size_of::<Vertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.queue
            .write_buffer(&vertex, 0, bytemuck::cast_slice(&data.vertices));

        let index = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mesh indices"),
            size: (data.indices.len() * size_of::<u32>()) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.queue
            .write_buffer(&index, 0, bytemuck::cast_slice(&data.indices));

        self.meshes.push(GpuMesh {
            vertex,
            index,
            index_count: data.indices.len() as u32,
        });
        MeshId((self.meshes.len() - 1) as u32)
    }

    fn ensure_instance_capacity(&mut self, needed: usize) {
        if needed > self.instance_capacity {
            self.instance_capacity = needed.next_power_of_two();
            self.instance_buffer = create_instance_buffer(&self.device, self.instance_capacity);
        }
    }

    pub fn render(
        &mut self,
        clear: wgpu::Color,
        camera: &OrbitCamera,
        lines: &DebugDraw,
        meshes: &MeshBatch,
    ) -> Frame {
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

        let view_proj = camera.view_proj(self.aspect());

        // Project every line to clip space and upload.
        self.scratch.clear();
        for l in lines.lines() {
            self.scratch.push(project(&view_proj, l.a, l.color));
            self.scratch.push(project(&view_proj, l.b, l.color));
        }
        let n = self.scratch.len();
        self.ensure_capacity(n);
        if n > 0 {
            self.queue
                .write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&self.scratch));
        }

        let s = self.settings;
        let sun = s.sun_direction.normalize_or_zero();
        let eye = camera.eye();
        let globals = Globals {
            view_proj: view_proj.cols,
            camera_pos: [eye.x, eye.y, eye.z, 1.0],
            sun_dir: [sun.x, sun.y, sun.z, 0.0],
            sun_color: [s.sun_color[0], s.sun_color[1], s.sun_color[2], 0.0],
            sky_color: [s.sky_color[0], s.sky_color[1], s.sky_color[2], 0.0],
            ground_color: [s.ground_color[0], s.ground_color[1], s.ground_color[2], 0.0],
        };
        self.queue
            .write_buffer(&self.globals_buffer, 0, bytemuck::bytes_of(&globals));

        // Instances, grouped by mesh (stable sort keeps submission order within a mesh).
        self.sorted.clear();
        self.sorted.extend_from_slice(meshes.instances());
        self.sorted.sort_by_key(|i| i.mesh);
        self.instance_scratch.clear();
        self.instance_scratch
            .extend(self.sorted.iter().map(GpuInstance::from_instance));
        self.ensure_instance_capacity(self.instance_scratch.len());
        if !self.instance_scratch.is_empty() {
            self.queue.write_buffer(
                &self.instance_buffer,
                0,
                bytemuck::cast_slice(&self.instance_scratch),
            );
        }

        let swap_view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("frame"),
            });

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
            if !self.sorted.is_empty() {
                pass.set_pipeline(&self.mesh_pipeline);
                pass.set_bind_group(0, &self.globals_bind_group, &[]);
                pass.set_vertex_buffer(1, self.instance_buffer.slice(..));

                let mut start = 0;
                while start < self.sorted.len() {
                    let id = self.sorted[start].mesh;
                    let mut end = start;
                    while end < self.sorted.len() && self.sorted[end].mesh == id {
                        end += 1;
                    }
                    if let Some(mesh) = self.meshes.get(id.0 as usize) {
                        pass.set_vertex_buffer(0, mesh.vertex.slice(..));
                        pass.set_index_buffer(mesh.index.slice(..), wgpu::IndexFormat::Uint32);
                        pass.draw_indexed(0..mesh.index_count, 0, start as u32..end as u32);
                    }
                    start = end;
                }
            }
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
