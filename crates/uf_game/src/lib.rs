#![forbid(unsafe_code)]
use gen_core::*;
use gen_interior::{Layout,RoomState};
use uf_audio::{Command,Sound};
use uf_physics::{Walker,Input,Mode,DT};
use uf_world::{Stream,Workers,origin,spawn,gate_name};
use uf_save::{Universe,Pose,Settings,Store};
pub use uf_physics::Input as Movement;
pub use uf_ui::{Canvas,Fonts};
mod interface;
pub mod simulation;
pub use interface::{Nav,Metrics};

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Screen{Title,Play,Pause,Settings,Controls,Atlas,Photo,Universes}
#[derive(Default,Clone,Copy)]
pub struct Controls{pub walk:Input,pub interact:bool,pub find:bool}
#[derive(Clone,Copy,Debug)]
pub struct Camera{pub pos:WorldPos,pub yaw:f32,pub pitch:f32,pub focus:f32,pub aperture:f32,pub exposure:f32,pub hide:bool}
impl Default for Camera{fn default()->Self{Self{pos:WorldPos::default(),yaw:0.,pitch:0.,focus:5.,aperture:1.,exposure:1.,hide:false}}}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Passage{Idle,Entering,Leaving}
pub struct Destination{
    pub stream:Stream,pub live:Mesh,pub view:View,pub id:u64,layout:Option<Layout>,
}
pub struct Game{
    pub run:Universe,pub world:Stream,pub next:Option<Destination>,pub catalog:Catalog,pub player:Walker,pub settings:Settings,pub screen:Screen,pub store:Option<Store>,
    pub room:RoomState,pub saved:Option<Universe>,pub selection:usize,pub page:usize,pub elapsed:f32,pub quit:bool,pub screenshot:bool,
    pub view:View,pub live:Mesh,pub lights:Vec<Light>,pub debug:u8,pub photo:Camera,pub gallery:bool,pub binding:Option<usize>,
    pub commands:Vec<Command>,pub dirty_settings:bool,pub thumbnail:bool,pub thumbnail_visible:bool,pub started:bool,pub archive:Vec<(u64,usize,String)>,
    pub caption:String,pub caption_time:f32,pub toast:String,pub toast_time:f32,pub want_clear:bool,pub gamepad:bool,
    economy:bool,workers:Workers,retired:Vec<Stream>,layout:Layout,prev_screen:Screen,return_screen:Screen,near:Vec<Object>,solids:Vec<Aabb>,target:Option<Object>,
    gate:Option<(Vec3,u64)>,gate_dist:f32,guide:f32,focused:f32,stare:Option<Action>,gaze:f32,held_angle:f32,
    open:bool,drawer:bool,door:bool,handle:f32,transition:Passage,blend:f32,accum:f32,save_timer:f32,thumb_timer:f32,
    pending:Controls,skip:bool,pan:f32,timer:f32,direction:f32,subtitle_wait:f32,step_cooldown:f32,selected_seed:Option<u64>,checkpoint_error:bool,
}
fn pose(player:&Walker)->Pose{Pose::new(player.pos,player.yaw,player.pitch)}
fn reset_player(g:&Genome)->Walker{
    let(p,yaw)=spawn(g);let mut v=Walker::new(p,yaw);
    v.pitch=match g.kind{Kind::Home=>-0.061,Kind::Parallel=>0.023,Kind::Urban=>0.105,Kind::Tower=>0.065,Kind::Void=>0.015,_=>0.028};v
}
fn center(b:&Aabb)->Vec3{(b.lo+b.hi)*0.5}
fn approach(x:f32,y:f32,speed:f32,dt:f32)->f32{x+(y-x).clamp(-dt*speed,dt*speed)}
fn departure_text()->String{
    let s=include_str!("../../../assets/strings/en.ron");
    s.lines().find_map(|l|l.trim().strip_prefix("departure_line: ")).unwrap().trim_end_matches(',').trim_matches('"').to_string()
}
impl Game{
    pub fn new(catalog:Catalog,settings:Settings,store:Option<Store>,seed:Option<u64>)->Self{
        let saved=store.as_ref().and_then(Store::load);
        let g=Genome::home();
        let player=reset_player(&g);
        let layout=Layout::load(&g);
        let run=Universe::new(seed.unwrap_or_else(uf_save::universe_seed),pose(&player));
        let mut this=Self{run,world:Stream::room(g),next:None,catalog,player,settings,screen:Screen::Title,store,
            saved,room:RoomState::default(),selection:0,page:0,elapsed:0.,quit:false,screenshot:false,view:View::default(),live:Mesh::default(),lights:vec![],debug:0,
            photo:Camera::default(),gallery:false,binding:None,commands:vec![],dirty_settings:false,thumbnail:false,thumbnail_visible:false,started:false,archive:vec![],
            caption:departure_text(),caption_time:20.,toast:String::new(),toast_time:0.,want_clear:false,gamepad:false,
            economy:false,workers:Workers::new(std::thread::available_parallelism().map_or(3,|n|n.get().saturating_sub(2).clamp(1,4)),32),
            retired:vec![],layout,prev_screen:Screen::Title,return_screen:Screen::Play,near:vec![],solids:vec![],target:None,gate:None,
            gate_dist:f32::INFINITY,guide:0.,focused:3.6,stare:None,gaze:0.,held_angle:0.,open:false,drawer:false,door:false,handle:0.,
            transition:Passage::Idle,blend:0.,accum:0.,save_timer:0.,thumb_timer:0.,pending:Controls::default(),skip:false,pan:0.,timer:0.,direction:1.,subtitle_wait:0.,step_cooldown:0.,
            selected_seed:seed,checkpoint_error:false};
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
            if !u.valid(){self.notify("This journey could not be restored.");return}
            self.run=u;
        }else{
            let seed=self.selected_seed.take().unwrap_or(self.run.universe_seed);
            if let Some(u)=self.store.as_ref().and_then(|s|s.load_seed(seed)){
                self.run=u;
            }else if self.store.as_ref().is_some_and(|s|s.sealed(seed)){self.notify("The old room is sealed. No intact checkpoint remains.");return}
            else{self.run=Universe::new(seed,pose(&reset_player(&Genome::home())));}
        }
        let g=self.run.current.clone();
        self.player=Walker::new(self.run.position.pos(),self.run.position.yaw);self.player.pitch=self.run.position.pitch;
        self.world=Stream::new(g.clone());self.world.economy=self.economy;let anchor=origin(&g,self.player.pos);
        self.world.blocking(anchor,if g.room(){0}else{1},self.settings.tier);
        self.layout=Layout::load(&g);self.open=self.run.opened&&g.kind==Kind::Home;self.door=self.run.opened&&g.kind==Kind::Parallel;
        self.drawer=self.run.drawer;
        self.room=RoomState{open:self.open as u8 as f32,exit:self.door as u8 as f32,drawer:self.drawer as u8 as f32,..Default::default()};
        self.next=None;self.transition=Passage::Idle;self.caption_time=10.;self.started=true;self.screen=Screen::Play;
        self.commands.push(Command::World{seed:g.id,family:g.family});self.elapsed=self.run.elapsed as f32;
        self.page=self.run.atlas.len().saturating_sub(1);self.thumb_timer=0.;self.timer=0.;self.gate=None;self.checkpoint();
        self.update(0.,Controls::default());
    }
    pub fn gallery_world(&mut self,f:u8,seed:u64,blocking:bool){
        self.store=None;self.gallery=true;self.started=true;self.screen=Screen::Play;
        let g=match f{0=>Genome::home(),65=>self.catalog.parallel(seed),66=>Genome::test(true),67=>Genome::test(false),_=>self.catalog.showcase(f.clamp(1,64),seed)};
        self.player=reset_player(&g);self.layout=Layout::load(&g);
        self.run=Universe::new(seed,pose(&self.player));
        if !g.room()||g.kind==Kind::Parallel{
            self.run.room_zero_sealed=true;let _=self.run.enter(&g,pose(&self.player),&self.catalog);
        }
        self.world=Stream::new(g.clone());self.world.economy=self.economy;
        let r=if g.room(){0}else if !blocking{1}else if g.flat()||g.kind==Kind::Rooms{2}else if g.volume(){3}else{5};
        self.world.blocking(ORIGIN,r,self.settings.tier);
        self.room=RoomState::default();self.door=false;self.open=false;self.drawer=false;self.next=None;self.transition=Passage::Idle;self.blend=0.;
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
        if g.room(){
            if self.room.open<0.72{self.solids.push(Aabb::new(vec3(0.,1.21,-1.686),vec3(1.66,2.45,0.137)));}
            if self.room.exit<0.72{self.solids.push(Aabb::new(vec3(0.,1.21,2.43),vec3(1.33,2.45,0.136)));}
        }
        if g.flat(){
            // Platforms are one-way. The uninterrupted paper edge is the accessible route.
            self.solids.retain(|b|b.hi.y<=feet.y+0.025&&self.player.velocity.y<=0.01&&b.hi.y<2.);
        }
        let eye=feet+vy(self.player.eye);let d=self.player.forward();
        self.gate=self.near.iter().filter(|o|matches!(o.action,Action::Portal|Action::Exit|Action::Wardrobe))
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
        let g=if self.world.g.kind==Kind::Home{self.catalog.parallel(self.run.universe_seed)}
            else{self.catalog.next(&self.world.g,id,self.run.atlas.len(),&self.run.recent_genomes)};
        let mut stream=Stream::new(g);stream.economy=self.economy;
        if stream.g.room(){stream.blocking(ORIGIN,0,0);}
        let layout=stream.g.room().then(||Layout::load(&stream.g));
        self.next=Some(Destination{stream,live:Mesh::default(),view:View::default(),id,layout});
    }
    fn open_or_use(&mut self){
        if self.player.mode==Mode::Sit{self.player.mode=Mode::Ground;self.commands.push(Command::Cue(Sound::Seat));return}
        if self.room.held{self.room.held=false;self.commands.push(Command::Cue(Sound::Click));return}
        let Some(obj)=self.target else{return};
        let sound=match obj.action{
            Action::Wardrobe=>{if self.open{return}self.open=true;Sound::Wardrobe}
            Action::Exit=>{if self.door{return}self.door=true;Sound::Wardrobe}
            Action::Hall=>{self.handle=0.42;Sound::Handle}
            Action::Sit=>{self.player.mode=Mode::Sit;Sound::Seat}
            Action::Drawer=>{self.drawer=!self.drawer;Sound::Drawer}
            Action::Pick=>{self.room.held=true;self.held_angle=0.;Sound::Click}
            Action::Clock=>Sound::Tick,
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
    fn cross(&mut self){
        if self.transition!=Passage::Idle{return}
        self.arm();
        if self.next.is_none(){return}
        self.transition=Passage::Entering;self.blend=0.;
        self.commands.push(Command::Cue(Sound::Cross));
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
        self.open=false;self.drawer=false;self.door=false;self.handle=0.;self.gaze=0.;self.stare=None;self.skip=false;
        self.transition=Passage::Leaving;self.blend=1.;self.elapsed=0.;self.timer=0.;self.thumb_timer=0.;self.focused=if g.room(){3.66}else{14.};
        self.commands.push(Command::World{seed:g.id,family:g.family});
        if first{self.caption_time=0.;self.subtitle_wait=0.;self.commands.push(Command::Cue(Sound::Close));}
        self.page=self.run.atlas.len().saturating_sub(1);
        self.checkpoint();
    }
    fn tick(&mut self,controls:Controls){
        let dt=DT;let prev=self.elapsed;self.elapsed+=dt;self.timer+=dt;self.run.tick(dt as f64);
        self.caption_time+=dt;self.save_timer+=dt;self.guide=(self.guide-dt).max(0.);
        self.step_cooldown=(self.step_cooldown-dt).max(0.);
        self.gather();self.arm();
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
                if prev.floor()!=self.elapsed.floor(){self.commands.push(Command::Cue(Sound::Tick));}
                if (prev+12.)%47.>(self.elapsed+12.)%47.{self.commands.push(Command::Cue(Sound::Knock));}
                if prev%180.>self.elapsed%180.{self.drawer=false;self.room.held=false;}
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
        let g=&self.world.g;let frame=origin(g,self.player.pos);
        let mut walk=controls.walk;
        if self.room.held{walk=Input::default();}
        if self.player.mode==Mode::Sit&&(walk.axes.length_squared()>0.0||walk.jump){self.player.mode=Mode::Ground;}
        if g.flat(){let d=walk.axes.x+walk.axes.y;if d.abs()>0.1{self.direction=d.signum();}}
        if self.world.ready(frame)&&self.player.tick(walk,g,frame,&self.solids,|x,z|uf_world::height(g,frame,x,z))&&self.step_cooldown<=0.{
            self.step_cooldown=0.188;self.commands.push(Command::Cue(Sound::Step));
        }
        let feet=self.player.pos.render(frame);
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
        if g.flat(){eye=p+vec3(1.71,1.88,11.);forward=Vec3::NEG_Z;ortho=4.66;}
        let mut focus=if g.room(){4.52}else{19.};
        for b in &self.solids{if let Some(d)=b.ray(eye,forward){if d>0.16{focus=f32::min(focus,d);}}}
        if let Some(obj)=self.target{focus=eye.distance(center(&obj.area)).max(0.34);}
        if !g.room()&&forward.y< -0.037&&!g.space(){focus=focus.min((self.player.eye/-forward.y).abs());}
        if self.room.held{focus=0.48;fov-=7.;}
        self.focused+=(focus-self.focused)*(1.-(-dt*6.4).exp());
        let mut aperture=self.settings.dof;let mut exposure=if g.room(){0.84}else if matches!(g.family,4|5|6){0.794}else{0.91};
        if self.screen==Screen::Photo{
            eye=self.photo.pos.render(frame);forward=dir(self.photo.yaw,self.photo.pitch);
            self.focused=self.photo.focus;aperture=self.photo.aperture;exposure=self.photo.exposure;
        }
        if g.kind==Kind::Home&&!self.settings.calm{exposure*=1.-0.16*smooth(179.6,180.,self.elapsed%180.);}
        let gate=self.gate.map_or(Vec3::ZERO,|(q,_)|q);
        let visible=(if g.kind==Kind::Home{self.room.open}else if g.kind==Kind::Parallel{self.room.exit}else{1.})*smooth(9.,4.7,self.gate_dist);
        self.view=View{origin:frame,eye,forward,up:Vec3::Y,fov,ortho,time:self.elapsed*g.time_scale,focus:self.focused,
            aperture,exposure,passage:ease(self.blend),gate,gate_on:visible,grain:self.settings.grain,calm:self.settings.calm,vision:self.settings.vision};
        self.live.clear();self.lights.clear();
        if g.room(){
            gen_interior::animate(&mut self.live,g,&self.layout,&self.room,self.elapsed);
            if self.room.held{gen_interior::cup(&mut self.live,eye+forward*0.464-vy(0.034),self.held_angle-self.player.yaw);}
            if self.room.open>0.0{self.lights.push(Light{pos:vec3(0.,1.47,-1.43),color:0x85ceff,power:1.2*self.room.open,radius:2.56});}
        }else if g.flat(){
            gen_flat2d::distant(&mut self.live,g,frame,eye,self.elapsed);
            gen_flat2d::figure(&mut self.live,p,self.elapsed,self.player.stride,self.player.velocity.x.abs(),self.direction,!self.player.grounded,self.player.crouched);
        }else{
            gen_fauna::animate(&mut self.live,g,frame,p,self.view.time,self.gate.map(|v|v.0),self.settings.tier);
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
        self.toast_time=(self.toast_time-dt).max(0.);self.subtitle_wait+=dt;
        if self.screen==Screen::Title{
            self.elapsed+=dt;self.view.time=self.elapsed;
        }else if self.screen==Screen::Play{
            // Input edges must reach one fixed tick even on very fast displays.
            self.accum+=dt;let mut control=controls;
            control.interact|=self.pending.interact;
            control.find|=self.pending.find;
            control.walk.jump|=self.pending.walk.jump;
            while self.accum>=DT{
                self.accum-=DT;self.tick(control);control.interact=false;control.walk.jump=false;control.find=false;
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
        self.commands.push(Command::Pan(self.pan));
        self.commands.push(Command::Mix{master:self.settings.volume,music:self.settings.music,bed:self.settings.ambience,
            gate:smooth(12.,1.,self.gate_dist),water:self.player.mode==Mode::Swim,paused:!self.enabled()});
    }
    pub fn departure_alpha(&self)->f32{smooth(0.,0.6,self.caption_time)*smooth(6.3,5.1,self.caption_time)}
}
