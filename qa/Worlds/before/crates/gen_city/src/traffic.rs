//! X62.4 / X60 — IDM Road Traffic (MX-92 zero-hit guarantee), Spline Trams & Ferries (MX-67),
//! and Ambient Urban Animals (street cats, plaza pigeons, harbor gulls, park ducks).
use super::*;

#[derive(Clone,Copy,Debug)]
pub struct Vehicle{
    pub lane_pos:f32,
    pub speed:f32,
    pub length:f32,
}

/// MX-92 — Intelligent Driver Model longitudinal acceleration with safe gap to lead vehicle or player.
pub fn idm_accel(v:f32,v0:f32,dv:f32,gap:f32)->f32{
    let a=1.6f32;
    let b=2.4f32;
    let t_head=1.4f32;
    let s0=2.2f32;
    let s_star=s0+(v*t_head+v*dv/(2.0*(a*b).sqrt())).max(0.0);
    a*(1.0-(v/v0).powi(4)-(s_star/gap.max(0.15)).powi(2))
}

pub fn step_idm_stream(cars:&mut [Vehicle],road_len:f32,player_s:Option<f32>,dt:f32){
    let n=cars.len();
    let mut acc=vec![0.0f32;n];
    for i in 0..n{
        let mut best_gap=200.0f32;
        let mut lead_dv=0.0f32;
        for j in 0..n{
            if i==j{continue;}
            let d=(cars[j].lane_pos-cars[i].lane_pos).rem_euclid(road_len)-cars[j].length;
            if d>0.0&&d<best_gap{best_gap=d;lead_dv=cars[i].speed-cars[j].speed;}
        }
        if let Some(ps)=player_s{
            let dp=ps-cars[i].lane_pos;
            if dp>-1.5&&dp<24.0{
                let eff=dp.max(0.1);
                if eff<best_gap{best_gap=eff;lead_dv=cars[i].speed;}
            }
        }
        acc[i]=idm_accel(cars[i].speed,11.0,lead_dv,best_gap);
    }
    for i in 0..n{
        cars[i].speed=(cars[i].speed+acc[i]*dt).clamp(0.0,12.5);
        cars[i].lane_pos=(cars[i].lane_pos+cars[i].speed*dt).rem_euclid(road_len);
    }
}

/// MX-67 + MX-92: Emit deterministic trams, sedans/taxis, ferries/gondolas, and street animals.
pub fn emit_animated_traffic_and_animals(m:&mut Mesh,g:&Genome,frame:Coord,player_pos:Vec3,t:f32,tier:u8){
    if !g.populated{return;}
    let lod_cap=if tier==0{4}else if tier==1{6}else{10};
    let f=g.family;
    // Moving street vehicles along lanes x=13.5 and x=18.5 (yielding respectfully if near player)
    for k in 0..lod_cap.min(6){
        let h=hash3(g.id^0x7AF1,frame[0],frame[2],k as i64);
        let dir_z=if k%2==0{1.0f32}else{-1.0f32};
        let x=16.0-dir_z*2.55;
        let base_s=(u01(h)*32.0+t*5.5*dir_z).rem_euclid(32.0);
        let stop_near=Vec2::new(x-player_pos.x,base_s-player_pos.z).length()<5.2;
        if stop_near{continue;} // Safe stop yields away from player path
        let is_tram=k==0&&matches!(f,129|131|133|134|139|140|141|143|151|152|121);
        let p=vec3(x,0.16,base_s);
        let yaw=if dir_z>0.{0.}else{PI};
        if is_tram{
            // MX-67 city streetcar / tram carriage on steel rails
            let col=match f{143=>0xe8c438,139|152=>0xc94238,133|140=>0x2b688c,_=>0xc94238};
            let idx=m.index();
            m.block(vy(1.28),vec3(2.05,2.24,6.4),col,241);
            m.block(vy(1.55),vec3(2.10,0.88,5.6),0xd9e8f5,WINDOW);
            m.block(vy(2.45),vec3(1.85,0.22,5.9),0xd4d8de,METAL);
            m.ball(vec3(-0.6,0.7,3.22),Vec3::splat(0.11),0xfff0aa,EMIT,6);
            m.ball(vec3(0.6,0.7,3.22),Vec3::splat(0.11),0xfff0aa,EMIT,6);
            m.transform(idx,p,rot(yaw),Vec3::ONE);
        }else{
            let col=if f==132||f==129{0xedb834}else{g.accent};
            car_prop(m,p,yaw,h,col);
        }
    }
    // Harbor/Canal Ferry or Venetian Gondola on water-band families
    if matches!(f,129|130|135|140|148|24|74|113|122){
        let boat_z=((t*2.4+u01(g.id)*24.0).rem_euclid(32.0)) as f32;
        let bp=vec3(4.2,-0.12,boat_z);
        let idx=m.index();
        if f==135{
            m.obb(vy(0.18),vec3(0.95,0.42,5.2),Quat::IDENTITY,0x1a1c21,242);
            m.block(vec3(0.,0.62,0.),vec3(0.68,0.44,0.9),0x8f2436,157);
        }else{
            m.block(vy(0.45),vec3(2.8,0.85,7.4),0xe8e6df,240);
            m.block(vy(1.25),vec3(2.2,0.92,4.4),0xd9e6f0,WINDOW);
            m.ball(vec3(0.,1.9,0.),Vec3::splat(0.14),0xffb84d,EMIT,6);
        }
        m.transform(idx,bp,rot(0.),Vec3::ONE);
    }
    // Ambient Street Animals: flapping gulls above harbor/plazas + plaza pigeons + curled/walking cats
    let bird_count=if tier==0{3}else{7};
    for b in 0..bird_count{
        let hb=hash2(g.id^0xB18D,frame[0]+b as i64,frame[2]);
        let ang=t*0.85+u01(hb)*TAU;
        let rad=6.0+u01(hb>>8)*10.0;
        let bp=vec3(16.0+ang.cos()*rad,7.0+u01(hb>>16)*6.5,16.0+ang.sin()*rad);
        let flap=(t*9.0+b as f32).sin()*0.28;
        let bcol=if matches!(f,129|130|135|143|148){0xf2ece1}else{0x7a8594};
        for s in [-1.0f32,1.0]{
            m.tri(bp-vz(0.08),bp+vz(0.10),bp+vec3(s*0.34,flap,0.02),bcol,RAW);
        }
    }
    if tier>0{
        // One sidewalk tabby cat patrolling quietly along a wall ledge
        let cz=((t*0.65).sin()*3.5+16.0).clamp(4.0,28.0);
        let cp=vec3(10.6,0.22,cz);
        m.block(cp+vy(0.14),vec3(0.16,0.18,0.38),0xb8763e,RAW);
        m.ball(cp+vec3(0.,0.25,0.20),Vec3::splat(0.09),0xb8763e,RAW,6);
        m.rod(cp+vec3(0.,0.22,-0.18),cp+vec3(0.,0.42,-0.28),0.02,0xb8763e,RAW,5);
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn idm_zero_player_hits(){
        let mut cars=vec![
            Vehicle{lane_pos:2.0,speed:10.5,length:4.4},
            Vehicle{lane_pos:24.0,speed:9.5,length:4.4},
        ];
        let player_s=18.0f32;
        for _ in 0..1000{
            step_idm_stream(&mut cars,64.0,Some(player_s),1.0/30.0);
            for c in &cars{
                assert!((c.lane_pos-player_s).abs()>0.8,"vehicle hit player at {}",c.lane_pos);
            }
        }
    }
}
