#![forbid(unsafe_code)]
use gen_core::*;
use mat::*;
pub const GEN_VERSION:u32=1;
/// M-91. Solve E - e sin E = M for elliptic systems by Newton's method.
pub fn eccentric(mean:f64,e:f64)->f64{
    let mut a=mean;
    for _ in 0..8{a-=(a-e*a.sin()-mean)/(1.-e*a.cos());}
    a
}
#[derive(Clone,Copy,Debug)]
pub struct Orbit{pub a:f64,pub e:f64,pub phase:f64,pub inclination:f64}
impl Orbit{
    pub fn evaluate(self,days:f64,mass:f64)->glam::DVec3{
        let angle=eccentric(self.phase+days*0.01720209895*(mass/self.a.powi(3)).sqrt(),self.e);
        let y=self.a*(1.-self.e*self.e).sqrt()*angle.sin();
        glam::DVec3::new(self.a*(angle.cos()-self.e),y*self.inclination.sin(),y*self.inclination.cos())
    }
}
pub struct System{pub mass:f64,pub planets:Vec<Orbit>}
pub fn system(seed:u64)->System{
    let mut r=Rng::new(seed);let n=3+r.index(10);let mut a=0.09;
    let mass=0.13+(r.f() as f64).powi(3)*3.2;
    let planets=(0..n).map(|_|{a*=r.range(1.37,1.98)as f64;
        Orbit{a,e:r.range(0.,0.32)as f64,phase:(r.f()*TAU)as f64,inclination:r.range(-0.243,0.249)as f64}
    }).collect();System{mass,planets}
}
fn station(m:&mut Mesh,p:Vec3,axis:Vec3,c:u32,lod:u8){
    let first=m.index();
    let hull=0xadadba;let trim=0x43516c;
    let n=if lod==0{36}else{18};
    m.rod(vy(-7.),vy(7.),1.453,hull,METAL,10);
    for i in 0..6{
        let y=-6.+i as f32*2.21;
        m.rod(vy(y),vy(y+0.32),1.671,trim,METAL,12);
        m.rod(vy(y+0.16),vy(y+0.196),1.686,c,EMIT,12);
    }
    for i in 0..n{
        let a=polar(i as f32*TAU/n as f32,6.);
        let b=polar((i+1)as f32*TAU/n as f32,6.);
        m.beam(a,b,1.261,1.191,hull,METAL);
        m.rod(a,b,0.651,trim,METAL,6);
        m.rod(a+vy(0.636),b+vy(0.636),0.091,c,EMIT,5);
        if i%(n/6)==0{
            m.beam(a,Vec3::ZERO,0.586,0.648,hull,METAL);
            m.rod(a-vy(0.917),a+vy(0.923),1.006,trim,METAL,9);
        }
    }
    for sign in [-1.,1.]{
        let x=sign*6.3;let a=vec3(x,-4.6,0.);
        m.rod(vy(-4.6),a*vec3(2.,1.,1.),0.135,hull,METAL,7);
        for k in 0..6{
            m.block(a+vx(sign*(k as f32*1.45-3.18)),vec3(1.39,0.123,5.),0x304389,GLASS);
        }
        for j in -3..=3{
            m.block(a+vec3(sign*0.347,0.074,0.738*j as f32),vec3(8.67,0.026,0.045),hull,METAL);
        }
    }
    m.transform(first,p,Quat::from_rotation_arc(Vec3::Y,axis.normalize()),Vec3::ONE);
}
fn rock(m:&mut Mesh,p:Vec3,k:f32,c:u32,r:&mut Rng,n:u32){
    let first=m.index();
    let radii=vec3(k,k*r.range(0.57,1.15),k*r.range(0.54,1.49));
    m.ellipsoid(p,radii,r.rotation(),c,ROCK,n);
    let seed=r.u64();for v in &mut m.v[first as usize..]{
        let a=Vec3::from(v.p)-p;let d=(a*3.).round().as_i64vec3();
        let t=signed(hash3(seed,d.x,d.y,d.z));
        v.p=(p+a*(1.+t*0.19)).to_array();
        let col=tint(c,1.+t*0.32);
        v.color=[(col>>16) as u8,(col>>8) as u8,col as u8,ROCK];
    }
}
pub fn generate(ctx:&Context<'_>,o:&mut Chunk){
    let g=ctx.g;let f=g.family;let mut r=ctx.rng(Label::Layout);
    let n=if ctx.lod==0{11}else{6};
    let cluster=hash3(g.id^57,ctx.c[0].div_euclid(3),ctx.c[1].div_euclid(2),ctx.c[2].div_euclid(3));
    let n_rocks=if f==45{9}else if cluster%5==0{12}else{3};
    for _ in 0..if ctx.lod<2{n_rocks}else{(n_rocks+2)/3}{
        let p=vec3(r.f()*32.,r.f()*32.,r.f()*32.);
        let k=r.range(0.24,1.91);
        if !ctx.clear(p,k)&&p.y<5.+k{continue}
        let c=shade(g.leaf,r.u64(),0.31);
        if f==45{o.mesh.obb(p,Vec3::splat(k*1.8),r.rotation(),c,PIXEL);}
        else{rock(&mut o.mesh,p,k,c,&mut r,n);}
        o.wall(p,Vec3::splat(k*1.19));
    }
    if ctx.c==ORIGIN{
        station(&mut o.mesh,vec3(2.,4.,1.),vec3(-0.62,0.78,0.24),g.accent,0);
    }else if r.index(26)==0{
        station(&mut o.mesh,Vec3::splat(16.),r.sphere(),g.accent,ctx.lod);
    }
    if f==45{
        let p=vec3(8.,19.,16.);let size=r.range(4.,12.);
        o.mesh.block(p,Vec3::splat(size),g.leaf,PIXEL);o.wall(p,Vec3::splat(size));
        o.mesh.block(p+vy(size*0.5),vec3(size,0.48,size),g.accent,PIXEL);
        for _ in 0..9{
            let q=p+vec3(r.range(-0.42,0.42),0.5,r.range(-0.42,0.42))*size;
            o.mesh.block(q+vy(1.),vec3(0.41,2.,0.41),0x745039,PIXEL);
            o.mesh.block(q+vy(2.18),Vec3::splat(1.19),g.leaf,PIXEL);
        }
    }
}
/// MX-73 — Seamless Cube-Sphere Planet generator with procedural continental elevation & optional ring.
pub fn cube_sphere_planet(m:&mut Mesh,center:Vec3,radius:f32,seed:u64,ocean_col:u32,land_col:u32,rings:bool){
    let n=6i32;
    let axes=[(Vec3::X,Vec3::Y,Vec3::Z),(-Vec3::X,Vec3::Y,-Vec3::Z),(Vec3::Y,Vec3::Z,Vec3::X),(-Vec3::Y,Vec3::Z,-Vec3::X),(Vec3::Z,Vec3::Y,-Vec3::X),(-Vec3::Z,Vec3::Y,Vec3::X)];
    for (dir_f,up,right) in axes{
        let mut grid=Vec::with_capacity(((n+1)*(n+1)) as usize);
        for j in 0..=n{for i in 0..=n{
            let u=i as f32/n as f32*2.0-1.0;
            let v=j as f32/n as f32*2.0-1.0;
            let unit=(dir_f+right*u+up*v).normalize();
            let elev=signed(hash3(seed,(unit.x*4.) as i64,(unit.y*4.) as i64,(unit.z*4.) as i64));
            let r=radius*(1.0+elev.max(0.0)*0.07);
            grid.push((center+unit*r,elev));
        }}
        for j in 0..n as usize{for i in 0..n as usize{
            let k=j*(n as usize+1)+i;
            let (p0,e0)=grid[k];let (p1,_)=grid[k+1];let (p2,_)=grid[k+n as usize+2];let (p3,_)=grid[k+n as usize+1];
            let col=if e0>0.08{land_col}else{ocean_col};
            let mat_id=if e0>0.08{ROCK}else{GLASS};
            m.quad([p0,p1,p2,p3],col,mat_id);
        }}
    }
    if rings{m.ring(center,vec3(0.24,1.0,0.18).normalize(),radius*1.85,0.14,0xdec9a6,SOFT,28);}
}
pub fn orrery(m:&mut Mesh,g:&Genome,t:f32){
    let sys=system(child(g.id,Label::Sky,0));let a=vec3(28.,4.,11.);
    cube_sphere_planet(m,vec3(-12.,22.,-18.),4.2,g.id^0xC0BE,0x1f4d7a,g.accent,true);
    m.ball(a,Vec3::splat(0.347),0xffcf71,NEON,12);
    for (i,orbit)in sys.planets.into_iter().enumerate(){
        let scale=0.9+i as f32*0.473;
        let p=orbit.evaluate(t as f64*1.24,sys.mass).as_vec3()/orbit.a as f32*scale;
        m.ball(a+p,Vec3::splat(0.093+0.031*(i%4) as f32),if i%2==0{g.accent}else{0xcf8251},CRYSTAL,8);
        let tilt=Quat::from_rotation_x(-(orbit.inclination as f32));
        m.ring(a-vx(orbit.e as f32*scale),tilt*Vec3::Y,scale,0.006,0x8a9fd1,SOFT,52);
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn orbit_error(){for i in 0..300{
        let m=i as f64*0.09;let e=i as f64/340.;let a=eccentric(m,e);assert!((a-e*a.sin()-m).abs()<1e-9);
    }}
}
