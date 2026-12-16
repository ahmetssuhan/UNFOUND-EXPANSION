#![forbid(unsafe_code)]
use gen_core::*;
use mat::*;
#[allow(dead_code)]
mod brass;
mod street;
pub mod districts;
pub mod megacity;
pub mod bridges;
pub mod parks;
pub mod crowd;
pub mod traffic;
use brass::*;
use districts::{choose_lot_archetype,ArchetypeCatalog};
pub const GEN_VERSION:u32=1;

fn neon_sign(m:&mut Mesh,r:&mut Rng,p:Vec3,angle:f32,h:f32,bg:u32,c:u32,detail:bool){
    let start=m.index();let width=(h*0.273).min(2.18);
    m.block(Vec3::ZERO,vec3(width,h,0.216),bg,METAL);
    for s in [-1.,1.]{
        m.block(vec3(width*s*0.481,0.,0.119),vec3(0.044,h,0.04),c,NEON);
        m.block(vec3(0.,h*s*0.491,0.119),vec3(width,0.053,0.04),c,NEON);
    }
    let count=(h/width).round().max(1.) as i32;
    for j in 0..count{
        let center=vy(h*((j as f32+0.5)/count as f32-0.5))+vz(0.146);
        let k=width*0.302;
        let kind=r.index(6);
        if !detail{m.block(center,Vec3::splat(k*0.88),c,EMIT);continue}
        let strokes=[(-1.,0.76,1.,0.76),(0.,1.,0.,-1.),(-1.,-0.14,1.,-0.14),(-0.78,-0.84,0.84,-0.84),
            (-0.8,0.96,-0.8,-0.8),(0.8,0.86,0.8,-0.76),(-0.8,0.72,0.76,-0.76),(-0.8,-0.61,0.8,0.81)];
        let glyph=r.pick(&[0x27,0x1b,0x2d,0x65,0x59,0x97,0x79,0xe1,0x92,0xa6,0x47]);
        for (i,(x,y,u,v))in strokes.into_iter().enumerate(){
            if glyph&(1<<i)!=0{
                m.beam(center+vec3(x*k,y*k,0.),center+vec3(u*k,v*k,0.),k*0.146,k*0.144,c,NEON);
            }
        }
        if kind==1||kind==4{m.ring(center+vz(0.036),Vec3::Z,k*0.59,k*0.074,c,NEON,12);}
    }
    m.transform(start,p,rot(angle),Vec3::ONE);
}

fn facade(ctx:&Context<'_>,o:&mut Chunk,p:Vec3,angle:f32,width:f32,h:f32,win_kit:u8,r:&mut Rng){
    let g=ctx.g;let f=g.family;let m=&mut o.mesh;let detail=ctx.lod==0;
    let c=match f{
        3=>r.pick(&[g.accent,0xf0398e,0xff674d,0x43c9fd,0xfdc74f,0x8b70ed]),
        4=>0xb49764,5=>0xffaf48,_=>g.accent,
    };
    let start=m.index();
    let dark=tint(g.earth,0.46);let col=tint(g.leaf,0.89);
    for side in [-1.,1.]{
        m.block(vec3(side*width*0.475,h*0.49,0.067),vec3(0.32,h*0.98,0.46),dark,METAL);
        if f==3{m.block(vec3(side*width*0.47,h*0.62,0.31),vec3(0.063,h*0.68,0.05),c,EMIT);}
    }
    // Parametric kit windows recessed cleanly along the upper stories.
    if ctx.lod<=1&&h>7.5{
        let rows=((h-4.5)/3.5).floor().min(if detail{5.}else{2.}) as i32;
        for row in 0..rows{
            let y=5.4+row as f32*3.4;
            for col_i in [-1,0,1]{
                let x=col_i as f32*(width*0.28);
                window_kit(m,win_kit,vec3(x,y,0.05),1.35,1.85,col,dark,GLASS_CLEAR,ctx.lod);
            }
        }
    }
    if matches!(f,3|27|47|6){
        let pos=vec3(width*0.356,6.68,0.62);
        let height=r.range(3.96,6.3);neon_sign(m,r,pos,0.,height,0x151729,c,detail);
        m.block(vec3(0.,3.891,0.32),vec3(width-0.413,0.17,0.726),c,NEON);
    }
    for k in 0..if detail{3}else{1}{
        let y=5.6+k as f32*3.4;
        if y>h-3.{break}
        let x=width*r.range(-0.33,0.12);
        m.block(vec3(x,y,0.421),vec3(2.39,0.144,1.02),dark,METAL);
        m.block(vec3(x,y+0.836,0.921),vec3(2.37,0.049,0.046),col,METAL);
        for j in 0..6{m.block(vec3(x-1.08+j as f32*0.42,y+0.414,0.923),vec3(0.034,0.824,0.032),col,METAL);}
    }
    if f==5{brass_front(m,r,width,h,detail);}
    m.transform(start,p,rot(angle),Vec3::ONE);
    if matches!(f,3|5|27){o.light(p+rot(angle)*vec3(1.34,3.51,1.18),c,9.,6.5);}
}

fn lamp(o:&mut Chunk,p:Vec3,sign:f32,c:u32,brass:bool){
    let m=&mut o.mesh;let color=if brass{0x84582c}else{0x30323a};
    m.rod(p,p+vy(4.62),0.079,color,METAL,8);
    m.rod(p,p+vy(0.59),0.179,color,METAL,8);
    let arm=p+vec3(-sign*1.28,4.671,0.);
    m.beam(p+vy(4.47),arm,0.109,0.091,color,METAL);
    if brass{
        m.arc(p+vy(3.39),p+vy(4.5),arm,0.05,color,METAL,6);
        m.tube(arm-vy(0.74),arm-vy(0.156),0.169,0.293,c,EMIT,7);
        m.tube(arm-vy(0.136),arm+vy(0.11),0.361,0.061,color,METAL,7);
        m.rod(arm-vy(0.78),arm-vy(0.72),0.221,color,METAL,8);
    }else{
        m.block(arm,vec3(1.22,0.181,0.322),color,METAL);
        m.block(arm-vy(0.107),vec3(1.04,0.074,0.273),c,NEON);
    }
    o.light(arm-vy(0.39),c,9.6,6.);o.wall(p+vy(2.3),vec3(0.21,4.6,0.21));
}

fn lot(ctx:&Context<'_>,o:&mut Chunk,side:f32,row:f32,index:u64){
    let g=ctx.g;let f=g.family;let lod=ctx.lod;
    let lot_sample=choose_lot_archetype(g,ctx.c[0],ctx.c[2],index);
    let arch=ArchetypeCatalog::global().get(lot_sample.arch_id);
    let mut r=Rng::new(child(ctx.seed,Label::Layout,index));
    let q=vec3(16.+side*10.6,0.16,16.+row*10.6);
    let angle=-side*HALF_PI;
    let w=9.94;let d=9.96;
    let h=lot_sample.height_m.max(9.0);
    let mats=MaterialCatalog::global();
    let mat_def=mats.by_code(arch.mat);
    let base_rgb=mat_def.map_or(g.earth,|m|blend(m.rgb,g.earth,0.45));
    let c=shade(base_rgb,r.u64(),0.24);let trim=shade(g.leaf,r.u64(),0.25);

    let is_shop=arch.enterable&&(r.index(3)!=0||(arch.id==16||arch.id==17));
    let (_,_,_,tall_boost)=megacity::chunk_role(g,ctx.c[0],ctx.c[2]);
    let base=if lod==0&&arch.enterable&&tall_boost<=0.{
        let pkey=child(ctx.seed,Label::Props,index);
        if is_shop{
            let sig=gen_interior::pick_unique_shop(&[],g.id,pkey);
            gen_interior::build_shop(o,g,q,angle,w,d,pkey,ctx.c==ORIGIN||index==0,sig);
        }else{
            gen_interior::annealed_apartment(o,g,q,angle,w,d,pkey,ctx.c==ORIGIN||index==0);
        }
        3.88
    }else{0.};

    let mat=if f==4{ROCK}else{arch.mat};
    let shaft_first=o.mesh.index();
    let m=&mut o.mesh;
    let lean=if f==4&&r.chance(0.55){r.range(-0.22,0.20)}else{0.};

    // MX-19 Twisted tower floor plates when arch.twisted == true, else stepped/overhanging floors.
    if tall_boost>0.&& !arch.enterable{
        megacity::setback_skyscraper(m,q,w,d,(h+tall_boost).clamp(40.,238.),c,g.accent,mat,arch.trim,ctx.seed^index,lod);
    }else if arch.twisted&&lod<=1{
        let fl=lot_sample.floors.max(4).min(if lod==0{14}else{6});
        let fh=(h-base)/fl as f32;
        for k in 0..fl{
            let s=1.-0.15*((k as f32/fl as f32).powi(2));
            let y=base+(k as f32+0.5)*fh;
            m.obb(q+vy(y),vec3(d*s,fh*0.95,w*s),rot(k as f32*0.045),c,mat);
            if lod==0{m.obb(q+vy(y+fh*0.48),vec3((d+0.3)*s,0.14,(w+0.3)*s),rot(k as f32*0.045),trim,arch.trim);}
        }
    }else if arch.overhang.abs()>0.05&&lod<=1{
        let mid=base+(h-base)*0.45;
        m.block(q+vy((base+mid)*0.5),vec3(d,mid-base,w),c,mat);
        let ov=arch.overhang.clamp(-1.0,1.2);
        m.block(q+vy((mid+h)*0.5),vec3(d+ov,h-mid,w+ov),tint(c,1.06),mat);
    }else{
        m.block(q+vy((base+h)*0.5),vec3(d,h-base,w),c,mat);
    }

    if lod<=2{
        let b=vec3(d+0.361,0.17,w+0.361);
        for j in 0..((h/3.6) as usize).min(if lod==0{12}else{4}){
            m.block(q+vy(3.92+j as f32*3.6),b,tint(c,0.72),arch.trim);
        }
        if lod==0{sweep_rect(m,q+vy(h),d+0.2,w+0.2,0.22,0.34,trim,arch.trim);}
        roof_kit(m,arch.roof,q+vy(h),w,d,2.8,trim,g.accent,arch.roof_mat,lod);
    }
    if lean!=0.{
        let a=Quat::from_rotation_z(lean);
        m.transform(shaft_first,q-a*q,a,Vec3::ONE);
    }
    if let Some(sov)=arch.style_ov{
        m.set_style_override(shaft_first,sov);
    }
    if lod<2{
        facade(ctx,o,q-vx(side*(d*0.5+0.054)),angle,w,h,arch.win,&mut r);
        if lod==0{
            if is_shop{street::shop(o,g,q-vx(side*(d*0.5+0.02)),angle,w,child(ctx.seed,Label::Props,index^7));}
            facade(ctx,o,q-vz(row*(w*0.5+0.054)),if row<0.{0.}else{PI},d,h,arch.win,&mut r);
        }
    }
}

fn decay(ctx:&Context<'_>,o:&mut Chunk,r:&mut Rng){
    for _ in 0..if ctx.lod==0{88}else{14}{
        let p=vec3(16.+r.pick(&[-1.,1.])*r.range(2.58,6.18),0.193,r.f()*32.);
        let k=r.range(0.08,0.67);
        o.mesh.obb(p,vec3(k,k*0.79,k*1.31),r.rotation(),r.pick(&[0xa18870,0x6d6864,0xaba08b]),ROCK);
        if r.chance(0.33){o.mesh.ball(p+vy(0.23),vec3(0.54,0.364,0.47),0x768842,LEAF,6);}
    }
    for j in 0..2{
        let p=vec3(16.+if j==0{3.3}else{-3.3},0.1,r.range(3.,28.));
        if !ctx.clear(p,2.0){continue;}
        car_prop(&mut o.mesh,p,r.range(-0.26,0.26),r.u64(),ctx.g.accent);
        o.wall(p+vy(0.49),vec3(1.71,1.16,3.83));
    }
}

pub fn generate(ctx:&Context<'_>,o:&mut Chunk){
    let g=ctx.g;let f=g.family;let lod=ctx.lod;let mut r=ctx.rng(Label::Layout);
    if g.kind==Kind::Tower{tower(ctx,o,&mut r);return}
    let (is_water,is_park,is_bridge,_)=megacity::chunk_role(g,ctx.c[0],ctx.c[2]);
    if is_water&&is_bridge{
        bridges::generate_bridge_tile(ctx,o,(f as i64+ctx.c[0]+ctx.c[2]).unsigned_abs() as u8);
        return;
    }
    if is_park{
        parks::build_urban_park(ctx,o,(f as i64+ctx.c[0]*3+ctx.c[2]*5).unsigned_abs() as u8);
        return;
    }
    let asphalt=match f{3|131|141=>0x2a2d38,4=>0x907960,5=>0x634c43,57=>0x75934d,129|139|151=>0x45484f,130|136|144=>0x6b6257,_=>tint(g.earth,0.86)};
    if let Some(prof)=megacity::profile(f){
        megacity::road_and_sidewalks(ctx,o,prof.road_style,asphalt,0x828488);
        for (i,(sx,sz)) in [(-1.,-1.),(-1.,1.),(1.,-1.),(1.,1.)].into_iter().enumerate(){
            lot(ctx,o,sx,sz,i as u64);
        }
        megacity::pe_landmark_accent(ctx,o);
    }else if matches!(f,71|74|81|89|94|95|98|99|110|112|113|117|118|120|121|122|123|127|128|182){
        megacity::road_and_sidewalks(ctx,o,(f%12) as u8,asphalt,0x828488);
        for (i,(sx,sz)) in [(-1.,-1.),(-1.,1.),(1.,-1.),(1.,1.)].into_iter().enumerate(){
            lot(ctx,o,sx,sz,i as u64);
        }
    }else{
        o.mesh.face(vec3(16.,0.,16.),vz(16.),vx(16.),asphalt,if f==5{TILE}else{ASPHALT});
        for (i,(sx,sz)) in [(-1.,-1.),(-1.,1.),(1.,-1.),(1.,1.)].into_iter().enumerate(){
            let q=vec3(16.+sx*10.16,0.071,16.+sz*10.16);
            o.solid(q,vec3(11.678,0.177,11.678),tint(asphalt,1.33),TILE);
            lot(ctx,o,sx,sz,i as u64);
        }
    }
    if lod<=1{
        for s in [-1.,1.]{
            for i in 0..4{
                let t=if i<2{2.34+i as f32*5.}else{24.71+(i-2)as f32*5.};
                o.mesh.face(vec3(16.+s*0.149,0.014,t),vx(0.054),vz(1.46),if f==3{0xfbbb55}else{0xcead6f},ROAD_MARKINGS);
                o.mesh.face(vec3(t,0.014,16.+s*0.149),vz(0.054),vx(1.46),0xbca77c,ROAD_MARKINGS);
            }
            let a=vec3(16.+s*4.811,0.163,9.614);
            lamp(o,a,s,if f==3{0x9cecff}else{0xffb54a},f==5);
            if lod==0&&f!=4{
                let cp=vec3(16.+s*3.45,0.01,r.range(6.,26.));
                if ctx.clear(cp,2.1){
                    car_prop(&mut o.mesh,cp,if s>0.{0.}else{PI},r.u64(),g.accent);
                    o.wall(cp+vy(0.5),vec3(1.75,1.1,3.9));
                }
            }
            if f==3||f==5||f==27{
                for k in 0..3{
                    let a=vec3(10.8,6.164+k as f32*0.314,22.);
                    let b=vec3(21.2,7.5+k as f32*0.175,24.);
                    o.mesh.arc(a,(a+b)*0.5-vy(r.range(1.,3.2)),b,0.024,0x211626,RAW,9);
                }
            }
            if f==27||f==24{
                for j in 0..8{
                    let q=vec3(16.+s*4.,0.0,2.+j as f32*4.);
                    o.mesh.block(q+vy(0.65),vec3(1.62,1.3,2.841),0x774838,WOOD);
                    o.mesh.obb(q+vy(2.714),vec3(2.76,0.179,3.75),Quat::from_rotation_z(s*0.184),r.pick(&[0xab382a,0x346b64,0xb66627]),FABRIC);
                    o.mesh.ball(q-vx(s*1.24)+vy(2.31),vec3(0.26,0.39,0.26),0xff6e2b,EMIT,9);
                }
            }
        }
        if lod==0{street::street(ctx,o);}
        if f==4{decay(ctx,o,&mut r);}
        if f==5{pipe_bridge(o);airship(&mut o.mesh,vec3(16.,32.,8.),r.f()*TAU);}
        if matches!(f,3|6|25|28){
            let y=if ctx.has_portal(){19.}else{r.range(13.,37.)};
            let q=vec3(16.,y,4.46);
            o.mesh.block(q,vec3(13.,0.619,2.94),tint(g.earth,0.87),METAL);
            for s in [-1.,1.]{
                o.mesh.block(q+vec3(0.,1.817,s*1.24),vec3(12.,2.98,0.14),g.leaf,WINDOW);
                o.mesh.block(q+vec3(0.,-0.27,s*1.491),vec3(12.,0.107,0.131),g.accent,NEON);
            }
            o.mesh.block(q+vy(3.36),vec3(12.,0.36,2.72),g.earth,METAL);
        }
        if f==24||f==26{o.mesh.face(vec3(16.,0.049,16.),vz(16.),vx(4.29),0x327185,WATER);}
        if f==26{for s in [-1.,1.]{
            let a=vec3(16.+s*6.5,14.72,10.3);
            o.mesh.rod(a,a+vy(4.46),2.04,0x98533e,WOOD,12);o.mesh.tube(a+vy(4.46),a+vy(6.),2.39,0.15,0x563f3e,METAL,12);
        }}
    }
}

/// MX-20 Infinite skyscraper drift: per-7-floor template + mutations + every-97th-floor event floor.
fn tower(ctx:&Context<'_>,o:&mut Chunk,r:&mut Rng){
    let g=ctx.g;let lod=ctx.lod;let cy=ctx.c[1];
    let tmpl=hash2(g.id^0x7023,cy.div_euclid(7),0);
    let event_floor=(cy.rem_euclid(97)==0)&&(cy!=0);
    let color=tint(g.earth,0.85+0.4*u01(tmpl));
    for s in [-1.,1.]{for t in [-1.,1.]{
        if event_floor&&s<0.&&t<0.{continue;} // missing corner wing on event floor
        let a=vec3(16.+s*11.,0.,16.+t*11.);
        let col=if event_floor{g.accent}else{color};
        o.solid(a+vy(16.),vec3(9.9,32.,9.9),col,WINDOW);
        if lod<2{
            for k in 0..4{
                let p=a+vy(k as f32*8.);
                o.mesh.block(p,vec3(10.49,0.43,10.49),g.leaf,METAL);
                if k==0||k==2{o.mesh.block(p+vy(0.496),vec3(10.31,0.167,10.31),g.accent,EMIT);}
            }
            for j in [-1.,1.]{o.mesh.block(a+vec3(j*4.77,16.,-t*4.988),vec3(0.26,32.,0.327),g.leaf,METAL);}
        }
    }}
    let center=vec3(16.,-0.18,16.);
    for axis in [Vec3::X,Vec3::Z]{
        let size=axis*27.4+vec3(4.6,0.36,4.6);o.solid(center,size,color,METAL);
        if lod<=1{
            let side=axis.cross(Vec3::Y);
            for s in [-1.,1.]{for t in [-1.,1.]{
                let a=center+side*s*2.18+axis*t*3.1;
                o.mesh.beam(a+vy(1.18),a+axis*t*12.74+vy(1.18),0.07,0.07,g.accent,EMIT);
                for j in 0..7{o.mesh.block(a+axis*t*2.*j as f32+vy(0.651),vec3(0.087,1.12,0.087),g.leaf,METAL);}
            }}
        }
    }
    if event_floor&&lod==0{
        // Indoor sky-garden on every 97th floor.
        o.mesh.face(vec3(16.,0.1,16.),vx(3.5),vz(3.5),0x4b8747,GRASS);
        for _ in 0..8{
            let gp=vec3(16.+r.range(-2.5,2.5),0.1,16.+r.range(-2.5,2.5));
            o.mesh.ball(gp+vy(0.8),vec3(0.9,0.8,0.9),0x56964c,LEAF,6);
        }
    }
    let elevator=vec3(17.51,1.21,20.);
    o.mesh.block(elevator,vec3(0.44,2.42,0.738),g.leaf,METAL);
    o.mesh.block(elevator-vx(0.24),vec3(0.031,1.21,0.471),g.accent,EMIT);
    o.object(elevator,vec3(0.88,2.42,0.82),Action::Elevator,ctx.seed);
    if g.family==52{
        o.mesh.block(vec3(16.,-0.49,16.),vec3(2.,0.721,32.),0xc87839,BRICK);
        for s in [-1.,1.]{o.mesh.block(vec3(16.+s*0.7,0.09,16.),vec3(0.12,0.14,32.),0x262936,METAL);}
    }
}
const ROAD_MARKINGS:u8=173;
