use glutin::{
    config::ConfigTemplateBuilder,
    context::{ContextApi, ContextAttributesBuilder},
    display::GetGlDisplay,
    prelude::*,
    surface::{SurfaceAttributesBuilder, WindowSurface},
};
use glutin_winit::DisplayBuilder;
use raw_window_handle::HasWindowHandle;
use std::collections::HashMap;
use std::ffi::c_void;
use std::num::NonZeroU32;
use std::time::Instant;
use winit::{
    event::{ElementState, Event, WindowEvent},
    event_loop::EventLoop,
    window::Window,
};

use crate::drone::Drone;
use crate::formation::{self, Formation};
use crate::renderer::Renderer;

pub struct DroneSimApp {
    drones: Vec<Drone>,
    formations: HashMap<String, Formation>,
}

impl DroneSimApp {
    pub fn new() -> Self {
        let cube_formation = Formation::generate_cube();
        let drones = formation::create_drones_from_formation(&cube_formation);

        let mut formations = HashMap::new();
        formations.insert("cube".to_string(), cube_formation);

        if let Ok(dragon) = Formation::load("data/dragon.json") {
            formations.insert("dragon".to_string(), dragon);
        }
        if let Ok(rhino) = Formation::load("data/rhino.json") {
            formations.insert("rhino".to_string(), rhino);
        }
        if let Ok(butterfly) = Formation::load("data/butterfly.json") {
            formations.insert("butterfly".to_string(), butterfly);
        }

        DroneSimApp { drones, formations }
    }

    pub fn run(mut self) {
        let event_loop = EventLoop::new().unwrap();

        let (window, gl_context, surface) = {
            let window_attributes = Window::default_attributes()
                .with_title("Drone Swarm Simulator - Space: Toggle | Arrows: Switch | Mouse: Rotate | Scroll: Zoom")
                .with_inner_size(winit::dpi::Size::new(winit::dpi::PhysicalSize::new(1280, 720)));

            let template = ConfigTemplateBuilder::new();

            let display_builder =
                DisplayBuilder::new().with_window_attributes(Some(window_attributes));

            let (window, gl_config) = display_builder
                .build(&event_loop, template, |configs| {
                    configs
                        .filter(|config| {
                            config.color_buffer_type()
                                == Some(glutin::config::ColorBufferType::Rgb {
                                    r_size: 8,
                                    g_size: 8,
                                    b_size: 8,
                                })
                        })
                        .next()
                        .unwrap()
                })
                .unwrap();

            let window = window.unwrap();
            let raw_window_handle = window.window_handle().unwrap().as_raw();

            let gl_display = gl_config.display();
            let context_attributes = ContextAttributesBuilder::new()
                .with_context_api(ContextApi::OpenGl(None))
                .build(Some(raw_window_handle));

            let gl_context = unsafe {
                gl_display
                    .create_context(&gl_config, &context_attributes)
                    .expect("Failed to create OpenGL context")
            };

            let width = NonZeroU32::new(1280).unwrap();
            let height = NonZeroU32::new(720).unwrap();
            let surface_attrs = SurfaceAttributesBuilder::<WindowSurface>::new().build(
                window.window_handle().unwrap().as_raw(),
                width,
                height,
            );

            let surface = unsafe {
                gl_config
                    .display()
                    .create_window_surface(&gl_config, &surface_attrs)
                    .expect("Failed to create surface")
            };

            // On macOS, we need to make the window visible before making context current
            window.set_visible(true);

            let gl_context = gl_context
                .make_current(&surface)
                .expect("Failed to make context current");

            gl::load_with(|symbol| {
                let symbol = std::ffi::CString::new(symbol).unwrap();
                gl_display.get_proc_address(symbol.as_c_str()) as *const c_void
            });

            (window, gl_context, surface)
        };

        let mut renderer = Renderer::new();

        let mut last_time = Instant::now();
        let mut mouse_dragging = false;
        let mut last_mouse_pos = (0.0f32, 0.0f32);
        let mut rotation = (0.0f32, 0.0f32);
        let mut zoom = 150.0f32;
        let mut current_formation_idx = 0usize;
        let formation_names: Vec<String> = self.formations.keys().cloned().collect();
        let mut in_formation = false;

        #[allow(deprecated)]
        let _ = event_loop.run(|event, elwt| {
            elwt.set_control_flow(winit::event_loop::ControlFlow::Poll);

            match event {
                Event::WindowEvent { event, .. } => match event {
                    WindowEvent::CloseRequested => {
                        elwt.exit();
                    }
                    WindowEvent::Resized(new_size) => {
                        if new_size.width > 0 && new_size.height > 0 {
                            surface.resize(
                                &gl_context,
                                NonZeroU32::new(new_size.width).unwrap(),
                                NonZeroU32::new(new_size.height).unwrap(),
                            );
                        }
                    }
                    WindowEvent::MouseInput { state, button, .. } => {
                        if button == winit::event::MouseButton::Left {
                            mouse_dragging = state == ElementState::Pressed;
                        }
                    }
                    WindowEvent::CursorMoved { position, .. } => {
                        let x = position.x as f32;
                        let y = position.y as f32;
                        if mouse_dragging {
                            let dx = x - last_mouse_pos.0;
                            let dy = y - last_mouse_pos.1;
                            rotation.0 += dy * 0.01;
                            rotation.1 += dx * 0.01;
                            rotation.0 = rotation.0.clamp(-1.57, 1.57);
                        }
                        last_mouse_pos = (x, y);
                    }
                    WindowEvent::MouseWheel { delta, .. } => match delta {
                        winit::event::MouseScrollDelta::LineDelta(_, y) => {
                            zoom = (zoom - y * 10.0).clamp(20.0, 500.0);
                        }
                        winit::event::MouseScrollDelta::PixelDelta(p) => {
                            zoom = (zoom - p.y as f32 * 0.1).clamp(20.0, 500.0);
                        }
                    },
                    WindowEvent::KeyboardInput { event, .. } => {
                        if event.state == ElementState::Pressed {
                            match event.logical_key.as_ref() {
                                winit::keyboard::Key::Named(winit::keyboard::NamedKey::Space) => {
                                    if in_formation {
                                        for drone in &mut self.drones {
                                            drone.go_home();
                                        }
                                        in_formation = false;
                                    } else {
                                        if !formation_names.is_empty() {
                                            let name = &formation_names
                                                [current_formation_idx % formation_names.len()];
                                            if let Some(formation) = self.formations.get(name) {
                                                formation::apply_formation_to_drones(
                                                    formation,
                                                    &mut self.drones,
                                                );
                                            }
                                        }
                                        in_formation = true;
                                    }
                                }
                                winit::keyboard::Key::Named(
                                    winit::keyboard::NamedKey::ArrowRight,
                                ) => {
                                    current_formation_idx =
                                        (current_formation_idx + 1) % formation_names.len();
                                    if in_formation {
                                        let name = &formation_names[current_formation_idx];
                                        if let Some(formation) = self.formations.get(name) {
                                            formation::apply_formation_to_drones(
                                                formation,
                                                &mut self.drones,
                                            );
                                        }
                                    }
                                }
                                winit::keyboard::Key::Named(
                                    winit::keyboard::NamedKey::ArrowLeft,
                                ) => {
                                    if current_formation_idx == 0 {
                                        current_formation_idx = formation_names.len() - 1;
                                    } else {
                                        current_formation_idx -= 1;
                                    }
                                    if in_formation {
                                        let name = &formation_names[current_formation_idx];
                                        if let Some(formation) = self.formations.get(name) {
                                            formation::apply_formation_to_drones(
                                                formation,
                                                &mut self.drones,
                                            );
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                },
                Event::AboutToWait => {
                    let now = Instant::now();
                    let dt = now.duration_since(last_time).as_secs_f32();
                    last_time = now;

                    for drone in &mut self.drones {
                        drone.update(dt, 0.8);
                    }

                    renderer.set_rotation(rotation.0, rotation.1);
                    renderer.set_zoom(zoom);

                    let size = window.inner_size();
                    if size.width > 0 && size.height > 0 {
                        renderer.render(&self.drones, size.width as i32, size.height as i32);
                        surface.swap_buffers(&gl_context).unwrap();
                    }
                }
                _ => {}
            }
        });
    }
}

impl Default for DroneSimApp {
    fn default() -> Self {
        Self::new()
    }
}
