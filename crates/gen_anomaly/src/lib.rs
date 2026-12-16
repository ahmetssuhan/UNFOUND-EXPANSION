#![forbid(unsafe_code)]
use gen_core::*;
use mat::*;
mod threshold;
pub const GEN_VERSION:u32=1;
pub fn center(g:&Genome)->Vec3{
    g.gate()
}
pub fn noun(g:&Genome)->&'static str{
    match g.kind{
        Kind::Grove if matches!(g.family,2|16|33|50)=>"shrine",Kind::Grove if g.family==15=>"coral arch",Kind::Grove|Kind::Cave if matches!(g.family,12|21)=>"mushroom ring",
        Kind::Grove|Kind::Cave=>"hollow",Kind::Pixel=>"glitch tree",Kind::Void=>"event horizon",Kind::Flat=>"page corner",
        Kind::Tower=>"express lift",Kind::Urban if g.family==5=>"clock",Kind::Urban if g.family==4=>"television",
        Kind::Urban if matches!(g.family,3|27)=>"arcade",Kind::Urban if g.family==25=>"lift",
        Kind::Rooms|Kind::Urban=>"mirror",_ if matches!(g.family,11|14|18|19|36|41|53|58)=>"geode",_=>"rift",
    }
}
pub fn threshold(ctx:&Context<'_>,o:&mut Chunk){
    let g=ctx.g;let p=center(g);let first=o.mesh.index();let id=child(ctx.seed,Label::Threshold,0);
    let c=match g.family{3|8|45=>0x76ddff,5|16|2|23|7=>0xffad43,4=>0xbadea9,1=>0x52fed3,_=>blend(g.accent,0x95ffff,0.29)};
    o.object(p,vec3(2.18,3.33,1.29),Action::Portal,id);
    let rotation=rot(-g.gate_yaw());
    o.light(p+rotation*vz(0.49),c,2.96,4.8);
    threshold::build(&mut o.mesh,p,ctx);
    let mut r=ctx.rng(Label::Threshold);
    for _ in 0..54{
        let a=polar(r.f()*TAU,r.range(1.09,2.68));let q=p+a+vy(r.range(-1.46,2.41));
        o.mesh.crystal(q,Vec3::splat(r.range(0.009,0.029)),c,DUST);
    }
    o.mesh.transform(first,p-rotation*p,rotation,Vec3::ONE);
    if !g.flat()&&!g.space(){
        for s in [-1.,1.]{o.wall(p+rotation*vx(1.258*s),vec3(0.386,3.342,0.56));}
    }
}
/// A light, seed-stable interruption of the dominant architectural language.
pub fn dress(ctx:&Context<'_>,o:&mut Chunk){
    let g=ctx.g;if ctx.lod>1||g.flat(){return}
    let mut r=ctx.rng(Label::Anomaly);
    if g.splice!=0&&r.chance(0.48){
        let p=vec3(r.f()*32.,r.range(13.,38.),r.f()*32.);
        let m=&mut o.mesh;
        match g.splice{
            1|32=>for i in 0..11{m.block(p+r.sphere()*2.6,Vec3::splat(1.77),if i%2==0{g.accent}else{g.leaf},PIXEL);},
            2|21=>{m.tube(p,p+vy(6.),3.1,0.447,0x625442,BARK,7);m.ball(p+vy(6.),vec3(6.,2.61,6.),g.leaf,LEAF,9);}
            3|5=>{m.block(p,vec3(3.2,18.,3.2),g.earth,WINDOW);m.ring(p,Vec3::Y,3.7,0.23,g.accent,NEON,16);}
            _=>for k in 1..=5{m.ring(p,vec3(0.26,k as f32*0.28,1.).normalize(),4.6,0.041,g.accent,EMIT,32);}
        }
    }
    if g.anomaly==0||!ctx.has_portal(){return}
    let m=&mut o.mesh;
    let p=vec3(10.,4.3,14.);
    match g.anomaly{
        1|4=>{for s in [-1.,1.]{m.block(p+vx(1.4*s),vec3(0.124,4.8,0.124),g.accent,METAL);
            m.block(p+vy(2.4*s),vec3(2.92,0.125,0.13),g.accent,METAL);}
            m.face(p,vx(1.392),vy(2.38),g.sky,SKY);}
        2|5=>{for i in 0..9{
            let q=p+vy(i as f32*1.81)+polar(i as f32,3.1);
            let s=rot(i as f32*0.87);m.obb(q,vec3(1.28,0.18,1.28),s,g.leaf,WOOD);
            m.obb(q+s*vz(0.57)+vy(0.55),vec3(1.28,1.28,0.16),s,g.leaf,WOOD);
            for a in [-0.54,0.54]{for b in [-0.54,0.54]{m.obb(q+s*vec3(a,-0.616,b),vec3(0.11,1.21,0.11),s,g.leaf,WOOD);}}
        }}
        _=>for _ in 0..36{m.crystal(p+r.sphere()*3.1,vec3(0.066,0.48,0.066),g.accent,CRYSTAL);}
    }
}
