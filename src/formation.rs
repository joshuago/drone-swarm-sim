use nalgebra::Vector3;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

use crate::color_palette::ColorPalette;
use crate::drone::Drone;

pub const DRONE_COUNT: usize = 3000;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DroneData {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub color: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Formation {
    pub name: String,
    pub drones: Vec<DroneData>,
}

impl Formation {
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let formation: Formation = serde_json::from_str(&content)?;
        Ok(formation)
    }

    pub fn generate_cube() -> Self {
        let side = (DRONE_COUNT as f32).cbrt().ceil() as i32;
        let mut drones = Vec::with_capacity(DRONE_COUNT);
        let spacing = 2.0;
        let offset = (side as f32 - 1.0) * spacing / 2.0;

        let mut count = 0;
        for x in 0..side {
            for y in 0..side {
                for z in 0..side {
                    if count >= DRONE_COUNT {
                        break;
                    }
                    drones.push(DroneData {
                        x: x as f32 * spacing - offset,
                        y: y as f32 * spacing - offset,
                        z: z as f32 * spacing - offset,
                        color: ColorPalette::from_rgb(100, 100, 255),
                    });
                    count += 1;
                }
                if count >= DRONE_COUNT {
                    break;
                }
            }
            if count >= DRONE_COUNT {
                break;
            }
        }

        Formation {
            name: "Cube".to_string(),
            drones,
        }
    }

    #[allow(dead_code)]
    pub fn generate_sphere() -> Self {
        let mut drones = Vec::with_capacity(DRONE_COUNT);
        let radius = 30.0;

        let n_lat = ((DRONE_COUNT as f32 * 3.14159).sqrt()) as i32;
        let n_lon = (DRONE_COUNT as f32 / n_lat as f32) as i32;

        let mut count = 0;
        for i in 0..n_lat {
            let lat = -3.14159 / 2.0 + 3.14159 * (i as f32) / (n_lat - 1) as f32;
            for j in 0..n_lon {
                if count >= DRONE_COUNT {
                    break;
                }
                let lon = 2.0 * 3.14159 * (j as f32) / n_lon as f32;

                let x = radius * lat.cos() * lon.cos();
                let y = radius * lat.sin();
                let z = radius * lat.cos() * lon.sin();

                drones.push(DroneData {
                    x,
                    y,
                    z,
                    color: ColorPalette::from_rgb(100, 255, 100),
                });
                count += 1;
            }
            if count >= DRONE_COUNT {
                break;
            }
        }

        Formation {
            name: "Sphere".to_string(),
            drones,
        }
    }
}

pub fn create_drones_from_formation(formation: &Formation) -> Vec<Drone> {
    formation
        .drones
        .iter()
        .map(|d| Drone::new(Vector3::new(d.x, d.y, d.z), d.color))
        .collect()
}

pub fn apply_formation_to_drones(formation: &Formation, drones: &mut [Drone]) {
    for (i, drone) in drones.iter_mut().enumerate() {
        if i < formation.drones.len() {
            let d = &formation.drones[i];
            drone.set_target(Vector3::new(d.x, d.y, d.z), d.color);
        }
    }
}
