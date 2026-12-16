@group(0) @binding(0) var<storage,read_write> values:array<vec4u>;
@compute @workgroup_size(64) fn verify(@builtin(global_invocation_id) id:vec3u){
    let i=id.x;
    if i<arrayLength(&values){let d=values[i];values[i]=vec4u(pcg3d(d.xyz),pcg(d.w));}
}
