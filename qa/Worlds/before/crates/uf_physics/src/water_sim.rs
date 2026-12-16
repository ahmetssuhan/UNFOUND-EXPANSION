//! X32 — Gerstner Ocean Swells, Buoyancy (MX-40) & 2D Heightfield Ripple Simulation (MX-39).
use glam::{Vec2,Vec3};

/// MX-37 / MX-40 — Exact multi-component Gerstner vertical wave surface shared by GPU & CPU buoyancy.
pub fn gerstner_height(base_y:f32,x:f32,z:f32,t:f32,swell:f32)->f32{
    let w1=(x*0.28+z*0.14+t*1.65).sin()*0.18;
    let w2=(x*0.52-z*0.39+t*2.35).sin()*0.09;
    let w3=(x*1.15+z*0.92-t*3.10).sin()*0.04;
    base_y+(w1+w2+w3)*swell
}

/// MX-40 — Archimedes vertical buoyancy & linear drag force for floating bodies.
pub fn buoyancy_accel(body_y:f32,body_vy:f32,water_y:f32,half_h:f32,density_ratio:f32)->f32{
    let bottom=body_y-half_h;
    let submerged=((water_y-bottom)/(2.0*half_h)).clamp(0.0,1.0);
    if submerged<=0.0{return 0.0;}
    let lift=(submerged/density_ratio.max(0.1))*9.81;
    let drag=-body_vy*2.8*submerged;
    lift+drag
}

/// MX-39 — 32x32 2D shallow heightfield ripple / splash grid around the player.
pub struct RippleGrid{
    pub cur:[f32;1024],
    pub prev:[f32;1024],
}

impl Default for RippleGrid{
    fn default()->Self{Self{cur:[0.0;1024],prev:[0.0;1024]}}
}

impl RippleGrid{
    pub fn disturb(&mut self,gx:usize,gz:usize,strength:f32){
        if gx<32&&gz<32{
            self.cur[gz*32+gx]=(self.cur[gz*32+gx]+strength).clamp(-0.6,0.6);
        }
    }
    pub fn step(&mut self,dt:f32){
        let c=(dt*18.0).clamp(0.05,0.45);
        let damp=0.975f32;
        let mut next=[0.0f32;1024];
        for z in 1..31{
            for x in 1..31{
                let i=z*32+x;
                let lap=self.cur[i-1]+self.cur[i+1]+self.cur[i-32]+self.cur[i+32]-4.0*self.cur[i];
                next[i]=(2.0*self.cur[i]-self.prev[i]+c*lap)*damp;
            }
        }
        self.prev=self.cur;
        self.cur=next;
    }
    pub fn sample(&self,p:Vec2)->f32{
        let gx=(p.x.rem_euclid(32.0) as usize).min(31);
        let gz=(p.y.rem_euclid(32.0) as usize).min(31);
        self.cur[gz*32+gx]
    }
}

pub fn surface_normal(base_y:f32,x:f32,z:f32,t:f32,swell:f32)->Vec3{
    let dx=gerstner_height(base_y,x-0.25,z,t,swell)-gerstner_height(base_y,x+0.25,z,t,swell);
    let dz=gerstner_height(base_y,x,z-0.25,t,swell)-gerstner_height(base_y,x,z+0.25,t,swell);
    Vec3::new(dx*2.0,1.0,dz*2.0).normalize()
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn ripple_grid_and_buoyancy_stable(){
        let mut g=RippleGrid::default();
        g.disturb(16,16,0.4);
        for _ in 0..120{g.step(1.0/60.0);}
        assert!(g.cur.iter().all(|v|v.is_finite()&&v.abs()<=0.6));
        let acc=buoyancy_accel(-0.5,0.0,0.0,0.3,0.5);
        assert!(acc>9.81,"wooden body should float upward, got acc={acc}");
    }
}
