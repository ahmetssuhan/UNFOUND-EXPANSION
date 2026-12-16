use crate::*;
use serde::{Deserialize,Serialize};
use uf_core::{Choice,WorldId,world_id_for_threshold};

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
impl Default for Catalog{fn default()->Self{Self::parse(CATALOG).expect("embedded recipes")}}
#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct Genome{
    pub id:u64,pub family:u8,pub kind:Kind,pub name:String,pub style:u8,pub sky:u32,pub mist:u32,pub earth:u32,pub leaf:u32,pub accent:u32,pub fog:f32,pub weather:u8,
    pub scale:f32,pub gravity:f32,pub density:f32,pub hue:f32,pub sun:[f32;3],pub wind:f32,pub strange:f32,pub splice:u8,pub anomaly:u8,pub motif:u8,pub time_scale:f32,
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
        match self.family{10|12|17|24|26|59|61=>Some(-0.22),15=>Some(24.),2|16|50|20|64=>Some(-1.1),18=>Some(-0.8),_=>None}
    }
    pub fn sun(&self)->Vec3{Vec3::from(self.sun).normalize_or_zero()}
    pub fn home()->Self{
        Self{id:0,family:0,kind:Kind::Home,name:"Room Zero".into(),style:0,sky:0x88afcc,mist:0xffdaa8,earth:0x85533b,leaf:0x498d69,accent:0xffb961,
        fog:0.001,weather:0,scale:1.,gravity:1.,density:1.,hue:0.1,sun:[-0.87,0.46,-0.36],wind:0.14,strange:0.,splice:0,anomaly:0,motif:0,time_scale:1.}
    }
    pub fn test(check:bool)->Self{
        let mut g=Self::home();g.kind=if check{Kind::Check}else{Kind::Test};g.id=if check{9001}else{9002};g.name=if check{"Checker Plains"}else{"Noise Plains"}.to_string();
        g.fog=0.006;g.earth=0x679557;g
    }
    pub fn style_name(&self)->&'static str{
        ["Luminous","Pixel lit","Gouache","Ink wash","Neon noir","Bleached","Etched","Cut paper","Wireframe","Deep space","Silhouette","Prism"].get(self.style as usize).copied().unwrap_or("Natural")
    }
}
impl Catalog{
    pub fn parse(s:&str)->Result<Self,String>{
        let c:Self=ron::from_str(s).map_err(|e|e.to_string())?;
        if c.version!=1||c.families.len()!=64||c.families.iter().enumerate().any(|(i,f)|f.id as usize!=i+1||!f.fog.is_finite()||f.fog<0.||!f.weight.is_finite()||f.weight<0.||f.weight>100.||!f.strange.is_finite()||!(0.0..=1.0).contains(&f.strange)||f.fog>2.||f.style>11||f.weather>9||matches!(f.kind,Kind::Home|Kind::Parallel)) {return Err("Invalid recipe catalog".into());}
        Ok(c)
    }
    pub fn family(&self,f:u8)->&str{if f==0{"Room Zero"}else{self.families.get(f as usize-1).map_or("Uncharted",|v|v.name.as_str())}}
    pub fn parallel(&self,seed:u64)->Genome{
        let mut g=self.sample(7,child(seed,Label::Threshold,0).max(1),0.18,0);
        g.kind=Kind::Parallel;g.style=0;g.sun=[-0.8,0.55,0.35];g.gravity=0.55;g.fog=0.004;
        g.name="The Other Side".into();g.anomaly=0;g.splice=0;g
    }
    pub fn showcase(&self,f:u8,seed:u64)->Genome{
        let f=f.clamp(1,self.families.len()as u8);
        let mut g=self.sample(f,child(seed,Label::World,f as u64).max(1),0.4,0);
        g.style=self.families[f as usize-1].style;g.splice=0;g.anomaly=0;g
    }
    /// M-30. The opening draws from a shrinking urn of the signature worlds.
    /// Thereafter the same seed tree samples the full catalogue with a recency penalty.
    pub fn next(&self,parent:&Genome,gate:u64,hop:usize,recent:&[Summary])->Genome{
        let id=world_id_for_threshold(WorldId(parent.id),gate).0;
        let h=hop as f32;let s=(0.15+0.6*(1.-(-h/6.).exp())+0.15*(h*0.9).sin()+0.1*signed(mix(id))).clamp(0.,1.);
        let mut rng=Rng::new(child(id,Label::Genome,0));
        let mut weights=Vec::with_capacity(self.families.len());
        for f in &self.families{
            let seen=recent.iter().rev().take(64).position(|v|v.family==f.id);
            let intro=self.intro_tour&&hop<=8;
            let eligible=if parent.kind==Kind::Parallel{matches!(f.id,1|2|3|5)}
                else if intro{f.id<=9&&f.id!=7&&seen.is_none()}
                else{(self.extra_families||f.id<=9)&&f.id!=parent.family};
            let novelty=seen.map_or(1.,|k|1.-0.85_f64.powi(k as i32+1));
            let fit=(-((f.strange as f64-s as f64)/0.45).powi(2)).exp();
            let gentle=if parent.kind==Kind::Parallel&&matches!(f.id,1|2){4.}else{1.};
            weights.push(if eligible{f.weight*novelty*fit*gentle}else{0.});
        }
        if weights.iter().sum::<f64>()<=0.{weights[if parent.family==2{0}else{1}]=1.;}
        let choice=Choice::new(&weights);let mut best=None;let mut best_min=-1.;
        for attempt in 0..9{
            let f=choice.draw(&mut rng) as u8+1;
            let mut g=self.sample(f,id,s,attempt);if hop<=8{g.style=self.families[f as usize-1].style;g.splice=0;}
            if hop<=2{g.anomaly=0;}
            let dist=recent.iter().rev().take(64).map(|a|g.summary().distance(*a)).fold(1.,f32::min);
            if dist>=0.25{return g}
            if dist>best_min{best_min=dist;best=Some(g)}
        }
        best.unwrap()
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
        let style=if r.chance(0.05+0.32*s)&&!matches!(f,1|8|9){r.pick(&[0,1,2,3,5,6,7,11])}else{def.style};
        Genome{id,family:f,kind:def.kind,name:name(def.kind,id),style,sky,mist,earth:shade(def.earth,id,0.09),leaf,accent,
        fog:def.fog*r.range(0.8,1.17),weather:def.weather,scale,gravity,density,hue,sun:sun.to_array(),wind:r.range(0.3,1.4),strange:s,splice,
        anomaly:if self.anomalies&&r.chance(0.16+s*0.58){1+r.index(6) as u8}else{0},motif:r.index(5) as u8,time_scale:if f==14{0.}else{r.range(0.64,1.14)}}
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
            assert_ne!(next.kind,Kind::Home);if hop==1{assert!(matches!(next.family,1|2|3|5))}seen.insert(next.family);
            if hop==8{assert_eq!(seen.len(),8);}
            recent.push(next.summary());g=next;
        }assert_eq!(seen.len(),64);
    }
}
