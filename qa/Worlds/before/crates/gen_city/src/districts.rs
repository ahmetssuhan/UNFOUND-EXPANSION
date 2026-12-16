//! X11.2 Voronoi city districts, 64 building archetypes, and MX-14 anti-monotony rule.
use super::*;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone,Debug,Deserialize)]
pub struct Archetype{
    pub id:u8,
    pub name:String,
    pub floors_min:u8,
    pub floors_max:u8,
    pub floor_h:f32,
    pub roof:u8,
    pub win:u8,
    pub door:u8,
    pub mat:u8,
    pub trim:u8,
    pub roof_mat:u8,
    pub enterable:bool,
    pub twisted:bool,
    pub overhang:f32,
    pub style_ov:Option<u8>,
}
#[derive(Clone,Debug,Deserialize)]
struct ArchetypesFile{
    #[allow(dead_code)]
    version:u32,
    archetypes:Vec<Archetype>,
}
pub struct ArchetypeCatalog{
    pub defs:Vec<Archetype>,
}
impl ArchetypeCatalog{
    pub fn global()->&'static Self{
        static CACHE:std::sync::OnceLock<ArchetypeCatalog>=std::sync::OnceLock::new();
        CACHE.get_or_init(||{
            let mut f:ArchetypesFile=ron::from_str(include_str!("../../../assets/data/archetypes.ron")).expect("archetypes.ron");
            let f2:ArchetypesFile=ron::from_str(include_str!("../../../assets/data/archetypes_exp2.ron")).expect("archetypes_exp2.ron");
            f.archetypes.extend(f2.archetypes);
            Self{defs:f.archetypes}
        })
    }
    pub fn get(&self,id:u8)->&Archetype{
        let idx=(id as usize)%self.defs.len();
        &self.defs[idx]
    }
}

#[derive(Clone,Copy,Debug)]
pub struct LotSample{
    pub arch_id:u8,
    pub floors:u8,
    pub height_m:f32,
    pub mat:u8,
    pub district:u8,
}

/// Deterministic Voronoi district ID (0..15) for world chunk coordinate `c`.
pub fn district_at(world_seed:u64,cx:i64,cz:i64)->u8{
    let cell_m=3.0f32; // ~96m district cells (3 chunks across)
    let px=cx as f32/cell_m;let pz=cz as f32/cell_m;
    let bx=px.floor() as i64;let bz=pz.floor() as i64;
    let mut best_d=9e9f32;let mut best_id=0u8;
    for dx in -1..=1{for dz in -1..=1{
        let ix=bx+dx;let iz=bz+dz;
        let h=hash2(world_seed^0xd157,ix,iz);
        let jx=ix as f32+0.15+0.7*u01(h);
        let jz=iz as f32+0.15+0.7*u01(mix(h));
        let dd=(px-jx)*(px-jx)+(pz-jz)*(pz-jz);
        if dd<best_d{best_d=dd;best_id=((mix(h^31)>>12)%15) as u8;}
    }}
    best_id
}

fn district_pool(family:u8,district:u8)->&'static [u8]{
    if matches!(family,129..=152){
        return crate::megacity::pe_city_pool(family,district);
    }
    match family{
        3|27|98|99|131|141=>match district%4{
            0=>&[12,20,21,22,23,50,53,60,63,73,74,75,110,111],
            1=>&[16,18,19,24,50,51,52,53,74,76,112],
            2=>&[3,5,12,13,20,21,47,48,73,75],
            _=>&[16,21,22,23,50,52,53,54,60,110,111],
        },
        4=>&[11,40,41,44,46,54,55,2,6,38],
        5|71=>&[1,13,17,18,24,27,31,40,42,43,45,56,57],
        74|89|95|112|117|120|127=>&[64,65,66,68,69,71,89,90,95,97,104,115,117],
        _=>match district%6{
            0=>&[0,1,2,4,6,7,8,9,16,17,65,81,85],
            1=>&[3,5,18,19,20,21,22,23,24,26,77,78,88],
            2=>&[11,40,41,42,43,44,45,46,47,48,49,87],
            3=>&[24,25,26,27,29,32,33,34,35,36,37,39,98],
            4=>&[10,14,15,16,17,28,30,31,38,79,83,109],
            _=>&[0,4,16,21,34,50,51,52,56,58,59,61,62,63,123,125],
        },
    }
}

fn raw_lot(family:u8,world_seed:u64,cx:i64,cz:i64,slot:u64,scale:f32)->LotSample{
    let cat=ArchetypeCatalog::global();
    let dist=district_at(world_seed,cx,cz);
    let pool=district_pool(family,dist);
    let h=hash3(world_seed^0xab12,cx*2+(slot as i64&1),cz*2+((slot as i64>>1)&1),slot as i64);
    let mut r=Rng::new(h);
    let arch_id=*pool.get(r.index(pool.len() as u32) as usize).unwrap_or(&16);
    let a=cat.get(arch_id);
    let floors=r.range(a.floors_min as f32,a.floors_max as f32+0.99).floor() as u8;
    let height_m=(floors.max(1) as f32)*a.floor_h*scale.clamp(0.75,1.4);
    LotSample{arch_id,floors,height_m,mat:a.mat,district:dist}
}

/// MX-14 Anti-Monotony Neighbour Rule: penalizes matching archetype, height (<2m), or facade material.
pub fn choose_lot_archetype(g:&Genome,cx:i64,cz:i64,slot:u64)->LotSample{
    let cat=ArchetypeCatalog::global();
    let dist=district_at(g.id,cx,cz);
    let pool=district_pool(g.family,dist);
    // Neighboring lots within same & adjacent crossroad corners.
    let mut neighbors=[LotSample{arch_id:0,floors:3,height_m:10.,mat:33,district:dist};4];
    let mut nc=0usize;
    for s in 0..4u64{
        if s!=slot{neighbors[nc]=raw_lot(g.family,g.id,cx,cz,s,g.scale);nc+=1;}
    }
    neighbors[nc]=raw_lot(g.family,g.id,cx-1,cz,slot,g.scale);
    let mut r=Rng::new(hash3(g.id^0x77c0,cx,cz,slot as i64));
    let mut best=raw_lot(g.family,g.id,cx,cz,slot,g.scale);
    let mut best_score=-99.0f32;
    for attempt in 0..5u64{
        let cand_id=if attempt==0{best.arch_id}else{pool[(r.index(pool.len() as u32)) as usize]};
        let a=cat.get(cand_id);
        let floors=r.range(a.floors_min as f32,a.floors_max as f32+0.99).floor() as u8;
        let h=(floors.max(1) as f32)*a.floor_h*g.scale.clamp(0.75,1.4);
        let mut penalty=0.0f32;
        for nb in &neighbors{
            if nb.arch_id==cand_id{penalty+=1.2;}
            if (nb.height_m-h).abs()<2.0{penalty+=0.6;}
            if nb.mat==a.mat{penalty+=0.7;}
        }
        let score=(-penalty/0.6).exp()+r.f()*0.35;
        if score>best_score{
            best_score=score;
            best=LotSample{arch_id:cand_id,floors,height_m:h,mat:a.mat,district:dist};
        }
    }
    best
}

/// MX-14 Variety score V over a city sample window (target V >= 0.65).
pub fn city_variety_score(samples:&[LotSample])->f32{
    if samples.len()<2{return 1.0;}
    let n=samples.len() as f32;
    let entropy=|counts:&BTreeMap<u32,usize>,denom_min:usize|->f32{
        let k=counts.len().max(denom_min).max(2) as f32;
        let mut h=0.0f32;
        for &c in counts.values(){
            let p=c as f32/n;
            if p>0.{h-=p*p.ln();}
        }
        (h/k.ln()).clamp(0.,1.)
    };
    let mut archs=BTreeMap::new();
    let mut bins=BTreeMap::new();
    let mut mats=BTreeMap::new();
    for s in samples{
        *archs.entry(s.arch_id as u32).or_insert(0)+=1;
        *bins.entry((s.height_m/4.0).floor() as u32).or_insert(0)+=1;
        *mats.entry(s.mat as u32).or_insert(0)+=1;
    }
    0.4*entropy(&archs,8)+0.3*entropy(&bins,6)+0.3*entropy(&mats,6)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn sixty_four_archetypes_and_city_variety(){
        assert_eq!(ArchetypeCatalog::global().defs.len(),128);
        let c=Catalog::default();
        for seed in [161644u64,262644,987654]{
            let mut g=c.showcase(6,seed);
            g.kind=Kind::Urban;
            let mut samples=Vec::new();
            let mut distinct=std::collections::BTreeSet::new();
            // Sample ~1 km^2 city grid (32x32 chunks -> sample 6x6 chunks around spawn across districts).
            for cx in -3..=3i64{for cz in -3..=3i64{
                for slot in 0..4u64{
                    let s=choose_lot_archetype(&g,cx,cz,slot);
                    distinct.insert(s.arch_id);
                    samples.push(s);
                }
            }}
            let v=city_variety_score(&samples);
            assert!(distinct.len()>=24,"Seed {seed} only produced {} archetypes",distinct.len());
            assert!(v>=0.65,"Seed {seed} variety score {v:.3} < 0.65");
        }
    }
}
