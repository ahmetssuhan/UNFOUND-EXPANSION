use super::*;
use uf_ui::*;
use uf_save::BIND_NAMES;
#[derive(Default)]
pub struct Metrics{pub fps:f32,pub millis:f32,pub triangles:u32,pub gpu_mb:usize,pub size:(u32,u32),pub name:String}
#[derive(Clone,Copy,Debug)]
pub enum Nav{Up,Down,Left,Right,Accept,Back,Atlas,Photo,Toggle,Select(usize),Hover(usize),Shot,Hide}
const SETTINGS:[&str;19]=["Quality","Render scale","Adaptive resolution","Depth of field","Film grain","Field of view","Mouse sensitivity","Invert Y","Head movement",
    "Reduced flicker","Color assist","Subtitle size","Subtitle background","Master volume","Music","Ambience","Interaction hints","Fullscreen","Controls"];
fn short(s:&str)->&str{match s{"ControlLeft"=>"Ctrl","ShiftLeft"=>"Shift","AltLeft"=>"Alt","ArrowLeft"=>"Left","ArrowRight"=>"Right","ArrowUp"=>"Up","ArrowDown"=>"Down",v=>v.strip_prefix("Key").or_else(||v.strip_prefix("Digit")).unwrap_or(v)}}
fn percent(x:f32)->String{format!("{:0.0}%",x*100.)}
fn yes(v:bool)->String{if v{"On"}else{"Off"}.into()}
impl Game{
    pub fn control_name(&self,i:usize)->&str{if self.gamepad{["LS","LS","LS","LS","A","LS","B","X","View","Y","RB"][i]}else{short(&self.settings.controls[i])}}
    fn settings_value(&self,i:usize)->String{
        let s=&self.settings;
        match i{0=>["Low","Medium","High"][s.tier as usize].into(),1=>percent(s.scale),2=>yes(s.dynamic),3=>percent(s.dof),4=>percent(s.grain),5=>format!("{} deg",s.fov as i32),
            6=>format!("{:0.2}",s.sensitivity),7=>yes(s.invert),8=>percent(s.bob),9=>yes(s.calm),10=>["Off","Cyan shift","Muted"][s.vision as usize].into(),
            11=>percent(s.subtitle),12=>yes(s.caption_box),13=>percent(s.volume),14=>percent(s.music),15=>percent(s.ambience),16=>yes(s.guide),17=>yes(s.fullscreen),_=>"Edit".into()}
    }
    fn adjust(&mut self,sign:f32){
        let s=&mut self.settings;
        let cycle=|v:u8,n:i32|(v as i32+sign as i32).rem_euclid(n)as u8;
        let step=|x:f32,amount:f32,lo:f32,hi:f32|(x+amount*sign).clamp(lo,hi);
        match self.selection{
            0=>{s.tier=cycle(s.tier,3);s.scale=[0.75,0.85,1.][s.tier as usize];}
            1=>s.scale=step(s.scale,0.05,0.5,1.),2=>s.dynamic=!s.dynamic,3=>s.dof=step(s.dof,0.1,0.,2.),4=>s.grain=step(s.grain,0.1,0.,1.),
            5=>s.fov=step(s.fov,2.,65.,111.),6=>s.sensitivity=step(s.sensitivity,0.1,0.1,4.),7=>s.invert=!s.invert,8=>s.bob=step(s.bob,0.1,0.,1.),
            9=>s.calm=!s.calm,10=>s.vision=cycle(s.vision,3),11=>s.subtitle=step(s.subtitle,0.1,0.7,1.6),12=>s.caption_box=!s.caption_box,
            13=>s.volume=step(s.volume,0.05,0.,1.),14=>s.music=step(s.music,0.05,0.,1.),15=>s.ambience=step(s.ambience,0.05,0.,1.),
            16=>s.guide=!s.guide,17=>s.fullscreen=!s.fullscreen,_=>{self.screen=Screen::Controls;self.selection=0;}
        }
        self.dirty_settings=true;
    }
    pub fn rebind(&mut self,key:String){
        if let Some(i)=self.binding.take(){
            if key=="Escape"{return}
            if matches!(key.as_str(),"F1"|"F2"|"F3"|"F11"|"F12"){self.notify("This key is reserved.");return}
            if let Some(j)=self.settings.controls.iter().position(|v|v==&key){self.settings.controls.swap(i,j);}
            else{self.settings.controls[i]=key;}
            self.dirty_settings=true;
        }
    }
    fn menu(&self)->Vec<&'static str>{
        match self.screen{
            Screen::Title=>{if self.saved.is_some(){vec!["Continue","Begin anew","Journeys","Settings","Quit"]}else{vec!["Begin","Settings","Quit"]}}
            Screen::Pause=>vec!["Resume","Atlas of Worlds","Photo mode","Settings",if self.store.is_some(){"Save and quit"}else{"Quit"}],
            _=>Vec::new()
        }
    }
    fn open_atlas(&mut self){
        self.return_screen=self.screen;self.screen=Screen::Atlas;self.page=self.run.atlas.len().saturating_sub(1);
        self.thumbnail_visible=false;self.selection=0;
    }
    fn open_photo(&mut self){
        self.return_screen=self.screen;self.screen=Screen::Photo;self.selection=0;
        self.photo=Camera{pos:WorldPos::new(self.view.origin,self.view.eye),yaw:self.player.yaw,pitch:self.player.pitch,focus:self.view.focus,exposure:self.view.exposure,aperture:self.view.aperture,hide:false};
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
        };self.selection=0;
    }
    pub fn nav(&mut self,event:Nav){
        if self.binding.is_some(){if matches!(event,Nav::Back){self.binding=None;}return}
        if matches!(event,Nav::Back|Nav::Select(1000)){self.close_menu();return}
        if matches!(event,Nav::Toggle){self.settings.fullscreen=!self.settings.fullscreen;self.dirty_settings=true;return}
        if matches!(event,Nav::Shot)&&self.enabled(){self.screenshot=true;return}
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
        let menu=self.menu();let n=match self.screen{Screen::Settings=>SETTINGS.len(),Screen::Controls=>BIND_NAMES.len()+1,Screen::Photo=>3,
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
                Some("Begin")=>self.begin(false),Some("Begin anew")=>{self.selected_seed=Some(uf_save::universe_seed());self.begin(false);}
                Some("Continue")=>self.begin(true),Some("Journeys")=>self.journeys(),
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
                    _=>self.photo.exposure=(self.photo.exposure+change*0.084).clamp(0.11,3.4)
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
            u.label(f,&self.world.g.name,vec2(x,y+63.),24.,DIM);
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
        for i in start..n.min(start+if save{10}else{20}){
            let k=i-start;
            let width=if save{1114.}else{532.};
            let p=c+vec2(-577.+(k/10)as f32*606.,-249.+(k%10)as f32*58.);
            let selected=self.selection==i;
            if selected{u.rect(p-vec2(0.0,26.),vec2(width,52.),WHITE,0.075);u.diamond(p+vec2(12.,0.),3.91,GOLD,1.);}
            let (key,value)=if keys{
                (BIND_NAMES.get(i).copied().unwrap_or("Reset bindings").to_string(),if self.binding==Some(i){"Press a key".into()}else if i<11{short(&self.settings.controls[i]).into()}else{String::new()})
            }else if save{let (seed,hops,name)=&self.archive[i];(name.clone(),format!("{hops} worlds      {seed:016X}"))}
            else{(SETTINGS[i].to_string(),self.settings_value(i))};
            u.label(f,&key,p+vec2(31.,0.),21.5,if selected{WHITE}else{DIM});
            if !keys&&!save&&i<18{
                u.center_text(f,"<",p+vec2(width-199.,0.),21.,DIM);
                u.center_text(f,">",p+vec2(width-19.,0.),21.,DIM);
                u.center_text(f,&value,p+vec2(width-107.,0.),21.,if selected{GOLD}else{WHITE});
                u.button(i,p-vec2(0.,26.),vec2(width,52.));
                u.button(2000+i,p+vec2(width-225.,-26.),vec2(65.,52.));
            }else{
                u.text(f,&value,p+vec2(width-24.,0.0),21.,Face::Body,1.,0.46,GOLD,1.);
                u.button(i,p-vec2(0.0,26.),vec2(width,52.));
            }
        }
        u.label(f,if keys{"Select an action, then press its new key. Escape cancels."}else if save{"Every journey keeps its own atlas."}else{"Use left and right to adjust. Changes are saved automatically."},c+vec2(-554.,369.),19.,DIM);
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
        u.overline(f,&format!("WORLD   {:04}",self.page+1),a,GOLD);
        let size=(450./f.width(&page.name,Face::Serif,1.,0.)).min(43.);
        u.text(f,&page.name,a+vec2(0.,74.),size,Face::Serif,0.,0.,WHITE,1.);
        u.label(f,&format!("{}   /   {}",self.catalog.family(page.family),page.style),a+vec2(0.,128.),20.,DIM);
        let mut line=String::new();let mut y=198.;
        for word in page.notes.split_whitespace(){
            if f.width(&format!("{line} {word}"),Face::Serif,24.,0.)>448.{u.text(f,&line,a+vec2(0.,y),24.,Face::Serif,0.,0.,WHITE,0.89);line.clear();y+=37.;}
            if !line.is_empty(){line.push(' ')}line.push_str(word);
        }
        u.text(f,&line,a+vec2(0.,y),24.,Face::Serif,0.,0.,WHITE,0.89);
        let time=page.time_spent as u64;
        u.label(f,&format!("{:02} m  {:02} s       /       {:016X}",time/60,time%60,page.world_id),p+vec2(0.,404.),18.,DIM);
        let y=c.y+343.;
        for (id,x,s)in[(1100,c.x-482.,"<   Previous"),(1101,c.x+479.,"Next   >")]{
            u.center_text(f,s,vec2(x,y),22.,WHITE);u.button(id,vec2(x-94.,y-28.),vec2(188.,56.));
        }
        u.center_text(f,&format!("{}   /   {}",self.page+1,self.run.atlas.len()),vec2(c.x,y),22.,GOLD);
    }
    fn playing(&self,f:&Fonts,u:&mut Canvas){
        let center=u.center();let g=&self.world.g;
        let opacity=self.departure_alpha();
        if opacity>0.{u.subtitle(f,&self.caption,self.settings.subtitle,opacity,self.settings.caption_box);return}
        if self.transition!=Passage::Idle{return}
        if !g.flat(){
            u.diamond(center,3.1,0x0a0b14,0.5);
            u.diamond(center,2.08,WHITE,0.84);
            if self.target.is_some(){u.circle(center,8.5,1.3,WHITE,0.95);}
        }
        let cue=if self.room.held{Some("Put down")}else if self.player.mode==Mode::Sit{Some("Stand up")}else{
            self.target.and_then(|o|match o.action{
                Action::Wardrobe if !self.open=>Some("Open wardrobe"),Action::Exit if !self.door=>Some("Open door"),
                Action::Hall=>Some("Try the handle"),Action::Sit=>Some("Sit"),Action::Drawer=>Some(if self.drawer{"Close drawer"}else{"Open drawer"}),
                Action::Pick=>Some("Inspect cup"),Action::Portal=>Some("Step through"),Action::Elevator=>Some("Ascend one level"),
                Action::Paper|Action::Stars=>Some("Imagine"),Action::Window|Action::Clock=>Some("Listen"),_=>None
            })
        };
        if self.settings.guide{
            if let Some(s)=cue{u.hint(f,self.control_name(7),s);}
            else if self.timer<6.{
                let k=|i|self.control_name(i);
                let movement=if self.gamepad{"LS".to_string()}else{format!("{} {} {} {}",k(0),k(2),k(1),k(3))};
                let msg=match g.kind{
                    Kind::Home=>format!("{movement}   Move       {}   Look       {}   Interact",if self.gamepad{"RS"}else{"Mouse"},k(7)),
                    Kind::Flat=>format!("{}   Move       {}   Jump       {}   Enter",if self.gamepad{"LS".into()}else{format!("{}  /  {}",k(2),k(3))},k(4),k(7)),
                    Kind::Void=>format!("{movement}   Drift       {}   Rise       {}   Descend",k(4),k(6)),
                    Kind::Parallel=>String::new(),
                    _ if self.player.mode==Mode::Swim=>format!("{movement}   Swim       {}   Rise       {}   Dive",k(4),k(6)),
                    _=>format!("{}   Run        {}   Find a threshold        {}   Atlas",k(5),k(10),k(8)),
                };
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
                let s=format!("{}    {}    {:0.0} m",if g.flat(){if d.x<0.{"<"}else{">"}}else if a.abs()<0.13{"^"}else if a<0.{"<"}else{">"},label,self.gate_dist);
                let x=center.x+if g.flat(){0.}else{a.sin()*218.};
                let p=vec2(x,84.);
                u.rect(p-vec2(153.,24.),vec2(306.,48.),NIGHT,0.8);u.center_text(f,&s,p,21.,GOLD);
                if d.y.abs()>2.1&&!g.flat(){
                    let note=format!("{:.0} m {}",d.y.abs(),if d.y>0.{"above"}else{"below"});
                    u.rect(p+vec2(-83.,24.),vec2(166.,32.),NIGHT,0.72);u.center_text(f,&note,p+vec2(0.,39.),17.,WHITE);
                }
            }
        }
        if self.gallery{
            u.rect(vec2(24.,u.height-92.),vec2(290.,64.),NIGHT,0.81);
            u.label(f,&format!("{:02}   {}",g.family,self.catalog.family(g.family)),vec2(39.,u.height-71.),19.,WHITE);
            u.label(f,"N   Next      M   Mutate",vec2(39.,u.height-45.),15.,GOLD);
        }
    }
    pub fn overlay(&self,u:&mut Canvas,f:&Fonts,metrics:&Metrics){
        match self.screen{
            Screen::Title|Screen::Pause=>self.home_menu(f,u),
            Screen::Atlas=>self.atlas(f,u),Screen::Settings|Screen::Controls|Screen::Universes=>self.rows(f,u),
            Screen::Play=>self.playing(f,u),
            Screen::Photo if !self.photo.hide=>{
                let p=vec2(49.,u.height-246.);
                u.rect(p,vec2(419.,196.),NIGHT,0.87);
                u.overline(f,"PHOTO MODE",p+vec2(23.,31.),GOLD);
                for (i,(s,v)) in [("Focus",self.photo.focus),("Aperture",self.photo.aperture),("Exposure",self.photo.exposure)].into_iter().enumerate(){
                    let q=p+vec2(24.,79.+i as f32*39.);u.label(f,s,q,22.,if i==self.selection{GOLD}else{DIM});
                    u.center_text(f,&format!("<    {v:0.2}    >"),q+vec2(287.,0.),22.,WHITE);
                }
                u.text(f,"Arrows   Adjust       H   Hide       Enter   Capture       Esc   Return",vec2(u.width-48.,u.height-72.),20.,Face::Body,1.,0.3,WHITE,0.93);
            }
            Screen::Photo=>{}
        }
        if self.debug>0&&self.enabled(){
            let g=&self.world.g;let s=self.world.stats;let o=self.view.origin;
            u.rect(vec2(21.,22.),vec2(562.,if self.debug==2{519.}else{272.}),NIGHT,0.91);
            let lines=[
                format!("{:0.1} fps     {:0.2} ms     {} x {}",metrics.fps,metrics.millis,metrics.size.0,metrics.size.1),
                format!("{}   /   {}",self.catalog.family(g.family),g.style_name()),
                format!("ID   {:016X}    /    {} hops",g.id,self.run.atlas.len()),
                format!("Cell  {:?}     {:?}",o,self.player.mode),
                format!("Active {}    Planned {}    In flight {}",s.active,s.queued,s.pending),
                format!("Integrate {} us   /   {} KiB",s.micros,s.bytes/1024),
                format!("{} triangles     Pool {} MiB",metrics.triangles,metrics.gpu_mb),
                format!("Focus {:0.2} m     Gate {:0.1} m",self.focused,self.gate_dist),
                metrics.name.clone()
            ];
            for (i,line) in lines.iter().enumerate(){u.label(f,line,vec2(41.,47.+i as f32*27.),17.,if i==0{GOLD}else{WHITE});}
            if self.debug==2{
                let a=vec2(183.,404.);
                for (&key,tile)in &self.world.tiles{
                    if key[1]!=o[1]{continue}let d=offset(o,key)/32.;
                    u.rect(a+d.xz()*10.,Vec2::splat(9.),[0xf1ac4c,0x72cbb5,0x6297c9,0x70688b][tile.lod as usize],0.9);
                }
                u.diamond(a+Vec2::splat(4.5),4.,WHITE,1.);
                for(i,v)in[format!("Scale   {:0.2}",g.scale),format!("Gravity   {:0.2}",g.gravity),format!("Strangeness   {:0.2}",g.strange),format!("Splice   {:02}",g.splice),format!("Anomaly   {}",g.anomaly)].iter().enumerate(){
                    u.label(f,v,vec2(337.,334.+i as f32*29.),18.,DIM);
                }
            }
        }
        if self.toast_time>0.&&self.departure_alpha()==0.{
            let p=vec2(u.width*0.5,56.);let w=f.width(&self.toast,Face::Body,21.,0.4)+69.;
            u.rect(p-vec2(w*0.5,24.),vec2(w,49.),NIGHT,0.89);u.center_text(f,&self.toast,p,21.,WHITE);
        }
    }
}
const IVORY_TONE:u32=0xfdf4e3;
use glam::Mat2;
