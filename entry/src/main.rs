mod scene;
use std::sync::Arc;
use std::time::{Duration, Instant};

use engine_core::{FixedStepLoop, PHYSICS_HZ};
use engine_math::Vec3;
use engine_render::{DebugDraw, Frame, MeshBatch, OrbitCamera, Renderer};
use scene::Scene;
use winit::{
    application::ApplicationHandler,
    event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};

struct Gfx {
    window: Arc<Window>,
    instance: wgpu::Instance,
    renderer: Renderer,
}

struct App {
    gfx: Option<Gfx>,
    sim: FixedStepLoop,
    scene: Scene,
    camera: OrbitCamera,
    draw: DebugDraw,
    dragging: bool,
    cursor: (f64, f64),
    last: Instant,
    fps_since: Instant,
    frames: u32,
    paused: bool,
    step_once: bool,
    meshes: MeshBatch,
}

impl App {
    fn new() -> Self {
        Self {
            gfx: None,
            sim: FixedStepLoop::new(PHYSICS_HZ),
            scene: Scene::new(),
            camera: OrbitCamera::new(Vec3::new(0.9, 0.6, 0.0), 5.0),
            draw: DebugDraw::default(),
            dragging: false,
            cursor: (0.0, 0.0),
            last: Instant::now(),
            fps_since: Instant::now(),
            frames: 0,
            paused: false,
            step_once: false,
            meshes: MeshBatch::default(),
        }
    }
}

fn load_window_icon() -> Option<winit::window::Icon> {
    let icon_data = include_bytes!("../../assets/pod_icon_3.png");
    let image = image::load_from_memory(icon_data).ok()?.into_rgba8();
    let (width, height) = image.dimensions();
    winit::window::Icon::from_rgba(image.into_raw(), width, height).ok()
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gfx.is_some() {
            return;
        }
        let window = Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title("pod")
                        .with_window_icon(load_window_icon()),
                )
                .expect("failed to create window"),
        );

        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle_from_env(
                Box::new(event_loop.owned_display_handle()),
            ));
        let surface = instance
            .create_surface(window.clone())
            .expect("failed to create surface");
        let size = window.inner_size();
        let renderer =
            pollster::block_on(Renderer::new(&instance, surface, size.width, size.height));

        window.request_redraw();
        self.last = Instant::now();
        self.gfx = Some(Gfx {
            window,
            instance,
            renderer,
        });
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(gfx) = self.gfx.as_mut() else { return };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(s) => gfx.renderer.resize(s.width, s.height),

            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                self.dragging = state == ElementState::Pressed;
            }
            WindowEvent::CursorMoved { position, .. } => {
                if self.dragging {
                    self.camera.rotate(
                        (position.x - self.cursor.0) as f32,
                        (position.y - self.cursor.1) as f32,
                    );
                }
                self.cursor = (position.x, position.y);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let notches = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => (p.y / 40.0) as f32,
                };
                self.camera.zoom(notches);
            }

            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed && !event.repeat =>
            {
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::Space) => self.paused = !self.paused,
                    PhysicalKey::Code(KeyCode::KeyN) => self.step_once = true,
                    PhysicalKey::Code(KeyCode::KeyR) => self.scene.reset(),
                    PhysicalKey::Code(KeyCode::KeyV) => {
                        gfx.renderer.toggle_effect("vignette");
                    }
                    PhysicalKey::Code(KeyCode::KeyG) => {
                        self.scene.wireframe = !self.scene.wireframe
                    }
                    PhysicalKey::Code(KeyCode::KeyA) => gfx.renderer.settings.exposure *= 1.25,
                    PhysicalKey::Code(KeyCode::KeyB) => gfx.renderer.settings.exposure /= 1.25,
                    _ => {}
                }
            }

            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let adv = self.sim.advance(now - self.last);
                self.last = now;

                let dt = self.sim.dt() as f32;
                let steps = if self.paused {
                    std::mem::take(&mut self.step_once) as u32
                } else {
                    adv.steps
                };
                for _ in 0..steps {
                    self.scene.step(dt);
                }

                self.draw.clear();
                self.meshes.clear();
                self.scene.draw(&mut self.draw, &mut self.meshes);

                let clear = wgpu::Color {
                    r: 0.02,
                    g: 0.03,
                    b: 0.06,
                    a: 1.0,
                };

                if gfx
                    .renderer
                    .render(clear, &self.camera, &self.draw, &self.meshes)
                    == Frame::SurfaceLost
                {
                    let surface = gfx
                        .instance
                        .create_surface(gfx.window.clone())
                        .expect("failed to recreate surface");
                    gfx.renderer.replace_surface(surface);
                }

                self.frames += 1;
                if self.fps_since.elapsed() >= Duration::from_secs(1) {
                    gfx.window.set_title(&format!(
                        "engine | {} fps | tick {} | {} lines",
                        self.frames,
                        self.sim.tick(),
                        self.draw.len()
                    ));
                    self.frames = 0;
                    self.fps_since = Instant::now();
                }

                gfx.window.request_redraw();
            }
            _ => {}
        }
    }
}

fn main() {
    env_logger::init();
    let event_loop = EventLoop::new().expect("failed to create event loop");
    event_loop
        .run_app(&mut App::new())
        .expect("event loop error");
}
