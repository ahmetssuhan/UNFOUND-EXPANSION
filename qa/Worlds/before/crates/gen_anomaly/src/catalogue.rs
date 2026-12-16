use gen_core::*;
use serde::Deserialize;

#[derive(Debug,Clone,Copy,PartialEq,Eq,Deserialize)]
pub enum Intensity{
    Subtle,
    Noticeable,
    Intense,
}

#[derive(Debug,Clone,Deserialize)]
pub struct AnomalyDef{
    pub id:u16,
    pub name:String,
    pub category:String,
    pub intensity:Intensity,
    pub leak_ok:bool,
    pub incompatible:Vec<u16>,
    pub effect:String,
}

#[derive(Debug,Deserialize)]
struct AnomaliesFile{
    #[allow(dead_code)]
    version:u32,
    anomalies:Vec<AnomalyDef>,
}

pub struct AnomalyCatalog{
    pub defs:Vec<AnomalyDef>,
}
impl AnomalyCatalog{
    pub fn global()->&'static Self{
        static CACHE:std::sync::OnceLock<AnomalyCatalog>=std::sync::OnceLock::new();
        CACHE.get_or_init(||{
            let mut f:AnomaliesFile=ron::from_str(include_str!("../../../assets/data/anomalies.ron")).expect("anomalies.ron");
            let f2:AnomaliesFile=ron::from_str(include_str!("../../../assets/data/anomalies_exp2.ron")).expect("anomalies_exp2.ron");
            f.anomalies.extend(f2.anomalies);
            Self{defs:f.anomalies}
        })
    }
    pub fn get(&self,id:u16)->Option<&AnomalyDef>{
        if id==0{return None;}
        self.defs.get((id as usize).saturating_sub(1))
    }
}

/// X15.5 — Select world anomaly IDs honoring compatibility and max 2 Intense anomalies.
pub fn select_world_anomalies(g:&Genome)->Vec<u16>{
    if matches!(g.kind,Kind::Home|Kind::Parallel|Kind::Check|Kind::Test){return vec![];}
    let cat=AnomalyCatalog::global();
    let mut candidates=if !g.world_anomalies.is_empty(){
        g.world_anomalies.clone()
    }else if g.anomaly==0&&g.strange<0.22{
        return vec![];
    }else{
        let mut r=Rng::new(child(g.id,Label::Anomaly,0xA10));
        let count=(if g.anomaly>0{1}else{0}+if g.strange>0.4{r.index(3) as usize}else{r.index(2) as usize}).clamp(0,4);
        let mut out=Vec::with_capacity(count);
        for _ in 0..count*4{
            if out.len()>=count{break;}
            let id=(1+r.index(cat.defs.len() as u32)) as u16;
            // Room Zero empty wardrobe callback (#88) and screen (#157) are rare (1 in 200).
            if matches!(id,88|157)&&!r.chance(0.05){continue;}
            if !out.contains(&id){out.push(id);}
        }
        out
    };
    let mut picked=Vec::new();
    let mut intense=0usize;
    for id in candidates.drain(..){
        let Some(def)=cat.get(id) else{continue;};
        if def.intensity==Intensity::Intense&&intense>=2{continue;}
        let conflict=picked.iter().any(|&p|{
            def.incompatible.contains(&p)||cat.get(p).is_some_and(|pd|pd.incompatible.contains(&id))
        });
        if conflict{continue;}
        if def.intensity==Intensity::Intense{intense+=1;}
        picked.push(id);
        if picked.len()>=4{break;}
    }
    picked
}
