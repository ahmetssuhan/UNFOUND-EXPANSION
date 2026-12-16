#![forbid(unsafe_code)]
use gen_core::*;
use serde::{Deserialize,Serialize};
use std::{path::{Path,PathBuf},fs::{self,File},io::Write,time::{SystemTime,UNIX_EPOCH}};
pub const VERSION:u32=2;
pub fn now()->u64{SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()}
/// Entropy enters once when creating a universe. Nothing in generation observes wall time.
pub fn universe_seed()->u64{
    let k=WorldKey::random_os();
    k.world_seed64("universe").max(1)
}
pub fn root()->PathBuf{
    if let Some(p)=std::env::var_os("UNFOUND_HOME"){return PathBuf::from(p)}
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("UNFOUND-Expansion/profile")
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
    pub turkish:bool,pub subtitles:bool,pub speech:f32,pub effects:f32,
    pub ambience:f32,pub fullscreen:bool,pub guide:bool,pub controls:[String;11],
    pub anomaly_intensity:f32,pub high_contrast:bool,pub real_preset:bool,pub presence_mode:u8,pub randomness_mode:u8,
}
pub const BIND_NAMES:[&str;11]=["Forward","Back","Left","Right","Jump / Rise","Run","Crouch / Dive","Interact","Atlas","Photo mode","Find threshold"];
impl Default for Settings{
    fn default()->Self{Self{
        version:1,tier:0,scale:0.75,dynamic:true,dof:0.67,fov:89.,sensitivity:1.,invert:false,bob:0.58,grain:0.5,calm:false,vision:0,subtitle:1.,caption_box:false,
        turkish:true,subtitles:true,speech:1.0,effects:0.78,music:0.52,volume:0.8,ambience:0.74,fullscreen:false,guide:true,controls:["KeyW","KeyS","KeyA","KeyD","Space","ShiftLeft","ControlLeft","KeyE","Tab","KeyP","KeyF"].map(str::to_owned),
        anomaly_intensity:1.,high_contrast:false,real_preset:false,presence_mode:0,randomness_mode:0,
    }}
}
impl Settings{
    pub fn save(&self)->Result<(),String>{
        atomic(&root().join("settings.ron"),ron::ser::to_string_pretty(self,Default::default()).map_err(|e|e.to_string())?.as_bytes())
    }
    pub fn read()->Self{
        let mut s:Self=fs::read_to_string(root().join("settings.ron")).ok().and_then(|s|ron::from_str(&s).ok()).unwrap_or_default();
        if s.version!=1||[s.scale,s.dof,s.fov,s.sensitivity,s.bob,s.grain,s.subtitle,s.music,s.volume,s.speech,s.effects,s.ambience,s.anomaly_intensity].iter().any(|v|!v.is_finite()){return Self::default();}
        s.tier=s.tier.min(2);s.scale=s.scale.clamp(0.5,1.);s.dof=s.dof.clamp(0.,2.);s.fov=s.fov.clamp(65.,112.);
        s.speech=s.speech.clamp(0.,1.);s.effects=s.effects.clamp(0.,1.);
        s.music=s.music.clamp(0.,1.);s.ambience=s.ambience.clamp(0.,1.);s.bob=s.bob.clamp(0.,1.);s.grain=s.grain.clamp(0.,1.);
        s.sensitivity=s.sensitivity.clamp(0.1,4.);s.vision=s.vision.min(2);s.volume=s.volume.clamp(0.,1.);s.subtitle=s.subtitle.clamp(0.7,1.6);
        s.anomaly_intensity=s.anomaly_intensity.clamp(0.,1.);s.presence_mode=s.presence_mode.min(2);s.randomness_mode=s.randomness_mode.min(2);s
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
#[derive(Debug,Clone,Copy,Default,Serialize,Deserialize)]
#[serde(default)]
pub struct WorldMemoryEntry{
    pub visits:u32,
    pub decay:f32,
    pub pinned:bool,
    pub last_timestamp:f64,
}
#[derive(Debug,Clone,Default,Serialize,Deserialize)]
#[serde(default)]
pub struct RecentStarts{
    pub shapes:Vec<u8>,
    pub seasons:Vec<u8>,
    pub first_families:Vec<u8>,
}
impl RecentStarts{
    pub fn record(&mut self,shape:u8,season:u8,first_family:u8){
        self.shapes.push(shape);if self.shapes.len()>3{self.shapes.remove(0);}
        self.seasons.push(season);if self.seasons.len()>3{self.seasons.remove(0);}
        if first_family>0{self.first_families.push(first_family);if self.first_families.len()>3{self.first_families.remove(0);}}
    }
}
#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct Universe{
    pub version:u32,pub generator:u32,pub universe_seed:u64,pub created_at:u64,pub room_zero_sealed:bool,
    pub current:Genome,pub position:Pose,pub world_path:Vec<u64>,pub recent_genomes:Vec<Summary>,
    pub atlas:Vec<Page>,pub elapsed:f64,pub opened:bool,pub drawer:bool,pub serial:u64,
    #[serde(default)] pub threshold_cache:std::collections::BTreeMap<u64,Genome>,
    #[serde(default)] pub chalk_marks:std::collections::BTreeMap<u64,Vec<[f32;3]>>,
    #[serde(default)] pub universe_key:WorldKey,
    #[serde(default)] pub player_salt:[u8;32],
    #[serde(default)] pub visit_counts:std::collections::BTreeMap<u64,u32>,
    #[serde(default)] pub world_memory:std::collections::BTreeMap<u64,WorldMemoryEntry>,
    #[serde(default)] pub seen_simhashes:Vec<u64>,
    #[serde(default)] pub seen_vo_lines:Vec<u16>,
    #[serde(default)] pub voice_last:std::collections::BTreeMap<u16,usize>,
    #[serde(default)] pub battery_spent:f32,
    #[serde(default)] pub pinned_worlds:Vec<String>,
    #[serde(default)] pub constellation_names:std::collections::BTreeMap<String,String>,
}
impl Universe{
    pub fn new(seed:u64,pos:Pose)->Self{
        let key=WorldKey::from_seed_text(&format!("{seed:016x}"));
        Self::new_with_key(key,Genome::home(),pos,seed)
    }
    pub fn new_with_key(key:WorldKey,mut home:Genome,pos:Pose,seed_override:u64)->Self{
        let seed=if seed_override!=0{seed_override}else{key.world_seed64("universe").max(1)};
        home.world_key=key;
        let salt_full=key.child_key("player-salt",0).0;
        let mut player_salt=[0u8;32];
        player_salt.copy_from_slice(&salt_full[..32]);
        Self{version:VERSION,generator:GEN_VERSION,universe_seed:seed,created_at:now(),room_zero_sealed:false,
        current:home,position:pos,world_path:vec![],recent_genomes:vec![],atlas:vec![],elapsed:0.,opened:false,drawer:false,serial:0,
        threshold_cache:Default::default(),chalk_marks:Default::default(),
        universe_key:key,player_salt,visit_counts:Default::default(),world_memory:Default::default(),
        seen_simhashes:vec![],seen_vo_lines:vec![],voice_last:Default::default(),battery_spent:0.,pinned_worlds:vec![],constellation_names:Default::default()}
    }
    pub fn enter(&mut self,g:&Genome,pos:Pose,c:&Catalog)->Result<bool,String>{
        if matches!(g.kind,Kind::Home)||g.id==0||self.recent_genomes.last().is_some_and(|_|self.current.id==g.id){return Err("This threshold has closed.".into())}
        let first=!self.room_zero_sealed;
        if first&&g.kind!=Kind::Parallel{return Err("The wardrobe must open first.".into())}
        self.room_zero_sealed=true;self.current=g.clone();self.position=pos;
        self.world_path.push(g.id);if self.world_path.len()>10000{self.world_path.remove(0);}
        self.recent_genomes.push(g.summary());if self.recent_genomes.len()>64{self.recent_genomes.remove(0);}
        let count=self.visit_counts.entry(g.id).or_insert(0);*count+=1;
        let mem=self.world_memory.entry(g.id).or_default();mem.visits=*count;mem.decay=0.;mem.last_timestamp=self.elapsed;
        if self.world_memory.len()>256{
            if let Some(evict)=self.world_memory.iter().filter(|(k,e)|**k!=g.id&&!e.pinned).min_by(|a,b|a.1.last_timestamp.total_cmp(&b.1.last_timestamp)).map(|(k,_)|*k){
                self.world_memory.remove(&evict);
            }
        }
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
        let mut out=b"UNFOUND\x02".to_vec();out.extend(uf_core::fnv(&bytes).to_le_bytes());out.extend(lz4_flex::compress_prepend_size(&bytes));Ok(out)
    }
    pub fn decode_checked(data:&[u8])->Result<Self,String>{
        if data.starts_with(b"UNFOUND\x01"){
            return Err("Incompatible save version (v1); please start a new journey.".into());
        }
        if data.len()<20||!data.starts_with(b"UNFOUND\x02")||u32::from_le_bytes(data[16..20].try_into().map_err(|_|"Truncated save".to_string())?)>96<<20{
            return Err("Unrecognized or corrupt save file.".into());
        }
        let payload=lz4_flex::decompress_size_prepended(&data[16..]).map_err(|_|"Corrupt save stream.".to_string())?;
        if uf_core::fnv(&payload).to_le_bytes()!=data[8..16]{return Err("Save checksum mismatch.".into());}
        let run:Self=serde_json::from_slice(&payload).map_err(|_|"Incompatible save version.".to_string())?;
        if run.version!=VERSION{return Err(format!("Incompatible save version (v{}); expected v{VERSION}.",run.version));}
        if !run.valid(){return Err("Invalid journey state in save.".into());}
        Ok(run)
    }
    pub fn decode(data:&[u8])->Option<Self>{
        Self::decode_checked(data).ok()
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
    pub fn load_status(&self)->Result<Option<Universe>,String>{
        let Some(seed)=self.selected()else{return Ok(None)};
        let folder=self.run(seed);let sealed=folder.join("sealed").exists();
        let mut last_err:Option<String>=None;
        let mut best:Option<Universe>=None;
        for n in 0..4{
            if let Ok(bytes)=fs::read(folder.join(format!("slot{n}.uf"))){
                match Universe::decode_checked(&bytes){
                    Ok(u) if u.universe_seed==seed&&(!sealed||u.room_zero_sealed)=>{
                        if best.as_ref().is_none_or(|b|u.serial>b.serial){best=Some(u);}
                    }
                    Ok(_)=>{}
                    Err(e)=>{last_err=Some(e);}
                }
            }
        }
        if let Some(u)=best{Ok(Some(u))}else if let Some(e)=last_err{Err(e)}else{Ok(None)}
    }
    pub fn load_recent_starts(&self)->RecentStarts{
        fs::read_to_string(self.base.join("recent_starts.ron")).ok().and_then(|s|ron::from_str(&s).ok()).unwrap_or_default()
    }
    pub fn save_recent_starts(&self,r:&RecentStarts)->Result<(),String>{
        atomic(&self.base.join("recent_starts.ron"),ron::ser::to_string_pretty(r,Default::default()).map_err(|e|e.to_string())?.as_bytes())
    }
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
        let c=Catalog::default();
        let par=c.parallel(37);
        run.threshold_cache.insert(99,par.clone());
        run.chalk_marks.insert(par.id,vec![[1.,0.,2.]]);
        assert!(run.enter(&par,pose.clone(),&c).unwrap());store.save(&mut run).unwrap();
        let file=store.run(37).join(format!("slot{}.uf",run.serial%4));fs::write(&file,b"broken").unwrap();
        let mut loaded=store.load().unwrap();assert!(loaded.room_zero_sealed);assert_eq!(loaded.position,pose);
        assert_eq!(loaded.threshold_cache.get(&99).map(|g|g.id),Some(par.id));
        assert_eq!(loaded.chalk_marks.get(&par.id).map(Vec::len),Some(1));
        assert!(store.save(&mut old.clone()).is_err());assert!(loaded.enter(&Genome::home(),pose,&c).is_err());
        let json=serde_json::to_string(&loaded).unwrap();
        assert!(json.contains(&loaded.universe_key.to_hex()));
        assert_eq!(Universe::decode_checked(b"UNFOUND\x01_old_save_data").unwrap_err(),"Incompatible save version (v1); please start a new journey.");
        let mut rec=RecentStarts::default();
        rec.record(2,5,19);
        store.save_recent_starts(&rec).unwrap();
        let rec2=store.load_recent_starts();
        assert_eq!(rec2.shapes,vec![2]);assert_eq!(rec2.seasons,vec![5]);
    }
}
