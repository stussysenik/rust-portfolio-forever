//! Animation Engine Controller
//! 
//! GPU animation orchestration with runtime engine switching

use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};

use crate::{controllers::*, AnimationEngine, AppState};

/// Get current animation engine configuration
pub async fn get_engine(State(state): State<AppState>) -> impl IntoResponse {
    let engine_config = AnimationEngineConfig {
        engine: state.config.animation.default_engine.to_string(),
        gpu_enabled: state.config.animation.gpu_enabled,
        reduced_motion: state.config.animation.respect_reduced_motion,
        max_duration_ms: state.config.animation.max_duration_ms,
        available_engines: vec!["animejs".to_string(), "gsap".to_string()],
        features: AnimationFeatures {
            webgpu: true,
            webgl2: true,
            metal: cfg!(target_os = "macos"),
            compute_shaders: true,
        },
    };
    
    let response = ApiResponse::success(engine_config);
    (StatusCode::OK, Json(response))
}

/// Set animation engine
pub async fn set_engine(
    State(mut state): State<AppState>,
    Json(payload): Json<SetEngineRequest>,
) -> impl IntoResponse {
    // Update engine configuration
    state.config.animation.default_engine = match payload.engine.as_str() {
        "gsap" => AnimationEngine::GSAP,
        _ => AnimationEngine::AnimeJS,
    };
    
    if let Some(gpu) = payload.enable_gpu {
        state.config.animation.gpu_enabled = gpu;
    }
    
    let engine_config = AnimationEngineConfig {
        engine: state.config.animation.default_engine.to_string(),
        gpu_enabled: state.config.animation.gpu_enabled,
        reduced_motion: state.config.animation.respect_reduced_motion,
        max_duration_ms: state.config.animation.max_duration_ms,
        available_engines: vec!["animejs".to_string(), "gsap".to_string()],
        features: AnimationFeatures {
            webgpu: true,
            webgl2: true,
            metal: cfg!(target_os = "macos"),
            compute_shaders: true,
        },
    };
    
    let response = ApiResponse::success(engine_config);
    (StatusCode::OK, Json(response))
}

/// Compile Lua shader to WGSL
pub async fn compile_shader(
    State(state): State<AppState>,
    Json(payload): Json<CompileShaderRequest>,
) -> impl IntoResponse {
    // Validate GPU is enabled
    if !state.config.animation.gpu_enabled {
        let response = ApiResponse::<ShaderCompileResult>::error(
            "GPU_DISABLED",
            "GPU acceleration must be enabled to compile shaders",
        );
        return (StatusCode::BAD_REQUEST, Json(response));
    }
    
    // Compile Lua to WGSL (simplified - would use actual Lua parser)
    let wgsl_output = compile_lua_to_wgsl(&payload.lua_source, &payload.shader_type);
    
    match wgsl_output {
        Ok(wgsl) => {
            let result = ShaderCompileResult {
                shader_id: uuid::Uuid::new_v4().to_string(),
                shader_type: payload.shader_type,
                wgsl_output: wgsl,
                uniforms: payload.uniforms.unwrap_or_default(),
                compiled_at: chrono::Utc::now(),
            };
            let response = ApiResponse::success(result);
            (StatusCode::OK, Json(response))
        }
        Err(e) => {
            let response = ApiResponse::<ShaderCompileResult>::error(
                "COMPILE_ERROR",
                format!("Shader compilation failed: {}", e),
            );
            (StatusCode::BAD_REQUEST, Json(response))
        }
    }
}

/// Compile Lua shader code to WGSL
fn compile_lua_to_wgsl(lua_source: &str, shader_type: &str) -> Result<String, String> {
    // This is a simplified implementation
    // In production, use a proper Lua-to-WGSL transpiler
    
    let wgsl_template = match shader_type {
        "vertex" => r#"
@group(0) @binding(0) var<uniform> uniforms: Uniforms;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>,
};

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;
    output.position = uniforms.mvp * vec4<f32>(input.position, 1.0);
    output.uv = input.uv;
    return output;
}
"#,
        "fragment" => r#"
@group(0) @binding(1) var texture_sampler: sampler;
@group(0) @binding(2) var texture: texture_2d<f32>;

@fragment
fn fs_main(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    return textureSample(texture, texture_sampler, uv);
}
"#,
        "compute" => r#"
@group(0) @binding(0) var<storage, read> input_buffer: array<f32>;
@group(0) @binding(1) var<storage, read_write> output_buffer: array<f32>;

@compute @workgroup_size(64)
fn cs_main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let index = global_id.x;
    if (index >= arrayLength(&input_buffer)) {
        return;
    }
    output_buffer[index] = input_buffer[index] * 2.0;
}
"#,
        _ => return Err("Unknown shader type".to_string()),
    };
    
    Ok(wgsl_template.to_string())
}

// Request/Response types

#[derive(Debug, Serialize)]
pub struct AnimationEngineConfig {
    pub engine: String,
    pub gpu_enabled: bool,
    pub reduced_motion: bool,
    pub max_duration_ms: u32,
    pub available_engines: Vec<String>,
    pub features: AnimationFeatures,
}

#[derive(Debug, Serialize)]
pub struct AnimationFeatures {
    pub webgpu: bool,
    pub webgl2: bool,
    pub metal: bool,
    pub compute_shaders: bool,
}

#[derive(Debug, Deserialize)]
pub struct SetEngineRequest {
    pub engine: String,
    pub enable_gpu: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct CompileShaderRequest {
    pub name: String,
    #[serde(rename = "type")]
    pub shader_type: String,
    pub lua_source: String,
    pub uniforms: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct ShaderCompileResult {
    pub shader_id: String,
    pub shader_type: String,
    pub wgsl_output: String,
    pub uniforms: serde_json::Value,
    pub compiled_at: chrono::DateTime<chrono::Utc>,
}
