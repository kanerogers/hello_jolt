mod add_hovered;
pub mod components;
mod drag_hovered;
mod draw_physics_debug_lines;
mod physics_helpers;
mod sync_body_positions;

use crate::graphics::debug_line_renderer::DebugLine;
use crate::simulation::physics_helpers::{build_box, build_sphere, init_physics_system};
use crate::simulation::{
    add_hovered::add_hovered_system, drag_hovered::drag_hovered_system,
    draw_physics_debug_lines::draw_physics_debug_lines_system,
    sync_body_positions::sync_body_positions_system,
};
use crate::{camera::Camera, input::Input};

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
    pub temp_allocator: *mut joltc_sys::JPC_TempAllocatorImpl,
    pub job_system: *mut joltc_sys::JPC_JobSystemThreadPool,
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

        let temp_allocator = unsafe { joltc_sys::JPC_TempAllocatorImpl_new(10 * 1024 * 1024) };
        let job_system = unsafe {
            joltc_sys::JPC_JobSystemThreadPool_new2(
                joltc_sys::JPC_MAX_PHYSICS_JOBS as _,
                joltc_sys::JPC_MAX_PHYSICS_BARRIERS as _,
            )
        };

        let physics_system = init_physics_system();

        let body_interface = physics_system.body_interface();

        build_box(&mut world, &body_interface, glam::Vec3::ZERO);

        for i in 0..100 {
            build_sphere(
                &mut world,
                &body_interface,
                [i as f32 * 0.1, i as f32 * 3. + 5.1, 0.0],
            );
        }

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
        camera: &Camera,
        debug_lines: &mut Vec<DebugLine>,
        delta_time: f32,
    ) {
        if input.just_released(crate::input::Keys::C) {
            *self = Self::init();
        }

        self.t += delta_time;

        if input.just_released(crate::input::Keys::P) {
            self.simulation_state.toggle();
        }
        let mut command_buffer = hecs::CommandBuffer::new();

        add_hovered_system(
            input,
            camera,
            &mut self.physics_system,
            &mut command_buffer,
            &self.world,
        );

        match self.simulation_state {
            SimulationState::Paused => {}
            SimulationState::Running => unsafe {
                let collision_steps = 1;

                drag_hovered_system(
                    &self.world,
                    &mut self.physics_system,
                    &mut command_buffer,
                    input,
                    camera,
                );
                self.physics_system.update(
                    delta_time,
                    collision_steps,
                    self.temp_allocator,
                    self.job_system,
                )
            },
        }

        sync_body_positions_system(&mut self.world, &self.physics_system);
        draw_physics_debug_lines_system(&self.world, debug_lines);

        command_buffer.run_on(&mut self.world);
    }
}
