//! wgpu GPU backend (roadmap M7-93/94): renders the scene on the GPU via wgpu
//! (Vulkan / DX12 / Metal). Massive performance headroom over CPU rasterization.
//!
//! **Requires the `gpu` feature**:
//!
//! ```text
//! cargo run --release --features gpu --example gpu_demo
//! ```
//!
//! This module targets the **wgpu 22 API** (the version pinned in Cargo.toml).
//!
//! Architecture:
//! 1. Create a wgpu device + offscreen render target texture (RGBA8 + Depth32F)
//! 2. Convert scene meshes into GPU vertex/index buffers (one draw per object,
//!    each with its own diffuse texture bind group — with a 1x1 white fallback)
//! 3. Shade with a Blinn-Phong WGSL shader that mirrors `shader.rs` 1:1
//! 4. Copy the texture back to RAM and package it into a CPU [`Framebuffer`]
//!
//! Env overrides for backend-matrix testing (wgpu 22 doesn't apply these on
//! its own — see `backends_from_env`):
//!
//! ```text
//! WGPU_BACKEND    = vulkan | dx12 | gl | metal | all   (default: all)
//! WGPU_POWER_PREF = low | high | none                  (default: high)
//! WGPU_ADAPTER_NAME = <substring of the adapter name>  (default: none)
//! ```
//!
//! Engine → WebGPU convention bridges (each one verified against the code):
//! - **Depth range**: the engine's projection matrix follows the OpenGL
//!   convention (NDC z ∈ [-1, 1], see `Mat4::perspective`); WebGPU clips
//!   z ∈ [0, 1]. We remap the view-projection matrix at upload time
//!   (row 2' = (row 2 + row 3) * 0.5), otherwise the GPU would clip away the
//!   near half of the frustum and the scene would look sliced.
//! - **Y axis**: the CPU rasterizer uses a top-left framebuffer origin
//!   (`sy = (1 - ndc_y * 0.5 - 0.5) * h`), identical to WebGPU → no Y flip.
//! - **Matrices**: the engine stores `Mat4` row-major with `M·v` semantics;
//!   WGSL expects column-major, so the uniform upload transposes it.
//! - **Texture V**: `Texture::sample` uses the OpenGL convention (v = 0 is the
//!   BOTTOM row); wgpu textures start at the top row → the shader samples with
//!   `vec2(u, 1.0 - v)`. Verified equivalent at the wrap seam.
//! - **Texture math**: `base = texture(uv) * albedo` (== `Material::base_color`),
//!   repeat wrapping (== `u - u.floor()`), nearest/bilinear per material
//!   (== `FilterMode`), untextured materials sample a 1x1 white texture
//!   (== `Material::texture_sample` returning WHITE).
//! - **Culling (M7-97)**: `set_backface_culling` cambia entre tres pipelines
//!   (Off por defecto, cull Back con front CCW, cull Back con front CW). El
//!   winding correcto se valida en hardware: el modo cuya similitud con el
//!   software renderer coincida con el control (sin culling) es el bueno —
//!   el incorrecto borra el suelo (plano de una cara) y oscurece los objetos
//!   (se ven sus back faces con normales invertidas). El shadow pass nunca
//!   se cullé (paridad con la pasada Depth del CPU).
//! - **Lighting**: `Light::Directional::direction` is the direction light
//!   *travels* (L = -direction), point lights use the same `1/(1+(d/range)²)`
//!   attenuation as `shader.rs`, and specular uses per-material
//!   `specular.rgb` + `shininess` — all replicated exactly in WGSL.
//!
//! **Sombras inline (M7-95) y shadow pass GPU (M7-96)**: el mapa se puede
//! generar de dos formas — en CPU (`set_shadow_map`: textura R32Float, ya
//! que `write_texture` hacia Depth32Float está prohibido en wgpu 22) o
//! **100% en GPU** (`render_shadow_map_on_gpu`: textura Depth32Float con un
//! pipeline depth-only propio) para luces dinámicas. Ambas texturas se
//! ligan al MISMO layout porque wgpu acepta Depth32Float donde se declara
//! `Float { filterable: false }` (verificado en wgpu-core). `vs_shadow`
//! aplica el puente de profundidad en shader (z' = (z+w)·0.5) para que los
//! valores GPU caigan en la MISMA escala que el mapa CPU. El muestreo replica
//! `rasterizer::shadow_factor` al detalle: bounds-check NDC (fix del
//! "cuadrado gigante"), flip de Y, PCF con clamp y
//! `1 - (sombreados/total) * darkness`.
//!
//! Known limitations (removed incrementally in later roadmap phases):
//! - mipmaps are optional and generated on the CPU during upload; off by default
//! - optional bounded 4-tap oblique filtering (not hardware anisotropy)
//! - Independently created textures are distinct even if their pixels match;
//!   clone a texture to share its CPU pixels and GPU resource.
//! - no frustum culling (the GPU clips triangles anyway — perf only, not looks)

mod inner {
    use nova3d_core::texture::{FilterMode, Texture};
    use nova3d_math::Mat4;
    use nova3d_render::backend::Backend;
    use nova3d_render::framebuffer::Framebuffer;
    use nova3d_scene::camera::Camera;
    use nova3d_scene::scene::Scene;
    use std::collections::{HashMap, HashSet};
    use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
    use std::sync::{Arc, RwLock};
    use wgpu::util::DeviceExt;

    /// Offscreen color format. `Rgba8Unorm` (linear, no sRGB curve) keeps the
    /// output directly comparable to the software renderer, which writes its
    /// clamped linear colors straight into the framebuffer.
    const TARGET_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

    /// Number of lights supported by the shader (matches the uniform arrays).
    const MAX_LIGHTS: usize = 8;

    /// Modo de culling de back faces (fase M7-97). `Off` es el default (v1);
    /// los otros dos diferencian qué winding cuenta como "front". La validación
    /// real del winding se hace comparando contra el software renderer
    /// (ver gpu_demo: el modo cuya similitud coincida con el control es el
    /// correcto — el incorrecto borra el suelo y oscurece los objetos).
    /// Parámetros del pack de terror (M7-98). Orden de aplicación:
    /// vignette → scanlines → grain (por píxel) y al final aberración
    /// cromática (mezcla de canales de píxeles vecinos) — la misma cadena
    /// que aplica la referencia CPU del demo.
    #[derive(Clone, Copy, Debug)]
    pub struct GpuFxParams {
        /// Fuerza del vignette; 0.0 = off. La referencia CPU usa 0.35.
        pub vignette: f32,
        /// Offset de grain uniforme por frame en escala 0-255 (-30..30 típico).
        pub grain: f32,
        /// Desplazamiento de canales en píxeles; 0 = off. Típico: 2.
        pub chroma_shift: i32,
        /// Atenuar filas pares a 0.7 (efecto CRT).
        pub scanlines: bool,
    }

    impl GpuFxParams {
        /// El "look" de terror del showcase.
        pub fn terror() -> Self {
            Self {
                vignette: 0.35,
                grain: 0.0,
                chroma_shift: 2,
                scanlines: true,
            }
        }
    }

    #[repr(C)]
    // bytemuck genera `unsafe impl Pod` para este POD de vértices/uniforms;
    // el derive comprueba la ausencia de padding en tiempo de compilación.
    #[allow(unsafe_code)]
    #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
    pub struct GpuFxUniforms {
        pub params: [f32; 4],
        pub dims: [f32; 4],
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum GpuCullMode {
        /// Sin culling (seguro para cualquier winding).
        Off,
        /// Cull back faces asumiendo front = CCW (convención WebGPU/GL).
        BackCcw,
        /// Cull back faces asumiendo front = CW.
        BackCw,
    }

    pub struct GpuBackend {
        pub device: wgpu::Device,
        pub queue: wgpu::Queue,
        /// Adapter activo (para consultar capacidades de superficies).
        pub adapter: wgpu::Adapter,
        pub width: u32,
        pub height: u32,
        pub texture: wgpu::Texture,
        pub texture_view: wgpu::TextureView,
        pub depth_texture: wgpu::Texture,
        pub depth_view: wgpu::TextureView,
        pub uniform_buffer: wgpu::Buffer,
        pub bind_group_layout: wgpu::BindGroupLayout,
        /// Human-readable adapter description (name / backend / device type).
        pub adapter_info: String,
        /// Bilinear sampler (repeat wrap), for `FilterMode::Bilinear`.
        sampler_linear: wgpu::Sampler,
        /// Nearest sampler (repeat wrap), for `FilterMode::Nearest`.
        sampler_nearest: wgpu::Sampler,
        /// 1x1 white texture used when a material has no diffuse texture.
        white_view: wgpu::TextureView,
        /// Shared GPU texture views and bindings keyed by immutable content version.
        texture_cache: RwLock<TextureCache>,
        texture_uploads: AtomicU64,
        /// Layout del grupo 1: el shadow map (textura Depth32Float).
        shadow_layout: wgpu::BindGroupLayout,
        /// Estado de sombras: matriz de la luz + parámetros + bind group.
        shadow: RwLock<ShadowState>,
        /// Optional maps indexed to lights, independent of the legacy map.
        light_shadows: RwLock<Vec<(usize, ShadowState)>>,
        /// Separate opt-in cache; normal forced-render API remains unchanged.
        per_light_cache: RwLock<Option<GpuLightShadowCache>>,
        static_batch_epoch: AtomicU64,
        static_batch_builds: AtomicU64,
        /// Pipeline depth-only del shadow pass GPU (M7-96).
        shadow_pipeline: wgpu::RenderPipeline,
        /// Textura de salida del pass de efectos (M7-98, camino offscreen).
        fx_texture: wgpu::Texture,
        fx_view: wgpu::TextureView,
        fx_uniform_buffer: wgpu::Buffer,
        fx_layout: wgpu::BindGroupLayout,
        /// Pipelines de efectos por formato de salida (offscreen + superficies
        /// de ventana, Ronda 9). `Arc` porque wgpu 22 no implementa Clone.
        fx_pipeline_cache: RwLock<HashMap<wgpu::TextureFormat, Arc<wgpu::RenderPipeline>>>,
        /// Pipelines principales por formato de color target (offscreen
        /// Rgba8Unorm + formatos de superficie de ventana). El cache se llena
        /// bajo demanda la primera vez que se renderiza a un formato nuevo.
        pipeline_cache: RwLock<HashMap<wgpu::TextureFormat, MainPipelines>>,
        /// Modo de culling activo.
        cull: RwLock<GpuCullMode>,
        /// Draw calls del último frame (observabilidad/benchmark).
        draw_calls: AtomicU32,
        /// Lote estático (M1): vértices de objetos que no se mueven, subidos
        /// UNA vez con `set_static_scene`. `None` = todo se re-sube por frame.
        static_batch: RwLock<Option<Arc<StaticBatch>>>,
        /// Uniform (VP de la luz) del shadow pass GPU.
        shadow_uniform_buffer: wgpu::Buffer,
        shadow_uniform_bind_group: wgpu::BindGroup,
        /// Bind group dummy persistente (para clear_shadows).
        shadow_dummy_bg: Arc<wgpu::BindGroup>,
    }

    #[derive(Default)]
    struct TextureCache {
        mipmaps_enabled: bool,
        anisotropic_4x: bool,
        views: HashMap<u64, Arc<wgpu::TextureView>>,
        bindings: HashMap<(u64, FilterMode), Arc<wgpu::BindGroup>>,
    }

    /// Pipelines principales para UN formato de color target, en las tres
    /// variantes de culling (M7-97). Se cachean por formato en
    /// `GpuBackend::pipeline_cache`: el camino offscreen usa TARGET_FORMAT y
    /// una superficie de ventana usa el formato de su swapchain.
    struct MainPipelines {
        off: wgpu::RenderPipeline,
        ccw: wgpu::RenderPipeline,
        cw: wgpu::RenderPipeline,
    }

    #[repr(C)]
    // bytemuck genera `unsafe impl Pod` para este POD de vértices/uniforms;
    // el derive comprueba la ausencia de padding en tiempo de compilación.
    #[allow(unsafe_code)]
    #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
    pub struct GpuShadowUniforms {
        /// VP de la luz SIN puente (transpuesta a column-major al subir).
        pub light_vp: [[f32; 4]; 4],
    }

    /// Estado de sombras inline (fase M7-95). El shadow map lo genera el CPU
    /// (la misma pasada `RenderMode::Depth` que usa el software renderer) y la
    /// GPU lo muestrea en el fragment shader con la matemática EXACTA de
    /// `rasterizer::shadow_factor`.
    #[derive(Clone)]
    struct ShadowState {
        /// Matriz luz-view-projection del motor (row-major, NDC z ∈ [-1,1]).
        /// SIN el puente de profundidad: el shader hace su propio remapeo.
        light_vp: Mat4,
        bias: f32,
        darkness: f32,
        pcf: u32,
        width: u32,
        height: u32,
        bind_group: Arc<wgpu::BindGroup>,
        /// Textura del mapa (para readback y reutilización); None en el dummy.
        texture: Option<Arc<wgpu::Texture>>,
        /// ¿La textura la generó `render_shadow_map_on_gpu`? (se puede
        /// reutilizar entre frames si las dimensiones no cambian).
        gpu_owned: bool,
    }

    struct GpuLightShadowCache {
        geometry: nova3d_render::light_shadows::GeometrySnapshot,
        static_epoch: u64,
        entries: Vec<(usize, ShadowState)>,
    }

    impl ShadowState {
        /// Estado "sin sombras": identidad + mapa dummy 1x1 con valor 1.0
        /// (cualquier profundidad ≤ 1.0 + bias queda iluminada).
        fn disabled(bind_group: Arc<wgpu::BindGroup>) -> Self {
            Self {
                light_vp: Mat4::identity(),
                bias: 0.0,
                darkness: 0.0,
                pcf: 1,
                width: 1,
                height: 1,
                bind_group,
                texture: None,
                gpu_owned: false,
            }
        }
    }

    // ---- Vertex format (must match the WGSL VertexInput) ----
    /// 20 floats = 80 bytes, no padding.
    #[repr(C)]
    // bytemuck genera `unsafe impl Pod` para este POD de vértices/uniforms;
    // el derive comprueba la ausencia de padding en tiempo de compilación.
    #[allow(unsafe_code)]
    #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
    pub struct GpuVertex {
        pub position: [f32; 3],
        pub normal: [f32; 3],
        pub uv: [f32; 2],
        pub world_pos: [f32; 3],
        pub color: [f32; 4],
        /// specular.rgb (highlight tint) + shininess (Phong exponent).
        pub specular_shininess: [f32; 4],
        /// Effective camera-only offset; unused in the shadow shader.
        pub depth_bias: f32,
    }

    impl GpuVertex {
        pub fn desc() -> wgpu::VertexBufferLayout<'static> {
            wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<GpuVertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &[
                    wgpu::VertexAttribute {
                        offset: 0,
                        shader_location: 0,
                        format: wgpu::VertexFormat::Float32x3, // position
                    },
                    wgpu::VertexAttribute {
                        offset: 12,
                        shader_location: 1,
                        format: wgpu::VertexFormat::Float32x3, // normal
                    },
                    wgpu::VertexAttribute {
                        offset: 24,
                        shader_location: 2,
                        format: wgpu::VertexFormat::Float32x2, // uv
                    },
                    wgpu::VertexAttribute {
                        offset: 32,
                        shader_location: 3,
                        format: wgpu::VertexFormat::Float32x3, // world_pos
                    },
                    wgpu::VertexAttribute {
                        offset: 44,
                        shader_location: 4,
                        format: wgpu::VertexFormat::Float32x4, // albedo
                    },
                    wgpu::VertexAttribute {
                        offset: 60,
                        shader_location: 5,
                        format: wgpu::VertexFormat::Float32x4, // specular.rgb + shininess
                    },
                    wgpu::VertexAttribute {
                        offset: 76,
                        shader_location: 6,
                        format: wgpu::VertexFormat::Float32,
                    },
                ],
            }
        }
    }

    // ---- Uniforms (must match the WGSL Uniforms struct) ----
    #[repr(C)]
    // bytemuck genera `unsafe impl Pod` para este POD de vértices/uniforms;
    // el derive comprueba la ausencia de padding en tiempo de compilación.
    #[allow(unsafe_code)]
    #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
    pub struct GpuUniforms {
        pub view_proj: [[f32; 4]; 4],
        pub camera_pos: [f32; 4],
        /// xyz = direction (directional) or position (point), w = intensity.
        pub light_dirs: [[f32; 4]; MAX_LIGHTS],
        /// rgb = color, w = type (0 = ambient, 1 = directional, 2 = point).
        pub light_colors: [[f32; 4]; MAX_LIGHTS],
        /// Point: x = range. Spot: x = range, yzw = dirección (normalizada).
        pub light_params: [[f32; 4]; MAX_LIGHTS],
        /// Spot: x = cos(inner), y = cos(outer). (Padding zw.)
        pub light_params2: [[f32; 4]; MAX_LIGHTS],
        /// count + padding.
        pub light_count: [u32; 4],
        // ---- Sombras inline (M7-95) ----
        /// Luz-view-projection del motor (transpuesta a column-major al subir;
        /// SIN puente de profundidad — el shader replica shadow_factor).
        pub shadow_light_vp: [[f32; 4]; 4],
        /// x = bias, y = darkness, z = pcf, w = map_width.
        pub shadow_params: [f32; 4],
        /// x = map_height (yzw padding).
        pub shadow_params2: [f32; 4],
        pub shadow2_light_vp: [[f32; 4]; 4],
        pub shadow2_params: [f32; 4],
        pub shadow2_params2: [f32; 4],
        /// enabled, light index 0, light index 1, number of maps
        pub per_light: [u32; 4],
        /// x = snap in pixels, yz = actual render target dimensions.
        pub retro: [f32; 4],
        /// start, end, maximum opacity, enabled.
        pub fog: [f32; 4],
        /// fog RGB, orthographic flag.
        pub fog_color: [f32; 4],
        /// near, far; remaining components unused.
        pub fog_camera: [f32; 4],
    }

    // ---- WGSL Shader (mirrors src/shader.rs + src/material.rs) ----
    pub const SHADER: &str = r#"
struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) world_pos: vec3<f32>,
    @location(4) color: vec4<f32>,
    @location(5) specular_shininess: vec4<f32>,
    @location(6) depth_bias: f32,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) world_pos: vec3<f32>,
    @location(3) color: vec4<f32>,
    @location(4) specular_shininess: vec4<f32>,
};

struct Uniforms {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    light_dirs: array<vec4<f32>, 8>,   // xyz = dir|pos, w = intensidad
    light_colors: array<vec4<f32>, 8>, // rgb = color, w = tipo (0/1/2/3)
    light_params: array<vec4<f32>, 8>, // puntual: x=range · spot: x=range, yzw=dir
    light_params2: array<vec4<f32>, 8>, // spot: x=cos(inner), y=cos(outer)
    light_count: vec4<u32>,
    shadow_light_vp: mat4x4<f32>,      // luz VP (z ∈ [-1,1], sin puente)
    shadow_params: vec4<f32>,          // x=bias y=darkness z=pcf w=map_w
    shadow_params2: vec4<f32>,         // x=map_h
    shadow2_light_vp: mat4x4<f32>,
    shadow2_params: vec4<f32>,
    shadow2_params2: vec4<f32>,
    per_light: vec4<u32>,
    retro: vec4<f32>,                  // x=snap, yz=target dimensions
    fog: vec4<f32>,                    // start, end, opacity, enabled
    fog_color: vec4<f32>,              // rgb and orthographic flag
    fog_camera: vec4<f32>,             // near, far
};

@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var t_diffuse: texture_2d<f32>;
@group(0) @binding(2) var s_diffuse: sampler;
// Acepta R32Float (mapa CPU) y Depth32Float (mapa GPU): ambas se ligan
// como Float no filtrable y textureLoad devuelve el valor en .r.
@group(1) @binding(0) var t_shadow: texture_2d<f32>;
@group(2) @binding(0) var t_shadow2: texture_2d<f32>;

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = u.view_proj * vec4<f32>(in.position, 1.0);
    // WebGPU normalized clip depth is [0,w]. Camera bias intentionally also
    // changes near/far clipping; the separate shadow vertex shader ignores it.
    if (in.depth_bias != 0.0) {
        out.clip_position.z = out.clip_position.z + in.depth_bias * out.clip_position.w;
    }
    // GPU snaps original vertices before hardware clipping; CPU supports
    // both pre-clipping and post-clipping snapping.
    if (u.retro.x > 0.0 && out.clip_position.w > 0.000001) {
        let ndc = out.clip_position.xy / out.clip_position.w;
        let dims = u.retro.yz;
        let pixel = vec2<f32>((ndc.x * 0.5 + 0.5) * dims.x, (0.5 - ndc.y * 0.5) * dims.y);
        let grid = pixel / u.retro.x;
        // Rust f32::round rounds halves away from zero (WGSL round is ties-to-even).
        let snapped = sign(grid) * floor(abs(grid) + vec2<f32>(0.5)) * u.retro.x;
        let new_ndc = vec2<f32>(snapped.x / dims.x * 2.0 - 1.0, 1.0 - snapped.y / dims.y * 2.0);
        out.clip_position = vec4<f32>(new_ndc * out.clip_position.w, out.clip_position.zw);
    }
    out.normal = in.normal;
    out.uv = in.uv;
    out.world_pos = in.world_pos;
    out.color = in.color;
    out.specular_shininess = in.specular_shininess;
    return out;
}

// Muestreo del shadow map — réplica EXACTA de `shadow_factor()` en
// src/rasterizer.rs: mismo bounds-check NDC (fix del "cuadrado gigante"),
// mismo flip de Y, mismo PCF con clamp en los bordes y misma fórmula
// 1 - (sombreados/total) * darkness.
fn shadow_factor(world_pos: vec3<f32>) -> f32 {
    let clip = u.shadow_light_vp * vec4<f32>(world_pos, 1.0);
    if (clip.w <= 0.0) {
        return 1.0; // detrás de la luz — sin sombra
    }
    let iw = 1.0 / clip.w;
    let ndc_x = clip.x * iw;
    let ndc_y = clip.y * iw;
    let ndc_z = clip.z * iw;
    let frag_depth = ndc_z * 0.5 + 0.5;

    // Fuera del frustum de la luz — totalmente iluminado.
    if (ndc_x < -1.0 || ndc_x > 1.0 || ndc_y < -1.0 || ndc_y > 1.0 ||
        ndc_z < -1.0 || ndc_z > 1.0) {
        return 1.0;
    }

    let map_w = i32(u.shadow_params.w);
    let map_h = i32(u.shadow_params2.x);
    let su = i32((ndc_x * 0.5 + 0.5) * u.shadow_params.w);
    let sv = i32((1.0 - (ndc_y * 0.5 + 0.5)) * u.shadow_params2.x);

    // Doble chequeo de límites (paranoia, como el CPU).
    if (su < 0 || sv < 0 || su >= map_w || sv >= map_h) {
        return 1.0;
    }

    let half = i32(u.shadow_params.z) / 2;
    var shadowed: i32 = 0;
    var count: i32 = 0;
    for (var dy: i32 = -half; dy <= half; dy = dy + 1) {
        for (var dx: i32 = -half; dx <= half; dx = dx + 1) {
            let tx = clamp(su + dx, 0, map_w - 1);
            let ty = clamp(sv + dy, 0, map_h - 1);
            let sd = textureLoad(t_shadow, vec2<i32>(tx, ty), 0).r;
            if (frag_depth > sd + u.shadow_params.x) {
                shadowed = shadowed + 1;
            }
            count = count + 1;
        }
    }
    let factor = f32(shadowed) / f32(max(count, 1));
    return 1.0 - factor * u.shadow_params.y;
}

fn shadow_factor2(world_pos: vec3<f32>) -> f32 {
    let clip = u.shadow2_light_vp * vec4<f32>(world_pos, 1.0);
    if (clip.w <= 0.0) {
        return 1.0; // detrás de la luz — sin sombra
    }
    let iw = 1.0 / clip.w;
    let ndc_x = clip.x * iw;
    let ndc_y = clip.y * iw;
    let ndc_z = clip.z * iw;
    let frag_depth = ndc_z * 0.5 + 0.5;

    // Fuera del frustum de la luz — totalmente iluminado.
    if (ndc_x < -1.0 || ndc_x > 1.0 || ndc_y < -1.0 || ndc_y > 1.0 ||
        ndc_z < -1.0 || ndc_z > 1.0) {
        return 1.0;
    }

    let map_w = i32(u.shadow2_params.w);
    let map_h = i32(u.shadow2_params2.x);
    let su = i32((ndc_x * 0.5 + 0.5) * u.shadow2_params.w);
    let sv = i32((1.0 - (ndc_y * 0.5 + 0.5)) * u.shadow2_params2.x);

    // Doble chequeo de límites (paranoia, como el CPU).
    if (su < 0 || sv < 0 || su >= map_w || sv >= map_h) {
        return 1.0;
    }

    let half = i32(u.shadow2_params.z) / 2;
    var shadowed: i32 = 0;
    var count: i32 = 0;
    for (var dy: i32 = -half; dy <= half; dy = dy + 1) {
        for (var dx: i32 = -half; dx <= half; dx = dx + 1) {
            let tx = clamp(su + dx, 0, map_w - 1);
            let ty = clamp(sv + dy, 0, map_h - 1);
            let sd = textureLoad(t_shadow2, vec2<i32>(tx, ty), 0).r;
            if (frag_depth > sd + u.shadow2_params.x) {
                shadowed = shadowed + 1;
            }
            count = count + 1;
        }
    }
    let factor = f32(shadowed) / f32(max(count, 1));
    return 1.0 - factor * u.shadow2_params.y;
}

// Blinn-Phong — réplica exacta de `shade_lighting()` en src/shader.rs:
//  - base          = textura(uv) * albedo   (== `Material::base_color`)
//  - V invertida   = convención GL del motor (v=0 es la fila de abajo);
//                    wgpu empieza por arriba → se muestrea con 1-v
//  - direccional   : L = -direction (direction = hacia dónde VIAJA la luz)
//  - puntual       : L = normalize(pos - world), atten = 1/(1 + (d/range)^2)
//  - especular     : color * intensidad * material.specular * ndoth^shininess * atten
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    let v = normalize(u.camera_pos.xyz - in.world_pos);

    // base = textura * albedo (la textura blanca 1x1 equivale a "sin textura")
    let uv_flipped = vec2<f32>(in.uv.x, 1.0 - in.uv.y);
    // Derivatives are evaluated uniformly. Manual four-tap approximation keeps
    // the CPU/GPU algorithm comparable instead of relying on driver anisotropy.
    let uv_dx = dpdx(uv_flipped);
    let uv_dy = dpdy(uv_flipped);
    let dimensions = vec2<f32>(textureDimensions(t_diffuse));
    let rx = length(uv_dx * dimensions);
    let ry = length(uv_dy * dimensions);
    let major_len = max(rx, ry);
    let minor_len = min(rx, ry);
    let axis = select(uv_dy, uv_dx, rx >= ry);
    let lod = log2(max(max(minor_len, major_len * 0.25), 1.0));
    var tex = textureSample(t_diffuse, s_diffuse, uv_flipped);
    if (u.retro.w > 0.5 && major_len > 1.0 && major_len > minor_len * 1.25) {
        tex = (textureSampleLevel(t_diffuse, s_diffuse, uv_flipped + axis * -0.375, lod)
             + textureSampleLevel(t_diffuse, s_diffuse, uv_flipped + axis * -0.125, lod)
             + textureSampleLevel(t_diffuse, s_diffuse, uv_flipped + axis * 0.125, lod)
             + textureSampleLevel(t_diffuse, s_diffuse, uv_flipped + axis * 0.375, lod)) * 0.25;
    }
    let base = tex.rgb * in.color.rgb;

    var result = vec3<f32>(0.0, 0.0, 0.0);
    let count = u.light_count.x;
    let spec_color = in.specular_shininess.rgb;
    let shininess = in.specular_shininess.a;

    for (var i: u32 = 0u; i < count; i = i + 1u) {
        var visibility = 1.0;
        if (u.per_light.x != 0u && i == u.per_light.y) { visibility = shadow_factor(in.world_pos); }
        if (u.per_light.x != 0u && u.per_light.w > 1u && i == u.per_light.z) { visibility = shadow_factor2(in.world_pos); }
        let intensity = u.light_dirs[i].w * visibility;
        let light_color = u.light_colors[i].rgb;
        let light_type = u.light_colors[i].w;

        if (light_type < 0.5) {
            // Ambiental: base * color * intensidad
            result = result + base * light_color * intensity;
        } else if (light_type < 1.5) {
            // Direccional
            let l = normalize(-u.light_dirs[i].xyz);
            let ndotl = dot(n, l);
            if (ndotl > 0.0) {
                result = result + base * light_color * intensity * ndotl;
                if (shininess > 0.0) {
                    let h = normalize(l + v);
                    let ndoth = dot(n, h);
                    if (ndoth > 0.0) {
                        let spec = pow(ndoth, shininess);
                        result = result + light_color * intensity * spec_color * spec;
                    }
                }
            }
        } else if (light_type < 2.5) {
            // Puntual: light_dirs[i].xyz = posición de la luz
            let to_l = u.light_dirs[i].xyz - in.world_pos;
            let dist = length(to_l);
            if (dist > 1e-6) {
                let l = to_l / dist;
                let ndotl = dot(n, l);
                if (ndotl > 0.0) {
                    let range = max(u.light_params[i].x, 1e-6);
                    let atten = 1.0 / (1.0 + (dist / range) * (dist / range));
                    result = result + base * light_color * intensity * ndotl * atten;
                    if (shininess > 0.0) {
                        let h = normalize(l + v);
                        let ndoth = dot(n, h);
                        if (ndoth > 0.0) {
                            let spec = pow(ndoth, shininess);
                            result = result + light_color * intensity * spec_color * spec * atten;
                        }
                    }
                }
            }
        } else {
            // Spot (tipo 3): replica el Light::Spot de shader.rs.
            // light_params[i]  = [range, dir.x, dir.y, dir.z]
            // light_params2[i] = [cos(inner), cos(outer), 0, 0]
            let to_l = u.light_dirs[i].xyz - in.world_pos;
            let dist = length(to_l);
            if (dist > 1e-6) {
                let l = to_l / dist;
                let ndotl = dot(n, l);
                if (ndotl > 0.0) {
                    let axis = u.light_params[i].yzw;
                    let cos_a = dot(l, -axis);
                    let cos_inner = u.light_params2[i].x;
                    let cos_outer = u.light_params2[i].y;
                    if (cos_a > cos_outer) {
                        let cone = select(
                            (cos_a - cos_outer) / (cos_inner - cos_outer),
                            1.0,
                            cos_a >= cos_inner,
                        );
                        let atten = 1.0 / (1.0 + (dist / u.light_params[i].x) * (dist / u.light_params[i].x)) * cone;
                        result = result + base * light_color * intensity * ndotl * atten;
                        if (shininess > 0.0) {
                            let h = normalize(l + v);
                            let ndoth = dot(n, h);
                            if (ndoth > 0.0) {
                                let spec = pow(ndoth, shininess);
                                result = result + light_color * intensity * spec_color * spec * atten;
                            }
                        }
                    }
                }
            }
        }
    }

    // Sombra inline (M7-95): igual que el rasterizador CPU —
    // `lit * sh + lit * (1 - sh) * 0.3`: dims combined lighting, not per-light shadows.
    if (u.per_light.x == 0u) {
        let sh = shadow_factor(in.world_pos);
        if (sh < 1.0) {
            // Legacy combined-light shadow keeps its existing 30% floor.
            result = clamp(result, vec3<f32>(0.0), vec3<f32>(1.0));
            result = result * sh + result * (1.0 - sh) * 0.3;
        }
    }

    var rgb = clamp(result, vec3<f32>(0.0), vec3<f32>(1.0));
    if (u.fog.w > 0.5 && u.fog.z > 0.0) {
        // Fragment builtin position.z is actual window depth in [0,1], not
        // the synthetic 0.5 returned by the legacy CPU readback method.
        let depth = in.clip_position.z;
        let near = u.fog_camera.x;
        let far = u.fog_camera.y;
        var distance = near * far / (far - depth * (far - near));
        if (u.fog_color.w > 0.5) { distance = near + depth * (far - near); }
        let factor = clamp((distance - u.fog.x) / (u.fog.y - u.fog.x), 0.0, 1.0) * u.fog.z;
        // CPU's fog reads the already-quantized RGBA8 raster color.
        rgb = floor(rgb * 255.0 + vec3<f32>(0.5)) / 255.0;
        rgb = mix(rgb, u.fog_color.rgb, factor);
    }
    return vec4<f32>(rgb, 1.0);
}
"#;

    // ---- Shader del shadow pass (M7-96) ----
    // Módulo aparte para evitar colisiones de bindings con el shader principal:
    // aquí group(0) binding(0) es SOLO la VP de la luz. `vs_shadow` aplica el
    // puente de profundidad EN SHADER (z' = (z + w) * 0.5) para que los valores
    // del depth attachment caigan en la MISMA escala que el mapa CPU
    // (ndc_z*0.5+0.5) — así el muestreo no distingue el origen del mapa.
    pub const SHADOW_SHADER: &str = r#"
struct ShadowVertexInput {
    @location(0) position: vec3<f32>,
};

struct ShadowUniforms {
    light_vp: mat4x4<f32>, // sin puente — vs_shadow remapea z
};

@group(0) @binding(0) var<uniform> su: ShadowUniforms;

@vertex
fn vs_shadow(in: ShadowVertexInput) -> @builtin(position) vec4<f32> {
    let c = su.light_vp * vec4<f32>(in.position, 1.0);
    // Puente de profundidad: z' = (z + w) * 0.5 → depth ∈ [0,1] con la misma
    // escala que `ndc_z * 0.5 + 0.5` del mapa CPU.
    return vec4<f32>(c.xy, (c.z + c.w) * 0.5, c.w);
}
"#;

    // ---- Shader del pack de terror (M7-98) ----
    // Un solo fullscreen pass: vignette → scanlines → grain (por píxel) y
    // después aberración cromática (mezcla de canales de vecinos). Cada
    // efecto replica la matemática CPU: vignette de `postprocess::vignette`,
    // scanlines/grain/chroma de showcase_live (grain uniforme por frame).
    pub const FX_SHADER: &str = r#"
struct FxUniforms {
    // x=vignette_strength, y=grain (0-255), z=chroma_shift (px), w=scanlines
    params: vec4<f32>,
    // x=width, y=height, z=color bits (0=off), w=dither (0/1)
    dims: vec4<f32>,
};

@group(0) @binding(0) var<uniform> fx: FxUniforms;
@group(0) @binding(1) var t_scene: texture_2d<f32>;

// Triángulo fullscreen (3 vértices cubren el viewport).
@vertex
fn vs_full(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4<f32> {
    var pos = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    return vec4<f32>(pos[vi], 0.0, 1.0);
}

// Píxel procesado SIN croma: vignette → scanlines → grain (como el CPU).
fn proc(px: vec2<i32>) -> vec3<f32> {
    let c = textureLoad(t_scene, px, 0).rgb;

    // vignette: réplica de postprocess::vignette (distancia al centro).
    let dx = f32(px.x) / fx.dims.x * 2.0 - 1.0;
    let dy = f32(px.y) / fx.dims.y * 2.0 - 1.0;
    let f = max(1.0 - fx.params.x * (dx * dx + dy * dy), 0.0);
    var rgb = c * f;

    // scanlines: filas pares atenuadas a 0.7.
    if (fx.params.w > 0.5 && (px.y % 2) == 0) {
        rgb = rgb * 0.7;
    }

    // grain: offset uniforme por frame (como showcase_live), en escala 0-1.
    rgb = rgb + vec3<f32>(fx.params.y);

    return clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0));
}

@fragment
fn fs_full(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let px = vec2<i32>(i32(pos.x), i32(pos.y));
    let shift = i32(fx.params.z);
    let w = i32(fx.dims.x);

    // Chroma: R desde x-shift, B desde x+shift (con clamp en los bordes).
    let xr = clamp(px.x - shift, 0, w - 1);
    let xb = clamp(px.x + shift, 0, w - 1);
    let r = proc(vec2<i32>(xr, px.y)).r;
    let g = proc(px).g;
    let b = proc(vec2<i32>(xb, px.y)).b;

    var rgb = vec3<f32>(r, g, b);
    let bits = u32(fx.dims.z);
    if (bits > 0u) {
        var bayer = array<i32, 16>(0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5);
        let index = u32((px.y % 4) * 4 + (px.x % 4));
        var bias = 0;
        if (fx.dims.w > 0.5) { bias = bayer[index] - 8; }
        let levels = i32((1u << bits) - 1u);
        let source = vec3<i32>(floor(rgb * 255.0 + vec3<f32>(0.5)));
        let shifted = clamp(source + vec3<i32>(bias), vec3<i32>(0), vec3<i32>(255));
        let level = (shifted * levels + vec3<i32>(127)) / 255;
        let result = (level * 255 + vec3<i32>(levels / 2)) / levels;
        rgb = vec3<f32>(result) / 255.0;
    }
    return vec4<f32>(rgb, 1.0);
}
"#;

    /// Reads `WGPU_BACKEND` (vulkan|dx12|gl|metal|all). Default: all.
    fn backends_from_env() -> wgpu::Backends {
        let raw = std::env::var("WGPU_BACKEND")
            .unwrap_or_default()
            .to_lowercase();
        match raw.as_str() {
            "" | "all" => wgpu::Backends::all(),
            "vulkan" => wgpu::Backends::VULKAN,
            "dx12" | "d3d12" => wgpu::Backends::DX12,
            "gl" | "gles" | "opengl" => wgpu::Backends::GL,
            "metal" => wgpu::Backends::METAL,
            other => {
                eprintln!(
                    "[gpu] WARN: WGPU_BACKEND='{other}' no reconocido \
                     (usa vulkan|dx12|gl|metal|all); usando 'all'"
                );
                wgpu::Backends::all()
            }
        }
    }

    /// Reads `WGPU_POWER_PREF` (low|high|none). Default: high.
    fn power_pref_from_env() -> wgpu::PowerPreference {
        match std::env::var("WGPU_POWER_PREF")
            .unwrap_or_default()
            .to_lowercase()
            .as_str()
        {
            "low" => wgpu::PowerPreference::LowPower,
            "none" => wgpu::PowerPreference::None,
            _ => wgpu::PowerPreference::HighPerformance,
        }
    }

    /// Upload an engine [`Texture`] (RGBA8, row-major) as a GPU texture and
    /// return its view. `queue.write_texture` in wgpu 22 accepts non-256-aligned
    /// `bytes_per_row` (it repacks through a staging buffer internally).
    fn upload_diffuse_texture(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        tex: &Texture,
        mipmaps: bool,
    ) -> wgpu::TextureView {
        let size = wgpu::Extent3d {
            width: tex.width(),
            height: tex.height(),
            depth_or_array_layers: 1,
        };
        let levels = if mipmaps { tex.cached_mipmaps() } else { &[] };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Diffuse Texture"),
            size,
            mip_level_count: 1 + levels.len() as u32,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TARGET_FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (level, image) in std::iter::once(tex).chain(levels.iter()).enumerate() {
            let extent = wgpu::Extent3d {
                width: image.width(),
                height: image.height(),
                depth_or_array_layers: 1,
            };
            let bytes: &[u8] = bytemuck::cast_slice(image.pixels());
            queue.write_texture(
                wgpu::ImageCopyTexture {
                    texture: &texture,
                    mip_level: level as u32,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                bytes,
                wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(image.width() * 4),
                    rows_per_image: Some(image.height()),
                },
                extent,
            );
        }
        texture.create_view(&wgpu::TextureViewDescriptor::default())
    }

    /// Pipeline del pass de efectos para un formato de salida dado.
    fn create_fx_pipeline(
        device: &wgpu::Device,
        fx_layout: &wgpu::BindGroupLayout,
        format: wgpu::TextureFormat,
    ) -> wgpu::RenderPipeline {
        let fx_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Terror FX Shader"),
            source: wgpu::ShaderSource::Wgsl(FX_SHADER.into()),
        });
        let fx_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("FX Pipeline Layout"),
            bind_group_layouts: &[fx_layout],
            push_constant_ranges: &[],
        });
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("FX Pipeline"),
            layout: Some(&fx_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &fx_shader,
                entry_point: "vs_full",
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[], // triángulo fullscreen generado en el shader
            },
            fragment: Some(wgpu::FragmentState {
                module: &fx_shader,
                entry_point: "fs_full",
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        })
    }

    /// Agrupa rangos de dibujo consecutivos que comparten textura:
    /// (inicio, cantidad de índices, objeto representativo del grupo).
    /// Función pura — testeable sin GPU.
    fn draw_groups(scene: &Scene, draw_ranges: &[(u32, u32, usize)]) -> Vec<(u32, u32, usize)> {
        let same_binding = |a: usize, b: usize| {
            let first = &scene.objects[a].material;
            let second = &scene.objects[b].material;
            if first.filter != second.filter {
                return false;
            }
            match (&first.diffuse_texture, &second.diffuse_texture) {
                (None, None) => true,
                (Some(x), Some(y)) => x.revision() == y.revision(),
                _ => false,
            }
        };
        let mut groups = Vec::new();
        let mut i = 0;
        while i < draw_ranges.len() {
            let (start, _, obj_i) = draw_ranges[i];
            let mut count = 0u32;
            let mut j = i;
            // Fusiona mientras compartan textura (mismo bind group).
            while j < draw_ranges.len()
                && draw_ranges[j].0 == start + count
                && same_binding(draw_ranges[j].2, draw_ranges[i].2)
            {
                count += draw_ranges[j].1;
                j += 1;
            }
            groups.push((start, count, obj_i));
            i = j;
        }
        groups
    }

    /// Crea las tres variantes del pipeline principal para un formato de
    /// color target dado (offscreen o superficie de ventana).
    fn create_main_pipelines(
        device: &wgpu::Device,
        bind_group_layout: &wgpu::BindGroupLayout,
        shadow_layout: &wgpu::BindGroupLayout,
        format: wgpu::TextureFormat,
    ) -> MainPipelines {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Blinn-Phong Shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Pipeline Layout"),
            bind_group_layouts: &[bind_group_layout, shadow_layout, shadow_layout],
            push_constant_ranges: &[],
        });
        let make = |label: &str,
                    front: wgpu::FrontFace,
                    cull: Option<wgpu::Face>|
         -> wgpu::RenderPipeline {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: "vs_main",
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    buffers: &[GpuVertex::desc()],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: "fs_main",
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(wgpu::BlendState::REPLACE),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    front_face: front,
                    cull_mode: cull,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: true,
                    depth_compare: wgpu::CompareFunction::Less,
                    stencil: wgpu::StencilState::default(),
                    bias: wgpu::DepthBiasState::default(),
                }),
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            })
        };
        MainPipelines {
            off: make("Render Pipeline", wgpu::FrontFace::Ccw, None),
            ccw: make(
                "Render Pipeline (cull back, front CCW)",
                wgpu::FrontFace::Ccw,
                Some(wgpu::Face::Back),
            ),
            cw: make(
                "Render Pipeline (cull back, front CW)",
                wgpu::FrontFace::Cw,
                Some(wgpu::Face::Back),
            ),
        }
    }

    impl GpuBackend {
        pub fn new(width: u32, height: u32) -> Result<Self, String> {
            let (instance, backends) = Self::instance_from_env();
            let adapter = Self::request_adapter(&instance, backends, None)?;
            Self::assemble(adapter, width, height)
        }

        /// Constructor para ventanas (Ronda 7): elige un adapter que soporte
        /// la superficie. Usa la MISMA instancia que creó la superficie (los
        /// recursos de wgpu no cruzan instancias).
        pub fn new_with_surface(
            instance: &wgpu::Instance,
            surface: &wgpu::Surface<'_>,
            width: u32,
            height: u32,
        ) -> Result<Self, String> {
            let (_, backends) = Self::instance_from_env();
            let adapter = Self::request_adapter(instance, backends, Some(surface))?;
            Self::assemble(adapter, width, height)
        }

        /// Instancia con los overrides de entorno (`WGPU_BACKEND`, etc.).
        /// Públicco para que los demos creen la superficie de la ventana con
        /// la misma instancia que usará el backend.
        pub fn instance_from_env() -> (wgpu::Instance, wgpu::Backends) {
            let backends = backends_from_env();
            (
                wgpu::Instance::new(wgpu::InstanceDescriptor {
                    backends,
                    ..Default::default()
                }),
                backends,
            )
        }

        /// wgpu 22: `request_adapter` devuelve Option (no Result). Si hay
        /// filtro por nombre (WGPU_ADAPTER_NAME) enumeramos y elegimos por
        /// coincidencia (exigiendo soporte de la superficie si la hay); si no,
        /// selección automática por preferencia de energía.
        fn request_adapter(
            instance: &wgpu::Instance,
            backends: wgpu::Backends,
            surface: Option<&wgpu::Surface<'_>>,
        ) -> Result<wgpu::Adapter, String> {
            let power_pref = power_pref_from_env();
            if let Ok(want) = std::env::var("WGPU_ADAPTER_NAME") {
                let want = want.to_lowercase();
                let mut adapters = instance.enumerate_adapters(backends);
                if let Some(surface) = surface {
                    adapters.retain(|a| a.is_surface_supported(surface));
                }
                return adapters
                    .into_iter()
                    .find(|a| a.get_info().name.to_lowercase().contains(&want))
                    .ok_or_else(|| {
                        format!("Ningún adaptador coincide con WGPU_ADAPTER_NAME='{want}'")
                    });
            }
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: power_pref,
                compatible_surface: surface,
                force_fallback_adapter: false,
            }))
            .ok_or_else(|| {
                if surface.is_some() {
                    "No se encontró adaptador GPU compatible con la superficie de la \
                     ventana (Vulkan/DX12). Revisa tus drivers."
                        .to_string()
                } else {
                    "No se encontró adaptador GPU compatible (Vulkan/DX12/Metal). \
                     Revisa que tus drivers estén actualizados."
                        .to_string()
                }
            })
        }

        /// Parte común de ambos constructores: device + recursos + pipelines.
        fn assemble(adapter: wgpu::Adapter, width: u32, height: u32) -> Result<Self, String> {
            // wgpu 22: `get_info()` es síncrono.
            let info = adapter.get_info();
            let adapter_info = format!(
                "{} | {:?} | {:?}",
                info.name, info.backend, info.device_type
            );

            let (device, queue) = pollster::block_on(adapter.request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("Nova3D GPU"),
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                    memory_hints: wgpu::MemoryHints::default(),
                },
                None,
            ))
            .map_err(|e| format!("Device creation failed: {e}"))?;

            // Create bind group layout: uniforms + diffuse texture + sampler.
            let bind_group_layout =
                device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("Uniform + Texture Layout"),
                    entries: &[
                        wgpu::BindGroupLayoutEntry {
                            binding: 0,
                            visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Buffer {
                                ty: wgpu::BufferBindingType::Uniform,
                                has_dynamic_offset: false,
                                min_binding_size: None,
                            },
                            count: None,
                        },
                        wgpu::BindGroupLayoutEntry {
                            binding: 1,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Texture {
                                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                                view_dimension: wgpu::TextureViewDimension::D2,
                                multisampled: false,
                            },
                            count: None,
                        },
                        wgpu::BindGroupLayoutEntry {
                            binding: 2,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                            count: None,
                        },
                    ],
                });

            // Grupo 1: shadow map. sample_type Float NO filtrable: wgpu
            // acepta aquí tanto texturas R32Float (mapas subidos desde CPU vía
            // write_texture — escribir a Depth32Float está PROHIBIDO) como
            // texturas Depth32Float (mapas renderizados por el shadow pass
            // GPU). Verificado en wgpu-core 22 device/resource.rs:
            //   (Float{filterable:false}, Depth) => {}  // "also accept depth"
            let shadow_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Shadow Layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                }],
            });

            // Pipeline del shadow pass GPU (M7-96): depth-only, sin fragment
            // shader (solo escribe el depth attachment). Módulo aparte.
            let shadow_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("Shadow Depth Shader"),
                source: wgpu::ShaderSource::Wgsl(SHADOW_SHADER.into()),
            });
            let shadow_render_layout =
                device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("Shadow Render Layout"),
                    entries: &[wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::VERTEX,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    }],
                });
            let shadow_pipeline_layout =
                device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("Shadow Pipeline Layout"),
                    bind_group_layouts: &[&shadow_render_layout],
                    push_constant_ranges: &[],
                });
            let shadow_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Shadow Depth Pipeline"),
                layout: Some(&shadow_pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shadow_shader,
                    entry_point: "vs_shadow",
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    buffers: &[GpuVertex::desc()],
                },
                fragment: None, // depth-only: no hay color attachments
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: true,
                    depth_compare: wgpu::CompareFunction::Less,
                    stencil: wgpu::StencilState::default(),
                    bias: wgpu::DepthBiasState::default(),
                }),
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            });
            let shadow_uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Shadow Render Uniform"),
                size: std::mem::size_of::<GpuShadowUniforms>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let shadow_uniform_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Shadow Render Bind Group"),
                layout: &shadow_render_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: shadow_uniform_buffer.as_entire_binding(),
                }],
            });

            // Pipelines principales para el formato offscreen (Ronda 7: el
            // cache se completa bajo demanda con el formato de superficies).
            let mut pipeline_cache = HashMap::new();
            pipeline_cache.insert(
                TARGET_FORMAT,
                create_main_pipelines(&device, &bind_group_layout, &shadow_layout, TARGET_FORMAT),
            );

            // ---- Pack de terror (M7-98): fullscreen pass de efectos ----
            let fx_texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("FX Target"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: TARGET_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            let fx_view = fx_texture.create_view(&wgpu::TextureViewDescriptor::default());

            // (El shader y el layout del pipeline de FX los crea
            // `create_fx_pipeline` por formato — nada que hacer aquí.)
            let fx_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("FX Layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: false },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                ],
            });
            let fx_pipeline = Arc::new(create_fx_pipeline(&device, &fx_layout, TARGET_FORMAT));
            let mut fx_pipeline_cache = HashMap::new();
            fx_pipeline_cache.insert(TARGET_FORMAT, fx_pipeline);
            let fx_uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("FX Uniform"),
                size: std::mem::size_of::<GpuFxUniforms>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });

            // Create render target texture.
            // NOTA: TEXTURE_BINDING es necesario porque el pack de terror
            // (M7-98) SAMPLEA esta textura como entrada del pass de efectos.
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Render Target"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: TARGET_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::COPY_SRC
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });

            let texture_view = texture.create_view(&wgpu::TextureViewDescriptor::default());

            // Create depth texture.
            let depth_texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Depth Buffer"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth32Float,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });

            let depth_view = depth_texture.create_view(&wgpu::TextureViewDescriptor::default());

            // Create uniform buffer.
            let uniform_size = std::mem::size_of::<GpuUniforms>() as u64;
            let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Uniform Buffer"),
                size: uniform_size,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });

            // Samplers: repeat wrapping + nearest/bilinear, como `Texture::sample`.
            let sampler_common = |mag, min, mip| wgpu::SamplerDescriptor {
                label: None,
                address_mode_u: wgpu::AddressMode::Repeat,
                address_mode_v: wgpu::AddressMode::Repeat,
                address_mode_w: wgpu::AddressMode::Repeat,
                mag_filter: mag,
                min_filter: min,
                mipmap_filter: mip,
                ..Default::default()
            };
            let sampler_linear = device.create_sampler(&sampler_common(
                wgpu::FilterMode::Linear,
                wgpu::FilterMode::Linear,
                wgpu::FilterMode::Linear,
            ));
            let sampler_nearest = device.create_sampler(&sampler_common(
                wgpu::FilterMode::Nearest,
                wgpu::FilterMode::Nearest,
                wgpu::FilterMode::Nearest,
            ));

            // 1x1 white fallback texture (== `Material::texture_sample` → WHITE).
            let white_texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("White Fallback Texture"),
                size: wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: TARGET_FORMAT,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            queue.write_texture(
                wgpu::ImageCopyTexture {
                    texture: &white_texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &[255, 255, 255, 255],
                wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(4),
                    rows_per_image: Some(1),
                },
                wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
            );
            let white_view = white_texture.create_view(&wgpu::TextureViewDescriptor::default());

            // Shadow map dummy 1x1 con profundidad 1.0 (= "todo iluminado"):
            // cualquier frag_depth ≤ 1.0 + bias queda sin sombra, así que el
            // estado desactivado no necesita un flag en el shader. Se limpia a
            // 1.0 con una pasada vacía (sin write_texture → portable a todo
            // backend, sin flag downlevel de copias depth↔buffer).
            let shadow_dummy = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Shadow Dummy Texture"),
                size: wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth32Float,
                usage: wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            let shadow_dummy_view =
                shadow_dummy.create_view(&wgpu::TextureViewDescriptor::default());
            {
                let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("Shadow Dummy Clear"),
                });
                let _ = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Shadow Dummy Clear Pass"),
                    color_attachments: &[],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &shadow_dummy_view,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                queue.submit(Some(enc.finish()));
            }
            let shadow_dummy_bg = Arc::new(device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Shadow Dummy Bind Group"),
                layout: &shadow_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&shadow_dummy_view),
                }],
            }));

            Ok(Self {
                device,
                queue,
                adapter,
                width,
                height,
                texture,
                texture_view,
                depth_texture,
                depth_view,
                uniform_buffer,
                bind_group_layout,
                adapter_info,
                sampler_linear,
                sampler_nearest,
                white_view,
                texture_cache: RwLock::new(TextureCache::default()),
                texture_uploads: AtomicU64::new(0),
                shadow_layout,
                shadow: RwLock::new(ShadowState::disabled(Arc::clone(&shadow_dummy_bg))),
                light_shadows: RwLock::new(Vec::new()),
                per_light_cache: RwLock::new(None),
                static_batch_epoch: AtomicU64::new(0),
                static_batch_builds: AtomicU64::new(0),
                shadow_pipeline,
                fx_texture,
                fx_view,
                fx_uniform_buffer,
                fx_layout,
                fx_pipeline_cache: RwLock::new(fx_pipeline_cache),
                pipeline_cache: RwLock::new(pipeline_cache),
                cull: RwLock::new(GpuCullMode::Off),
                draw_calls: AtomicU32::new(0),
                static_batch: RwLock::new(None),
                shadow_uniform_buffer,
                shadow_uniform_bind_group,
                shadow_dummy_bg,
            })
        }

        /// Espera a que la GPU termine todo el trabajo encolado (para medir
        /// tiempos con precisión en benchmarks).
        pub fn wait_idle(&self) {
            self.device.poll(wgpu::Maintain::Wait);
        }

        /// Modo de culling del pipeline principal (fase M7-97). El shadow pass
        /// NO se cullé nunca — el software renderer genera el mapa sin culling
        /// y hay que mantener la paridad (culling ahí es una optimización
        /// futura con su propia validación).
        pub fn set_backface_culling(&self, mode: GpuCullMode) {
            *self.cull.write().unwrap() = mode;
        }

        /// Modo de culling activo (observabilidad).
        pub fn backface_culling(&self) -> GpuCullMode {
            *self.cull.read().unwrap()
        }

        /// Configura las sombras inline (fase M7-95): sube un shadow map f32
        /// (el MISMO que usa el software renderer) y sus parámetros de
        /// muestreo. Vuelve a llamar cuando la luz o la escena cambien.
        pub fn set_shadow_map(
            &self,
            map: &[f32],
            width: u32,
            height: u32,
            light_vp: Mat4,
            bias: f32,
            pcf: u32,
            darkness: f32,
        ) {
            assert_eq!(
                map.len(),
                (width * height) as usize,
                "set_shadow_map: el mapa no coincide con width×height"
            );
            let size = wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            };
            // R32Float (NO Depth32Float): `write_texture` hacia formatos
            // depth está prohibido en wgpu 22 — "Copying to textures with
            // format Depth32Float ... is forbidden". El layout del grupo 1 es
            // Float no filtrable, que acepta ambas texturas.
            let texture = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Shadow Map (CPU upload)"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::R32Float,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            self.queue.write_texture(
                wgpu::ImageCopyTexture {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                bytemuck::cast_slice(map),
                wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(width * 4),
                    rows_per_image: Some(height),
                },
                size,
            );
            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
            let bind_group = Arc::new(self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Shadow Bind Group"),
                layout: &self.shadow_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                }],
            }));
            *self.shadow.write().unwrap() = ShadowState {
                light_vp,
                bias,
                darkness,
                pcf,
                width,
                height,
                bind_group,
                texture: Some(Arc::new(texture)),
                gpu_owned: false,
            };
        }

        /// Upload up to two maps and associate each with a non-ambient light.
        /// Restores the legacy map after upload. Call again after lights or
        /// geometry move; serialize with rendering on this backend.
        pub fn set_per_light_shadows(
            &self,
            scene: &Scene,
            maps: &[nova3d_render::light_shadows::LightShadow],
        ) -> Result<(), &'static str> {
            nova3d_render::light_shadows::validate(scene, maps)?;
            let max = self.device.limits().max_texture_dimension_2d;
            if maps.iter().any(|m| m.width > max || m.height > max) {
                return Err("shadow map exceeds GPU texture limits");
            }
            let legacy = self.shadow.read().unwrap().clone();
            let mut result = Vec::with_capacity(maps.len());
            for m in maps {
                self.set_shadow_map(
                    &m.depth, m.width, m.height, m.light_vp, m.bias, m.pcf, m.darkness,
                );
                result.push((m.light_index, self.shadow.read().unwrap().clone()));
            }
            *self.shadow.write().unwrap() = legacy;
            *self.light_shadows.write().unwrap() = result;
            Ok(())
        }

        /// Build independent GPU depth maps from projection descriptors;
        /// no CPU map generation or depth upload is required.
        /// Reallocates maps on each call; no implicit update or 360-degree maps.
        /// Serialize this operation with all rendering on the backend.
        pub fn render_per_light_shadow_maps_on_gpu(
            &self,
            scene: &Scene,
            maps: &[nova3d_render::light_shadows::LightShadowSpec],
        ) -> Result<(), &'static str> {
            nova3d_render::light_shadows::validate_specs(scene, maps)?;
            let max = self.device.limits().max_texture_dimension_2d;
            if maps.iter().any(|m| m.width > max || m.height > max) {
                return Err("shadow map exceeds GPU texture limits");
            }
            let legacy = self.shadow.read().unwrap().clone();
            let mut result = Vec::with_capacity(maps.len());
            for m in maps {
                // Disable reuse to prevent the next pass overwriting the
                // texture retained by the previous light (or legacy map).
                *self.shadow.write().unwrap() =
                    ShadowState::disabled(Arc::clone(&self.shadow_dummy_bg));
                self.render_shadow_map_on_gpu(
                    scene, m.light_vp, m.width, m.height, m.bias, m.pcf, m.darkness,
                );
                result.push((m.light_index, self.shadow.read().unwrap().clone()));
            }
            *self.shadow.write().unwrap() = legacy;
            *self.light_shadows.write().unwrap() = result;
            Ok(())
        }

        /// Optional exact-invalidation GPU cache for up to two maps. Changed
        /// geometry refreshes both; changing one VP or map size refreshes only
        /// that map. Existing GPU-owned textures are reused on refresh when
        /// dimensions match. Call on every frame with the CURRENT projections;
        /// a camera must still follow its light. Geometry is compared exactly,
        /// at O(vertices + indices) time and snapshot memory per update.
        /// Serialize with all backend operations, including static batch edits.
        pub fn update_per_light_shadow_maps_cached(
            &self,
            scene: &Scene,
            specs: &[nova3d_render::light_shadows::LightShadowSpec],
        ) -> Result<nova3d_render::light_shadows::ShadowUpdateStats, &'static str> {
            use nova3d_render::light_shadows::{
                same_projection, GeometrySnapshot, ShadowUpdateStats,
            };
            nova3d_render::light_shadows::validate_specs(scene, specs)?;
            let max = self.device.limits().max_texture_dimension_2d;
            if specs.iter().any(|m| m.width > max || m.height > max) {
                return Err("shadow map exceeds GPU texture limits");
            }
            if specs.is_empty() {
                self.clear_per_light_shadows();
                return Ok(ShadowUpdateStats::default());
            }
            // Refresh validated static geometry before capturing the epoch so
            // a shadow map generated on this call does not immediately expire.
            self.static_for_scene(scene);
            let epoch = self.static_batch_epoch.load(Ordering::Relaxed);
            let mut guard = self.per_light_cache.write().unwrap();
            let previous = guard.take();
            let geometry_same = previous.as_ref().is_some_and(|c| c.geometry.matches(scene));
            let unchanged =
                geometry_same && previous.as_ref().is_some_and(|c| c.static_epoch == epoch);
            let (geometry, mut old) = match previous {
                Some(c) => (
                    if geometry_same {
                        c.geometry
                    } else {
                        GeometrySnapshot::capture(scene)
                    },
                    c.entries,
                ),
                None => (GeometrySnapshot::capture(scene), Vec::new()),
            };
            let legacy = self.shadow.read().unwrap().clone();
            let mut entries = Vec::with_capacity(specs.len());
            let mut stats = ShadowUpdateStats::default();
            for spec in specs {
                let previous = old
                    .iter()
                    .position(|(i, _)| *i == spec.light_index)
                    .map(|i| old.swap_remove(i).1);
                let can_skip = unchanged
                    && previous.as_ref().is_some_and(|s| {
                        s.width == spec.width
                            && s.height == spec.height
                            && same_projection(s.light_vp, spec.light_vp)
                    });
                let mut current = if can_skip {
                    stats.reused += 1;
                    previous.unwrap()
                } else {
                    stats.rendered += 1;
                    let can_reuse_texture = previous.as_ref().is_some_and(|s| {
                        s.gpu_owned
                            && s.width == spec.width
                            && s.height == spec.height
                            && s.texture.is_some()
                    });
                    if !can_reuse_texture {
                        stats.allocated += 1;
                    }
                    let seed = previous.unwrap_or_else(|| {
                        ShadowState::disabled(Arc::clone(&self.shadow_dummy_bg))
                    });
                    *self.shadow.write().unwrap() = seed;
                    self.render_shadow_map_on_gpu(
                        scene,
                        spec.light_vp,
                        spec.width,
                        spec.height,
                        spec.bias,
                        spec.pcf,
                        spec.darkness,
                    );
                    self.shadow.read().unwrap().clone()
                };
                current.bias = spec.bias;
                current.pcf = spec.pcf;
                current.darkness = spec.darkness;
                entries.push((spec.light_index, current));
            }
            *self.shadow.write().unwrap() = legacy;
            *self.light_shadows.write().unwrap() = entries.clone();
            *guard = Some(GpuLightShadowCache {
                geometry,
                static_epoch: epoch,
                entries,
            });
            Ok(stats)
        }

        /// Disable per-light maps; the earlier legacy map, if any, is restored.
        pub fn clear_per_light_shadows(&self) {
            self.light_shadows.write().unwrap().clear();
            *self.per_light_cache.write().unwrap() = None;
        }

        /// Fase M7-96: genera el shadow map ENTERAMENTE en la GPU con un
        /// pipeline depth-only y lo deja activo como mapa actual (el siguiente
        /// `render_scene` lo muestrea). Para luces dinámicas: se puede llamar
        /// cada frame. `light_vp` es la MISMA matriz (sin puente) que usaría el
        /// software renderer — el puente lo aplica `vs_shadow` en el shader.
        pub fn render_shadow_map_on_gpu(
            &self,
            scene: &Scene,
            light_vp: Mat4,
            width: u32,
            height: u32,
            bias: f32,
            pcf: u32,
            darkness: f32,
        ) {
            // 1) Uniform del shadow pass (transpuesta, sin puente).
            let m = light_vp.m;
            let uniforms = GpuShadowUniforms {
                light_vp: [
                    [m[0], m[4], m[8], m[12]],
                    [m[1], m[5], m[9], m[13]],
                    [m[2], m[6], m[10], m[14]],
                    [m[3], m[7], m[11], m[15]],
                ],
            };
            self.queue.write_buffer(
                &self.shadow_uniform_buffer,
                0,
                bytemuck::bytes_of(&uniforms),
            );

            // 2) Buffers de malla (el shadow pass no necesita texturas por
            //    objeto: un draw por lote). M1: reutiliza el lote estático.
            let (static_mesh, dynamic_from) = self.static_for_scene(scene);
            let dynamic = self.build_mesh_buffers_range(scene, dynamic_from, scene.objects.len());

            // 3) Textura depth: se REUTILIZA entre frames si las dimensiones
            //    coinciden y el mapa actual también lo generó la GPU.
            let (texture, view, bind_group) = {
                let current = self.shadow.read().unwrap();
                if current.gpu_owned && current.width == width && current.height == height {
                    let tex = Arc::clone(current.texture.as_ref().unwrap());
                    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
                    (tex, view, None)
                } else {
                    let tex = Arc::new(self.device.create_texture(&wgpu::TextureDescriptor {
                        label: Some("Shadow Map (GPU)"),
                        size: wgpu::Extent3d {
                            width,
                            height,
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: wgpu::TextureFormat::Depth32Float,
                        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                            | wgpu::TextureUsages::TEXTURE_BINDING
                            | wgpu::TextureUsages::COPY_SRC,
                        view_formats: &[],
                    }));
                    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
                    (tex, view, Some(())) // Some(()) = hay que crear bind group
                }
            };

            // 4) Pasada depth-only (clear a 1.0 = "sin geometría = iluminado",
            //    igual que el mapa CPU).
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("Shadow Depth Encoder"),
                });
            {
                let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Shadow Depth Pass"),
                    color_attachments: &[], // depth-only
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &view,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                rpass.set_pipeline(&self.shadow_pipeline);
                rpass.set_bind_group(0, &self.shadow_uniform_bind_group, &[]);
                if let Some(sm) = &static_mesh {
                    let total: u32 = sm.draw_ranges.iter().map(|r| r.1).sum();
                    if total > 0 {
                        rpass.set_vertex_buffer(0, sm.vertex_buffer.slice(..));
                        rpass
                            .set_index_buffer(sm.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                        rpass.draw_indexed(0..total, 0, 0..1);
                    }
                }
                let total_dyn: u32 = dynamic.draw_ranges.iter().map(|r| r.1).sum();
                if total_dyn > 0 {
                    rpass.set_vertex_buffer(0, dynamic.vertex_buffer.slice(..));
                    rpass.set_index_buffer(
                        dynamic.index_buffer.slice(..),
                        wgpu::IndexFormat::Uint32,
                    );
                    rpass.draw_indexed(0..total_dyn, 0, 0..1);
                }
            }
            self.queue.submit(Some(encoder.finish()));
            // Sin poll: el siguiente submit de render_scene respeta el orden
            // de la cola; el muestreo del mapa ocurre tras esta pasada.

            // 5) Activar el mapa recién renderizado.
            let bind_group = match bind_group {
                Some(()) => Arc::new(self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("Shadow Bind Group (GPU)"),
                    layout: &self.shadow_layout,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    }],
                })),
                None => Arc::clone(&self.shadow.read().unwrap().bind_group),
            };
            *self.shadow.write().unwrap() = ShadowState {
                light_vp,
                bias,
                darkness,
                pcf,
                width,
                height,
                bind_group,
                texture: Some(texture),
                gpu_owned: true,
            };
        }

        /// Lee el shadow map activo de vuelta a RAM (Vec<f32> en orden de
        /// filas). Solo para verificación/observabilidad — implica un stall.
        pub fn read_current_shadow_map(&self) -> Option<Vec<f32>> {
            let (tex, w, h) = {
                let s = self.shadow.read().unwrap();
                match &s.texture {
                    Some(t) => (Arc::clone(t), s.width, s.height),
                    None => return None,
                }
            };
            if w <= 1 {
                return None; // dummy — sombras desactivadas
            }
            let bytes_per_row = ((w * 4) + 255) & !255;
            let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Shadow Readback Buffer"),
                size: (bytes_per_row * h) as u64,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("Shadow Readback Encoder"),
                });
            encoder.copy_texture_to_buffer(
                wgpu::ImageCopyTexture {
                    texture: &tex,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::ImageCopyBuffer {
                    buffer: &buffer,
                    layout: wgpu::ImageDataLayout {
                        offset: 0,
                        bytes_per_row: Some(bytes_per_row),
                        rows_per_image: None,
                    },
                },
                wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
            );
            self.queue.submit(Some(encoder.finish()));

            let slice = buffer.slice(..);
            let (tx, rx) = std::sync::mpsc::channel();
            slice.map_async(wgpu::MapMode::Read, move |r| {
                let _ = tx.send(r);
            });
            self.device.poll(wgpu::Maintain::Wait);
            match rx.recv() {
                Ok(Ok(())) => {
                    let data = slice.get_mapped_range();
                    let stride = bytes_per_row as usize;
                    let row = (w as usize) * 4;
                    let mut out = Vec::with_capacity((w * h) as usize);
                    for y in 0..h as usize {
                        let bytes = &data[y * stride..y * stride + row];
                        let floats: &[f32] = bytemuck::cast_slice(bytes);
                        out.extend_from_slice(floats);
                    }
                    drop(data);
                    buffer.unmap();
                    Some(out)
                }
                _ => {
                    eprintln!("[gpu] WARN: fallo leyendo el shadow map");
                    None
                }
            }
        }

        /// Desactiva las sombras (vuelve al mapa dummy "todo iluminado").
        pub fn clear_shadows(&self) {
            self.clear_per_light_shadows();
            let dummy_bg = Arc::clone(&self.shadow_dummy_bg);
            *self.shadow.write().unwrap() = ShadowState::disabled(dummy_bg);
        }

        /// ¿Están las sombras activas? (observabilidad para los demos).
        pub fn shadows_enabled(&self) -> bool {
            !self.light_shadows.read().unwrap().is_empty() || self.shadow.read().unwrap().width > 1
        }

        /// M1 — Lote estático: sube a la GPU UNA vez la geometría de los
        /// primeros `static_count` objetos de la escena (muros, suelo, mobiliario
        /// que no se mueve). Los objetos restantes se re-suben cada frame
        /// (personajes, puertas). Llamar de nuevo reemplaza el lote (p.ej. al
        /// regenerar el mundo); `clear_static_batch` lo desactiva. La geometría
        /// y los atributos de vértice quedan congelados: al reordenar, quitar o
        /// cambiar objetos estáticos se debe reconstruir el lote. Cambiar sólo
        /// los píxeles de sus texturas sí se detecta automáticamente. El número
        /// se limita al tamaño inicial de la escena. Si luego la escena tiene
        /// menos objetos que el lote, se dibuja la escena completa sin lote para
        /// evitar índices obsoletos; si vuelve a crecer, sigue siendo obligatorio
        /// reconstruir el lote congelado. Use `set_validated_static_scene` para
        /// detectar cambios automáticamente a cambio de un coste de validación.
        pub fn set_static_scene(&self, scene: &Scene, static_count: usize) {
            let static_count = static_count.min(scene.objects.len());
            let mesh = Arc::new(self.build_mesh_buffers_range(scene, 0, static_count));
            *self.static_batch.write().unwrap() = Some(Arc::new(StaticBatch {
                mesh,
                static_n: static_count,
                snapshot: None,
            }));
            self.static_batch_builds.fetch_add(1, Ordering::Relaxed);
            self.bump_static_batch_epoch();
        }

        /// Opt-in checked static prefix. Compares public geometry, transforms,
        /// and vertex-baked material values bit-for-bit before every main or
        /// shadow pass, rebuilding automatically on changes. Texture/filter
        /// bindings are already refreshed independently. The check costs
        /// O(vertices + indices) and a CPU snapshot; it is not a free cache.
        /// Serialize scene edits, cache changes, renders, and shadow updates.
        /// `static_count` is clamped to the initial scene length. A shorter
        /// scene is safe; the original prefix length applies again on growth.
        pub fn set_validated_static_scene(&self, scene: &Scene, static_count: usize) {
            let static_count = static_count.min(scene.objects.len());
            let mesh = Arc::new(self.build_mesh_buffers_range(scene, 0, static_count));
            let snapshot = StaticSnapshot::capture(scene, static_count);
            *self.static_batch.write().unwrap() = Some(Arc::new(StaticBatch {
                mesh,
                static_n: static_count,
                snapshot: Some(snapshot),
            }));
            self.static_batch_builds.fetch_add(1, Ordering::Relaxed);
            self.bump_static_batch_epoch();
        }

        /// Total static-buffer builds (including explicit replacements), since
        /// this backend was created. Not bytes or a count of GPU draw calls.
        pub fn static_batch_build_count(&self) -> u64 {
            self.static_batch_builds.load(Ordering::Relaxed)
        }

        fn static_for_scene(&self, scene: &Scene) -> (Option<Arc<GpuMesh>>, usize) {
            let mut guard = self.static_batch.write().unwrap();
            let Some(batch) = guard.as_ref() else {
                return (None, 0);
            };
            let n = batch.static_n.min(scene.objects.len());
            if let Some(snapshot) = &batch.snapshot {
                if !snapshot.matches(scene, n) {
                    let replacement = Arc::new(StaticBatch {
                        mesh: Arc::new(self.build_mesh_buffers_range(scene, 0, n)),
                        static_n: batch.static_n,
                        snapshot: Some(StaticSnapshot::capture(scene, n)),
                    });
                    *guard = Some(replacement);
                    self.static_batch_builds.fetch_add(1, Ordering::Relaxed);
                    self.bump_static_batch_epoch();
                }
            } else if n != batch.static_n {
                // Old unchecked API promises a frozen prefix. When the scene
                // shrinks, drawing stale ranges can panic or index a new object;
                // fall back to a fresh full scene rather than drawing stale data.
                return (None, 0);
            }
            (Some(Arc::clone(&guard.as_ref().unwrap().mesh)), n)
        }

        /// Desactiva el lote estático (todo vuelve a re-subirse por frame).
        pub fn clear_static_batch(&self) {
            *self.static_batch.write().unwrap() = None;
            self.bump_static_batch_epoch();
        }

        fn bump_static_batch_epoch(&self) {
            let mut value = self.static_batch_epoch.load(Ordering::Relaxed);
            loop {
                let next = value
                    .checked_add(1)
                    .expect("static batch version exhausted");
                match self.static_batch_epoch.compare_exchange_weak(
                    value,
                    next,
                    Ordering::Relaxed,
                    Ordering::Relaxed,
                ) {
                    Ok(_) => break,
                    Err(actual) => value = actual,
                }
            }
        }

        /// Draw calls del último frame renderizado (observabilidad).
        pub fn draw_calls(&self) -> u32 {
            self.draw_calls.load(Ordering::Relaxed)
        }

        /// ¿El mapa activo lo generó `render_shadow_map_on_gpu`? (observabilidad).
        pub fn shadow_map_is_gpu_owned(&self) -> bool {
            self.shadow.read().unwrap().gpu_owned
        }

        /// Number of shared texture/filter bind groups currently cached.
        pub fn texture_cache_count(&self) -> usize {
            self.texture_cache.read().unwrap().bindings.len()
        }

        /// Number of distinct GPU texture views currently cached (excluding fallback).
        pub fn texture_resource_count(&self) -> usize {
            self.texture_cache.read().unwrap().views.len()
        }

        /// Cumulative texture uploads since backend construction (excluding fallback).
        pub fn texture_upload_count(&self) -> u64 {
            self.texture_uploads.load(Ordering::Relaxed)
        }

        /// Drop cached textures and bind groups; keep the current mipmap setting.
        pub fn clear_texture_cache(&self) {
            let mut cache = self.texture_cache.write().unwrap();
            cache.views.clear();
            cache.bindings.clear();
        }

        /// Enable CPU-generated mipmaps for diffuse GPU textures. Off by default.
        /// Changing this setting drops the texture cache; textures re-upload on
        /// the next render. Call between frames, not concurrently with rendering.
        pub fn set_mipmaps_enabled(&self, enabled: bool) {
            let mut cache = self.texture_cache.write().unwrap();
            if cache.mipmaps_enabled != enabled {
                cache.mipmaps_enabled = enabled;
                cache.views.clear();
                cache.bindings.clear();
            }
        }

        /// Apply the same texture configuration accepted by the CPU effects API.
        pub fn set_texture_settings(&self, settings: nova3d_core::texture::TextureSettings) {
            self.set_mipmaps_enabled(settings.mipmaps);
            self.texture_cache.write().unwrap().anisotropic_4x = false;
        }

        /// Optional bounded four-tap filtering; only active when mipmaps are enabled.
        pub fn set_texture_quality(&self, quality: nova3d_core::texture::TextureQuality) {
            self.set_mipmaps_enabled(quality.mipmaps);
            self.texture_cache.write().unwrap().anisotropic_4x = quality.anisotropic_4x;
        }

        pub fn mipmaps_enabled(&self) -> bool {
            self.texture_cache.read().unwrap().mipmaps_enabled
        }

        fn bind_group_for_object(&self, scene: &Scene, obj_i: usize) -> Arc<wgpu::BindGroup> {
            let material = &scene.objects[obj_i].material;
            let revision = material
                .diffuse_texture
                .as_ref()
                .map_or(0, Texture::revision);
            let key = (revision, material.filter);
            let mut cache = self.texture_cache.write().unwrap();
            if let Some(binding) = cache.bindings.get(&key) {
                return Arc::clone(binding);
            }
            let sampler = match material.filter {
                FilterMode::Nearest => &self.sampler_nearest,
                FilterMode::Bilinear => &self.sampler_linear,
            };
            let bind_group = if let Some(texture) = &material.diffuse_texture {
                let view = if let Some(view) = cache.views.get(&revision) {
                    Arc::clone(view)
                } else {
                    let view = Arc::new(upload_diffuse_texture(
                        &self.device,
                        &self.queue,
                        texture,
                        cache.mipmaps_enabled,
                    ));
                    self.texture_uploads.fetch_add(1, Ordering::Relaxed);
                    cache.views.insert(revision, Arc::clone(&view));
                    view
                };
                self.make_object_bind_group(&view, sampler)
            } else {
                self.make_object_bind_group(&self.white_view, sampler)
            };
            let bind_group = Arc::new(bind_group);
            cache.bindings.insert(key, Arc::clone(&bind_group));
            bind_group
        }

        fn make_object_bind_group(
            &self,
            view: &wgpu::TextureView,
            sampler: &wgpu::Sampler,
        ) -> wgpu::BindGroup {
            self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Object Bind Group"),
                layout: &self.bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: self.uniform_buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(sampler),
                    },
                ],
            })
        }

        /// Build vertex and index buffers from a Scene, plus the per-object
        /// index ranges for individual draw calls.
        pub fn build_mesh_buffers(&self, scene: &Scene) -> GpuMesh {
            self.build_mesh_buffers_range(scene, 0, scene.objects.len())
        }

        /// Igual que `build_mesh_buffers` pero solo para los objetos
        /// `[from, to)` de la escena (M1: lote estático vs dinámico).
        fn build_mesh_buffers_range(&self, scene: &Scene, from: usize, to: usize) -> GpuMesh {
            let mut vertices: Vec<GpuVertex> = Vec::new();
            let mut indices: Vec<u32> = Vec::new();
            let mut draw_ranges: Vec<(u32, u32, usize)> = Vec::new();

            for (obj_i, obj) in scene.objects.iter().enumerate().skip(from).take(to - from) {
                let model = obj.transform;
                let normal_mat = model.normal_matrix();
                let base_index = vertices.len() as u32;
                let start = indices.len() as u32;

                for v in &obj.mesh.vertices {
                    let wp = model.transform_point(v.position);
                    let wn = normal_mat.transform_dir(v.normal).normalize();
                    vertices.push(GpuVertex {
                        position: [wp.x, wp.y, wp.z],
                        normal: [wn.x, wn.y, wn.z],
                        uv: [v.uv.x, v.uv.y],
                        world_pos: [wp.x, wp.y, wp.z],
                        color: [
                            obj.material.albedo.r,
                            obj.material.albedo.g,
                            obj.material.albedo.b,
                            1.0,
                        ],
                        specular_shininess: [
                            obj.material.specular.r,
                            obj.material.specular.g,
                            obj.material.specular.b,
                            obj.material.shininess,
                        ],
                        depth_bias: obj.material.normalized_depth_bias(),
                    });
                }
                for &idx in &obj.mesh.indices {
                    indices.push(base_index + idx);
                }
                draw_ranges.push((start, indices.len() as u32 - start, obj_i));
            }

            // wgpu 22: `create_buffer_init` viene del trait `DeviceExt`.
            let vertex_buffer = self
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Vertex Buffer"),
                    contents: bytemuck::cast_slice(&vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                });

            let index_buffer = self
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Index Buffer"),
                    contents: bytemuck::cast_slice(&indices),
                    usage: wgpu::BufferUsages::INDEX,
                });

            GpuMesh {
                vertex_buffer,
                index_buffer,
                draw_ranges,
            }
        }

        /// Ronda 7: renderiza la escena directo a vistas arbitrarias — la
        /// superficie de una ventana — SIN readback. Este es el camino de
        /// tiempo real. `format` es el formato del color target (el de la
        /// superficie); los pipelines se cachean por formato.
        pub fn render_to_views(
            &self,
            scene: &Scene,
            camera: &Camera,
            color: &wgpu::TextureView,
            depth: &wgpu::TextureView,
            format: wgpu::TextureFormat,
        ) {
            self.with_main_pipelines(format, |pipes| {
                let encoder = self.encode_frame(
                    scene,
                    camera,
                    color,
                    depth,
                    pipes,
                    nova3d_render::retro_style::RetroSettings::default(),
                    self.width,
                    self.height,
                    nova3d_render::fog::FogSettings::default(),
                );
                self.queue.submit(Some(encoder.finish()));
            });
        }

        /// Pipeline de efectos para un formato (cacheado). `Arc` para poder
        /// usarlo sin mantener el lock del cache durante el render pass.
        fn fx_pipeline_for(&self, format: wgpu::TextureFormat) -> Arc<wgpu::RenderPipeline> {
            {
                let cache = self.fx_pipeline_cache.read().unwrap();
                if let Some(p) = cache.get(&format) {
                    return Arc::clone(p);
                }
            }
            let pipeline = Arc::new(create_fx_pipeline(&self.device, &self.fx_layout, format));
            self.fx_pipeline_cache
                .write()
                .unwrap()
                .entry(format)
                .or_insert_with(|| Arc::clone(&pipeline));
            pipeline
        }

        /// Bind group de efectos para una vista de escena dada (se crea por
        /// llamada: la entrada cambia entre el offscreen y la ventana).
        fn fx_bind_group_for(&self, scene_view: &wgpu::TextureView) -> wgpu::BindGroup {
            self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("FX Bind Group"),
                layout: &self.fx_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: self.fx_uniform_buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(scene_view),
                    },
                ],
            })
        }

        /// Textura intermedia para el camino ventana+FX (Ronda 9): la escena
        /// se renderiza aquí (formato offscreen) y el pass de efectos la
        /// samplea hacia la superficie. Recrear al redimensionar.
        pub fn create_intermediate_color(&self, width: u32, height: u32) -> wgpu::TextureView {
            self.device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("Intermediate Scene Color"),
                    size: wgpu::Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: TARGET_FORMAT,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&wgpu::TextureViewDescriptor::default())
        }

        /// Pack de terror EN LA VENTANA (Ronda 9): escena → textura
        /// intermedia → pass de efectos → superficie. `scene_color` y `depth`
        /// deben tener el tamaño de la superficie (`create_intermediate_color`
        /// la crea con el formato correcto).
        pub fn render_fx_to_views(
            &self,
            scene: &Scene,
            camera: &Camera,
            scene_color: &wgpu::TextureView,
            depth: &wgpu::TextureView,
            out: &wgpu::TextureView,
            out_format: wgpu::TextureFormat,
            width: u32,
            height: u32,
            fx: &GpuFxParams,
        ) {
            let uniforms = GpuFxUniforms {
                params: [
                    fx.vignette,
                    fx.grain / 255.0,
                    fx.chroma_shift as f32,
                    if fx.scanlines { 1.0 } else { 0.0 },
                ],
                dims: [width as f32, height as f32, 0.0, 0.0],
            };
            self.queue
                .write_buffer(&self.fx_uniform_buffer, 0, bytemuck::bytes_of(&uniforms));

            let fx_pipeline = self.fx_pipeline_for(out_format);

            self.with_main_pipelines(TARGET_FORMAT, |pipes| {
                let mut encoder = self.encode_frame(
                    scene,
                    camera,
                    scene_color,
                    depth,
                    pipes,
                    nova3d_render::retro_style::RetroSettings::default(),
                    width,
                    height,
                    nova3d_render::fog::FogSettings::default(),
                );
                let bind_group = self.fx_bind_group_for(scene_color);
                {
                    let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("Terror FX Pass (ventana)"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: out,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                    });
                    rpass.set_pipeline(&fx_pipeline);
                    rpass.set_bind_group(0, &bind_group, &[]);
                    rpass.draw(0..3, 0..1);
                }
                self.queue.submit(Some(encoder.finish()));
            });
        }

        /// Pack de terror (M7-98): renderiza la escena al target offscreen,
        /// aplica vignette+scanlines+grain+chroma en UN fullscreen pass y
        /// devuelve el resultado por readback.
        pub fn render_with_fx(
            &self,
            scene: &Scene,
            camera: &Camera,
            fx: &GpuFxParams,
        ) -> Framebuffer {
            let uniforms = GpuFxUniforms {
                params: [
                    fx.vignette,
                    fx.grain / 255.0,
                    fx.chroma_shift as f32,
                    if fx.scanlines { 1.0 } else { 0.0 },
                ],
                dims: [self.width as f32, self.height as f32, 0.0, 0.0],
            };
            self.queue
                .write_buffer(&self.fx_uniform_buffer, 0, bytemuck::bytes_of(&uniforms));

            let fx_pipeline = self.fx_pipeline_for(TARGET_FORMAT);

            self.with_main_pipelines(TARGET_FORMAT, |pipes| {
                let mut encoder = self.encode_frame(
                    scene,
                    camera,
                    &self.texture_view,
                    &self.depth_view,
                    pipes,
                    nova3d_render::retro_style::RetroSettings::default(),
                    self.width,
                    self.height,
                    nova3d_render::fog::FogSettings::default(),
                );

                // Fullscreen pass: textura de escena → efectos.
                {
                    let bind_group = self.fx_bind_group_for(&self.texture_view);
                    let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("Terror FX Pass"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &self.fx_view,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                // El triángulo fullscreen cubre todo el target;
                                // el clear es solo higiene.
                                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                    });
                    rpass.set_pipeline(&fx_pipeline);
                    rpass.set_bind_group(0, &bind_group, &[]);
                    rpass.draw(0..3, 0..1);
                }

                self.readback_texture(scene, &self.fx_texture, encoder)
            })
        }

        /// Apply retro to a supplied window/intermediate target without CPU readback.
        /// All three views must have dimensions width x height. `scene_color` must
        /// be Rgba8Unorm (use create_intermediate_color). Output must be linear
        /// RGBA8/BGRA8; rejecting sRGB avoids silently wrong byte-space color.
        pub fn render_retro_to_views(
            &self,
            scene: &Scene,
            camera: &Camera,
            scene_color: &wgpu::TextureView,
            depth: &wgpu::TextureView,
            out: &wgpu::TextureView,
            out_format: wgpu::TextureFormat,
            width: u32,
            height: u32,
            settings: nova3d_render::retro_style::RetroSettings,
        ) -> Result<(), String> {
            self.render_effects_to_views(
                scene,
                camera,
                scene_color,
                depth,
                out,
                out_format,
                width,
                height,
                settings,
                nova3d_render::fog::FogSettings::default(),
            )
        }

        /// Render shared distance fog + retro to distinct views without readback.
        /// Same target/format constraints as render_retro_to_views.
        pub fn render_effects_to_views(
            &self,
            scene: &Scene,
            camera: &Camera,
            scene_color: &wgpu::TextureView,
            depth: &wgpu::TextureView,
            out: &wgpu::TextureView,
            out_format: wgpu::TextureFormat,
            width: u32,
            height: u32,
            settings: nova3d_render::retro_style::RetroSettings,
            fog: nova3d_render::fog::FogSettings,
        ) -> Result<(), String> {
            if width == 0 || height == 0 {
                return Err("retro target dimensions must be nonzero".into());
            }
            if !matches!(
                out_format,
                wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Bgra8Unorm
            ) {
                return Err(format!(
                    "retro needs linear RGBA8/BGRA8 output, got {out_format:?}"
                ));
            }
            let settings = settings.normalized();
            let uniforms = GpuFxUniforms {
                params: [0.0; 4],
                dims: [
                    width as f32,
                    height as f32,
                    settings.color_bits as f32,
                    if settings.dither { 1.0 } else { 0.0 },
                ],
            };
            self.queue
                .write_buffer(&self.fx_uniform_buffer, 0, bytemuck::bytes_of(&uniforms));
            let pipeline = self.fx_pipeline_for(out_format);
            self.with_main_pipelines(TARGET_FORMAT, |pipes| {
                let mut encoder = self.encode_frame(
                    scene,
                    camera,
                    scene_color,
                    depth,
                    pipes,
                    settings,
                    width,
                    height,
                    fog,
                );
                let bind_group = self.fx_bind_group_for(scene_color);
                {
                    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("Retro color pass"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: out,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                    });
                    pass.set_pipeline(&pipeline);
                    pass.set_bind_group(0, &bind_group, &[]);
                    pass.draw(0..3, 0..1);
                }
                self.queue.submit(Some(encoder.finish()));
            });
            Ok(())
        }

        /// Offscreen retro render and synchronous readback. GPU alpha/depth
        /// retain the existing backend limitations (opaque / placeholder depth).
        pub fn render_with_retro(
            &self,
            scene: &Scene,
            camera: &Camera,
            settings: nova3d_render::retro_style::RetroSettings,
        ) -> Framebuffer {
            self.render_with_effects(
                scene,
                camera,
                settings,
                nova3d_render::fog::FogSettings::default(),
            )
        }

        /// Offscreen fog + retro render, with synchronous RGBA readback.
        /// The returned depth still has the legacy placeholder value.
        pub fn render_with_effects(
            &self,
            scene: &Scene,
            camera: &Camera,
            settings: nova3d_render::retro_style::RetroSettings,
            fog: nova3d_render::fog::FogSettings,
        ) -> Framebuffer {
            let settings = settings.normalized();
            let uniforms = GpuFxUniforms {
                params: [0.0; 4],
                dims: [
                    self.width as f32,
                    self.height as f32,
                    settings.color_bits as f32,
                    if settings.dither { 1.0 } else { 0.0 },
                ],
            };
            self.queue
                .write_buffer(&self.fx_uniform_buffer, 0, bytemuck::bytes_of(&uniforms));
            let pipeline = self.fx_pipeline_for(TARGET_FORMAT);
            self.with_main_pipelines(TARGET_FORMAT, |pipes| {
                let mut encoder = self.encode_frame(
                    scene,
                    camera,
                    &self.texture_view,
                    &self.depth_view,
                    pipes,
                    settings,
                    self.width,
                    self.height,
                    fog,
                );
                let bind_group = self.fx_bind_group_for(&self.texture_view);
                {
                    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("Retro color pass (offscreen)"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &self.fx_view,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                    });
                    pass.set_pipeline(&pipeline);
                    pass.set_bind_group(0, &bind_group, &[]);
                    pass.draw(0..3, 0..1);
                }
                self.readback_texture(scene, &self.fx_texture, encoder)
            })
        }

        /// Offscreen color and real depth from one main render, with fog and
        /// retro color quantization. Both are copied in the same submission and
        /// returned in one framebuffer; depth is normalized window depth (0 near,
        /// 1 far/background), nonlinear for perspective, including material bias.
        /// Alpha remains opaque as in the existing GPU color API.
        ///
        /// Allocates a temporary depth attachment and readback buffer and blocks
        /// for the GPU; the ordinary color APIs and their placeholder depth are
        /// unchanged. This does not capture external window views or the separate
        /// chromatic/terror FX pass. Serialize renders and state changes on this
        /// backend, whose offscreen color targets and uniforms are shared.
        /// Mapping/channel errors are returned; other wgpu errors follow its
        /// normal device error handling.
        pub fn render_effects_with_depth(
            &self,
            scene: &Scene,
            camera: &Camera,
            settings: nova3d_render::retro_style::RetroSettings,
            fog: nova3d_render::fog::FogSettings,
        ) -> Result<Framebuffer, String> {
            let settings = settings.normalized();
            let uniforms = GpuFxUniforms {
                params: [0.0; 4],
                dims: [
                    self.width as f32,
                    self.height as f32,
                    settings.color_bits as f32,
                    if settings.dither { 1.0 } else { 0.0 },
                ],
            };
            self.queue
                .write_buffer(&self.fx_uniform_buffer, 0, bytemuck::bytes_of(&uniforms));
            let pipeline = self.fx_pipeline_for(TARGET_FORMAT);
            self.with_main_pipelines(TARGET_FORMAT, |pipes| {
                let extent = wgpu::Extent3d {
                    width: self.width,
                    height: self.height,
                    depth_or_array_layers: 1,
                };
                let depth = self.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("Color and Depth Capture Texture"),
                    size: extent,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Depth32Float,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                    view_formats: &[],
                });
                let depth_view = depth.create_view(&wgpu::TextureViewDescriptor::default());
                let mut encoder = self.encode_frame(
                    scene,
                    camera,
                    &self.texture_view,
                    &depth_view,
                    pipes,
                    settings,
                    self.width,
                    self.height,
                    fog,
                );
                let bind_group = self.fx_bind_group_for(&self.texture_view);
                {
                    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("Retro color pass (color and depth capture)"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &self.fx_view,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                    });
                    pass.set_pipeline(&pipeline);
                    pass.set_bind_group(0, &bind_group, &[]);
                    pass.draw(0..3, 0..1);
                }
                // Separate planes inside one staging buffer; row pitch and the
                // second plane's offset are both aligned to 256 bytes.
                let row_bytes = u64::from(self.width) * 4;
                let padded = (row_bytes + 255) & !255;
                let plane_bytes = padded * u64::from(self.height);
                let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("Color and Depth Readback Buffer"),
                    size: plane_bytes * 2,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                });
                for (texture, aspect, offset) in [
                    (&self.fx_texture, wgpu::TextureAspect::All, 0),
                    (&depth, wgpu::TextureAspect::DepthOnly, plane_bytes),
                ] {
                    encoder.copy_texture_to_buffer(
                        wgpu::ImageCopyTexture {
                            texture,
                            mip_level: 0,
                            origin: wgpu::Origin3d::ZERO,
                            aspect,
                        },
                        wgpu::ImageCopyBuffer {
                            buffer: &buffer,
                            layout: wgpu::ImageDataLayout {
                                offset,
                                bytes_per_row: Some(padded as u32),
                                rows_per_image: None,
                            },
                        },
                        extent,
                    );
                }
                self.queue.submit(Some(encoder.finish()));
                let slice = buffer.slice(..);
                let (tx, rx) = std::sync::mpsc::channel();
                slice.map_async(wgpu::MapMode::Read, move |result| {
                    let _ = tx.send(result);
                });
                self.device.poll(wgpu::Maintain::Wait);
                rx.recv()
                    .map_err(|e| format!("color/depth readback channel: {e}"))?
                    .map_err(|e| format!("color/depth readback mapping: {e}"))?;
                let data = slice.get_mapped_range();
                let mut frame = Framebuffer::new(self.width, self.height);
                for y in 0..self.height as usize {
                    let color_start = y * padded as usize;
                    let depth_start = plane_bytes as usize + color_start;
                    for x in 0..self.width as usize {
                        let c = color_start + x * 4;
                        let d = depth_start + x * 4;
                        let pixel = &mut frame.pixels[y * self.width as usize + x];
                        pixel.color = [data[c], data[c + 1], data[c + 2], 255];
                        pixel.depth =
                            f32::from_ne_bytes([data[d], data[d + 1], data[d + 2], data[d + 3]]);
                    }
                }
                drop(data);
                buffer.unmap();
                Ok(frame)
            })
        }

        /// Elige el formato de superficie preferido: lineal primero (paridad
        /// visual con el camino offscreen, que no aplica curva sRGB).
        pub fn choose_surface_format(
            &self,
            surface: &wgpu::Surface<'_>,
        ) -> Option<wgpu::TextureFormat> {
            let caps = surface.get_capabilities(&self.adapter);
            let formats = caps.formats;
            if formats.is_empty() {
                return None;
            }
            let preferred = [
                wgpu::TextureFormat::Bgra8Unorm,
                wgpu::TextureFormat::Rgba8Unorm,
            ];
            for f in &preferred {
                if formats.contains(f) {
                    return Some(*f);
                }
            }
            // Cualquiera no-sRGB, y si no, el primero.
            formats
                .iter()
                .find(|f| !f.is_srgb())
                .copied()
                .or_else(|| formats.first().copied())
        }

        /// Pipelines del formato dado, creándolos (y cacheándolos) si es
        /// la primera vez que se usan.
        fn with_main_pipelines<R>(
            &self,
            format: wgpu::TextureFormat,
            f: impl FnOnce(&MainPipelines) -> R,
        ) -> R {
            {
                let cache = self.pipeline_cache.read().unwrap();
                if let Some(p) = cache.get(&format) {
                    return f(p);
                }
            }
            let pipelines = create_main_pipelines(
                &self.device,
                &self.bind_group_layout,
                &self.shadow_layout,
                format,
            );
            let mut cache = self.pipeline_cache.write().unwrap();
            let p = cache.entry(format).or_insert(pipelines);
            f(p)
        }

        /// Render the scene and read back to a CPU framebuffer.
        pub fn render_to_framebuffer(&self, scene: &Scene, camera: &Camera) -> Framebuffer {
            self.with_main_pipelines(TARGET_FORMAT, |pipes| {
                let encoder = self.encode_frame(
                    scene,
                    camera,
                    &self.texture_view,
                    &self.depth_view,
                    pipes,
                    nova3d_render::retro_style::RetroSettings::default(),
                    self.width,
                    self.height,
                    nova3d_render::fog::FogSettings::default(),
                );
                self.readback_texture(scene, &self.texture, encoder)
            })
        }

        /// Render a fresh offscreen frame and synchronously read its real main-pass
        /// depth in row-major top-left order. Values are window depth in [0, 1],
        /// near=0, background/far=1; perspective depth is nonlinear. Camera
        /// clipping, culling, vertex snapping and material depth bias apply.
        /// Fog and color-only retro effects do not modify depth. GPU's existing
        /// color/framebuffer APIs are unchanged and still return placeholder depth.
        ///
        /// This allocates a temporary depth attachment and staging buffer, then
        /// performs an additional full render, GPU-to-CPU copy and blocking map;
        /// it does not return the color of this same render. To compare it with
        /// a separate color render, keep scene, camera and backend state unchanged.
        /// Color post-effects that move samples (e.g. chromatic shift) need not
        /// align with this geometry depth. This is a main render, so it also
        /// updates render statistics such as draw calls. Serialize renders and
        /// state changes on this backend: the color target and uniforms are shared.
        /// Not a shadow map or an arbitrary externally supplied window target.
        /// Mapping errors are returned instead of silently producing fictitious depth.
        pub fn render_depth_readback(
            &self,
            scene: &Scene,
            camera: &Camera,
            settings: nova3d_render::retro_style::RetroSettings,
        ) -> Result<Vec<f32>, String> {
            self.with_main_pipelines(TARGET_FORMAT, |pipes| {
                // Separate attachment: the existing depth target and render path
                // retain their original usage flags and do not pay for a copy.
                let depth = self.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("Main Depth Readback Texture"),
                    size: wgpu::Extent3d {
                        width: self.width,
                        height: self.height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Depth32Float,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                    view_formats: &[],
                });
                let depth_view = depth.create_view(&wgpu::TextureViewDescriptor::default());
                let mut encoder = self.encode_frame(
                    scene,
                    camera,
                    &self.texture_view,
                    &depth_view,
                    pipes,
                    settings.normalized(),
                    self.width,
                    self.height,
                    nova3d_render::fog::FogSettings::default(),
                );
                let row_bytes = u64::from(self.width) * 4;
                let padded = (row_bytes + 255) & !255;
                let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("Main Depth Readback Buffer"),
                    size: padded * u64::from(self.height),
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                });
                encoder.copy_texture_to_buffer(
                    wgpu::ImageCopyTexture {
                        texture: &depth,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::DepthOnly,
                    },
                    wgpu::ImageCopyBuffer {
                        buffer: &buffer,
                        layout: wgpu::ImageDataLayout {
                            offset: 0,
                            bytes_per_row: Some(padded as u32),
                            rows_per_image: None,
                        },
                    },
                    wgpu::Extent3d {
                        width: self.width,
                        height: self.height,
                        depth_or_array_layers: 1,
                    },
                );
                self.queue.submit(Some(encoder.finish()));
                let slice = buffer.slice(..);
                let (tx, rx) = std::sync::mpsc::channel();
                slice.map_async(wgpu::MapMode::Read, move |result| {
                    let _ = tx.send(result);
                });
                self.device.poll(wgpu::Maintain::Wait);
                rx.recv()
                    .map_err(|e| format!("depth readback channel: {e}"))?
                    .map_err(|e| format!("depth readback mapping: {e}"))?;
                let data = slice.get_mapped_range();
                let mut out = Vec::with_capacity(self.width as usize * self.height as usize);
                for y in 0..self.height as usize {
                    let start = y * padded as usize;
                    for bytes in data[start..start + row_bytes as usize].chunks_exact(4) {
                        out.push(f32::from_ne_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
                    }
                }
                drop(data);
                buffer.unmap();
                Ok(out)
            })
        }

        /// Núcleo compartido: uniforms + malla + render pass sobre vistas
        /// arbitrarias. Devuelve el encoder ABIERTO (sin someter) para que el
        /// llamador añada operaciones (readback) o lo someta directamente.
        fn encode_frame(
            &self,
            scene: &Scene,
            camera: &Camera,
            color: &wgpu::TextureView,
            depth: &wgpu::TextureView,
            pipelines: &MainPipelines,
            retro: nova3d_render::retro_style::RetroSettings,
            target_width: u32,
            target_height: u32,
            fog: nova3d_render::fog::FogSettings,
        ) -> wgpu::CommandEncoder {
            // Prune resources no longer referenced by the current scene.
            let active: HashSet<(u64, FilterMode)> = scene
                .objects
                .iter()
                .map(|object| {
                    (
                        object
                            .material
                            .diffuse_texture
                            .as_ref()
                            .map_or(0, Texture::revision),
                        object.material.filter,
                    )
                })
                .collect();
            let active_versions: HashSet<u64> = active.iter().map(|key| key.0).collect();
            {
                let mut cache = self.texture_cache.write().unwrap();
                cache.bindings.retain(|key, _| active.contains(key));
                cache
                    .views
                    .retain(|version, _| active_versions.contains(version));
            }

            // ---- Uniforms ----
            let vp = camera.view_projection();

            // Puente de convención de profundidad: la matriz del motor usa
            // NDC z ∈ [-1,1] (convención OpenGL) pero WebGPU recorta z ∈ [0,1].
            // Remapeamos la fila 2: z_clip' = (z_clip + w_clip) * 0.5.
            let mut m = vp.m;
            for j in 0..4 {
                m[8 + j] = 0.5 * (vp.m[8 + j] + vp.m[12 + j]);
            }

            // El motor guarda Mat4 row-major; WGSL espera column-major →
            // transponemos al subir (columna j = [m[j], m[4+j], m[8+j], m[12+j]]).
            // Estado de sombras (se lee una vez por frame).
            let per_light = {
                let maps = self.light_shadows.read().unwrap();
                if scene.lights.len() <= MAX_LIGHTS
                    && maps.iter().all(|(i, _)| {
                        *i < scene.lights.len()
                            && !matches!(
                                scene.lights[*i],
                                nova3d_scene::light::Light::Ambient { .. }
                            )
                    })
                {
                    maps.clone()
                } else {
                    Vec::new()
                }
            };
            let first = per_light
                .first()
                .map(|x| x.1.clone())
                .unwrap_or_else(|| self.shadow.read().unwrap().clone());
            let second = per_light
                .get(1)
                .map(|x| x.1.clone())
                .unwrap_or_else(|| ShadowState::disabled(Arc::clone(&self.shadow_dummy_bg)));
            let (sh_bg, sh_lvp, sh_bias, sh_dark, sh_pcf, sh_w, sh_h) = (
                Arc::clone(&first.bind_group),
                first.light_vp,
                first.bias,
                first.darkness,
                first.pcf,
                first.width,
                first.height,
            );
            let sh_bg2 = Arc::clone(&second.bind_group);

            // La VP de la luz NO lleva el puente de profundidad: el shader
            // replica shadow_factor (ndc z ∈ [-1,1] → *0.5+0.5 como el CPU).
            let lm = sh_lvp.m;
            let lm2 = second.light_vp.m;
            let fog = fog.validated(camera);
            let mut uniforms = GpuUniforms {
                view_proj: [
                    [m[0], m[4], m[8], m[12]],
                    [m[1], m[5], m[9], m[13]],
                    [m[2], m[6], m[10], m[14]],
                    [m[3], m[7], m[11], m[15]],
                ],
                camera_pos: [camera.position.x, camera.position.y, camera.position.z, 0.0],
                light_dirs: [[0.0; 4]; MAX_LIGHTS],
                light_colors: [[0.0; 4]; MAX_LIGHTS],
                light_params: [[0.0; 4]; MAX_LIGHTS],
                light_params2: [[0.0; 4]; MAX_LIGHTS],
                light_count: [scene.lights.len().min(MAX_LIGHTS) as u32, 0, 0, 0],
                shadow_light_vp: [
                    [lm[0], lm[4], lm[8], lm[12]],
                    [lm[1], lm[5], lm[9], lm[13]],
                    [lm[2], lm[6], lm[10], lm[14]],
                    [lm[3], lm[7], lm[11], lm[15]],
                ],
                shadow_params: [sh_bias, sh_dark, sh_pcf as f32, sh_w as f32],
                shadow_params2: [sh_h as f32, 0.0, 0.0, 0.0],
                shadow2_light_vp: [
                    [lm2[0], lm2[4], lm2[8], lm2[12]],
                    [lm2[1], lm2[5], lm2[9], lm2[13]],
                    [lm2[2], lm2[6], lm2[10], lm2[14]],
                    [lm2[3], lm2[7], lm2[11], lm2[15]],
                ],
                shadow2_params: [
                    second.bias,
                    second.darkness,
                    second.pcf as f32,
                    second.width as f32,
                ],
                shadow2_params2: [second.height as f32, 0.0, 0.0, 0.0],
                per_light: [
                    (!per_light.is_empty()) as u32,
                    per_light.first().map_or(0, |x| x.0 as u32),
                    per_light.get(1).map_or(0, |x| x.0 as u32),
                    per_light.len() as u32,
                ],
                retro: [
                    retro.normalized().vertex_snap,
                    target_width as f32,
                    target_height as f32,
                    {
                        let cache = self.texture_cache.read().unwrap();
                        if cache.mipmaps_enabled && cache.anisotropic_4x {
                            1.0
                        } else {
                            0.0
                        }
                    },
                ],
                fog: fog.map_or([0.0; 4], |f| [f.start, f.end, f.opacity, 1.0]),
                fog_color: fog.map_or([0.0; 4], |f| {
                    [
                        f.color.r,
                        f.color.g,
                        f.color.b,
                        if camera.ortho.is_some() { 1.0 } else { 0.0 },
                    ]
                }),
                fog_camera: [camera.near, camera.far, 0.0, 0.0],
            };

            for (i, light) in scene.lights.iter().enumerate().take(MAX_LIGHTS) {
                match light {
                    nova3d_scene::light::Light::Ambient { color, intensity } => {
                        uniforms.light_dirs[i] = [0.0, 0.0, 0.0, *intensity];
                        uniforms.light_colors[i] = [color.r, color.g, color.b, 0.0];
                    }
                    nova3d_scene::light::Light::Directional {
                        direction,
                        color,
                        intensity,
                    } => {
                        uniforms.light_dirs[i] =
                            [direction.x, direction.y, direction.z, *intensity];
                        uniforms.light_colors[i] = [color.r, color.g, color.b, 1.0];
                    }
                    nova3d_scene::light::Light::Point {
                        position,
                        color,
                        intensity,
                        range,
                    } => {
                        uniforms.light_dirs[i] = [position.x, position.y, position.z, *intensity];
                        uniforms.light_colors[i] = [color.r, color.g, color.b, 2.0];
                        uniforms.light_params[i] = [*range, 0.0, 0.0, 0.0];
                    }
                    nova3d_scene::light::Light::Spot {
                        position,
                        direction,
                        color,
                        intensity,
                        range,
                        inner_angle,
                        outer_angle,
                    } => {
                        uniforms.light_dirs[i] = [position.x, position.y, position.z, *intensity];
                        uniforms.light_colors[i] = [color.r, color.g, color.b, 3.0];
                        uniforms.light_params[i] = [*range, direction.x, direction.y, direction.z];
                        uniforms.light_params2[i] =
                            [inner_angle.cos(), outer_angle.cos(), 0.0, 0.0];
                    }
                }
            }

            self.queue
                .write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&uniforms));

            // M1: lote estático cacheado (si existe) + objetos dinámicos.
            let (static_mesh, dynamic_from) = self.static_for_scene(scene);
            let dynamic = self.build_mesh_buffers_range(scene, dynamic_from, scene.objects.len());

            // Encode render commands.
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("Render Encoder"),
                });

            {
                let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Main Pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: color,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color {
                                r: scene.background.r as f64,
                                g: scene.background.g as f64,
                                b: scene.background.b as f64,
                                a: 1.0,
                            }),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: depth,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });

                let pipeline = match *self.cull.read().unwrap() {
                    GpuCullMode::Off => &pipelines.off,
                    GpuCullMode::BackCcw => &pipelines.ccw,
                    GpuCullMode::BackCw => &pipelines.cw,
                };
                rpass.set_pipeline(pipeline);
                // Grupo 1: shadow map (dummy 1x1 si las sombras están apagadas).
                rpass.set_bind_group(1, &sh_bg, &[]);
                rpass.set_bind_group(2, &sh_bg2, &[]);
                self.draw_calls.store(0, Ordering::Relaxed);
                // wgpu 22: `slice` requiere un rango explícito. Orden de lotes:
                // estático (si existe) → dinámico; cada lote fija sus buffers.
                let drew_static = if let Some(sm) = &static_mesh {
                    if sm.draw_ranges.is_empty() {
                        false
                    } else {
                        rpass.set_vertex_buffer(0, sm.vertex_buffer.slice(..));
                        rpass
                            .set_index_buffer(sm.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                        for (start, count, obj_i) in draw_groups(scene, &sm.draw_ranges) {
                            let bind_group = self.bind_group_for_object(scene, obj_i);
                            rpass.set_bind_group(0, &bind_group, &[]);
                            rpass.draw_indexed(start..start + count, 0, 0..1);
                            self.draw_calls.fetch_add(1, Ordering::Relaxed);
                        }
                        true
                    }
                } else {
                    false
                };
                let _ = drew_static;

                // Draw calls FUSIONADAS: objetos consecutivos con la misma
                // textura comparten bind group y rango de índices. Los muros
                // de una mazmorra (un material) pasan de ~118 draws a 1, y
                // cada personaje procedural de 13 a 1.
                if !dynamic.draw_ranges.is_empty() {
                    rpass.set_vertex_buffer(0, dynamic.vertex_buffer.slice(..));
                    rpass.set_index_buffer(
                        dynamic.index_buffer.slice(..),
                        wgpu::IndexFormat::Uint32,
                    );
                    for (start, count, obj_i) in draw_groups(scene, &dynamic.draw_ranges) {
                        let bind_group = self.bind_group_for_object(scene, obj_i);
                        rpass.set_bind_group(0, &bind_group, &[]);
                        rpass.draw_indexed(start..start + count, 0, 0..1);
                        self.draw_calls.fetch_add(1, Ordering::Relaxed);
                    }
                }
            }

            encoder
        }

        /// Readback de una textura a un Framebuffer CPU (camino headless;
        /// la ventana usa render_to_views y NO paga este costo).
        fn readback_texture(
            &self,
            scene: &Scene,
            texture: &wgpu::Texture,
            mut encoder: wgpu::CommandEncoder,
        ) -> Framebuffer {
            // wgpu exige que `bytes_per_row` sea múltiplo de 256; la imagen
            // final se "des-rellena" al copiar al framebuffer.
            let bytes_per_row = ((self.width * 4) + 255) & !255;
            let readback_size = (bytes_per_row * self.height) as u64;
            let readback_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Readback Buffer"),
                size: readback_size,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });

            // wgpu 22: los tipos se llaman ImageCopyTexture / ImageCopyBuffer /
            // ImageDataLayout (los nombres TexelCopy* llegaron en wgpu 24+).
            encoder.copy_texture_to_buffer(
                wgpu::ImageCopyTexture {
                    texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::ImageCopyBuffer {
                    buffer: &readback_buffer,
                    layout: wgpu::ImageDataLayout {
                        offset: 0,
                        bytes_per_row: Some(bytes_per_row),
                        rows_per_image: None,
                    },
                },
                wgpu::Extent3d {
                    width: self.width,
                    height: self.height,
                    depth_or_array_layers: 1,
                },
            );

            self.queue.submit(Some(encoder.finish()));

            // Map and read the buffer.
            let slice = readback_buffer.slice(..);
            let (sender, receiver) = std::sync::mpsc::channel();
            slice.map_async(wgpu::MapMode::Read, move |result| {
                let _ = sender.send(result);
            });
            self.device.poll(wgpu::Maintain::Wait);
            // wgpu 22: `get_mapped_range` devuelve BufferView directo (no Result).
            let mapped = receiver.recv();

            // Convert to framebuffer (fila 0 de la textura = fila 0 del PNG).
            let mut fb = Framebuffer::new(self.width, self.height);
            fb.clear(scene.background);

            match mapped {
                Ok(Ok(())) => {
                    let data = slice.get_mapped_range();
                    let stride = bytes_per_row as usize;
                    let row_bytes = (self.width * 4) as usize;
                    for y in 0..self.height as usize {
                        let src_row = &data[y * stride..y * stride + row_bytes];
                        let dst = y * self.width as usize;
                        for x in 0..self.width as usize {
                            fb.pixels[dst + x].color =
                                [src_row[x * 4], src_row[x * 4 + 1], src_row[x * 4 + 2], 255];
                            fb.pixels[dst + x].depth = 0.5; // placeholder
                        }
                    }
                    drop(data);
                    readback_buffer.unmap();
                }
                Ok(Err(_)) => {
                    eprintln!("[gpu] WARN: falló el mapeo del buffer de readback");
                }
                Err(_) => {
                    eprintln!("[gpu] WARN: el canal de readback se cerró antes de mapear");
                }
            }

            fb
        }
    }

    /// GPU buffers for a batch of scene objects plus per-object draw ranges.
    pub struct GpuMesh {
        pub vertex_buffer: wgpu::Buffer,
        pub index_buffer: wgpu::Buffer,
        /// (index_start, index_count, object_index) — el índice de objeto es
        /// GLOBAL a la escena (permite batches que no empiezan en 0, como el
        /// lote estático separado de los dinámicos).
        pub draw_ranges: Vec<(u32, u32, usize)>,
    }

    /// Lote estático cacheado (M1): geometría que no cambia (muros, suelo)
    /// se sube a la GPU UNA vez en vez de re-subirse cada frame.
    struct StaticBatch {
        mesh: Arc<GpuMesh>,
        /// Número de objetos de la escena que cubre (los dinámicos van después).
        static_n: usize,
        // None preserves the faster, explicitly frozen legacy behavior.
        snapshot: Option<StaticSnapshot>,
    }

    // Values used to build GpuVertex, captured exactly (NaNs and signed zero
    // included). Texture content and filter are not baked into the mesh.
    struct StaticSnapshot(Vec<StaticObjectSnapshot>);
    struct StaticObjectSnapshot {
        transform: [u32; 16],
        material: [u32; 8],
        vertices: Vec<[u32; 8]>,
        indices: Vec<u32>,
    }
    impl StaticObjectSnapshot {
        fn material(obj: &nova3d_scene::scene::Object) -> [u32; 8] {
            let m = &obj.material;
            [
                m.albedo.r,
                m.albedo.g,
                m.albedo.b,
                m.specular.r,
                m.specular.g,
                m.specular.b,
                m.shininess,
                m.normalized_depth_bias(),
            ]
            .map(f32::to_bits)
        }
        fn vertex(v: &nova3d_core::mesh::Vertex) -> [u32; 8] {
            [
                v.position.x,
                v.position.y,
                v.position.z,
                v.normal.x,
                v.normal.y,
                v.normal.z,
                v.uv.x,
                v.uv.y,
            ]
            .map(f32::to_bits)
        }
    }
    impl StaticSnapshot {
        fn capture(scene: &Scene, n: usize) -> Self {
            Self(
                scene
                    .objects
                    .iter()
                    .take(n)
                    .map(|obj| StaticObjectSnapshot {
                        transform: obj.transform.m.map(f32::to_bits),
                        material: StaticObjectSnapshot::material(obj),
                        vertices: obj
                            .mesh
                            .vertices
                            .iter()
                            .map(StaticObjectSnapshot::vertex)
                            .collect(),
                        indices: obj.mesh.indices.clone(),
                    })
                    .collect(),
            )
        }
        fn matches(&self, scene: &Scene, n: usize) -> bool {
            self.0.len() == n
                && self.0.iter().zip(&scene.objects).all(|(a, b)| {
                    a.transform == b.transform.m.map(f32::to_bits)
                        && a.material == StaticObjectSnapshot::material(b)
                        && a.indices == b.mesh.indices
                        && a.vertices.len() == b.mesh.vertices.len()
                        && a.vertices
                            .iter()
                            .zip(&b.mesh.vertices)
                            .all(|(a, b)| *a == StaticObjectSnapshot::vertex(b))
                })
        }
    }

    impl Backend for GpuBackend {
        fn name(&self) -> &'static str {
            "wgpu-gpu"
        }

        fn render_scene(&self, scene: &Scene, camera: &Camera) -> Framebuffer {
            self.render_to_framebuffer(scene, camera)
        }
    }

    /// El shader WGSL solo se valida cuando wgpu crea el módulo EN EJECUCIÓN.
    /// Este test lo valida con naga (el compilador WGSL de wgpu) en CPU pura,
    /// sin GPU — así un error de sintaxis/tipos falla en CI y no en tu máquina.
    #[cfg(test)]
    mod wgsl_tests {
        use super::SHADER;

        #[test]
        fn fx_shader_validates_with_naga() {
            let module = naga::front::wgsl::parse_str(super::FX_SHADER)
                .unwrap_or_else(|e| panic!("WGSL parse error (fx): {e}"));
            let mut validator = naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::empty(),
            );
            validator
                .validate(&module)
                .unwrap_or_else(|e| panic!("WGSL validation error (fx): {e}"));
        }

        #[test]
        fn shadow_shader_validates_with_naga() {
            let module = naga::front::wgsl::parse_str(super::SHADOW_SHADER)
                .unwrap_or_else(|e| panic!("WGSL parse error (shadow): {e}"));
            let mut validator = naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::empty(),
            );
            validator
                .validate(&module)
                .unwrap_or_else(|e| panic!("WGSL validation error (shadow): {e}"));
        }

        #[test]
        fn draw_groups_fusiona_mismo_material_consecutivo() {
            use crate::Scene;
            use nova3d_core::material::Material;
            use nova3d_core::primitives;
            use nova3d_scene::scene::Object;
            let mut scene = Scene::new();
            // La huella agrupa por TEXTURA: un material texturizado vs uno sin
            // textura (fallback blanco) son grupos distintos. Dos mates de
            // distinto color SÍ comparten grupo (el albedo va por vértice).
            let mat = Material::textured(nova3d_core::texture::Texture::checker(
                8,
                2,
                nova3d_core::color::Color::WHITE,
                nova3d_core::color::Color::BLACK,
            ));
            let otra = Material::matte(nova3d_core::color::Color::BLACK);
            for _ in 0..3 {
                scene.add_object(Object::new(primitives::cube(1.0), mat.clone()));
            }
            scene.add_object(Object::new(primitives::cube(1.0), otra));
            let ranges: Vec<(u32, u32, usize)> =
                vec![(0, 36, 0), (36, 36, 1), (72, 36, 2), (108, 36, 3)];
            let groups = super::draw_groups(&scene, &ranges);
            assert_eq!(groups.len(), 2, "3 iguales + 1 distinta = 2 grupos");
            assert_eq!(groups[0], (0, 108, 0), "grupo 1: tres cubos en un draw");
            assert_eq!(groups[1], (108, 36, 3), "grupo 2: el distinto");
        }

        #[test]
        fn draw_groups_respects_content_filter_fallback_and_gaps() {
            use crate::{Color, Material, Object, Scene, Texture};
            use nova3d_core::texture::FilterMode;
            let mut scene = Scene::new();
            let red = Material::textured(Texture::solid(Color::RED, 2, 2));
            let blue = Material::textured(Texture::solid(Color::BLUE, 2, 2));
            let mut red_nearest = red.clone();
            red_nearest.filter = FilterMode::Nearest;
            for material in [
                red.clone(),
                red.clone(),
                blue,
                red_nearest,
                Material::default(),
            ] {
                scene.add_object(Object::new(nova3d_core::primitives::cube(1.0), material));
            }
            let ranges = [(0, 3, 0), (3, 3, 1), (6, 3, 2), (9, 3, 3), (12, 3, 4)];
            assert_eq!(
                super::draw_groups(&scene, &ranges),
                vec![(0, 6, 0), (6, 3, 2), (9, 3, 3), (12, 3, 4)]
            );
            assert_eq!(
                super::draw_groups(&scene, &[(0, 3, 0), (4, 3, 1)]),
                vec![(0, 3, 0), (4, 3, 1)]
            );
            assert!(super::draw_groups(&scene, &[]).is_empty());
        }

        #[test]
        fn shader_validates_with_naga() {
            let module = naga::front::wgsl::parse_str(SHADER)
                .unwrap_or_else(|e| panic!("WGSL parse error: {e}"));

            let mut validator = naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::empty(),
            );
            validator
                .validate(&module)
                .unwrap_or_else(|e| panic!("WGSL validation error: {e}"));
        }
    }
}

pub use inner::{GpuBackend, GpuCullMode, GpuFxParams};
