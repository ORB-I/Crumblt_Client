pub mod scene;
pub mod rendering;
pub mod networking;
pub mod scripting;

pub use rendering::Renderer;
pub use scene::{GameState, GameConfig, RenderData};

use crate::http::ApiClient;
use std::sync::Arc;
use parking_lot::RwLock;
use glam::{Vec3, Mat4};

#[derive(Debug, Clone)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Vec3,
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Vec3::ZERO,
            scale: Vec3::ONE,
        }
    }
}

impl Transform {
    pub fn to_matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(
            self.scale,
            glam::Quat::from_euler(
                glam::EulerRot::XYZ,
                self.rotation.x.to_radians(),
                self.rotation.y.to_radians(),
                self.rotation.z.to_radians(),
            ),
            self.position,
        )
    }
}

#[derive(Debug, Clone)]
pub struct Part {
    pub id: String,
    pub name: String,
    pub transform: Transform,
    pub size: Vec3,
    pub color: [f32; 3],
    pub part_type: PartType,
}

#[derive(Debug, Clone)]
pub enum PartType {
    Block,
    Sphere,
    Wedge,
}

#[derive(Debug, Clone, Default)]
pub struct Camera {
    pub position: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fov: f32,
    pub aspect: f32,
    pub near: f32,
    pub far: f32,
}

impl Camera {
    pub fn new(aspect: f32) -> Self {
        Self {
            position: Vec3::new(0.0, 10.0, -20.0),
            target: Vec3::new(0.0, 0.0, 0.0),
            up: Vec3::Y,
            fov: 60.0,
            aspect,
            near: 0.1,
            far: 1000.0,
        }
    }

    pub fn view_matrix(&self) -> Mat4 {
        Mat4::look_at_rh(self.position, self.target, self.up)
    }

    pub fn projection_matrix(&self) -> Mat4 {
        Mat4::perspective_rh(
            self.fov.to_radians(),
            self.aspect,
            self.near,
            self.far,
        )
    }
}
