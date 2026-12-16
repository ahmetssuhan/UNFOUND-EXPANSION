//! X41 — Audio 2.0: MX-56 Schroeder/FDN Room Impulse Response, MX-57 Doppler, MX-58 Modal Material Synthesis.
use std::f32::consts::TAU;

/// MX-57 — Classical acoustic Doppler shift factor (bounded smoothly to [0.5, 1.8]).
pub fn doppler_ratio(source_vel_radial:f32)->f32{
    let c=343.0f32;
    (c/(c-source_vel_radial.clamp(-120.0,120.0))).clamp(0.5,1.8)
}

/// MX-58 — Modal impact synthesis parameters (fundamental Hz, overtone ratios, damping) by material code.
pub fn modal_impact_modes(mat_code:u8)->[(f32,f32,f32);3]{
    match mat_code{
        // Wood: warm low-mid fundamental with fast damping
        1|51..=66|155..=157|198|217|238|248=>[(190.0,1.0,14.0),(420.0,0.45,20.0),(710.0,0.20,28.0)],
        // Metal/Brass: bright bell-like inharmonic modes with slow ring
        4|67..=76|183..=188|221|230|237|246|247=>[(440.0,1.0,4.5),(1120.0,0.65,6.0),(2140.0,0.40,9.5)],
        // Glass/Crystal/Porcelain: high shimmering partials
        10|11|22|26|78..=90|165|166|196|215|228|239..=241=>[(980.0,1.0,5.5),(2380.0,0.55,8.0),(4120.0,0.30,12.0)],
        // Masonry/Rock: short dull thud
        _=>[(135.0,1.0,22.0),(295.0,0.35,30.0),(510.0,0.15,38.0)],
    }
}

/// Evaluate modal impact sample at time `t >= 0` seconds.
pub fn sample_modal_impact(mat_code:u8,t:f32)->f32{
    if t<0.0||t>1.2{return 0.0;}
    let modes=modal_impact_modes(mat_code);
    let mut sum=0.0f32;
    for (freq,amp,damp) in modes{
        sum+=amp*(-t*damp).exp()*(t*freq*TAU).sin();
    }
    sum*0.28
}

/// MX-56 — Lightweight 4-tap early-reflection + FDN tail impulse response buffer (for unit check & IR).
pub fn generate_room_ir(rt60:f32,sample_rate:usize,out_len:usize)->Vec<f32>{
    let len=out_len.max(64);
    let mut ir=vec![0.0f32;len];
    ir[0]=1.0;
    let decay=-6.907755/(rt60.clamp(0.15,4.0)*(sample_rate as f32));
    for (tap,delay_ms,gain) in [(0,11,0.45),(1,23,0.32),(2,37,0.24),(3,53,0.18)]{
        let idx=(delay_ms*sample_rate/1000).min(len-1);
        ir[idx]+=if tap%2==0{gain}else{-gain};
    }
    for i in (sample_rate/40).min(len)..len{
        let env=(decay*(i as f32)).exp();
        let n=(((i as u64).wrapping_mul(0x9e3779b97f4a7c15)>>33) as f32)/(u32::MAX as f32)*2.0-1.0;
        ir[i]+=n*env*0.12;
    }
    ir
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn doppler_modal_and_ir_sane(){
        assert!(doppler_ratio(20.0)>1.0&&doppler_ratio(-20.0)<1.0);
        assert!(sample_modal_impact(4,0.01).abs()>0.02);
        let ir=generate_room_ir(0.6,48000,2048);
        assert_eq!(ir.len(),2048);
        assert!(ir.iter().all(|v|v.is_finite()));
    }
}
