use lazy_vulkan::{
    Allocator, BufferAllocation, Pipeline, PipelineOptions, Renderer, SubRenderer, ash::vk,
};

use crate::graphics::{RenderState, RenderStateFamily};

pub struct DebugLineRenderer {
    pub pipeline: Pipeline,
    pub line_buffer: BufferAllocation<LineVertex>,
}

impl DebugLineRenderer {
    pub fn new(renderer: &mut Renderer<RenderStateFamily>) -> Self {
        let pipeline = renderer.create_pipeline_with_options::<LineRegisters>(
            "shaders/line.vert.spv",
            "shaders/line.frag.spv",
            PipelineOptions {
                cull_mode: vk::CullModeFlags::BACK,
                ..Default::default()
            },
        );

        let allocator = &mut renderer.allocator;
        let line_buffer = allocator.allocate_buffer(100_000, vk::BufferUsageFlags::STORAGE_BUFFER);

        Self {
            pipeline,
            line_buffer,
        }
    }
}

impl<'a> SubRenderer<'a> for DebugLineRenderer {
    type State = RenderState<'a>;

    fn label(&self) -> &'static str {
        "Debug Line Renderer"
    }

    fn stage_transfers(
        &mut self,
        state: &Self::State,
        allocator: &mut Allocator,
        _: &mut lazy_vulkan::ImageManager,
    ) {
        self.line_buffer.clear();

        println!("THEM LINES THO");

        for line in state.debug_lines {
            println!("line {line:?}");
            self.line_buffer.append_one(
                &LineVertex {
                    position: line.start.extend(1.),
                    colour: line.colour,
                },
                allocator,
            );

            self.line_buffer.append_one(
                &LineVertex {
                    position: line.end.extend(1.),
                    colour: line.colour,
                },
                allocator,
            );
            println!("lines {}", self.line_buffer.len());
        }
    }

    fn draw_layer(
        &mut self,
        state: &Self::State,
        context: &lazy_vulkan::Context,
        params: lazy_vulkan::DrawParams,
    ) {
        let device = &context.device;
        let command_buffer = context.draw_command_buffer;

        unsafe {
            let render_area = params.drawable.extent;
            context.cmd_begin_rendering(
                command_buffer,
                &vk::RenderingInfo::default()
                    .render_area(render_area.into())
                    .layer_count(1)
                    .color_attachments(&[vk::RenderingAttachmentInfo::default()
                        .image_view(params.drawable.view)
                        .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
                        .load_op(vk::AttachmentLoadOp::LOAD)
                        .store_op(vk::AttachmentStoreOp::STORE)]),
            );

            // Set the dynamic state
            device.cmd_set_scissor(command_buffer, 0, &[render_area.into()]);
            device.cmd_set_viewport(
                command_buffer,
                0,
                &[vk::Viewport::default()
                    .width(render_area.width as _)
                    .height(render_area.height as _)
                    .max_depth(1.)],
            );

            self.begin_rendering(context, &self.pipeline);

            self.pipeline.update_registers(&LineRegisters {
                line_buffer: self.line_buffer.device_address,
                ndc_from_world: state.camera.ndc_from_world(),
            });

            println!("gonna draw {} lines", self.line_buffer.len());
            device.cmd_draw(command_buffer, self.line_buffer.len() as _, 1, 0, 0);

            context.cmd_end_rendering(command_buffer);
        };
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct LineRegisters {
    pub line_buffer: vk::DeviceAddress,
    pub ndc_from_world: glam::Mat4,
}

unsafe impl bytemuck::Pod for LineRegisters {}
unsafe impl bytemuck::Zeroable for LineRegisters {}

#[derive(Debug, Clone, Copy)]
pub struct DebugLine {
    pub start: glam::Vec3,
    pub end: glam::Vec3,
    pub colour: glam::Vec4,
}

impl DebugLine {
    pub fn new(start: glam::Vec3, end: glam::Vec3, colour: glam::Vec4) -> Self {
        Self { start, end, colour }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct LineVertex {
    pub position: glam::Vec4,
    pub colour: glam::Vec4,
}

unsafe impl bytemuck::Pod for LineVertex {}
unsafe impl bytemuck::Zeroable for LineVertex {}
