use std::collections::HashMap;

use crate::{
    graphics::{RenderState, RenderStateFamily},
    simulation::{Shape, Transform},
};
use bytemuck::{Pod, Zeroable};
use glam::{Affine3A, Quat, Vec3};
use lazy_vulkan::{BufferAllocation, Pipeline, PipelineOptions, Renderer, SubRenderer, ash::vk};
use lazy_vulkan_gltf::{LoadedAsset, Vertex};

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct GLTFRegisters {
    ndc_from_local: glam::Mat4,
    vertex_buffer: vk::DeviceAddress,
    material_buffer: vk::DeviceAddress,
}

unsafe impl Pod for GLTFRegisters {}
unsafe impl Zeroable for GLTFRegisters {}

pub struct GLTFRenderer {
    pipeline: Pipeline,
    vertex_buffer: BufferAllocation<Vertex>,
    index_buffer: BufferAllocation<u32>,
    assets: HashMap<String, LoadedAsset>,
}

impl GLTFRenderer {
    pub fn new(renderer: &mut Renderer<RenderStateFamily>) -> GLTFRenderer {
        let pipeline = renderer.create_pipeline_with_options::<GLTFRegisters>(
            "shaders/gltf.vert.spv",
            "shaders/gltf.frag.spv",
            PipelineOptions {
                cull_mode: vk::CullModeFlags::BACK,
                ..Default::default()
            },
        );

        let allocator = &mut renderer.allocator;
        let mut vertex_buffer =
            allocator.allocate_buffer(100_000, vk::BufferUsageFlags::STORAGE_BUFFER);
        let mut index_buffer = allocator.allocate_buffer(
            100_000,
            vk::BufferUsageFlags::STORAGE_BUFFER | vk::BufferUsageFlags::INDEX_BUFFER,
        );

        let assets = load_assets(renderer, &mut vertex_buffer, &mut index_buffer);

        GLTFRenderer {
            pipeline,
            index_buffer,
            vertex_buffer,
            assets,
        }
    }

    fn draw_asset(
        &self,
        state: &RenderState<'_>,
        context: &lazy_vulkan::Context,
        asset: &LoadedAsset,
        transform: glam::Affine3A,
    ) {
        for node in &asset.nodes {
            let mesh_id = usize::from(node.mesh_id);
            let mesh = &asset.meshes[mesh_id];

            let ndc_from_local = state.camera.ndc_from_world() * transform * node.transform;

            for primitive in &mesh.primitives {
                let registers = GLTFRegisters {
                    ndc_from_local,
                    vertex_buffer: self.vertex_buffer.device_address
                        + primitive.vertex_buffer_offset,
                    material_buffer: primitive.material,
                };

                let device = &context.device;
                let command_buffer = context.draw_command_buffer;

                unsafe {
                    self.pipeline.update_registers(&registers);
                    device.cmd_bind_index_buffer(
                        command_buffer,
                        self.index_buffer.handle,
                        primitive.index_buffer_offset,
                        vk::IndexType::UINT32,
                    );
                    device.cmd_draw_indexed(command_buffer, primitive.index_count, 1, 0, 0, 0);
                }
            }
        }
    }
}

fn load_assets(
    renderer: &mut Renderer<RenderStateFamily>,
    vertex_buffer: &mut BufferAllocation<Vertex>,
    index_buffer: &mut BufferAllocation<u32>,
) -> HashMap<String, LoadedAsset> {
    let mut assets = HashMap::new();

    for entry in std::fs::read_dir("models/").unwrap() {
        let entry = entry.unwrap();
        let file_name = entry.file_name();
        let file_name = file_name.to_str().unwrap();

        if !file_name.ends_with(".glb") {
            continue;
        }

        let name = file_name.split(".").next().unwrap().to_string();

        assets.insert(
            name,
            lazy_vulkan_gltf::load_asset(
                entry.path(),
                &mut renderer.allocator,
                &mut renderer.image_manager,
                index_buffer,
                vertex_buffer,
            )
            .unwrap(),
        );
    }

    assets
}

impl<'a> SubRenderer<'a> for GLTFRenderer {
    type State = RenderState<'a>;

    fn label(&self) -> &'static str {
        "Car Renderer"
    }

    fn draw_opaque(
        &mut self,
        state: &Self::State,
        context: &lazy_vulkan::Context,
        _: lazy_vulkan::DrawParams,
    ) {
        self.begin_rendering(context, &self.pipeline);

        let simulation = &state.simulation;
        for (_, (shape, transform)) in simulation.world.query::<(&Shape, &Transform)>().iter() {
            let asset = match shape {
                Shape::Box => self.assets.get("Box"),
                Shape::Sphere => self.assets.get("Sphere"),
            }
            .unwrap();

            self.draw_asset(state, context, asset, transform.to_affine());
        }
    }
}
