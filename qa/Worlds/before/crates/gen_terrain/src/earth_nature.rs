//! X63 & X49 / MX-94 — Parallel Earth Natural Landscapes (F-153..F-176) & Micro-Scale (F-177..F-184).
use super::*;

pub fn dress_landforms(ctx:&Context<'_>,o:&mut Chunk){
    let g=ctx.g;let f=g.family;let lod=ctx.lod;
    if lod>1{return;}
    let mut r=ctx.rng(Label::Terrain);
    match f{
        153=>{
            // Cappadocia Fairy Chimneys (weathered volcanic tuff cones + basalt mushroom caps)
            let count=if lod==0{5}else{2};
            for _ in 0..count{
                let p=vec3(r.range(3.,29.),0.,r.range(3.,29.));
                if !ctx.clear(p,2.8){continue;}
                let y=height(g,ctx.c,p.x,p.z);
                let h=r.range(5.5,14.5);let rad=r.range(1.1,2.4);
                o.mesh.tube(vec3(p.x,y-0.5,p.z),vec3(p.x,y+h,p.z),rad,rad*0.26,0xd1a484,202,9);
                o.mesh.ball(vec3(p.x,y+h+0.25,p.z),vec3(rad*0.52,rad*0.32,rad*0.52),0x5c473b,ROCK,8);
                o.wall(vec3(p.x,y+h*0.5,p.z),vec3(rad*1.4,h,rad*1.4));
            }
        }
        154=>{
            // Pamukkale Terraced White Travertine Shelves w/ Turquoise Thermal Pools
            for k in 0..if lod==0{4}else{2}{
                let p=vec3(6.5+k as f32*6.2,0.,if k%2==0{7.0}else{24.5});
                if !ctx.clear(p,3.2){continue;}
                let y=height(g,ctx.c,p.x,p.z);
                o.mesh.rod(vec3(p.x,y-0.3,p.z),vec3(p.x,y+0.35,p.z),2.7,0xf2f0ea,201,14);
                o.mesh.rod(vec3(p.x,y+0.33,p.z),vec3(p.x,y+0.38,p.z),2.25,0x4dc7e0,WATER,14);
            }
        }
        168|175=>{
            // Guilin & Halong Vertical Limestone Karst Towers
            for _ in 0..if lod==0{3}else{1}{
                let p=vec3(r.range(4.,28.),0.,r.range(4.,28.));
                if !ctx.clear(p,3.6){continue;}
                let y=height(g,ctx.c,p.x,p.z);
                let h=r.range(14.,28.);let rad=r.range(2.2,4.2);
                o.mesh.tube(vec3(p.x,y-1.,p.z),vec3(p.x,y+h,p.z),rad,rad*0.65,0x586e54,208,10);
                o.mesh.ball(vec3(p.x,y+h,p.z),vec3(rad*0.8,rad*0.6,rad*0.8),0x3c7849,LEAF,8);
                o.wall(vec3(p.x,y+h*0.5,p.z),vec3(rad*1.4,h,rad*1.4));
            }
        }
        177..=184=>{
            // X49 Micro-Scale Monumental Close-Up Props (huge dewdrops, clockwork gears, sand-grains, pollen spheres)
            let count=if lod==0{6}else{2};
            for k in 0..count{
                let p=vec3(r.range(3.,29.),0.,r.range(3.,29.));
                if !ctx.clear(p,2.6){continue;}
                let y=height(g,ctx.c,p.x,p.z);
                match f{
                    177=>o.mesh.ball(vec3(p.x,y+0.9,p.z),Vec3::splat(r.range(0.55,1.25)),0xbdeeff,241,12),
                    178=>o.mesh.ring(vec3(p.x,y+1.8,p.z),Vec3::Z,2.2,0.34,0xc2933e,METAL,16),
                    180=>o.mesh.crystal(vec3(p.x,y+2.2,p.z),vec3(0.45,2.4,0.45),0xf0f8ff,242),
                    182=>o.mesh.block(vec3(p.x,y+0.12,p.z),vec3(3.8,0.22,0.75),0xebb93b,243),
                    _=>{o.mesh.ball(vec3(p.x,y+1.2+k as f32*0.2,p.z),Vec3::splat(0.85),g.accent,232,10);}
                }
            }
        }
        _=>{}
    }
}
