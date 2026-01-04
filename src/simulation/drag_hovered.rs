use std::ptr;

use hecs::With;
use joltc_sys::*;
use rolt::{BodyId, PhysicsSystem, RVec3};

use crate::{
    camera::Camera,
    input::Input,
    simulation::{
        components::{Hovered, Transform},
        physics_helpers::{OL_MOVING, OL_NON_MOVING, ToJPC, create_sphere},
    },
};

pub fn drag_hovered_system(
    world: &hecs::World,
    physics_system: &mut PhysicsSystem,
    command_buffer: &mut hecs::CommandBuffer,
    input: &Input,
    camera: &Camera,
) {
    // States we care about:
    //
    // - Mouse up + anchor
    if input.mouse_state.position.is_none() || !input.mouse_state.left_down() {
        remove_anchor_if_exists(world, physics_system, command_buffer);
        return;
    }

    let mouse_in_screen = input.mouse_state.position.unwrap();

    // - Mouse down + no anchor
    let mut query = world.query::<(&BodyId, &Anchor)>();
    let Some((_, (anchor_body_id, _))) = query.iter().next() else {
        create_anchor(world, physics_system, command_buffer);
        return;
    };

    // - Mouse down + anchor
    move_anchor(
        mouse_in_screen,
        camera,
        world,
        *anchor_body_id,
        physics_system,
    );
}

fn move_anchor(
    mouse_in_screen: glam::Vec2,
    camera: &Camera,
    world: &hecs::World,
    body_id: BodyId,
    physics_system: &mut PhysicsSystem,
) {
    let body_interface = physics_system.body_interface();

    let mut query = world.query::<&Hovered>();
    let Some((_, hovered)) = query.iter().next() else {
        // Nothing is hovered, nothing to do.
        return;
    };

    let ray = camera.mouse_to_ray(mouse_in_screen);
    let new_anchor_position = ray.origin + ray.direction * (hovered.ray_fraction * 100.);
    println!("Anchor position: {new_anchor_position:?}");

    body_interface.set_position(body_id, new_anchor_position);
}

fn create_anchor(
    world: &hecs::World,
    physics_system: &mut PhysicsSystem,
    command_buffer: &mut hecs::CommandBuffer,
) {
    // First, find out what the position and ray fraction was for the hovered object
    let mut query = world.query::<(&Hovered, &Transform, &BodyId)>();
    let Some((_, (_, hovered_transform, hovered_body_id))) = query.iter().next() else {
        // Nothing is hovered, nothing to do.
        return;
    };

    let body_interface = physics_system.body_interface();

    // Build a sphere for an anchor
    let sphere_shape = create_sphere(&JPC_SphereShapeSettings {
        Radius: 0.1,
        ..Default::default()
    })
    .unwrap();

    let sphere = unsafe {
        body_interface
            .create_body(&JPC_BodyCreationSettings {
                Position: hovered_transform.position.to_jpc(),
                MotionType: JPC_MOTION_TYPE_STATIC,
                ObjectLayer: OL_NON_MOVING,
                Shape: sphere_shape,
                ..Default::default()
            })
            .unwrap()
    };

    let anchor_body_id = sphere.id();

    body_interface.add_body(anchor_body_id, JPC_ACTIVATION_DONT_ACTIVATE);

    println!("Adding constraint..");
    let constraint = build_constraint(
        anchor_body_id,
        *hovered_body_id,
        hovered_transform.position,
        physics_system,
    );

    // Create a constraint between the hovered body and the anchor body
    //
    // TODO: explode?
    unsafe { physics_system.add_constraint(constraint.get().cast()) };
    println!("done!");

    println!("Creating anchor..");
    command_buffer.spawn((anchor_body_id, Anchor { constraint }));
}

fn remove_anchor_if_exists(
    world: &hecs::World,
    physics_system: &mut PhysicsSystem,
    command_buffer: &mut hecs::CommandBuffer,
) {
    let mut query = world.query::<(&BodyId, &Anchor)>();
    let Some((entity, (body_id, anchor))) = query.iter().next() else {
        // No anchor exists
        return;
    };

    println!("Removing constraint..");
    unsafe { physics_system.remove_constraint(anchor.constraint.get().cast()) };

    println!("Removing body..");
    physics_system.body_interface().remove_body(*body_id);

    command_buffer.despawn(entity);
}

pub struct Anchor {
    constraint: rolt::Ref<JPC_DistanceConstraint>,
}

pub fn build_constraint(
    body_id_a: BodyId,
    body_id_b: BodyId,
    hovered_position: RVec3,
    physics_system: &mut PhysicsSystem,
) -> rolt::Ref<JPC_DistanceConstraint> {
    let physics_system_raw = physics_system.raw();
    let lock_interface = unsafe { JPC_PhysicsSystem_GetBodyLockInterface(physics_system_raw) };

    let body_a_lock = unsafe { JPC_BodyLockWrite_new(lock_interface, body_id_a.raw()) };
    let body_a = unsafe { JPC_BodyLockWrite_GetBody(body_a_lock) };

    let body_b_lock = unsafe { JPC_BodyLockWrite_new(lock_interface, body_id_b.raw()) };
    let body_b = unsafe { JPC_BodyLockWrite_GetBody(body_b_lock) };

    let mut constraint_settings: JPC_DistanceConstraintSettings = unsafe { std::mem::zeroed() };
    unsafe { JPC_DistanceConstraintSettings_default(&mut constraint_settings) };

    constraint_settings.Point1 = hovered_position.to_jpc();
    constraint_settings.Point2 = hovered_position.to_jpc();
    constraint_settings
        .LimitsSpringSettings
        .FrequencyOrStiffness = 2.0;
    constraint_settings.LimitsSpringSettings.Damping = 1.0;

    let distance_constraint =
        unsafe { JPC_DistanceConstraintSettings_Create(&constraint_settings, body_a, body_b) };

    let distance_constraint_ref = unsafe { rolt::Ref::from_active(distance_constraint) };

    unsafe { JPC_BodyLockWrite_delete(body_a_lock) };
    unsafe { JPC_BodyLockWrite_delete(body_b_lock) };

    distance_constraint_ref
}
