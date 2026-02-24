use nalgebra::Vector3;

pub struct Drone {
    pub position: Vector3<f32>,
    pub target_position: Vector3<f32>,
    pub home_position: Vector3<f32>,
    pub color_index: u16,
    pub target_color_index: u16,
    pub home_color_index: u16,
    pub animation_progress: f32,
}

impl Drone {
    pub fn new(position: Vector3<f32>, color_index: u16) -> Self {
        Drone {
            home_position: position,
            position,
            target_position: position,
            color_index,
            target_color_index: color_index,
            home_color_index: color_index,
            animation_progress: 1.0,
        }
    }

    pub fn set_target(&mut self, target: Vector3<f32>, color: u16) {
        self.target_position = target;
        self.target_color_index = color;
        self.animation_progress = 0.0;
    }

    pub fn go_home(&mut self) {
        self.target_position = self.home_position;
        self.target_color_index = self.home_color_index;
        self.animation_progress = 0.0;
    }

    pub fn update(&mut self, dt: f32, speed: f32) {
        if self.animation_progress < 1.0 {
            self.animation_progress = (self.animation_progress + dt * speed).min(1.0);

            let t = ease_in_out_cubic(self.animation_progress);

            self.position = self.home_position.lerp(&self.target_position, t);

            if self.animation_progress >= 1.0 {
                self.color_index = self.target_color_index;
            } else {
                self.color_index = if t > 0.5 {
                    self.target_color_index
                } else {
                    self.home_color_index
                };
            }
        }
    }

    #[allow(dead_code)]
    pub fn is_animating(&self) -> bool {
        self.animation_progress < 1.0
    }
}

fn ease_in_out_cubic(t: f32) -> f32 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}
