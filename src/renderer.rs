use gl;
use nalgebra::{Matrix4, Perspective3, Point3, Rotation3, Vector3};
use std::ffi::CString;

use crate::color_palette::ColorPalette;
use crate::drone::Drone;

pub struct Renderer {
    shader_program: u32,
    vao: u32,
    vbo: u32,
    projection: Matrix4<f32>,
    rotation_x: f32,
    rotation_y: f32,
    zoom: f32,
    palette: ColorPalette,
}

impl Renderer {
    pub fn new() -> Self {
        let shader_program = create_shader_program();

        let mut vao: u32 = 0;
        let mut vbo: u32 = 0;

        unsafe {
            gl::GenVertexArrays(1, &mut vao);
            gl::GenBuffers(1, &mut vbo);

            gl::BindVertexArray(vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, vbo);

            let stride = 6 * std::mem::size_of::<f32>() as i32;

            gl::EnableVertexAttribArray(0);
            gl::VertexAttribPointer(0, 3, gl::FLOAT, gl::FALSE, stride, std::ptr::null());

            gl::EnableVertexAttribArray(1);
            gl::VertexAttribPointer(
                1,
                3,
                gl::FLOAT,
                gl::FALSE,
                stride,
                (3 * std::mem::size_of::<f32>()) as *const std::ffi::c_void,
            );

            gl::BindVertexArray(0);
        }

        let projection =
            Perspective3::new(16.0 / 9.0, 45.0f32.to_radians(), 0.1, 500.0).into_inner();

        Renderer {
            shader_program,
            vao,
            vbo,
            projection,
            rotation_x: 0.0,
            rotation_y: 0.0,
            zoom: 150.0,
            palette: ColorPalette::new(),
        }
    }

    pub fn set_rotation(&mut self, x: f32, y: f32) {
        self.rotation_x = x;
        self.rotation_y = y;
    }

    pub fn set_zoom(&mut self, zoom: f32) {
        self.zoom = zoom.clamp(20.0, 500.0);
    }

    pub fn render(&mut self, drones: &[Drone], width: i32, height: i32) {
        unsafe {
            gl::Viewport(0, 0, width, height);
            gl::ClearColor(0.02, 0.02, 0.05, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
            gl::Enable(gl::DEPTH_TEST);
            gl::Enable(gl::PROGRAM_POINT_SIZE);

            let aspect = width as f32 / height as f32;
            self.projection =
                Perspective3::new(aspect, 45.0f32.to_radians(), 0.1, 500.0).into_inner();

            let view = Matrix4::look_at_rh(
                &Point3::new(0.0, 0.0, self.zoom),
                &Point3::new(0.0, 0.0, 0.0),
                &Vector3::new(0.0, 1.0, 0.0),
            );

            let rot_x = Rotation3::from_axis_angle(&Vector3::x_axis(), self.rotation_x);
            let rot_y = Rotation3::from_axis_angle(&Vector3::y_axis(), self.rotation_y);
            let model = rot_y.to_homogeneous() * rot_x.to_homogeneous();

            let mvp = self.projection * view * model;

            gl::UseProgram(self.shader_program);

            let mvp_loc =
                gl::GetUniformLocation(self.shader_program, CString::new("mvp").unwrap().as_ptr());
            gl::UniformMatrix4fv(mvp_loc, 1, gl::FALSE, mvp.as_ptr());

            let mut vertex_data = Vec::with_capacity(drones.len() * 6);
            for drone in drones {
                let color = self.palette.get_color(drone.color_index);
                vertex_data.extend_from_slice(&[
                    drone.position.x,
                    drone.position.y,
                    drone.position.z,
                    color.x,
                    color.y,
                    color.z,
                ]);
            }

            gl::BindVertexArray(self.vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, self.vbo);
            gl::BufferData(
                gl::ARRAY_BUFFER,
                (vertex_data.len() * std::mem::size_of::<f32>()) as isize,
                vertex_data.as_ptr() as *const std::ffi::c_void,
                gl::DYNAMIC_DRAW,
            );

            gl::DrawArrays(gl::POINTS, 0, drones.len() as i32);

            gl::BindVertexArray(0);
        }
    }
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}

fn create_shader_program() -> u32 {
    let vertex_shader_source = r#"
        #version 330 core
        layout (location = 0) in vec3 aPos;
        layout (location = 1) in vec3 aColor;
        
        uniform mat4 mvp;
        
        out vec3 vColor;
        
        void main() {
            gl_Position = mvp * vec4(aPos, 1.0);
            gl_PointSize = 3.0;
            vColor = aColor;
        }
    "#;

    let fragment_shader_source = r#"
        #version 330 core
        in vec3 vColor;
        out vec4 FragColor;
        
        void main() {
            vec2 coord = gl_PointCoord - vec2(0.5);
            float dist = length(coord);
            if (dist > 0.5) {
                discard;
            }
            float alpha = 1.0 - smoothstep(0.3, 0.5, dist);
            FragColor = vec4(vColor, alpha);
        }
    "#;

    unsafe {
        let vertex_shader = gl::CreateShader(gl::VERTEX_SHADER);
        let vertex_cstr = CString::new(vertex_shader_source).unwrap();
        gl::ShaderSource(vertex_shader, 1, &vertex_cstr.as_ptr(), std::ptr::null());
        gl::CompileShader(vertex_shader);

        let fragment_shader = gl::CreateShader(gl::FRAGMENT_SHADER);
        let fragment_cstr = CString::new(fragment_shader_source).unwrap();
        gl::ShaderSource(
            fragment_shader,
            1,
            &fragment_cstr.as_ptr(),
            std::ptr::null(),
        );
        gl::CompileShader(fragment_shader);

        let program = gl::CreateProgram();
        gl::AttachShader(program, vertex_shader);
        gl::AttachShader(program, fragment_shader);
        gl::LinkProgram(program);

        gl::DeleteShader(vertex_shader);
        gl::DeleteShader(fragment_shader);

        program
    }
}
