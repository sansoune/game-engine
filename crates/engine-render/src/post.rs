use std::borrow::Cow;

use crate::targets::HDR_FORMAT;

/// A fullscreen shader pass: samples `input`, writes `output`, with one vec4 of parameters.
/// Each pass instance must be used at most once per frame (its parameters live in one buffer).
pub struct FullscreenPass {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    uniform: wgpu::Buffer,
}

impl FullscreenPass {
    /// `fragment_wgsl` must define `fs_main`; the shared vertex stage and bindings are prepended.
    pub fn new(
        device: &wgpu::Device,
        label: &str,
        fragment_wgsl: &str,
        target_format: wgpu::TextureFormat,
    ) -> Self {
        let source = format!("{}\n{}", include_str!("fullscreen.wgsl"), fragment_wgsl);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(label),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(source)),
        });

        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(label),
            entries: &[
                entry(
                    0,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                entry(
                    1,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                ),
                entry(
                    2,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(target_format.into())],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("post sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            pipeline,
            layout,
            sampler,
            uniform,
        }
    }

    pub fn draw(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        input: &wgpu::TextureView,
        output: &wgpu::TextureView,
        params: [f32; 4],
    ) {
        queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&params));

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("post"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(input),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: self.uniform.as_entire_binding(),
                },
            ],
        });

        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("post"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: output,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// One step of the HDR post chain. Bloom, SSAO, grading... all plug in here.
pub trait PostEffect {
    fn name(&self) -> &str;
    fn enabled(&self) -> bool;
    fn set_enabled(&mut self, on: bool);

    /// Parameters the editor can tweak (none by default).
    fn params_mut(&mut self) -> Option<&mut [f32; 4]> {
        None
    }

    /// Reads `input` (HDR), writes `output` (HDR). They are never the same texture.
    fn encode(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        input: &wgpu::TextureView,
        output: &wgpu::TextureView,
    );
}

/// A single-pass effect driven by a fragment shader and four parameters.
pub struct ParamEffect {
    name: &'static str,
    enabled: bool,
    pub params: [f32; 4],
    pass: FullscreenPass,
}

impl ParamEffect {
    pub fn new(
        device: &wgpu::Device,
        name: &'static str,
        fragment_wgsl: &str,
        params: [f32; 4],
    ) -> Self {
        Self {
            name,
            enabled: true,
            params,
            pass: FullscreenPass::new(device, name, fragment_wgsl, HDR_FORMAT),
        }
    }
}

impl PostEffect for ParamEffect {
    fn name(&self) -> &str {
        self.name
    }
    fn enabled(&self) -> bool {
        self.enabled
    }
    fn set_enabled(&mut self, on: bool) {
        self.enabled = on;
    }
    fn params_mut(&mut self) -> Option<&mut [f32; 4]> {
        Some(&mut self.params)
    }
    fn encode(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        input: &wgpu::TextureView,
        output: &wgpu::TextureView,
    ) {
        self.pass
            .draw(device, queue, encoder, input, output, self.params);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChainStep {
    pub effect: usize,
    pub src: usize,
    pub dst: usize,
}

/// Which HDR buffer each enabled effect reads and writes, plus the buffer that
/// holds the final result (what the tonemap should read).
pub fn plan_chain(enabled: &[bool]) -> (Vec<ChainStep>, usize) {
    let mut steps = Vec::new();
    let mut src = 0;
    for (effect, &on) in enabled.iter().enumerate() {
        if on {
            let dst = 1 - src;
            steps.push(ChainStep { effect, src, dst });
            src = dst;
        }
    }
    (steps, src)
}
