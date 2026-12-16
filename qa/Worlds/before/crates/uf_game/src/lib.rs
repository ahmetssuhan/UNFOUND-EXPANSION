#![forbid(unsafe_code)]
use gen_core::*;
use gen_interior::{Layout,RoomState};
use serde::Deserialize;
use uf_audio::{Command,Sound};
use uf_physics::{Walker,Input,Mode,DT,BodyWorld,DynamicBody,EnvModifiers};
use uf_world::{Stream,Workers,origin,spawn,gate_name};
use uf_save::{Universe,Pose,Settings,Store};
pub use uf_physics::Input as Movement;
pub use uf_ui::{Canvas,Fonts};
mod interface;
pub mod dialogue;
mod memories;
pub mod simulation;
pub mod events;
pub mod atlas2;
pub use interface::{Nav,Metrics};

#[derive(Clone,Debug,Deserialize)]
#[serde(default)]
pub struct Strings{
    pub version:u32,
    pub departure_line:String,
    pub departure_alternates:Vec<String>,
    pub speaker_mom:String,
    pub speaker_mom_far:String,
    pub mom_call_1:String,
    pub mom_call_1_alt:String,
    pub mom_call_2:String,
    pub mom_call_3:String,
    pub inner_voice:Vec<String>,
    #[serde(default)]
    pub inner_voice_pe:Vec<String>,
    pub ui:std::collections::BTreeMap<String,String>,
}
impl Default for Strings{
    fn default()->Self{
        Self{
            version:1,
            departure_line:"Those I love, and those I don't, will never find me.".into(),
            departure_alternates:vec![],
            speaker_mom:"MOM (from the kitchen)".into(),
            speaker_mom_far:"MOM (distant, muffled)".into(),
            mom_call_1:"Honey, dinner's ready! Come before it gets cold!".into(),
            mom_call_1_alt:"Son, dinner's ready! Come before it gets cold!".into(),
            mom_call_2:"Did you hear me? It's getting cold!".into(),
            mom_call_3:"...Honey?".into(),
            inner_voice:vec![],
            inner_voice_pe:vec![],
            ui:Default::default(),
        }
    }
}
impl Strings{
    pub fn load()->Self{
        ron::from_str(include_str!("../../../assets/strings/en.ron")).unwrap_or_default()
    }
}

#[derive(Clone,Debug,Deserialize)]
#[serde(default)]
pub struct OpeningTimeline{
    pub version:u32,
    pub loop_call:bool,
    pub kitchen_light:bool,
    pub use_alt_mom_call:bool,
    pub mom_call_1_delay_s:f32,
    pub kitchen_swell_db:f32,
    pub kitchen_swell_dur_s:f32,
    pub mom_call_2_delay_s:f32,
    pub departure_duck_db:f32,
    pub departure_duck_fade_s:f32,
    pub kitchen_departure_lpf_hz:f32,
    pub boy_vo_delay_s:f32,
    pub wardrobe_close_delay_s:f32,
    pub mom_call_3_after_close_s:f32,
    pub seal_cut_after_mom3_s:f32,
    pub mom_emitter_offset_z:f32,
    pub mom_emitter_height_m:f32,
}
impl Default for OpeningTimeline{
    fn default()->Self{
        Self{
            version:1,loop_call:true,kitchen_light:true,use_alt_mom_call:false,
            mom_call_1_delay_s:0.8,kitchen_swell_db:6.0,kitchen_swell_dur_s:4.0,mom_call_2_delay_s:20.0,
            departure_duck_db:-12.0,departure_duck_fade_s:1.5,kitchen_departure_lpf_hz:400.0,
            boy_vo_delay_s:0.3,wardrobe_close_delay_s:6.3,mom_call_3_after_close_s:1.5,seal_cut_after_mom3_s:2.2,
            mom_emitter_offset_z:6.5,mom_emitter_height_m:1.6,
        }
    }
}
impl OpeningTimeline{
    pub fn load()->Self{
        ron::from_str(include_str!("../../../assets/data/opening_timeline.ron")).unwrap_or_default()
    }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Screen{Title,Play,Pause,Settings,Controls,Atlas,Photo,Universes,Lines}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Default)]
pub enum Tool{
    #[default]None,Lamp,Camera,Umbrella,Compass,Chalk,Radio,
    Paraglider,Grapple,Spyglass,PrismLens,TuningFork,Sundial,TimeGlass,Magnet,ScalePrism,MirrorShard,Kite,Journal,SeedPouch,Lantern,
}
impl Tool{
    pub const ALL:[Self;21]=[
        Self::None,Self::Lamp,Self::Camera,Self::Umbrella,Self::Compass,Self::Chalk,Self::Radio,
        Self::Paraglider,Self::Grapple,Self::Spyglass,Self::PrismLens,Self::TuningFork,Self::Sundial,
        Self::TimeGlass,Self::Magnet,Self::ScalePrism,Self::MirrorShard,Self::Kite,Self::Journal,Self::SeedPouch,Self::Lantern,
    ];
    pub fn cycle(self,dir:i32)->Self{
        let idx=Self::ALL.iter().position(|&t|t==self).unwrap_or(0) as i32;
        Self::ALL[(idx+dir).rem_euclid(Self::ALL.len() as i32) as usize]
    }
    pub fn label(self)->&'static str{
        match self{
            Self::None=>"Hands",Self::Lamp=>"1: Hand Lamp",Self::Camera=>"2: Camera",
            Self::Umbrella=>"3: Umbrella",Self::Compass=>"4: Compass",Self::Chalk=>"5: Chalk",Self::Radio=>"6: Radio",
            Self::Paraglider=>"7: Paraglider",Self::Grapple=>"8: Grapple Line",Self::Spyglass=>"9: Brass Spyglass",
            Self::PrismLens=>"10: Prism Lens",Self::TuningFork=>"11: Tuning Fork",Self::Sundial=>"12: Pocket Sundial",
            Self::TimeGlass=>"13: Sandglass",Self::Magnet=>"14: Lodestone",Self::ScalePrism=>"15: Scale Prism",
            Self::MirrorShard=>"16: Mirror Shard",Self::Kite=>"17: Paper Kite",Self::Journal=>"18: Sketch Journal",
            Self::SeedPouch=>"19: Seed Pouch",Self::Lantern=>"20: Harbor Lantern",
        }
    }
}
#[derive(Default,Clone,Copy)]
pub struct Controls{pub walk:Input,pub interact:bool,pub find:bool,pub grab:bool,pub tool:Option<u8>}
#[derive(Clone,Copy,Debug)]
pub struct Camera{pub pos:WorldPos,pub yaw:f32,pub pitch:f32,pub focus:f32,pub aperture:f32,pub exposure:f32,pub hide:bool,pub recipe:Option<u8>,pub sun_elev:f32}
impl Default for Camera{fn default()->Self{Self{pos:WorldPos::default(),yaw:0.,pitch:0.,focus:5.,aperture:1.,exposure:1.,hide:false,recipe:None,sun_elev:32.}}}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Passage{Idle,Entering,Leaving}
pub struct Destination{
    pub stream:Stream,pub live:Mesh,pub view:View,pub id:u64,layout:Option<Layout>,
}
pub struct Game{
    pub run:Universe,pub world:Stream,pub next:Option<Destination>,pub catalog:Catalog,pub mat_catalog:MaterialCatalog,pub player:Walker,pub settings:Settings,pub screen:Screen,pub store:Option<Store>,
    pub room:RoomState,pub saved:Option<Universe>,pub selection:usize,pub page:usize,pub elapsed:f32,pub quit:bool,pub screenshot:bool,
    pub view:View,pub live:Mesh,pub lights:Vec<Light>,pub debug:u8,pub style_debug:bool,pub photo:Camera,pub gallery:bool,pub binding:Option<usize>,
    pub commands:Vec<Command>,pub dirty_settings:bool,pub thumbnail:bool,pub thumbnail_visible:bool,pub started:bool,pub archive:Vec<(u64,usize,String)>,
    pub caption:String,pub caption_time:f32,pub toast:String,pub toast_time:f32,pub want_clear:bool,pub gamepad:bool,
    pub strings:Strings,pub opening_cfg:OpeningTimeline,pub vo_placeholder:bool,pub vo_take:usize,
    pub narration:dialogue::Narration,
    last_portal_mode:u8,pub portal_mode_override:Option<u8>,reverb_timer:f32,last_rt60:f32,
    pub anomaly_override:Option<u16>,gaze_shift_angle:f32,was_staring_anchor:bool,
    pub tool:Tool,pub bodies:BodyWorld,pub chalk_points:Vec<[f32;3]>,pub last_variety_s:f32,pub composer_preview:bool,pub lab_overlay:bool,
    economy:bool,workers:Workers,retired:Vec<Stream>,layout:Layout,prev_screen:Screen,return_screen:Screen,near:Vec<Object>,solids:Vec<Aabb>,target:Option<Object>,
    gate:Option<(Vec3,u64)>,gate_dist:f32,guide:f32,focused:f32,stare:Option<Action>,gaze:f32,held_angle:f32,
    open:bool,drawer:bool,door:bool,handle:f32,transition:Passage,blend:f32,accum:f32,save_timer:f32,thumb_timer:f32,
    pending:Controls,skip:bool,pan:f32,timer:f32,direction:f32,subtitle_wait:f32,step_cooldown:f32,selected_seed:Option<u64>,selected_key:Option<WorldKey>,checkpoint_error:bool,
}
fn pose(player:&Walker)->Pose{Pose::new(player.pos,player.yaw,player.pitch)}
fn reset_player(g:&Genome)->Walker{
    let(p,yaw)=spawn(g);let mut v=Walker::new(p,yaw);
    v.pitch=match g.kind{Kind::Home=>-0.061,Kind::Parallel=>0.023,Kind::Urban=>0.105,Kind::Tower=>0.065,Kind::Void=>0.015,_=>0.028};v
}
fn center(b:&Aabb)->Vec3{(b.lo+b.hi)*0.5}
fn approach(x:f32,y:f32,speed:f32,dt:f32)->f32{x+(y-x).clamp(-dt*speed,dt*speed)}
impl Game{
    pub fn new(catalog:Catalog,settings:Settings,store:Option<Store>,seed:Option<u64>)->Self{
        let strings=Strings::load();
        let opening_cfg=OpeningTimeline::load();
        let mat_catalog=MaterialCatalog::load();
        let mut init_toast=String::new();
        let mut init_toast_time=0.0f32;
        let saved=match store.as_ref().map(Store::load_status){
            Some(Ok(u))=>u,
            Some(Err(msg))=>{init_toast=msg;init_toast_time=6.0;None}
            None=>None,
        };
        let recent=store.as_ref().map(Store::load_recent_starts).unwrap_or_default();
        let key=seed.map(|s|WorldKey::from_seed_text(&format!("{s:016x}"))).unwrap_or_else(WorldKey::random_os);
        let g=Genome::home_for_key(key,&recent.shapes,&recent.seasons);
        let player=reset_player(&g);
        let layout=Layout::load(&g);
        let run=Universe::new_with_key(key,g.clone(),pose(&player),seed.unwrap_or(0));
        let mut this=Self{run,world:Stream::room(g),next:None,catalog,mat_catalog,player,settings,screen:Screen::Title,store,
            saved,room:RoomState::default(),selection:0,page:0,elapsed:0.,quit:false,screenshot:false,view:View::default(),live:Mesh::default(),lights:vec![],debug:0,style_debug:false,
            photo:Camera::default(),gallery:false,binding:None,commands:vec![],dirty_settings:false,thumbnail:false,thumbnail_visible:false,started:false,archive:vec![],
            caption:dialogue::line(1,0).en.clone(),caption_time:20.,toast:init_toast,toast_time:init_toast_time,want_clear:false,gamepad:false,
            strings,opening_cfg,vo_placeholder:false,vo_take:0,narration:Default::default(),
            last_portal_mode:0,portal_mode_override:None,reverb_timer:0.,last_rt60:0.45,
            anomaly_override:None,gaze_shift_angle:0.,was_staring_anchor:true,
            tool:Tool::None,bodies:BodyWorld::default(),chalk_points:vec![],last_variety_s:1.0,composer_preview:false,lab_overlay:false,
            economy:false,workers:Workers::new(std::thread::available_parallelism().map_or(3,|n|n.get().saturating_sub(2).clamp(1,4)),32),
            retired:vec![],layout,prev_screen:Screen::Title,return_screen:Screen::Play,near:vec![],solids:vec![],target:None,gate:None,
            gate_dist:f32::INFINITY,guide:0.,focused:3.6,stare:None,gaze:0.,held_angle:0.,open:false,drawer:false,door:false,handle:0.,
            transition:Passage::Idle,blend:0.,accum:0.,save_timer:0.,thumb_timer:0.,pending:Controls::default(),skip:false,pan:0.,timer:0.,direction:1.,subtitle_wait:0.,step_cooldown:0.,
            selected_seed:seed,selected_key:None,checkpoint_error:false};
        this.view=View{eye:this.player.pos.render(ORIGIN)+vy(1.45),forward:this.player.forward(),..Default::default()};this
    }
    pub fn set_economy(&mut self,on:bool){
        self.economy=on;self.world.economy=on;
        if let Some(dst)=&mut self.next{dst.stream.economy=on;}
    }
    pub fn notify(&mut self,s:impl Into<String>){self.toast=s.into();self.toast_time=3.;}
    pub fn enabled(&self)->bool{matches!(self.screen,Screen::Play|Screen::Photo)}
    pub fn begin(&mut self,resume:bool){
        if resume{
            let Some(u)=self.saved.clone()else{return};
            if !u.valid(){self.notify("Incompatible save version or corrupt journey.");return}
            self.run=u;
        }else{
            let explicit_seed=self.selected_seed.take();
            let explicit_key=self.selected_key.take();
            if let Some(seed)=explicit_seed{
                if let Some(u)=self.store.as_ref().and_then(|s|s.load_seed(seed)){
                    self.run=u;
                }else if self.store.as_ref().is_some_and(|s|s.sealed(seed)){self.notify("The old room is sealed. No intact checkpoint remains.");return}
                else{
                    let recent=self.store.as_ref().map(Store::load_recent_starts).unwrap_or_default();
                    let key=explicit_key.unwrap_or_else(||WorldKey::from_seed_text(&format!("{seed:016x}")));
                    let home=Genome::home_for_key(key,&recent.shapes,&recent.seasons);
                    if let Some(store)=&self.store{let mut r2=recent;r2.record(home.room_shape,home.season,0);let _=store.save_recent_starts(&r2);}
                    self.run=Universe::new_with_key(key,home.clone(),pose(&reset_player(&home)),seed);
                }
            }else{
                let key=explicit_key.unwrap_or_else(WorldKey::random_os);
                let recent=self.store.as_ref().map(Store::load_recent_starts).unwrap_or_default();
                let home=Genome::home_for_key(key,&recent.shapes,&recent.seasons);
                if let Some(store)=&self.store{let mut r2=recent;r2.record(home.room_shape,home.season,0);let _=store.save_recent_starts(&r2);}
                self.run=Universe::new_with_key(key,home.clone(),pose(&reset_player(&home)),0);
            }
        }
        let g=self.run.current.clone();
        self.player=Walker::new(self.run.position.pos(),self.run.position.yaw);self.player.pitch=self.run.position.pitch;
        self.world=Stream::new(g.clone());self.world.economy=self.economy;let anchor=origin(&g,self.player.pos);
        self.world.blocking(anchor,if g.room(){0}else{1},self.settings.tier);
        self.populate_props();
        self.chalk_points=self.run.chalk_marks.get(&g.id).cloned().unwrap_or_default();
        self.layout=Layout::load(&g);self.open=self.run.opened&&g.kind==Kind::Home;self.door=self.run.opened&&g.kind==Kind::Parallel;
        self.drawer=self.run.drawer;
        self.room=RoomState{open:self.open as u8 as f32,exit:self.door as u8 as f32,drawer:self.drawer as u8 as f32,..Default::default()};
        self.next=None;self.transition=Passage::Idle;self.caption_time=10.;self.started=true;self.screen=Screen::Play;
        self.narration=Default::default();
        self.narration.departing=g.kind==Kind::Parallel&&!self.run.seen_vo_lines.contains(&1);
        self.commands.push(Command::SealCut);
        self.commands.push(Command::World{seed:g.id,family:g.family});self.elapsed=self.run.elapsed as f32;
        self.page=self.run.atlas.len().saturating_sub(1);self.thumb_timer=0.;self.timer=0.;self.gate=None;self.checkpoint();
        self.update(0.,Controls::default());
    }
    pub fn gallery_world(&mut self,f:u8,seed:u64,blocking:bool){
        self.store=None;self.gallery=true;self.started=true;self.screen=Screen::Play;
        let max_f=self.catalog.families.len() as u8;
        let g=match f{0=>Genome::home(),253=>self.catalog.parallel(seed),254=>Genome::test(true),255=>Genome::test(false),_=>self.catalog.showcase(f.clamp(1,max_f),seed)};
        self.player=reset_player(&g);self.layout=Layout::load(&g);
        self.run=Universe::new(seed,pose(&self.player));
        if !g.room()||g.kind==Kind::Parallel{
            self.run.room_zero_sealed=true;let _=self.run.enter(&g,pose(&self.player),&self.catalog);
        }
        self.world=Stream::new(g.clone());self.world.economy=self.economy;
        let r=if g.room(){0}else if !blocking{1}else if g.flat()||g.kind==Kind::Rooms{2}else if g.volume(){3}else{5};
        self.world.blocking(ORIGIN,r,self.settings.tier);
        self.populate_props();
        self.room=RoomState::default();self.door=false;self.open=false;self.drawer=false;self.next=None;self.transition=Passage::Idle;self.blend=0.;
        self.narration=Default::default();self.commands.push(Command::SealCut);
        self.commands.push(Command::World{seed:g.id,family:g.family});
        self.elapsed=0.;self.caption_time=10.;self.gate=None;self.focused=if g.room(){3.6}else{14.};self.view=View::default();self.update(0.,Controls::default());
    }
    pub fn checkpoint(&mut self){
        if !self.started||self.gallery{return}
        self.run.position=pose(&self.player);self.run.opened=self.open||self.door;self.run.drawer=self.drawer;self.save_timer=0.;
        if let Some(store)=&self.store{
            if let Err(e)=store.save(&mut self.run){self.notify(format!("Save failed  /  {e}"));self.checkpoint_error=true;}
            else{self.checkpoint_error=false;}
        }
    }
    pub fn focus_lost(&mut self){if self.enabled(){self.screen=Screen::Pause;self.selection=0;self.checkpoint();}}
    pub fn look(&mut self,delta:Vec2){
        if self.world.g.flat()&&self.screen==Screen::Play{return}
        let delta=delta*vec2(1.,if self.settings.invert{1.}else{-1.})*(0.00212*self.settings.sensitivity);
        if self.screen==Screen::Photo{
            self.photo.yaw+=delta.x;self.photo.pitch=(self.photo.pitch+delta.y).clamp(-1.55,1.55);
        }else if self.screen==Screen::Play{
            if self.room.held{self.held_angle+=delta.x*2.6;}
            else{self.player.look(delta);}
        }
    }
    fn gather(&mut self){
        let g=&self.world.g;let frame=origin(g,self.player.pos);let feet=self.player.pos.render(frame);
        self.world.nearby(frame,feet,&mut self.solids,&mut self.near);
        if frame==ORIGIN{memories::collision(g,&mut self.solids,&mut self.near);}
        if g.room(){
            if g.kind==Kind::Parallel||self.room.open<0.72{self.solids.push(Aabb::new(vec3(0.,1.21,-1.686),vec3(1.66,2.45,0.137)));}
            if self.room.exit<0.72{self.solids.push(Aabb::new(vec3(0.,1.21,2.43),vec3(1.33,2.45,0.136)));}
        }
        if g.flat(){
            // Platforms are one-way. The uninterrupted paper edge is the accessible route.
            self.solids.retain(|b|b.hi.y<=feet.y+0.025&&self.player.velocity.y<=0.01&&b.hi.y<2.);
        }
        let eye=feet+vy(self.player.eye);let d=self.player.forward();
        self.gate=self.near.iter().filter(|o|matches!(o.action,Action::Portal|Action::Exit)||(g.kind==Kind::Home&&o.action==Action::Wardrobe))
            .map(|o|(center(&o.area),o.id)).min_by(|a,b|a.0.distance_squared(eye).total_cmp(&b.0.distance_squared(eye)));
        self.gate_dist=self.gate.map_or(f32::INFINITY,|(q,_)|q.distance(eye));
        let mut nearest=if g.room(){2.48}else{2.61};
        self.target=None;
        for &obj in &self.near{
            if obj.action==Action::Listen&&obj.area.hi==obj.area.lo{continue}
            if let Some(t)=obj.area.ray(eye,d){
                if t<nearest&&t<if obj.action==Action::Sit{1.71}else{2.61}{
                    self.target=Some(obj);nearest=t;
                }
            }
        }
        if self.gate_dist<1.61&&self.target.is_none()&&!g.room(){self.target=self.near.iter().find(|o|o.action==Action::Portal&&(center(&o.area)-eye).length()<1.61).copied();}
        self.pan=self.gate.map_or(0.,|(q,_)|(q-eye).normalize_or_zero().dot(d.cross(Vec3::Y)));
    }
    fn arm(&mut self){
        let Some((_,id))=self.gate else{return};
        if self.gate_dist>31.&&!self.skip&&self.transition==Passage::Idle{return}
        if self.next.as_ref().is_some_and(|n|n.id==id){return}
        let g=if self.world.g.kind==Kind::Home{
            self.catalog.parallel_for(&self.world.g,self.run.universe_key)
        }else if let Some(cached)=self.run.threshold_cache.get(&id){
            self.last_variety_s=gen_core::sequence_variety_score(cached,&self.run.recent_genomes);
            cached.clone()
        }else{
            let parent_key=if self.world.g.world_key!=WorldKey::ZERO{self.world.g.world_key}else{self.run.universe_key};
            let dst_key=parent_key.threshold_destination(id);
            let gate_seed=dst_key.world_seed64("threshold").max(1);
            let (mut composed,score)=self.catalog.compose_next(&self.world.g,gate_seed,self.run.atlas.len(),&self.run.recent_genomes);
            composed.world_key=dst_key;
            self.last_variety_s=score;
            if self.run.threshold_cache.len()>=512{
                if let Some(&first_k)=self.run.threshold_cache.keys().next(){self.run.threshold_cache.remove(&first_k);}
            }
            self.run.threshold_cache.insert(id,composed.clone());
            composed
        };
        let mut stream=Stream::new(g);stream.economy=self.economy;
        if stream.g.room(){stream.blocking(ORIGIN,0,0);}
        let layout=stream.g.room().then(||Layout::load(&stream.g));
        self.next=Some(Destination{stream,live:Mesh::default(),view:View::default(),id,layout});
    }
    fn open_or_use(&mut self){
        if self.narration.hanging{self.narration.hanging=false;return}
        if memories::near_bar(&self.world.g,self.player.pos.render(ORIGIN)){
            self.narration.hanging=true;self.narration.hang_time=0.;
            self.player.velocity=Vec3::ZERO;
            self.player.place(WorldPos::new(ORIGIN,memories::bars(&self.world.g)+vec3(0.,0.36,0.21)));
            self.commands.push(Command::Cue(Sound::Seat));return;
        }
        if self.player.mode==Mode::Sit{self.player.mode=Mode::Ground;self.commands.push(Command::Cue(Sound::Seat));return}
        if self.room.held{self.room.held=false;self.commands.push(Command::Cue(Sound::Click));return}
        let Some(obj)=self.target else{return};
        let sound=match obj.action{
            Action::Wardrobe=>{
                if self.open{return}
                self.open=true;
                if self.world.g.kind==Kind::Parallel{self.queue_line(11);}
                Sound::Wardrobe
            }
            Action::Exit=>{if self.door{return}self.door=true;
                self.commands.push(Command::Event{name:"door_open",pan:self.pan,gain:0.62});return
            }
            Action::Hall=>{self.handle=0.42;Sound::Handle}
            Action::Sit=>{self.player.mode=Mode::Sit;Sound::Seat}
            Action::Drawer=>{self.drawer=!self.drawer;
                self.commands.push(Command::Event{name:if self.drawer{"drawer_open"}else{"drawer_close"},pan:self.pan,gain:0.7});return
            }
            Action::Pick=>{self.room.held=true;self.held_angle=0.;Sound::Click}
            Action::Clock=>{if self.world.g.kind==Kind::Parallel{self.queue_line(7);}Sound::Tick},
            Action::Paper|Action::Stars=>{self.stare=Some(obj.action);self.gaze=2.5;Sound::Chime}
            Action::Window|Action::Listen=>Sound::Flap,
            Action::Portal=>{self.cross();return}
            Action::Elevator=>{
                let p=self.player.pos.moved(glam::DVec3::Y*32.);self.player.place(p);
                self.world.blocking(origin(&self.world.g,p),1,self.settings.tier);
                self.blend=0.68;self.transition=Passage::Leaving;self.checkpoint();Sound::Chime
            }
        };self.commands.push(Command::Cue(sound));
    }
    pub fn select_portal_transition(src_family:u8,dst_kind:Kind,dst_family:u8,seed:u64,last:u8,calm:bool)->u8{
        let mut r=Rng::new(seed^((dst_family as u64)<<8)^(src_family as u64));
        let mut mode=if dst_kind==Kind::Flat{5}
            else if matches!(dst_family,10|15|17|24|26|59|61){9}
            else if dst_kind==Kind::Void{r.pick(&[10,13,22])}
            else if matches!(dst_family,31|54|60){r.pick(&[1,11,18])}
            else if r.chance(0.15){(1+r.index(24)) as u8}
            else{(dst_family%24).max(1)};
        if calm&&matches!(mode,7|8|10|17|20|23){mode=if mode%2==0{18}else{22};}
        if mode==last{mode=(mode%23)+1;if calm&&matches!(mode,7|8|10|17|20|23){mode=18;}}
        mode
    }
    pub fn active_anomalies(&self)->Vec<u16>{
        if let Some(ov)=self.anomaly_override{vec![ov]}
        else{gen_anomaly::select_world_anomalies(&self.world.g)}
    }
    pub fn cycle_anomaly(&mut self){
        let cat=gen_anomaly::AnomalyCatalog::global();
        let next=self.anomaly_override.map_or(1,|id|(id%cat.defs.len() as u16)+1);
        self.anomaly_override=Some(next);
        if let Some(def)=cat.get(next){
            self.notify(format!("Anomaly #{next:03}: {} [{}]",def.name,def.category));
        }
    }
    pub fn cycle_portal_transition(&mut self){
        let cur=self.portal_mode_override.unwrap_or(self.world.g.portal_transition.max(1));
        let next=(cur%24)+1;
        self.portal_mode_override=Some(next);
        self.notify(format!("Portal Transition #{next:02} / 24"));
    }
    fn populate_props(&mut self){
        self.bodies=BodyWorld::default();
        self.chalk_points.clear();
        let g=&self.world.g;
        if g.room()||g.flat()||g.space(){return;}
        let mut r=Rng::new(child(g.id,Label::Anomaly,0xB0D1));
        for k in 0..8{
            let ang=(k as f32)*TAU/8.+r.range(-0.2,0.2);
            let dist=r.range(5.2,9.8);
            let x=(16.+ang.cos()*dist).clamp(3.,29.);
            let z=(25.5+ang.sin()*dist).clamp(3.,29.);
            if g.trail_distance(x,z)<3.0{continue;}
            let y=uf_world::height(g,ORIGIN,x,z)+0.28;
            let (mat_id,density,breakable,col)=match k%3{
                0=>(gen_core::mat::PORCELAIN_WHITE,2100.,true,0xf2ece1),
                1=>(gen_core::mat::OAK_PLANKS,540.,false,0x8c5938),
                _=> (gen_core::mat::BRASS_POLISHED,3200.,false,0xd1a752),
            };
            self.bodies.spawn(DynamicBody{
                id:0,pos:vec3(x,y,z),vel:Vec3::ZERO,rot:Quat::IDENTITY,ang_vel:Vec3::ZERO,
                half_extents:if breakable{vec3(0.18,0.22,0.18)}else{vec3(0.24,0.24,0.24)},
                mass:0.,density,restitution:if breakable{0.18}else{0.25},friction:0.7,
                material:mat_id,color:col,breakable,shattered:false,sleeping:false,sleep_ticks:0,
            },self.settings.tier);
        }
    }
    fn env_modifiers(&self)->EnvModifiers{
        let mut env=EnvModifiers{umbrella_glide:matches!(self.tool,Tool::Umbrella|Tool::Paraglider|Tool::Kite),..Default::default()};
        let cat=gen_anomaly::AnomalyCatalog::global();
        for &aid in &self.active_anomalies(){
            if let Some(d)=cat.get(aid){
                match d.effect.as_str(){
                    "GravityScale:0.35"=>env.gravity_scale=0.35,
                    "GravityScale:1.45"=>env.gravity_scale=1.45,
                    "ZeroFriction"=>env.friction_scale=0.22,
                    "BounceFloor"=>env.bounce=0.82,
                    _=>{}
                }
            }
        }
        env
    }
    /// MX-26 — 32-ray Fibonacci-sphere Sabine RT60 estimate against local solids.
    fn estimate_sabine_rt60(&self,origin:Vec3)->(f32,f32){
        let g=&self.world.g;
        if g.kind==Kind::Home||g.kind==Kind::Parallel{return (0.42,0.55);}
        if g.kind==Kind::Flat{return (0.28,0.35);}
        let mut hits=0usize;
        let mut sum_d=0.0f32;
        const N:usize=32;
        for i in 0..N{
            let y=1.0-2.0*((i as f32+0.5)/N as f32);
            let r=(1.0-y*y).max(0.).sqrt();
            let phi=(i as f32)*2.399_963_2;
            let dir=vec3(phi.cos()*r,y,phi.sin()*r);
            let mut best=36.0f32;
            for b in &self.solids{
                if let Some(d)=b.ray(origin,dir){
                    if d>0.12&&d<best{best=d;}
                }
            }
            if best<35.9{hits+=1;}
            sum_d+=best;
        }
        let mean_d=sum_d/(N as f32);
        let enclosure=(hits as f32)/(N as f32);
        let room_bonus=if g.kind==Kind::Cave||g.kind==Kind::Rooms{0.45}else{0.};
        let silence_zone=self.active_anomalies().iter().any(|&id|gen_anomaly::AnomalyCatalog::global().get(id).is_some_and(|d|d.effect=="SilenceZone"));
        if silence_zone{return (0.22,0.10);}
        let rt60=(0.24+(enclosure+room_bonus)*mean_d*0.08).clamp(0.24,2.8);
        let wet=(0.35+enclosure*1.25+if g.kind==Kind::Cave{0.35}else{0.}).clamp(0.25,1.85);
        (rt60,wet)
    }
    fn cross(&mut self){
        if self.transition!=Passage::Idle{return}
        self.arm();
        let Some(next)=&self.next else{return};
        let mode=self.portal_mode_override.unwrap_or_else(||
            Self::select_portal_transition(self.world.g.family,next.stream.g.kind,next.stream.g.family,next.id,self.last_portal_mode,self.settings.calm)
        );
        self.last_portal_mode=mode;
        self.transition=Passage::Entering;self.blend=0.;
        // Passage itself is silent. The footsteps, doors and new environment carry the cut.
    }
    pub fn force_next(&mut self){
        if !self.gallery{return}
        self.gather();self.skip=true;self.arm();self.cross();
    }
    fn settle(&mut self){
        let Some(next)=self.next.take()else{return};
        let g=next.stream.g.clone();
        let mut player=reset_player(&g);
        let delta=if self.world.g.room(){if self.world.g.kind==Kind::Home{PI}else{-PI}}else{-self.world.g.gate_yaw()};
        if !self.world.g.flat()&&!g.flat()&&!self.skip{
            let yaw=self.player.yaw+delta;
            let diff=(yaw-player.yaw+PI).rem_euclid(TAU)-PI;
            player.yaw+=diff.clamp(-1.32,1.32);
            let rotated=rot(-delta)*self.player.velocity;
            player.velocity=vec3(rotated.x,0.,rotated.z).clamp_length_max(3.2);
            player.pitch=self.player.pitch.clamp(-0.44,0.48);
        }
        let first=match self.run.enter(&g,pose(&player),&self.catalog){
            Ok(result)=>result,Err(msg)=>{self.notify(msg);self.transition=Passage::Leaving;return}
        };
        self.retired.push(std::mem::replace(&mut self.world,next.stream));
        self.player=player;self.gate=None;self.target=None;self.layout=Layout::load(&g);self.room=RoomState::default();
        self.populate_props();
        self.chalk_points=self.run.chalk_marks.get(&g.id).cloned().unwrap_or_default();
        self.open=false;self.drawer=false;self.door=false;self.handle=0.;self.gaze=0.;self.stare=None;self.skip=false;
        self.transition=Passage::Leaving;self.blend=1.;self.elapsed=0.;self.timer=0.;self.thumb_timer=0.;self.focused=if g.room(){3.66}else{14.};
        self.commands.push(Command::World{seed:g.id,family:g.family});
        self.narration.moved();
        if first{
            self.caption_time=0.;self.subtitle_wait=0.;
            self.narration.departing=true;self.narration.active=0;
            self.commands.push(Command::SealCut);
            self.commands.push(Command::Cue(Sound::Close));
        }else{
            self.run.battery_spent=(self.run.battery_spent+0.018).min(1.);
        }
        self.page=self.run.atlas.len().saturating_sub(1);
        self.checkpoint();
    }
    fn tick(&mut self,controls:Controls){
        let dt=DT;let prev=self.elapsed;self.elapsed+=dt;self.timer+=dt;self.run.tick(dt as f64);
        self.caption_time+=dt;self.save_timer+=dt;self.guide=(self.guide-dt).max(0.);
        self.step_cooldown=(self.step_cooldown-dt).max(0.);
        self.gather();self.arm();
        self.tick_lines(dt,controls);
        if controls.find{self.guide=7.2;}
        if controls.interact&&self.transition==Passage::Idle{self.open_or_use();}
        if self.world.g.room(){
            self.handle=(self.handle-dt).max(0.);
            self.room.handle=(self.handle*PI/0.42).sin();
            self.room.open=approach(self.room.open,self.open as u8 as f32,0.96,dt);
            self.room.exit=approach(self.room.exit,self.door as u8 as f32,1.14,dt);
            self.room.drawer=approach(self.room.drawer,self.drawer as u8 as f32,2.64,dt);
            let stare=self.target.map(|o|o.action);
            if self.stare==stare{self.gaze+=dt;}else{self.stare=stare;self.gaze=0.;}
            if matches!(self.stare,Some(Action::Stars|Action::Paper))&&self.gaze>=2.{
                if self.room.stare.is_none(){self.commands.push(Command::Cue(Sound::Chime));}
                self.room.stare=stare;self.room.leak=(self.room.leak+dt*1.56).min(1.);
            }else{
                self.room.leak=(self.room.leak-dt).max(0.);
                if self.room.leak==0.{self.room.stare=None;}
            }
            if self.world.g.kind==Kind::Home{
                let cfg=&self.opening_cfg;
                let glow=if !cfg.kitchen_light{0.}else if self.narration.active==2{1.}else{0.36};
                self.room.kitchen_glow=approach(self.room.kitchen_glow,glow,1.6,dt);
                if prev.floor()!=self.elapsed.floor(){self.commands.push(Command::Cue(Sound::Tick));}
                if (prev+12.)%47.>(self.elapsed+12.)%47.{self.commands.push(Command::Cue(Sound::Knock));}
                if prev%180.>self.elapsed%180.{
                    self.drawer=false;self.room.held=false;
                    if cfg.loop_call{self.open=false;}
                }
            }
            if self.world.g.kind==Kind::Parallel&&prev.floor()!=self.elapsed.floor(){
                self.commands.push(Command::Cue(Sound::Tick));
            }
        }
        if self.transition==Passage::Entering{
            self.blend=(self.blend+dt*1.48).min(1.);
            if self.blend>=1.&&self.next.as_ref().is_some_and(|n|n.stream.primed(ORIGIN)){self.settle();}
            return;
        }
        if self.transition==Passage::Leaving{
            self.blend=(self.blend-dt*1.19).max(0.);
            if self.blend<=0.{self.transition=Passage::Idle;}
        }
        if let Some(slot)=controls.tool{
            if !self.world.g.room(){
                match slot{
                    0=>self.tool=Tool::None,
                    1=>self.tool=if self.tool==Tool::Lamp{Tool::None}else{Tool::Lamp},
                    2=>{self.tool=Tool::Camera;self.nav(Nav::Photo);return;}
                    3=>self.tool=if self.tool==Tool::Umbrella{Tool::None}else{Tool::Umbrella},
                    4=>{self.tool=Tool::Compass;self.guide=12.;self.commands.push(Command::Cue(Sound::Chime));}
                    5=>self.tool=if self.tool==Tool::Chalk{Tool::None}else{Tool::Chalk},
                    6=>{
                        self.tool=Tool::Radio;
                        self.commands.push(Command::Cue(Sound::Chime));
                        self.notify(if self.settings.turkish{format!("Radyo  /  {}  ·  {} anomali",uf_ui::world_title(true,&self.world.g.name),self.active_anomalies().len())}
                            else{format!("Radio  /  {}  ·  {} anomalies",self.world.g.name,self.active_anomalies().len())});
                    }
                    7=>self.tool=if self.tool==Tool::Paraglider{Tool::None}else{Tool::Paraglider},
                    8=>self.tool=if self.tool==Tool::Grapple{Tool::None}else{Tool::Grapple},
                    9=>self.tool=if self.tool==Tool::Spyglass{Tool::None}else{Tool::Spyglass},
                    250=>self.tool=self.tool.cycle(-1),
                    251=>self.tool=self.tool.cycle(1),
                    _=>{}
                }
                if self.run.battery_spent>=1.&&matches!(self.tool,Tool::Lamp|Tool::Compass){
                    self.tool=Tool::None;self.notify("The battery is flat.");
                }else if slot!=2&&slot!=6&&self.tool!=Tool::None{self.notify(self.tool.label());}
                if slot==1{self.commands.push(Command::Event{name:if self.tool==Tool::Lamp{"switch_on"}else{"switch_off"},pan:0.,gain:0.5});}
            }
        }
        let frame=origin(&self.world.g,self.player.pos);
        if controls.grab&&!self.world.g.room(){
            let p_now=self.player.pos.render(frame);
            let eye_now=p_now+vy(self.player.eye);
            if self.bodies.held.is_some(){
                if self.bodies.throw(self.player.forward(),11.5){self.commands.push(Command::Cue(Sound::Click));}
            }else if self.tool==Tool::Chalk{
                let mark=p_now+self.player.forward().xz().extend(0.).xzy().normalize_or_zero()*0.9;
                let mh=uf_world::height(&self.world.g,frame,mark.x,mark.z)+0.04;
                if self.chalk_points.len()<64{
                    self.chalk_points.push([mark.x,mh,mark.z]);
                    self.run.chalk_marks.insert(self.world.g.id,self.chalk_points.clone());
                }
                self.commands.push(Command::Cue(Sound::Click));
            }else if self.bodies.grab(eye_now,self.player.forward(),3.4){
                self.commands.push(Command::Cue(Sound::Click));
            }
        }
        let g=&self.world.g;
        let mut walk=controls.walk;
        if self.room.held{walk=Input::default();}
        if self.narration.hanging{
            if walk.jump||(self.narration.hang_time>0.28&&walk.axes.length_squared()>0.){self.narration.hanging=false;}
            else{return}
        }
        if self.player.mode==Mode::Sit&&(walk.axes.length_squared()>0.0||walk.jump){self.player.mode=Mode::Ground;}
        if g.flat(){let d=walk.axes.x+walk.axes.y;if d.abs()>0.1{self.direction=d.signum();}}
        let env=self.env_modifiers();
        if self.world.ready(frame)&&self.player.tick_with_env(walk,g,frame,&self.solids,env,|x,z|uf_world::height(g,frame,x,z))&&self.step_cooldown<=0.{
            let surface=if self.player.mode==Mode::Swim{7}else{match g.kind{
                Kind::Home|Kind::Parallel|Kind::Rooms=>1,Kind::Grove|Kind::Pixel=>6,Kind::Void=>13,
                Kind::Tower=>8,Kind::Cave|Kind::Dune=>5,_=>4,
            }};
            self.step_cooldown=0.188;self.commands.push(Command::SurfaceStep{surface,run:walk.run});
        }
        if !self.bodies.bodies.is_empty(){
            let p_now=self.player.pos.render(frame);
            let carry=p_now+vy(self.player.eye)+self.player.forward()*1.55;
            self.bodies.step(dt,p_now,carry,9.81*g.gravity*env.gravity_scale,g.water(),&self.solids,&|x,z|uf_world::height(g,frame,x,z));
            for ev in self.bodies.impacts.drain(..){
                self.commands.push(Command::Impact{mat_a:ev.mat_a,mat_b:ev.mat_b,impulse:ev.speed,mass:1.0,pan:0.});
            }
        }
        self.reverb_timer+=dt;
        if self.reverb_timer>=0.25{
            self.reverb_timer=0.;
            let (rt60,wet)=self.estimate_sabine_rt60(self.player.pos.render(frame)+vy(1.4));
            if (rt60-self.last_rt60).abs()>0.08{
                self.last_rt60=rt60;
                self.commands.push(Command::Reverb{rt60,wet});
            }
        }
        let feet=self.player.pos.render(frame);
        let anchor_local=vec3(8.5,1.2,13.5)-offset(ORIGIN,frame);
        let looking_at_anchor=self.player.forward().dot((anchor_local-feet-vy(self.player.eye)).normalize_or_zero())>0.35;
        if !self.was_staring_anchor&&looking_at_anchor{
            self.gaze_shift_angle=(self.gaze_shift_angle+0.42)%TAU;
        }
        self.was_staring_anchor=looking_at_anchor;
        let cross=match g.kind{
            Kind::Home=>self.room.open>0.69&&feet.z< -2.026&&feet.x.abs()<0.79,
            Kind::Parallel=>self.room.exit>0.69&&feet.z>2.267&&feet.x.abs()<0.61,
            _=>self.gate.is_some_and(|(q,_)|{
                let a=rot(g.gate_yaw())*(feet+vy(self.player.eye)-q);
                if g.flat(){a.x.abs()<0.51&&a.y.abs()<1.74}
                else if g.space(){a.xy().length()<2.24&&a.z.abs()<0.74}
                else{a.x.abs()<1.016&&a.z.abs()<0.41&&a.y.abs()<1.72}
            }),
        };
        if self.save_timer>=120.{self.checkpoint();}
        if cross{self.cross();}
    }
    fn camera(&mut self,dt:f32){
        let g=&self.world.g;let frame=origin(g,self.player.pos);
        let p=self.player.pos.render(frame);
        let mut eye=self.player.camera(self.accum/DT,self.settings.bob).render(frame);
        let mut forward=self.player.forward();let mut ortho=0.;
        let mut fov=self.settings.fov+self.player.sprint*5.;
        if self.tool==Tool::Spyglass{fov=(fov*0.58).clamp(32.,68.);}
        if g.flat(){eye=p+vec3(1.71,1.88,11.);forward=Vec3::NEG_Z;ortho=4.66;}
        let mut focus=if g.room(){4.52}else{19.};
        for b in &self.solids{if let Some(d)=b.ray(eye,forward){if d>0.16{focus=f32::min(focus,d);}}}
        if let Some(obj)=self.target{focus=eye.distance(center(&obj.area)).max(0.34);}
        if !g.room()&&forward.y< -0.037&&!g.space(){focus=focus.min((self.player.eye/-forward.y).abs());}
        if self.room.held{focus=0.48;fov-=7.;}
        let crossing_dim=self.next.as_ref().is_some_and(|n|n.stream.g.flat()!=g.flat());
        if crossing_dim&&self.blend>0.001&&!self.settings.calm{
            // MX-12 3D<->2D dolly-zoom morph keeping apparent gate scale steady while narrowing FOV.
            let m=ease(self.blend);
            let target_fov=if !g.flat(){fov*(1.-m)+4.*m}else{fov*m+4.*(1.-m)};
            let d0=focus.clamp(2.,12.);
            let pull=(d0*(fov.to_radians()*0.5).tan()/(target_fov.to_radians()*0.5).tan()-d0).clamp(0.,18.);
            eye-=forward*pull*m;
            fov=target_fov;
            ortho=if g.flat(){4.66*(1.-m)}else{4.66*m};
        }
        self.focused+=(focus-self.focused)*(1.-(-dt*6.4).exp());
        let mut aperture=self.settings.dof;let mut exposure=if g.room(){0.84}else if matches!(g.family,4|5|6){0.794}else{0.91};
        let mut recipe_override=None;
        let mut sun_elev_override=None;
        if self.screen==Screen::Photo{
            eye=self.photo.pos.render(frame);forward=dir(self.photo.yaw,self.photo.pitch);
            self.focused=self.photo.focus;aperture=self.photo.aperture;exposure=self.photo.exposure;
            recipe_override=self.photo.recipe;
            sun_elev_override=Some(self.photo.sun_elev);
        }
        if g.kind==Kind::Home&&!self.settings.calm{exposure*=1.-0.16*smooth(179.6,180.,self.elapsed%180.);}
        let gate=self.gate.map_or(Vec3::ZERO,|(q,_)|q);
        let visible=(if g.kind==Kind::Home{self.room.open}else if g.kind==Kind::Parallel{self.room.exit}else{1.})*smooth(9.,4.7,self.gate_dist);
        let active=self.active_anomalies();
        let cat=gen_anomaly::AnomalyCatalog::global();
        let has_bubble=active.iter().any(|&id|cat.get(id).is_some_and(|d|d.effect=="StyleBubble"));
        let has_gaze=active.iter().any(|&id|cat.get(id).is_some_and(|d|d.effect=="GazeShift"));
        let anchor_c=vec3(8.5,1.2,13.5)-offset(ORIGIN,frame);
        let style_bubble=if has_bubble{[anchor_c.x,anchor_c.y,anchor_c.z,12.0]}else{[0.;4]};
        let anomaly_fx=(active.first().copied().unwrap_or(0) as u32)|((g.anomaly as u32)<<16);
        self.view=View{origin:frame,eye,forward,up:Vec3::Y,fov,ortho,time:self.elapsed*g.time_scale,focus:self.focused,
            aperture,exposure,passage:if self.portal_mode_override.is_some(){ease(self.blend)}else{0.},gate,gate_on:visible,grain:self.settings.grain,calm:self.settings.calm,vision:self.settings.vision,
            style_debug:self.style_debug,recipe_override,sun_elev_override,portal_transition:self.last_portal_mode.max(g.portal_transition),anomaly_fx,style_bubble};
        self.live.clear();self.lights.clear();
        if frame==ORIGIN{memories::draw(g,&mut self.live,&mut self.lights,self.elapsed);}
        if has_gaze&&!g.room()&&!g.flat(){
            let start=self.live.index();
            let q_rot=rot(self.gaze_shift_angle);
            self.live.block(vy(0.9),vec3(0.58,1.8,0.42),g.accent,gen_core::mat::STONE_ASHLAR);
            self.live.transform(start,anchor_c+vx(2.2),q_rot,Vec3::ONE);
        }
        if (self.tool==Tool::Lamp||self.tool==Tool::Lantern)&&!g.room(){
            self.lights.push(Light{pos:eye+forward*0.42-vy(0.14),color:if self.tool==Tool::Lantern{0xffe0a8}else{0xffca7a},power:2.6,radius:14.0});
        }
        for b in &self.bodies.bodies{
            let first=self.live.index();
            self.live.block(Vec3::ZERO,b.half_extents*2.,b.color,b.material);
            self.live.transform(first,b.pos,b.rot,Vec3::ONE);
        }
        for &[cx,cy,cz] in &self.chalk_points{
            self.live.ring(vec3(cx,cy,cz),Vec3::Y,0.28,0.035,0xf7f2d4,gen_core::mat::EMIT,10);
        }
        if g.room(){
            gen_interior::animate(&mut self.live,g,&self.layout,&self.room,self.elapsed);
            if self.room.held{gen_interior::cup(&mut self.live,eye+forward*0.464-vy(0.034),self.held_angle-self.player.yaw);}
            if self.room.open>0.0&&g.kind==Kind::Home{self.lights.push(Light{pos:vec3(0.,1.47,-1.43),color:0x85ceff,power:1.2*self.room.open,radius:2.56});}
        }else if g.flat(){
            gen_flat2d::distant(&mut self.live,g,frame,eye,self.elapsed);
            gen_flat2d::figure(&mut self.live,p,self.elapsed,self.player.stride,self.player.velocity.x.abs(),self.direction,!self.player.grounded,self.player.crouched);
        }else{
            gen_fauna::animate(&mut self.live,g,frame,p,self.view.time,self.gate.map(|v|v.0),self.settings.tier);
            if g.kind==Kind::Urban&&g.populated{
                uf_world::gen_city::crowd::emit_animated_crowd(&mut self.live,g,frame,p,self.view.time,self.settings.tier,uf_world::gen_city::crowd::PresenceMode::Unseen);
                uf_world::gen_city::traffic::emit_animated_traffic_and_animals(&mut self.live,g,frame,p,self.view.time,self.settings.tier);
            }
            if g.space()&&frame==ORIGIN{gen_space::orrery(&mut self.live,g,self.elapsed);}
        }
        if let Some(next)=self.next.as_mut().filter(|_|visible>0.001){
            let dst=&next.stream.g;let walker=reset_player(dst);let mut pos=walker.pos.render(ORIGIN)+vy(1.45);
            let mut look=walker.forward();
            next.live.clear();
            if dst.flat(){
                pos+=vec3(1.7,0.43,11.);look=Vec3::NEG_Z;
                gen_flat2d::distant(&mut next.live,dst,ORIGIN,pos,self.elapsed);
            }else{
                let angle=if g.room(){PI}else{g.gate_yaw()};
                let q=rot(angle);
                if !g.flat(){look=q*forward;pos+=q*((eye-gate)*vec3(0.68,0.59,0.21));}
                if let Some(layout)=&next.layout{gen_interior::animate(&mut next.live,dst,layout,&RoomState::default(),self.elapsed);}
            }
            next.view=View{eye:pos,forward:look,origin:ORIGIN,time:self.elapsed,ortho:if dst.flat(){4.66}else{0.},gate_on:0.,fov,..Default::default()};
        }
    }
    pub fn scene(&self)->Scene<'_>{self.world.scene(self.view,&self.live,&self.lights)}
    pub fn preview(&self)->Option<Scene<'_>>{
        self.next.as_ref().filter(|n|self.view.gate_on>0.001&&n.stream.ready(ORIGIN)).map(|n|n.stream.scene(n.view,&n.live,&[]))
    }
    pub fn update(&mut self,dt:f32,controls:Controls){
        let dt=dt.clamp(0.,0.125);
        if self.screen!=Screen::Play{self.pending=Controls::default();}
        if self.screen==Screen::Lines{self.narration.preview_age+=dt;}
        self.toast_time=(self.toast_time-dt).max(0.);self.subtitle_wait+=dt;
        if self.screen==Screen::Title{
            self.elapsed+=dt;self.view.time=self.elapsed;
        }else if self.screen==Screen::Play{
            // Input edges must reach one fixed tick even on very fast displays.
            self.accum+=dt;let mut control=controls;
            control.interact|=self.pending.interact;
            control.find|=self.pending.find;
            control.grab|=self.pending.grab;
            control.tool=control.tool.or(self.pending.tool);
            control.walk.jump|=self.pending.walk.jump;
            while self.accum>=DT{
                self.accum-=DT;self.tick(control);control.interact=false;control.walk.jump=false;control.find=false;control.grab=false;control.tool=None;
            }
            self.pending=control;
        }else if self.screen==Screen::Photo{
            let f=dir(self.photo.yaw,self.photo.pitch);let side=f.cross(Vec3::Y).normalize_or_zero();
            let k=controls.walk;
            let v=side*k.axes.x+f*k.axes.y+vy(k.up as u8 as f32-k.descend as u8 as f32);
            let delta=v*dt*if k.run{7.6}else{2.4};
            let home=self.player.pos.moved(glam::DVec3::Y*1.45);
            let limit=if self.world.g.room(){1.6}else{30.};
            let off=self.photo.pos.moved(delta.as_dvec3()).delta(home).clamp_length_max(limit);
            self.photo.pos=home.moved(off);
        }
        if self.screen!=Screen::Title{
            self.world.tick(&self.workers,self.player.pos,self.player.forward(),self.player.velocity,self.settings.tier,false);
            if let Some(n)=&mut self.next{n.stream.tick(&self.workers,spawn(&n.stream.g).0,n.view.forward,Vec3::ZERO,0,true);}
            if let Some(s)=self.retired.last_mut(){
                for _ in 0..8{if s.tiles.pop_first().is_none(){break}}
                if s.tiles.is_empty(){self.retired.pop();}
            }
            if self.screen==Screen::Play&&self.run.room_zero_sealed&&!self.gallery&&self.store.is_some(){
                self.thumb_timer+=dt;
                if self.thumb_timer>=1.62&&self.thumb_timer<1000.{self.thumbnail=true;self.thumb_timer=1001.;}
            }
            self.camera(dt);
        }else{
            self.live.clear();gen_interior::animate(&mut self.live,&self.world.g,&self.layout,&self.room,self.elapsed);
            self.view.eye=vec3(-0.82,1.38,1.62);self.view.forward=dir(0.52+0.022*(self.elapsed*0.14).sin(),-0.046);self.view.aperture=1.82;
            self.view.focus=1.03;self.view.fov=82.;self.view.exposure=0.71;
        }
        let feet=self.player.pos.render(ORIGIN);
        let fwd=self.player.forward();
        let right=fwd.cross(Vec3::Y).normalize_or_zero();
        self.commands.push(Command::Listener{pos:[feet.x,feet.y+self.player.eye,feet.z],forward:[fwd.x,fwd.y,fwd.z],right:[right.x,right.y,right.z]});
        self.commands.push(Command::Pan(self.pan));
        self.commands.push(Command::Levels{voice:self.settings.speech,effects:self.settings.effects,environment:self.environment()});
        self.commands.push(Command::Mix{master:self.settings.volume,music:self.settings.music,bed:self.settings.ambience,
            gate:smooth(12.,1.,self.gate_dist),water:self.player.mode==Mode::Swim,paused:self.screen!=Screen::Play});
    }
    pub fn departure_alpha(&self)->f32{if self.narration.active==1{self.narration.alpha()}else{0.}}
}
#[cfg(test)]
mod exp2_wave1_tests{
    use super::*;
    #[test]
    fn fresh_start_twenty_new_games(){
        let dir=std::env::temp_dir().join(format!("unfound-fresh-{}",uf_save::universe_seed()));
        let store=Store{base:dir.clone()};
        let cat=Catalog::default();
        let mut keys=std::collections::HashSet::new();
        let mut prev_pair=None;
        for _ in 0..20{
            let mut g=Game::new(cat.clone(),Settings::default(),Some(store.clone()),None);
            g.begin(false);
            assert!(keys.insert(g.run.universe_key),"duplicate OS universe_key across new games");
            let pair=(g.world.g.room_shape,g.world.g.season);
            if let Some(prev)=prev_pair{assert_ne!(pair,prev,"consecutive start repeated exact shape+season");}
            prev_pair=Some(pair);
        }
        // Determinism: walking same Threshold twice from same key gives identical world identity
        let k=WorldKey::from_seed_text("SEEDED-WALK-TEST");
        let w1=k.threshold_destination(42);
        let w2=k.threshold_destination(42);
        assert_eq!(w1,w2);
        assert_eq!(Tool::ALL.len(),21);
        let mut picked:Vec<Tool>=Vec::with_capacity(21);
        let mut cur=Tool::None;
        for _ in 0..21{cur=cur.cycle(1);picked.push(cur);}
        assert_eq!(picked.len(),21);
        assert_eq!(cur,Tool::None);
        let _=std::fs::remove_dir_all(dir);
    }
    #[test]
    fn narrative_english_and_no_home_promise(){
        let s=Strings::load();
        assert!(s.inner_voice.len()>=96,"expected >=96 inner voice lines, got {}",s.inner_voice.len());
        assert!(s.inner_voice_pe.len()>=16,"expected >=16 PE lines, got {}",s.inner_voice_pe.len());
        for line in s.inner_voice.iter().chain(s.inner_voice_pe.iter()){
            let lower=line.to_ascii_lowercase();
            assert!(!lower.contains("way home")&&!lower.contains("back home")&&!lower.contains("return home"),"forbidden home promise in: {line}");
            assert!(!lower.contains("earth"),"PE line should never name Earth directly: {line}");
            assert!(line.chars().all(|c|c.is_ascii()||c=='—'||c=='–'),"non-English char in: {line}");
        }
    }
}
