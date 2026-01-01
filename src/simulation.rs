use crate::graphics::debug_line_renderer::DebugLine;
use crate::{camera::Camera, input::Input};
use joltc_sys::*;
use rolt::{
    BroadPhaseLayer, BroadPhaseLayerInterface, ObjectLayer, ObjectLayerPairFilter,
    ObjectVsBroadPhaseLayerFilter, Vec3,
};
use std::ffi::{CStr, CString};
use std::ptr;

const OL_NON_MOVING: JPC_ObjectLayer = 0;
const OL_MOVING: JPC_ObjectLayer = 1;

const BPL_NON_MOVING: JPC_BroadPhaseLayer = 0;
const BPL_MOVING: JPC_BroadPhaseLayer = 1;
const BPL_COUNT: JPC_BroadPhaseLayer = 2;

pub enum SimulationState {
    Running,
    Paused,
}

impl SimulationState {
    pub fn toggle(&mut self) {
        match self {
            SimulationState::Running => *self = SimulationState::Paused,
            SimulationState::Paused => *self = SimulationState::Running,
        }
    }
}

pub struct Simulation {
    pub world: hecs::World,
    pub physics_system: rolt::PhysicsSystem,
    pub temp_allocator: *mut JPC_TempAllocatorImpl,
    pub job_system: *mut JPC_JobSystemThreadPool,
    pub simulation_state: SimulationState,
    pub t: f32,
}

impl Default for Simulation {
    fn default() -> Self {
        Self::init()
    }
}

impl Simulation {
    fn init() -> Self {
        rolt::register_default_allocator();
        rolt::factory_init();
        rolt::register_types();

        let mut world = hecs::World::default();
        let mut physics_system = rolt::PhysicsSystem::new();

        let temp_allocator = unsafe { JPC_TempAllocatorImpl_new(10 * 1024 * 1024) };
        let job_system = unsafe {
            JPC_JobSystemThreadPool_new2(JPC_MAX_PHYSICS_JOBS as _, JPC_MAX_PHYSICS_BARRIERS as _)
        };

        let broad_phase_layer_interface = BroadPhaseLayers;
        let object_vs_broad_phase_layer_filter = ObjectVsBroadPhase;
        let object_layer_pair_filter = ObjectLayerPair;

        let max_bodies = 1024;
        let num_body_mutexes = 0;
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

        // TODO: register body activation listener
        // TODO: register contact listener

        let body_interface = physics_system.body_interface();

        let floor_shape = create_box(&JPC_BoxShapeSettings {
            HalfExtent: vec3(5.0, 0.5, 5.0),
            ..Default::default()
        })
        .unwrap();

        let floor = unsafe {
            body_interface
                .create_body(&JPC_BodyCreationSettings {
                    Position: rvec3(0.0, 0.0, 0.0),
                    MotionType: JPC_MOTION_TYPE_STATIC,
                    ObjectLayer: OL_NON_MOVING,
                    Shape: floor_shape,
                    ..Default::default()
                })
                .unwrap()
        };

        let floor_id = floor.id();
        body_interface.add_body(floor_id, JPC_ACTIVATION_DONT_ACTIVATE);
        world.spawn((Shape::Box, Transform::default(), floor_id));

        for i in 0..10 {
            build_sphere(
                &mut world,
                &body_interface,
                [i as f32 * 0.1, i as f32 * 3. + 5.1, 0.0],
            );
        }
        // build_sphere(&mut world, &body_interface, glam::Vec3::Y * 1.5);

        physics_system.optimize_broad_phase();

        Self {
            world,
            physics_system,
            temp_allocator,
            job_system,
            simulation_state: SimulationState::Paused,
            t: 0.,
        }
    }

    pub fn update(
        &mut self,
        input: &Input,
        _camera: &Camera,
        debug_lines: &mut Vec<DebugLine>,
        delta_time: f32,
    ) {
        if input.just_released(crate::input::Keys::C) {
            *self = Self::init();
        }

        let body_interface = self.physics_system.body_interface();
        self.t += delta_time;

        if input.just_released(crate::input::Keys::P) {
            self.simulation_state.toggle();
        }

        for (_, (body_id, transform)) in
            self.world.query::<(&rolt::BodyId, &mut Transform)>().iter()
        {
            transform.position = body_interface.position(*body_id);
            transform.rotation = body_interface.rotation(*body_id);

            debug_lines.push(DebugLine::new(
                transform.position,
                transform.position + transform.forward() * 1.0,
                [0.1, 0.0, 1.0, 1.0].into(),
            ));

            debug_lines.push(DebugLine::new(
                transform.position,
                transform.position + transform.up() * 1.0,
                [0.1, 1.0, 0.0, 1.0].into(),
            ));
        }

        match self.simulation_state {
            SimulationState::Paused => {}
            SimulationState::Running => unsafe {
                let collision_steps = 1;
                self.physics_system.update(
                    delta_time,
                    collision_steps,
                    self.temp_allocator,
                    self.job_system,
                )
            },
        }
    }
}

fn build_sphere(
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
                ..Default::default()
            })
            .unwrap()
    };
    let sphere_id = sphere.id();

    let shape = Shape::Sphere;
    world.spawn((shape, Transform::from_position(initial_position), sphere_id));

    body_interface.add_body(sphere_id, JPC_ACTIVATION_ACTIVATE);
    body_interface.set_linear_velocity(sphere_id, Vec3::new(0.1, 0.0, 0.1));
}

pub enum Shape {
    Box,
    Sphere,
}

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

fn create_box(settings: &JPC_BoxShapeSettings) -> Result<*mut JPC_Shape, CString> {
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

fn create_sphere(settings: &JPC_SphereShapeSettings) -> Result<*mut JPC_Shape, CString> {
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

trait ToJPC {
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

fn rvec3(x: Real, y: Real, z: Real) -> JPC_RVec3 {
    JPC_RVec3 { x, y, z, _w: z }
}
