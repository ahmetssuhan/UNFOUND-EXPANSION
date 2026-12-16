#![forbid(unsafe_code)]
use gen_core::*;
use mat::*;
use serde::Deserialize;
pub mod creatures;
pub const GEN_VERSION:u32=1;

#[derive(Clone,Debug,Deserialize)]
pub struct VfxDef{
    pub id:u8,
    pub name:String,
    pub cat:String,
    pub cost:u8,
    pub color:u32,
}
#[derive(Clone,Debug,Deserialize)]
struct VfxFile{
    #[allow(dead_code)]
    version:u32,
    effects:Vec<VfxDef>,
}
pub struct VfxCatalog{
    pub effects:Vec<VfxDef>,
}
impl VfxCatalog{
    pub fn global()->&'static Self{
        static CACHE:std::sync::OnceLock<VfxCatalog>=std::sync::OnceLock::new();
        CACHE.get_or_init(||{
            let f:VfxFile=ron::from_str(include_str!("../../../assets/data/vfx.ron")).expect("vfx.ron");
            Self{effects:f.effects}
        })
    }
}

fn manta(m:&mut Mesh,p:Vec3,angle:f32,t:f32,k:f32,color:u32,pixel:bool){
    let begin=m.index();let c=tint(color,0.76);let pale=blend(color,0xffefe5,0.67);
    if pixel{
        m.block(Vec3::ZERO,vec3(0.67,0.41,1.722),c,PIXEL);
        m.block(-vy(0.156),vec3(0.54,0.18,1.511),pale,PIXEL);
    }else{
        m.ball(Vec3::ZERO,vec3(0.486,0.301,1.036),c,FABRIC,13);
        m.ball(-vy(0.109),vec3(0.398,0.246,0.893),pale,RAW,10);
    }
    for s in [-1.,1.]{
        let mut a=vec3(0.242*s,0.0,-0.731);let mut b=vec3(0.21*s,0.0,0.827);
        for j in 1..=9{
            let u=j as f32/9.;
            let point=vec3((0.246+u*2.051)*s,(t-u*1.54).sin()*u*0.748,u*u*0.61);
            let q=point-vz(0.742*(1.-u));let r=point+vz(0.86*(1.-u));
            let col=if j==7||j==4{pale}else{color};
            if pixel{
                m.block(point,vec3(0.24,0.164,1.529*(1.-u)+0.089),col,PIXEL);
            }else{
                let mid=(a+b+q+r)*0.25+vy(0.078);
                for(a,b)in[(a,b),(b,r),(r,q),(q,a)]{m.tri(a,b,mid,col,FABRIC);}
                m.rod(a,q,0.026,pale,EMIT,4);
            }
            a=q;b=r;
        }
        m.ball(vec3(0.287*s,0.038,-0.76),Vec3::splat(0.057),0xffe498,NEON,6);
    }
    let mut prev=vz(0.74);
    for i in 1..=9{let u=i as f32/9.;let a=vec3((t-u*3.).sin()*u*0.41,-u*u*0.546,0.74+u*2.);
        m.tube(prev,a,0.082*(1.1-u),0.07*(1.1-u),color,RAW,5);prev=a;}
    m.transform(begin,p,rot(angle),Vec3::splat(k));
}
fn bird(m:&mut Mesh,p:Vec3,t:f32,k:f32,c:u32){
    for s in [-1.,1.]{
        let a=p+vec3(k*s*0.517,k*0.3*t.sin(),k*0.124);
        let b=p+vec3(s*k,k*0.613*(t-0.83).sin(),k*0.21);
        m.tri(p-vz(k*0.15),p+vz(k*0.32),a,c,RAW);
        m.tri(a,a+vz(k*0.27),b,c,RAW);
    }
}
fn fish(m:&mut Mesh,p:Vec3,t:f32,c:u32){
    m.ball(p,vec3(0.36,0.138,0.086),c,CRYSTAL,7);
    let tail=p+vec3(-0.582,0.0,t.sin()*0.15);
    m.tri(tail-vy(0.154),tail+vy(0.154),p-vx(0.247),c,RAW);
}
fn traffic(m:&mut Mesh,g:&Genome,p:Vec3,t:f32){
    let mut r=Rng::new(child(g.id,Label::Life,2));
    for i in 0..18{
        let s=if i%2==0{1.}else{-1.};
        let z=(r.range(0.,143.)+t*(7.+r.f()*6.)*s).rem_euclid(143.)-71.;
        let x=16.+s*r.range(1.4,3.3);
        let a=vec3(x,p.y+r.range(9.,24.),p.z+z);
        let c=if s<0.{0xff373b}else{0x99ebff};
        m.ellipsoid(a,vec3(0.728,0.347,1.891),Quat::IDENTITY,0x374458,METAL,9);
        m.block(a+vz(s*1.332),vec3(1.16,0.088,0.19),c,NEON);
        m.block(a+vy(0.219),vec3(0.937,0.164,1.641),0x7bacc1,GLASS);
        for dx in [-0.772,0.772]{m.rod(a+vx(dx)-vz(0.92),a+vx(dx)+vz(0.772),0.093,0x212332,METAL,7);}
    }
}

/// MX-11 Style-aware atmospheric & anomaly VFX emitters driven by data/vfx.ron.
fn emit_vfx(m:&mut Mesh,g:&Genome,p:Vec3,phase:f32,tier:u8){
    let vfx=VfxCatalog::global();
    let idx=(((g.id^((g.anomaly as u64)*31))%vfx.effects.len() as u64) as usize).min(vfx.effects.len()-1);
    let fx=&vfx.effects[idx];
    let count=match tier{0=>18,1=>36,_=>56};
    let mut r=Rng::new(child(g.id,Label::Life,19));
    let mat=match fx.cat.as_str(){"anomaly"|"portal"|"light"=>NEON,"fire"=>EMIT,"water"=>GLASS,_=>SOFT};
    let pixel_style=matches!(g.style,1|12|13);
    for i in 0..count{
        let off=vec3(r.range(-11.,11.),r.range(0.4,5.5),r.range(-11.,11.));
        let u=phase*r.range(0.5,1.6)+i as f32*0.7;
        let q=p+vec3(off.x+u.sin()*0.6,off.y+if fx.id==101{(u*1.8)%6.}else{(u*0.8).cos()*0.4},off.z+u.cos()*0.6);
        let c=if i%3==0{fx.color}else{g.accent};
        if pixel_style{m.block(q,Vec3::splat(0.08),c,PIXEL);}
        else{m.crystal(q,vec3(0.032,0.055,0.032),c,mat);}
    }
}

pub fn animate(m:&mut Mesh,g:&Genome,origin:Coord,p:Vec3,t:f32,gate:Option<Vec3>,tier:u8){
    if g.room()||g.flat(){return}
    let phase=if g.family==14{0.836}else{t};
    let weather=g.weather;
    let mut rain=Rng::new(child(g.id,Label::Sky,23));
    if weather!=0{
        let count=if matches!(weather,2|5|9){220}else{140};
        for _ in 0..count*(1+tier as i32)/2{
            let speed=match weather{2=>11.,7=>0.,9=>-0.831,_=>rain.range(0.214,1.07)};
            let a=vec3(rain.range(-12.,12.)+phase*if weather==2{0.81}else{0.388},rain.range(0.,16.)-phase*speed,rain.range(-12.,12.));
            let b=(a-p+vec3(12.,3.,12.)).rem_euclid(vec3(24.,16.,24.))-vec3(12.,3.,12.)+p;
            let k=rain.range(0.009,0.041);
            match weather{
                2=>m.beam(b,b+vec3(-0.023,0.22,0.0),0.007,0.007,0x677491,SOFT),
                5=>m.crystal(b,Vec3::splat(k*0.71),0xe1ebff,SOFT),
                6=>m.crystal(b,Vec3::splat(k*0.78),g.accent,EMIT),
                3|4=>m.crystal(b,Vec3::splat(k*0.46),0xbfaa98,RAW),
                8=>m.face(b,vx(0.028),vy(0.054),g.accent,NEON),
                _=>m.obb(b,vec3(k*1.6,0.008,k*0.92),Quat::from_rotation_z(phase+b.z)*rot(b.y),if g.family==16{0xff9327}else{0xfad6ad},PETAL),
            }
        }
    }
    emit_vfx(m,g,p,phase,tier);
    creatures::emit_procedural_creatures(m,g,origin,p,phase,tier);
    // MX-46 & MX-48 Weather 2.0: calm-capped lightning branch & swirling wind debris helix
    if weather==2&&tier>0&&(t*0.18).fract()<0.035{
        let mut bx=p.x+24.0*signed(g.id^(t as u64));let mut by=p.y+28.0;let mut bz=p.z-26.0;
        for step in 0..8{
            let nx=bx+signed(hash2(g.id,step,t as i64))*1.8;
            let ny=by-3.2;
            let nz=bz+signed(hash2(g.id^19,step,t as i64))*1.2;
            m.beam(vec3(bx,by,bz),vec3(nx,ny,nz),0.09,0.06,0xbfe2ff,NEON);
            bx=nx;by=ny;bz=nz;
        }
    }else if weather==4&&tier>0{
        for k in 0..14{
            let h=(k as f32)*0.95;
            let rad=0.4+h*0.18;
            let a=phase*2.6+h*1.4;
            let q=vec3(p.x-14.0+a.cos()*rad,p.y+h,p.z-18.0+a.sin()*rad);
            m.crystal(q,vec3(0.08,0.03,0.08),0x9e8f7a,SOFT);
        }
    }
    let mut r=Rng::new(child(g.id,Label::Life,0));
    if g.kind==Kind::Grove||g.kind==Kind::Pixel||g.kind==Kind::Cave{
        let fc=if tier==0{36}else{58};
        for i in 0..fc{
            let phase=phase+r.f()*TAU;
            let local=vec3(r.range(-14.,14.),r.range(0.6,4.38),r.range(-14.,14.));
            let b=vec3((local.x-p.x+14.).rem_euclid(28.)-14.,local.y,(local.z-p.z+14.).rem_euclid(28.)-14.);
            let mut q=p+b+vec3((phase*0.83).sin(),0.41*(phase*1.33).cos(),phase.cos());
            let to=q-(p+vy(1.31));q+=to.normalize_or_zero()*smooth(1.43,0.2,to.length())*0.65;
            let c=r.pick(&[g.accent,0xffb356,0x85e0ff,0xee74ce,0xffeb7b]);
            if g.family==15{fish(m,q,t*7.+i as f32,c);continue}
            if i%3==0{
                for s in [-1.,1.]{let wing=vec3(s*0.105,0.084*(phase*18.).sin(),0.);
                    m.quad([q-vz(0.036),q+wing-vz(0.069),q+wing*1.12+vz(0.043),q+vz(0.039)],c,SOFT);}
            }else{m.crystal(q,Vec3::splat(0.023),c,NEON);}
        }
    }
    if matches!(g.family,1|2|8|10|13|15|40|42|48|61){
        for i in 0..3{
            let k=i as f32;let a=phase*(0.137-0.018*k)+k*2.24+0.246;
            let local=vec3(16.,p.y+5.41+k*2.13+(0.67*phase+k).sin(),16.);
            let mut q=local+vec3(a.sin()*9.,0.,-a.cos()*4.2);
            q.x+=((p.x-q.x)/32.).round()*32.;q.z+=((p.z-q.z)/32.).round()*32.;
            if origin==ORIGIN&&p.z>18.{q.z=local.z-a.cos()*4.2;}
            manta(m,q,-HALF_PI-a,phase*2.36+k,if g.space(){1.74}else{0.77+k*0.278},r.pick(&[0x4eaabf,0x78a0c2,0x7a6cbc]),g.kind==Kind::Pixel);
        }
    }else if matches!(g.family,3|6|28|52){traffic(m,g,p,phase);}
    else if g.kind!=Kind::Rooms{
        for i in 0..16{
            let k=i as f32;let a=phase*0.097+k*0.037;
            let q=p+vec3(a.sin()*18.+k*0.38-7.,r.range(7.,13.),-a.cos()*18.+r.range(-4.,5.));
            bird(m,q,phase*6.927+k,0.539,0x2c2936);
        }
    }
    if let Some(a)=gate{
        for i in 0..32{
            let u=(phase*0.256+i as f32/32.).fract();let angle=(1.-u)*5.2+i as f32*2.398;
            let q=a+vec3(angle.cos(),angle.sin(),0.53+u*0.077)*(1.-u)*2.08;
            m.crystal(q,Vec3::splat(0.024),0xffde8f,NEON);
        }
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn vfx_catalogue_120(){
        assert_eq!(VfxCatalog::global().effects.len(),120);
    }
}
