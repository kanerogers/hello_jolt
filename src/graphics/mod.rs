use crate::{
    camera::Camera,
    graphics::{
        debug_line_renderer::{DebugLine, DebugLineRenderer},
        gltf_renderer::GLTFRenderer,
        yakui_renderer::{YakuiRenderer, ctx},
    },
    simulation::Simulation,
};
use lazy_vulkan::{LazyVulkan, StateFamily, ash::vk};
use shader_slang::{self as slang};
use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};
use yakui_vulkan::YakuiVulkan;

pub mod debug_line_renderer;
pub mod gltf_renderer;
pub mod yakui_renderer;

pub struct RenderStateFamily;

impl StateFamily for RenderStateFamily {
    type For<'s> = RenderState<'s>;
}

pub struct RenderState<'a> {
    pub camera: &'a Camera,
    pub simulation: &'a Simulation,
    pub yak: &'a yakui::Yakui,
    pub yakui_vulkan: Rc<RefCell<YakuiVulkan>>,
    pub debug_lines: &'a [DebugLine],
}

pub fn init(
    window: &winit::window::Window,
    yak: &mut yakui::Yakui,
) -> (LazyVulkan<RenderStateFamily>, YakuiVulkan) {
    let mut lazy_vulkan = LazyVulkan::from_window(window);

    // lines
    let debug_line_renderer = DebugLineRenderer::new(&mut lazy_vulkan.renderer);
    lazy_vulkan.add_sub_renderer(Box::new(debug_line_renderer));

    // glTF
    let gltf_renderer = GLTFRenderer::new(&mut lazy_vulkan.renderer);
    lazy_vulkan.add_sub_renderer(Box::new(gltf_renderer));

    // Yakui stuff
    let yakui_vulkan_context = ctx(&lazy_vulkan.context);
    let mut yakui_vulkan = YakuiVulkan::new(
        &ctx(&lazy_vulkan.context),
        yakui_vulkan::Options {
            dynamic_rendering_format: Some(lazy_vulkan.renderer.get_drawable_format()),
            render_pass: vk::RenderPass::null(),
            subpass: 0,
        },
    );

    yakui_vulkan.set_paint_limits(&yakui_vulkan_context, yak);
    yakui_vulkan.transfers_submitted();

    let yakui_renderer = YakuiRenderer::new(lazy_vulkan.context.clone());
    lazy_vulkan.add_sub_renderer(Box::new(yakui_renderer));

    (lazy_vulkan, yakui_vulkan)
}

pub fn build_shaders() {
    println!("Rebuilding Slang shaders!");
    let global_session = slang::GlobalSession::new().unwrap();

    let search_path = std::ffi::CString::new("shaders/").unwrap();

    // All compiler options are available through this builder.
    let session_options = slang::CompilerOptions::default()
        .optimization(slang::OptimizationLevel::High)
        // .optimization(slang::OptimizationLevel::None)
        .debug_information(slang::DebugInfoLevel::Maximal)
        .matrix_layout_column(true);

    let target_desc = slang::TargetDesc::default()
        .format(slang::CompileTarget::Spirv)
        .profile(global_session.find_profile("glsl_460"));

    let targets = [target_desc];
    let search_paths = [search_path.as_ptr()];

    let session_desc = slang::SessionDesc::default()
        .targets(&targets)
        .search_paths(&search_paths)
        .options(&session_options);

    let session = global_session.create_session(&session_desc).unwrap();

    compile_shader(
        "gltf",
        &[("vs_main", "gltf.vert"), ("fs_main", "gltf.frag")],
        &session,
    );

    compile_shader(
        "line",
        &[("vs_main", "line.vert"), ("fs_main", "line.frag")],
        &session,
    );
}

fn compile_shader(file_name: &str, modules: &[(&str, &str)], session: &shader_slang::Session) {
    let module = session
        .load_module(&format!("shaders/{file_name}.slang"))
        .unwrap();

    for (entry_point_name, output_file_name) in modules {
        let entry_point = module.find_entry_point_by_name(entry_point_name).unwrap();

        let program = session
            .create_composite_component_type(&[module.clone().into(), entry_point.into()])
            .unwrap();

        let linked_program = program.link().unwrap();

        let shader_bytecode = linked_program.entry_point_code(0, 0).unwrap();
        std::fs::write(
            format!("shaders/{output_file_name}.spv"),
            shader_bytecode.as_slice(),
        )
        .unwrap();
    }
}

pub fn watch_shaders() {
    build_shaders();
    std::thread::spawn(|| {
        println!("Shader watcher thread spawned!");
        for file_name in ["shaders/gltf.slang"] {
            let mut last_modified = get_last_modified(file_name);
            loop {
                let new_last_modified = get_last_modified(file_name);
                if new_last_modified.duration_since(last_modified) < Duration::from_millis(100) {
                    std::thread::sleep(Duration::from_secs(1));
                    continue;
                }

                println!("Shaders updated!");

                build_shaders();
                last_modified = new_last_modified;
            }
        }
    });
}

pub fn get_last_modified(path: &str) -> Instant {
    let metadata = std::fs::metadata(path).unwrap();
    let modified = metadata.modified().unwrap();
    let duration_since = modified.elapsed().unwrap();
    Instant::now() - duration_since
}
