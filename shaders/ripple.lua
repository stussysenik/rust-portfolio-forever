-- Ripple Shader
-- Lua source that compiles to WGSL for WebGPU

shader {
  name = "ripple",
  type = "fragment",
  
  uniforms = {
    time = "f32",
    resolution = "vec2<f32>",
    mouse = "vec2<f32>",
    amplitude = "f32",
    frequency = "f32",
  },
  
  -- WGSL output will be generated from this Lua description
  wgsl = [[
    @group(0) @binding(0) var<uniform> uniforms: Uniforms;
    
    @fragment
    fn fs_main(@builtin(position) fragCoord: vec4<f32>) -> @location(0) vec4<f32> {
      let uv = fragCoord.xy / uniforms.resolution;
      let center = uniforms.mouse / uniforms.resolution;
      
      let dist = distance(uv, center);
      let ripple = sin(dist * uniforms.frequency - uniforms.time * 3.0) * uniforms.amplitude;
      
      let color = vec3<f32>(
        0.5 + ripple * 0.5,
        0.5 + ripple * 0.3,
        0.8 + ripple * 0.2
      );
      
      // Fade out with distance
      let falloff = 1.0 - smoothstep(0.0, 0.5, dist);
      
      return vec4<f32>(color * falloff, falloff);
    }
  ]]
}
