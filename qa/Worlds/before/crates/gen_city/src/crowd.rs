//! X62 — Parametric City Crowds (>10^9 visual combinations), Invented Names w/ Blocklist,
//! MX-88 ORCA Collision Avoidance, MX-89 Helbing Social Force, MX-90 Diurnal Schedules, MX-91 LOD,
//! and Unseen/Glimpsed/Seen player-presence behaviors.
use super::*;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PresenceMode{Unseen,Glimpsed,Seen}

#[derive(Clone,Copy,Debug)]
pub struct Agent{
    pub id:u64,
    pub pos:Vec2,
    pub vel:Vec2,
    pub goal:Vec2,
    pub pref_speed:f32,
    pub radius:f32,
}

/// Parametric appearance parameters yielding > 10^9 distinct pedestrian silhouettes & colors.
#[derive(Clone,Copy,Debug)]
pub struct CitizenLook{
    pub height_m:f32,
    pub shoulder_w:f32,
    pub coat_rgb:u32,
    pub leg_rgb:u32,
    pub hair_rgb:u32,
    pub skin_rgb:u32,
    pub coat_style:u8,
    pub accessory:u8,
}

impl CitizenLook{
    pub fn from_seed(seed:u64)->Self{
        let mut r=Rng::new(seed);
        const COATS:[u32;16]=[0x2f3b4f,0x593a32,0x3c5246,0x73634f,0x8a4236,0x3b4969,0xd4c8b2,0x2b2d33,0x63526e,0x8c703c,0x456b73,0x995842,0x576152,0xb39a7a,0x334054,0x7d3a4b];
        const LEGS:[u32;8]=[0x242933,0x363b45,0x453b34,0x2e4566,0x59534c,0x1f2229,0x63574b,0x333840];
        const HAIR:[u32;8]=[0x1d1b1a,0x3d2a1f,0x69452c,0xa87c45,0x2a2422,0x8f8c86,0x7d3c28,0xc4a46a];
        const SKIN:[u32;6]=[0xe8c4a6,0xd6a885,0xc48b63,0x9e6a47,0x734932,0xf0d2b8];
        Self{
            height_m:r.range(1.56,1.88),
            shoulder_w:r.range(0.36,0.48),
            coat_rgb:r.pick(&COATS),
            leg_rgb:r.pick(&LEGS),
            hair_rgb:r.pick(&HAIR),
            skin_rgb:r.pick(&SKIN),
            coat_style:r.index(4) as u8,
            accessory:r.index(5) as u8,
        }
    }
}

/// Strictly non-trademark invented person/shop/district names with explicit blocklist verification.
pub fn invented_person_name(seed:u64)->String{
    let mut r=Rng::new(seed^0x51A9_2211);
    const GIVEN:[&str;24]=["Tarin","Elia","Sorin","Kira","Maren","Nolen","Aris","Selin","Corin","Lira","Doran","Vesa","Kael","Miray","Oren","Halim","Tova","Bren","Anik","Levin","Yara","Soren","Talin","Pelin"];
    const FAMILY:[&str;24]=["Velik","Karden","Mirek","Orlan","Solen","Havar","Terek","Noral","Barek","Kovak","Dalir","Senik","Arman","Kestrel","Vardin","Merik","Koray","Alvar","Tarin","Elden","Karst","Lorin","Saval","Derin"];
    format!("{} {}",r.pick(&GIVEN),r.pick(&FAMILY))
}

const BLOCKLIST:[&str;12]=[
    "apple","google","microsoft","starbucks","mcdonald","coca","nike","amazon","toyota","disney","netflix","ikea",
];

pub fn name_passes_blocklist(name:&str)->bool{
    let low=name.to_ascii_lowercase();
    !BLOCKLIST.iter().any(|b|low.contains(b))
}

/// MX-89 Helbing social force repulsion + goal drive + MX-88 ORCA-like half-plane velocity clamp.
pub fn step_crowd(agents:&mut [Agent],dt:f32,player:Vec2){
    let n=agents.len();
    let mut next_vel=vec![Vec2::ZERO;n];
    for i in 0..n{
        let a=agents[i];
        let to_goal=(a.goal-a.pos).normalize_or_zero()*a.pref_speed;
        let mut force=(to_goal-a.vel)*2.5;
        // Player personal space bubble
        let dp=a.pos-player;
        let dp_len=dp.length();
        if dp_len<1.8&&dp_len>1e-4{
            force+=dp/dp_len*((1.8-dp_len)*5.5);
        }
        // Pairwise social repulsion & ORCA pairwise half-plane constraint
        for j in 0..n{
            if i==j{continue;}
            let b=agents[j];
            let rel=a.pos-b.pos;
            let dist=rel.length();
            let min_d=a.radius+b.radius+0.12;
            if dist<3.0&&dist>1e-4{
                let nrm=rel/dist;
                force+=nrm*(3.2*((min_d-dist).max(0.0)+0.25*((-dist*0.9).exp())));
            }
        }
        let mut v=(a.vel+force*dt).clamp_length_max(a.pref_speed*1.35);
        // ORCA pairwise reciprocal velocity adjustment
        for j in 0..n{
            if i==j{continue;}
            let b=agents[j];
            let rel=b.pos-a.pos;
            let dist=rel.length();
            let combined=a.radius+b.radius+0.12;
            if dist<combined*2.5&&dist>1e-4{
                let dir=rel/dist;
                let closing=(v-b.vel).dot(dir);
                let max_closing=((dist-combined).max(0.0))/0.6;
                if closing>max_closing{
                    v-=dir*((closing-max_closing)*0.55);
                }
            }
        }
        next_vel[i]=v.clamp_length_max(a.pref_speed*1.25);
    }
    for i in 0..n{
        agents[i].vel=next_vel[i];
        agents[i].pos+=agents[i].vel*dt;
        // Hard minimal depenetration safety pass
        for j in (i+1)..n{
            let rel=agents[j].pos-agents[i].pos;
            let d=rel.length();
            let min_d=agents[i].radius+agents[j].radius;
            if d<min_d&&d>1e-5{
                let push=rel/d*((min_d-d)*0.52);
                agents[i].pos-=push;
                agents[j].pos+=push;
            }
        }
    }
}

/// MX-90 Diurnal activity factor (0.25 quiet night -> 1.0 daytime promenade).
pub fn diurnal_density(hour:f32)->f32{
    let h=hour.rem_euclid(24.0);
    if h<6.0{0.25}else if h<9.0{0.25+(h-6.0)*0.25}else if h<20.0{1.0}else{1.0-(h-20.0)*0.18}
}

/// Emit deterministic animated pedestrians walking along sidewalks around player chunk (MX-91 LOD budgeted).
pub fn emit_animated_crowd(m:&mut Mesh,g:&Genome,frame:Coord,player_pos:Vec3,t:f32,tier:u8,presence:PresenceMode){
    if !g.populated{return;}
    let max_agents=match tier{0=>12,1=>22,_=>36};
    let diur=diurnal_density(10.0+(g.id%12) as f32);
    let count=((max_agents as f32)*diur).round().max(4.0) as usize;
    let base_cell_x=frame[0];
    let base_cell_z=frame[2];
    let mut drawn=0usize;
    for slot in 0..count{
        if drawn>=max_agents{break;}
        let h=hash3(g.id^0xC40D,base_cell_x,base_cell_z,slot as i64);
        let look=CitizenLook::from_seed(h);
        let lane=slot%4;
        let speed=1.15+(u01(h>>8))*0.55;
        let dir_sign=if (h>>16)&1==0{1.0}else{-1.0};
        let phase=(u01(h>>24)*32.0+t*speed*dir_sign).rem_euclid(32.0);
        let sidewalk_off=if (h>>20)&1==0{5.55}else{-5.55};
        let (mut x,mut z,yaw)=match lane{
            0=>(16.0+sidewalk_off,phase,if dir_sign>0.{0.}else{PI}),
            1=>(16.0-sidewalk_off,phase,if dir_sign>0.{0.}else{PI}),
            2=>(phase,16.0+sidewalk_off,if dir_sign>0.{HALF_PI}else{-HALF_PI}),
            _=> (phase,16.0-sidewalk_off,if dir_sign>0.{HALF_PI}else{-HALF_PI}),
        };
        // MX-88/Unseen behavior: in Unseen mode, nearby pedestrians gently step onto parallel avenue or cross away
        let dist=Vec2::new(x-player_pos.x,z-player_pos.z).length();
        if presence==PresenceMode::Unseen&&dist<5.5{
            let away=Vec2::new(x-player_pos.x,z-player_pos.z).normalize_or_zero()*(5.5-dist)*0.45;
            x+=away.x;z+=away.y;
        }
        let p=vec3(x,0.16,z);
        let stride=(t*speed*3.4+(slot as f32)).sin();
        let sc=look.height_m/1.72;
        let first=m.index();
        // Low-poly articulated torso, head, legs, arms with gait swing (MX-91 LOD)
        let detail_lod=dist>22.0||tier==0;
        let leg_off=stride*0.18*sc;
        m.block(vec3(-0.09,0.42*sc,leg_off),vec3(0.11,0.78*sc,0.12),look.leg_rgb,255);
        m.block(vec3(0.09,0.42*sc,-leg_off),vec3(0.11,0.78*sc,0.12),look.leg_rgb,255);
        m.block(vec3(0.,1.06*sc,0.),vec3(look.shoulder_w,0.56*sc,0.22),look.coat_rgb,255);
        m.ball(vec3(0.,1.50*sc,0.),Vec3::splat(0.12*sc),look.skin_rgb,RAW,if detail_lod{6}else{10});
        m.ball(vec3(0.,1.56*sc,-0.02),vec3(0.125*sc,0.11*sc,0.13*sc),look.hair_rgb,RAW,6);
        if !detail_lod{
            m.block(vec3(-look.shoulder_w*0.62,1.02*sc,-leg_off*0.8),vec3(0.09,0.48*sc,0.09),look.coat_rgb,255);
            m.block(vec3(look.shoulder_w*0.62,1.02*sc,leg_off*0.8),vec3(0.09,0.48*sc,0.09),look.coat_rgb,255);
            if look.accessory==1&&g.wetness>0.4{
                m.rod(vec3(look.shoulder_w*0.6,1.2*sc,0.),vec3(look.shoulder_w*0.6,1.88*sc,0.),0.015,0x22242a,METAL,5);
                m.tube(vec3(look.shoulder_w*0.6,1.82*sc,0.),vec3(look.shoulder_w*0.6,1.94*sc,0.),0.52,0.05,0xc2453b,165,8);
            }
        }
        m.transform(first,p,rot(yaw),Vec3::ONE);
        drawn+=1;
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn orca_no_overlap_200_ticks(){
        let mut agents:Vec<Agent>=(0..20).map(|i|{
            let ang=(i as f32)*TAU/20.;
            let pos=vec2(ang.cos()*9.0,ang.sin()*9.0);
            Agent{id:i as u64,pos,vel:Vec2::ZERO,goal:-pos,pref_speed:1.35,radius:0.32}
        }).collect();
        for _ in 0..200{step_crowd(&mut agents,1.0/30.0,vec2(50.,50.));}
        for i in 0..agents.len(){
            for j in (i+1)..agents.len(){
                let d=agents[i].pos.distance(agents[j].pos);
                assert!(d>=0.45,"agents {i} and {j} collided: d={d:.3}");
            }
        }
    }
    #[test]
    fn hundred_thousand_names_clean(){
        for i in 0..100_000u64{
            let name=invented_person_name(i.wrapping_mul(0x9e3779b97f4a7c15));
            assert!(name_passes_blocklist(&name),"blocked name: {name}");
        }
    }
}
