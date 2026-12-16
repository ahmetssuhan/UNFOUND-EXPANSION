@group(0) @binding(0) var atlas:texture_2d<f32>;
@group(0) @binding(1) var font_filter:sampler;
struct Text{@builtin(position) pos:vec4f,@location(0) uv:vec2f,@location(1) color:vec4f}
@vertex fn gui(@location(0) p:vec2f,@location(1) uv:vec2f,@location(2) color:vec4f)->Text{
    return Text(vec4f(p,0.,1.),uv,vec4f(color.rgb*color.rgb,color.a));
}
@fragment fn letter(in:Text)->@location(0) vec4f{
    let pixel=textureSample(atlas,font_filter,in.uv);
    return vec4f(in.color.rgb*pixel.rgb,in.color.a*pixel.a);
}
