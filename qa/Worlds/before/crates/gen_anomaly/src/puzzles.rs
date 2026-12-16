//! X38 / MX-54 — 24 Non-Verbal Environmental Puzzles (PZ-01..PZ-24), Acoustic/Mirror/Scale Solver.
#[derive(Clone,Copy,Debug)]
pub struct PuzzleDef{
    pub id:u8,
    pub name:&'static str,
    pub kind:&'static str,
    pub tolerance:f32,
}

pub const PUZZLES:[PuzzleDef;24]=[
    PuzzleDef{id:1,  name:"Mirror Sun-Beam Align",       kind:"Optical",   tolerance:0.15},
    PuzzleDef{id:2,  name:"Pentatonic Bell Chime",       kind:"Acoustic",  tolerance:0.20},
    PuzzleDef{id:3,  name:"Brass Sundial Noon Shadow",   kind:"Solar",     tolerance:0.12},
    PuzzleDef{id:4,  name:"Dual-Weight Marble Pedestal", kind:"Weight",    tolerance:0.25},
    PuzzleDef{id:5,  name:"Origami Fold Sequence",       kind:"Form",      tolerance:0.18},
    PuzzleDef{id:6,  name:"Tidepool Sluice Gate",        kind:"Water",     tolerance:0.15},
    PuzzleDef{id:7,  name:"Prism Three-Color Merge",     kind:"Optical",   tolerance:0.14},
    PuzzleDef{id:8,  name:"Standing Stone Phase Match",  kind:"Acoustic",  tolerance:0.22},
    PuzzleDef{id:9,  name:"Lantern Row Extinguish/Light",kind:"Pattern",   tolerance:0.20},
    PuzzleDef{id:10, name:"Magnetic Shard Polarity",     kind:"Magnetic",  tolerance:0.16},
    PuzzleDef{id:11, name:"Bridge Plank Counterweight",  kind:"Weight",    tolerance:0.24},
    PuzzleDef{id:12, name:"Radio Frequency Resonance",   kind:"Acoustic",  tolerance:0.08},
    PuzzleDef{id:13, name:"Gearbox Escapement Timing",   kind:"Clockwork", tolerance:0.18},
    PuzzleDef{id:14, name:"Shadow Silhouette Align",     kind:"Optical",   tolerance:0.15},
    PuzzleDef{id:15, name:"Raindrop Ripple Harmonic",    kind:"Water",     tolerance:0.20},
    PuzzleDef{id:16, name:"Starlight Map Mirror",        kind:"Celestial", tolerance:0.15},
    PuzzleDef{id:17, name:"Echo Canyon Call-Response",   kind:"Acoustic",  tolerance:0.22},
    PuzzleDef{id:18, name:"Compass Needle Null",         kind:"Magnetic",  tolerance:0.12},
    PuzzleDef{id:19, name:"Brass Pipe Pressure Valve",   kind:"Pneumatic", tolerance:0.18},
    PuzzleDef{id:20, name:"Stained Glass Palette Order", kind:"Optical",   tolerance:0.15},
    PuzzleDef{id:21, name:"Botanical Bloom Sun-Track",   kind:"Solar",     tolerance:0.20},
    PuzzleDef{id:22, name:"Wind-Organ Chord Lock",       kind:"Acoustic",  tolerance:0.16},
    PuzzleDef{id:23, name:"Chalk Mandala Closure",       kind:"Pattern",   tolerance:0.35},
    PuzzleDef{id:24, name:"Threshold Lens Focus",        kind:"Optical",   tolerance:0.10},
];

/// Evaluate whether a normalized interactive input phase `0..1` satisfies puzzle `id` around seeded target `target`.
pub fn solve_step(puzzle_id:u8,target:f32,input:f32)->bool{
    let def=&PUZZLES[(puzzle_id.saturating_sub(1) as usize)%PUZZLES.len()];
    let diff=((input-target).rem_euclid(1.0)).min((target-input).rem_euclid(1.0));
    diff<=def.tolerance
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn twenty_four_puzzles_solvable(){
        assert_eq!(PUZZLES.len(),24);
        for p in &PUZZLES{
            assert!(solve_step(p.id,0.5,0.52),"PZ-{:02} failed near target",p.id);
        }
    }
}
