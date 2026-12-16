// M-02, Jarzynski & Olano (2020), S-13.
fn pcg(x: u32) -> u32 {
    let s = x*747796405u+2891336453u;
    let w = ((s>>((s>>28u)+4u))^s)*277803737u;
    return (w>>22u)^w;
}
fn pcg3d(x:vec3u)->vec3u{
    var v=x*1664525u+vec3u(1013904223u);
    v.x+=v.y*v.z;v.y+=v.z*v.x;v.z+=v.x*v.y;
    v^=v>>vec3u(16u);
    v.x+=v.y*v.z;v.y+=v.z*v.x;v.z+=v.x*v.y;
    return v;
}
fn random(x:vec2i)->f32{
    return f32(pcg(bitcast<u32>(x.x)*198491317u ^ (bitcast<u32>(x.y)*6542989u))>>8u)/16777216.0;
}
fn noise(p:vec2f)->f32{
    let i=vec2i(floor(p));let f=fract(p);let u=f*f*(3.-2.*f);
    return mix(mix(random(i),random(i+vec2i(1,0)),u.x),mix(random(i+vec2i(0,1)),random(i+vec2i(1,1)),u.x),u.y);
}
fn fbm(p:vec2f)->f32{
    let k=mat2x2f(1.68,-1.23,1.23,1.68);
    let q=k*p+11.;let r=k*q-17.;
    return .53*noise(p)+.27*noise(q)+.135*noise(r)+.065*noise(k*r);
}
