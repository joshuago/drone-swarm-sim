use serde::{Deserialize, Serialize};
use std::fs;

const DRONE_COUNT: usize = 3000;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct DroneData {
    x: f32,
    y: f32,
    z: f32,
    color: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Formation {
    name: String,
    drones: Vec<DroneData>,
}

fn rgb_to_color(r: u8, g: u8, b: u8) -> u16 {
    let ri = (r as u16 * 15 / 255) as u16;
    let gi = (g as u16 * 15 / 255) as u16;
    let bi = (b as u16 * 15 / 255) as u16;
    (ri << 8) | (gi << 4) | bi
}

fn generate_dragon() -> Formation {
    let mut drones = Vec::with_capacity(DRONE_COUNT);
    let scale = 1.5;

    for i in 0..DRONE_COUNT {
        let t = i as f32 / DRONE_COUNT as f32;
        let angle = t * std::f32::consts::TAU * 3.0;

        if t < 0.35 {
            let body_t = t / 0.35;
            let mut x = (body_t * 60.0 - 30.0) * scale;
            let mut y = 0.0f32;
            let z = (body_t * body_t * 10.0 * (body_t * 3.14159).sin()) * scale;

            let body_radius = 8.0 * scale * (1.0 - (body_t - 0.5).abs() * 0.5);
            let ring_angle = i as f32 * 2.3;
            x += body_radius * ring_angle.cos() * 0.2;
            y += body_radius * ring_angle.sin() * 0.3;

            let body_color = if body_t < 0.15 {
                rgb_to_color(255, 80, 50)
            } else if body_t < 0.25 {
                rgb_to_color(255, 120, 60)
            } else {
                rgb_to_color(220, 60, 40)
            };

            drones.push(DroneData {
                x,
                y,
                z,
                color: body_color,
            });
        } else if t < 0.5 {
            let wing_t = (t - 0.35) / 0.15;
            let wing_span = 40.0 * scale;

            let wing_y = wing_t * wing_span * if (i / 50) % 2 == 0 { 1.0 } else { -1.0 };
            let wing_x = (30.0 - wing_t * 15.0) * scale;
            let wing_z = (-wing_t.abs() * 5.0 + (angle * 0.5).sin() * 3.0) * scale;

            let color = rgb_to_color(180, 40, 30);
            drones.push(DroneData {
                x: wing_x,
                y: wing_y,
                z: wing_z,
                color,
            });
        } else if t < 0.65 {
            let wing_t = (t - 0.5) / 0.15;
            let wing_span = 35.0 * scale;

            let wing_y = wing_t * wing_span * if (i / 50) % 2 == 0 { 1.0 } else { -1.0 };
            let wing_x = (15.0 - wing_t * 10.0) * scale;
            let wing_z = (-wing_t.abs() * 8.0 + (angle * 0.5).sin() * 2.0) * scale;

            let color = rgb_to_color(200, 50, 40);
            drones.push(DroneData {
                x: wing_x,
                y: wing_y,
                z: wing_z,
                color,
            });
        } else if t < 0.75 {
            let tail_t = (t - 0.65) / 0.1;
            let x = (-30.0 - tail_t * 25.0) * scale;
            let mut y = (tail_t * tail_t * -10.0) * scale;
            let z = ((tail_t * 4.0).sin() * 5.0) * scale;

            let tail_radius = 5.0 * scale * (1.0 - tail_t * 0.7);
            y += tail_radius * (angle * 3.0).sin() * 0.3;

            let color = rgb_to_color(200, 60, 40);
            drones.push(DroneData { x, y, z, color });
        } else if t < 0.85 {
            let head_t = (t - 0.75) / 0.1;
            let x = (30.0 + head_t * 15.0) * scale;
            let mut y = (head_t * 3.0 + (angle * 0.3).sin() * 2.0) * scale;
            let mut z = (head_t * -2.0) * scale;

            let head_size = 6.0 * scale * (1.0 - head_t * 0.3);
            let head_angle = i as f32 * 1.7;
            y += head_size * head_angle.cos() * 0.2;
            z += head_size * head_angle.sin() * 0.2;

            let color = rgb_to_color(255, 100, 50);
            drones.push(DroneData { x, y, z, color });
        } else {
            let flame_t = (t - 0.85) / 0.15;
            let x = (45.0 + flame_t * 20.0) * scale;
            let y = (flame_t * 5.0 + (angle * 2.0).sin() * (5.0 + flame_t * 10.0)) * scale;
            let z = (flame_t * -3.0 + (angle * 2.0).cos() * (3.0 + flame_t * 8.0)) * scale;

            let flame_color = if flame_t < 0.3 {
                rgb_to_color(255, 255, 100)
            } else if flame_t < 0.6 {
                rgb_to_color(255, 180, 50)
            } else {
                rgb_to_color(255, 100, 30)
            };

            drones.push(DroneData {
                x,
                y,
                z,
                color: flame_color,
            });
        }
    }

    Formation {
        name: "Dragon".to_string(),
        drones,
    }
}

fn generate_rhino() -> Formation {
    let mut drones = Vec::with_capacity(DRONE_COUNT);
    let scale = 0.8;

    for i in 0..DRONE_COUNT {
        let t = i as f32 / DRONE_COUNT as f32;
        let angle = (i as f32 * 2.3) % std::f32::consts::TAU;

        if t < 0.45 {
            let body_t = t / 0.45;
            let x = (body_t * 70.0 - 20.0) * scale;

            let body_profile = 1.0 - (body_t - 0.4).powi(2) * 2.0;
            let body_radius = 12.0 * scale * body_profile.max(0.3);

            let y = body_radius * angle.cos();
            let z = body_radius * angle.sin() * 0.7;

            let color = rgb_to_color(120, 120, 130);
            drones.push(DroneData { x, y, z, color });
        } else if t < 0.55 {
            let head_t = (t - 0.45) / 0.1;
            let x = (50.0 + head_t * 20.0) * scale;

            let head_size = 10.0 * scale * (1.0 - head_t * 0.5);
            let y = head_size * angle.cos() * 0.6;
            let z = head_size * angle.sin() * 0.5;

            let color = rgb_to_color(130, 130, 140);
            drones.push(DroneData { x, y, z, color });
        } else if t < 0.65 {
            let horn_t = (t - 0.55) / 0.1;
            let x = (60.0 + horn_t * 15.0) * scale;
            let mut y = horn_t * 12.0 * scale;
            let mut z = (1.0 - horn_t).powi(2) * -5.0 * scale + horn_t * -2.0 * scale;

            let horn_radius = 3.0 * scale * (1.0 - horn_t);
            y += horn_radius * angle.cos() * 0.3;
            z += horn_radius * angle.sin() * 0.3;

            let color = rgb_to_color(80, 80, 90);
            drones.push(DroneData { x, y, z, color });
        } else if t < 0.70 {
            let small_horn_t = (t - 0.65) / 0.05;
            let x = (55.0 + small_horn_t * 5.0) * scale;
            let y = small_horn_t * 5.0 * scale;
            let z = -6.0 * scale;

            let color = rgb_to_color(70, 70, 80);
            drones.push(DroneData { x, y, z, color });
        } else if t < 0.85 {
            let leg_t = (t - 0.70) / 0.15;
            let leg_idx = (leg_t * 4.0) as i32;
            let leg_progress = (leg_t * 4.0).fract();

            let leg_x_offset = match leg_idx {
                0 | 1 => 25.0,
                _ => -10.0,
            } * scale;
            let leg_y_offset = if leg_idx == 0 || leg_idx == 2 {
                1.0
            } else {
                -1.0
            };

            let mut x = leg_x_offset;
            let mut y = leg_y_offset * 10.0 * scale * (1.0 - leg_progress * 0.3);
            let z = (-leg_progress * 15.0) * scale;

            let leg_radius = 4.0 * scale * (1.0 - leg_progress * 0.3);
            let leg_angle = angle * 2.0;
            x += leg_radius * leg_angle.cos() * 0.2;
            y += leg_radius * leg_angle.sin() * 0.2;

            let color = rgb_to_color(110, 110, 120);
            drones.push(DroneData { x, y, z, color });
        } else {
            let ear_t = (t - 0.85) / 0.15;
            let ear_side = if (i % 2) == 0 { 1.0 } else { -1.0 };

            let x = (45.0 + ear_t * 5.0) * scale;
            let y = ear_side * (8.0 + ear_t * 5.0) * scale;
            let z = (5.0 + ear_t * 3.0) * scale;

            let color = rgb_to_color(100, 100, 110);
            drones.push(DroneData { x, y, z, color });
        }
    }

    Formation {
        name: "Rhino".to_string(),
        drones,
    }
}

fn generate_butterfly() -> Formation {
    let mut drones = Vec::with_capacity(DRONE_COUNT);
    let scale = 1.2;

    for i in 0..DRONE_COUNT {
        let t = i as f32 / DRONE_COUNT as f32;
        let angle = (i as f32 * 1.7) % std::f32::consts::TAU;

        if t < 0.08 {
            let body_t = t / 0.08;
            let x = 3.0 * scale * angle.cos() * 0.3;
            let y = (body_t * 30.0 - 15.0) * scale;
            let z = (body_t * 5.0 - 2.5) * scale + 3.0 * scale * angle.sin() * 0.3;

            let color = rgb_to_color(40, 30, 50);
            drones.push(DroneData { x, y, z, color });
        } else if t < 0.12 {
            let head_t = (t - 0.08) / 0.04;
            let x = (head_t * 6.0 - 3.0) * angle.cos() * scale * 0.5;
            let y = 18.0 * scale;
            let z = 3.0 * scale + head_t * 2.0 * scale;

            let color = rgb_to_color(50, 40, 60);
            drones.push(DroneData { x, y, z, color });
        } else if t < 0.52 {
            let wing_t = (t - 0.12) / 0.4;
            let wing_side = if (i / 30) % 2 == 0 { 1.0 } else { -1.0 };

            let wing_angle = wing_t * std::f32::consts::PI * 0.8;
            let wing_radius = 35.0 * scale * wing_angle.sin();

            let x = wing_side * wing_radius * (1.0 - wing_t * 0.3);
            let y = (wing_t * 25.0 - 5.0) * scale;
            let z = (wing_t * 15.0 - 5.0) * scale + angle.sin() * 3.0 * scale;

            let color_phase = wing_t * 3.0 + angle * 0.2;
            let r = (120.0 + 80.0 * color_phase.sin()) as u8;
            let g = (80.0 + 60.0 * (color_phase + 1.0).sin()) as u8;
            let b = (180.0 + 70.0 * (color_phase + 2.0).sin()) as u8;

            let pattern = (wing_t * 10.0 + angle).sin();
            let (r, g, b) = if pattern > 0.5 {
                (255, 200, 50)
            } else if pattern > 0.0 {
                (r, g, b)
            } else if pattern > -0.5 {
                (50, 30, 100)
            } else {
                (r, g, b)
            };

            drones.push(DroneData {
                x,
                y,
                z,
                color: rgb_to_color(r, g, b),
            });
        } else if t < 0.72 {
            let wing_t = (t - 0.52) / 0.2;
            let wing_side = if (i / 30) % 2 == 0 { 1.0 } else { -1.0 };

            let wing_angle = wing_t * std::f32::consts::PI * 0.6 + 0.2;
            let wing_radius = 25.0 * scale * wing_angle.sin();

            let x = wing_side * wing_radius * (1.0 - wing_t * 0.4);
            let y = (-5.0 - wing_t * 15.0) * scale;
            let z = (wing_t * 10.0 - 5.0) * scale + angle.sin() * 2.0 * scale;

            let color_phase = wing_t * 4.0 + angle * 0.3;
            let r = (150.0 + 50.0 * color_phase.sin()) as u8;
            let g = (100.0 + 80.0 * (color_phase + 1.0).sin()) as u8;
            let b = (200.0 + 50.0 * (color_phase + 2.0).sin()) as u8;

            drones.push(DroneData {
                x,
                y,
                z,
                color: rgb_to_color(r, g, b),
            });
        } else if t < 0.85 {
            let antenna_t = (t - 0.72) / 0.13;
            let antenna_side = if i % 2 == 0 { 1.0 } else { -1.0 };

            let x = antenna_side * (3.0 + antenna_t * 8.0) * scale;
            let y = (18.0 + antenna_t * 12.0) * scale;
            let z = (4.0 + antenna_t * 2.0) * scale;

            let color = rgb_to_color(60, 50, 70);
            drones.push(DroneData { x, y, z, color });
        } else {
            let tail_t = (t - 0.85) / 0.15;
            let x = angle.cos() * 2.0 * scale * (1.0 - tail_t);
            let y = (-15.0 - tail_t * 15.0) * scale;
            let z = (-2.5 - tail_t * 3.0) * scale;

            let color = rgb_to_color(45, 35, 55);
            drones.push(DroneData { x, y, z, color });
        }
    }

    Formation {
        name: "Butterfly".to_string(),
        drones,
    }
}

fn main() {
    fs::create_dir_all("data").ok();

    let dragon = generate_dragon();
    let dragon_json = serde_json::to_string_pretty(&dragon).unwrap();
    fs::write("data/dragon.json", dragon_json).unwrap();
    println!("Generated data/dragon.json");

    let rhino = generate_rhino();
    let rhino_json = serde_json::to_string_pretty(&rhino).unwrap();
    fs::write("data/rhino.json", rhino_json).unwrap();
    println!("Generated data/rhino.json");

    let butterfly = generate_butterfly();
    let butterfly_json = serde_json::to_string_pretty(&butterfly).unwrap();
    fs::write("data/butterfly.json", butterfly_json).unwrap();
    println!("Generated data/butterfly.json");

    println!("All formation files generated successfully!");
}
