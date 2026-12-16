#![forbid(unsafe_code)]
use gen_core::*;
use mat::*;
mod bedroom;
mod door;
pub mod layout;
pub mod shops;
mod rooms;
pub use rooms::{apartment,generate};
pub use layout::{annealed_apartment,solve_room_layout,hang_wall_art,table_shaped};
pub use shops::{build_shop,pick_unique_shop,ShopCatalog,ShopSignature};
pub use bedroom::{bedroom,animate,RoomState,Layout,cup};
pub const GEN_VERSION:u32=1;
const IVORY:u32=0xf9e8bf;
const DARK:u32=0x241c28;
const BOOKS:[u32;12]=[0x26636e,0xb95535,0xeaad5e,0x433047,0x395170,0x809064,0xaf4b42,0xe2c796,0x773e31,0x38536d,0x644e66,0x325051];
fn star(m:&mut Mesh,p:Vec3,u:Vec3,v:Vec3,col:u32,mat:u8,points:u32){
    let mut prev=p+v;
    for i in 1..=2*points{
        let (s,c)=(PI*i as f32/points as f32).sin_cos();
        let next=p+(u*s+v*c)*if i%2==0{1.}else{0.40};
        m.tri(p,prev,next,col,mat);prev=next;
    }
}
pub fn books(m:&mut Mesh,r:&mut Rng,p:Vec3,w:f32,h:f32){
    let mut x=0.0;
    while x<w-0.055{
        let width=r.range(0.028,0.067);let height=r.range(0.61,1.)*h;let d=r.range(0.136,0.19);
        let color=r.pick(&BOOKS);
        let a=p+vec3(x+width*0.5,height*0.5,d*0.5);
        m.block(a,vec3(width,height,d),color,FABRIC);
        if r.chance(0.85){
            let b=a+vz(d*0.5+0.001);
            for y in [height*0.35,-height*0.36,-height*0.29]{
                m.face(b+vy(y),vx(width*0.45),vy(0.0023),0xe6bb80,METAL);
            }
            if r.chance(0.5){m.face(b,vx(width*0.25),vy(0.026),IVORY,PAPER);}
        }
        x+=width+0.003;
    }
}
pub fn plant(m:&mut Mesh,r:&mut Rng,p:Vec3,k:f32,pot:u32){
    m.tube(p,p+vy(0.16*k),0.073*k,0.103*k,pot,RAW,12);
    m.rod(p+vy(0.145*k),p+vy(0.17*k),0.11*k,pot,RAW,12);
    m.rod(p+vy(0.169*k),p+vy(0.171*k),0.092*k,0x453228,ROCK,12);
    for i in 0..14{
        let a=2.4*i as f32;let n=polar(a,1.);let v=n.cross(Vec3::Y);
        let o=p+vy(0.165*k);let h=r.range(0.06,0.27);
        let end=o+(n*r.range(0.08,0.25)+vy(h))*k;
        let mid=o.lerp(end,0.64)+vy(0.064*k);let leaf=r.pick(&[0x56875e,0x5c9360,0x3e774e,0x8ba64f]);
        m.tri(o,mid+v*0.039*k,end,leaf,RAW);m.tri(o,mid-v*0.039*k,end,tint(leaf,0.82),RAW);
    }
}
pub fn chair(m:&mut Mesh,p:Vec3,angle:f32,c:u32){
    let first=m.index();
    for dx in [-0.18,0.18]{for dz in [-0.18,0.18]{
        m.beam(vec3(dx*1.12,0.02,dz*1.12),vec3(dx,0.46,dz),0.039,0.039,tint(c,0.78),WOOD);
    }}
    m.block(vy(0.455),vec3(0.45,0.065,0.45),c,WOOD);
    m.ball(vy(0.496),vec3(0.239,0.04,0.233),0x944831,FABRIC,12);
    for dx in [-0.19,-0.09,0.,0.09,0.19]{
        m.beam(vec3(dx,0.46,0.186),vec3(dx,0.93,0.24),0.031,0.033,c,WOOD);
    }
    m.obb(vec3(0.,0.886,0.23),vec3(0.48,0.103,0.05),Quat::from_rotation_x(0.115),c,WOOD);
    m.transform(first,p,rot(angle),Vec3::ONE);
}
pub fn table(m:&mut Mesh,p:Vec3,w:f32,d:f32,c:u32){
    for x in [-w*0.435,w*0.435]{for z in [-d*0.407,d*0.407]{
        m.block(p+vec3(x,0.361,z),vec3(0.064,0.72,0.064),tint(c,0.75),WOOD);
        m.block(p+vec3(x,0.052,z),vec3(0.072,0.048,0.072),0xc09356,METAL);
    }}
    m.block(p+vy(0.698),vec3(w-0.083,0.066,d-0.091),tint(c,0.72),WOOD);
    m.block(p+vy(0.75),vec3(w,0.054,d),c,WOOD);
    m.block(p+vy(0.731),vec3(w+0.006,0.008,d+0.006),tint(c,1.23),WOOD);
}
pub fn lamp(m:&mut Mesh,p:Vec3,scale:f32,color:u32){
    let base=m.index();
    m.tube(Vec3::ZERO,vy(0.039),0.11,0.086,0xb99154,METAL,16);
    m.rod(vy(0.02),vy(0.39),0.018,0x956437,METAL,10);
    m.ball(vy(0.16),vec3(0.071,0.1,0.071),0x236366,RAW,16);
    m.tube(vy(0.27),vy(0.464),0.177,0.098,color,EMIT,18);
    for(y,rad)in[(0.27,0.18),(0.46,0.103)]{m.rod(vy(y),vy(y+0.011),rad,0xb58649,METAL,18);}
    m.ball(vy(0.49),Vec3::splat(0.024),0xdba658,METAL,10);
    m.transform(base,p,Quat::IDENTITY,Vec3::splat(scale));
}
pub fn painting(m:&mut Mesh,p:Vec3,w:f32,h:f32,rotation:f32,seed:u64){
    let first=m.index();let mut r=Rng::new(seed);
    let bg=r.pick(&[0x193955,0x2f405b,0x482f50,0x205458]);
    let sun=r.pick(&[0xf6a34f,0xf18f65,0xf2df9e,0xffca78]);
    m.block(Vec3::ZERO,vec3(w+0.046,h+0.046,0.04),0x643b2c,WOOD);
    m.block(vz(0.017),vec3(w+0.017,h+0.017,0.014),0xb28a57,METAL);
    m.face(vz(0.026),vx(w*0.5),vy(h*0.5),IVORY,PAPER);
    m.face(vz(0.027),vx(w*0.44),vy(h*0.45),bg,PAPER);
    let a=vec3(w*0.078,h*0.111,0.03);
    m.rod(a,a+vz(0.002),w*0.21,sun,PAPER,32);
    let mut last=0.;for i in 0..=32{
        let t=i as f32*TAU/32.;
        let curve=|u:f32|a+vec3(u.cos()*0.332*w,(u.cos()*0.096+u.sin()*0.063)*w,u.sin()*0.009);
        if i>0{m.beam(curve(last),curve(t),0.009,0.005,IVORY,PAPER);}
        last=t;
    }
    for j in 0..3{
        let mut prev=vec3(-w*0.44,-h*0.15,0.04);
        for i in 1..=9{let x=-w*0.44+w*0.88*i as f32/9.;let z=0.04+0.002*j as f32;
            let end=vec3(x,h*(r.range(-0.215,0.02)-0.10*j as f32),z);
            m.quad([prev,end,vec3(x,-h*0.45,z),vec3(prev.x,-h*0.45,z)],[0xab6650,0x53465c,0x192538][j],PAPER);
            prev=end;
        }
    }
    for _ in 0..21{
        let x=r.range(-0.407,0.407);let y=r.range(0.03,0.421);
        if (x-0.078).abs()>0.21||y>0.32{star(m,vec3(x*w,y*h,0.043),vx(0.008),vy(0.012),IVORY,PAPER,4);}
    }
    m.transform(first,p,rot(rotation),Vec3::ONE);
}
