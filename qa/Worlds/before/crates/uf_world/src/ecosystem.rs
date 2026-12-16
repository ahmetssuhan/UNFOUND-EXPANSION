//! X29 — Living Ecosystems (MX-32 Lotka–Volterra succession + time jump & MX-33 World Memory decay).
#[derive(Clone,Copy,Debug)]
pub struct EcoState{
    pub pioneer_flora:f32,
    pub climax_canopy:f32,
    pub herbivore:f32,
    pub sky_grazers:f32,
    pub water_clarity:f32,
    pub decay_moss:f32,
}

impl Default for EcoState{
    fn default()->Self{
        Self{pioneer_flora:0.55,climax_canopy:0.35,herbivore:0.30,sky_grazers:0.15,water_clarity:0.85,decay_moss:0.0}
    }
}

/// MX-32 — 4-species coupled ecological succession stepped smoothly with bounded RK2/Euler damping.
pub fn step_succession(mut s:EcoState,dt_years:f32)->EcoState{
    let steps=(dt_years.abs()/0.25).ceil().clamp(1.0,120.0) as usize;
    let h=dt_years/(steps as f32);
    for _ in 0..steps{
        let dp=(0.45*s.pioneer_flora*(1.0-s.pioneer_flora-0.55*s.climax_canopy)-0.25*s.herbivore*s.pioneer_flora)*h;
        let dc=(0.28*s.climax_canopy*(1.0-s.climax_canopy)+0.16*s.pioneer_flora*(1.0-s.climax_canopy)-0.08*s.climax_canopy)*h;
        let dh=(0.35*s.herbivore*(s.pioneer_flora+0.4*s.climax_canopy)-0.22*s.herbivore-0.12*s.sky_grazers*s.herbivore)*h;
        let ds=(0.24*s.sky_grazers*s.herbivore-0.14*s.sky_grazers)*h;
        s.pioneer_flora=(s.pioneer_flora+dp).clamp(0.05,1.0);
        s.climax_canopy=(s.climax_canopy+dc).clamp(0.05,1.0);
        s.herbivore=(s.herbivore+dh).clamp(0.02,1.0);
        s.sky_grazers=(s.sky_grazers+ds).clamp(0.01,1.0);
        s.water_clarity=(0.6+0.35*s.climax_canopy-0.15*s.pioneer_flora).clamp(0.25,1.0);
    }
    s
}

/// MX-33 — Gentle revisit memory shift between hops when player re-visits or uses time-jump tool.
pub fn memory_decay_factor(visits:u32,pinned:bool,hops_away:u32)->f32{
    if pinned{return 0.0;}
    let base=1.0-(-0.08*(hops_away as f32)).exp();
    let anchor=1.0/(1.0+(visits as f32)*0.45);
    (base*anchor).clamp(0.0,0.85)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn lotka_volterra_stays_bounded_50_years(){
        let s=step_succession(EcoState::default(),50.0);
        for v in [s.pioneer_flora,s.climax_canopy,s.herbivore,s.sky_grazers,s.water_clarity]{
            assert!(v.is_finite()&&v>0.0&&v<=1.0,"ecosystem diverged: {v}");
        }
        assert!(memory_decay_factor(3,true,100)==0.0);
        assert!(memory_decay_factor(1,false,40)>0.3);
    }
}
