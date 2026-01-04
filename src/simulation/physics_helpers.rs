use joltc_sys::*;
use rolt::{
    BroadPhaseLayer, BroadPhaseLayerInterface, ObjectLayer, ObjectLayerPairFilter,
    ObjectVsBroadPhaseLayerFilter, PhysicsSystem, Vec3,
};
use std::ffi::{CStr, CString};
use std::ptr;

use crate::simulation::components;

pub const OL_NON_MOVING: JPC_ObjectLayer = 0;
pub const OL_MOVING: JPC_ObjectLayer = 1;

pub const BPL_NON_MOVING: JPC_BroadPhaseLayer = 0;
pub const BPL_MOVING: JPC_BroadPhaseLayer = 1;
pub const BPL_COUNT: JPC_BroadPhaseLayer = 2;

pub fn init_physics_system() -> PhysicsSystem {
    let mut physics_system = PhysicsSystem::new();
    let broad_phase_layer_interface = BroadPhaseLayers;
    let object_vs_broad_phase_layer_filter = ObjectVsBroadPhase;
    let object_layer_pair_filter = ObjectLayerPair;

    let max_bodies = 1024;
    let num_body_mutexes = 64;
    let max_body_pairs = 1024;
    let max_contact_constraints = 1024;

    physics_system.init(
        max_bodies,
        num_body_mutexes,
        max_body_pairs,
        max_contact_constraints,
        broad_phase_layer_interface,
        object_vs_broad_phase_layer_filter,
        object_layer_pair_filter,
    );
    physics_system
}

pub fn build_sphere(
    world: &mut hecs::World,
    body_interface: &rolt::BodyInterface<'_>,
    initial_position: impl Into<Vec3>,
) {
    let initial_position = initial_position.into();
    let sphere_shape = create_sphere(&JPC_SphereShapeSettings {
        Radius: 1.0,
        ..Default::default()
    })
    .unwrap();

    let sphere = unsafe {
        body_interface
            .create_body(&JPC_BodyCreationSettings {
                Position: initial_position.to_jpc(),
                MotionType: JPC_MOTION_TYPE_DYNAMIC,
                ObjectLayer: OL_MOVING,
                Shape: sphere_shape,
                Restitution: 0.8,
                ..Default::default()
            })
            .unwrap()
    };
    let sphere_id = sphere.id();

    let entity = world.spawn((
        components::Shape::Sphere,
        components::Transform::from_position(initial_position),
        sphere_id,
    ));

    body_interface.add_body(sphere_id, JPC_ACTIVATION_ACTIVATE);
    body_interface.set_linear_velocity(sphere_id, Vec3::new(0.0, 0.0, 0.0));
    body_interface.set_user_data(sphere_id, entity.to_bits().into());
}

pub fn build_box(
    world: &mut hecs::World,
    body_interface: &rolt::BodyInterface<'_>,
    initial_position: impl Into<Vec3>,
) {
    let initial_position = initial_position.into();
    let floor_shape = create_box(&JPC_BoxShapeSettings {
        HalfExtent: vec3(5.0, 0.5, 5.0),
        ..Default::default()
    })
    .unwrap();

    let floor = unsafe {
        body_interface
            .create_body(&JPC_BodyCreationSettings {
                Position: initial_position.to_jpc(),
                MotionType: JPC_MOTION_TYPE_STATIC,
                ObjectLayer: OL_NON_MOVING,
                Shape: floor_shape,
                ..Default::default()
            })
            .unwrap()
    };

    let floor_id = floor.id();
    body_interface.add_body(floor_id, JPC_ACTIVATION_DONT_ACTIVATE);
    let floor_entity = world.spawn((
        components::Shape::Box,
        components::Transform::default(),
        floor_id,
    ));
    body_interface.set_user_data(floor_id, floor_entity.to_bits().into());
}

struct BroadPhaseLayers;

impl BroadPhaseLayerInterface for BroadPhaseLayers {
    fn get_num_broad_phase_layers(&self) -> u32 {
        BPL_COUNT as u32
    }

    fn get_broad_phase_layer(&self, layer: ObjectLayer) -> BroadPhaseLayer {
        match layer.raw() {
            OL_NON_MOVING => BroadPhaseLayer::new(BPL_NON_MOVING),
            OL_MOVING => BroadPhaseLayer::new(BPL_MOVING),
            _ => unreachable!(),
        }
    }
}

struct ObjectVsBroadPhase;

impl ObjectVsBroadPhaseLayerFilter for ObjectVsBroadPhase {
    fn should_collide(&self, layer1: ObjectLayer, layer2: BroadPhaseLayer) -> bool {
        match layer1.raw() {
            OL_NON_MOVING => layer2.raw() == BPL_MOVING,
            OL_MOVING => true,
            _ => unreachable!(),
        }
    }
}

struct ObjectLayerPair;

impl ObjectLayerPairFilter for ObjectLayerPair {
    fn should_collide(&self, layer1: ObjectLayer, layer2: ObjectLayer) -> bool {
        match layer1.raw() {
            OL_NON_MOVING => layer2.raw() == OL_MOVING,
            OL_MOVING => true,
            _ => unreachable!(),
        }
    }
}

pub fn create_box(settings: &JPC_BoxShapeSettings) -> Result<*mut JPC_Shape, CString> {
    let mut shape: *mut JPC_Shape = ptr::null_mut();
    let mut err: *mut JPC_String = ptr::null_mut();

    unsafe {
        if JPC_BoxShapeSettings_Create(settings, &mut shape, &mut err) {
            Ok(shape)
        } else {
            Err(CStr::from_ptr(JPC_String_c_str(err)).to_owned())
        }
    }
}

pub fn create_sphere(settings: &JPC_SphereShapeSettings) -> Result<*mut JPC_Shape, CString> {
    let mut shape: *mut JPC_Shape = ptr::null_mut();
    let mut err: *mut JPC_String = ptr::null_mut();

    unsafe {
        if JPC_SphereShapeSettings_Create(settings, &mut shape, &mut err) {
            Ok(shape)
        } else {
            Err(CStr::from_ptr(JPC_String_c_str(err)).to_owned())
        }
    }
}

pub trait ToJPC {
    type Output;

    fn to_jpc(self) -> Self::Output;
}

impl ToJPC for glam::Vec3 {
    type Output = JPC_Vec3;

    fn to_jpc(self) -> Self::Output {
        vec3(self.x, self.y, self.z)
    }
}

impl ToJPC for glam::Quat {
    type Output = JPC_Quat;

    fn to_jpc(self) -> Self::Output {
        JPC_Quat {
            x: self.x,
            y: self.y,
            z: self.z,
            w: self.w,
        }
    }
}

fn vec3(x: f32, y: f32, z: f32) -> JPC_Vec3 {
    JPC_Vec3 { x, y, z, _w: z }
}
