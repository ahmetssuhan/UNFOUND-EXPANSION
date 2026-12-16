use super::*;
fn lighthouse(o:&mut Chunk,p:Vec3,c:u32,h:f32){
    for j in 0..6{
        let a=p+vy(j as f32*h/6.);
        o.mesh.tube(a,a+vy(h/6.),2.7-0.2*j as f32,2.5-0.2*j as f32,if j%2==0{0xe3d6ba}else{0xb14e3b},PLASTER,12);
    }
    let end=p+vy(h);
    o.mesh.rod(end,end+vy(0.48),2.15,0x2e3443,METAL,12);
    o.mesh.rod(end+vy(0.48),end+vy(2.2),1.35,c,NEON,12);
    o.mesh.tube(end+vy(2.2),end+vy(3.8),2.01,0.07,0x43465b,METAL,12);
    for i in 0..8{let a=end+polar(i as f32*TAU/8.,1.42);o.mesh.rod(a,a+vy(2.24),0.086,0x392e30,METAL,5);}
    o.wall(p+vy(h*0.5),vec3(4.21,h,4.21));
}
fn gear(m:&mut Mesh,p:Vec3,k:f32,axis:Vec3,c:u32){
    let first=m.index();m.ring(Vec3::ZERO,Vec3::Z,k,0.16*k,c,METAL,40);
    m.rod(-vz(k*0.11),vz(k*0.11),k*0.29,c,METAL,14);
    for j in 0..24{
        let q=Quat::from_rotation_z(j as f32*TAU/24.);
        m.obb(q*vy(k*1.19),vec3(0.157,0.246,0.214)*k,q,c,METAL);
        if j%4==0{m.beam(Vec3::ZERO,q*vy(k),k*0.11,k*0.12,c,METAL);}
    }
    m.transform(first,p,Quat::from_rotation_arc(Vec3::Z,axis),Vec3::ONE);
}
fn observatory(o:&mut Chunk,p:Vec3,c:u32,h:f32){
    let base=p+vy(h);
    o.mesh.tube(p-vy(1.),base,3.581,3.08,0x48516b,BRICK,14);
    o.mesh.ball(base,vec3(3.12,3.12,3.12),0x6a667e,METAL,16);
    let dir=vec3(0.62,0.72,0.28).normalize();
    o.mesh.rod(base,base+dir*7.,0.628,0xa07242,METAL,13);
    for i in 0..5{
        let q=base+dir*(6.92-0.77*i as f32);o.mesh.rod(q,q+dir*0.133,0.746,c,METAL,12);
    }
    o.mesh.rod(base+dir*7.,base+dir*7.08,0.524,c,EMIT,13);
    for j in 1..=4{o.mesh.ring(p+vy(h*j as f32/4.),Vec3::Y,3.34,0.088,c,EMIT,20);}
    o.wall(p+vy(h*0.5),vec3(5.39,h,5.39));
}
fn monument(ctx:&Context<'_>,o:&mut Chunk,p:Vec3,r:&mut Rng){
    let g=ctx.g;let c=g.accent;let f=g.family;
    match f{
        13|59=>lighthouse(o,p,c,r.range(12.,29.)),
        29=>{for j in 0..4{let a=p+vy(j as f32*3.22);let k=5.43-j as f32*0.76;
            o.mesh.block(a+vy(1.3),vec3(k,2.6,k),0xb44736,WOOD);
            o.mesh.block(a+vy(1.52),vec3(k+0.08,0.66,k+0.08),c,EMIT);
            o.mesh.tube(a+vy(2.7),a+vy(4.72),k*1.14,0.21,0x374d54,RAW,4);
        }o.wall(p+vy(6.),vec3(5.4,12.,5.4));}
        32=>{for i in 0..6{
            let q=p+polar(i as f32*TAU/6.,3.41);
            let h=r.range(5.,12.);o.mesh.block(q+vy(h*0.5),vec3(2.,h,2.),r.pick(&[0xf1564b,0x4a89cf,0xfdbc44]),WOOD);
            o.mesh.tube(q+vy(h),q+vy(h+2.7),1.7,0.021,c,WOOD,9);
        }}
        34=>{gear(&mut o.mesh,p+vy(2.),6.,Vec3::Z,0xa5632c);gear(&mut o.mesh,p+vec3(7.,2.,-0.62),2.52,Vec3::Z,0xc78731);}
        40=>{o.mesh.tube(p+vy(20.),p+vy(35.),0.64,8.,g.leaf,ROCK,9);o.mesh.rod(p+vy(19.),p+vy(20.),5.,g.earth,LEAF,11);}
        41=>{
            let mut prev=(p,p);for i in 0..=88{
                let t=TAU*i as f32/88.;let center=p+vec3(9.*t.cos(),11.+9.*t.sin(),0.);
                let q=vec3(t.cos()*(0.5*t).sin(),t.sin()*(0.5*t).sin(),(0.5*t).cos())*2.;
                let pair=(center-q,center+q);
                if i>0{o.mesh.quad([prev.0,prev.1,pair.1,pair.0],g.leaf,ROAD);o.mesh.rod(prev.0,pair.0,0.106,c,NEON,5);o.mesh.rod(prev.1,pair.1,0.106,c,NEON,5);}
                prev=pair;
            }
        }
        44=>{
            let k=6.;o.mesh.tube(p,p+vy(k),3.32,0.08,0xecaa71,GLASS,16);
            o.mesh.tube(p+vy(k),p+vy(2.*k),0.08,3.32,0xf7cb91,GLASS,16);
            for j in [0.,k*2.]{o.mesh.rod(p+vy(j),p+vy(j+0.28),3.67,c,METAL,12);}
            for i in 0..5{let a=p+polar(i as f32*TAU/5.,3.48);o.mesh.rod(a,a+vy(k*2.),0.149,0xad653a,METAL,7);}
        }
        51=>{let start=o.mesh.index();
            for j in 0..5{
                let y=j as f32;
                o.mesh.ellipsoid(vy(y),vec3(2.+y*0.52,0.73,10.+y),Quat::IDENTITY,0x664638,WOOD,14);
            }
            for z in [-6.,0.,6.]{
                o.mesh.rod(vz(z),vz(z)+vy(19.),0.19,0x513931,WOOD,8);
                o.mesh.beam(vec3(-3.,15.,z),vec3(3.,15.,z),0.14,0.14,0x533a2e,WOOD);
                o.mesh.tri(vec3(-3.,15.,z),vec3(2.64,14.8,z),vec3(-0.8,7.,z+0.94),0xcdbea9,CURTAIN);
            }
            o.mesh.transform(start,p,Quat::from_rotation_z(-0.24),Vec3::ONE);
        }
        53=>{for j in 0..11{
            let a=p+polar(j as f32*2.4,r.range(0.4,4.6));o.mesh.block(a+vy(0.69),vec3(1.5,1.39,1.6),0x7c4a33,WOOD);
            o.mesh.tube(a+vy(1.39),a+vy(2.28),1.56,0.04,0xe7f1fe,RAW,5);
            o.mesh.block(a+vec3(0.21,0.76,0.81),vec3(0.48,0.44,0.03),c,EMIT);
        }for i in 0..8{o.mesh.ring(p,polar(i as f32*PI/8.,1.),6.23,0.023,0x84bada,GLASS,30);}}
        58=>observatory(o,p,c,r.range(8.,21.)),
        _=>{}
    }
}
pub fn generate(ctx:&Context<'_>,o:&mut Chunk){
    let g=ctx.g;let mut r=ctx.rng(Label::Layout);let f=g.family;
    let pos=base(ctx,5.,8.);
    if ctx.has_portal()||r.chance(0.34){monument(ctx,o,pos,&mut r);}
    if f==47{
        o.mesh.face(vec3(16.,0.012,16.),vz(16.),vx(5.),0x2c2948,ROAD);
        for s in [-1.,1.]{
            o.mesh.face(vec3(16.+s*4.6,0.035,16.),vz(16.),vx(0.057),g.accent,NEON);
            for j in 0..4{
                let a=vec3(16.+s*6.1,0.,4.+j as f32*8.);
                o.mesh.block(a+vy(2.3),vec3(0.151,4.6,0.151),0x52285a,METAL);
                o.mesh.block(a+vy(4.6),vec3(2.4,0.159,0.43),0xf642ab,NEON);
            }
        }
    }
    if f==17{if r.chance(0.32){o.mesh.block(pos+vy(1.56),vec3(1.76,3.12,0.16),g.leaf,WOOD);
        o.mesh.ball(pos+vec3(-0.636,1.55,0.18),Vec3::splat(0.114),g.accent,METAL,8);}
        o.mesh.face(vec3(16.,0.04,16.),vx(16.),vz(16.),g.earth,WATER);}
    if f==13{for _ in 0..8{
        let p=vec3(r.range(0.,32.),r.range(-3.,0.7),r.range(0.,32.));
        if ctx.clear(p,4.){o.mesh.ball(p,vec3(7.,2.72,6.),0xfce7e2,CLOUD,10);}
    }}
    let count=match f{18|22|55|36=>31,35|38|49|62=>45,17=>0,47=>9,_=>16};
    for _ in 0..count{
        let p=base(ctx,r.f()*32.,r.f()*32.);
        if !ctx.clear(p,2.69)||f==47&&(p.x-16.).abs()<6.51{continue}
        let k=r.range(0.6,2.74);let h=r.range(0.57,6.8)*g.scale;
        match f{
            11|19=>{let dir=r.sphere()*k;let a=p+vy(h)+dir;
                o.mesh.tube(p-vy(0.71),a,k*0.534,0.261*k,g.leaf,CRYSTAL,6);o.mesh.tube(a,a+vy(k),0.261*k,0.0,g.accent,CRYSTAL,6);
                o.wall(p+vy(h*0.46),vec3(0.68*k,h,0.68*k));}
            18|22|36|55=>{
                let h=if matches!(f,36|22){h*4.}else{h};let rad=if f==36{k*1.86}else{k};
                o.mesh.tube(p-vy(2.),p+vy(h),rad,rad*0.8,shade(g.leaf,r.u64(),0.27),ROCK,if f==18{6}else{9});
                if f==55{o.mesh.ball(p+vy(h),vec3(1.6,0.33,1.6)*k,g.earth,ROCK,7);}
                if f==18{o.mesh.ring(p+vy(h+0.013),Vec3::Y,k*0.663,0.082,g.accent,NEON,6);}
                o.wall(p+vy(h*0.5),vec3(rad*1.45,h,rad*1.45));
            }
            35|38|49|62=>{
                let h=if f==38{h*5.}else{h};
                let w=if f==38{0.25}else{k*0.494};
                o.mesh.block(p+vy(0.5*h),vec3(w,h,w),g.leaf,if f==49{METAL}else{RAW});
                o.mesh.block(p+vy(h),vec3(w+0.016,0.074,w+0.016),g.accent,NEON);
                if f==38{for j in 0..12{let q=p+vy(r.f()*h);o.mesh.face(q+vz(0.133),vx(0.14),vy(0.096),tint(g.accent,0.47+0.04*j as f32),SCREEN);}}
                o.wall(p+vy(h*0.5),vec3(w,h,w));
            }
            43=>{
                let a=p+vy(h+1.3);o.mesh.obb(a,vec3(k,0.35,k*1.61),r.rotation(),g.leaf,WOOD);
                o.mesh.ring(a,Vec3::Z,k,0.058,g.accent,EMIT,20);
            }
            _=>{o.mesh.ellipsoid(p,vec3(k,k*0.54,k*0.87),r.rotation(),shade(g.earth,r.u64(),0.21),ROCK,if ctx.lod==0{9}else{5});}
        }
    }
}
