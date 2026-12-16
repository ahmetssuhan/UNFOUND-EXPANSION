//! X60.4 — 24 Urban Park Archetypes (P-01..P-24) with MX-87 winding gravel paths,
//! octagonal fountains, slatted wooden benches, pergolas, lanterns, and leafy canopies.
use super::*;

pub fn park_name(id:u8)->&'static str{
    const NAMES:[&str;24]=[
        "Sunken Marble Fountain Plaza","Cherry-Blossom Canal Walk","Palm Harbor Esplanade","Birch Lawn Meadow",
        "Stone Pergola Rose Garden","Botanical Glass Conservatory","Cedar Moss Shrine Garden","Bandstand Green",
        "Olive Terrace Courtyard","Tile-Inlaid Moorish Patio","Terraced Linden Promenade","Clocktower Civic Green",
        "Ginkgo Avenue Square","Coastal Tamarisk Walk","Granite Reflecting Pool","Wisteria Trellis Lawn",
        "Plane-Tree Cafe Square","Old Cistern Sculpture Court","Alpine Pine Pocket Park","Azulejo Pergola Overlook",
        "Harbor Breakwater Lawn","Reed Pond Footbridge Park","Copper Gazebos Mall","Lantern Mulberry Walk",
    ];
    NAMES[id as usize%NAMES.len()]
}

pub fn build_urban_park(ctx:&Context<'_>,o:&mut Chunk,style_idx:u8){
    let g=ctx.g;let lod=ctx.lod;
    o.mesh.face(vec3(16.,0.,16.),vz(16.),vx(16.),0x457d3f,137);
    o.mesh.face(vec3(16.,0.015,16.),vz(16.),vx(2.6),0xbab09c,250);
    o.mesh.face(vec3(16.,0.016,16.),vx(16.),vz(2.2),0xbab09c,250);
    if lod<=1{
        for i in 0..16{
            let t=i as f32/15.;
            let z=1.5+t*29.;
            let x1=8.2+(t*TAU).sin()*2.4;
            let x2=23.8-(t*TAU).sin()*2.4;
            o.mesh.face(vec3(x1,0.018,z),vx(0.95),vz(1.15),0xc2b8a3,250);
            o.mesh.face(vec3(x2,0.018,z),vx(0.95),vz(1.15),0xc2b8a3,250);
        }
    }
    for &(fx,fz) in &[(8.2f32,8.2f32),(23.8f32,23.8f32)]{
        if !ctx.clear(vec3(fx,0.2,fz),3.6){continue;}
        match style_idx%3{
            0=>{
                o.mesh.ring(vec3(fx,0.24,fz),Vec3::Y,2.1,0.28,0xe6e4de,251,12);
                o.mesh.rod(vec3(fx,0.05,fz),vec3(fx,0.34,fz),1.95,0x3d88a8,WATER,12);
                o.mesh.rod(vec3(fx,0.0,fz),vec3(fx,1.45,fz),0.28,0xe6e4de,251,10);
                o.mesh.rod(vec3(fx,1.35,fz),vec3(fx,1.52,fz),0.72,0xe6e4de,251,12);
                o.wall(vec3(fx,0.4,fz),vec3(4.3,0.9,4.3));
            }
            1=>{
                for sx in [-1.5,1.5]{for sz in [-1.5,1.5]{
                    o.mesh.rod(vec3(fx+sx,0.,fz+sz),vec3(fx+sx,2.85,fz+sz),0.11,0x7d563b,252,6);
                }}
                for k in -2..=2{
                    o.mesh.block(vec3(fx,2.92,fz+k as f32*0.72),vec3(3.6,0.12,0.14),0x7d563b,252);
                }
                o.mesh.ball(vec3(fx,3.15,fz),vec3(1.9,0.42,1.9),0x9b82cf,234,8);
            }
            _=>{
                o.mesh.block(vec3(fx,0.1,fz),vec3(3.6,0.2,3.6),0xaab0b8,253);
                o.mesh.rod(vec3(fx,0.2,fz),vec3(fx,1.3,fz),0.36,0x6e6a64,STONE_ASHLAR,8);
                o.mesh.ball(vec3(fx,1.72,fz),Vec3::splat(0.44),0x4f7868,251,10);
                o.wall(vec3(fx,0.8,fz),vec3(1.1,1.8,1.1));
            }
        }
    }
    let tree_coords=[vec3(4.2,0.,24.2),vec3(27.8,0.,7.8),vec3(27.5,0.,16.0),vec3(4.5,0.,16.0),vec3(8.5,0.,24.5),vec3(23.5,0.,7.5)];
    let canopy_col=match style_idx%5{
        0=>0x457d3f,1=>0xf5c4d2,2=>0xe6bf3a,3=>0x3e663b,_=>g.leaf,
    };
    for tp in tree_coords{
        if !ctx.clear(tp,2.8){continue;}
        o.mesh.rod(tp,tp+vy(3.2),0.19,0x6e543f,BARK,6);
        o.mesh.ball(tp+vy(4.2),vec3(1.95,1.65,1.95),canopy_col,LEAF,9);
        if lod==0{
            let bp=tp+vec3(0.,0.,1.5);
            if ctx.clear(bp,1.4){
                o.mesh.block(bp+vy(0.42),vec3(1.65,0.08,0.52),0x916744,51);
                o.mesh.block(bp+vec3(0.,0.68,-0.22),vec3(1.65,0.44,0.07),0x916744,51);
                o.wall(bp+vy(0.35),vec3(1.7,0.75,0.6));
            }
        }
        o.wall(tp+vy(1.5),vec3(0.55,3.0,0.55));
    }
    if lod<=1{
        for &(lx,lz) in &[(13.2f32,8.0f32),(18.8f32,24.0f32)]{
            o.mesh.rod(vec3(lx,0.,lz),vec3(lx,3.4,lz),0.075,0x2e3036,230,6);
            o.mesh.ball(vec3(lx,3.55,lz),Vec3::splat(0.18),0xffd98a,EMIT,8);
            o.light(vec3(lx,3.5,lz),0xffd98a,5.5,7.0);
        }
    }
}
