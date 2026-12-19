pub const HDR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

struct Attachment {
    _texture: wgpu::Texture,
    view: wgpu::TextureView,
}

fn attachment(
    device: &wgpu::Device,
    label: &str,
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
) -> Attachment {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    Attachment {
        _texture: texture,
        view,
    }
}

/// Window-sized offscreen targets: two HDR colour buffers (ping-pong) and depth.
pub struct RenderTargets {
    width: u32,
    height: u32,
    hdr: [Attachment; 2],
    depth: Attachment,
}

impl RenderTargets {
    pub fn new(device: &wgpu::Device, width: u32, height: u32) -> Self {
        let (width, height) = (width.max(1), height.max(1));
        Self {
            width,
            height,
            hdr: [
                attachment(device, "hdr a", width, height, HDR_FORMAT),
                attachment(device, "hdr b", width, height, HDR_FORMAT),
            ],
            depth: attachment(device, "depth", width, height, DEPTH_FORMAT),
        }
    }

    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub fn hdr_view(&self, i: usize) -> &wgpu::TextureView {
        &self.hdr[i].view
    }

    pub fn depth_view(&self) -> &wgpu::TextureView {
        &self.depth.view
    }
}
