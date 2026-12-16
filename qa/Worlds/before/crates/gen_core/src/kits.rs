//! Procedural high-poly parametric architectural kits, profile sweeps (MX-17),
//! lathe primitives, and seeded clutter scattering (MX-10).
use crate::*;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone,Debug,Deserialize)]
pub struct ClutterTable{
    pub id:String,
    pub items:Vec<String>,
    pub max_items:usize,
    pub spacing:f32,
}
#[derive(Clone,Debug,Deserialize)]
struct ClutterFile{
    #[allow(dead_code)]
    version:u32,
    tables:Vec<ClutterTable>,
}
pub struct ClutterCatalog{
    tables:BTreeMap<String,ClutterTable>,
}
impl ClutterCatalog{
    pub fn global()->&'static Self{
        static CACHE:std::sync::OnceLock<ClutterCatalog>=std::sync::OnceLock::new();
        CACHE.get_or_init(||{
            let f:ClutterFile=ron::from_str(include_str!("../../../assets/data/clutter_tables.ron")).expect("clutter_tables.ron");
            let mut tables=BTreeMap::new();
            for t in f.tables{tables.insert(t.id.clone(),t);}
            Self{tables}
        })
    }
    pub fn len(&self)->usize{self.tables.len()}
    pub fn get(&self,id:&str)->Option<&ClutterTable>{self.tables.get(id)}
}

/// MX-17. Revolve a 2D (radius, height) profile around the local Y axis cleanly.
pub fn lathe(m:&mut Mesh,p:Vec3,profile:&[(f32,f32)],c:u32,mat:u8,segs:u32){
    if profile.len()<2||segs<4{return;}
    for k in 0..profile.len()-1{
        let (r0,y0)=profile[k];
        let (r1,y1)=profile[k+1];
        if (y1-y0).abs()<1e-5{continue;}
        if r0<1e-4&&r1<1e-4{continue;}
        m.tube(p+vy(y0),p+vy(y1),r0.max(0.),r1.max(0.),c,mat,segs);
    }
}

/// MX-17. Sweep a rectangular moulding profile around a closed horizontal perimeter with mitres.
pub fn sweep_rect(m:&mut Mesh,p:Vec3,w:f32,d:f32,profile_w:f32,profile_h:f32,c:u32,mat:u8){
    let hw=w*0.5;let hd=d*0.5;let pw=profile_w;
    let corners=[
        (vec3(-hw,0.,-hd),vec3(hw,0.,-hd)),
        (vec3(hw,0.,-hd),vec3(hw,0.,hd)),
        (vec3(hw,0.,hd),vec3(-hw,0.,hd)),
        (vec3(-hw,0.,hd),vec3(-hw,0.,-hd)),
    ];
    for (a,b) in corners{
        let dir=(b-a).normalize_or_zero();
        let len=a.distance(b)+pw;
        let out=dir.cross(Vec3::Y);
        let center=p+(a+b)*0.5+out*(pw*0.5);
        let q=Quat::from_rotation_arc(Vec3::X,dir);
        m.obb(center,vec3(len,profile_h,pw),q,c,mat);
    }
}

/// Draw one of 24 parametric window archetypes (`kind`: 0..=23).
pub fn window_kit(m:&mut Mesh,kind:u8,p:Vec3,w:f32,h:f32,col:u32,trim:u32,glass_mat:u8,lod:u8){
    let k=kind%24;
    let depth=if lod==0{0.14}else{0.07};
    let pane=if k==17{0x74b8cf}else if k==20{0x3df0ff}else{0x1f2d3d};
    let pane_mat=if matches!(k,17|20){mat::GLASS_STAINED}else{glass_mat};
    m.block(p,vec3(w,h,0.06),pane,pane_mat);
    if lod>1{return;}
    // Outer frame casing + sill
    for s in [-1.,1.]{
        m.block(p+vx(s*(w*0.5-0.04))+vz(depth*0.3),vec3(0.08,h,depth),trim,mat::WOOD);
        m.block(p+vy(s*(h*0.5-0.04))+vz(depth*0.35),vec3(w+0.08,0.08,depth*1.2),trim,mat::WOOD);
    }
    match k{
        0|1|13=>m.block(p+vz(depth*0.28),vec3(w-0.08,0.045,depth*0.6),col,mat::WOOD), // sash/casement/dormer crossbar
        2|3=>{ // bay / oriel projecting bow
            m.block(p+vz(0.24),vec3(w*0.72,h*0.92,0.44),col,glass_mat);
        }
        4|6|7=>{ // arched / lancet / rose
            let r=w*0.44;
            m.ring(p+vy(h*0.18)+vz(depth*0.35),Vec3::Z,r,0.045,trim,mat::STONE_ASHLAR,if k==7{16}else{10});
        }
        5|12=>{ // round / porthole
            m.ring(p+vz(depth*0.4),Vec3::Z,w.min(h)*0.44,0.055,trim,mat::BRASS_POLISHED,14);
        }
        8|9|10=>{ // shopfront / curtain wall / ribbon mullions
            let n=if lod==0{3}else{1};
            for i in 1..=n{
                let x=-w*0.5+w*(i as f32/(n+1) as f32);
                m.block(p+vx(x)+vz(depth*0.35),vec3(0.05,h,depth*0.9),trim,mat::STEEL_BRUSHED);
            }
        }
        11|15=>{ // louvred / shuttered
            let bars=if lod==0{5}else{2};
            for j in 0..bars{
                let y=-h*0.36+h*0.72*(j as f32/(bars.max(1) as f32));
                m.obb(p+vy(y)+vz(depth*0.4),vec3(w*0.86,0.04,0.07),Quat::from_rotation_x(-0.35),col,mat::WOOD);
            }
        }
        16|21=>{ // barred / riveted steampunk
            for x in [-w*0.26,0.,w*0.26]{
                m.rod(p+vec3(x,-h*0.46,depth*0.42),p+vec3(x,h*0.46,depth*0.42),0.018,trim,mat::CAST_IRON_ORNATE,6);
            }
        }
        18|19=>{ // broken / boarded
            m.obb(p+vz(depth*0.45),vec3(w*1.02,0.16,0.04),Quat::from_rotation_z(0.18),col,mat::PINE_BOARDS);
            m.obb(p+vy(-0.18)+vz(depth*0.48),vec3(w*0.98,0.14,0.04),Quat::from_rotation_z(-0.14),col,mat::PINE_BOARDS);
        }
        20|22|23=>{ // cyber slit / pixel-cube / organic
            m.block(p+vz(depth*0.42),vec3(w*0.82,0.07,0.04),0x4ce0ff,mat::NEON);
        }
        _=>{}
    }
}

/// Draw one of 16 procedural roof styles (`kind`: 0..=15) over a footprint `w x d`.
pub fn roof_kit(m:&mut Mesh,kind:u8,p:Vec3,w:f32,d:f32,h:f32,col:u32,trim:u32,mat:u8,lod:u8){
    let k=kind%16;
    match k{
        0|1=>{ // gable / hip pitched roof
            let peak=p+vy(h);
            let hw=w*0.52;let hd=d*0.52;
            let c=[p+vec3(-hw,0.,-hd),p+vec3(hw,0.,-hd),p+vec3(hw,0.,hd),p+vec3(-hw,0.,hd)];
            for i in 0..4{m.tri(c[i],c[(i+1)%4],peak,col,mat);}
        }
        2=>{ // mansard stepped roof
            m.tube(p,p+vy(h*0.75),w.max(d)*0.68,w.max(d)*0.48,col,mat,4);
            m.block(p+vy(h*0.82),vec3(w*0.68,0.28,d*0.68),trim,mat::METAL);
        }
        5|6=>{ // dome / onion dome
            m.ball(p+vy(0.1),vec3(w*0.44,h*0.95,d*0.44),col,mat,if lod==0{14}else{8});
            if k==6{m.tube(p+vy(h*0.9),p+vy(h*1.55),0.35,0.04,trim,mat::GOLD_LEAF,8);}
        }
        7=>{ // pagoda upturned eave tiers
            for t in 0..2{
                let sc=1.-t as f32*0.28;
                let y=t as f32*(h*0.55);
                m.block(p+vy(y),vec3(w*sc*1.12,0.22,d*sc*1.12),col,mat);
                m.tube(p+vy(y+0.15),p+vy(y+h*0.62),w*sc*0.5,w*sc*0.18,col,mat,4);
            }
        }
        4|8=>{ // sawtooth / barrel vault
            m.tube(p-vz(d*0.48),p+vz(d*0.48),w*0.48,w*0.48,col,mat,if lod==0{10}else{6});
        }
        11|12=>{ // antenna farm / water tank
            m.block(p+vy(0.2),vec3(w,0.4,d),trim,mat::METAL);
            if k==12{
                for sx in [-1.,1.]{for sz in [-1.,1.]{m.rod(p+vec3(sx*1.1,0.2,sz*1.1),p+vec3(sx*0.9,2.2,sz*0.9),0.09,trim,mat::STEEL_BRUSHED,5);}}
                m.rod(p+vy(2.1),p+vy(4.2),1.65,col,mat::OAK_PLANKS,10);
                m.tube(p+vy(4.2),p+vy(5.0),1.75,0.1,trim,mat::COPPER_VERDIGRIS,10);
            }else{
                m.rod(p+vy(0.3),p+vy(h*2.6),0.09,trim,mat::STEEL_BRUSHED,6);
                m.ball(p+vy(h*2.6),Vec3::splat(0.25),0xff4238,mat::NEON,6);
            }
        }
        13=>{ // glass pyramid
            let peak=p+vy(h*1.1);
            let hw=w*0.48;let hd=d*0.48;
            let c=[p+vec3(-hw,0.,-hd),p+vec3(hw,0.,-hd),p+vec3(hw,0.,hd),p+vec3(-hw,0.,hd)];
            for i in 0..4{m.tri(c[i],c[(i+1)%4],peak,0x9ad8eb,mat::GLASS_CLEAR);}
        }
        _=>{ // flat parapet + trim
            sweep_rect(m,p+vy(0.28),w+0.12,d+0.12,0.22,0.56,trim,mat);
        }
    }
}

/// Parametric prop primitive (`bottles`, `crates`, `books`, `lamps`, `vending`, `cars`).
pub fn prop_kit(m:&mut Mesh,item:&str,p:Vec3,angle:f32,accent:u32,rng:&mut Rng,lod:u8){
    let first=m.index();
    let segs=if lod==0{8}else{5};
    match item{
        "bottle"|"perfume_bottle"|"potion_bottle"|"glass_flask"|"ink_bottle"=>{
            let col=if item.contains("potion"){accent}else{rng.pick(&[0x3c7a5c,0x9c4d3b,0x4c78a8,0xd49c45])};
            let mat=if item.contains("potion"){mat::EMIT}else{mat::GLASS_CLEAR};
            lathe(m,Vec3::ZERO,&[(0.04,0.),(0.045,0.12),(0.018,0.18),(0.018,0.24),(0.024,0.25)],col,mat,segs);
        }
        "mug"|"cup"|"glass_cup"=>{
            m.tube(Vec3::ZERO,vy(0.11),0.038,0.044,rng.pick(&[0xe8dec8,0x4b7d85,accent]),mat::PORCELAIN_WHITE,segs);
        }
        "vase"|"pitcher"|"brass_urn"=>{
            let col=if item=="brass_urn"{0xd1a752}else{rng.pick(&[0x2d779e,0xb55d3f,0xe3e0d8])};
            lathe(m,Vec3::ZERO,&[(0.06,0.),(0.12,0.14),(0.055,0.28),(0.08,0.34)],col,mat::IZNIK_TILE,segs);
        }
        "crate"|"box_medium"|"box_small"|"suitcase"=>{
            let sz=match item{"crate"=>vec3(0.54,0.46,0.54),"suitcase"=>vec3(0.48,0.34,0.18),_=>vec3(0.28,0.20,0.24)};
            m.block(vy(sz.y*0.5),sz,rng.pick(&[0x8c5938,0x734b38,0x9e7d57]),mat::PINE_BOARDS);
        }
        "book"|"book_stack"|"book_row"|"notebook"|"zine_stack"=>{
            let n=if item=="book_stack"{3}else{1};
            for i in 0..n{
                m.obb(vy(0.025+i as f32*0.04),vec3(0.22,0.036,0.16),rot(rng.range(-0.15,0.15)),rng.pick(&[0x26636e,0xb95535,0xeaad5e,accent]),mat::BOOK_CLOTH);
            }
        }
        "lamp"|"table_lamp"|"brass_lantern"=>{
            m.rod(Vec3::ZERO,vy(0.26),0.015,0xd1a752,mat::BRASS_POLISHED,6);
            m.tube(vy(0.22),vy(0.36),0.12,0.07,accent,mat::EMIT,segs);
        }
        "candle"|"pillar_candle"|"taper_bundle"=>{
            m.rod(Vec3::ZERO,vy(0.14),0.022,0xe6dcc8,mat::PAPER_CREAM,6);
            m.crystal(vy(0.165),vec3(0.012,0.026,0.012),0xffb84d,mat::NEON);
        }
        "clock"|"clock_case"|"pocket_watch"=>{
            m.block(vy(0.12),vec3(0.20,0.24,0.09),0x5c3825,mat::WALNUT_VENEER);
            m.rod(vy(0.14)+vz(0.048),vy(0.14)+vz(0.055),0.07,0xf5edd6,mat::PORCELAIN_WHITE,8);
        }
        "gear"|"brass_gauge"|"boiler_valve"=>{
            m.ring(vy(0.06),Vec3::Y,0.11,0.025,0xc2933e,mat::BRASS_GEARWORK,8);
        }
        "crystal"|"crystal_cluster"=>{
            for _ in 0..3{m.crystal(vec3(rng.range(-0.04,0.04),0.09,rng.range(-0.04,0.04)),vec3(0.035,0.11,0.035),accent,mat::CRYSTAL_CUT);}
        }
        "mushroom"|"mushroom_glow"=>{
            m.rod(Vec3::ZERO,vy(0.09),0.02,0xd1c29e,mat::MUSHROOM_GILLS,5);
            m.ball(vy(0.10),vec3(0.075,0.04,0.075),if item=="mushroom_glow"{accent}else{0xbf4d3b},if item=="mushroom_glow"{mat::EMIT}else{mat::MUSHROOM_CAP},6);
        }
        "flower"|"flower_pot"|"plant_small"|"fern"=>{
            m.tube(Vec3::ZERO,vy(0.11),0.055,0.075,0xb55d3f,mat::TERRACOTTA_TILE,6);
            m.ball(vy(0.16),vec3(0.09,0.07,0.09),rng.pick(&[0x568749,accent]),mat::LEAF,6);
        }
        _=>{
            m.block(vy(0.06),vec3(0.14,0.10,0.12),rng.pick(&[0xc29e6d,0x8f8679,accent]),mat::PLASTER_STUCCO);
        }
    }
    m.transform(first,p,rot(angle),Vec3::ONE);
}

/// Parametric parked vehicle generator across 30 shape variants (X9.4).
pub fn car_prop(m:&mut Mesh,p:Vec3,angle:f32,variant:u64,accent:u32){
    let mut r=Rng::new(variant);
    let first=m.index();
    let v=variant%30;
    let body=if v%3==0{shade(accent,variant,0.2)}else{r.pick(&[0x6e3b38,0x3b4d63,0x4b5c49,0x8c7b63,0x2e313a])};
    let len=3.6+((v%5) as f32)*0.32;
    let h=if v%4==0{1.05}else{0.72};
    m.block(vy(0.48),vec3(1.68,h,len),body,mat::STEEL_BRUSHED);
    m.block(vy(0.48+h*0.72)-vz(len*0.08),vec3(1.42,0.56,len*0.54),0x486270,mat::GLASS_CLEAR);
    for sx in [-0.74,0.74]{for sz in [-len*0.33,len*0.33]{
        m.rod(vec3(sx-0.08,0.32,sz),vec3(sx+0.08,0.32,sz),0.32,0x222429,mat::RUBBER,8);
    }}
    m.transform(first,p,rot(angle),Vec3::ONE);
}

/// MX-10 Poisson-like seeded clutter scatter on a horizontal surface [cx-w/2..cx+w/2, y, cz-d/2..cz+d/2].
pub fn scatter_clutter(
    m:&mut Mesh,table_id:&str,center:Vec3,w:f32,d:f32,
    messiness:f32,wealth:f32,accent:u32,seed:u64,lod:u8,
    clearance:&[Aabb],
){
    if lod>0{return;}
    let Some(tbl)=ClutterCatalog::global().get(table_id) else{return;};
    let mut r=Rng::new(seed);
    let target=((tbl.max_items as f32)*(0.35+0.65*messiness.powf(0.7))*(0.6+0.4*wealth)).round() as usize;
    let mut placed:Vec<Vec2>=Vec::with_capacity(target);
    let sp2=tbl.spacing*tbl.spacing;
    for _ in 0..target*3{
        if placed.len()>=target{break;}
        let lx=r.range(-w*0.44,w*0.44);
        let lz=r.range(-d*0.44,d*0.44);
        let pt=vec2(lx,lz);
        if placed.iter().any(|q|q.distance_squared(pt)<sp2){continue;}
        let world_p=center+vec3(lx,0.,lz);
        if clearance.iter().any(|b|b.contains(world_p)){continue;}
        placed.push(pt);
        let idx=r.index(tbl.items.len().max(1) as u32) as usize;
        prop_kit(m,&tbl.items[idx],world_p,r.f()*TAU,accent,&mut r,lod);
    }
}
