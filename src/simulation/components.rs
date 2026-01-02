use glam::Vec3;

#[derive(Default, Debug, Clone)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: glam::Quat,
}

impl Transform {
    pub fn from_position(position: impl Into<Vec3>) -> Self {
        Self {
            position: position.into(),
            rotation: glam::Quat::default(),
        }
    }

    pub fn to_affine(&self) -> glam::Affine3A {
        glam::Affine3A::from_scale_rotation_translation(Vec3::ONE, self.rotation, self.position)
    }

    pub fn forward(&self) -> Vec3 {
        self.rotation * -Vec3::Z
    }

    pub fn up(&self) -> Vec3 {
        self.rotation * Vec3::Y
    }
}

pub struct Hovered {
    pub ray_fraction: f32,
}

pub enum Shape {
    Box,
    Sphere,
}
