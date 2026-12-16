//! X40 — Room Zero 8-Bar 3/4 Music-Box Leitmotif + MX-55 Markov Generative Adaptive Score.
use uf_core::{child,Label,Rng};

/// Room Zero's 8-bar 3/4 waltz music-box leitmotif in MIDI pitches (24 beats: A minor / F major / C major / E7 resolve).
pub const ROOM_ZERO_LEITMOTIF_MIDI:[u8;24]=[
    69, 72, 76,   76, 74, 72,   69, 71, 72,   74, 72, 69,
    65, 69, 72,   72, 71, 69,   67, 71, 74,   76, 74, 72,
];

/// First-order Markov transition matrix over pentatonic scale degrees (0..5) for MX-55 adaptive score.
const MARKOV_WEIGHTS:[[f32;5];5]=[
    [0.10, 0.35, 0.30, 0.15, 0.10],
    [0.25, 0.10, 0.35, 0.20, 0.10],
    [0.15, 0.25, 0.10, 0.35, 0.15],
    [0.10, 0.20, 0.30, 0.10, 0.30],
    [0.35, 0.15, 0.20, 0.20, 0.10],
];

pub fn midi_to_hz(midi:u8)->f32{
    440.0*2.0_f32.powf((midi as f32-69.0)/12.0)
}

/// Generate a deterministic N-note adaptive bar phrase seeded by world identity & family.
pub fn generate_world_phrase(world_seed:u64,family:u8,len:usize)->Vec<f32>{
    let root_midi=48+(family%12);
    const PENTA:[u8;5]=[0,2,4,7,9];
    let mut r=Rng::new(child(world_seed,Label::Music,family as u64));
    let mut state=(r.index(5)) as usize;
    let mut freqs=Vec::with_capacity(len);
    for _ in 0..len{
        let oct=if r.chance(0.35){12}else{0};
        freqs.push(midi_to_hz(root_midi+PENTA[state]+oct));
        let u=r.f();
        let mut acc=0.0;
        let row=&MARKOV_WEIGHTS[state];
        state=row.iter().enumerate().find(|(_,w)|{acc+=*w;u<=acc}).map_or(0,|v|v.0);
    }
    freqs
}

/// Synthesize one chime/tine sample of Room Zero's 3/4 music box at time `t` seconds.
pub fn sample_music_box(t:f32)->f32{
    let beat_dur=0.625f32;
    let step=(t/beat_dur) as usize;
    let local=t%beat_dur;
    let midi=ROOM_ZERO_LEITMOTIF_MIDI[step%ROOM_ZERO_LEITMOTIF_MIDI.len()];
    let f=midi_to_hz(midi);
    let env=(-local*5.5).exp()*(local*90.0).min(1.0);
    let tone=(local*f*std::f32::consts::TAU).sin()+0.22*(local*f*2.0*std::f32::consts::TAU).sin();
    tone*env*0.25
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn leitmotif_and_markov_valid(){
        assert_eq!(ROOM_ZERO_LEITMOTIF_MIDI.len(),24);
        let p1=generate_world_phrase(161644,129,16);
        let p2=generate_world_phrase(161644,129,16);
        assert_eq!(p1,p2);
        assert!(p1.iter().all(|f|f.is_finite()&&*f>80.&&*f<2000.));
        let peak=(0..100).map(|i|sample_music_box(0.01+i as f32*0.0004).abs()).fold(0.0f32,f32::max);
        assert!(peak>0.15,"expected nonzero chime amplitude, got {peak}");
    }
}
