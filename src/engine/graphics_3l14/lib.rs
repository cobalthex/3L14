extern crate core;

pub mod render_passes;
pub mod colors;
pub use colors::Rgba;

pub mod renderer;
pub use renderer::*;
pub mod view;
pub mod windows;
pub mod assets;
pub mod pipeline_cache;
pub mod pipeline_sorter;
pub mod uniforms_pool;
pub mod debug_draw;
pub mod camera;
pub mod dynamic_geo;
pub mod vertex_formats;
pub mod skeleton_poser;
pub mod material_classes;
pub mod passes;
pub mod map_render;

nab_3l14::embed_codegen!();