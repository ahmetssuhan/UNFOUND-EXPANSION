#![forbid(unsafe_code)]
use gen_core::*;
use mat::*;
pub const GEN_VERSION:u32=1;
const INK:u32=0x211b31;
/// The strip's step height never exceeds a normal jump. The low path remains open.
pub fn generate(ctx:&Context<'_>,o:&mut Chunk,ground:impl Fn(f32)->f32){
    let g=ctx.g;let mut r=ctx.rng(Label::Layout);let m=&mut o.mesh;
    let dark=if g.family==46{0x130e20}else{g.earth};
    for i in 0..32{
        let x=i as f32+0.5;let y=ground(x);
        m.block(vec3(x,y-4.5,16.),vec3(1.003,9.,0.62),dark,UNLIT);
        m.block(vec3(x,y-0.039,16.34),vec3(1.01,0.096,0.068),g.accent,SOFT);
        for _ in 0..6{
            let p=vec3(x+r.range(-0.48,0.48),y,16.36);
            m.tri(p-vx(0.024),p+vx(0.024),p+vec3(0.066,r.range(0.05,0.286),0.),dark,UNLIT);
        }
        if r.chance(0.25){
            let a=vec3(x,y,15.64);let h=r.range(1.6,5.6);
            tree(m,a,h,blend(dark,g.leaf,0.26),&mut r);
        }
    }
    for i in 0..3{
        let a=vec3(8.+i as f32*4.,0.784+(i%2) as f32*0.682,16.);
        let size=vec3(2.6,0.184,0.352);
        m.block(a,size,dark,UNLIT);
        for j in 0..6{
            let q=a+vx(j as f32*0.38-1.);
            m.tri(q,q+vx(0.32),q-vy(r.range(0.19,0.51)),dark,UNLIT);
        }
        o.solids.push(Aabb::new(a,size));
    }
}
fn tree(m:&mut Mesh,p:Vec3,h:f32,c:u32,r:&mut Rng){
    let top=p+vec3(r.range(-0.46,0.46),h,0.);
    m.tri(p-vx(0.21),p+vx(0.21),top,c,UNLIT);
    for k in 0..6{
        let a=p.lerp(top,0.39+k as f32*0.079);
        let sign=if k%2==0{1.}else{-1.};let q=a+vec3(sign*r.range(0.45,1.41),h*0.18,0.0);
        m.tri(a-vy(0.123),a+vy(0.06),q,c,UNLIT);
        let w=r.range(0.39,1.02);
        m.ball(q,vec3(w,w*0.59,0.083),c,UNLIT,7);
    }
}
/// M-79. Camera-relative layered cuts with continuous parallax across chunk boundaries.
pub fn distant(m:&mut Mesh,g:&Genome,origin:Coord,eye:Vec3,t:f32){
    let x=origin[0] as f64*32.+eye.x as f64;
    for i in 0..6{
        let scale=0.09+0.128*i as f64;let scroll=x*scale;
        let cell=(scroll/3.).floor()as i64;
        let col=blend(g.mist,g.leaf,0.17+i as f32*0.134);
        let key=child(g.id,Label::Sky,i as u64);
        for j in cell-6..=cell+6{
            let mut r=Rng::new(hash2(key,j,0));
            let point=|k:i64|vec3(eye.x+(k as f64*3.-scroll)as f32,1.+6.*u01(hash2(key,k,0))-i as f32*0.74,-20.+i as f32*4.);
            let a=point(j);let b=point(j+1);
            m.quad([a,b,b-vy(18.),a-vy(18.)],col,UNLIT);
            if i>=3&&r.chance(0.48){let h=r.range(0.85,3.34);tree(m,a,h,col,&mut r);}
            if i==2&&r.chance(0.33){
                m.block(a+vy(0.45),vec3(1.25,2.3,0.34),col,UNLIT);
                m.tri(a+vec3(-0.95,1.6,0.0),a+vec3(0.951,1.6,0.0),a+vy(2.4),col,UNLIT);
                m.face(a+vec3(0.14,0.63,0.24),vx(0.119),vy(0.22),0xffbe6c,EMIT);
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
