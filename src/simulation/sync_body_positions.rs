use rolt::PhysicsSystem;

use crate::simulation::components::{self};

pub fn sync_body_positions_system(world: &hecs::World, physics_system: &PhysicsSystem) {
    let body_interface = physics_system.body_interface();

    for (_, (body_id, transform)) in world
        .query::<(&rolt::BodyId, &mut components::Transform)>()
        .iter()
    {
        transform.position = body_interface.position(*body_id);
        transform.rotation = body_interface.rotation(*body_id);
    }
}
