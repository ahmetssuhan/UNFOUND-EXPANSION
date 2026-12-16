//! Shopfront grammar and street furniture. Built in storefront-local space,
//! separate from the open front door and furniture in the apartment.
use super::*;
const SOOT:u32=0x252331;
const BRASS:u32=0xcd8941;
const WOODEN:u32=0x62372b;
const MILK:u32=0xffdf98;
fn arch(m:&mut Mesh,p:Vec3,w:f32,h:f32,b:f32,c:u32,material:u8){
    let mut prev=p+vx(w);
    for i in 1..=14{
        let (s,t)=(i as f32*PI/14.).sin_cos();let q=p+vec3(t*w,s*h,0.);
        m.beam(prev,q,b,b,c,material);prev=q;
    }
}
fn blinds(m:&mut Mesh,p:Vec3,w:f32,h:f32,c:u32,r:&mut Rng){
    let n=12;
    for j in 0..n{
        let y=h*((j as f32+0.5)/n as f32-0.5);
        let q=p+vy(y)+vz(0.049);
        m.obb(q,vec3(w,h/n as f32*0.79,0.066),Quat::from_rotation_x(-0.326),tint(c,r.range(0.77,1.15)),METAL);
    }
}
fn electric(m:&mut Mesh,p:Vec3,c:u32,r:&mut Rng){
    m.block(p,vec3(1.26,2.242,0.783),0x342947,METAL);
    m.block(p+vec3(0.,0.31,0.403),vec3(1.079,1.316,0.044),0x13172c,GLASS);
    for j in 0..3{
        let q=p+vec3(0.,0.691-j as f32*0.417,0.447);
        m.block(q-vy(0.149),vec3(0.998,0.017,0.062),c,EMIT);
        for k in 0..4{
            let d=q+vx(-0.381+k as f32*0.253);
            m.rod(d-vy(0.14),d+vy(0.139),0.079,r.pick(&[0x4facd1,0xcc6956,0xa93c72,0xb29735]),METAL,6);
            m.block(d+vz(0.082),vec3(0.097,0.076,0.013),r.pick(&[c,0x93eff5,0xf5c992]),SOFT);
        }
    }
    for i in 0..7{
        let q=p+vec3(-0.461+i as f32*0.12,-0.473,0.42);
        m.block(q,vec3(0.084,0.087,0.084),if i==3{0xf64e47}else{c},EMIT);
    }
    m.block(p+vec3(0.,-0.826,0.431),vec3(0.81,0.239,0.087),SOOT,METAL);
    m.block(p+vec3(0.,1.016,0.442),vec3(1.25,0.044,0.125),c,NEON);
}
fn antique(m:&mut Mesh,p:Vec3,c:u32,r:&mut Rng){
    m.rod(p-vy(0.718),p+vy(0.831),0.47,c,METAL,16);
    for (y,w) in [(-0.726,0.549),(-0.54,0.492),(0.541,0.489),(0.839,0.547)]{
        m.rod(p+vy(y-0.064),p+vy(y+0.053),w,SOOT,METAL,14);
    }
    m.tube(p+vy(0.89),p+vy(1.259),0.413,0.133,c,METAL,14);
    let q=p+vy(1.251);
    m.arc(q,q+vy(0.45),q+vy(0.45)-vz(0.921),0.114,BRASS,METAL,9);
    for i in 0..3{
        let d=p+vec3(-0.215+i as f32*0.215,0.246,0.438);
        m.rod(d-vz(0.102),d+vz(0.044),0.101,WOODEN,METAL,12);
        m.rod(d+vz(0.045),d+vz(0.062),0.083,MILK,EMIT,12);
        m.beam(d+vz(0.07),d+vec3(r.range(-0.044,0.044),0.062,0.071),0.013,0.014,SOOT,METAL);
    }
    let d=p+vec3(0.,-0.231,0.566);
    m.rod(d-vz(0.167),d,0.041,SOOT,METAL,8);
    m.ring(d,Vec3::Z,0.187,0.031,0xb23526,METAL,17);
    for i in 0..4{let q=Quat::from_rotation_z(i as f32*HALF_PI);m.beam(d,d+q*vy(0.182),0.029,0.031,0xb23526,METAL);}
}
fn broken(m:&mut Mesh,p:Vec3,sign:f32,r:&mut Rng,c:u32){
    let glass=0x313c40;
    let beams=[0x865442,0x8e7759,0x695544,0x483f33];
    let start=m.index();
    m.block(Vec3::ZERO,vec3(2.923,1.99,0.131),glass,RAW);
    for k in [-1.,0.,1.]{
        m.block(vec3(k*1.411,0.,0.102),vec3(0.109,2.,0.135),c,METAL);
    }
    for k in 0..11{
        let x=k as f32*0.248-1.36;
        let a=vec3(x,0.996,0.098);
        m.tri(a,a+vx(0.266),a+vec3(0.142,-r.range(0.12,0.98),0.051),r.pick(&[0x586d6f,0x384951,0x304153]),GLASS);
    }
    for i in 0..4{
        let d=vec3(r.range(-0.17,0.21),-0.731+i as f32*0.432,0.264+0.052*i as f32);
        let angle=r.range(-0.46,0.49);let q=Quat::from_rotation_z(angle);
        let w=r.range(2.713,3.67);
        m.obb(d,vec3(w,r.range(0.13,0.37),0.087),q,r.pick(&beams),WOOD);
        for x in [-0.413,0.413]{m.block(d+q*vx(x*w)+vz(0.048),Vec3::splat(0.035),SOOT,METAL);}
    }
    for _k in 0..4{
        let h=r.range(0.241,1.196);
        let root=vec3(r.range(-1.33,1.31),1.093,0.461);
        let end=root+vec3(-0.33*sign,-h,0.182);
        m.rod(root,end,0.018,0x3b5538,BARK,4);
        for j in 0..6{
            let q=root.lerp(end,j as f32*0.19);let t=if j%2==0{1.}else{-1.};
            m.tri(q,q+vec3(t*0.207,-0.131,0.084),q+vec3(t*0.098,-0.228,0.041),r.pick(&[0x5e773c,0x87793a,0x455f47]),LEAF);}
    }
    m.transform(start,p,Quat::IDENTITY,Vec3::ONE);
}
fn crack(m:&mut Mesh,p:Vec3,n:usize,spacing:f32,r:&mut Rng){
    let mut prev=p;
    for i in 0..n{
        let q=prev+vec3(r.range(-spacing,spacing),-spacing*r.range(0.56,1.12),0.);
        let w=(1.-i as f32/n as f32)*0.042+0.008;
        m.beam(q,prev,w,0.023,SOOT,ROCK);
        if i%3==1{
            let d=q+vec3(r.range(-0.311,0.311),-0.225,0.013);
            m.beam(q,d,0.018,0.016,SOOT,ROCK);
        }prev=q;
    }
}
fn awning(m:&mut Mesh,p:Vec3,w:f32,k:u32,c:u32,b:u32){
    let stride=w/k as f32;
    for i in 0..k{
        let q=p+vx((i as f32+0.5)*stride-w*0.5);
        let color=if i%2==0{c}else{b};
        m.obb(q+vec3(0.,-0.163,0.542),vec3(stride+0.004,0.057,1.163),Quat::from_rotation_x(0.288),color,FABRIC);
        m.block(q+vec3(0.,-0.396,1.097),vec3(stride+0.002,0.164,0.048),color,FABRIC);
        m.tri(q+vec3(-stride*0.5,-0.47,1.096),q+vec3(stride*0.5,-0.47,1.096),q+vec3(0.,-0.546,1.123),color,FABRIC);
    }
    for s in [-1.,1.]{m.beam(p+vec3(s*(w*0.5-0.128),-0.954,0.061),p+vec3(s*(w*0.5-0.128),-0.319,1.096),0.043,0.051,SOOT,METAL);}
}
fn poster(m:&mut Mesh,p:Vec3,k:f32,col:u32,bg:u32,r:&mut Rng){
    let start=m.index();
    m.block(Vec3::ZERO,vec3(0.756,1.078,0.033),bg,PAPER);
    m.face(vz(0.018),vx(0.334),vy(0.495),tint(bg,0.61),PAPER);
    let a=vec3(0.013,0.174,0.022);
    m.ring(a,Vec3::Z,0.216,0.019,col,PAPER,16);
    for i in -2..=2{
        let q=a+vx(i as f32*0.076);
        m.block(q,vec3(0.047,r.range(0.05,0.31),0.032),col,PAPER);
    }
    for i in 0..5{
        let q=vec3(-0.018,-0.161-i as f32*0.061,0.024);
        m.block(q,vec3(r.range(0.241,0.523),if i==0{0.039}else{0.015},0.014),col,PAPER);
    }
    m.transform(start,p,Quat::from_rotation_z(r.range(-0.08,0.08)),Vec3::splat(k));
}
pub fn shop(o:&mut Chunk,g:&Genome,p:Vec3,angle:f32,d:f32,seed:u64){
    let mut r=Rng::new(seed^47);let f=g.family;
    let m=&mut o.mesh;let first=m.index();
    let brass=f==5;let neon=matches!(f,3|27);let fallen=f==4;
    let c=if brass{BRASS}else if neon{r.pick(&[g.accent,0x27d3e6,0xf92e68,0xfb7844,0x8167ff])}else{shade(g.leaf,seed,0.16)};
    let trim=if brass{WOODEN}else if neon{0x232038}else{tint(g.earth,0.547)};
    let light=if brass{0xf2aa42}else if neon{c}else{0xefcc92};
    let col=r.pick(&[0x623546,0x284d54,0x884131,0x473839,0x78513b]);
    // Stone base and cornice tie the windows together.
    m.block(vy(0.239),vec3(d,0.457,0.169),trim,BRICK);
    m.block(vy(0.449),vec3(d,0.101,0.265),tint(trim,1.28),METAL);
    m.block(vy(3.579),vec3(d,0.207,0.491),trim,METAL);
    let shutters=r.chance(0.231);
    for s in [-1.,1.]{
        let x=s*d*0.236;let q=vec3(x,1.656,0.103);
        let width=d*0.318;
        if fallen{broken(m,q,s,&mut r,trim);}
        else{
            m.block(q,vec3(width,2.278,0.123),trim,WOOD);
            m.block(q+vz(0.068),vec3(width-0.139,2.094,0.061),if neon{0x152445}else{0x534231},RAW);
            if shutters&&s>0.{blinds(m,q,width-0.144,2.03,tint(FACTORY,0.88),&mut r);}
            else{
                for j in 0..4{
                    let q=q+vx(width*((j as f32+0.5)/4.-0.5))+vz(0.113);
                    for k in 0..3{
                        let t=q+vy((k as f32-1.)*0.679);
                        let a=if brass{r.range(0.127,0.55)}else{r.range(0.026,0.199)};
                        m.face(t,vx(width*0.113),vy(0.307),tint(light,a),if brass||neon{EMIT}else{GLASS});
                    }
                }
                for j in 0..9{
                    let h=r.range(0.12,0.41);let y=if j%4==0{-0.33}else{-1.005};let a=vec3(x+r.range(-width*0.409,width*0.409),y+1.656,0.24);
                    if brass{
                        m.tube(a,a+vy(h),0.092,0.044,r.pick(&[0x395855,0x732a33,0x75422a]),GLASS,6);
                        m.rod(a+vy(h),a+vy(h+0.073),0.04,HONEY,METAL,6);
                    }else if neon{
                        m.block(a+vy(h*0.5),vec3(0.142,h,0.047),r.pick(&[c,0x424263,0x262636]),SOFT);
                    }
                }
            }
            for j in -2..=2{
                m.block(q+vec3(width*j as f32*0.248,0.,0.134),vec3(if j%2==0{0.074}else{0.036},2.291,0.083),trim,if brass{WOOD}else{METAL});
            }
            for y in [-1.113,-0.348,0.347,1.113]{m.block(q+vy(y)+vz(0.138),vec3(width,0.052,0.091),if brass{BRASS}else{trim},METAL);}
            if brass{arch(m,q+vec3(0.,0.437,0.195),width*0.487,0.657,0.046,BRASS,METAL);}
        }
        for (y,h,w) in [(0.439,0.86,0.46),(1.886,2.273,0.316),(3.22,0.491,0.48),(3.5,0.156,0.549)]{
            let p=vec3(s*(d*0.5-0.334),y,0.19);
            m.block(p,vec3(w,h,w),if brass{tint(col,1.05)}else{trim},if brass{BRICK}else{METAL});
            if neon{m.block(p+vz(w*0.51),vec3(w*0.113,h*0.86,0.042),c,EMIT);}
        }
        if brass||matches!(f,24|57){awning(m,vec3(x,3.017,0.271),width+0.516,11,col,0xfacfa1);}
        if neon{
            m.block(vec3(x,3.037,0.194),vec3(width+0.109,0.42,0.21),SOOT,METAL);
            for j in 0..8{
                let q=vec3(x+width*(j as f32-3.5)*0.104,3.03,0.315);
                let w=r.range(0.11,0.236);m.block(q,vec3(w,r.range(0.056,0.176),0.054),c,NEON);
                if j%2==0{m.block(q+vy(-0.106),vec3(w,0.034,0.057),tint(c,0.83),EMIT);}
            }
        }else if fallen{
            crack(m,vec3(s*r.range(2.89,4.24),3.34,0.197),9,0.247,&mut r);
            for j in 0..6{
                let q=vec3(s*r.range(1.72,3.826),0.116,0.6+r.f()*0.39);
                let h=r.range(0.11,0.36);
                m.obb(q,vec3(0.37,h,0.445),r.rotation(),shade(0x846853,r.u64(),0.46),ROCK);
                if j%2==1{m.beam(q,q+vec3(0.49,0.469,0.24),0.036,0.041,0x56392a,METAL);}
            }
        }
    }
    if brass{antique(m,vec3(0.,0.82,0.664),tint(BRASS,0.95),&mut r);}
    else if neon{electric(m,vec3(0.,1.128,0.491),c,&mut r);}
    else{
        poster(m,vec3(0.,1.81,0.134),1.2,0xead49d,col,&mut r);
        if fallen{poster(m,vec3(0.28,1.15,0.195),0.92,0xdda369,0x4b4144,&mut r);}
    }
    let orient=rot(angle);
    m.transform(first,p,orient,Vec3::ONE);
    o.detail(p,47.,first);
    if neon||brass{
        o.light(p+orient*vec3(0.,2.21,1.52),light,if brass{4.3}else{6.4},5.29);
        o.wall(p+orient*vec3(0.,1.1,0.525),vec3(1.127,2.219,0.941));
    }
}
const FACTORY:u32=0x423454;
const HONEY:u32=0xd2934e;

fn crossing(m:&mut Mesh,g:&Genome,r:&mut Rng){
    let neon=matches!(g.family,3|27);
    let pale=if g.family==4{0x867461}else if neon{0x9387a7}else{0xb3ab96};
    for i in 0..4{
        let q=rot(i as f32*HALF_PI);
        for k in -5..=5{
            if g.family==4&&r.chance(0.49){continue}
            let p=vec3(16.,0.024,16.)+q*vec3(0.743*k as f32,0.,5.18);
            m.face(p,q*vx(0.182),q*vz(if g.family==4{r.range(0.19,0.66)}else{0.777}),tint(pale,r.range(0.68,1.15)),ROAD);
        }
        if neon{
            let p=vec3(16.,0.012,16.)+q*vz(6.526);
            m.face(p+vy(0.009),q*vx(3.96),q*vz(0.061),0xd9b560,ROAD);
        }
    }
}
fn curb(m:&mut Mesh,neon:bool,brass:bool){
    for i in 0..4{
        let r=rot(i as f32*HALF_PI);
        let start=vec3(16.,0.,16.)+r*vec3(4.39,0.,4.39);
        for axis in [r*Vec3::Z,r*Vec3::X]{
            for j in 0..11{
                let p=start+vy(0.087)+axis*((j as f32+0.5)*1.04);
                let color=if neon&&j%3==1{0xdb9c65}else if brass{0x7f5d47}else{0x625d61};
                m.axes(p,axis*0.505,vy(0.107),axis.cross(Vec3::Y)*0.11,color,TILE);
            }
        }
    }
}
fn signal(o:&mut Chunk,p:Vec3,angle:f32,r:&mut Rng){
    let steel=0x444052;
    let m=&mut o.mesh;let start=m.index();
    m.rod(Vec3::ZERO,vy(3.614),0.074,steel,METAL,7);
    m.rod(Vec3::ZERO,vy(0.487),0.194,steel,METAL,7);
    m.block(vec3(0.,3.109,0.073),vec3(0.5,1.364,0.416),SOOT,METAL);
    for (i,c) in [0xff2122,0xffa32f,0x17ebac].into_iter().enumerate(){
        let q=vec3(0.,3.521-i as f32*0.398,0.264);
        let on=i==if p.x<16.{0}else{2};
        m.rod(q,q+vz(0.069),0.155,if on{c}else{tint(c,0.22)},if on{NEON}else{RAW},10);
        m.obb(q+vec3(0.,0.184,0.136),vec3(0.388,0.063,0.301),Quat::from_rotation_x(0.17),steel,METAL);
    }
    let c=r.pick(&[0x344b61,0x404775,0x22695b]);let a=vec3(-0.633,2.345,0.);
    m.block(a,vec3(1.37,0.329,0.127),c,METAL);
    for i in 0..7{m.block(a+vec3(-0.472+i as f32*0.151,0.,0.074),vec3(0.089,r.range(0.052,0.167),0.027),MILK,SOFT);}
    m.transform(start,p,rot(angle),Vec3::ONE);
    o.wall(p+vy(1.7),vec3(0.314,3.486,0.314));
}
pub fn street(ctx:&Context<'_>,o:&mut Chunk){
    let g=ctx.g;let neon=matches!(g.family,3|27);
    let mut r=ctx.rng(Label::Props);
    let m=&mut o.mesh;
    if matches!(g.family,3|4|25|27|28|56|57){crossing(m,g,&mut r);}
    curb(m,neon,g.family==5);
    let start=m.index();
    if neon||g.family==4{
        for sign in [-1.,1.]{
            let p=vec3(16.+sign*3.4,0.012,17.56);
            m.face(p,vx(0.451),vz(0.764),0x171b27,RAW);
            for k in -3..=3{
                let v=p+vy(0.005)+vx(k as f32*0.113);
                m.face(v,vx(0.021),vz(0.74),0x6c6470,METAL);
            }
            for _ in 0..17{
                let a=vec3(16.+sign*r.range(3.51,4.1),0.028,r.range(0.,32.));
                let q=rot(r.f()*TAU);
                m.face(a,q*vx(0.097),q*vz(0.061),r.pick(&[0x94634a,0xaa8482,0xb8a478,0xaaaaad]),PAPER);
            }
        }
    }
    if g.family==4{
        for _ in 0..7{
            let q=vec3(r.range(11.8,20.2),0.034,r.range(0.5,31.5));
            let start=m.index();
            crack(m,Vec3::ZERO,13,0.332,&mut r);
            m.transform(start,q,rot(r.f()*TAU)*Quat::from_rotation_x(-HALF_PI),Vec3::ONE);
        }
    }
    if g.family==5{
        for s in [-1.,1.]{
            for j in [-1.,1.]{
                let a=vec3(16.+s*1.537+j*0.127,0.033,16.);
                m.face(a,vx(0.032),vz(16.),0xbe8a5d,METAL);
            }
        }
        for j in 0..32{
            m.face(vec3(16.,0.019,j as f32+0.5),vx(1.931),vz(0.086),0x483535,WOOD);
        }
    }
    if neon{
        for s in [-1.,1.]{signal(o,vec3(16.+s*4.609,0.177,16.-s*4.805),if s<0.{0.}else{PI},&mut r);}
    }
    o.detail(vec3(16.,0.,16.),44.,start);
}
