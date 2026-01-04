use rolt::{ObjectLayer, ObjectLayerFilter, PhysicsSystem};

use crate::{
    camera::Camera,
    input::Input,
    simulation::{components::Hovered, physics_helpers::OL_MOVING},
};

struct MovingFilter;

impl ObjectLayerFilter for MovingFilter {
    fn should_collide(&self, layer: ObjectLayer) -> bool {
        layer.raw() == OL_MOVING
    }
}

pub fn add_hovered_system(
    input: &Input,
    camera: &Camera,
    physics_system: &mut PhysicsSystem,
    command_buffer: &mut hecs::CommandBuffer,
    world: &hecs::World,
) {
    if input.mouse_state.left_down() {
        return;
    }

    // Next, perform a raycast to see if we're hovering over something
    let narrow_phase = physics_system.narrow_phase_query();
    let Some(mouse_in_screen) = input.mouse_state.position else {
        remove_hovered(world, command_buffer);
        return;
    };
    let ray = camera.mouse_to_ray(mouse_in_screen);

    let Some(result) = narrow_phase.cast_ray(rolt::RayCastArgs {
        ray: rolt::RRayCast {
            origin: ray.origin,
            direction: ray.direction * 100.0,
        },
        broad_phase_layer_filter: None,
        object_layer_filter: Some(MovingFilter.into()),
        body_filter: None,
        shape_filter: None,
    }) else {
        remove_hovered(world, command_buffer);
        return;
    };

    // Check to see if there's a hovered entity already
    let mut query = world.query::<&Hovered>();
    if query.iter().next().is_some() {
        // Nope!
        return;
    }

    // Create an entity for the hovered object
    let user_data = physics_system.body_interface().user_data(result.body_id);
    let entity = hecs::Entity::from_bits(user_data).unwrap();
    command_buffer.insert_one(
        entity,
        Hovered {
            ray_fraction: result.fraction,
        },
    );
}

fn remove_hovered(world: &hecs::World, command_buffer: &mut hecs::CommandBuffer) {
    for (entity, _) in world.query::<&Hovered>().iter() {
        command_buffer.remove_one::<Hovered>(entity);
    }
}
