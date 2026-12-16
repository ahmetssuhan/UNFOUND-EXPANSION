use super::*;
use uf_ui::*;
use uf_save::BIND_NAMES;
#[derive(Default)]
pub struct Metrics{
    pub fps:f32,pub millis:f32,pub cpu_ms:f32,pub triangles:u32,pub draws:usize,pub instances:usize,
    pub lights:usize,pub gpu_mb:usize,pub chunk_kb:usize,pub size:(u32,u32),pub name:String,
}
#[derive(Clone,Copy,Debug)]
pub enum Nav{Up,Down,Left,Right,Accept,Back,Atlas,Photo,Toggle,Select(usize),Hover(usize),Shot,Hide}
const SETTINGS:[&str;28]=["Language / Dil","Subtitles","Voice volume","Sound effects","Quality","Render scale","Adaptive resolution","Depth of field","Film grain","Field of view","Mouse sensitivity","Invert Y","Head movement",
    "Reduced flicker","Color assist","Subtitle size","Subtitle background","Master volume","Music","Ambience","Interaction hints","Fullscreen",
    "Anomaly intensity","High contrast HUD","Real visual preset","Presence mode","Randomness mode","Controls"];
fn short(s:&str)->&str{match s{"ControlLeft"=>"Ctrl","ShiftLeft"=>"Shift","AltLeft"=>"Alt","ArrowLeft"=>"Left","ArrowRight"=>"Right","ArrowUp"=>"Up","ArrowDown"=>"Down",v=>v.strip_prefix("Key").or_else(||v.strip_prefix("Digit")).unwrap_or(v)}}
fn percent(x:f32)->String{format!("{:0.0}%",x*100.)}
fn yes(v:bool)->String{if v{"On"}else{"Off"}.into()}
impl Game{
    pub fn control_name(&self,i:usize)->&str{if self.gamepad{["LS","LS","LS","LS","A","LS","B","X","View","Y","RB"][i]}else{short(&self.settings.controls[i])}}
    fn settings_value(&self,i:usize)->String{
        let s=&self.settings;
        match i{
            0=>return if s.turkish{"Türkçe"}else{"English"}.into(),
            1=>return yes(s.subtitles),2=>return percent(s.speech),3=>return percent(s.effects),_=>{}
        }
        let i=i-4;
        match i{0=>["Low","Medium","High"][s.tier as usize].into(),1=>percent(s.scale),2=>yes(s.dynamic),3=>percent(s.dof),4=>percent(s.grain),5=>format!("{}°",s.fov as i32),
            6=>format!("{:0.2}",s.sensitivity),7=>yes(s.invert),8=>percent(s.bob),9=>yes(s.calm),10=>["Off","Cyan shift","Muted"][s.vision as usize].into(),
            11=>percent(s.subtitle),12=>yes(s.caption_box),13=>percent(s.volume),14=>percent(s.music),15=>percent(s.ambience),16=>yes(s.guide),17=>yes(s.fullscreen),
            18=>percent(s.anomaly_intensity),19=>yes(s.high_contrast),20=>yes(s.real_preset),21=>["Observer","Gentle","Grounded"][s.presence_mode as usize].into(),
            22=>["Personal","Shared","Pure chaos"][s.randomness_mode as usize].into(),_=>"Edit".into()}
    }
    fn adjust(&mut self,sign:f32){
        let s=&mut self.settings;
        let cycle=|v:u8,n:i32|(v as i32+sign as i32).rem_euclid(n)as u8;
        let step=|x:f32,amount:f32,lo:f32,hi:f32|(x+amount*sign).clamp(lo,hi);
        if self.selection<4{
            match self.selection{
                0=>s.turkish=!s.turkish,1=>s.subtitles=!s.subtitles,
                2=>s.speech=step(s.speech,0.05,0.,1.),_=>s.effects=step(s.effects,0.05,0.,1.)
            }
            self.dirty_settings=true;return
        }
        match self.selection-4{
            0=>{s.tier=cycle(s.tier,3);s.scale=[0.75,0.85,1.][s.tier as usize];}
            1=>s.scale=step(s.scale,0.05,0.5,1.),2=>s.dynamic=!s.dynamic,3=>s.dof=step(s.dof,0.1,0.,2.),4=>s.grain=step(s.grain,0.1,0.,1.),
            5=>s.fov=step(s.fov,2.,65.,111.),6=>s.sensitivity=step(s.sensitivity,0.1,0.1,4.),7=>s.invert=!s.invert,8=>s.bob=step(s.bob,0.1,0.,1.),
            9=>s.calm=!s.calm,10=>s.vision=cycle(s.vision,3),11=>s.subtitle=step(s.subtitle,0.1,0.7,1.6),12=>s.caption_box=!s.caption_box,
            13=>s.volume=step(s.volume,0.05,0.,1.),14=>s.music=step(s.music,0.05,0.,1.),15=>s.ambience=step(s.ambience,0.05,0.,1.),
            16=>s.guide=!s.guide,17=>s.fullscreen=!s.fullscreen,18=>s.anomaly_intensity=step(s.anomaly_intensity,0.1,0.,1.),
            19=>s.high_contrast=!s.high_contrast,20=>s.real_preset=!s.real_preset,21=>s.presence_mode=cycle(s.presence_mode,3),
            22=>s.randomness_mode=cycle(s.randomness_mode,3),_=>{self.screen=Screen::Controls;self.selection=0;}
        }
        self.dirty_settings=true;
    }
    pub fn rebind(&mut self,key:String){
        if let Some(i)=self.binding.take(){
            if key=="Escape"{return}
            if matches!(key.as_str(),"F1"|"F2"|"F3"|"F9"|"F11"|"F12"){self.notify("This key is reserved.");return}
            if let Some(j)=self.settings.controls.iter().position(|v|v==&key){self.settings.controls.swap(i,j);}
            else{self.settings.controls[i]=key;}
            self.dirty_settings=true;
        }
    }
    fn menu(&self)->Vec<&'static str>{
        match self.screen{
            Screen::Title=>if self.saved.is_some(){vec!["Continue","Begin anew","Journeys","Voice archive","Settings","Quit"]}else{vec!["Begin","Voice archive","Settings","Quit"]},
            Screen::Pause=>vec!["Resume","Atlas of Worlds","Photo mode","Voice archive","Settings",if self.store.is_some(){"Save and quit"}else{"Quit"}],
            _=>Vec::new()
        }
    }
    fn open_atlas(&mut self){
        self.return_screen=self.screen;self.screen=Screen::Atlas;self.page=self.run.atlas.len().saturating_sub(1);
        self.thumbnail_visible=false;self.selection=0;
    }
    fn open_photo(&mut self){
        self.return_screen=self.screen;self.screen=Screen::Photo;self.selection=0;
        let rec=self.mat_catalog.recipe(self.world.g.light_recipe);
        self.photo=Camera{pos:WorldPos::new(self.view.origin,self.view.eye),yaw:self.player.yaw,pitch:self.player.pitch,focus:self.view.focus,exposure:self.view.exposure,aperture:self.view.aperture,hide:false,recipe:None,sun_elev:rec.sun_elev};
    }
    fn journeys(&mut self){
        self.archive.clear();if let Some(store)=&self.store{
            if let Ok(items)=std::fs::read_dir(&store.base){
                for item in items.flatten(){
                    if let Ok(seed)=u64::from_str_radix(&item.file_name().to_string_lossy(),16){
                        if let Some(u)=store.load_seed(seed){self.archive.push((u.universe_seed,u.atlas.len(),u.current.name));}
                    }
                }
            }
        }
        self.archive.sort_by_key(|v|std::cmp::Reverse(v.1));
        self.screen=Screen::Universes;self.selection=0;
    }
    fn close_menu(&mut self){
        self.binding=None;
        self.screen=match self.screen{
            Screen::Title=>Screen::Title,Screen::Play=>{self.checkpoint();Screen::Pause},Screen::Pause=>Screen::Play,
            Screen::Settings=>self.prev_screen,Screen::Controls=>Screen::Settings,Screen::Atlas|Screen::Photo=>self.return_screen,
            Screen::Universes=>Screen::Title,
            Screen::Lines=>{self.stop_preview();self.vo_take=0;self.return_screen},
        };self.selection=0;
    }
    pub fn nav(&mut self,event:Nav){
        if self.binding.is_some(){if matches!(event,Nav::Back){self.binding=None;}return}
        if matches!(event,Nav::Back|Nav::Select(1000)){self.close_menu();return}
        if matches!(event,Nav::Toggle){self.settings.fullscreen=!self.settings.fullscreen;self.dirty_settings=true;return}
        if matches!(event,Nav::Shot)&&self.enabled(){self.screenshot=true;return}
        if self.screen==Screen::Lines{self.browse(event);return}
        if self.screen==Screen::Play{
            match event{Nav::Atlas=>self.open_atlas(),Nav::Photo=>self.open_photo(),_=>{}}
            return
        }
        if self.screen==Screen::Atlas{
            let last=self.run.atlas.len().saturating_sub(1);let prev=self.page;
            match event{
                Nav::Left|Nav::Up|Nav::Select(1100)=>self.page=self.page.saturating_sub(1),
                Nav::Right|Nav::Down|Nav::Select(1101)=>self.page=(self.page+1).min(last),
                Nav::Atlas|Nav::Accept=>self.close_menu(),_=>{}
            }
            if self.page!=prev{self.commands.push(Command::Cue(Sound::Page));self.thumbnail_visible=false;}
            return
        }
        let menu=self.menu();let n=match self.screen{Screen::Settings=>SETTINGS.len(),Screen::Controls=>BIND_NAMES.len()+1,Screen::Photo=>5,
            Screen::Universes=>self.archive.len(),_=>menu.len()}.max(1);
        let mut accept=false;let mut change=0.;
        match event{
            Nav::Up=>self.selection=(self.selection+n-1)%n,Nav::Down=>self.selection=(self.selection+1)%n,
            Nav::Left=>change=-1.,Nav::Right=>change=1.,Nav::Accept=>accept=true,
            Nav::Select(i)=>{if i>=2000{self.selection=(i-2000).min(n-1);change=-1.;}else if i<n{self.selection=i;accept=true;}}
            Nav::Hover(i)=>{let i=if i>=2000{i-2000}else{i};if i<n{self.selection=i;}}
            Nav::Hide if self.screen==Screen::Photo=>self.photo.hide=!self.photo.hide,
            Nav::Photo if self.screen==Screen::Photo=>self.close_menu(),_=>{}
        }
        if accept{self.commands.push(Command::Cue(Sound::Click));}
        match self.screen{
            Screen::Title|Screen::Pause if accept=>match menu.get(self.selection).copied(){
                Some("Begin")=>{self.selected_seed=None;self.selected_key=Some(WorldKey::random_os());self.begin(false);}
                Some("Begin anew")=>{self.selected_seed=None;self.selected_key=Some(WorldKey::random_os());self.begin(false);}
                Some("Continue")=>self.begin(true),Some("Journeys")=>self.journeys(),
                Some("Voice archive")=>self.show_lines(),
                Some("Settings")=>{self.prev_screen=self.screen;self.screen=Screen::Settings;self.selection=0;}
                Some("Resume")=>self.close_menu(),Some("Atlas of Worlds")=>self.open_atlas(),Some("Photo mode")=>self.open_photo(),
                Some("Quit"|"Save and quit")=>{self.checkpoint();self.quit=true;},_=>{}
            },
            Screen::Universes if accept=>{if let (Some(store),Some(entry))=(&self.store,self.archive.get(self.selection)){self.saved=store.load_seed(entry.0);self.begin(true);}}
            Screen::Settings if accept||change!=0.=>self.adjust(if accept{1.}else{change}),
            Screen::Controls if accept=>{
                if self.selection==BIND_NAMES.len(){self.settings.controls=Settings::default().controls;self.dirty_settings=true;}
                else{self.binding=Some(self.selection);}
            }
            Screen::Photo=>{
                match self.selection{
                    0=>self.photo.focus=(self.photo.focus*1.23_f32.powf(change)).clamp(0.18,140.),
                    1=>self.photo.aperture=(self.photo.aperture+change*0.13).clamp(0.,2.6),
                    2=>self.photo.exposure=(self.photo.exposure+change*0.084).clamp(0.11,3.4),
                    3=>{
                        let step=change as i32;
                        if step!=0{
                            let cur=self.photo.recipe.unwrap_or(self.world.g.light_recipe) as i32;
                            self.photo.recipe=Some((cur+step).rem_euclid(40) as u8);
                        }
                    }
                    _=>self.photo.sun_elev=(self.photo.sun_elev+change*5.).clamp(-25.,85.),
                }
                if accept{self.screenshot=true;}
            }
            _=>{}
        }
    }
    fn home_menu(&self,f:&Fonts,u:&mut Canvas){
        let c=u.center();let title=self.screen==Screen::Title;
        let x=c.x-526.;let y=c.y-187.;
        if title{
            u.cover(0x080813,0.78);u.fade(Vec2::ZERO,vec2(u.width,u.height),0x03030b,0.23,0.88);
            let mut r=Rng::new(76245);
            for i in 0..166{
                let p=vec2(r.f()*u.width,r.f()*u.height);
                let a=0.26+0.16*(i as f32+self.elapsed*0.51).sin();
                u.diamond(p,r.range(0.46,1.86),IVORY_TONE,a);
            }
            let p=c+vec2(327.,-23.);
            let mut prev=p;
            for j in 0..3{
                for i in 0..=163{
                    let a=i as f32*TAU/163.;
                    let q=p+Mat2::from_angle(-0.51+j as f32*0.47)*vec2(a.cos()*271.,a.sin()*(171.+j as f32*23.));
                    if i>0{u.line(prev,q,1.041,GOLD,0.169);}prev=q;
                }
            }
            for i in 0..4{let q=Vec2::from_angle(i as f32*HALF_PI+self.elapsed*0.046);
                u.diamond(p+q*vec2(229.,214.),3.56,GOLD,0.818);}
            // A constellation laid out like a half-open wardrobe door.
            let corners=[vec2(-68.,127.),vec2(-68.,-136.),vec2(61.,-136.),vec2(61.,127.),vec2(-68.,127.)];
            for v in corners.windows(2){u.line(p+v[0],p+v[1],1.7,GOLD,0.78);}
            let edge=[vec2(-5.,-165.),vec2(61.,-136.),vec2(61.,127.),vec2(-5.,155.),vec2(-5.,-165.)];
            for v in edge.windows(2){u.line(p+v[0],p+v[1],1.27,GOLD,0.91);u.diamond(p+v[0],3.4,GOLD,0.95);}
            u.mark(p+vec2(-37.,-21.),0.78,0.94);
            u.diamond(p+vec2(11.,-12.),3.4,GOLD,1.);
            for i in 0..14{let q=p+vec2(-42.+i as f32*4.,-184.-r.f()*73.);u.diamond(q,r.range(1.,3.1),WHITE,0.65);}
            u.text(f,"UNFOUND",vec2(x-6.,y),96.,Face::Thin,0.,13.6,WHITE,1.);
            u.line(vec2(x,y+86.),vec2(x+66.,y+86.),1.47,GOLD,0.84);
        }else{
            u.cover(0x06070f,0.54);u.rect(vec2(0.,0.),vec2(c.x-5.,u.height),0x090b15,0.81);
            u.overline(f,"UNFOUND",vec2(x,y-71.),GOLD);
            u.text(f,"Paused",vec2(x,y),62.,Face::Serif,0.,0.,WHITE,1.);
            u.label(f,&world_title(self.settings.turkish,&self.world.g.name),vec2(x,y+63.),24.,DIM);
        }
        let list=self.menu();
        for(i,&s)in list.iter().enumerate(){
            let active=self.selection==i;let p=vec2(x+31.,y+145.+i as f32*56.);
            if active{u.diamond(p-vec2(25.,0.),5.3,GOLD,1.);}
            u.text(f,s,p,if active{31.}else{28.},Face::Body,0.,0.68,if active{WHITE}else{DIM},if active{1.}else{0.83});
            u.button(i,p-vec2(38.,26.),vec2(399.,52.));
        }
        u.text(f,if self.gamepad{"D-pad   Navigate       A   Select"}else{"Arrow keys   Navigate       Enter   Select"},vec2(x,u.height-66.),18.,Face::Body,0.,0.43,DIM,0.68);
        if title{u.text(f,"01   /   THE WARDROBE",vec2(u.width-64.,u.height-66.),15.,Face::Body,1.,3.61,DIM,0.66);}
    }
    fn header(&self,f:&Fonts,u:&mut Canvas,title:&str){
        u.cover(0x090b15,0.938);
        let c=u.center();let p=c-vec2(577.,357.);
        u.mark(p+vec2(17.,0.),0.62,1.);
        u.text(f,title,p+vec2(61.,0.),48.,Face::Serif,0.,0.,WHITE,1.);
        let b=c+vec2(466.,-357.);
        u.center_text(f,if self.gamepad{"B   Back"}else{"Esc   Back"},b,21.,DIM);
        u.button(1000,b-vec2(86.,29.),vec2(172.,58.));
        u.line(p+vec2(0.,59.),p+vec2(1154.,59.),1.,WHITE,0.21);
    }
    fn rows(&self,f:&Fonts,u:&mut Canvas){
        let c=u.center();
        let keys=self.screen==Screen::Controls;
        let save=self.screen==Screen::Universes;
        self.header(f,u,if keys{"Controls"}else if save{"Journeys"}else{"Settings"});
        let n=if keys{12}else if save{self.archive.len()}else{SETTINGS.len()};
        let start=if save{(self.selection/10)*10}else{0};
        let cols=if save{10}else{14};
        for i in start..n.min(start+if save{10}else{SETTINGS.len()}){
            let k=i-start;
            let width=if save{1114.}else{532.};
            let p=c+vec2(-577.+(k/cols)as f32*606.,-258.+(k%cols)as f32*42.);
            let selected=self.selection==i;
            if selected{u.rect(p-vec2(0.0,22.),vec2(width,40.),WHITE,if self.settings.high_contrast{0.22}else{0.075});u.diamond(p+vec2(12.,0.),3.91,GOLD,1.);}
            let (key,value)=if keys{
                (BIND_NAMES.get(i).copied().unwrap_or("Reset bindings").to_string(),if self.binding==Some(i){"Press a key".into()}else if i<11{short(&self.settings.controls[i]).into()}else{String::new()})
            }else if save{let (seed,hops,name)=&self.archive[i];(world_title(self.settings.turkish,name),format!("{hops} {}      {seed:016X}",if self.settings.turkish{"dünya"}else{"worlds"}))}
            else{(SETTINGS[i].to_string(),self.settings_value(i))};
            u.label(f,&key,p+vec2(31.,0.),20.,if selected||self.settings.high_contrast{WHITE}else{DIM});
            if !keys&&!save&&i+1<SETTINGS.len(){
                u.center_text(f,"<",p+vec2(width-199.,0.),19.,DIM);
                u.center_text(f,">",p+vec2(width-19.,0.),19.,DIM);
                u.center_text(f,&value,p+vec2(width-107.,0.),19.,if selected{GOLD}else{WHITE});
                u.button(i,p-vec2(0.,22.),vec2(width,40.));
                u.button(2000+i,p+vec2(width-225.,-22.),vec2(65.,40.));
            }else{
                u.text(f,&value,p+vec2(width-24.,0.0),19.,Face::Body,1.,0.46,GOLD,1.);
                u.button(i,p-vec2(0.0,22.),vec2(width,40.));
            }
        }
        u.label(f,if keys{"Select an action, then press its new key. Escape cancels."}else if save{"Every journey keeps its own atlas."}else{"Use left and right to adjust. Changes are saved automatically."},c+vec2(-554.,369.),19.,DIM);
    }
    fn voice_archive(&self,f:&Fonts,u:&mut Canvas){
        self.header(f,u,"Voice archive");
        let id=self.narration.index as u16+1;
        let take=self.vo_take;
        let line=dialogue::line(id,take);
        let tr=self.settings.turkish;
        let c=u.center();
        let duration=dialogue::duration(id,take);
        let playing=self.narration.previewing();
        let gold=if duration.is_some(){GOLD}else{DIM};
        let speaker=localize(tr,if id==2{"Mother"}else{"Boy"});
        u.overline(f,if duration.is_some(){"ENGLISH AUDIO"}else{"TEXT ONLY"},c+vec2(-563.,-242.),gold);
        u.text(f,&format!("VL-{id:03}   /   076"),c+vec2(556.,-242.),18.,Face::Body,1.,2.3,DIM,1.);
        u.text(f,speaker,c-vec2(0.,167.),23.,Face::Body,0.5,2.35,GOLD,1.);
        let text=if tr{&line.tr}else{&line.en};
        let rows=Canvas::wrapped(f,text,41.,1040.);
        for (i,l) in rows.iter().enumerate(){
            let y=(i as f32-(rows.len()-1) as f32*0.5)*56.-52.;
            u.text(f,l,c+vec2(0.,y),41.,Face::Serif,0.5,0.,WHITE,1.);
        }
        if let Some(len)=duration{
            let pos=c+vec2(-270.,91.);
            let elapsed=if playing{self.narration.preview_age}else{0.};
            u.rect(pos,vec2(540.,2.5),DIM,0.3);
            u.rect(pos,vec2(540.*elapsed/len,2.5),GOLD,0.96);
            u.diamond(pos+vec2(540.*elapsed/len,1.),4.1,GOLD,1.);
            u.center_text(f,&format!("{:04.1}   /   {:04.1} s",elapsed,len),c+vec2(0.,123.),17.,DIM);
            let pos=c+vec2(0.,192.);
            u.rect(pos-vec2(105.,28.),vec2(210.,56.),GOLD,0.94);
            u.center_text(f,if playing{"Stop"}else{"Play"},pos,23.,NIGHT);
            u.button(1104,pos-vec2(105.,28.),vec2(210.,56.));
        }else{u.center_text(f,"The recording is not ready yet.",c+vec2(0.,137.),21.,DIM);}
        if dialogue::takes(id)>1{
            let tag=match (id,take){
                (1,1)=>"Enceladus",(1,2)=>"Puck",(2,1)=>"Achernar",(2,2)=>"Vindemiatrix",
                (6,1)=>"Alternate",_=>"Original",
            };
            u.center_text(f,tag,c+vec2(0.,278.),21.,GOLD);
            for (idx,x,s) in [(1102,-144.,"<"),(1103,144.,">")]{
                let q=c+vec2(x,278.);u.center_text(f,s,q,23.,WHITE);u.button(idx,q-vec2(34.,25.),vec2(68.,50.));
            }
        }
        for (idx,x,s) in [(1100,-482.,"<   Previous"),(1101,482.,"Next   >")]{
            let p=c+vec2(x,192.);u.center_text(f,s,p,23.,WHITE);u.button(idx,p-vec2(108.,30.),vec2(216.,60.));
        }
        u.line(c+vec2(-574.,331.),c+vec2(574.,331.),1.,WHITE,0.16);
        u.center_text(f,"Left / Right   Line       Up / Down   Take       Enter   Play or stop",c+vec2(0.,375.),19.,DIM);
    }

    fn atlas(&self,f:&Fonts,u:&mut Canvas){
        self.header(f,u,"Atlas of Worlds");let c=u.center();
        let Some(page)=self.run.atlas.get(self.page)else{
            u.mark(c-vec2(0.,47.),1.4,0.9);u.center_text(f,"The first page is still blank.",c+vec2(0.,47.),26.,WHITE);return
        };
        let p=c-vec2(579.,184.);let w=632.;
        if self.thumbnail_visible{u.photo(p,vec2(w,w*9./16.));}
        else{u.fade(p,vec2(w,w*9./16.),page.accent,0.48,0.071);u.mark(p+vec2(w*0.5,w*0.28125),1.72,0.92);}
        let a=c+vec2(116.,-168.);
        let tr=self.settings.turkish;
        u.overline(f,&format!("{}   {:04}",if tr{"DÜNYA"}else{"WORLD"},self.page+1),a,GOLD);
        let name=world_title(tr,&page.name);
        let size=(450./f.width(&name,Face::Serif,1.,0.)).min(43.);
        u.text(f,&name,a+vec2(0.,74.),size,Face::Serif,0.,0.,WHITE,1.);
        let place=localize(tr,self.catalog.family(page.family));
        let detail=format!("{}   /   {}",place,localize(tr,&page.style));
        u.label(f,&detail,a+vec2(0.,128.),(444./f.width(&detail,Face::Body,1.,0.)).min(20.),DIM);
        let mut line=String::new();let mut y=198.;
        let notes=if tr&&page.notes.starts_with("In "){format!("{place}... Gardırobun uğultusunu yine duydum.")}
            else if tr&&page.notes.starts_with("I crossed "){format!("{place} daha ben oradan geçerken bir anıya dönüşüyordu.")}
            else if tr&&page.notes.starts_with("I found a door"){format!("{place}... Bir kapı buldum. Benim tarafımda anahtar deliği yoktu.")}
            else{localize(tr,&page.notes).to_string()};
        for word in notes.split_whitespace(){
            if f.width(&format!("{line} {word}"),Face::Serif,24.,0.)>448.{u.text(f,&line,a+vec2(0.,y),24.,Face::Serif,0.,0.,WHITE,0.89);line.clear();y+=37.;}
            if !line.is_empty(){line.push(' ')}line.push_str(word);
        }
        u.text(f,&line,a+vec2(0.,y),24.,Face::Serif,0.,0.,WHITE,0.89);
        let time=page.time_spent as u64;
        let full_code=self.world.g.world_key.to_full_code();
        u.label(f,&format!("{:02} {}  {:02} {}       /       {:016X}       /       {}...",time/60,if tr{"dk"}else{"m"},time%60,if tr{"sn"}else{"s"},page.world_id,&full_code[..full_code.len().min(20)]),p+vec2(0.,404.),17.,DIM);
        let y=c.y+343.;
        for (id,x,s)in[(1100,c.x-482.,"<   Previous"),(1101,c.x+479.,"Next   >")]{
            u.center_text(f,s,vec2(x,y),22.,WHITE);u.button(id,vec2(x-94.,y-28.),vec2(188.,56.));
        }
        u.center_text(f,&format!("{}   /   {}",self.page+1,self.run.atlas.len()),vec2(c.x,y),22.,GOLD);
    }
    fn playing(&self,f:&Fonts,u:&mut Canvas){
        let center=u.center();let g=&self.world.g;
        let tr=self.settings.turkish;
        let caption=self.narration.alpha();
        let showing=caption>0.01&&self.settings.subtitles;
        if showing{
            u.subtitle(f,&self.narration.caption(tr),self.settings.subtitle,caption,self.settings.caption_box);
        }
        if self.transition!=Passage::Idle{return}
        if !g.flat(){
            u.diamond(center,3.1,0x0a0b14,0.5);
            u.diamond(center,2.08,WHITE,0.84);
            if self.target.is_some(){u.circle(center,8.5,1.3,WHITE,0.95);}
        }
        let cue=if self.narration.hanging{Some("Let go")}
            else if memories::near_bar(g,self.player.pos.render(ORIGIN)){Some("Hang from bar")}
            else if self.room.held{Some("Put down")}else if self.player.mode==Mode::Sit{Some("Stand up")}else{
            self.target.and_then(|o|match o.action{
                Action::Wardrobe if !self.open=>Some("Open wardrobe"),Action::Exit if !self.door=>Some("Open door"),
                Action::Hall=>Some("Try the handle"),Action::Sit=>Some("Sit"),Action::Drawer=>Some(if self.drawer{"Close drawer"}else{"Open drawer"}),
                Action::Pick=>Some("Inspect cup"),Action::Portal=>Some("Step through"),Action::Elevator=>Some("Ascend one level"),
                Action::Paper|Action::Stars=>Some("Imagine"),Action::Window|Action::Clock=>Some("Listen"),_=>None
            })
        };
        if self.settings.guide{
            if let Some(s)=cue{
                if showing{
                    let prompt=format!("{}   {}",self.control_name(7),localize(tr,s));
                    let p=center+vec2(0.,70.);
                    let w=f.width(&prompt,Face::Body,19.,0.39)+34.;
                    u.rect(p-vec2(w*0.5,20.),vec2(w,40.),NIGHT,0.82);
                    u.center_text(f,&prompt,p,19.,WHITE);
                }else{u.hint(f,self.control_name(7),s);}
            }
            else if self.timer<6.&&!showing{
                let k=|i|self.control_name(i);
                let movement=if self.gamepad{"LS".to_string()}else{format!("{} {} {} {}",k(0),k(2),k(1),k(3))};
                let msg=if tr{match g.kind{
                    Kind::Home=>format!("{movement}   Yürü       {}   Bak       {}   Etkileşim",if self.gamepad{"RS"}else{"Fare"},k(7)),
                    Kind::Flat=>format!("{}   Yürü       {}   Zıpla       {}   Gir",if self.gamepad{"LS".into()}else{format!("{}  /  {}",k(2),k(3))},k(4),k(7)),
                    Kind::Void=>format!("{movement}   Süzül       {}   Yüksel       {}   Alçal",k(4),k(6)),
                    Kind::Parallel=>String::new(),
                    _ if self.player.mode==Mode::Swim=>format!("{movement}   Yüz       {}   Yüksel       {}   Dal",k(4),k(6)),
                    _=>format!("{}   Koş        {}   Geçidi bul        {}   Atlas",k(5),k(10),k(8)),
                }}else{match g.kind{
                    Kind::Home=>format!("{movement}   Move       {}   Look       {}   Interact",if self.gamepad{"RS"}else{"Mouse"},k(7)),
                    Kind::Flat=>format!("{}   Move       {}   Jump       {}   Enter",if self.gamepad{"LS".into()}else{format!("{}  /  {}",k(2),k(3))},k(4),k(7)),
                    Kind::Void=>format!("{movement}   Drift       {}   Rise       {}   Descend",k(4),k(6)),
                    Kind::Parallel=>String::new(),
                    _ if self.player.mode==Mode::Swim=>format!("{movement}   Swim       {}   Rise       {}   Dive",k(4),k(6)),
                    _=>format!("{}   Run        {}   Find a threshold        {}   Atlas",k(5),k(10),k(8)),
                }};
                if !msg.is_empty(){u.text(f,&msg,vec2(center.x+1.,u.height-58.),20.,Face::Body,0.5,0.36,0x05070a,0.98);
                    u.text(f,&msg,vec2(center.x,u.height-60.),20.,Face::Body,0.5,0.36,WHITE,1.);}
            }
        }
        if self.guide>0.{
            if let Some((gate,_))=self.gate{
                let d=gate-self.view.eye;let forward=self.view.forward;
                let bearing=vec3(forward.x,0.,forward.z).normalize_or_zero();
                let a=d.dot(bearing.cross(Vec3::Y)).atan2(d.dot(bearing));
                let label=if g.kind==Kind::Home{"Wardrobe"}else if g.kind==Kind::Parallel{"Exit door"}else{gate_name(g)};
                let s=format!("{}    {}    {:0.0} m",if g.flat(){if d.x<0.{"<"}else{">"}}else if a.abs()<0.13{"^"}else if a<0.{"<"}else{">"},localize(tr,label),self.gate_dist);
                let x=center.x+if g.flat(){0.}else{a.sin()*218.};
                let p=vec2(x,84.);
                u.rect(p-vec2(153.,24.),vec2(306.,48.),NIGHT,0.8);u.center_text(f,&s,p,21.,GOLD);
                if d.y.abs()>2.1&&!g.flat(){
                    let note=format!("{:.0} m {}",d.y.abs(),match (tr,d.y>0.){(true,true)=>"yukarıda",(true,false)=>"aşağıda",(false,true)=>"above",_=>"below"});
                    u.rect(p+vec2(-83.,24.),vec2(166.,32.),NIGHT,0.72);u.center_text(f,&note,p+vec2(0.,39.),17.,WHITE);
                }
            }
        }
        if !g.room()&&self.tool!=Tool::None{
            u.rect(vec2(u.width-256.,u.height-76.),vec2(232.,42.),NIGHT,0.82);
            let name=localize(tr,self.tool.label());
            let label=if matches!(self.tool,Tool::Lamp|Tool::Compass){format!("{}   ·   {}",name,percent(1.-self.run.battery_spent))}else{name.into()};
            u.center_text(f,&label,vec2(u.width-140.,u.height-55.),17.,GOLD);
        }
        if self.gallery{
            u.rect(vec2(24.,u.height-92.),vec2(290.,64.),NIGHT,0.81);
            u.label(f,&format!("{:02}   {}",g.family,localize(tr,self.catalog.family(g.family))),vec2(39.,u.height-71.),19.,WHITE);
            u.label(f,"N   Next      M   Mutate",vec2(39.,u.height-45.),15.,GOLD);
        }
    }
    pub fn overlay(&self,u:&mut Canvas,f:&Fonts,metrics:&Metrics){
        u.turkish=self.settings.turkish;
        match self.screen{
            Screen::Lines=>self.voice_archive(f,u),
            Screen::Title|Screen::Pause=>self.home_menu(f,u),
            Screen::Atlas=>self.atlas(f,u),Screen::Settings|Screen::Controls|Screen::Universes=>self.rows(f,u),
            Screen::Play=>self.playing(f,u),
            Screen::Photo if !self.photo.hide=>{
                let p=vec2(49.,u.height-312.);
                u.rect(p,vec2(510.,262.),NIGHT,0.87);
                u.overline(f,"PHOTO MODE",p+vec2(23.,31.),GOLD);
                let rid=self.photo.recipe.unwrap_or(self.world.g.light_recipe);
                let rname=self.mat_catalog.recipe(rid).name.as_str();
                for (i,(s,v)) in [
                    ("Focus",format!("{:0.2}",self.photo.focus)),
                    ("Aperture",format!("{:0.2}",self.photo.aperture)),
                    ("Exposure",format!("{:0.2}",self.photo.exposure)),
                    ("Light Recipe",format!("{rid:02} {}",localize(self.settings.turkish,rname))),
                    ("Sun Elev",format!("{:0.0}°",self.photo.sun_elev)),
                ].into_iter().enumerate(){
                    let q=p+vec2(24.,79.+i as f32*38.);u.label(f,s,q,20.,if i==self.selection{GOLD}else{DIM});
                    let value=format!("<  {v}  >");let sz=(284./f.width(&value,Face::Body,1.,0.)).min(20.);
                    u.center_text(f,&value,q+vec2(335.,0.),sz,WHITE);
                }
                u.text(f,"Arrows   Adjust       H   Hide       Enter   Capture       Esc   Return",vec2(u.width-48.,u.height-72.),20.,Face::Body,1.,0.3,WHITE,0.93);
            }
            Screen::Photo=>{}
        }
        if self.debug>0&&self.enabled(){
            let g=&self.world.g;let s=self.world.stats;let o=self.view.origin;
            let active_list=self.active_anomalies();
            let active_anomalies=active_list.len() as u32+(g.splice!=0) as u32;
            let vo_tag=if self.vo_placeholder{"PLACEHOLDER"}else{"AI STUDIO"};
            let wkey=if g.world_key!=WorldKey::ZERO{g.world_key}else{self.run.universe_key};
            let hex=wkey.to_hex();
            u.rect(vec2(21.,22.),vec2(720.,if self.debug==2{606.}else{352.}),NIGHT,0.91);
            let lines=[
                format!("{:0.1} fps   {:0.2} ms   CPU {:0.2} ms   {} x {}",metrics.fps,metrics.millis,metrics.cpu_ms,metrics.size.0,metrics.size.1),
                format!("{}   /   {}   |   Code {}",self.catalog.family(g.family),g.style_name(),wkey.short_code()),
                format!("World {:016X}   Seed {:016X}   {} hops",g.id,self.run.universe_seed,self.run.atlas.len()),
                format!("Cell {:?}   {:?}",o,self.player.mode),
                format!("Chunks  Active {}   Queued {}   Pending {}",s.active,s.queued,s.pending),
                format!("Mem  GPU {} MiB   CPU {:0.1} MiB   Int {} us",metrics.gpu_mb,metrics.chunk_kb as f32/1024.,s.micros),
                format!("Geo  {} tris   {} draws   {} inst",metrics.triangles,metrics.draws,metrics.instances),
                format!("Lights {}   Anomalies {} {:?} S:{}",metrics.lights,active_anomalies,active_list,g.splice),
                format!("Focus {:0.2} m   Composer S {:0.2}   Tool: {}   VO: {} (F9 #{})",self.focused,self.last_variety_s,self.tool.label(),vo_tag,self.vo_take),
                metrics.name.clone()
            ];
            for (i,line) in lines.iter().enumerate(){u.label(f,line,vec2(41.,47.+i as f32*26.),17.,if i==0{GOLD}else{WHITE});}
            if self.debug==2{
                u.label(f,&format!("Key[0..64]   {}",&hex[..64]),vec2(41.,314.),13.,GOLD);
                u.label(f,&format!("Key[64..128] {}",&hex[64..]),vec2(41.,334.),13.,GOLD);
                let a=vec2(183.,474.);
                for (&key,tile)in &self.world.tiles{
                    if key[1]!=o[1]{continue}let d=offset(o,key)/32.;
                    u.rect(a+d.xz()*10.,Vec2::splat(9.),[0xf1ac4c,0x72cbb5,0x6297c9,0x70688b][tile.lod as usize],0.9);
                }
                u.diamond(a+Vec2::splat(4.5),4.,WHITE,1.);
                for(i,v)in[format!("Scale   {:0.2}",g.scale),format!("Gravity   {:0.2}",g.gravity),format!("Strangeness   {:0.2}",g.strange),format!("Splice   {:02}",g.splice),format!("Anomaly   {}",g.anomaly)].iter().enumerate(){
                    u.label(f,v,vec2(347.,392.+i as f32*29.),18.,DIM);
                }
            }
        }
        if self.composer_preview&&self.enabled(){
            let x=u.width-438.;let p=vec2(x,22.);
            u.rect(p,vec2(416.,582.),NIGHT,0.92);
            u.overline(f,"20-WORLD COMPOSER PREVIEW (F8)",p+vec2(18.,24.),GOLD);
            let seq=self.catalog.preview_sequence(self.run.universe_seed,20);
            for (idx,(wg,sc)) in seq.iter().enumerate(){
                let row=format!("{:02}. {:<17} {:<11} S={:0.2}",idx+1,self.catalog.family(wg.family),wg.style_name(),sc);
                u.label(f,&row,p+vec2(18.,54.+idx as f32*25.5),14.,if *sc>=0.45{WHITE}else{DIM});
            }
        }
        if self.lab_overlay&&self.enabled(){
            let p=vec2(22.,u.height-236.);
            u.rect(p,vec2(488.,212.),NIGHT,0.92);
            u.overline(f,"EXPANSION 2 DEVELOPER LABS (F10)",p+vec2(18.,24.),GOLD);
            let rm=["Personal","Shared","Pure chaos"][self.settings.randomness_mode as usize];
            let pm=["Observer","Gentle","Grounded"][self.settings.presence_mode as usize];
            for (idx,row) in [
                format!("World Family: F-{:02} {} | Style {}",self.world.g.family,self.catalog.family(self.world.g.family),self.world.g.style_name()),
                format!("Parallel Earth: {} | Megastructure: {}",self.world.g.populated,self.world.g.megastructure),
                format!("Event Kind: {:02} | Scale Tier: {} | Hybrid: {}",self.world.g.event_kind,self.world.g.scale_tier,self.world.g.hybrid_family),
                format!("Randomness Mode: {rm} | Presence: {pm} | Preset: {}",if self.settings.real_preset{"Real"}else{"Stylized"}),
                format!("Atlas Stars: {} | SimHashes: {} | Keys: [ / ] Tool, F6-F10 Labs",self.run.atlas.len(),self.run.seen_simhashes.len()),
            ].into_iter().enumerate(){
                u.label(f,&row,p+vec2(18.,56.+idx as f32*28.),15.,WHITE);
            }
        }
        if self.toast_time>0.&&self.departure_alpha()==0.{
            let p=vec2(u.width*0.5,56.);let w=f.width(localize(u.turkish,&self.toast),Face::Body,21.,0.4)+69.;
            u.rect(p-vec2(w*0.5,24.),vec2(w,49.),NIGHT,0.89);u.center_text(f,&self.toast,p,21.,WHITE);
        }
    }
}
const IVORY_TONE:u32=0xfdf4e3;
use glam::Mat2;
