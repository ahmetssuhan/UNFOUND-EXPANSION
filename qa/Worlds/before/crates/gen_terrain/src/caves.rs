use crate::{height,noise};
use gen_core::*;
use serde::Deserialize;

#[derive(Debug,Clone,Deserialize)]
pub struct CaveDef{
    pub id:u8,
    pub name:String,
    pub wall_rgb:u32,
    pub floor_rgb:u32,
    pub accent_rgb:u32,
    pub crystal:bool,
    pub glow:bool,
    pub flooded:bool,
    pub upside_down:bool,
    pub worm_radius:f32,
}

#[derive(Debug,Deserialize)]
struct CavesFile{
    #[allow(dead_code)]
    version:u32,
    caves:Vec<CaveDef>,
}

pub struct CaveCatalog{
    pub defs:Vec<CaveDef>,
}
impl CaveCatalog{
    pub fn global()->&'static Self{
        static CACHE:std::sync::OnceLock<CaveCatalog>=std::sync::OnceLock::new();
        CACHE.get_or_init(||{
            let f:CavesFile=ron::from_str(include_str!("../../../assets/data/caves.ron")).expect("caves.ron");
            Self{defs:f.caves}
        })
    }
    pub fn for_genome(&self,g:&Genome)->&CaveDef{
        let idx=match g.family{
            12|19=>3,
            35=>1,
            36=>2,
            15|59=>4,
            5=>5,
            38=>8,
            _=>((g.id>>5)%self.defs.len() as u64) as usize,
        }%self.defs.len();
        &self.defs[idx]
    }
}

/// X16.3 — 8 distinct cave opening events.
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum OpeningEvent{
    SplittingCliff=0,
    SinkholeCrack=1,
    BreathingMouth=2,
    CliffDoor=3,
    RecedingWaterCavern=4,
    PartingRoots=5,
    PixelCave=6,
    GlitchHole=7,
}
impl OpeningEvent{
    pub fn pick(g:&Genome,c:Coord)->Self{
        let idx=if g.kind==Kind::Pixel{6}else{((hash2(g.id^0xCA7E,c[0],c[2])>>8)%8) as usize};
        match idx{
            0=>Self::SplittingCliff,1=>Self::SinkholeCrack,2=>Self::BreathingMouth,3=>Self::CliffDoor,
            4=>Self::RecedingWaterCavern,5=>Self::PartingRoots,6=>Self::PixelCave,_=>Self::GlitchHole,
        }
    }
    pub fn label(self)->&'static str{
        match self{
            Self::SplittingCliff=>"Split Cliff Aperture",
            Self::SinkholeCrack=>"Sinkhole Fracture",
            Self::BreathingMouth=>"Breathing Limestone Mouth",
            Self::CliffDoor=>"Cliff Doorway",
            Self::RecedingWaterCavern=>"Receding Tide Cavern",
            Self::PartingRoots=>"Parting Root Veil",
            Self::PixelCave=>"Pixel Cavern Threshold",
            Self::GlitchHole=>"Void Tear Cavity",
        }
    }
}

#[derive(Debug,Clone,Copy)]
pub struct WormNode{
    pub pos:Vec3,
    pub radius:f32,
}

/// MX-25 Perlin-worm tunnel path within chunk `c`.
pub fn worm_segments(g:&Genome,c:Coord,base_r:f32)->Vec<WormNode>{
    let s=child(g.id,Label::Terrain,0xC47E);
    let mut nodes=Vec::with_capacity(9);
    let start_x=16.+signed(hash2(s,c[0],c[2]))*6.5;
    let start_z=6.+(signed(hash2(s^3,c[0],c[2]))*0.5+0.5)*6.;
    let mut p=vec3(start_x,height(g,c,start_x,start_z)+base_r*0.55,start_z);
    let mut yaw=signed(hash2(s^9,c[0],c[2]))*0.55;
    for _i in 0..9{
        let wx=c[0] as f64*32.+p.x as f64;
        let wz=c[2] as f64*32.+p.z as f64;
        let turn=noise(s^17,wx/14.,wz/14.)*0.48;
        yaw+=turn;
        let rad=(base_r*(0.82+0.36*noise(s^31,wx/9.,wz/9.).abs())).clamp(1.6,4.2);
        nodes.push(WormNode{pos:p,radius:rad});
        let step=vec3(yaw.sin(),0.05*noise(s^47,wx/11.,wz/11.),yaw.cos())*2.6;
        p=(p+step).clamp(vec3(3.,-1.,3.),vec3(29.,12.,29.));
    }
    nodes
}

fn speleothem_pair(m:&mut Mesh,solids:&mut Vec<Aabb>,p:Vec3,ceil_h:f32,col:u32,mat_id:u8,r:&mut Rng,upside_down:bool,clear_ok:bool,lod:u8){
    if lod>1{return;}
    let segs=if lod==0{7}else{5};
    let top_len=r.range(0.8,1.9);
    let rad=r.range(0.11,0.28);
    // Ceiling stalactite (always safe overhead).
    let ceil_p=p+vy(ceil_h);
    m.tube(ceil_p,ceil_p-vy(top_len),rad,rad*0.18,col,mat_id,segs);
    // Floor stalagmite only when clear of arrival trail.
    if clear_ok{
        let bot_len=if upside_down{r.range(1.2,2.4)}else{r.range(0.6,1.4)};
        m.tube(p,p+vy(bot_len),rad*1.15,rad*0.24,col,mat_id,segs);
        if rad>0.18{
            solids.push(Aabb::new(p+vy(bot_len*0.5),vec3(rad*2.,bot_len,rad*2.)));
        }
    }
}

pub fn generate(ctx:&Context<'_>,out:&mut Chunk){
    let g=ctx.g;
    if matches!(g.kind,Kind::Check|Kind::Test|Kind::Void|Kind::Flat|Kind::Home|Kind::Parallel){return;}
    let cat=CaveCatalog::global();
    let def=cat.for_genome(g);
    let h_cell=hash2(g.id^0xC47E,ctx.c[0],ctx.c[2]);
    let is_cave_world=g.kind==Kind::Cave||matches!(g.family,12|19|35|38);
    let has_hill_mouth=!is_cave_world&&matches!(g.kind,Kind::Grove|Kind::Dune|Kind::Pixel)&&(h_cell%5==0);
    if !is_cave_world&&!has_hill_mouth{return;}

    let mut r=Rng::new(h_cell);
    let lod=ctx.lod;
    let wall_mat=if def.crystal{mat::CRYSTAL_GEODE}else{mat::ROCK};
    let nodes=worm_segments(g,ctx.c,def.worm_radius);

    if is_cave_world{
        // Build vaulted tunnel rib-arches and speleothems along MX-25 worm nodes, preserving a clear central floor corridor.
        for (idx,node) in nodes.iter().enumerate(){
            let ground_y=height(g,ctx.c,node.pos.x,node.pos.z);
            let floor_p=vec3(node.pos.x,ground_y,node.pos.z);
            let arch_h=(node.radius*1.35).clamp(3.2,5.8);
            let span=node.radius.clamp(2.2,4.1);
            let segs=if lod==0{8}else if lod==1{5}else{4};
            if lod<=1{
                // Two curved cave wall buttresses arching overhead without blocking the walk floor.
                let left_base=floor_p-vx(span+0.4);
                let right_base=floor_p+vx(span+0.4);
                let crown=floor_p+vy(arch_h);
                m_arch_rib(&mut out.mesh,left_base,crown,right_base,0.62,def.wall_rgb,wall_mat,segs);
                if idx==4{
                    // Vaulted side chamber floor pad + optional water cenote highlight.
                    if def.flooded{
                        out.mesh.face(floor_p+vy(0.03),vx(span*0.65),vz(span*0.65),def.accent_rgb,mat::WATER);
                    }
                    if def.glow&&lod==0{
                        out.lights.push(Light{pos:floor_p+vy(arch_h*0.65),color:def.accent_rgb,power:1.4,radius:span*2.5});
                    }
                }
            }
            if ctx.clear(floor_p,1.2){
                // Place wall pillars / speleothems only well outside the arrival trail clearance zone.
                let side_x=if idx%2==0{-span*0.85}else{span*0.85};
                let sp=floor_p+vx(side_x);
                let safe_side=ctx.clear(sp,2.2)&&sp.xz().distance(g.gate().xz())>2.6;
                speleothem_pair(&mut out.mesh,&mut out.solids,sp,arch_h*0.85,def.wall_rgb,wall_mat,&mut r,def.upside_down,safe_side,lod);
                if (def.crystal||def.glow)&&lod==0&&safe_side{
                    let c_mat=if def.glow{mat::EMIT}else{mat::CRYSTAL_CUT};
                    out.mesh.crystal(sp+vy(0.28),vec3(0.18,0.45,0.18),def.accent_rgb,c_mat);
                }
            }
        }
        // Special cave type signature props (subway arches / mine timber / ruined columns).
        if lod==0{
            let mid=nodes[nodes.len()/2].pos;
            let mid_y=height(g,ctx.c,mid.x,mid.z);
            let mp=vec3(mid.x,mid_y,mid.z);
            if ctx.clear(mp+vx(def.worm_radius),0.8){
                match def.id{
                    7=>{ // Collapsed mine timber frame
                        let frame=mp+vx(def.worm_radius*0.8);
                        out.mesh.rod(frame,frame+vy(2.8),0.12,0x6e472c,mat::PINE_BOARDS,5);
                        out.mesh.rod(frame+vy(2.8),frame+vy(2.8)-vx(1.6),0.11,0x6e472c,mat::PINE_BOARDS,5);
                    }
                    8|11=>{ // Buried ruins / catacomb column
                        let col_p=mp-vx(def.worm_radius*0.85);
                        if ctx.clear(col_p,2.2)&&col_p.xz().distance(g.gate().xz())>2.6{
                            out.mesh.rod(col_p,col_p+vy(3.2),0.26,def.floor_rgb,mat::STONE_ASHLAR,8);
                            out.solids.push(Aabb::new(col_p+vy(1.6),vec3(0.56,3.2,0.56)));
                        }
                    }
                    9=>{ // Subway catacomb rail strip along floor edge
                        let rail=mp+vx(def.worm_radius*0.6);
                        out.mesh.block(rail+vy(0.05),vec3(0.08,0.1,7.5),0x6b7078,mat::STEEL_BRUSHED);
                    }
                    _=>{}
                }
            }
        }
    }

    // Scenic cave mouth + one of the 8 opening events (X16.3) off the arrival trail.
    let event=OpeningEvent::pick(g,ctx.c);
    let mx=if (h_cell&1)==0{6.2}else{25.8};
    let mz=8.0+(signed(h_cell>>4)*0.5+0.5)*12.0;
    let mp=vec3(mx,height(g,ctx.c,mx,mz),mz);
    if ctx.clear(mp,3.2)&&lod<=1{
        build_opening_event(&mut out.mesh,&mut out.lights,mp,def,event,lod);
    }
}

fn m_arch_rib(m:&mut Mesh,a:Vec3,crown:Vec3,b:Vec3,thick:f32,col:u32,mat_id:u8,segs:u32){
    m.rod(a,a.lerp(crown,0.55),thick,col,mat_id,segs);
    m.rod(a.lerp(crown,0.55),crown,thick*0.88,col,mat_id,segs);
    m.rod(crown,b.lerp(crown,0.55),thick*0.88,col,mat_id,segs);
    m.rod(b.lerp(crown,0.55),b,thick,col,mat_id,segs);
}

fn build_opening_event(m:&mut Mesh,lights:&mut Vec<Light>,p:Vec3,def:&CaveDef,event:OpeningEvent,lod:u8){
    let segs=if lod==0{7}else{5};
    match event{
        OpeningEvent::SplittingCliff|OpeningEvent::BreathingMouth=>{
            m.obb(p+vec3(-1.3,1.5,0.),vec3(1.1,3.2,1.6),Quat::from_rotation_z(0.22),def.wall_rgb,mat::ROCK);
            m.obb(p+vec3(1.3,1.5,0.),vec3(1.1,3.2,1.6),Quat::from_rotation_z(-0.22),def.wall_rgb,mat::ROCK);
            m.block(p+vec3(0.,0.05,0.4),vec3(1.9,0.12,2.4),0x0f1218,mat::VOID_BLACK);
        }
        OpeningEvent::SinkholeCrack=>{
            m.ring(p+vy(0.14),Vec3::Y,2.1,0.38,def.wall_rgb,mat::STONE_ASHLAR,segs);
            m.face(p+vy(0.04),vx(1.75),vz(1.75),0x0b0e14,mat::VOID_BLACK);
        }
        OpeningEvent::CliffDoor=>{
            m.block(p+vy(1.5),vec3(2.4,3.1,0.9),def.wall_rgb,mat::STONE_ASHLAR);
            m.block(p+vec3(0.,1.15,0.48),vec3(1.15,2.25,0.12),0x4f3524,mat::OAK_PLANKS);
            m.ball(p+vec3(0.42,1.05,0.56),Vec3::splat(0.06),0xd1a752,mat::BRASS_POLISHED,5);
        }
        OpeningEvent::RecedingWaterCavern=>{
            m.tube(p,p+vy(2.4),2.0,1.4,def.wall_rgb,mat::ROCK,segs);
            m.face(p+vy(0.06),vx(1.6),vz(1.6),0x29969a,mat::WATER);
        }
        OpeningEvent::PartingRoots=>{
            for s in [-1.,1.]{
                m.rod(p+vec3(s*1.5,0.,0.3),p+vec3(s*0.3,2.5,-0.2),0.22,0x543c2c,mat::BARK_OAK,6);
                m.rod(p+vec3(s*1.9,0.,-0.4),p+vec3(s*0.5,2.2,0.1),0.18,0x543c2c,mat::BARK_OAK,6);
            }
        }
        OpeningEvent::PixelCave=>{
            for y in 0..4{
                let span=3.2-y as f32*0.6;
                m.block(p+vy(y as f32*0.7+0.35),vec3(span,0.68,1.2),def.wall_rgb,mat::PIXEL);
            }
            m.block(p+vec3(0.,0.95,0.2),vec3(1.2,1.8,0.9),0x0e0f17,mat::VOID_BLACK);
        }
        OpeningEvent::GlitchHole=>{
            m.crystal(p+vy(1.3),vec3(1.1,1.6,0.6),0x67e8ff,mat::PORTAL);
            m.crystal(p+vec3(0.3,1.1,0.2),vec3(0.6,1.2,0.4),0xff4ec7,mat::NEON);
        }
    }
    if lod==0&&lights.len()<6{
        lights.push(Light{pos:p+vy(1.2),color:def.accent_rgb,power:1.6,radius:6.5});
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn cave_catalogue_16_and_walkability(){
        let cat=CaveCatalog::global();
        assert_eq!(cat.defs.len(),16);
        let catalog=Catalog::default();
        let g=catalog.showcase(12,777);
        assert_eq!(OpeningEvent::pick(&g,ORIGIN),OpeningEvent::pick(&g,ORIGIN));
        let w1=worm_segments(&g,ORIGIN,2.8);
        let w2=worm_segments(&g,ORIGIN,2.8);
        assert_eq!(w1.len(),9);
        assert_eq!(w1[0].pos,w2[0].pos);
        let mut chunk=Chunk::default();
        let ctx=Context::new(&g,ORIGIN,0);
        generate(&ctx,&mut chunk);
        assert!(!chunk.mesh.v.is_empty());
        // Verify no solid was placed inside the central arrival point.
        let spawn_p=vec3(16.,height(&g,ORIGIN,16.,25.5)+0.9,25.5);
        for s in &chunk.solids{
            assert!(!s.contains(spawn_p),"cave solid overlaps arrival point");
        }
    }
}
