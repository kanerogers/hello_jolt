use crate::{
    graphics::debug_line_renderer::DebugLine,
    simulation::components::{Hovered, Transform},
};
use glam::Vec3;
use hecs::{With, World};
use rolt::BodyId;

pub fn draw_physics_debug_lines_system(world: &World, debug_lines: &mut Vec<DebugLine>) {
    draw_hovered(world, debug_lines);
    draw_all_bodies(world, debug_lines);
}

fn draw_all_bodies(world: &World, debug_lines: &mut Vec<DebugLine>) {
    for (_, transform) in world.query::<With<&Transform, &BodyId>>().iter() {
        debug_lines.push(DebugLine::new(
            transform.position,
            transform.position + transform.up() * 2.0,
            [0.1, 1.0, 0.0, 1.0].into(),
        ));

        debug_lines.push(DebugLine::new(
            transform.position,
            transform.position + transform.forward() * 2.0,
            [0.1, 0., 1.0, 1.0].into(),
        ));
    }
}

fn draw_hovered(world: &World, debug_lines: &mut Vec<DebugLine>) {
    let mut query = world.query::<hecs::With<&Transform, &Hovered>>();
    let Some((_, transform)) = query.iter().next() else {
        return;
    };
    let centre = transform.position;
    let rotation = transform.rotation;
    debug_lines.push(DebugLine::new(
        centre,
        centre + rotation * Vec3::X * 2.0,
        [1.0, 0.1, 0.1, 1.0].into(),
    ));
    debug_lines.push(DebugLine::new(
        centre,
        centre + rotation * Vec3::Y * 2.0,
        [0.1, 1.0, 0.1, 1.0].into(),
    ));
    debug_lines.push(DebugLine::new(
        centre,
        centre + rotation * Vec3::Z * 2.0,
        [0.1, 0.1, 1.0, 1.0].into(),
    ));
}
