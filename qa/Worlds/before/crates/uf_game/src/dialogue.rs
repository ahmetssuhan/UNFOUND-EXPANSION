//! English performances and bilingual subtitles share one script and clock.
use super::*;
use std::sync::OnceLock;
use std::collections::BTreeMap;

#[derive(Debug,Deserialize)]
pub struct Line{pub id:String,pub en:String,pub tr:String,pub context:String}
pub fn lines()->&'static [Line]{
    static DATA:OnceLock<Vec<Line>>=OnceLock::new();
    DATA.get_or_init(||ron::from_str(include_str!("../../../assets/strings/dialogue.ron")).expect("dialogue.ron"))
}
pub fn line(id:u16,take:usize)->&'static Line{
    &lines()[if id==6&&take==1{76}else{(id-1)as usize}]
}
pub fn duration(id:u16,take:usize)->Option<f32>{
    static TIMES:OnceLock<BTreeMap<String,f32>>=OnceLock::new();
    let times=TIMES.get_or_init(uf_audio::voice_times);
    let mut key=line(id,take).id.clone();
    if take>0&&id!=6{key.push_str(&format!("_take{take:02}"));}
    times.get(&key).copied()
}
pub fn voice_key(id:u16,take:usize)->(&'static str,usize){
    (&line(id,take).id,if id==6{0}else{take})
}
pub fn takes(id:u16)->usize{match id{1|2=>3,6=>2,_=>1}}

#[derive(Default)]
pub struct Narration{
    pub active:u16,pub age:f32,pub length:f32,quiet:f32,
    pub preview_age:f32,pub preview_len:f32,pub index:usize,
    pub gaze:u16,pub dwell:f32,pub last_portrait:Option<u64>,
    pub hanging:bool,pub hang_time:f32,pub rest_time:f32,pub ran:bool,
    pending:Option<u16>,pub departing:bool,pub next_scan:f32,
}
impl Narration{
    pub fn alpha(&self)->f32{
        if self.active==0{return 0.}
        smooth(0.,0.14,self.age)*smooth(self.length,self.length-0.24,self.age)
    }
    pub fn caption(&self,tr:bool)->String{
        let id=self.active;
        if id==0{return String::new()}
        let l=line(id,0);
        let full=if tr{l.tr.as_str()}else{l.en.as_str()};
        let cut=match id{
            1=>Some((if tr{"beni asla"}else{"none of them"},0.70)),
            5=>Some((if tr{"Üzgünüm"}else{"Sorry,"},0.63)),
            _=>None,
        };
        if let Some((word,ratio))=cut{
            if let Some(i)=full.find(word){
                return if self.age<self.length*ratio{full[..i].trim()}else{&full[i..]}.to_owned()
            }
        }
        if id==2{format!("{}  ·  {full}",if tr{"Anne"}else{"Mother"})}else{full.into()}
    }
    pub fn previewing(&self)->bool{self.preview_age<self.preview_len}
    pub fn moved(&mut self){
        self.hanging=false;self.hang_time=0.;self.ran=false;self.dwell=0.;self.gaze=0;
        self.rest_time=0.;self.next_scan=0.;
        if !matches!(self.pending,Some(6|11)){self.pending=None;}
    }
}
impl Game{
    pub fn show_lines(&mut self){
        if self.screen==Screen::Lines{self.nav(Nav::Back);return}
        if !matches!(self.screen,Screen::Title|Screen::Pause|Screen::Play){return}
        self.return_screen=self.screen;self.screen=Screen::Lines;
        self.selection=0;self.vo_take=0;
        self.narration.preview_len=0.;
    }
    pub(crate) fn stop_preview(&mut self){
        self.commands.push(Command::Preview(None));
        self.narration.preview_len=0.;
    }
    pub(crate) fn browse(&mut self,n:Nav){
        let id=self.narration.index as u16+1;
        let count=takes(id);
        match n{
            Nav::Left|Nav::Select(1100)=>{self.narration.index=(self.narration.index+75)%76;self.vo_take=0;}
            Nav::Right|Nav::Select(1101)=>{self.narration.index=(self.narration.index+1)%76;self.vo_take=0;}
            Nav::Up|Nav::Select(1102)=>self.vo_take=(self.vo_take+count-1)%count,
            Nav::Down|Nav::Select(1103)=>self.vo_take=(self.vo_take+1)%count,
            Nav::Accept|Nav::Select(1104)=>{
                if self.narration.previewing(){self.stop_preview();return}
                if let Some(length)=duration(id,self.vo_take){
                    self.narration.preview_len=length;self.narration.preview_age=0.;
                    self.commands.push(Command::Preview(Some(voice_key(id,self.vo_take))));
                }
                return;
            }
            _=>return,
        }
        self.stop_preview();
    }
    fn unheard(&self,id:u16)->bool{
        !self.run.seen_vo_lines.contains(&id)||(matches!(id,7|31|57)&&
            self.run.atlas.len().saturating_sub(self.run.voice_last.get(&id).copied().unwrap_or(0))>=30)
    }
    pub(crate) fn queue_line(&mut self,id:u16){
        if self.unheard(id)&&self.narration.pending.is_none(){self.narration.pending=Some(id);}
    }
    fn speak(&mut self,id:u16){
        let l=line(id,0);
        let voice=duration(id,0);
        let estimated=(l.tr.chars().count().max(l.en.chars().count()) as f32/14.+0.92).clamp(3.3,12.);
        let length=voice.unwrap_or(estimated);
        self.narration.active=id;self.narration.age=0.;self.narration.length=length;
        self.narration.quiet=length+if matches!(id,1|2){0.75}else{6.5};
        if !self.run.seen_vo_lines.contains(&id){self.run.seen_vo_lines.push(id);}
        self.run.voice_last.insert(id,self.run.atlas.len());
        if matches!(id,3|15|16|17){self.narration.last_portrait=Some(self.world.g.id);}
        if voice.is_some(){
            let kitchen=id==2;
            self.commands.push(Command::Voice{id:&l.id,take:0,spatial:kitchen.then_some([0.,1.65,3.8]),occlusion:u8::from(kitchen)});
        }
    }
    pub(crate) fn tick_lines(&mut self,dt:f32,controls:Controls){
        let n=&mut self.narration;
        n.age+=dt;n.quiet=(n.quiet-dt).max(0.);
        if n.age>=n.length{n.active=0;}
        n.next_scan-=dt;
        let g=&self.world.g;
        if g.kind==Kind::Home{
            if self.elapsed>=0.58&&self.unheard(2){self.speak(2);}
            return
        }
        if self.narration.departing&&self.caption_time>=self.opening_cfg.boy_vo_delay_s&&self.narration.active==0{
            self.narration.departing=false;
            if self.unheard(1){self.speak(1);}
            return
        }
        if matches!(self.tool,Tool::Lamp|Tool::Compass)&&!g.room(){
            self.run.battery_spent=(self.run.battery_spent+dt/900.).min(1.);
            if self.run.battery_spent>=1.{self.tool=Tool::None;self.notify("The battery is flat.");}
        }
        if self.narration.hanging{self.narration.hang_time+=dt;}
        if self.player.mode==Mode::Sit{self.narration.rest_time+=dt;}
        if controls.walk.run&&self.player.sprint>0.35{self.narration.ran=true;}
        let gaze=self.memory_gaze();
        if gaze!=self.narration.gaze{self.narration.gaze=gaze;self.narration.dwell=0.;}
        if gaze!=0{self.narration.dwell+=dt;}
        if self.narration.next_scan>0.{return}
        self.narration.next_scan=0.15;
        if gaze!=0&&self.narration.dwell>=if matches!(gaze,3|15..=17){2.5}else{1.25}{self.queue_line(gaze);}
        if self.narration.quiet>0.||self.narration.departing{
            if self.narration.pending.is_none()&&self.narration.quiet<4.{
                if let Some(id @ (4|5|19))=self.context_line(controls){self.queue_line(id);}
            }
            return
        }
        if let Some(id)=self.narration.pending.take(){if self.unheard(id){self.speak(id);return}}
        if self.run.battery_spent>=1.&&self.unheard(6){self.speak(6);return}
        if let Some(id)=self.context_line(controls){self.speak(id);}
    }
    pub(crate) fn environment(&self)->[f32;4]{
        let g=&self.world.g;
        if g.space(){return [0.;4]}
        if g.room(){return [0.081,if g.kind==Kind::Home{0.035}else{0.},0.,0.]}
        if g.kind==Kind::Rooms{return [0.047,0.,0.,0.]}
        let rain=if g.weather==2{0.39}else{0.};
        let birds=if matches!(g.kind,Kind::Grove|Kind::Pixel)&&!matches!(g.weather,5|7){0.26}else{0.};
        let river=if self.player.mode==Mode::Swim||matches!(g.family,10|13|15|24|26|59|61|74|86|97|122|174|175){0.32}else{0.};
        [(0.11+g.wind*0.08).clamp(0.1,0.4),birds,river,rain]
    }
    fn memory_gaze(&self)->u16{
        let g=&self.world.g;
        let eye=self.player.pos.render(ORIGIN)+vy(self.player.eye);
        let gazing=|p:Vec3,range:f32,cos:f32|{
            let d=p-eye;d.length()<range&&self.player.forward().dot(d.normalize_or_zero())>cos
        };
        if let Some(p)=memories::portrait(g){
            let already_seen=[3,15,16,17].iter().any(|id|self.run.voice_last.get(id)==Some(&self.run.atlas.len()));
            if !already_seen&&self.narration.last_portrait!=Some(g.id)&&gazing(p,5.,0.986){
                for id in [3,15,16,17]{if self.unheard(id){return id}}
            }
        }
        if g.kind==Kind::Parallel{
            let bed=Vec3::from(self.layout.bed);let desk=Vec3::from(self.layout.desk);
            if gazing(bed+vec3(-0.19,0.928,-0.096),3.,0.984){return 8}
            if gazing(vec3(1.463,0.873,-0.967),3.,0.986){return 7}
            if gazing(bed+vy(0.64),2.4,0.963){return 9}
            if gazing(desk+vec3(-0.053,1.15,0.601),2.7,0.984){return 10}
            if self.stare==Some(Action::Paper){return 22}
        }
        0
    }
    // Conditions are checked in priority order, at most once every 150 ms.
    // A line can only be selected for its associated scene or a matching world event.
    fn context_line(&self,controls:Controls)->Option<u16>{
        let g=&self.world.g;
        let f=g.family;let t=self.elapsed;let hops=self.run.atlas.len();
        if t<1.2{return None}
        let p=self.player.pos.render(ORIGIN);
        let city=g.kind==Kind::Urban;
        let park=memories::park(g)&&p.distance(memories::bars(g))<4.1;
        let cafe=city&&p.distance(memories::cafe(g))<3.7;
        let sky=self.player.pitch>0.41;let night=g.sun[1]<0.13||matches!(f,3|27|109|121|122);
        let moving=self.player.velocity.length()>0.45;
        let nearby=self.gate_dist<4.5;
        let sitting=self.player.mode==Mode::Sit;
        let local=self.player.pos.render(origin(g,self.player.pos));
        let district=city&&g.populated;
        let clock=t*g.time_scale;
        let cats=vec3(10.6,0.4,(clock*0.65).sin()*3.5+16.);
        let looking=|point:Vec3|{
            let delta=point-local-vy(self.player.eye);
            delta.length()<6.&&self.player.forward().dot(delta.normalize_or_zero())>0.91
        };
        let event=events::active_event(g,t,self.settings.calm).map_or(0,|(ev,_)|ev.id);
        let sidewalk=((local.x-16.).abs()-5.55).abs()<1.15||((local.z-16.).abs()-5.55).abs()<1.15;
        let stop=memories::street_scene(g).filter(|_|origin(g,self.player.pos)==ORIGIN);
        macro_rules! cue {($id:literal,$when:expr)=>{if $when&&self.unheard($id){return Some($id)}}}
        cue!(5,hops>=20&&g.strange<0.42&&matches!(g.weather,0|1)&&!g.room()&&!g.space()&&t>6.);
        cue!(25,self.narration.hanging);cue!(26,self.narration.hang_time>=8.);
        cue!(30,sitting&&self.narration.ran&&park);cue!(18,park&&sitting);
        cue!(4,park);cue!(27,park&&night&&t>10.);
        cue!(19,cafe&&self.settings.music>0.&&t>2.);
        cue!(13,city&&(cafe||matches!(f,27|71|119)||event==28||t>8.));
        cue!(12,self.environment()[1]>0.&&self.settings.ambience>0.&&t>3.);
        cue!(14,hops>=2&&hops<12&&t>12.);
        cue!(51,g.space());cue!(59,g.flat());cue!(41,g.kind==Kind::Grove&&t>10.);
        cue!(7,f==5&&nearby);cue!(35,city&&g.weather==2);cue!(29,city&&controls.walk.run&&moving&&t>5.);
        cue!(68,cafe&&t>15.);cue!(38,matches!(f,57|129..=152));cue!(39,matches!(f,27|71|119));
        cue!(32,matches!(f,31|121));cue!(37,city&&night&&sky);cue!(24,city&&nearby&&matches!(f,3|27|71|98));
        cue!(20,g.sun[1]>0.&&g.sun[1]<0.26&&moving&&t>18.);
        cue!(31,district&&sidewalk&&moving&&t>12.);
        if let Some((id,point))=stop{
            if self.unheard(id)&&looking(point+vy(0.8)){return Some(id)}
        }
        cue!(36,district&&self.settings.tier>0&&looking(cats));
        cue!(23,hops>8&&t>32.&&!moving);cue!(42,matches!(f,13|51|59|104|155|161)&&sky);
        cue!(43,g.weather==5);cue!(44,g.kind==Kind::Dune&&g.weather==0&&g.sun[1]<0.5);
        cue!(45,self.environment()[2]>0.&&t>5.);cue!(46,g.kind==Kind::Grove&&sky&&!moving);
        cue!(47,night&&g.weather==6);cue!(48,g.weather==2&&g.wind>0.45);cue!(49,self.player.mode==Mode::Swim&&self.environment()[2]>0.);
        cue!(50,sky&&t>24.&&!g.room());cue!(52,g.space()&&f==45);cue!(53,g.space()&&nearby);
        cue!(54,f>=177||g.scale_tier<0);cue!(55,g.space()&&!moving&&t>14.);cue!(56,g.space()&&sky);
        cue!(57,f==40||g.gravity<0.);cue!(58,f==46);cue!(60,matches!(f,7|23|54)&&!g.room());
        cue!(61,g.weather==9);cue!(62,nearby&&matches!(f,7|41|54)&&t>25.);cue!(63,g.splice!=0&&t>22.);
        cue!(64,matches!(g.style,2|3|7|19|20));cue!(65,hops>=40);cue!(66,!sitting&&self.narration.rest_time>25.);
        cue!(67,nearby&&hops>=4&&t>10.);cue!(69,g.kind==Kind::Cave&&t>12.);
        cue!(70,hops>=10&&t>16.);cue!(71,nearby&&gate_name(g)=="mirror"&&!g.room());
        cue!(72,(g.event_kind==72||(event==56&&g.id%5==0))&&t>10.);cue!(73,hops>=32&&matches!(f,20|32|64|109));cue!(74,(controls.walk.jump||self.player.velocity.y>2.)&&g.kind==Kind::Tower);
        cue!(75,hops>=60);cue!(76,hops>=80&&moving);
        None
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn fixture()->Game{Game::new(Catalog::default(),Settings::default(),None,Some(417))}
    #[test] fn complete_script_and_no_synthetic_voice(){
        assert_eq!(lines().len(),77);
        let mut game=fixture();
        for id in 1..=76u16{
            let line=line(id,0);
            assert_eq!(line.id,format!("VL-{id:03}"));
            assert!(!line.en.is_empty()&&!line.tr.is_empty()&&!line.context.is_empty());
            game.speak(id);
            assert!(game.narration.length>0.);
            assert!(!game.narration.caption(false).is_empty());
            assert!(!game.narration.caption(true).is_empty());
            let recorded=game.commands.drain(..).any(|c|matches!(c,Command::Voice{..}));
            assert_eq!(recorded,duration(id,0).is_some());assert!(!game.unheard(id));
        }
        assert!(line(6,0).tr.contains("odamda"));
        assert!(line(6,1).tr.contains("evde"));
    }
    #[test] fn world_cooldown_and_persistence(){
        let mut game=fixture();
        game.speak(7);game.speak(14);
        let parallel=game.catalog.parallel(15);
        game.run.enter(&parallel,pose(&game.player),&game.catalog).unwrap();
        let page=game.run.atlas[0].clone();
        game.run.atlas.resize(29,page.clone());
        assert!(!game.unheard(7));game.run.atlas.push(page);
        game.run=Universe::decode(&game.run.encode().unwrap()).unwrap();
        assert!(game.unheard(7));assert!(!game.unheard(14));
    }
    #[test] fn archive_does_not_unlock_lines_or_advance_story(){
        let mut game=fixture();game.begin(false);game.update(0.1,Controls::default());
        game.show_lines();let t=game.elapsed;
        for id in 1..=76u16{
            assert_eq!(game.narration.index+1,id as usize);
            for take in 0..takes(id){
                assert_eq!(game.vo_take,take);game.nav(Nav::Accept);
                assert_eq!(game.narration.previewing(),duration(id,take).is_some());
                game.nav(Nav::Down);
            }
            game.update(0.1,Controls::default());game.nav(Nav::Right);
        }
        game.nav(Nav::Back);assert_eq!(game.screen,Screen::Play);
        assert!(game.run.seen_vo_lines.is_empty());assert_eq!(game.elapsed,t);
    }

    #[test] fn main_recordings_respect_scene_and_gaze(){
        let mut game=fixture();
        game.gallery_world(253,161644,false);
        game.player.yaw=PI+0.374;game.player.pitch=0.1;
        for _ in 0..140{game.tick_lines(DT,Controls::default());}
        assert_eq!(game.narration.active,0);
        for _ in 0..28{game.tick_lines(DT,Controls::default());}
        assert_eq!(game.narration.active,3);
        game.player.place(WorldPos::new(ORIGIN,vec3(0.,0.,-0.65)));
        let aim=|game:&mut Game,at:Vec3|{
            let d=at-game.player.pos.render(ORIGIN)-vy(game.player.eye);
            game.player.yaw=d.x.atan2(-d.z);game.player.pitch=(d.y/d.length()).asin();
        };
        aim(&mut game,vec3(1.463,0.873,-0.967));
        assert_eq!(game.memory_gaze(),7);
        let robot=Vec3::from(game.layout.bed)+vec3(-0.19,0.928,-0.096);
        aim(&mut game,robot);
        assert_eq!(game.memory_gaze(),8);
        game.player.yaw=0.;game.player.pitch=0.;
        game.gather();game.open_or_use();
        assert_eq!(game.narration.pending,Some(11));
        let city=game.catalog.showcase(3,161644);
        game.run.enter(&city,pose(&game.player),&game.catalog).unwrap();
        game.world=Stream::new(city);
        game.narration.moved();
        game.elapsed=10.;
        let point=memories::cafe(&game.world.g);
        game.player.place(WorldPos::new(ORIGIN,point+vx(1.)));
        assert_eq!(game.context_line(Default::default()),Some(19));
        game.speak(19);assert_eq!(game.context_line(Default::default()),Some(13));

        let portrait=memories::portrait(&game.world.g).unwrap();aim(&mut game,portrait);
        assert_eq!(game.memory_gaze(),15);
        game.gallery_world(20,188,false);
        game.elapsed=6.;
        game.player.place(WorldPos::new(ORIGIN,memories::bars(&game.world.g)+vx(1.)));
        assert_eq!(game.context_line(Default::default()),Some(4));
        game.speak(4);assert_eq!(game.context_line(Default::default()),Some(12));
        game.run.atlas.resize(21,game.run.atlas[0].clone());
        game.elapsed=20.;
        assert_eq!(game.context_line(Default::default()),Some(5));
        game.run.battery_spent=0.999999;game.tool=Tool::Compass;
        game.narration=Default::default();game.tick_lines(DT,Controls::default());
        assert_eq!(game.narration.active,6);
        game.gallery_world(11,161644,false);game.elapsed=17.;
        game.run.atlas.push(game.run.atlas[0].clone());
        assert_eq!(game.context_line(Default::default()),Some(14));
    }
}
