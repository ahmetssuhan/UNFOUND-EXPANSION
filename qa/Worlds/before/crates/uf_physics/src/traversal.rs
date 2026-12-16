//! X36 — Traversal 2.0 (16 traversal states, MX-52 Paraglider Lift & MX-53 Grapple Pendulum).
use glam::Vec3;

#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]
pub enum TraversalState{
    #[default]
    Walk,
    Sprint,
    Crouch,
    Jump,
    DoubleJump,
    WallMantle,
    ParagliderGlide,
    GrappleSwing,
    Swim,
    Dive,
    IceSlide,
    UpdraftRise,
    LadderClimb,
    SandSurf,
    ZeroGDrift,
    MicroLeap,
}

impl TraversalState{
    pub const COUNT:usize=16;
    pub fn label(self)->&'static str{
        match self{
            Self::Walk=>"Walk",Self::Sprint=>"Sprint",Self::Crouch=>"Crouch",Self::Jump=>"Jump",
            Self::DoubleJump=>"Air Vault",Self::WallMantle=>"Wall Mantle",Self::ParagliderGlide=>"Paraglider",
            Self::GrappleSwing=>"Grapple Pendulum",Self::Swim=>"Swim",Self::Dive=>"Dive",
            Self::IceSlide=>"Ice Slide",Self::UpdraftRise=>"Thermal Updraft",Self::LadderClimb=>"Climb",
            Self::SandSurf=>"Dune Glide",Self::ZeroGDrift=>"Zero-G Drift",Self::MicroLeap=>"Scale Leap",
        }
    }
}

/// MX-52 — Paraglider aerodynamic sink-rate clamp & gentle forward lift in air currents.
pub fn apply_paraglider(vel:Vec3,forward:Vec3,updraft:f32,dt:f32)->Vec3{
    let target_sink=-2.2+updraft;
    let vy=vel.y.max(target_sink)+(target_sink-vel.y)*(dt*2.4).min(1.0);
    let horiz=Vec3::new(vel.x,0.,vel.z)+Vec3::new(forward.x,0.,forward.z).normalize_or_zero()*(dt*5.5);
    let h=horiz.clamp_length_max(11.0);
    Vec3::new(h.x,vy,h.z)
}

/// MX-53 — Hooke + pendulum radial restraint force when reeling/swinging on a grapple anchor.
pub fn grapple_step(pos:Vec3,vel:Vec3,anchor:Vec3,rope_len:f32,gravity:f32,dt:f32)->(Vec3,Vec3){
    let mut v=vel+Vec3::NEG_Y*(gravity*dt);
    let mut p=pos+v*dt;
    let delta=p-anchor;
    let dist=delta.length();
    if dist>rope_len&&dist>1e-4{
        let n=delta/dist;
        p=anchor+n*rope_len;
        let radial=v.dot(n);
        if radial>0.0{v-=n*(radial*1.02);}
        v*=0.996;
    }
    (p,v)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn glider_and_grapple_stay_bounded(){
        let v=apply_paraglider(Vec3::new(0.,-18.,0.),Vec3::NEG_Z,0.5,1./60.);
        assert!(v.y>-18.0);
        let anchor=Vec3::new(0.,12.,0.);
        let mut p=Vec3::new(4.,6.,0.);
        let mut vel=Vec3::new(2.,0.,0.);
        for _ in 0..180{
            (p,vel)=grapple_step(p,vel,anchor,8.0,9.81,1./60.);
            assert!(p.distance(anchor)<=8.01,"rope stretched beyond limit");
        }
    }
}
