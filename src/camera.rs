use crate::{
    GRID_SIZE,
    config::CONFIG,
    input::{Input, Keys},
    simulation::Simulation,
};
use dolly::{
    drivers::{Position, YawPitch},
    prelude::{Arm, LookAt, Smooth},
    rig::CameraRig,
};
use glam::{self, Affine3A, Mat4, Vec2, Vec3};

pub const MAX_CAMERA_HEIGHT: f32 = 100.;
pub const MIN_CAMERA_HEIGHT: f32 = 2.0;

#[derive(Debug)]
pub struct Camera {
    pub projection: Mat4,
    pub screen_size: Vec2,
    pub rig: CameraRig,
}

#[allow(unused)]
#[derive(Clone, Default, Debug, Copy)]
pub struct Ray {
    pub origin: glam::Vec3,
    pub direction: glam::Vec3,
}

impl Ray {
    #[allow(unused)]
    pub fn new(origin: glam::Vec3, direction: glam::Vec3) -> Self {
        Self { origin, direction }
    }
}

impl Camera {
    pub fn new(window: &winit::window::Window) -> Self {
        let rig = dolly::rig::CameraRig::builder()
            .with(Position::new([0., 0., 0.]))
            .with(YawPitch::new().pitch_degrees(-45.0))
            .with(Arm::new(Vec3::Z * 10.0))
            .with(LookAt::new(Vec3::ZERO))
            .build();

        // Create an empty camera
        let mut camera = Self {
            projection: Default::default(),
            screen_size: Default::default(),
            rig,
        };

        // Then pretend it's been resized!
        camera.resized(window.inner_size());

        // Now return it
        camera
    }

    pub fn ndc_from_world(&self) -> Mat4 {
        self.projection * self.view_from_world()
    }

    pub fn view_from_world(&self) -> Affine3A {
        self.transform().inverse()
    }

    pub fn transform(&self) -> glam::Affine3A {
        let (translation, rotation) = self.rig.final_transform.into_position_rotation();
        glam::Affine3A::from_scale_rotation_translation(glam::Vec3::ONE, rotation, translation)
    }

    #[allow(unused)]
    pub fn rotation(&self) -> glam::Quat {
        self.transform().to_scale_rotation_translation().1
    }

    #[allow(unused)]
    pub fn position(&self) -> glam::Vec3 {
        self.transform().translation.into()
    }

    pub fn resized(&mut self, window_size: winit::dpi::PhysicalSize<u32>) {
        let aspect_ratio = window_size.width as f32 / window_size.height as f32;
        let mut perspective =
            glam::Mat4::perspective_infinite_reverse_rh(60_f32.to_radians(), aspect_ratio, 0.01);

        // W U L K A N
        perspective.y_axis[1] *= -1.;
        self.projection = perspective;
        self.screen_size = [window_size.width as f32, window_size.height as f32].into();
    }

    #[allow(unused)]
    pub fn create_ray(&self, click_in_screen: glam::Vec2) -> Ray {
        let ray_in_world = self.screen_to_direction(click_in_screen);
        // sweet baby ray
        Ray::new(self.position(), ray_in_world)
    }

    pub fn screen_to_direction(&self, point_in_screen: glam::Vec2) -> glam::Vec3 {
        // Normalize the click position to NDC
        let ndc_x = (point_in_screen.x / self.screen_size.x - 0.5) * 2.0;
        let ndc_y = (point_in_screen.y / self.screen_size.y - 0.5) * 2.0;
        let click_in_clip = glam::Vec4::new(ndc_x, ndc_y, 1., 1.0);

        // Unproject the clip space coordinates to NDC space
        let view_from_clip = self.projection.inverse();
        let view_in_ndc = view_from_clip * click_in_clip;

        // Normalize the view space coordinates
        let direction_in_view = glam::Vec3::new(
            view_in_ndc.x / view_in_ndc.w,
            view_in_ndc.y / view_in_ndc.w,
            view_in_ndc.z / view_in_ndc.w,
        );

        // Transform the view space direction to world space
        return self
            .transform()
            .transform_vector3(direction_in_view)
            .normalize();
    }

    pub fn screen_to_world(&self, point_in_screen: glam::Vec2) -> Option<glam::Vec3> {
        // Get the ray from the camera through the mouse position
        let ray_origin: glam::Vec3 = self.rig.final_transform.position.into();
        let ray_direction = self.screen_to_direction(point_in_screen);

        // Calculate the intersection of the ray with the y=0 plane
        if ray_direction.y != 0.0 {
            let t = -ray_origin.y / ray_direction.y;
            // next thing you know
            if t >= 0.0 {
                // she hit the floor!
                return Some(ray_origin + ray_direction * t);
            }
        }

        None
    }

    #[allow(unused)]
    pub fn world_to_screen(&self, point_in_world: glam::Vec3) -> glam::Vec2 {
        // Invert the camera's transform to get the view matrix
        let view_matrix: glam::Mat4 = self.transform().inverse().into();

        // Transform from world space to view space
        let position_in_view = view_matrix * point_in_world.extend(1.0);

        // Transform from view space to clip space
        let position_in_clip = self.projection * position_in_view;

        // Perspective divide to get to NDC
        let ndc_x = position_in_clip.x / position_in_clip.w;
        let ndc_y = position_in_clip.y / position_in_clip.w;

        // Transform from NDC to screen coordinates
        let screen_x = (ndc_x * 0.5 + 0.5) * self.screen_size.x;
        let screen_y = (ndc_y * 0.5 + 0.5) * self.screen_size.y;

        glam::Vec2::new(screen_x, screen_y)
    }

    pub fn update(&mut self, input: &Input, dt: f32, simulation: &Simulation) {
        self.update_rig_from_input(input, dt, simulation);
        self.rig.update(dt);
    }

    #[allow(unused)]
    fn update_flycam_from_input(&mut self, input: &Input) {
        let dt = 1.0 / 60.0;
        let (translation, rotation) = self.rig.final_transform.into_position_rotation();
        let camera_transform =
            glam::Affine3A::from_scale_rotation_translation(glam::Vec3::ONE, rotation, translation);

        let forward = camera_transform.transform_vector3(glam::Vec3::Z);
        let right = camera_transform.transform_vector3(glam::Vec3::X);

        // Collect input
        let input_movement = Vec3::new(
            input.keys_as_axis(Keys::A, Keys::D),
            input.keys_as_axis(Keys::C, Keys::Space),
            input.keys_as_axis(Keys::W, Keys::S),
        )
        .normalize_or_zero();

        // Build
        let mut movement = forward * input_movement.z + right * input_movement.x;
        movement.y = input_movement.y;
        movement = movement.normalize_or_zero();

        let delta = movement * dt * CONFIG.shared_get().camera_zoom;
        let old = glam::Vec3::from(self.rig.driver_mut::<Position>().position);
        self.rig.driver_mut::<Position>().position = (old + delta).into();

        let yaw_delta = -input.mouse_state.motion.0 as f32;
        let pitch_delta = -input.mouse_state.motion.1 as f32;
        self.rig
            .driver_mut::<YawPitch>()
            .rotate_yaw_pitch(yaw_delta, pitch_delta);
    }

    fn update_rig_from_input(&mut self, input: &Input, dt: f32, simulation: &Simulation) {
        let config = CONFIG.shared_get();

        if input.mouse_state.middle_down() {
            let yaw_delta = -input.mouse_state.motion.0 as f32 * config.camera_move_speed * dt;
            let pitch_delta = -input.mouse_state.motion.1 as f32 * config.camera_look_speed * dt;

            self.rig
                .driver_mut::<YawPitch>()
                .rotate_yaw_pitch(yaw_delta, pitch_delta);
        }

        // Collect input
        let input_movement = Vec3::new(
            input.keys_as_axis(Keys::A, Keys::D),
            input.keys_as_axis(Keys::Ctrl, Keys::Space),
            input.keys_as_axis(Keys::W, Keys::S),
        )
        .normalize_or_zero();

        let camera_transform = self.transform();
        let forward = camera_transform.transform_vector3(glam::Vec3::Z);
        let right = camera_transform.transform_vector3(glam::Vec3::X);

        let mut movement = forward * input_movement.z + right * input_movement.x;
        movement.y = 0.;
        movement = movement.normalize_or_zero();

        let delta = movement * dt * config.camera_move_speed;
        let old = glam::Vec3::from(self.rig.driver_mut::<Position>().position);
        let mut new_position = old + delta;

        let max_extent = GRID_SIZE as f32 / 2.0;
        new_position.x = new_position.x.clamp(-max_extent, max_extent);
        new_position.z = new_position.z.clamp(-max_extent, max_extent);

        self.rig.driver_mut::<Position>().position = new_position.into();
        self.rig.driver_mut::<LookAt>().target = (new_position + Vec3::Y).into();

        // Collect zoom
        let arm_driver = self.rig.driver_mut::<Arm>();
        arm_driver.offset.z += input.camera_zoom * config.camera_zoom;
        arm_driver.offset.z = arm_driver
            .offset
            .z
            .clamp(MIN_CAMERA_HEIGHT, MAX_CAMERA_HEIGHT);
    }
}
