use crate::*;

/// X21 — Unified plan describing a composed world before voxel/mesh instantiation.
#[derive(Debug,Clone)]
pub struct WorldPlan{
    pub family:u8,
    pub kind:Kind,
    pub primary_style:u8,
    pub secondary_styles:[u8;2],
    pub zone_scale:f32,
    pub style_transition:u8,
    pub light_recipe:u8,
    pub wetness:f32,
    pub messiness:f32,
    pub wealth:f32,
    pub leakiness:f32,
    pub portal_transition:u8,
    pub flat_kind:u8,
    pub world_anomalies:Vec<u16>,
}

impl WorldPlan{
    pub fn from_genome(g:&Genome)->Self{
        Self{
            family:g.family,kind:g.kind,primary_style:g.style,secondary_styles:g.secondary_styles,
            zone_scale:g.zone_scale,style_transition:g.style_transition,light_recipe:g.light_recipe,
            wetness:g.wetness,messiness:g.messiness,wealth:g.wealth,leakiness:g.leakiness,
            portal_transition:g.portal_transition,flat_kind:g.flat_kind,world_anomalies:g.world_anomalies.clone(),
        }
    }
}

/// MX-29 Sequence Variety Score S over the last 8 worlds with exponential recency decay.
pub fn sequence_variety_score(candidate:&Genome,recent:&[Summary])->f32{
    if recent.is_empty(){return 1.0;}
    let sum_cand=candidate.summary();
    let mut num=0.0f32;
    let mut den=0.0f32;
    for (k,prev) in recent.iter().rev().take(8).enumerate(){
        let w=0.72_f32.powi(k as i32);
        num+=w*sum_cand.distance(*prev);
        den+=w;
    }
    if den>0.{num/den}else{1.0}
}

impl Catalog{
    /// Compose the next world after `parent` through `gate` using MX-29 4-candidate variety selection.
    pub fn compose_next(&self,parent:&Genome,gate:u64,hop:usize,recent:&[Summary])->(Genome,f32){
        let id=uf_core::world_id_for_threshold(uf_core::WorldId(parent.id),gate).0;
        let h=hop as f32;
        let s=(0.15+0.6*(1.-(-h/6.).exp())+0.15*(h*0.9).sin()+0.1*signed(mix(id))).clamp(0.,1.);
        let mut rng=Rng::new(child(id,Label::Genome,0));
        let mut weights=Vec::with_capacity(self.families.len());
        for f in &self.families{
            let seen=recent.iter().rev().take(64).position(|v|v.family==f.id);
            let intro=self.intro_tour&&hop<=8;
            let pe=matches!(f.id,129..=176);
            let eligible=if parent.kind==Kind::Parallel{f.strange<=0.40&&f.id!=7}
                else if intro{(f.id<=9||f.strange<=0.35)&&f.id!=7&&seen.is_none()}
                else{(self.extra_families||f.id<=9)&&f.id!=parent.family&&(hop>=3||!pe)};
            let novelty=seen.map_or(2.2,|k|(1.-0.85_f64.powi(k as i32+1))*0.35);
            let fit=(-((f.strange as f64-s as f64)/0.55).powi(2)).exp();
            let pe_freq=if pe&&seen.is_some(){0.45}else if pe{0.62}else{1.0};
            let gentle=if parent.kind==Kind::Parallel&&f.strange<=0.30{2.5}else{1.};
            weights.push(if eligible{f.weight*novelty*fit*gentle*pe_freq}else{0.});
        }
        if weights.iter().sum::<f64>()<=0.{weights[if parent.family==2{0}else{1}]=1.;}
        let choice=uf_core::Choice::new(&weights);
        let prev_sum=parent.summary();
        let mut candidates:Vec<(Genome,f32,f32)>=Vec::with_capacity(9);
        for attempt in 0..9u64{
            let f=choice.draw(&mut rng) as u8+1;
            let mut g=self.sample(f,id,s,attempt);
            if hop<=8{g.style=self.families[f as usize-1].style;g.splice=0;}
            if hop<=2{g.anomaly=0;}
            let min_recent=recent.iter().rev().take(64).map(|a|g.summary().distance(*a)).fold(1.,f32::min);
            let d_prev=g.summary().distance(prev_sum);
            let var_s=sequence_variety_score(&g,recent);
            candidates.push((g,var_s,min_recent.min(d_prev)));
            if attempt>=3&&candidates.iter().any(|(_,vs,dp)|*vs>=0.45&&*dp>0.25){
                break;
            }
        }
        // Filter candidates strictly keeping d_prev > 0.25 first, then maximize MX-29 S.
        candidates.sort_by(|a,b|{
            let ok_a=a.2>0.25;
            let ok_b=b.2>0.25;
            ok_b.cmp(&ok_a).then_with(||b.1.total_cmp(&a.1))
        });
        let pick_idx=if candidates.len()>1&&rng.chance(0.20)&&candidates[1].2>0.25&&candidates[1].1>=0.45{1}else{0};
        let (chosen,score,_)=candidates.swap_remove(pick_idx);
        (chosen,score)
    }
    /// Preview `count` deterministic future worlds for the Composer preview panel (F8).
    pub fn preview_sequence(&self,seed:u64,count:usize)->Vec<(Genome,f32)>{
        let mut cur=self.parallel(seed);
        let mut recent=vec![cur.summary()];
        let mut out=Vec::with_capacity(count);
        for hop in 1..=count{
            let (next,score)=self.compose_next(&cur,mix(cur.id^(hop as u64)),hop,&recent);
            recent.push(next.summary());
            if recent.len()>64{recent.remove(0);}
            cur=next.clone();
            out.push((next,score));
        }
        out
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn mx29_thousand_world_variety(){
        let c=Catalog::default();
        let mut cur=c.parallel(2026);
        let mut recent=vec![cur.summary()];
        let mut above=0usize;
        for hop in 1..=1000{
            let (next,score)=c.compose_next(&cur,mix(cur.id^(hop as u64)),hop,&recent);
            if score>=0.45{above+=1;}
            assert!(next.summary().distance(cur.summary())>0.25,"hop {hop} too similar");
            recent.push(next.summary());
            if recent.len()>64{recent.remove(0);}
            cur=next;
        }
        let pct=above as f32/10.0;
        assert!(above>=950,"only {above}/1000 ({pct:.1}%) had S >= 0.45");
    }
}
