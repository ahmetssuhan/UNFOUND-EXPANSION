struct Frame {
    vp:mat4x4f, inv:mat4x4f, shadow:mat4x4f,
    eye:vec4f, sun:vec4f, sky:vec4f, haze:vec4f, accent:vec4f, ambient:vec4f,
    params:vec4f, lens:vec4f, output:vec4f, origin:vec4f, gate:vec4f, options:vec4f, aperture:vec4f,
    zone:vec4f, recipe:vec4f, grading:vec4f, bubble:vec4f,
    light_pos:array<vec4f,32>, light_rgb:array<vec4f,32>
}
@group(0) @binding(0) var<uniform> f:Frame;
const TAU=6.28318530718;
const PI=3.14159265359;
fn sat(v:f32)->f32{return clamp(v,0.,1.);}
fn sq(v:f32)->f32{return v*v;}
fn luma(c:vec3f)->f32{return dot(c,vec3f(.2126,.7152,.0722));}
fn ramp(a:f32,b:f32,x:f32)->f32{let v=sat((x-a)/(b-a));return v*v*(3.-2.*v);}
fn rot(a:f32)->mat2x2f{let c=cos(a);let s=sin(a);return mat2x2f(c,s,-s,c);}
fn family()->u32{return u32(f.params.x);}
fn style()->u32{return u32(f.params.y);}
fn kind()->u32{return u32(f.params.z);}
fn room()->bool{return kind()==1u||kind()==2u;}
fn night()->bool{return f.sun.w<.55;}
fn rain()->bool{return f.params.w==2.;}
fn time()->f32{return f.eye.w;}
fn ray(uv:vec2f)->vec3f{
    let h=f.inv*vec4f(uv*vec2f(2.,-2.)+vec2f(-1.,1.),.7,1.);
    return normalize(h.xyz/h.w-f.eye.xyz);
}
fn world(uv:vec2f,z:f32)->vec3f{
    let h=f.inv*vec4f(uv*vec2f(2.,-2.)+vec2f(-1.,1.),z,1.);return h.xyz/h.w;
}
struct Screen{@builtin(position) pos:vec4f,@location(0) uv:vec2f}
@vertex fn full(@builtin(vertex_index) i:u32)->Screen{
    let p=vec2f(f32((i<<1u)&2u),f32(i&2u));
    return Screen(vec4f(p*2.-1.,1.,1.),vec2f(p.x,1.-p.y));
}
