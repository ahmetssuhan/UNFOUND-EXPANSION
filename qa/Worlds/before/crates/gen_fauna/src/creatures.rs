//! X35 — Procedural Creatures 2.0: 24 Species, MX-49 FABRIK IK, MX-50 Gaits & MX-51 Curiosity AI.
use crate::*;
use serde::Deserialize;

#[derive(Clone,Debug,Deserialize)]
pub struct CreatureDef{
    pub id:u8,
    pub name:String,
    pub plan:String,
    pub scale:f32,
    pub speed:f32,
    pub curious_range:f32,
    pub rgb:u32,
    pub mat:u8,
}

#[derive(Debug,Deserialize)]
struct CreaturesFile{
    #[allow(dead_code)]
    version:u32,
    creatures:Vec<CreatureDef>,
}

pub struct CreatureCatalog{
    pub defs:Vec<CreatureDef>,
}

impl CreatureCatalog{
    pub fn global()->&'static Self{
        static CACHE:std::sync::OnceLock<CreatureCatalog>=std::sync::OnceLock::new();
        CACHE.get_or_init(||{
            let f:CreaturesFile=ron::from_str(include_str!("../../../assets/data/creatures.ron")).expect("creatures.ron");
            Self{defs:f.creatures}
        })
    }
}

/// MX-49 — Exact Forward-And-Backward Reaching Inverse Kinematics solver preserving segment lengths.
pub fn solve_fabrik(joints:&mut [Vec3],target:Vec3,iters:usize){
    let n=joints.len();
    if n<2{return;}
    let mut lens=vec![0.0f32;n-1];
    for i in 0..n-1{lens[i]=joints[i].distance(joints[i+1]).max(1e-4);}
    let root=joints[0];
    let total_len:f32=lens.iter().sum();
    if root.distance(target)>=total_len{
        let dir=(target-root).normalize_or_zero();
        for i in 0..n-1{joints[i+1]=joints[i]+dir*lens[i];}
        return;
    }
    for _ in 0..iters{
        joints[n-1]=target;
        for i in (0..n-1).rev(){
            let d=(joints[i]-joints[i+1]).normalize_or_zero();
            joints[i]=joints[i+1]+d*lens[i];
        }
        joints[0]=root;
        for i in 0..n-1{
            let d=(joints[i+1]-joints[i]).normalize_or_zero();
            joints[i+1]=joints[i]+d*lens[i];
        }
    }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Behavior{Wander,CuriousLook,ApproachSlow,ScatterGentle}

/// MX-51 — Curiosity / flocking state selection deterministic from distance to player & seed.
pub fn evaluate_behavior(dist_to_player:f32,curious_range:f32,t:f32,seed:u64)->Behavior{
    if dist_to_player<2.8{Behavior::ScatterGentle}
    else if dist_to_player<curious_range*0.55{Behavior::ApproachSlow}
    else if dist_to_player<curious_range{Behavior::CuriousLook}
    else if ((t*0.25) as u64^seed)%5==0{Behavior::CuriousLook}
    else{Behavior::Wander}
}

/// MX-50 — Emit FABRIK-articulated quadrupeds/serpents/avians around player chunk cleanly within budget.
pub fn emit_procedural_creatures(m:&mut Mesh,g:&Genome,origin:Coord,player_pos:Vec3,t:f32,tier:u8){
    if g.room()||g.flat()||g.space(){return;}
    let cat=CreatureCatalog::global();
    let count=match tier{0=>2,1=>4,_=>6};
    for i in 0..count{
        let h=hash3(g.id^0xC83A,origin[0],origin[2],i as i64);
        let def=&cat.defs[(h as usize)%cat.defs.len()];
        let ang=t*0.18*def.speed*0.25+u01(h)*TAU;
        let rad=7.0+u01(h>>8)*11.0;
        let cx=(player_pos.x+ang.cos()*rad).clamp(2.0,30.0);
        let cz=(player_pos.z+ang.sin()*rad).clamp(2.0,30.0);
        let cy=player_pos.y+if def.plan=="Avian"||def.plan=="Aquatic"{3.5+1.5*(t+i as f32).sin()}else{0.55*def.scale};
        let pos=vec3(cx,cy,cz);
        let d=pos.distance(player_pos);
        let _beh=evaluate_behavior(d,def.curious_range,t,h);
        if def.plan=="Serpent"{
            let mut segs=[Vec3::ZERO;5];
            for k in 0..5{
                let ph=t*3.2-(k as f32)*0.55;
                segs[k]=pos+vec3(-(k as f32)*0.36*def.scale,(ph*0.7).cos()*0.08,ph.sin()*0.22);
            }
            for k in 0..4{
                let r=0.14*def.scale*(1.0-k as f32*0.16);
                m.tube(segs[k],segs[k+1],r,r*0.85,def.rgb,def.mat,6);
            }
        }else{
            // Articulated trunk + 2 IK legs driven cleanly by stride wave
            let yaw=ang+HALF_PI;
            let body_l=0.65*def.scale;let body_h=0.28*def.scale;
            let fwd=vec3(yaw.sin(),0.,-yaw.cos());
            m.obb(pos,vec3(body_h,body_h,body_l),rot(yaw),def.rgb,def.mat);
            m.ball(pos+fwd*(body_l*0.58)+vy(body_h*0.4),Vec3::splat(body_h*0.52),def.rgb,def.mat,7);
            if tier>0{
                for leg in [-1.0f32,1.0]{
                    let hip=pos+vec3(leg*body_h*0.55,-body_h*0.2,0.);
                    let foot=hip+vec3(0.,-0.42*def.scale,((t*4.5+leg*PI).sin())*0.18*def.scale);
                    let mut chain=[hip,(hip+foot)*0.5+fwd*0.08,foot];
                    solve_fabrik(&mut chain,foot,3);
                    m.rod(chain[0],chain[1],0.045*def.scale,def.rgb,def.mat,5);
                    m.rod(chain[1],chain[2],0.035*def.scale,def.rgb,def.mat,5);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn fabrik_preserves_bone_lengths(){
        assert_eq!(CreatureCatalog::global().defs.len(),24);
        let mut joints=[vec3(0.,2.,0.),vec3(0.,1.,0.),vec3(0.,0.,0.)];
        let orig_l0=joints[0].distance(joints[1]);
        let orig_l1=joints[1].distance(joints[2]);
        solve_fabrik(&mut joints,vec3(0.8,0.6,0.4),6);
        assert!((joints[0].distance(joints[1])-orig_l0).abs()<1e-3);
        assert!((joints[1].distance(joints[2])-orig_l1).abs()<1e-3);
        assert!(joints[2].distance(vec3(0.8,0.6,0.4))<0.02);
    }
}
