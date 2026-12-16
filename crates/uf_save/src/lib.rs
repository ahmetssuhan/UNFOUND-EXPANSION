#![forbid(unsafe_code)]
use gen_core::*;
use serde::{Deserialize,Serialize};
use std::{path::{Path,PathBuf},fs::{self,File},io::Write,time::{SystemTime,UNIX_EPOCH},hash::BuildHasher};
pub const VERSION:u32=1;
pub fn now()->u64{SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()}
/// Entropy enters once when creating a universe. Nothing in generation observes wall time.
pub fn universe_seed()->u64{std::collections::hash_map::RandomState::new().hash_one("UNFOUND / universe")}
pub fn root()->PathBuf{
    if let Some(p)=std::env::var_os("UNFOUND_HOME"){return PathBuf::from(p)}
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("UNFOUND")
}
pub fn atomic(path:&Path,bytes:&[u8])->Result<(),String>{
    if let Some(parent)=path.parent(){fs::create_dir_all(parent).map_err(|e|e.to_string())?;}
    let tmp=path.with_extension(format!("{}.part",std::process::id()));
    let mut f=File::create(&tmp).map_err(|e|e.to_string())?;
    f.write_all(bytes).and_then(|_|f.sync_all()).map_err(|e|e.to_string())?;drop(f);
    fs::rename(tmp,path).map_err(|e|e.to_string())
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(default)]
pub struct Settings{
    pub version:u32,pub tier:u8,pub scale:f32,pub dynamic:bool,pub dof:f32,pub fov:f32,pub sensitivity:f32,pub invert:bool,
    pub bob:f32,pub grain:f32,pub calm:bool,pub vision:u8,pub subtitle:f32,pub caption_box:bool,pub music:f32,pub volume:f32,
    pub ambience:f32,pub fullscreen:bool,pub guide:bool,pub controls:[String;11],
}
pub const BIND_NAMES:[&str;11]=["Forward","Back","Left","Right","Jump / Rise","Run","Crouch / Dive","Interact","Atlas","Photo mode","Find threshold"];
impl Default for Settings{
    fn default()->Self{Self{
        version:1,tier:0,scale:0.75,dynamic:true,dof:0.67,fov:89.,sensitivity:1.,invert:false,bob:0.58,grain:0.5,calm:false,vision:0,subtitle:1.,caption_box:false,
        music:0.56,volume:0.56,ambience:0.79,fullscreen:false,guide:true,controls:["KeyW","KeyS","KeyA","KeyD","Space","ShiftLeft","ControlLeft","KeyE","Tab","KeyP","KeyF"].map(str::to_owned)
    }}
}
impl Settings{
    pub fn save(&self)->Result<(),String>{
        atomic(&root().join("settings.ron"),ron::ser::to_string_pretty(self,Default::default()).map_err(|e|e.to_string())?.as_bytes())
    }
    pub fn read()->Self{
        let mut s:Self=fs::read_to_string(root().join("settings.ron")).ok().and_then(|s|ron::from_str(&s).ok()).unwrap_or_default();
        if s.version!=1||[s.scale,s.dof,s.fov,s.sensitivity,s.bob,s.grain,s.subtitle,s.music,s.volume,s.ambience].iter().any(|v|!v.is_finite()){return Self::default();}
        s.tier=s.tier.min(2);s.scale=s.scale.clamp(0.5,1.);s.dof=s.dof.clamp(0.,2.);s.fov=s.fov.clamp(65.,112.);
        s.music=s.music.clamp(0.,1.);s.ambience=s.ambience.clamp(0.,1.);s.bob=s.bob.clamp(0.,1.);s.grain=s.grain.clamp(0.,1.);
        s.sensitivity=s.sensitivity.clamp(0.1,4.);s.vision=s.vision.min(2);s.volume=s.volume.clamp(0.,1.);s.subtitle=s.subtitle.clamp(0.7,1.6);s
    }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
pub struct Pose{pub chunk:Coord,pub local:[f32;3],pub yaw:f32,pub pitch:f32}
impl Pose{
    pub fn new(p:WorldPos,yaw:f32,pitch:f32)->Self{Self{chunk:p.chunk,local:p.local.to_array(),yaw,pitch}}
    pub fn pos(&self)->WorldPos{WorldPos::new(self.chunk,self.local.into())}
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Page{
    pub world_id:u64,pub name:String,pub family:u8,pub style:String,pub time_spent:f64,pub notes:String,pub accent:u32,
}
impl Page{
    pub fn new(g:&Genome,place:&str)->Self{
        let notes=match g.kind{
            Kind::Parallel=>"The books had learned to float. The clock was counting the wrong way.".into(),
            Kind::Void=>"I drifted between two kinds of night. The stars looked close enough to hold.".into(),
            Kind::Flat=>"I could see my own shadow from the other side of the page.".into(),
            Kind::Tower=>"I tried to count the windows. I lost my place in the clouds.".into(),
            _=>match mix(g.id)%9{
                0=>format!("In {place}, I heard the hum of the wardrobe again."),
                1=>"For a moment the light fell just as it did on my floor.".into(),
                2=>format!("I crossed {place} with the feeling that it was already a memory."),
                3=>"I stopped to listen. The silence had changed its pitch.".into(),
                4=>format!("I found a door in {place}. There was no keyhole on my side."),
                5=>"I watched the dust drift toward the light. Some of it followed me.".into(),
                6=>"I had forgotten how far I could see.".into(),
                7=>"The colors felt familiar. I stayed until they changed.".into(),
                _=>"I wrote the name down before the details could slip away.".into()
            }
        };
        Self{world_id:g.id,name:g.name.clone(),family:g.family,style:g.style_name().into(),time_spent:0.,notes,accent:g.accent}
    }
}
#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct Universe{
    pub version:u32,pub generator:u32,pub universe_seed:u64,pub created_at:u64,pub room_zero_sealed:bool,
    pub current:Genome,pub position:Pose,pub world_path:Vec<u64>,pub recent_genomes:Vec<Summary>,
    pub atlas:Vec<Page>,pub elapsed:f64,pub opened:bool,pub drawer:bool,pub serial:u64,
}
impl Universe{
    pub fn new(seed:u64,pos:Pose)->Self{
        Self{version:VERSION,generator:GEN_VERSION,universe_seed:seed,created_at:now(),room_zero_sealed:false,
        current:Genome::home(),position:pos,world_path:vec![],recent_genomes:vec![],atlas:vec![],elapsed:0.,opened:false,drawer:false,serial:0}
    }
    pub fn enter(&mut self,g:&Genome,pos:Pose,c:&Catalog)->Result<bool,String>{
        if matches!(g.kind,Kind::Home)||g.id==0||self.recent_genomes.last().is_some_and(|_|self.current.id==g.id){return Err("This threshold has closed.".into())}
        let first=!self.room_zero_sealed;
        if first&&g.kind!=Kind::Parallel{return Err("The wardrobe must open first.".into())}
        self.room_zero_sealed=true;self.current=g.clone();self.position=pos;
        self.world_path.push(g.id);if self.world_path.len()>10000{self.world_path.remove(0);}
        self.recent_genomes.push(g.summary());if self.recent_genomes.len()>64{self.recent_genomes.remove(0);}
        self.atlas.push(Page::new(g,c.family(g.family)));self.elapsed=0.;self.opened=false;self.drawer=false;Ok(first)
    }
    pub fn tick(&mut self,dt:f64){
        self.elapsed+=dt;if let Some(p)=self.atlas.last_mut(){p.time_spent+=dt;}
    }
    pub fn valid(&self)->bool{
        self.version==VERSION&&self.generator==GEN_VERSION&&self.position.local.into_iter().all(|v|v.is_finite()&&(0.0..32.).contains(&v))&&
        self.position.chunk.iter().all(|i|i.unsigned_abs()<1<<54)&&self.position.yaw.is_finite()&&self.position.pitch.is_finite()&&self.elapsed.is_finite()&&
        if self.room_zero_sealed{
            self.current.kind!=Kind::Home&&self.current.id!=0&&self.atlas.last().is_some_and(|p|p.world_id==self.current.id)
        }else{self.current.kind==Kind::Home&&self.current.id==0&&self.atlas.is_empty()}
    }
    pub fn encode(&self)->Result<Vec<u8>,String>{
        if !self.valid(){return Err("Refusing an invalid checkpoint".into())}
        let bytes=serde_json::to_vec(self).map_err(|e|e.to_string())?;
        let mut out=b"UNFOUND\x01".to_vec();out.extend(uf_core::fnv(&bytes).to_le_bytes());out.extend(lz4_flex::compress_prepend_size(&bytes));Ok(out)
    }
    pub fn decode(data:&[u8])->Option<Self>{
        if data.len()<20||!data.starts_with(b"UNFOUND\x01")||u32::from_le_bytes(data[16..20].try_into().ok()?)>96<<20{return None}
        let payload=lz4_flex::decompress_size_prepended(&data[16..]).ok()?;
        if uf_core::fnv(&payload).to_le_bytes()!=data[8..16]{return None}
        let run:Self=serde_json::from_slice(&payload).ok()?;run.valid().then_some(run)
    }
}
/// The seal is independent of save slots. Recovery can never resurrect an unsealed checkpoint.
#[derive(Clone,Debug)]
pub struct Store{pub base:PathBuf}
impl Default for Store{fn default()->Self{Self{base:root().join("saves")}}}
impl Store{
    pub fn selected(&self)->Option<u64>{u64::from_str_radix(fs::read_to_string(self.base.join("current")).ok()?.trim(),16).ok()}
    pub fn run(&self,seed:u64)->PathBuf{self.base.join(format!("{seed:016x}"))}
    pub fn thumbnail(&self,s:u64,id:u64)->PathBuf{self.run(s).join("atlas").join(format!("{id:016x}.png"))}
    pub fn sealed(&self,seed:u64)->bool{self.run(seed).join("sealed").is_file()}
    pub fn load(&self)->Option<Universe>{self.load_seed(self.selected()?)}
    pub fn load_seed(&self,seed:u64)->Option<Universe>{
        let folder=self.run(seed);let sealed=folder.join("sealed").exists();
        (0..4).filter_map(|n|Universe::decode(&fs::read(folder.join(format!("slot{n}.uf"))).ok()?))
            .filter(|u|u.universe_seed==seed&&(!sealed||u.room_zero_sealed)).max_by_key(|u|u.serial)
    }
    pub fn save(&self,u:&mut Universe)->Result<(),String>{
        let seed=u.universe_seed;let folder=self.run(seed);let marker=folder.join("sealed");
        if marker.exists()&&!u.room_zero_sealed{return Err("The room has already closed.".into());}
        u.serial+=1;let bytes=u.encode()?;
        atomic(&folder.join(format!("slot{}.uf",u.serial%4)),&bytes)?;
        if u.room_zero_sealed&&!marker.exists(){
            atomic(&marker,b"sealed")?;
            atomic(&folder.join(format!("slot{}.uf",(u.serial+3)%4)),&bytes)?;
        }
        if self.selected()!=Some(seed){atomic(&self.base.join("current"),format!("{seed:016x}").as_bytes())?;}
        Ok(())
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn roundtrip_seal_and_recovery(){
        let store=Store{base:std::env::temp_dir().join(format!("unfound-check-{:x}",universe_seed()))};
        let pose=Pose::new(WorldPos::new([345,-2,1],vec3(0.123,1.2,5.1)),2.34,-0.112);
        let mut run=Universe::new(37,pose.clone());store.save(&mut run).unwrap();let old=run.clone();
        let c=Catalog::default();assert!(run.enter(&c.parallel(37),pose.clone(),&c).unwrap());store.save(&mut run).unwrap();
        let file=store.run(37).join(format!("slot{}.uf",run.serial%4));fs::write(&file,b"broken").unwrap();
        let mut loaded=store.load().unwrap();assert!(loaded.room_zero_sealed);assert_eq!(loaded.position,pose);
        assert!(store.save(&mut old.clone()).is_err());assert!(loaded.enter(&Genome::home(),pose,&c).is_err());
    }
}
