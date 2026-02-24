mod app;
mod color_palette;
mod drone;
mod formation;
mod renderer;

use app::DroneSimApp;

fn main() {
    let app = DroneSimApp::new();
    app.run();
}
