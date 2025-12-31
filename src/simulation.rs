use glam::{Affine3A, Quat, Vec3};

use crate::{camera::Camera, input::Input};

pub struct Simulation {
    pub world: hecs::World,
}

impl Default for Simulation {
    fn default() -> Self {
        Self::init()
    }
}

impl Simulation {
    fn init() -> Self {
        let mut world = hecs::World::default();
        world.spawn((Shape::Box, Transform::default()));
        world.spawn((Shape::Sphere, Transform::from_position([0.0, 1.0, 0.0])));

        Self { world }
    }

    pub fn update(&mut self, input: &Input, camera: &Camera, dt: f32) {}
}

pub enum Shape {
    Box,
    Sphere,
}

#[derive(Default, Debug, Clone)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Quat,
}

impl Transform {
    pub fn from_position(position: impl Into<Vec3>) -> Self {
        Self {
            position: position.into(),
            rotation: Quat::default(),
        }
    }

    pub fn to_affine(&self) -> Affine3A {
        Affine3A::from_scale_rotation_translation(Vec3::ONE, self.rotation, self.position)
    }
}
