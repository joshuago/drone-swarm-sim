use nalgebra::Vector3;

pub struct ColorPalette {
    colors: Vec<Vector3<f32>>,
}

impl ColorPalette {
    pub fn new() -> Self {
        let mut colors = Vec::with_capacity(4096);

        for r in 0..16 {
            for g in 0..16 {
                for b in 0..16 {
                    colors.push(Vector3::new(
                        r as f32 / 15.0,
                        g as f32 / 15.0,
                        b as f32 / 15.0,
                    ));
                }
            }
        }

        ColorPalette { colors }
    }

    pub fn get_color(&self, index: u16) -> Vector3<f32> {
        let idx = (index as usize) % 4096;
        self.colors[idx]
    }

    pub fn from_rgb(r: u8, g: u8, b: u8) -> u16 {
        let ri = (r as u16 * 15 / 255) as u16;
        let gi = (g as u16 * 15 / 255) as u16;
        let bi = (b as u16 * 15 / 255) as u16;
        (ri << 8) | (gi << 4) | bi
    }

    #[allow(dead_code)]
    pub fn from_rgb_f32(r: f32, g: f32, b: f32) -> u16 {
        let ri = (r.clamp(0.0, 1.0) * 15.0).round() as u16;
        let gi = (g.clamp(0.0, 1.0) * 15.0).round() as u16;
        let bi = (b.clamp(0.0, 1.0) * 15.0).round() as u16;
        (ri << 8) | (gi << 4) | bi
    }
}

impl Default for ColorPalette {
    fn default() -> Self {
        Self::new()
    }
}
