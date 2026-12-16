#![forbid(unsafe_code)]
use gen_core::*;
use mat::*;
mod threshold;
pub mod catalogue;
pub mod leaks;
pub mod genome_engine;
pub mod puzzles;
pub use catalogue::{AnomalyCatalog,AnomalyDef,Intensity,select_world_anomalies};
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
/// Seed-stable anomalies, surreal monumental landmarks & cross-world leaks.
pub fn dress(ctx:&Context<'_>,o:&mut Chunk){
    let g=ctx.g;if ctx.lod>1||g.flat()||matches!(g.kind,Kind::Home|Kind::Parallel|Kind::Check|Kind::Test){return}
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
    // Cross-world style leaks
    leaks::stamp_leaks(ctx,o);

    let active=select_world_anomalies(g);
    let m=&mut o.mesh;
    if ctx.has_portal(){
        let anchor=vec3(8.5,0.2,13.5);
        if ctx.clear(anchor,2.6){
            for &aid in &active{
                if let Some(def)=AnomalyCatalog::global().get(aid){
                    build_effect(m,&def.effect,anchor,g,&mut r);
                }
            }
        }
        // Fallback legacy geometric anomaly when g.anomaly is set without detailed effect geometry
        if active.is_empty()&&g.anomaly!=0{
            let p=vec3(10.,4.3,14.);
            match g.anomaly{
                1|4=>{for s in [-1.,1.]{m.block(p+vx(1.4*s),vec3(0.124,4.8,0.124),g.accent,METAL);
                    m.block(p+vy(2.4*s),vec3(2.92,0.125,0.13),g.accent,METAL);}
                    m.face(p,vx(1.392),vy(2.38),g.sky,SKY);}
                2|5=>{for i in 0..9{
                    let q=p+vy(i as f32*1.81)+polar(i as f32,3.1);
                    let s=rot(i as f32*0.87);m.obb(q,vec3(1.28,0.18,1.28),s,g.leaf,WOOD);
                }}
                _=>for _ in 0..24{m.crystal(p+r.sphere()*3.1,vec3(0.066,0.48,0.066),g.accent,CRYSTAL);}
            }
        }
    }else if !active.is_empty()&&ctx.lod==0{
        let h=hash2(g.id^0x4F4D,ctx.c[0],ctx.c[2]);
        if h%3==0{
            let id=active[(h as usize)%active.len()];
            let px=6.+unit_bits(h,4)*18.;let pz=6.+unit_bits(h,12)*18.;
            let p=vec3(px,0.2,pz);
            if ctx.clear(p,2.5){
                if let Some(def)=AnomalyCatalog::global().get(id){
                    build_effect(m,&def.effect,p,g,&mut r);
                }
            }
        }
    }
}

fn unit_bits(h:u64,shift:u32)->f32{(((h>>shift)&0xff) as f32)/255.0}

fn build_effect(m:&mut Mesh,effect:&str,p:Vec3,g:&Genome,r:&mut Rng){
    match effect{
        "HoverBridge"=>{
            m.block(p+vy(5.2),vec3(8.5,0.45,2.2),g.earth,STONE_ASHLAR);
            for x in [-3.6,3.6]{m.block(p+vec3(x,5.7,0.),vec3(0.25,0.8,2.2),g.accent,STONE_ASHLAR);}
        }
        "GiantFork"=>{
            let base=p+vy(0.4);
            m.rod(base,base+vy(22.),0.28,0xd4d9df,CHROME,8);
            m.block(base+vy(22.5),vec3(3.2,0.45,0.35),0xd4d9df,CHROME);
            for sx in [-1.35,-0.45,0.45,1.35]{
                m.rod(base+vec3(sx,22.7,0.),base+vec3(sx,28.5,0.),0.14,0xd4d9df,CHROME,6);
            }
        }
        "GiantCups"=>{
            for i in 0..5{
                let off=vec3(r.range(-0.3,0.3),i as f32*3.4,r.range(-0.3,0.3));
                m.tube(p+off,p+off+vy(3.4),1.4,1.8,if i%2==0{0xf2ece1}else{g.accent},PORCELAIN_WHITE,10);
            }
        }
        "GiantKey"=>{
            m.ring(p+vy(14.),Vec3::Z,2.4,0.36,0xd1a752,BRASS_POLISHED,12);
            m.rod(p+vy(1.2),p+vy(12.),0.32,0xd1a752,BRASS_POLISHED,8);
            m.block(p+vec3(1.1,2.2,0.),vec3(1.8,1.1,0.3),0xd1a752,BRASS_POLISHED);
        }
        "GiantClock"|"ClockTower"=>{
            m.block(p+vy(4.2),vec3(3.8,8.4,3.8),0x6e472c,WALNUT_VENEER);
            m.rod(p+vec3(0.,6.2,1.92),p+vec3(0.,6.2,2.04),1.45,0xf6f0e4,PORCELAIN_WHITE,12);
        }
        "GiantChair"=>{
            m.block(p+vy(3.8),vec3(4.2,0.45,4.2),g.earth,OAK_PLANKS);
            for sx in [-1.8,1.8]{for sz in [-1.8,1.8]{m.block(p+vec3(sx,1.9,sz),vec3(0.4,3.8,0.4),g.earth,OAK_PLANKS);}}
            m.block(p+vec3(0.,7.0,-1.8),vec3(4.2,6.4,0.4),g.earth,OAK_PLANKS);
        }
        "GiantMarble"|"ObsidianDisc"=>{
            m.ball(p+vy(3.2),Vec3::splat(3.1),g.accent,GLASS_CLEAR,12);
        }
        "InvertedHouse"|"InvertedSpire"=>{
            let c=p+vy(9.5);
            m.block(c,vec3(4.6,3.4,4.2),0xd6ccb8,PLASTER_STUCCO);
            let peak=c-vy(4.6);
            let pts=[c+vec3(-2.6,-1.7,-2.4),c+vec3(2.6,-1.7,-2.4),c+vec3(2.6,-1.7,2.4),c+vec3(-2.6,-1.7,2.4)];
            for i in 0..4{m.tri(pts[i],peak,pts[(i+1)%4],0x9e4c3a,ROOF_TILE_CLAY);}
        }
        "EmptyWardrobe"=>{
            // Rare Room Zero callback: silent open wooden wardrobe standing alone in open air
            m.block(p+vy(1.15),vec3(1.5,2.3,0.14),0x6b452d,OAK_PLANKS);
            for sx in [-0.72,0.72]{m.block(p+vec3(sx,1.15,0.42),vec3(0.12,2.3,0.86),0x6b452d,OAK_PLANKS);}
            m.block(p+vec3(0.,2.3,0.42),vec3(1.56,0.12,0.9),0x6b452d,OAK_PLANKS);
        }
        "BedroomScreen"=>{
            // Rare Room Zero monitor screen glowing in the landscape
            m.block(p+vy(1.2),vec3(1.6,1.1,0.12),0x1c1e26,METAL);
            m.face(p+vec3(0.,1.2,0.08),vx(0.72),vy(0.45),0x7ec8ff,SCREEN);
        }
        "FieldDoor"|"SkyFrame"=>{
            for sx in [-1.,1.]{m.block(p+vec3(1.1*sx,1.8,0.),vec3(0.18,3.6,0.22),0xd6ccb8,OAK_PLANKS);}
            m.block(p+vy(3.6),vec3(2.4,0.22,0.24),0xd6ccb8,OAK_PLANKS);
            m.face(p+vy(1.8),vx(1.0),vy(1.75),g.sky,SKY);
        }
        "StairNowhere"|"MirrorStair"=>{
            for s in 0..10{
                m.block(p+vec3(0.,0.28+s as f32*0.36,s as f32*0.44),vec3(1.8,0.24,0.46),0xcfc8bc,STONE_ASHLAR);
            }
        }
        "MirrorMonolith"|"MirrorHall"=>{
            m.block(p+vy(2.4),vec3(2.1,4.8,0.18),0xdbe6f0,MIRROR_INFINITE);
        }
        "CrystalTree"|"LanternTree"|"UpsideTree"=>{
            if effect=="UpsideTree"{
                m.ball(p+vy(2.2),vec3(2.6,1.8,2.6),g.leaf,LEAF,8);
                m.tube(p+vy(3.2),p+vy(7.5),0.45,0.15,0x6e4a35,BARK_OAK,6);
            }else{
                m.tube(p,p+vy(4.2),0.32,0.16,0xdde6ef,CRYSTAL_CUT,6);
                m.crystal(p+vy(5.2),vec3(1.9,2.2,1.9),g.accent,CRYSTAL_CUT);
            }
        }
        "ChromeTree"=>{
            m.tube(p,p+vy(4.5),0.34,0.18,0xd9dfe6,CHROME,7);
            m.ball(p+vy(5.0),vec3(2.2,1.9,2.2),0xd9dfe6,CHROME,8);
        }
        "MengerCube"=>{
            for x in [-1,0,1]{for y in [0,1,2]{for z in [-1,0,1]{
                let zeros=((x==0) as u8)+((y==1) as u8)+((z==0) as u8);
                if zeros<=1{m.block(p+vec3(x as f32*1.4,0.7+y as f32*1.4,z as f32*1.4),Vec3::splat(1.36),g.accent,STONE_ASHLAR);}
            }}}
        }
        "FieldPicnic"|"FieldRadio"|"PhoneBooth"=>{
            m.block(p+vy(1.2),vec3(1.1,2.4,1.1),0xb8372c,GLASS_CLEAR);
            m.block(p+vy(2.45),vec3(1.2,0.2,1.2),0xb8372c,STEEL_BRUSHED);
        }
        _=>{
            for k in 0..3{
                m.crystal(p+vec3(k as f32*0.8-0.8,1.5+k as f32*0.6,0.),vec3(0.28,1.2,0.28),g.accent,CRYSTAL);
            }
        }
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn anomalies_160_and_constraints(){
        let cat=AnomalyCatalog::global();
        assert_eq!(cat.defs.len(),376);
        let c=Catalog::default();
        for seed in 0..200u64{
            let g=c.showcase((seed%184) as u8+1,seed+10);
            let sel=select_world_anomalies(&g);
            let intense=sel.iter().filter(|&&id|cat.get(id).is_some_and(|d|d.intensity==Intensity::Intense)).count();
            assert!(intense<=2,"exceeded max 2 Intense anomalies");
            for (i,&a) in sel.iter().enumerate(){
                let da=cat.get(a).unwrap();
                for &b in &sel[i+1..]{
                    assert!(!da.incompatible.contains(&b),"incompatible anomalies {a} & {b}");
                }
            }
        }
    }
    #[test]
    fn leaks_and_anomalies_keep_arrival_clear(){
        let cat=Catalog::default();
        let mut g=cat.showcase(4,99);
        g.leakiness=0.95;g.anomaly=4;g.world_anomalies=vec![4,21,86];
        let mut chunk=Chunk::default();
        let ctx=Context::new(&g,ORIGIN,0);
        dress(&ctx,&mut chunk);
        assert!(!chunk.mesh.v.is_empty());
        let spawn=vec3(16.,0.9,25.5);
        for s in &chunk.solids{
            assert!(!s.contains(spawn),"anomaly solid blocked arrival");
        }
    }
}
