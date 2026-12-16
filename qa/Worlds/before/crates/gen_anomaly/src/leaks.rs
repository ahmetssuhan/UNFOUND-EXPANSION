use gen_core::*;
use mat::*;

/// Cross-world leaks (X15.4): stamp fragments from a donor style into foreign-style chunks.
/// Never leaks Room Zero or mother voice lines.
pub fn stamp_leaks(ctx:&Context<'_>,o:&mut Chunk){
    let g=ctx.g;
    if ctx.lod>1||matches!(g.kind,Kind::Home|Kind::Parallel|Kind::Flat|Kind::Check|Kind::Test){return;}
    if g.leakiness<0.15&&g.splice==0{return;}
    let mut r=ctx.rng(Label::Anomaly);
    let h=hash2(g.id^0x1EAF,ctx.c[0],ctx.c[2]);
    let prob=(g.leakiness*0.42+if g.splice!=0{0.18}else{0.}).clamp(0.,0.75);
    if (h%1000) as f32/1000.0>prob{return;}

    let donor_style=((g.splice.wrapping_add((h%19) as u8))%24).max(1);
    let donor_style=if donor_style==g.style{(donor_style+3)%24}else{donor_style};
    let px=if (h&1)==0{5.8+r.f()*3.5}else{22.6+r.f()*3.5};
    let pz=6.5+r.f()*18.5;
    let p=vec3(px,0.1,pz);
    if !ctx.clear(p,2.8){return;}

    let first=o.mesh.index();
    let kind=(h>>5)%5;
    match kind{
        0=>{ // Neon cityscape girder fragment floating over grass/desert
            o.mesh.block(p+vy(1.9),vec3(0.24,3.8,0.24),0x2b3042,METAL);
            o.mesh.block(p+vy(3.7)+vx(0.9),vec3(2.0,0.22,0.22),g.accent,NEON);
        }
        1=>{ // Pixelated voxel staircase stub
            for step in 0..4{
                o.mesh.block(p+vec3(step as f32*0.45,0.25+step as f32*0.45,0.),vec3(0.45,0.45,0.85),blend(g.leaf,g.accent,step as f32*0.25),PIXEL);
            }
        }
        2=>{ // Brass clockwork wheel embedded sideways in earth
            o.mesh.ring(p+vy(1.1),vec3(0.,0.2,1.).normalize(),1.35,0.18,0xd1a752,BRASS_GEARWORK,12);
        }
        3=>{ // Stained-glass cathedral spire cap
            o.mesh.tube(p,p+vy(2.9),0.75,0.08,0x4ea6d9,GLASS_STAINED,6);
        }
        _=>{ // Blueprint origami prism cluster
            for k in 0..3{
                o.mesh.crystal(p+vec3(k as f32*0.55-0.55,1.1+k as f32*0.2,0.),vec3(0.24,0.85,0.24),0x67b8ff,PORTAL);
            }
        }
    }
    // Tag all vertices of this leaked fragment with the donor world render style!
    o.mesh.set_style_override(first,donor_style);
}
