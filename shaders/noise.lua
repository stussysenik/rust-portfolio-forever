-- Noise Shader
-- GPU-accelerated noise generation for backgrounds

shader {
  name = "noise",
  type = "fragment",
  
  uniforms = {
    time = "f32",
    resolution = "vec2<f32>",
    scale = "f32",
    octaves = "i32",
  },
  
  wgsl = [[
    // Simplex noise function
    fn hash2(p: vec2<f32>) -> vec2<f32> {
      let k = vec2<f32>(0.3183099, 0.3678794);
      let n = p * k + k.yx;
      return fract(n * fract(n * k.x));
    }
    
    fn noise(p: vec2<f32>) -> f32 {
      let i = floor(p);
      let f = fract(p);
      let u = f * f * (3.0 - 2.0 * f);
      
      let n = mix(
        mix(dot(hash2(i + vec2<f32>(0.0, 0.0)), f - vec2<f32>(0.0, 0.0)),
            dot(hash2(i + vec2<f32>(1.0, 0.0)), f - vec2<f32>(1.0, 0.0)), u.x),
        mix(dot(hash2(i + vec2<f32>(0.0, 1.0)), f - vec2<f32>(0.0, 1.0)),
            dot(hash2(i + vec2<f32>(1.0, 1.0)), f - vec2<f32>(1.0, 1.0)), u.x),
        u.y
      );
      
      return n * 0.5 + 0.5;
    }
    
    fn fbm(p: vec2<f32>, octaves: i32) -> f32 {
      var value = 0.0;
      var amplitude = 0.5;
      var frequency = 1.0;
      
      for (var i = 0; i < octaves; i = i + 1) {
        value = value + amplitude * noise(p * frequency);
        amplitude = amplitude * 0.5;
        frequency = frequency * 2.0;
      }
      
      return value;
    }
    
    @fragment
    fn fs_main(@builtin(position) fragCoord: vec4<f32>) -> @location(0) vec4<f32> {
      let uv = fragCoord.xy / uniforms.resolution;
      
      let t = uniforms.time * 0.1;
      let n = fbm(uv * uniforms.scale + vec2<f32>(t, t * 0.5), uniforms.octaves);
      
      // Gradient color based on noise
      let color1 = vec3<f32>(0.1, 0.2, 0.4);
      let color2 = vec3<f32>(0.4, 0.2, 0.5);
      let color = mix(color1, color2, n);
      
      return vec4<f32>(color, 1.0);
    }
  ]]
}
