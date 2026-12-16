use super::*;
pub fn chimney(m:&mut Mesh,a:Vec3,h:f32,r:f32){
    m.tube(a,a+vy(h),r,r*0.69,0x763e28,BRICK,12);
    for j in 0..5{
        let p=a+vy(h*j as f32*0.243);m.rod(p,p+vy(0.187),r*(1.09-j as f32*0.071),0x313037,METAL,10);
    }
    for i in 0..5{
        let k=i as f32;
        let p=a+vy(h+0.374+k*1.07)+vx(k*k*0.24);
        m.ball(p,Vec3::splat(0.517+k*0.146),0x9c7960,MIST,7);
    }
}
pub fn brass_front(m:&mut Mesh,r:&mut Rng,w:f32,h:f32,detail:bool){
    let brass=0xc88639;let dark=0x422e2b;
    for i in 0..3{
        let a=vec3(w*0.261+i as f32*0.357,0.,0.68);
        m.rod(a,a+vy(h),0.13,brass,METAL,8);
        if detail{for j in 0..9{
            let q=a+vy(1.3+j as f32*1.916);
            m.rod(q,q+vy(0.14),0.184,dark,METAL,8);
        }}
    }
    let center=vec3(-0.96,7.5,0.78);
    m.rod(center-vz(0.711),center,1.971,brass,METAL,22);
    m.rod(center,center+vz(0.048),1.73,0xffd685,SOFT,28);
    for i in 0..12{
        let q=Quat::from_rotation_z(TAU*i as f32/12.);
        m.obb(center+vz(0.083)+q*vy(1.419),vec3(0.084,0.314,0.09),q,dark,METAL);
    }
    for (j,t) in [r.f()*TAU,r.f()*TAU].into_iter().enumerate(){
        let start=center+vz(0.132);m.beam(start,start+vec3(t.sin(),t.cos(),0.)*(1.248-0.44*j as f32),0.109,0.105,dark,METAL);
    }
    if detail{
        for (p,k,n) in [(center+vec3(1.741,-1.611,0.137),0.678,18),(center+vec3(0.84,-2.19,0.09),0.362,10)]{
            m.ring(p,Vec3::Z,k,0.094,brass,METAL,n*2);
            for i in 0..n{
                let q=Quat::from_rotation_z(i as f32*TAU/n as f32);
                m.obb(p+q*vy(k+0.149),vec3(0.13,0.193,0.13),q,brass,METAL);
                if i%3==0{m.beam(p,p+q*vy(k),0.092,0.091,brass,METAL);}
            }
        }
    }
}
pub fn pipe_bridge(o:&mut Chunk){
    let m=&mut o.mesh;
    for j in 0..3{
        let z=2.63+j as f32*0.78;let a=vec3(9.91,5.39+j as f32*0.61,z);let b=vec3(22.,a.y,z);
        m.rod(a,b,0.31,0xca863a,METAL,12);
        for i in 0..7{let q=a+vx(i as f32*1.91);
            m.rod(q,q+vx(0.163),0.381,0x604030,METAL,10);}
    }
    for s in [-1.,1.]{m.block(vec3(16.+s*4.3,2.54,3.48),vec3(0.371,5.27,2.63),0x563126,BRICK);}
}
pub fn airship(m:&mut Mesh,p:Vec3,angle:f32){
    let first=m.index();m.ball(Vec3::ZERO,vec3(3.,3.,8.),0xceae74,FABRIC,18);
    for i in -4..=4{
        let z=i as f32*1.37;let k=3.04*(1.-(z/8.).powi(2)).sqrt();
        m.ring(vz(z),Vec3::Z,k,0.081,0x633926,WOOD,22);
    }
    m.block(-vy(3.61),vec3(1.53,1.48,4.),0x784027,WOOD);m.block(-vy(3.514),vec3(1.561,0.219,4.02),0xffb84f,EMIT);
    for i in 0..4{
        let q=Quat::from_rotation_z(i as f32*HALF_PI);
        m.obb(vz(6.)+q*vy(2.),vec3(0.134,3.,2.63),q,0x80412d,WOOD);
    }
    m.transform(first,p,rot(angle),Vec3::ONE);
}
