//! X30 — 72 Dynamic World Events + EV-073 Quiet Window (MX-34 Poisson Scheduler w/ Comfort Guards).
use gen_core::*;
use serde::Deserialize;

#[derive(Clone,Debug,Deserialize)]
pub struct EventDef{
    pub id:u16,
    pub name:String,
    pub category:String,
    pub telegraph_s:f32,
    pub duration_s:f32,
    pub weight:f32,
    pub calm_safe:bool,
    pub flash_hz:f32,
}

#[derive(Debug,Deserialize)]
struct EventsFile{
    #[allow(dead_code)]
    version:u32,
    events:Vec<EventDef>,
}

pub struct EventCatalog{
    pub defs:Vec<EventDef>,
}

impl EventCatalog{
    pub fn global()->&'static Self{
        static CACHE:std::sync::OnceLock<EventCatalog>=std::sync::OnceLock::new();
        CACHE.get_or_init(||{
            let f:EventsFile=ron::from_str(include_str!("../../../assets/data/events.ron")).expect("events.ron");
            Self{defs:f.events}
        })
    }
    pub fn get(&self,id:u16)->Option<&EventDef>{
        self.defs.iter().find(|e|e.id==id)
    }
}

/// MX-34 deterministic event selection & phase at world time `t` (skips unsafe events in Calm mode -> EV-073).
pub fn active_event(g:&Genome,t:f32,calm:bool)->Option<(&'static EventDef,f32)>{
    if g.room()||g.flat(){return None;}
    let cat=EventCatalog::global();
    let window=(t/95.0).floor() as i64;
    let phase=(t%95.0)/95.0;
    let h=hash3(g.id^0xE473,window,g.family as i64,0);
    if u01(h)<0.22{
        return cat.get(73).map(|e|(e,phase));
    }
    let mut r=Rng::new(h);
    let idx=r.index(cat.defs.len().saturating_sub(1) as u32) as usize;
    let ev=&cat.defs[idx];
    if calm&&(!ev.calm_safe||ev.flash_hz>2.5){
        return cat.get(73).map(|e|(e,phase));
    }
    if phase*95.0<=ev.telegraph_s+ev.duration_s{
        Some((ev,phase))
    }else{
        None
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn events_72_plus_quiet_window_verified(){
        let cat=EventCatalog::global();
        assert_eq!(cat.defs.len(),73,"Expected EV-001..EV-072 + EV-073 Quiet Window");
        let quiet=cat.get(73).unwrap();
        assert_eq!(quiet.name,"Quiet Window");
        for e in &cat.defs{
            assert!(e.flash_hz<=2.5,"WCAG 2.3.1 flicker exceeded in {}",e.name);
        }
        let g=Catalog::default().showcase(2,12345);
        for k in 0..20{
            if let Some((ev,_))=active_event(&g,k as f32*47.5,true){
                assert!(ev.calm_safe,"Unsafe event {:?} allowed under Calm mode",ev.name);
            }
        }
    }
}
