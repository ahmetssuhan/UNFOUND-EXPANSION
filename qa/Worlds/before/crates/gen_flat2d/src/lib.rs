#![forbid(unsafe_code)]
use gen_core::*;
use mat::*;
use serde::Deserialize;
pub const GEN_VERSION:u32=1;
const INK:u32=0x211b31;

#[derive(Debug,Clone,Deserialize)]
pub struct Anomaly2dDef{
    pub id:u8,
    pub name:String,
    pub category:String,
    pub effect:String,
}

#[derive(Debug,Deserialize)]
struct Anomalies2dFile{
    #[allow(dead_code)]
    version:u32,
    anomalies:Vec<Anomaly2dDef>,
}

pub struct Anomaly2dCatalog{
    pub defs:Vec<Anomaly2dDef>,
}
impl Anomaly2dCatalog{
    pub fn global()->&'static Self{
        static CACHE:std::sync::OnceLock<Anomaly2dCatalog>=std::sync::OnceLock::new();
        CACHE.get_or_init(||{
            let f:Anomalies2dFile=ron::from_str(include_str!("../../../assets/data/anomalies_2d.ron")).expect("anomalies_2d.ron");
            Self{defs:f.anomalies}
        })
    }
    pub fn for_chunk(&self,g:&Genome,c:Coord)->&Anomaly2dDef{
        let h=hash2(g.id^0x2D40,c[0],c[2]);
        &self.defs[(h as usize)%self.defs.len()]
    }
}

pub fn flat_kind_name(fk:u8)->&'static str{
    [
        "Side-Scroll Pixel","Top-Down Terraces","Layered Paper Cutout","Ink Sketch Notebook",
        "Crisp Vector Flat","Backlit Silhouette","Stained Glass Leaded","Chalkboard Slate",
        "4-Tone Pocket LCD","CRT Arcade Scanlines","Comic Gutter Panels","Shadow Puppet Theatre",
        "Isometric Diorama","Woodcut Block Print","Layered Paper Theater","Top-Down Ink Map",
        "Ukiyo-e Scroll","Linocut Relief","Blueprint Axonometric","Embroidery Tapestry",
        "Risograph Duotone","Mosaic Tesserae",
    ][(fk%22) as usize]
}

fn kind_palette(g:&Genome,fk:u8)->(u32,u32,u32,u8){
    match fk%22{
        0=>(g.earth,g.accent,g.leaf,PIXEL),
        1=>(blend(g.earth,0x3a6e4c,0.5),g.accent,g.leaf,PIXEL),
        2=>(0xf2eadc,g.accent,0xd6c9b4,PAPER),
        3=>(0x2b2938,0x496ca8,0xd6cfc2,PAPER),
        4=>(g.earth,g.accent,g.leaf,UNLIT),
        5=>(0x130e20,g.accent,0x251a3d,UNLIT),
        6=>(0x202229,0x58b8e6,0xe89c38,GLASS_STAINED),
        7=>(0x213029,0xeae8dc,0x95c7a8,UNLIT),
        8=>(0x306230,0x9bbc0f,0x0f380f,PIXEL),
        9=>(0x1a1333,0x38f2ff,0xff4ec7,NEON),
        10=>(0x1e1e26,g.accent,0xf7f2e8,PAPER),
        11=>(0x160f14,0xf5b96b,0x8a2e3b,SOFT),
        12=>(0x4b5c6e,0xf2c97d,0x5e8a6b,STONE_ASHLAR),
        13=>(0x211d1a,0xeadcc5,0x8f563b,WOOD),
        14=>(0x3b2429,0xf5d491,0xb84a39,CURTAIN),
        15=>(0xebe3d1,0x2e4a6b,0x7d8a68,PAPER),
        16=>(0xd9d2c2,0xc24838,0x3b6e8c,PAPER),
        17=>(0x181c21,0xede8dc,0x636b70,STONE_ASHLAR),
        18=>(0x14335c,0xdbeeff,0x7eb8eb,UNLIT),
        19=>(0x694236,0xe6be5c,0x4d7d59,FABRIC),
        20=>(0xf2ece1,0xd94b64,0x2c6eb8,PAPER),
        _=> (0x8c7b6b,0x3b8ea5,0xd99c42,TILE),
    }
}

/// MX-27 BFS jump-reachability verifier along 2D solids + continuous base strip `[start_x..end_x]`.
pub fn verify_chunk_reachable(
    solids:&[Aabb],
    ground:&impl Fn(f32)->f32,
    start_x:f32,
    end_x:f32,
    max_jump_h:f32,
    max_jump_dx:f32,
)->bool{
    use std::collections::VecDeque;
    #[derive(Clone,Copy)]
    struct Node{x0:f32,x1:f32,y:f32}
    let mut nodes=Vec::new();
    // Sample base ground segments across 1m spans
    let mut x=start_x;
    while x<end_x{
        let next_x=(x+1.0).min(end_x);
        let gy=ground((x+next_x)*0.5);
        nodes.push(Node{x0:x,x1:next_x,y:gy});
        x=next_x;
    }
    for b in solids{
        nodes.push(Node{x0:b.lo.x,x1:b.hi.x,y:b.hi.y});
    }
    let mut visited=vec![false;nodes.len()];
    let mut q=VecDeque::new();
    for (i,n) in nodes.iter().enumerate(){
        if n.x0<=start_x+0.5&&n.x1>=start_x-0.5{
            visited[i]=true;
            q.push_back(i);
        }
    }
    while let Some(u)=q.pop_front(){
        let a=nodes[u];
        if a.x1>=end_x-0.6{return true;}
        for (v,b) in nodes.iter().enumerate(){
            if visited[v]{continue;}
            let dx=if b.x0>a.x1{b.x0-a.x1}else if a.x0>b.x1{a.x0-b.x1}else{0.};
            let dy=b.y-a.y;
            if dx<=max_jump_dx&&dy<=max_jump_h{
                visited[v]=true;
                q.push_back(v);
            }
        }
    }
    false
}

/// The strip's step height never exceeds a normal jump. The low path remains open across all 12 kinds.
pub fn generate(ctx:&Context<'_>,o:&mut Chunk,ground:impl Fn(f32)->f32){
    let g=ctx.g;let mut r=ctx.rng(Label::Layout);let m=&mut o.mesh;
    let fk=g.flat_kind%22;
    let (base_col,trim_col,foliage_col,mat_id)=kind_palette(g,fk);
    let dark=if g.family==46{0x130e20}else{base_col};

    // Comic gutter border & stained-glass mullions (visual framing behind play strip, z=14.6..15.3)
    match fk{
        6=>{ // Stained-glass cathedral mullion arches behind action plane
            for ax in [6.,16.,26.]{
                m.block(vec3(ax,4.5,14.8),vec3(0.18,9.5,0.12),INK,UNLIT);
                m.face(vec3(ax,5.5,14.7),vx(4.6),vy(4.2),blend(g.sky,trim_col,0.45),GLASS_STAINED);
            }
        }
        10=>{ // Comic gutter panel frame
            m.block(vec3(16.,0.15,15.3),vec3(31.2,0.14,0.14),0x18181f,UNLIT);
            m.block(vec3(0.4,5.0,15.3),vec3(0.16,10.0,0.14),0x18181f,UNLIT);
            m.block(vec3(31.6,5.0,15.3),vec3(0.16,10.0,0.14),0x18181f,UNLIT);
        }
        7=>{ // Chalkboard slate grid behind strip
            m.face(vec3(16.,4.5,14.6),vx(16.),vy(6.),0x1d2b24,UNLIT);
        }
        11=>{ // Shadow puppet stage velvet curtains
            for sx in [1.2,30.8]{m.block(vec3(sx,4.2,15.2),vec3(2.2,8.8,0.22),foliage_col,CURTAIN);}
        }
        _=>{}
    }

    for i in 0..32{
        let x=i as f32+0.5;let y=ground(x);
        m.block(vec3(x,y-4.5,16.),vec3(1.003,9.,0.62),dark,mat_id);
        m.block(vec3(x,y-0.039,16.34),vec3(1.01,0.096,0.068),trim_col,SOFT);
        if fk==3||fk==7{
            // Ink notebook / chalk horizontal tick hash marks
            m.block(vec3(x,y-0.35,16.35),vec3(0.85,0.025,0.02),trim_col,UNLIT);
        }
        for _ in 0..6{
            let p=vec3(x+r.range(-0.48,0.48),y,16.36);
            m.tri(p-vx(0.024),p+vx(0.024),p+vec3(0.066,r.range(0.05,0.286),0.),dark,mat_id);
        }
        if r.chance(0.25){
            let a=vec3(x,y,15.64);let h=r.range(1.6,5.6);
            tree(m,a,h,blend(dark,foliage_col,0.34),mat_id,&mut r);
        }
    }

    // Playable platforms (including ice/spring/terrace styling)
    let plat_count=if fk==1{4}else{3};
    for i in 0..plat_count{
        let x=7.5+i as f32*(20.0/plat_count as f32);
        let y=0.78+(i%2) as f32*0.66;
        let a=vec3(x,y,16.);
        let size=vec3(2.6,0.184,0.352);
        let p_col=if i==1&&fk==9{trim_col}else{dark};
        m.block(a,size,p_col,mat_id);
        for j in 0..6{
            let q=a+vx(j as f32*0.38-1.);
            m.tri(q,q+vx(0.32),q-vy(r.range(0.19,0.51)),p_col,mat_id);
        }
        o.solids.push(Aabb::new(a,size));
    }

    // 2D Anomaly landmark from the 64-entry catalogue (anomalies_2d.ron)
    let anom=Anomaly2dCatalog::global().for_chunk(g,ctx.c);
    let ax=12.0+((hash2(g.id^0x41,ctx.c[0],0)%10) as f32);
    let ay=ground(ax);
    stamp_2d_anomaly(o,&anom.effect,vec3(ax,ay,15.72),trim_col,dark,g);

    // MX-27 safety net: guarantee reachability across the entire chunk [0.5..31.5]
    if !verify_chunk_reachable(&o.solids,&ground,0.5,31.5,1.8,3.6){
        let a=vec3(16.,0.75,16.);let sz=vec3(2.8,0.2,0.36);
        o.mesh.block(a,sz,trim_col,mat_id);
        o.solids.push(Aabb::new(a,sz));
    }
}

fn stamp_2d_anomaly(o:&mut Chunk,effect:&str,p:Vec3,accent:u32,dark:u32,g:&Genome){
    let first=o.mesh.index();
    let m=&mut o.mesh;
    match effect{
        "Leak3DSphere"|"Leak3DCrystal"=>{
            // Foreign 3D geometric object bleeding into 2D cutout sheet with style override
            m.ball(p+vy(2.1)-vz(0.3),Vec3::splat(0.95),accent,if effect=="Leak3DCrystal"{CRYSTAL_CUT}else{CHROME},10);
            m.set_style_override(first,(g.style+4)%24);
        }
        "SpringPad"=>{
            let b=vec3(p.x,p.y+0.12,16.);let sz=vec3(1.1,0.22,0.34);
            m.block(b,sz,0xff7a3d,NEON);
            o.solids.push(Aabb::new(b,sz));
        }
        "IcePad"=>{
            let b=vec3(p.x,p.y+0.08,16.);let sz=vec3(2.4,0.14,0.34);
            m.block(b,sz,0xa8e8ff,GLASS_CLEAR);
            o.solids.push(Aabb::new(b,sz));
        }
        _=>{
            let m=&mut o.mesh;
            match effect{
                "UndergroundCave"=>{
                    m.block(p-vy(0.45),vec3(2.8,0.9,0.24),0x0c0e14,VOID_BLACK);
                    m.ring(p+vy(0.1),Vec3::Z,1.25,0.16,accent,STONE_ASHLAR,8);
                }
                "MoonDisc"|"HangingMoon"=>{
                    m.ball(p+vec3(0.,4.2,-0.8),vec3(1.1,1.1,0.1),0xfbf1d2,EMIT,12);
                }
                "TallLadder"=>{
                    for sx in [-0.35,0.35]{m.rod(p+vx(sx),p+vec3(sx,5.8,0.),0.04,accent,WOOD,5);}
                    for y in 0..10{m.rod(p+vec3(-0.35,0.5+y as f32*0.55,0.),p+vec3(0.35,0.5+y as f32*0.55,0.),0.03,accent,WOOD,5);}
                }
                "PhoneKiosk"|"MailboxProp"=>{
                    m.block(p+vy(1.1),vec3(0.85,2.2,0.24),0xd13830,SOFT);
                }
                _=>{
                    m.block(p+vy(1.2),vec3(0.14,2.4,0.14),dark,UNLIT);
                    m.ball(p+vy(2.4),Vec3::splat(0.24),accent,EMIT,8);
                }
            }
        }
    }
}

fn tree(m:&mut Mesh,p:Vec3,h:f32,c:u32,mat_id:u8,r:&mut Rng){
    let top=p+vec3(r.range(-0.46,0.46),h,0.);
    m.tri(p-vx(0.21),p+vx(0.21),top,c,mat_id);
    for k in 0..6{
        let a=p.lerp(top,0.39+k as f32*0.079);
        let sign=if k%2==0{1.}else{-1.};let q=a+vec3(sign*r.range(0.45,1.41),h*0.18,0.0);
        m.tri(a-vy(0.123),a+vy(0.06),q,c,mat_id);
        let w=r.range(0.39,1.02);
        m.ball(q,vec3(w,w*0.59,0.083),c,mat_id,7);
    }
}

/// M-79. Camera-relative layered cuts with continuous parallax across chunk boundaries.
pub fn distant(m:&mut Mesh,g:&Genome,origin:Coord,eye:Vec3,t:f32){
    let x=origin[0] as f64*32.+eye.x as f64;
    let fk=g.flat_kind%22;
    let (_,trim_col,foliage_col,mat_id)=kind_palette(g,fk);
    for i in 0..6{
        let scale=0.09+0.128*i as f64;let scroll=x*scale;
        let cell=(scroll/3.).floor()as i64;
        let col=blend(g.mist,foliage_col,0.17+i as f32*0.134);
        let key=child(g.id,Label::Sky,i as u64);
        for j in cell-6..=cell+6{
            let mut r=Rng::new(hash2(key,j,0));
            let point=|k:i64|vec3(eye.x+(k as f64*3.-scroll)as f32,1.+6.*u01(hash2(key,k,0))-i as f32*0.74,-20.+i as f32*4.);
            let a=point(j);let b=point(j+1);
            m.quad([a,b,b-vy(18.),a-vy(18.)],col,mat_id);
            if i>=3&&r.chance(0.48){let h=r.range(0.85,3.34);tree(m,a,h,col,mat_id,&mut r);}
            if i==2&&r.chance(0.33){
                m.block(a+vy(0.45),vec3(1.25,2.3,0.34),col,mat_id);
                m.tri(a+vec3(-0.95,1.6,0.0),a+vec3(0.951,1.6,0.0),a+vy(2.4),col,mat_id);
                m.face(a+vec3(0.14,0.63,0.24),vx(0.119),vy(0.22),trim_col,EMIT);
            }
        }
    }
    for i in 0..12{let k=i as f32;
        let p=vec3(eye.x+((k*6.48+t*1.61).rem_euclid(34.)-17.),5.48+0.56*(k+t*0.41).sin(),9.);
        let wing=0.196*(t*4.91+k).sin();for s in [-1.,1.]{m.tri(p,p+vy(0.061),p+vec3(0.287*s,wing,0.0),INK,UNLIT);}
    }
}

pub fn figure(m:&mut Mesh,p:Vec3,t:f32,stride:f32,speed:f32,direction:f32,air:bool,crouch:bool){
    let first=m.index();
    let a=if air{0.41}else{(stride*0.96).sin()*speed.min(1.)*0.53};
    let h=if crouch{0.75}else{1.};let hip=vy(0.59*h+0.031*a.abs());
    let shoulder=hip+vy(0.51*h);let head=shoulder+vec3(0.061,0.268*h,0.);
    for s in [-1.,1.]{
        let knee=hip+vec3(s*a*0.32,-0.304*h,0.04*s);
        let foot=vec3(a*s*0.53-0.06,0.06+if s*a>0.{0.0}else{0.116*a.abs()},0.04*s);
        m.beam(hip,knee,0.143,0.15,INK,UNLIT);m.beam(knee,foot,0.114,0.106,INK,UNLIT);
        m.ball(foot+vx(0.046),vec3(0.135,0.069,0.096),INK,UNLIT,7);
        m.beam(shoulder+vz(0.111*s),hip+vec3(-s*a*0.519,0.13,0.12*s),0.123,0.14,INK,UNLIT);
    }
    m.tube(hip-vy(0.051),shoulder,0.229,0.158,INK,UNLIT,9);
    m.ball(head,vec3(0.221,0.238,0.184),INK,UNLIT,12);
    for j in 0..4{m.tri(head+vx(-0.181+j as f32*0.066),head+vy(0.21),head+vec3(-0.291+0.092*j as f32,0.24,0.016),INK,UNLIT);}
    m.ball(head+vec3(0.128,0.02,0.162),Vec3::splat(0.024),0xffdf9e,EMIT,6);
    m.rod(shoulder,shoulder+vy(0.091),0.194,0xdf432c,SOFT,10);
    let mut prev=shoulder+vy(0.06);
    for j in 1..=7{
        let k=j as f32;
        let b=shoulder+vec3(-0.113*k,0.046+0.046*(k-t*4.).sin()-k*0.013,0.04);
        m.beam(prev,b,0.072,0.087,0xf54c31,SOFT);prev=b;
    }
    m.transform(first,p,Quat::IDENTITY,vec3(direction.signum(),1.,1.));
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn twelve_kinds_sixty_four_anomalies_and_mx27_bfs(){
        let cat=Anomaly2dCatalog::global();
        assert_eq!(cat.defs.len(),64);
        let base_g=Catalog::default().showcase(9,42);
        let ground=|x:f32|((x*0.25).sin()*0.35).clamp(-0.4,0.4);
        for fk in 0..22u8{
            for step in 0..9i64{
                let mut g=base_g.clone();
                g.flat_kind=fk;
                let mut chunk=Chunk::default();
                let ctx=Context::new(&g,[step,0,0],0);
                generate(&ctx,&mut chunk,ground);
                assert!(!chunk.mesh.v.is_empty());
                assert!(verify_chunk_reachable(&chunk.solids,&ground,0.5,31.5,1.8,3.6),"fk={fk} step={step} unreachable");
            }
        }
    }
}
