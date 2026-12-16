//! X60.3 — 16 Procedural City Bridges, Suspension Viaducts & Canal Crossings.
use super::*;

pub fn generate_bridge_tile(ctx:&Context<'_>,o:&mut Chunk,kind:u8){
    let g=ctx.g;let lod=ctx.lod;
    let water_col=if matches!(g.family,130|148){0x26759c}else if g.family==135{0x2b5954}else{0x1e4a69};
    o.mesh.face(vec3(16.,-2.2,16.),vz(16.),vx(16.),water_col,WATER);
    let deck_y=0.16f32;
    let steel=if g.family==143||g.family==130{0xc24532}else{0x7d8794};
    let stone=0xd1c6b4;
    o.mesh.block(vec3(16.,deck_y-0.35,16.),vec3(11.6,0.7,32.0),0x52565e,238);
    o.solid(vec3(16.,deck_y-0.08,16.),vec3(11.6,0.16,32.0),0x5e626b,ASPHALT);
    for s in [-1.,1.]{
        o.mesh.block(vec3(16.+s*5.2,deck_y+0.48,16.),vec3(0.18,0.96,32.),stone,STONE_ASHLAR);
        o.wall(vec3(16.+s*5.2,deck_y+0.55,16.),vec3(0.24,1.1,32.));
        if lod==0{
            for p in 0..8{
                let z=2.+p as f32*4.0;
                o.mesh.block(vec3(16.+s*5.2,deck_y+1.1,z),vec3(0.28,0.22,0.28),stone,STONE_ASHLAR);
                if p%2==0{
                    o.mesh.rod(vec3(16.+s*5.2,deck_y+1.2,z),vec3(16.+s*5.2,deck_y+3.8,z),0.06,0x22242a,METAL,6);
                    o.mesh.ball(vec3(16.+s*5.2,deck_y+3.95,z),Vec3::splat(0.16),0xffcc6e,EMIT,8);
                }
            }
        }
    }
    let m=&mut o.mesh;
    match kind%4{
        0=>{
            for s in [-1.,1.]{
                let z_tower=16.0;
                let tx=16.+s*5.4;
                m.block(vec3(tx,14.0,z_tower),vec3(1.1,28.0,1.2),steel,153);
                m.block(vec3(tx,-1.1,z_tower),vec3(2.4,2.8,2.8),0x787670,TILE);
                if lod<=1{
                    let segs=16;
                    let sag=12.5;
                    for i in 0..segs{
                        let u0=(i as f32/segs as f32)*2.0-1.0;
                        let u1=((i+1) as f32/segs as f32)*2.0-1.0;
                        let z0=u0*16.+16.;let z1=u1*16.+16.;
                        let y0=27.5-sag*(1.0-u0*u0);
                        let y1=27.5-sag*(1.0-u1*u1);
                        m.rod(vec3(tx,y0,z0),vec3(tx,y1,z1),0.11,0x9aa2ab,237,6);
                        if lod==0{
                            m.rod(vec3(tx,y0,z0),vec3(tx,deck_y+0.8,z0),0.035,0x9aa2ab,237,5);
                        }
                    }
                }
            }
            // Overhead H-crossbeam clearing walkway cleanly at y=16..27
            m.block(vec3(16.,25.2,16.),vec3(11.6,1.1,1.0),steel,153);
        }
        1=>{
            // Stone Multi-Arch Viaduct beneath deck (Prague / Venice / Alanya aqueduct piers)
            for s in [-1.,1.]{
                for k in 0..3{
                    let pz=5.3+k as f32*10.7;
                    m.block(vec3(16.+s*4.5,-1.2,pz),vec3(1.8,2.6,1.8),stone,239);
                }
            }
        }
        2=>{
            // Cable-Stayed Fan Towers
            for s in [-1.,1.]{
                let tx=16.+s*5.5;
                m.rod(vec3(tx,deck_y,16.),vec3(tx,22.0,16.),0.55,0xdbe0e6,METAL,8);
                if lod==0{
                    for j in -3..=3{
                        if j==0{continue;}
                        m.rod(vec3(tx,21.0,16.),vec3(tx,deck_y+0.9,16.+j as f32*4.2),0.04,0xcbd2da,METAL,5);
                    }
                }
            }
        }
        _=>{
            // Covered Timber / Transit Arch Span
            for s in [-1.,1.]{
                for k in 0..5{
                    let z=4.+k as f32*6.0;
                    m.rod(vec3(16.+s*5.0,deck_y,z),vec3(16.+s*5.0,4.6,z),0.14,0x6e4a32,WOOD,6);
                }
            }
            m.block(vec3(16.,4.75,16.),vec3(10.8,0.28,30.),0x593a28,WOOD);
        }
    }
}
