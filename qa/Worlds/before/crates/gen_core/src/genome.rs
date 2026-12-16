use crate::*;
use serde::{Deserialize,Serialize};

#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
pub enum Kind{Home,Parallel,Pixel,Grove,Urban,Tower,Rooms,Void,Flat,Dune,Cave,Check,Test}
#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct Family{
    pub id:u8,pub name:String,pub kind:Kind,pub strange:f32,pub style:u8,pub sky:u32,pub mist:u32,pub earth:u32,
    pub leaf:u32,pub accent:u32,pub fog:f32,pub weather:u8,pub weight:f64,
}
#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct Catalog{pub version:u32,pub extra_families:bool,pub hybrids:bool,pub anomalies:bool,pub intro_tour:bool,pub families:Vec<Family>}
pub const CATALOG:&str=include_str!("../../../assets/data/families.ron");
pub const CATALOG_EXP2:&str=include_str!("../../../assets/data/families_exp2.ron");
#[derive(Debug,Clone,Deserialize)]
struct Exp2Catalog{pub version:u32,pub families:Vec<Family>}
impl Default for Catalog{
    fn default()->Self{
        let mut c=Self::parse(CATALOG).expect("embedded recipes");
        c.merge_exp2(CATALOG_EXP2).expect("embedded exp2 recipes");
        assert_eq!(c.families.len(),184,"Expected 184 world families");
        c
    }
}
#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct Genome{
    pub id:u64,pub family:u8,pub kind:Kind,pub name:String,pub style:u8,pub sky:u32,pub mist:u32,pub earth:u32,pub leaf:u32,pub accent:u32,pub fog:f32,pub weather:u8,
    pub scale:f32,pub gravity:f32,pub density:f32,pub hue:f32,pub sun:[f32;3],pub wind:f32,pub strange:f32,pub splice:u8,pub anomaly:u8,pub motif:u8,pub time_scale:f32,
    #[serde(default)] pub light_recipe:u8,
    #[serde(default)] pub secondary_styles:[u8;2],
    #[serde(default)] pub zone_scale:f32,
    #[serde(default)] pub style_transition:u8,
    #[serde(default)] pub wetness:f32,
    #[serde(default)] pub messiness:f32,
    #[serde(default)] pub wealth:f32,
    #[serde(default)] pub leakiness:f32,
    #[serde(default)] pub portal_transition:u8,
    #[serde(default)] pub world_anomalies:Vec<u16>,
    #[serde(default)] pub flat_kind:u8,
    #[serde(default)] pub world_key:WorldKey,
    #[serde(default)] pub room_shape:u8,
    #[serde(default)] pub palette_idx:u8,
    #[serde(default)] pub season:u8,
    #[serde(default)] pub window_view:u8,
    #[serde(default)] pub hobby:u8,
    #[serde(default)] pub divergence:f32,
    #[serde(default)] pub hybrid_family:u8,
    #[serde(default)] pub hybrid_mode:u8,
    #[serde(default)] pub populated:bool,
    #[serde(default)] pub megastructure:u8,
    #[serde(default)] pub ecosystem_age:f32,
    #[serde(default)] pub event_kind:u16,
    #[serde(default)] pub scale_tier:i8,
}
#[derive(Debug,Clone,Copy,Serialize,Deserialize)]
pub struct Summary{pub family:u8,pub style:u8,pub kind:Kind,pub hue:f32,pub scale:f32,pub weather:u8,pub density:f32}
impl Summary{
    /// M-30. Categorical and continuous, with circular hue distance.
    pub fn distance(self,b:Self)->f32{
        let hue=(self.hue-b.hue).abs();let hue=2.*hue.min(1.-hue);
        let f=if self.family!=b.family{3.}else{0.};
        let s=if self.style!=b.style{2.}else{0.};
        let d=if self.kind!=b.kind{2.}else{0.};
        let w=if self.weather!=b.weather{0.5}else{0.};
        ((f+s+d+w+1.5*hue*hue+(self.scale-b.scale).powi(2)+(self.density-b.density).powi(2))/11.).sqrt()
    }
}
impl Genome{
    pub fn summary(&self)->Summary{Summary{family:self.family,kind:self.kind,style:self.style,hue:self.hue,scale:self.scale,weather:self.weather,density:self.density}}
    pub fn room(&self)->bool{matches!(self.kind,Kind::Home|Kind::Parallel)}
    pub fn space(&self)->bool{self.kind==Kind::Void}
    pub fn flat(&self)->bool{self.kind==Kind::Flat}
    pub fn volume(&self)->bool{matches!(self.kind,Kind::Void|Kind::Tower)}
    /// The first path is reserved before placing lots, cliffs and roots. Each
    /// world has a different trail. The door at its end faces the arrival point.
    pub fn gate(&self)->Vec3{
        let a=((self.id>>40)&0xfff) as f32/4095.;
        let b=((self.id>>29)&0x7ff) as f32/2047.;
        let sign=if (self.id>>21)&1==0{1.}else{-1.};
        let (dx,z)=match self.kind{
            Kind::Flat=>return vec3(19.6+b*9.6,1.55,16.),
            Kind::Urban if self.family==4=>(sign*(0.3+a*0.79),3.3+6.5*b),
            Kind::Urban if matches!(self.family,24|27)=>(sign*(0.78+a*0.54),4.3+b*6.7),
            Kind::Urban=>(sign*(1.73+a*1.23),3.42+b*7.16),
            Kind::Tower=>(sign*(0.07+a*0.53),3.732+6.36*b),
            Kind::Rooms=>(sign*(0.11+a*0.55),4.1+6.1*b),
            Kind::Void=>(sign*(3.86+5.72*a),2.48+7.94*b),
            _ if self.family==20=>(4.7+1.98*a,4.2+4.88*b),
            _ if self.family==47=>(sign*(1.+1.07*a),3.8+5.59*b),
            Kind::Dune=>(sign*(1.88+3.776*a),4.17+6.217*b),
            _=>(sign*(2.445+5.18*a),3.76+6.32*b)
        };
        vec3(16.+dx,1.56,z)
    }
    pub fn gate_yaw(&self)->f32{
        if self.flat()||self.room(){return 0.}
        let q=self.gate();(q.x-16.).atan2(25.5-q.z)
    }
    pub fn trail_axis(&self,z:f32)->f32{
        let q=self.gate();
        16.+(q.x-16.)*((25.5-z)/(25.5-q.z)).clamp(0.,1.)
    }
    pub fn trail_distance(&self,x:f32,z:f32)->f32{
        let q=self.gate();let k=((25.5-z)/(25.5-q.z)).clamp(0.,1.);
        let dx=(x-16.-(q.x-16.)*k).abs();
        dx.max((q.z-2.-z).max(z-28.))
    }
    pub fn water(&self)->Option<f32>{
        match self.family{
            10|12|17|24|26|59|61|68|73|74|78|81|86|97|112|113|114|118|122|128|129|130|131|135|138|140|141|148|154|155|166|174|175=>Some(-0.22),
            15=>Some(24.),
            2|16|50|20|64|80|92|102|115=>Some(-1.1),
            18|161=>Some(-0.8),
            _=>None
        }
    }
    pub fn sun(&self)->Vec3{Vec3::from(self.sun).normalize_or_zero()}
    pub fn home()->Self{
        Self{id:0,family:0,kind:Kind::Home,name:"Room Zero".into(),style:0,sky:0x88afcc,mist:0xffdaa8,earth:0x85533b,leaf:0x498d69,accent:0xffb961,
        fog:0.001,weather:0,scale:1.,gravity:1.,density:1.,hue:0.1,sun:[-0.87,0.46,-0.36],wind:0.14,strange:0.,splice:0,anomaly:0,motif:0,time_scale:1.,
        light_recipe:20,secondary_styles:[0,0],zone_scale:0.,style_transition:0,wetness:0.,messiness:0.45,wealth:0.65,leakiness:0.,portal_transition:1,world_anomalies:vec![],flat_kind:0,
        world_key:WorldKey::ZERO,room_shape:0,palette_idx:0,season:0,window_view:0,hobby:0,divergence:0.,hybrid_family:0,hybrid_mode:0,populated:true,megastructure:0,ecosystem_age:0.,event_kind:0,scale_tier:0}
    }
    /// MX-80 — Fresh Room Zero variant derived deterministically from the 512-bit universe key
    /// while avoiding repeating the last 3 start shapes/seasons and keeping all story invariants.
    pub fn home_for_key(key:WorldKey,recent_shapes:&[u8],recent_seasons:&[u8])->Self{
        let mut g=Self::home();
        g.world_key=key;
        if key==WorldKey::ZERO{return g;}
        let mut r=Rng::new(key.world_seed64("room-zero"));
        let mut shape=(r.index(8)) as u8;
        for _ in 0..16{if !recent_shapes.contains(&shape){break;} shape=(r.index(8)) as u8;}
        let mut season=(r.index(16)) as u8;
        for _ in 0..16{if !recent_seasons.contains(&season){break;} season=(r.index(16)) as u8;}
        g.room_shape=shape;
        g.palette_idx=(r.index(12)) as u8;
        g.season=season;
        g.window_view=(r.index(24)) as u8;
        g.hobby=(r.index(6)) as u8;
        const PALETTES:[u32;12]=[0x88afcc,0xc9936e,0x5f7da6,0x7d9973,0xa98d78,0x4c6882,0x9979a4,0x8c8172,0x678399,0xb89668,0x728a89,0x826773];
        g.sky=PALETTES[g.palette_idx as usize%PALETTES.len()];
        g.mist=match season%4{0=>0xffdaa8,1=>0xf4e3be,2=>0xd8c2a6,_=>0xc4d3e3};
        g.weather=match season%16{2|7|11=>2,13|14|15=>3,_=>0};
        g.light_recipe=match g.season%4{0=>20,1=>24,2=>4,_=>11};
        g.hue=r.f();
        g.messiness=r.range(0.30,0.75);
        g.wealth=r.range(0.45,0.85);
        g.motif=(r.index(5)) as u8;
        g.populated=true;
        g
    }
    pub fn test(check:bool)->Self{
        let mut g=Self::home();g.kind=if check{Kind::Check}else{Kind::Test};g.id=if check{9001}else{9002};g.name=if check{"Checker Plains"}else{"Noise Plains"}.to_string();
        g.fog=0.006;g.earth=0x679557;g.light_recipe=0;g
    }
    pub fn style_name(&self)->&'static str{
        ["Realistic","Pixel","Painterly","Ink Wash","Neon Noir","Dream Pastel","Sketch Paper","Watercolour","Blueprint","Low Poly","Toon Cel","Stained Glass",
         "Voxel","PS1 Retro","Claymation","Holographic","Thermal","Negative","ASCII","Oil Impasto","Sumi-e Ink","Risograph","Synthwave","Macro Real"]
            .get(self.style as usize).copied().unwrap_or("Realistic")
    }
}
impl Catalog{
    pub fn parse(s:&str)->Result<Self,String>{
        let c:Self=ron::from_str(s).map_err(|e|e.to_string())?;
        if c.version!=1||!(c.families.len()==64||c.families.len()==184)||c.families.iter().enumerate().any(|(i,f)|f.id as usize!=i+1||!f.fog.is_finite()||f.fog<0.||!f.weight.is_finite()||f.weight<0.||f.weight>100.||!f.strange.is_finite()||!(0.0..=1.0).contains(&f.strange)||f.fog>2.||f.style>23||f.weather>9||matches!(f.kind,Kind::Home|Kind::Parallel)) {return Err("Invalid recipe catalog".into());}
        Ok(c)
    }
    pub fn merge_exp2(&mut self,exp2_ron:&str)->Result<(),String>{
        if self.families.len()==184{return Ok(());}
        if self.families.len()!=64{return Err("Expected 64 base families before merging exp2".into());}
        let exp2:Exp2Catalog=ron::from_str(exp2_ron).map_err(|e|e.to_string())?;
        if exp2.version!=1||exp2.families.len()!=120{return Err("Invalid exp2 catalog".into());}
        for (idx,f) in exp2.families.iter().enumerate(){
            if f.id as usize!=65+idx||!f.fog.is_finite()||f.fog<0.||!f.weight.is_finite()||f.weight<0.||f.weight>100.||!f.strange.is_finite()||!(0.0..=1.0).contains(&f.strange)||f.fog>2.||f.style>23||f.weather>9||matches!(f.kind,Kind::Home|Kind::Parallel){
                return Err("Invalid exp2 family entry".into());
            }
        }
        self.families.extend(exp2.families);
        Ok(())
    }
    pub fn family(&self,f:u8)->&str{if f==0{"Room Zero"}else{self.families.get(f as usize-1).map_or("Uncharted",|v|v.name.as_str())}}
    pub fn parallel(&self,seed:u64)->Genome{
        let mut g=self.sample(7,child(seed,Label::Threshold,0).max(1),0.18,0);
        g.kind=Kind::Parallel;g.style=0;g.sun=[-0.8,0.55,0.35];g.gravity=0.55;g.fog=0.004;
        g.name="The Other Side".into();g.anomaly=0;g.splice=0;g
    }
    pub fn parallel_for(&self,home:&Genome,universe_key:WorldKey)->Genome{
        let key=universe_key.threshold_destination(0);
        let seed=key.world_seed64("genome");
        let mut g=self.parallel(seed);
        g.world_key=key;
        g.room_shape=home.room_shape;g.palette_idx=home.palette_idx;g.season=home.season;
        g.window_view=home.window_view;g.hobby=home.hobby;
        g
    }
    pub fn showcase(&self,f:u8,seed:u64)->Genome{
        let f=f.clamp(1,self.families.len()as u8);
        let mut g=self.sample(f,child(seed,Label::World,f as u64).max(1),0.4,0);
        g.style=self.families[f as usize-1].style;g.splice=0;g.anomaly=0;g
    }
    /// M-30 + MX-29. Unified World Composer sampling with recency penalty & variety score.
    pub fn next(&self,parent:&Genome,gate:u64,hop:usize,recent:&[Summary])->Genome{
        self.compose_next(parent,gate,hop,recent).0
    }
    pub fn sample(&self,f:u8,id:u64,s:f32,attempt:u64)->Genome{
        let f=f.clamp(1,self.families.len() as u8);let s=if s.is_finite(){s.clamp(0.,1.)}else{0.};let def=&self.families[f as usize-1];
        let mut r=Rng::new(child(id,Label::Genome,attempt+1));
        let hue=r.f();let scale=r.range(0.73,1.22+0.55*s);let density=r.range(0.7,1.32);
        let splice=if self.hybrids&&r.chance(0.15+0.5*s){r.pick(&[1,2,3,5,8,19,21,32,44,58])}else{0};
        let shift=r.range(0.04,0.16+0.30*s);
        let mut sky=blend(def.sky,lch(0.57,0.135,hue),shift);
        let mist=blend(def.mist,lch(0.85,0.12,hue+0.34),shift*0.7);
        let mut leaf=blend(def.leaf,lch(0.68,0.22,hue+0.3),shift*1.5);
        let mut accent=blend(def.accent,lch(0.81,0.20,hue+0.6),shift*1.85);
        if def.kind==Kind::Void||matches!(f,3|12|19|35|38|47|51|58){sky=tint(sky,0.54);}
        if f==7{accent=lch(0.88,0.18,hue);leaf=lch(0.47,0.1,hue+0.26);}
        let sun=vec3(r.pick(&[-1.,1.])*r.range(0.28,0.85),r.range(0.35,0.91),r.range(-0.9,-0.3));
        let gravity=if def.kind==Kind::Void{0.}else if matches!(f,13|40|43|26|52){r.range(0.14,0.38)}else{r.range(0.81,1.12)};
        let style=if r.chance(0.05+0.34*s)&&!matches!(f,1|8|9){r.pick(&[0,1,2,3,4,5,6,7,10,11,12,13,14,15,19,20,21,22,23])}else{def.style};
        let sec1=if s>0.22&&r.chance(0.45){r.pick(&[0,1,2,3,6,7,10,11,12,13,15,19,20,21,22])}else{style};
        let sec2=if s>0.42&&r.chance(0.35){r.pick(&[0,1,2,3,4,5,7,8,9,10,11,14,16,17,18,22])}else{style};
        let zone_scale=if sec1!=style||sec2!=style{r.range(72.,260.)}else{0.};
        let style_transition=r.index(8) as u8;
        let light_recipe=match f{
            3=>2,4=>4,5=>5,6=>3,7=>21,8=>12,9|46=>39,10|17=>1,11=>13,12|19=>8,13|40=>14,15=>10,16|2=>7,18=>23,23=>17,24=>22,25=>9,27=>25,31=>18,37=>15,51|58=>27,
            _=>(f%39) as u8,
        };
        let wetness=if def.weather==2{r.range(0.55,0.98)}else{r.range(0.0,0.22)};
        let messiness=r.range(0.15,0.92);
        let wealth=r.range(0.15,0.95);
        let leakiness=(s*r.range(0.2,1.0)).clamp(0.,1.);
        let portal_transition=(r.index(24) as u8).max(1);
        let flat_kind=match f{46=>5,_=>(id%22) as u8};
        let scale_tier=if matches!(f,177..=184){-1}else if matches!(f,65|66|107){1}else{0};
        let divergence=if matches!(f,129..=176){r.range(0.08,0.82)}else{0.};
        let hybrid_family=if splice>0{(r.index(self.families.len() as u32) as u8)+1}else{0};
        let hybrid_mode=if hybrid_family>0{(r.index(3)+1) as u8}else{0};
        let megastructure=match f{65=>1,66=>2,93=>3,94=>4,107=>5,118=>6,124=>7,_=>0};
        Genome{id,family:f,kind:def.kind,name:name(def.kind,id),style,sky,mist,earth:shade(def.earth,id,0.09),leaf,accent,
        fog:def.fog*r.range(0.8,1.17),weather:def.weather,scale,gravity,density,hue,sun:sun.to_array(),wind:r.range(0.3,1.4),strange:s,splice,
        anomaly:if self.anomalies&&r.chance(0.16+s*0.58){1+r.index(6) as u8}else{0},motif:r.index(5) as u8,time_scale:if f==14{0.}else{r.range(0.64,1.14)},
        light_recipe,secondary_styles:[sec1,sec2],zone_scale,style_transition,wetness,messiness,wealth,leakiness,portal_transition,world_anomalies:vec![],flat_kind,
        world_key:WorldKey::ZERO,room_shape:0,palette_idx:0,season:0,window_view:0,hobby:0,divergence,hybrid_family,hybrid_mode,populated:matches!(f,129..=152|71|74|81|88|89|98|110|112|113|117|119|121|122|123|127|128),megastructure,ecosystem_age:0.,event_kind:0,scale_tier}
    }
}
fn name(k:Kind,id:u64)->String{
    let mut r=Rng::new(child(id,Label::Names,0));
    let adj=r.pick(&["Quiet","Amber","Drowned","Gilded","Sleepless","Hollow","Vermilion","Folded","Silver","Patient","Broken","Endless","Velvet","Painted","Northern","Last","Glass","Humming","Borrowed","Fading"]);
    let nouns:&[&str]=match k{
        Kind::Urban|Kind::Tower=>&["Quarter","Terminal","Heights","Spire","Deep","Crossing","Works","Arcade","Stacks","Station","Gate"],
        Kind::Rooms|Kind::Parallel=>&["Landing","Music Room","Attic","Stairwell","Library","Gallery","Study","Vestibule"],
        Kind::Void=>&["Belt","Choir","Tide","Veil","Halo","Current","Field","Cradle","Lantern","Drift","Reach"],
        Kind::Flat|Kind::Pixel=>&["Page","Margin","Frame","Folio","Fable","Garden","Fountain","Canopy","Terrace"],
        _=>&["Grove","Basin","Reach","Glade","Hollow","Canopy","Meadow","Mire","Downs","Orchard","Wilds","Fen","Weald","Shore"],
    };
    let noun=r.pick(nouns);
    match r.index(5){
        0=>format!("The {adj} {noun}"),
        1=>format!("{noun} of {}",r.pick(&["Hours","Weather","Glass","Dust","Afterthoughts","Wings","Echoes","Rain","Voices","Doors","Distance","Afternoons","Birds"])),
        _=>format!("{}{}{} {noun}",r.pick(&["Or","Ael","Vel","Syr","Eph","Mir","Eli","Ash","Ith","Ka","Rel","Vey","Tir","Ys","Var"]),r.pick(&["ra","lu","ne","lo","ve","i","ni","en","e","sa","ae","in"]),r.pick(&["th","re","wn","l","s","n","ve","r","m","a","i"])),
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn journey(){
        let c=Catalog::default();let mut g=c.parallel(123);let mut recent=vec![g.summary()];let mut seen=std::collections::BTreeSet::new();
        let mut ids=std::collections::BTreeSet::new();
        for hop in 1..=10000{let next=c.next(&g,mix(g.id),hop,&recent);
            assert_ne!(next.id,0);assert!(ids.insert(next.id));assert!(next.summary().distance(g.summary())>0.25);
            assert_ne!(next.kind,Kind::Home);if hop==1{assert!(c.families[next.family as usize-1].strange<=0.45);}seen.insert(next.family);
            if hop==8{assert_eq!(seen.len(),8);}
            recent.push(next.summary());g=next;
        }assert_eq!(seen.len(),184);
    }
}
