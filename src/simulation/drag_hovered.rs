use hecs::With;
use rolt::{BodyId, PhysicsSystem};

use crate::{
    input::Input,
    simulation::components::{Hovered, Transform},
};

pub fn drag_hovered_system(
    world: &hecs::World,
    physics_system: &mut PhysicsSystem,
    command_buffer: &mut hecs::CommandBuffer,
    input: &Input,
) {
    // States we care about:
    //
    // - Mouse up + anchor
    if input.mouse_state.position.is_none() && !input.mouse_state.left_down() {
        remove_anchor_if_exists(world, physics_system, command_buffer);
    }

    let mouse_in_screen = input.mouse_state.position.unwrap();

    // - Mouse down + no anchor
    let mut query = world.query::<With<&BodyId, &Anchor>>();
    let Some((_, body_id)) = query.iter().next() else {
        create_anchor(world, physics_system, command_buffer);
        return;
    };

    // - Mouse down + anchor
    move_anchor(mouse_in_screen, *body_id, physics_system);
}

fn move_anchor(mouse_in_screen: glam::Vec2, body_id: BodyId, physics_system: &mut PhysicsSystem) {
    todo!()
}

fn create_anchor(
    world: &hecs::World,
    physics_system: &mut PhysicsSystem,
    command_buffer: &mut hecs::CommandBuffer,
) {
    todo!()
}

fn remove_anchor_if_exists(
    world: &hecs::World,
    physics_system: &mut PhysicsSystem,
    command_buffer: &mut hecs::CommandBuffer,
) {
    let mut query = world.query::<With<&BodyId, &Anchor>>();
    let Some((entity, body_id)) = query.iter().next() else {
        // No anchor exists
        return;
    };

    physics_system.body_interface().remove_body(*body_id);
    command_buffer.despawn(entity);
}

pub struct Anchor;
