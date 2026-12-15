use std::sync::Arc;
use std::time::{Instant, Duration};

use engine_core::{FixedStepLoop, PHYSICS_HZ};
use engine_render::{Frame, Renderer};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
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
    last: Instant,
    fps_since: Instant,
    frames: u32,
}

impl App {
    fn new() -> Self {
        Self {
            gfx: None,
            sim: FixedStepLoop::new(PHYSICS_HZ),
            last: Instant::now(),
            fps_since: Instant::now(),
            frames: 0,
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gfx.is_some() {
            return;
        }
        let window = Arc::new(
            event_loop
                .create_window(Window::default_attributes().with_title("engine"))
                .expect("failed to create window"),
        );

        let instance = wgpu::Instance::new(
            wgpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(
                event_loop.owned_display_handle(),
            )),
        );
        let surface = instance.create_surface(window.clone()).expect("failed to create surface");
        let size = window.inner_size();
        let renderer = pollster::block_on(Renderer::new(&instance, surface, size.width, size.height));

        window.request_redraw();
        self.last = Instant::now();
        self.gfx = Some(Gfx { window, instance, renderer });
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(gfx) = self.gfx.as_mut() else { return };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(s) => gfx.renderer.resize(s.width, s.height),
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let adv = self.sim.advance(now - self.last);
                self.last = now;

                // Physics goes here, e.g.: for _ in 0..adv.steps { world.step(self.sim.dt()) }
                // `adv.alpha` is the interpolation factor for rendering between steps.
                let _ = adv;

                // Visible proof the fixed-step clock is running: the background breathes with sim time.
                let t = self.sim.tick() as f64 * self.sim.dt();
                let pulse = 0.5 + 0.5 * (t * 0.8).sin();
                let clear = wgpu::Color { r: 0.02, g: 0.03 + 0.04 * pulse, b: 0.09, a: 1.0 };

                if gfx.renderer.render(clear) == Frame::SurfaceLost {
                    let surface = gfx
                        .instance
                        .create_surface(gfx.window.clone())
                        .expect("failed to recreate surface");
                    gfx.renderer.replace_surface(surface);
                }

                self.frames += 1;
                if self.fps_since.elapsed() >= Duration::from_secs(1) {
                    gfx.window.set_title(&format!(
                        "engine | {} fps | tick {}",
                        self.frames,
                        self.sim.tick()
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
    event_loop.run_app(&mut App::new()).expect("event loop error");
}
