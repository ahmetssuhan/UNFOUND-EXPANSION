use super::*;
use super::bedroom::{Layout,RoomState};

pub fn wardrobe(o:&mut Chunk,g:&Genome,l:&Layout){
    let p=Vec3::from(l.wardrobe);
    let wood=l.wood;let trim=tint(wood,1.23);let shade=tint(wood,0.59);
    for s in [-1.,1.]{
        let x=s*0.811;
        o.solid(p+vec3(x,1.22,-0.43),vec3(0.124,2.42,0.91),wood,WOOD);
        for (w,d,h,z,col) in [(0.093,0.12,2.28,0.036,shade),(0.072,0.075,2.24,0.104,trim),(0.035,0.021,2.17,0.149,wood)]{
            o.mesh.block(p+vec3(x,1.236,z),vec3(w,h,d),col,WOOD);
        }
        for y in [0.114,0.19,2.29,2.342]{
            o.mesh.block(p+vec3(x,y,0.092),vec3(0.147,0.038,0.159),trim,WOOD);
        }
        o.mesh.ball(p+vec3(x,0.064,0.02),vec3(0.09,0.086,0.092),wood,WOOD,14);
    }
    let m=&mut o.mesh;
    for (w,d,y,h,c) in [(1.774,0.91,2.377,0.157,wood),(1.842,0.99,2.462,0.068,trim),(1.878,1.035,2.51,0.036,shade),(1.728,0.92,0.097,0.129,shade),(1.757,0.963,0.162,0.041,trim)]{
        m.block(p+vec3(0.,y,-0.322),vec3(w,h,d),c,WOOD);
    }
    // The arch echoes the ring floating above Thresholds outside.
    let a=p+vec3(0.,2.411,0.197);
    m.rod(a-vz(0.023),a+vz(0.005),0.169,shade,WOOD,32);
    m.ring(a+vz(0.008),Vec3::Z,0.149,0.006,l.brass,METAL,40);
    star(m,a+vz(0.011),vx(0.118),vy(0.118),l.brass,METAL,8);
    for s in [-1.,1.]{
        for y in [2.386,2.426]{m.block(p+vec3(s*0.487,y,0.17),vec3(0.515,0.007,0.009),l.brass,METAL);}
        star(m,p+vec3(s*0.782,2.4,0.177),vx(0.029),vy(0.044),l.brass,METAL,4);
    }
    m.block(p+vec3(0.,1.17,-1.52),vec3(1.68,2.34,0.072),0x141123,RAW);
    m.block(p+vec3(0.,1.13,-1.47),vec3(1.48,2.,0.043),0x91deff,PORTAL);
    m.rod(p+vec3(-0.78,2.12,-0.3),p+vec3(0.78,2.12,-0.3),0.023,l.brass,METAL,12);
    for j in 0..8{
        let s=if j%2==0{-1.}else{1.};
        let x=(0.51+0.063*(j/2) as f32)*s;
        let top=p+vec3(x,2.064,-0.27);
        let c=[0x633f3b,0x263847,0x2d3543,0x83543d,0x4a3750,0x283a47,0x453135,0x51474b][j];
        m.rod(top,top+vy(0.079),0.008,l.brass,METAL,6);
        let q=rot(0.26*s);
        m.ellipsoid(top-vy(0.71),vec3(0.087,0.767,0.235),q,c,CURTAIN,9);
        m.ellipsoid(top-vy(0.31)+vz(0.11),vec3(0.088,0.41,0.115),q,tint(c,1.13),CURTAIN,9);
    }
    if g.kind==Kind::Home{
        o.object(p+vec3(0.,1.25,0.074),vec3(1.55,2.28,0.23),Action::Wardrobe,1);
    }else{
        o.object(p+vec3(0.,1.25,0.074),vec3(1.55,2.28,0.23),Action::Wardrobe,711);
        o.wall(p+vy(1.2),vec3(1.6,2.37,0.13));
    }
    o.wall(p+vec3(0.,2.595,0.),vec3(1.88,0.53,0.91));
}
fn leaf(m:&mut Mesh,l:&Layout,s:f32,angle:f32){
    let w=0.742;
    let start=m.index();let wood=l.wood;let shade=tint(wood,0.63);
    let trim=tint(wood,1.24);
    m.block(vy(1.222),vec3(w,2.13,0.078),wood,WOOD);
    for (y,h) in [(0.485,0.43),(1.487,1.359)]{
        for (depth,pad,col) in [(0.045,0.136,shade),(0.049,0.165,trim),(0.054,0.195,shade),(0.061,0.223,tint(wood,0.94))]{
            m.block(vec3(0.,y,depth),vec3(w-pad,h-pad+0.108,0.011),col,WOOD);
        }
    }
    for side in [-1.,1.]{
        m.block(vec3(side*0.338,1.228,0.044),vec3(0.009,2.035,0.012),trim,WOOD);
        for y in [0.23,0.74,2.214]{
            m.block(vec3(0.,y,0.046),vec3(0.682,0.013,0.014),trim,WOOD);
        }
    }
    for y in [0.366,1.13,2.034]{
        m.block(vec3(s*0.358,y,0.022),vec3(0.038,0.12,0.082),l.brass,METAL);
        m.rod(vec3(s*0.376,y-0.068,0.061),vec3(s*0.376,y+0.068,0.061),0.012,l.brass,METAL,8);
    }
    // Constellation carved in each raised door panel.
    let center=vec3(0.0,1.755,0.072);
    m.ring(center,Vec3::Z,0.153,0.004,tint(l.brass,0.81),METAL,40);
    if s<0.{
        star(m,center,vx(0.128),vy(0.154),l.brass,METAL,8);
        m.rod(center+vz(0.002),center+vz(0.008),0.064,0xffd789,METAL,24);
    }else{
        m.rod(center,center+vz(0.005),0.115,l.brass,METAL,28);
        m.rod(center+vec3(0.041,0.015,0.006),center+vec3(0.041,0.015,0.008),0.097,tint(wood,0.94),WOOD,28);
        star(m,center+vec3(0.067,0.028,0.01),vx(0.037),vy(0.052),IVORY,METAL,4);
    }
    for i in 0..3{
        star(m,vec3(0.,1.44-0.115*i as f32,0.073),vx(0.020),vy(0.038),l.brass,METAL,4);
    }
    let x=-s*0.285;let p=vec3(x,1.143,0.081);
    m.ellipsoid(p,vec3(0.045,0.107,0.014),Quat::IDENTITY,l.brass,METAL,14);
    m.rod(p,p+vz(0.057),0.018,shade,WOOD,9);
    m.ball(p+vz(0.064),Vec3::splat(0.036),l.brass,METAL,15);
    m.ring(p+vec3(0.,-0.056,0.083),Vec3::Z,0.063,0.009,l.brass,METAL,18);
    m.ball(p+vec3(0.,-0.126,0.083),Vec3::splat(0.014),IVORY,METAL,9);
    if s>0.0{
        m.block(p-vy(0.068)+vz(0.013),vec3(0.006,0.023,0.007),DARK,RAW);
    }
    let q=rot(s*angle);
    let pos=Vec3::from(l.wardrobe)+vec3(s*0.751,0.,0.062)+q*vx(-s*w*0.5);
    m.transform(start,pos,q,Vec3::ONE);
}

pub fn hallway(o:&mut Chunk,g:&Genome,l:&Layout){
    let p=vz(l.half_depth);
    for s in [-1.,1.]{
        o.solid(p+vec3(1.41*s,1.44,0.),vec3(1.72,2.88,0.11),l.wall,PLASTER);
        o.mesh.block(p+vec3(s*0.586,1.13,-0.084),vec3(0.115,2.26,0.134),l.trim,WOOD);
    }
    o.solid(p+vy(2.55),vec3(1.15,0.69,0.13),l.wall,PLASTER);
    o.mesh.block(p+vec3(0.,2.253,-0.079),vec3(1.37,0.135,0.157),l.trim,WOOD);
    if g.kind==Kind::Parallel{
        o.mesh.face(p+vec3(0.,1.104,0.1),vx(0.627),vy(1.103),0x91ffff,PORTAL);
        o.object(p+vec3(0.,1.125,-0.088),vec3(1.14,2.25,0.16),Action::Exit,3);
    }else{
        o.object(p+vec3(0.,1.125,-0.088),vec3(1.14,2.25,0.16),Action::Hall,2);
    }
}
pub fn animate(m:&mut Mesh,g:&Genome,l:&Layout,state:&RoomState){
    let a=ease(state.open)*1.83;
    for s in [-1.,1.]{leaf(m,l,s,a);}
    let p=Vec3::from(l.wardrobe);
    if g.kind==Kind::Home&&a<0.23{
        m.block(p+vec3(0.,1.215,0.061),vec3(0.007,2.1,0.011),0x96eaff,NEON);
        m.block(p+vec3(0.,0.184,0.086),vec3(1.48,0.01,0.02),0x95ddff,EMIT);
    }
    let start=m.index();
    let panel=if g.kind==Kind::Home{0x8c634c}else{g.leaf};
    m.block(vy(1.11),vec3(1.078,2.22,0.076),panel,WOOD);
    for (y,h) in [(0.57,0.75),(1.58,0.94)]{for(d,sh,c)in[(0.04,0.0,tint(panel,0.7)),(0.05,0.039,tint(panel,1.2)),(0.06,0.088,panel)]{
        m.block(vec3(0.,y,-d),vec3(0.85-sh,h-sh,0.014),c,WOOD);
    }}
    let pp=vec3(-0.394,1.022,-0.108);
    m.rod(pp,pp+vz(0.087),0.048,l.brass,METAL,14);
    m.beam(pp,pp+vec3(0.16,-state.handle*0.075,0.),0.034,0.034,l.brass,METAL);
    if g.kind==Kind::Parallel{
        let center=vec3(0.,1.61,-0.093);
        for i in 0..3{m.ring(center,Vec3::Z,0.14+0.037*i as f32,0.003,g.accent,EMIT,36);}
        star(m,center,vx(0.106),vy(0.135),0xffedca,NEON,8);
    }
    let q=rot(-1.68*ease(state.exit));
    m.transform(start,vec3(0.538,0.,l.half_depth-0.08)+q*vx(-0.538),q,Vec3::ONE);
    if g.kind==Kind::Home&&state.kitchen_glow>0.01{
        let glow=tint(0xffb459,0.55+0.45*state.kitchen_glow);
        m.block(vec3(0.,0.012,l.half_depth-0.052),vec3(1.04,0.014,0.036),glow,EMIT);
    }
}
