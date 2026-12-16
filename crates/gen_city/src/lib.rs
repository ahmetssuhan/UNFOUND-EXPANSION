#![forbid(unsafe_code)]
use gen_core::*;
use mat::*;
mod brass;
use brass::*;
pub const GEN_VERSION:u32=1;
fn neon_sign(m:&mut Mesh,r:&mut Rng,p:Vec3,angle:f32,h:f32,bg:u32,c:u32,detail:bool){
    let start=m.index();let width=(h*0.273).min(2.18);
    m.block(Vec3::ZERO,vec3(width,h,0.216),bg,METAL);
    for s in [-1.,1.]{
        m.block(vec3(width*s*0.481,0.,0.119),vec3(0.044,h,0.04),c,NEON);
        m.block(vec3(0.,h*s*0.491,0.119),vec3(width,0.053,0.04),c,NEON);
    }
    // The glyph alphabet combines diagonals, mirrored strokes, dots and bars.
    let count=(h/width).round() as i32;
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
fn facade(ctx:&Context<'_>,o:&mut Chunk,p:Vec3,angle:f32,width:f32,h:f32,r:&mut Rng){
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
    if matches!(f,3|27|47|6){
        let pos=vec3(width*0.356,6.68,0.62);
        let height=r.range(3.96,6.3);neon_sign(m,r,pos,0.,height,0x151729,c,detail);
        m.block(vec3(0.,3.891,0.32),vec3(width-0.413,0.17,0.726),c,NEON);
        m.block(vec3(0.,4.311,0.05),vec3(width*0.61,0.856,0.31),dark,METAL);
        for k in -3..=3{m.block(vec3(k as f32*0.53,4.327,0.23),vec3(0.283,r.range(0.18,0.546),0.07),c,EMIT);}
        if detail&&h>23.{
            let first=m.index();
            m.block(Vec3::ZERO,vec3(width*0.69,5.6,0.25),0x101839,METAL);
            for i in 0..5{
                let a=i as f32*0.88;let rad=(i as f32*0.26+0.56).min(width*0.28);
                m.ring(vec3(a.sin()*0.69,a.cos()*0.4,0.137),Vec3::Z,rad,0.044,c,NEON,24);
            }
            m.crystal(vz(0.31),vec3(0.5,1.41,0.42),g.accent,EMIT);
            m.transform(first,vec3(-0.35,16.9,0.31),rot(0.0),Vec3::ONE);
        }
    }
    for k in 0..if detail{4}else{1}{
        let y=5.6+k as f32*3.21;
        if y>h-3.{break}
        let x=width*r.range(-0.33,0.12);
        m.block(vec3(x,y,0.421),vec3(2.39,0.144,1.02),dark,METAL);
        m.block(vec3(x,y+0.836,0.921),vec3(2.37,0.049,0.046),col,METAL);
        for j in 0..7{m.block(vec3(x-1.16+j as f32*0.382,y+0.414,0.923),vec3(0.034,0.824,0.032),col,METAL);}
        if f==4||f==57||f==28{
            for _ in 0..6{let p=vec3(x+r.range(-0.97,0.97),y+0.24,1.01);
                let q=p-vy(r.range(0.25,2.214));m.rod(p,q,0.031,0x3b683a,BARK,4);
                m.ball(p,vec3(0.508,0.435,0.418),0x618547,LEAF,6);m.ball(q,vec3(0.124,0.39,0.14),0x638348,LEAF,6);
            }
        }
    }
    if f==5{brass_front(m,r,width,h,detail);}
    if detail{
        for i in 0..3{
            let a=vec3(-width*0.382,5.44+i as f32*4.113,0.265);
            if a.y>h{break}
            m.block(a,vec3(1.26,0.772,0.63),0x6c6861,METAL);
            m.rod(a+vz(0.314),a+vz(0.347),0.31,0x29272a,RAW,10);
            for k in 0..6{m.block(a+vec3(0.,-0.216+0.086*k as f32,0.361),vec3(0.972,0.017,0.029),0x998e83,METAL);}
        }
    }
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
    let mut r=Rng::new(child(ctx.seed,Label::Layout,index));
    let q=vec3(16.+side*10.6,0.16,16.+row*10.6);
    let angle=-side*HALF_PI;
    let w=9.94;let d=9.96;
    let mut h=r.range(24.,114.)*g.scale;
    match f{
        3=>h+=r.range(0.,114.),4=>h*=0.58,5=>h=r.range(15.,49.),24=>h=r.range(9.,24.),26=>h=r.range(10.,36.),
        27|57=>h=r.range(5.1,12.7),25=>h*=2.7,_=>{}
    }
    let c=shade(g.earth,r.u64(),0.27);let trim=shade(g.leaf,r.u64(),0.25);
    let base=if lod==0{
        gen_interior::apartment(o,g,q,angle,w,d,child(ctx.seed,Label::Props,index),ctx.c==ORIGIN||index==0);
        3.88
    }else{0.};
    let mat=match f{4=>BRICK,5|24=>BRICK,25=>PLASTER,56=>PAPER,_=>WINDOW};
    let shaft_first=o.mesh.index();
    let m=&mut o.mesh;
    let size=vec3(d,h-base,w);
    let lean=if f==4&&r.chance(0.64){r.range(-0.276,0.241)}else{0.};
    let top=h*0.72;
    m.block(q+vy((base+h)*0.5),size,c,mat);
    if matches!(f,4|5|24|25|56){
        for s in [-1.,1.]{
            m.block(q+vec3(s*(d*0.5+0.014),(base+h)*0.5,0.),vec3(0.029,h-base,w*0.743),trim,WINDOW);
            m.block(q+vec3(0.0,(base+h)*0.5,s*(w*0.5+0.014)),vec3(d*0.754,h-base,0.029),trim,WINDOW);
        }
    }
    if lod<=2{
        let b=vec3(d+0.361,0.17,w+0.361);
        for j in 0..((h/3.6) as usize).min(if lod==0{16}else{6}){
            m.block(q+vy(3.92+j as f32*3.6),b,tint(c,0.636),METAL);
        }
        m.block(q+vy(top),vec3(d+0.46,0.423,w+0.46),trim,METAL);
        m.block(q+vy(h),vec3(d+0.46,0.534,w+0.46),trim,METAL);
        if f==4{
            for _ in 0..10{
                let p=q+vec3(r.range(-4.,4.),h,r.range(-4.,4.));
                m.obb(p,vec3(2.34,r.range(1.,8.),2.94),Quat::from_rotation_z(r.range(-0.4,0.4)),trim,ROCK);
                if lod==0{m.ball(p+vy(1.97),vec3(2.,1.26,1.7),0x7e934a,LEAF,6);}
            }
        }else if f==5{
            m.tube(q+vy(h),q+vy(h+4.),7.,3.6,0x403938,METAL,4);
            m.ball(q+vy(h+3.319),vec3(3.,3.7,3.),0xb57a32,METAL,11);
            for s in [-1.,1.]{chimney(m,q+vec3(s*3.22,h,3.2),r.range(5.,15.),0.69);}
        }else if f==57||f==24{
            m.tube(q+vy(h),q+vy(h+3.),7.34,1.2,0x915040,BRICK,4);
        }else{
            m.block(q+vy(h+1.6),vec3(7.,3.1,6.),c,WINDOW);
            m.rod(q+vy(h+3.),q+vy(h+14.),0.09,trim,METAL,5);
            m.ball(q+vy(h+14.),Vec3::splat(0.318),0xff4129,NEON,5);
        }
    }
    if lean!=0.{
        let a=Quat::from_rotation_z(lean);
        m.transform(shaft_first,q-a*q, a,Vec3::ONE);
    }
    if lod<2{
        facade(ctx,o,q-vx(side*(d*0.5+0.054)),angle,w,h,&mut r);
        if lod==0{facade(ctx,o,q-vz(row*(w*0.5+0.054)),if row<0.{0.}else{PI},d,h,&mut r);}
    }
}
fn decay(ctx:&Context<'_>,o:&mut Chunk,r:&mut Rng){
    for _ in 0..if ctx.lod==0{106}else{16}{
        let p=vec3(16.+r.pick(&[-1.,1.])*r.range(2.58,6.18),0.193,r.f()*32.);
        let k=r.range(0.08,0.67);
        o.mesh.obb(p,vec3(k,k*0.79,k*1.31),r.rotation(),r.pick(&[0xa18870,0x6d6864,0xaba08b]),ROCK);
        if r.chance(0.33){o.mesh.ball(p+vy(0.23),vec3(0.54,0.364,0.47),0x768842,LEAF,6);}
    }
    for j in 0..2{
        let p=vec3(16.+if j==0{3.3}else{-3.3},0.1,r.range(3.,28.));
        let start=o.mesh.index();
        o.mesh.block(vy(0.486),vec3(1.63,0.69,3.87),0x83412e,METAL);
        o.mesh.block(vy(0.957),vec3(1.436,0.57,2.14),0x384044,GLASS);
        o.mesh.block(vy(1.27),vec3(1.519,0.073,2.34),0x855439,METAL);
        for s in [-1.,1.]{for t in [-1.,1.]{
            let a=vz(1.238*s)+vy(0.32);
            o.mesh.rod(a+vx(0.72*t),a+vx(0.906*t),0.36,0x242126,RAW,9);
            o.mesh.block(vec3(0.493*t,0.624,1.941*s),vec3(0.431,0.128,0.061),0xc99f7f,METAL);
        }}
        o.mesh.transform(start,p,rot(r.range(-0.26,0.26))*Quat::from_rotation_z(r.range(-0.078,0.078)),Vec3::ONE);
        o.wall(p+vy(0.49),vec3(1.71,1.16,3.83));
    }
}
pub fn generate(ctx:&Context<'_>,o:&mut Chunk){
    let g=ctx.g;let f=g.family;let lod=ctx.lod;let mut r=ctx.rng(Label::Layout);
    if g.kind==Kind::Tower{tower(ctx,o,&mut r);return}
    let asphalt=match f{3=>0x303044,4=>0x907960,5=>0x634c43,57=>0x75934d,_=>tint(g.earth,0.86)};
    o.mesh.face(vec3(16.,0.,16.),vz(16.),vx(16.),asphalt,if f==5{TILE}else{ROAD});
    for (i,(sx,sz)) in [(-1.,-1.),(-1.,1.),(1.,-1.),(1.,1.)].into_iter().enumerate(){
        let q=vec3(16.+sx*10.16,0.071,16.+sz*10.16);
        o.solid(q,vec3(11.678,0.177,11.678),tint(asphalt,1.33),TILE);
        lot(ctx,o,sx,sz,i as u64);
    }
    if lod<=1{
        for s in [-1.,1.]{
            for i in 0..4{
                let t=if i<2{2.34+i as f32*5.}else{24.71+(i-2)as f32*5.};
                o.mesh.face(vec3(16.+s*0.149,0.014,t),vx(0.054),vz(1.46),if f==3{0xfbbb55}else{0xcead6f},RAW);
                o.mesh.face(vec3(t,0.014,16.+s*0.149),vz(0.054),vx(1.46),0xbca77c,RAW);
            }
            let a=vec3(16.+s*4.811,0.163,9.614);
            lamp(o,a,s,if f==3{0x9cecff}else{0xffb54a},f==5);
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
                    for _ in 0..8{o.mesh.ball(q+vec3(r.range(-0.69,0.69),1.37,r.range(-1.1,1.1)),Vec3::splat(0.139),g.accent,RAW,6);}
                }
            }
        }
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
fn tower(ctx:&Context<'_>,o:&mut Chunk,r:&mut Rng){
    let g=ctx.g;let lod=ctx.lod;let color=tint(g.earth,r.range(0.84,1.38));
    for s in [-1.,1.]{for t in [-1.,1.]{
        let a=vec3(16.+s*11.,0.,16.+t*11.);
        o.solid(a+vy(16.),vec3(9.9,32.,9.9),color,WINDOW);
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
    let elevator=vec3(17.51,1.21,20.);
    o.mesh.block(elevator,vec3(0.44,2.42,0.738),g.leaf,METAL);
    o.mesh.block(elevator-vx(0.24),vec3(0.031,1.21,0.471),g.accent,EMIT);
    o.object(elevator,vec3(0.88,2.42,0.82),Action::Elevator,ctx.seed);
    if g.family==52{
        o.mesh.block(vec3(16.,-0.49,16.),vec3(2.,0.721,32.),0xc87839,BRICK);
        for s in [-1.,1.]{o.mesh.block(vec3(16.+s*0.7,0.09,16.),vec3(0.12,0.14,32.),0x262936,METAL);}
    }
}
