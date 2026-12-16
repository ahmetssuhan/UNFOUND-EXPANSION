//! Stable landmarks shared by the renderer, interaction rays and story cues.
use super::*;
use gen_core::mat::*;

pub fn portrait(g:&Genome)->Option<Vec3>{
    if g.kind==Kind::Parallel{Some(vec3(-1.416,1.84,2.385))}
    else if g.kind==Kind::Urban||matches!(g.family,7|23|39|54){
        Some(if g.kind==Kind::Urban{vec3(20.86,1.63,20.56)}else{vec3(18.34,1.46,21.38)})
    }else{None}
}
pub fn park(g:&Genome)->bool{
    matches!(g.family,20|57|64|109|129..=152)
}
fn ground(g:&Genome,x:f32,z:f32)->Vec3{
    vec3(x,if g.kind==Kind::Urban{0.16}else{uf_world::height(g,ORIGIN,x,z)},z)
}
pub fn bars(g:&Genome)->Vec3{if g.kind==Kind::Urban{ground(g,10.75,20.86)}else{ground(g,13.06,21.12)}}
pub fn cafe(g:&Genome)->Vec3{ground(g,20.92,23.32)}
pub fn near_bar(g:&Genome,feet:Vec3)->bool{
    park(g)&&feet.distance(bars(g))<1.22
}
pub fn collision(g:&Genome,solids:&mut Vec<Aabb>,objects:&mut Vec<Object>){
    if park(g){
        let p=bars(g);
        for x in [-1.09,1.09]{solids.push(Aabb::new(p+vec3(x,1.2,0.),vec3(0.13,2.4,0.13)));}
        let seat=Aabb::new(p+vec3(0.57,0.31,2.38),vec3(0.46,0.62,1.77));
        solids.push(seat);objects.push(Object{area:seat,action:Action::Sit,id:75018});
    }
    if g.kind==Kind::Urban{solids.push(Aabb::new(cafe(g)+vy(0.38),vec3(0.85,0.76,0.85)));}
}
// A hand-built, layered brass cameo, in profile against the sun.
fn picture(m:&mut Mesh,p:Vec3,flip:f32){
    let rect=|m:&mut Mesh,z,w,h,color|m.block(p+vz(z*flip),vec3(w,h,0.012),color,WOOD);
    rect(m,0.,0.78,0.91,0x503129);
    rect(m,0.009,0.737,0.863,0xb58a53);
    rect(m,0.018,0.708,0.828,0xffe1aa);
    rect(m,0.027,0.607,0.741,0x284c57);
    let oval=|m:&mut Mesh,x,y,z,w,h,c|m.ball(p+vec3(x,y,z*flip),vec3(w,h,0.004),c,RAW,16);
    oval(m,-0.065,0.102,0.039,0.202,0.202,0xffc475);
    oval(m,0.032,0.069,0.046,0.158,0.195,0x321e32);
    oval(m,0.157,0.082,0.052,0.098,0.105,0x321e32);
    oval(m,0.114,-0.076,0.054,0.091,0.191,0x321e32);
    oval(m,-0.004,-0.1,0.054,0.068,0.127,0xc57757);
    oval(m,-0.028,0.045,0.061,0.116,0.147,0xffb180);
    oval(m,-0.132,0.009,0.068,0.034,0.014,0xffb180);
    oval(m,0.043,0.141,0.072,0.102,0.108,0x352139);
    oval(m,0.082,0.03,0.076,0.028,0.039,0xdb8662);
    oval(m,0.078,-0.014,0.082,0.012,0.019,0xffdb83);
    oval(m,-0.099,0.05,0.077,0.029,0.006,0x47233c);
    oval(m,-0.134,-0.03,0.077,0.022,0.006,0xa74548);
    oval(m,0.,-0.252,0.08,0.228,0.112,0xa84944);
    oval(m,0.012,-0.156,0.092,0.123,0.038,0xe88450);
    oval(m,0.125,0.158,0.087,0.021,0.024,0xf2b640);
}
pub fn street_scene(g:&Genome)->Option<(u16,Vec3)>{
    if g.kind!=Kind::Urban||!g.populated{return None}
    let id=[21,28,33,34,40][(mix(g.id) % 5)as usize];
    Some((id,vec3(10.85,0.16,10.92)))
}

fn street_memory(m:&mut Mesh,scene:u16,p:Vec3,time:f32){
    let person=|m:&mut Mesh,at:Vec3,height:f32,yaw:f32,coat:u32,waving:bool|{
        let start=m.index();
        for s in [-1.,1.]{
            m.block(vec3(0.105*s,0.42,0.),vec3(0.14,0.78,0.16),0x363746,FABRIC);
            m.block(vec3(0.105*s,0.05,0.024),vec3(0.15,0.1,0.26),0x442f30,RAW);
            let elbow=vec3(0.27*s,1.,0.04);
            let hand=if waving&&s>0.{vec3(0.35+0.1*(time*5.).sin(),1.28,0.12)}else{vec3(0.22*s,0.82,0.18)};
            m.rod(vec3(0.18*s,1.235,0.),elbow,0.063,coat,FABRIC,7);
            m.rod(elbow,hand,0.058,coat,FABRIC,7);
            m.ball(hand,Vec3::splat(0.069),0xeac5a3,RAW,7);
        }
        m.block(vy(1.039),vec3(0.402,0.57,0.251),coat,FABRIC);
        m.ball(vy(1.471),vec3(0.156,0.183,0.153),0xe3b790,RAW,9);
        m.ball(vec3(0.,1.551,-0.029),vec3(0.17,0.123,0.172),if scene==40{0xbcb7ad}else{0x302032},RAW,10);
        m.transform(start,at,rot(yaw),Vec3::splat(height));
    };
    match scene{
        21=>{
            person(m,p-vx(0.42),1.05,1.18,0x4d6066,false);
            person(m,p+vx(0.42),0.97,-1.35,0x9b434d,false);
        }
        28=>{
            let kick=(time*1.65).sin();
            person(m,p-vx(0.86),0.72,1.48,0xb04a3b,false);
            person(m,p+vx(0.86),0.67,-1.48,0x2f7296,false);
            m.ball(p+vec3(0.59*kick,0.11+0.105*(1.-kick*kick),0.21),Vec3::splat(0.11),0xffefc5,RAW,9);
        }
        33=>{
            person(m,p,1.03,0.,0x233450,false);
            let q=p+vz(0.36);
            for x in [-0.54,0.54]{m.block(q+vec3(x,0.38,0.),vec3(0.075,0.76,0.26),0x241821,WOOD);}
            m.block(q+vy(0.81),vec3(1.39,0.17,0.39),0x301c25,WOOD);
            for k in 0..28{
                let key=q+vec3(k as f32*0.045-0.602,0.898,0.);
                m.block(key,vec3(0.042,0.019,0.26),0xf5dfac,RAW);
                if !matches!(k%7,2|6){m.block(key+vec3(0.021,0.017,0.04),vec3(0.019,0.036,0.167),0x170e18,RAW);}
            }
        }
        34=>person(m,p,0.69,0.38,0xf5ad3c,true),
        40=>{
            person(m,p,0.98,0.23,0x6c6269,false);
            for j in 0..5{
                let b=p+vec3((j as f32*4.).sin()*0.81,0.088,0.45+j as f32*0.17);
                m.ball(b,vec3(0.084,0.088,0.162),0x586373,RAW,7);
                m.ball(b+vec3(0.,0.09+0.048*(time*3.+j as f32).sin(),-0.115),Vec3::splat(0.064),0x394754,RAW,7);
            }
        }
        _=>{}
    }
}

pub fn draw(g:&Genome,m:&mut Mesh,lights:&mut Vec<Light>,time:f32){
    if let Some((id,p))=street_scene(g){street_memory(m,id,p,time);}
    if let Some(p)=portrait(g){
        let back=g.kind==Kind::Parallel;
        picture(m,p,if back{-1.}else{1.});
        if !back{
            for x in [-0.25,0.25]{m.block(p+vec3(x,-0.74,-0.025),vec3(0.056,1.52,0.061),0x61372b,WOOD);}
        }
    }
    if park(g){
        let p=bars(g);
        for x in [-1.09,1.09]{
            let b=p+vx(x);m.rod(b-vy(0.15),b+vy(2.43),0.055,0x27545b,METAL,10);
            for h in [0.08,1.49,2.33]{m.rod(b+vy(h),b+vy(h+0.089),0.069,0xe49a3c,METAL,10);}
            let end=b-vz(if g.kind==Kind::Urban{0.53}else{1.45});
            m.rod(end-vy(0.1),end+vy(1.52),0.049,0x27545b,METAL,10);
            m.rod(end+vy(1.5),b+vy(1.5),0.038,0xd99745,METAL,8);
        }
        m.rod(p+vec3(-1.13,2.36,0.),p+vec3(1.13,2.36,0.),0.036,0xe4bd87,METAL,10);
        let start=m.index();let q=Vec3::ZERO;
        for x in [-0.69,0.69]{
            for z in [-0.17,0.17]{m.block(q+vec3(x,0.19,z),vec3(0.056,0.58,0.06),0x283537,METAL);}
            m.block(q+vec3(x,0.67,-0.18),vec3(0.056,0.48,0.06),0x283537,METAL);
        }
        for j in 0..3{
            let d=j as f32*0.158;
            m.block(q+vec3(0.,0.47,d-0.155),vec3(1.78,0.055,0.144),0xa55e37,WOOD);
            m.block(q+vec3(0.,0.584+d,-0.139),vec3(1.78,0.129,0.048),0xb96e39,WOOD);
        }
        m.transform(start,p+vec3(0.57,0.,2.38),rot(HALF_PI),Vec3::ONE);
    }
    if g.kind==Kind::Urban{
        let p=cafe(g);
        m.rod(p,p+vy(0.76),0.061,0x433938,METAL,10);
        m.rod(p,p+vy(0.036),0.29,0x433938,METAL,16);
        m.rod(p+vy(0.73),p+vy(0.78),0.54,0xb67542,WOOD,24);
        for sign in [-1.,1.]{
            let stool=p+vz(sign*0.82);
            m.rod(stool,stool+vy(0.46),0.055,0x352a23,METAL,8);
            m.rod(stool+vy(0.43),stool+vy(0.51),0.215,0x863731,FABRIC,16);
            gen_interior::cup(m,p+vec3(sign*0.28,0.85,0.098),sign);
        }
        m.rod(p+vy(0.78),p+vy(2.61),0.027,0xe2bc94,WOOD,8);
        m.tube(p+vy(2.46),p+vy(2.85),1.52,0.08,0xa63831,FABRIC,16);
        m.rod(p+vy(2.4),p+vy(2.46),1.52,0xffd299,FABRIC,16);
        m.ball(p+vy(2.31),Vec3::splat(0.09),0xffdb95,EMIT,10);
        lights.push(Light{pos:p+vy(2.12),color:0xffbb6c,power:2.7,radius:3.2});
    }
}
