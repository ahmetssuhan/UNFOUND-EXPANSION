#![forbid(unsafe_code)]
#![cfg_attr(all(windows, not(debug_assertions)),windows_subsystem="windows")]

use gen_core::*;
use uf_render::{Gpu,Renderer,wgpu};
use uf_game::{Game,Controls,Movement,Nav,Screen,Metrics,Fonts,Canvas};
use uf_save::{Settings,Store};
use uf_audio::Audio;
use winit::{
    application::ApplicationHandler, event::{DeviceEvent,DeviceId,WindowEvent,ElementState,MouseButton,MouseScrollDelta},
    event_loop::{EventLoop,ActiveEventLoop,ControlFlow},window::{Window,WindowId,WindowAttributes,CursorGrabMode,Fullscreen,Icon},
    keyboard::{PhysicalKey,KeyCode},dpi::{LogicalSize,PhysicalPosition},
};
use std::{sync::Arc,time::{Duration,Instant},path::{Path,PathBuf},fs,collections::HashSet};
use gilrs::{Gilrs,Axis,Button,EventType};

mod lab;

#[derive(Clone,Debug)]
struct Args(Vec<String>);
impl Args{
    fn has(&self,opt:&str)->bool{self.0.iter().any(|s|s==opt)}
    fn value(&self,opt:&str)->Option<&str>{self.0.windows(2).find(|x|x[0]==opt).map(|x|x[1].as_str())}
    fn number(&self,opt:&str,n:u64)->u64{self.value(opt).and_then(|v|v.parse().ok()).unwrap_or(n)}
    fn seed(&self)->u64{self.number("--seed",161644)}
    fn family(&self)->u8{self.number("--family",2).min(255)as u8}
    fn directory(&self)->PathBuf{self.value("--out").map_or_else(||uf_save::root().join("Lab"),PathBuf::from)}
}
fn log(message:&str){
    eprintln!("{message}");let root=uf_save::root();
    let _=fs::create_dir_all(&root);
    if let Ok(mut file)=fs::OpenOptions::new().create(true).append(true).open(root.join("engine.log")){
        use std::io::Write;let _=writeln!(file,"{}  {message}",uf_save::now());
    }
}
fn main(){
    let default_hook=std::panic::take_hook();
    std::panic::set_hook(Box::new(move|info|{log(&format!("Fatal: {info}"));default_hook(info);}));
    if let Err(e)=go(){log(&e);std::process::exit(1)}
}
fn go()->Result<(),String>{
    let args=Args(std::env::args().collect());
    let data=catalog();
    if lab::handle(&args,&data)?{return Ok(())}
    let events=EventLoop::new().map_err(|e|e.to_string())?;
    let mut app=App{args,data,run:None,err:None};
    events.run_app(&mut app).map_err(|e|e.to_string())?;
    log("Window loop returned.");
    if let Some(e)=app.err{Err(e)}else{Ok(())}
}
fn content_root()->PathBuf{
    let exe=std::env::current_exe().unwrap_or_default();let folder=exe.parent().unwrap_or(Path::new("."));
    if folder.join("assets/data/families.ron").is_file(){folder.to_owned()}else{PathBuf::from(".")}
}
fn catalog()->Catalog{
    let root=content_root();
    let file=root.join("assets/data/families.ron");
    if let Ok(data)=fs::read_to_string(&file){
        match Catalog::parse(&data){
            Ok(mut c)=>{
                let exp2_data=fs::read_to_string(root.join("assets/data/families_exp2.ron")).ok();
                let exp2_src=exp2_data.as_deref().unwrap_or(CATALOG_EXP2);
                match c.merge_exp2(exp2_src){
                    Ok(())=>return c,
                    Err(e)=>log(&format!("Embedded catalog selected (exp2 merge): {e}")),
                }
            }
            Err(e)=>log(&format!("Embedded catalog selected: {e}")),
        }
    }
    Catalog::default()
}
fn icon()->Option<Icon>{
    let mut data=Vec::new();
    for j in 0..64{for i in 0..64{
        let p=vec2(i as f32-31.5,j as f32-31.5);let r=p.length();let phase=p.y.atan2(p.x);
        let a=(phase*4.).sin().abs();let spike=r<8.+14.*(1.-a).powf(3.);
        let gold=(r-24.).abs()<1.2||spike||r<4.;
        data.extend(if r>31.5{[0u8;4]}else if gold{[246,201,132,255]}else{[21,24,42,255]});
    }}Icon::from_rgba(data,64,64).ok()
}
struct App{args:Args,data:Catalog,run:Option<Runtime>,err:Option<String>}
struct Runtime{
    window:Arc<Window>,surface:wgpu::Surface<'static>,config:wgpu::SurfaceConfiguration,renderer:Renderer,game:Game,audio:Option<Audio>,pad:Option<Gilrs>,
    fonts:Fonts,canvas:Canvas,metrics:Metrics,keys:HashSet<KeyCode>,movement:[bool;11],cursor:Vec2,grab:bool,focused:bool,control:Controls,stick:Vec2,
    last:Instant,stat_start:Instant,frames:u32,total:u64,cpu_ms_acc:f32,scale:f32,stamp:Instant,asset_time:Option<std::time::SystemTime>,thumbnail:Option<u64>,
    hidden:bool,present:bool,attempts:u64,no_save:bool,window_smoke:u64,photo_seq:u64,is_full:bool,last_menu:Screen,first_frame:bool,quality:u8,
}
fn nav_for_key(key:KeyCode)->Option<Nav>{
    use KeyCode::*;Some(match key{
        ArrowUp=>Nav::Up,ArrowDown=>Nav::Down,ArrowLeft=>Nav::Left,ArrowRight=>Nav::Right,Enter|NumpadEnter=>Nav::Accept,Escape=>Nav::Back,
        F11=>Nav::Toggle,F12=>Nav::Shot,KeyH=>Nav::Hide,_=>return None
    })
}
fn asset_stamp()->Option<std::time::SystemTime>{
    let root=content_root();
    let mut date=fs::metadata(root.join("assets/data/families.ron")).and_then(|m|m.modified()).ok();
    if let Ok(files)=fs::read_dir(root.join("shaders")){for file in files.flatten(){if let Ok(t)=file.metadata().and_then(|v|v.modified()){date=date.max(Some(t));}}}
    date
}
impl Runtime{
    fn create(events:&ActiveEventLoop,args:&Args,c:Catalog)->Result<Self,String>{
        let hidden=args.has("--window-smoke");
        let no_save=hidden||args.has("--gallery")||args.has("--demo")||args.has("--no-save");
        let mut settings=if no_save{Settings::default()}else{Settings::read()};
        if let Some(lang)=args.value("--lang"){settings.turkish=lang=="tr";}
        if let Some(t)=args.value("--tier").and_then(|s|s.parse::<u8>().ok()){settings.tier=t.min(2);settings.scale=[0.75,0.85,1.][settings.tier as usize];}
        let attrs=WindowAttributes::default().with_title("UNFOUND").with_visible(false).with_window_icon(icon())
            .with_inner_size(LogicalSize::new(1280.,720.)).with_min_inner_size(LogicalSize::new(640.,360.));
        let win=Arc::new(events.create_window(attrs).map_err(|e|e.to_string())?);
        let size=win.inner_size();
        let instance=uf_render::instance();let surface=instance.create_surface(win.clone()).map_err(|e|e.to_string())?;
        let mut gpu=Gpu::new(&instance,Some(&surface),args.has("--integrated"))?;
        gpu.integrated|=args.has("--eco");
        log(&format!("Adapter {}  {}x{}",gpu.name,size.width,size.height));
        let mut config=surface.get_default_config(&gpu.adapter,size.width,size.height).ok_or("No compatible surface")?;
        if let Some(f)=surface.get_capabilities(&gpu.adapter).formats.into_iter().find(wgpu::TextureFormat::is_srgb){config.format=f;}
        config.present_mode=wgpu::PresentMode::AutoVsync;
        surface.configure(&gpu.device,&config);
        let metrics=Metrics{name:gpu.name.clone(),..Default::default()};
        let mut renderer=Renderer::new(gpu,size.width,size.height,Some(config.format))?;
        let(fonts,atlas)=Fonts::load()?;renderer.set_atlas(uf_ui::SIDE,uf_ui::SIDE,&atlas);
        let devices=!hidden||args.has("--devices");
        if hidden{settings.volume=0.;}
        let audio=if args.has("--mute")||!devices{None}else{Audio::open().map_err(|e|log(&e)).ok()};
        let pad=if !devices{None}else{Gilrs::new().map_err(|e|log(&e.to_string())).ok()};
        if devices{log(&format!("Audio ready = {}, controller service ready = {}",audio.is_some(),pad.is_some()));}
        let seed=if args.has("--seed")||no_save{Some(args.seed())}else{None};
        let mut game=Game::new(c,settings,(!no_save).then(Store::default),seed);
        if let Some(a)=&audio{game.vo_placeholder=a.status().using_placeholder_vo;log(&format!("Sound bank {:?}",a.status()));}
        game.set_economy(renderer.gpu.integrated);
        if args.has("--gallery"){game.gallery_world(args.family(),args.seed(),false);}
        else if args.has("--demo")||args.has("--begin")||hidden{game.begin(false);}
        let instant=Instant::now();let scale=game.settings.scale;let quality=game.settings.tier;
        if !hidden{win.set_visible(true);}
        Ok(Self{window:win,surface,config,renderer,game,audio,pad,fonts,canvas:Canvas::default(),metrics,keys:HashSet::new(),movement:[false;11],cursor:Vec2::ZERO,grab:false,focused:true,
            control:Controls::default(),stick:Vec2::ZERO,last:instant,stat_start:instant,frames:0,total:0,cpu_ms_acc:0.,scale,stamp:instant,asset_time:asset_stamp(),thumbnail:None,
            hidden,present:!hidden||args.has("--present"),attempts:0,no_save,window_smoke:args.number("--window-smoke",60),photo_seq:0,is_full:false,last_menu:Screen::Title,first_frame:true,quality})
    }
    fn sync_mouse(&mut self){
        let wanted=self.focused&&self.game.enabled()&&!self.hidden;
        if self.game.screen!=self.last_menu{
            self.last_menu=self.game.screen;self.keys.clear();self.movement.fill(false);self.control=Controls::default();self.stick=Vec2::ZERO;
        }
        if self.grab!=wanted{
            self.grab=wanted;self.window.set_cursor_visible(!wanted);
            if wanted{
                let _=self.window.set_cursor_grab(CursorGrabMode::Locked).or_else(|_|self.window.set_cursor_grab(CursorGrabMode::Confined));
                let _=self.window.set_cursor_position(PhysicalPosition::new(self.config.width/2,self.config.height/2));
            }else{let _=self.window.set_cursor_grab(CursorGrabMode::None);}
        }
        if self.game.settings.fullscreen!=self.is_full&&!self.hidden{
            self.is_full=self.game.settings.fullscreen;
            self.window.set_fullscreen(self.is_full.then(||Fullscreen::Borderless(self.window.current_monitor())));
        }
    }
    fn keyboard(&mut self,key:KeyCode,pressed:bool,repeated:bool){
        self.game.gamepad=false;
        if pressed{self.keys.insert(key);}else{self.keys.remove(&key);}
        let name=format!("{key:?}");
        if self.game.binding.is_some(){if pressed&&!repeated{self.game.rebind(name);}return}
        let action=self.game.settings.controls.iter().position(|v|v==&name);
        if let Some(i)=action{self.movement[i]=pressed;}
        if !pressed{return}
        if repeated&&(!matches!(key,KeyCode::ArrowLeft|KeyCode::ArrowRight|KeyCode::ArrowDown|KeyCode::ArrowUp)||self.game.screen==Screen::Play){return}
        if key==KeyCode::F3{self.game.debug=(self.game.debug+1)%3;return}
        if key==KeyCode::F4&&self.game.enabled(){self.game.style_debug=!self.game.style_debug;self.game.notify(if self.game.style_debug{"Style Zone Debug: ON"}else{"Style Zone Debug: OFF"});return}
        if key==KeyCode::F6&&self.game.gallery&&self.game.enabled(){self.game.cycle_portal_transition();return}
        if key==KeyCode::F7&&self.game.enabled()&&(self.game.gallery||self.game.debug>0){self.game.cycle_anomaly();return}
        if key==KeyCode::F8&&self.game.enabled(){self.game.composer_preview=!self.game.composer_preview;self.game.notify(if self.game.composer_preview{"Composer 20-World Preview: ON"}else{"Composer 20-World Preview: OFF"});return}
        if self.game.screen==Screen::Play{
            let tool_key=match key{
                KeyCode::Digit0=>Some(0),KeyCode::Digit1=>Some(1),KeyCode::Digit2=>Some(2),
                KeyCode::Digit3=>Some(3),KeyCode::Digit4=>Some(4),KeyCode::Digit5=>Some(5),KeyCode::Digit6=>Some(6),
                KeyCode::Digit7=>Some(7),KeyCode::Digit8=>Some(8),KeyCode::Digit9=>Some(9),
                KeyCode::BracketLeft=>Some(250),KeyCode::BracketRight=>Some(251),
                _=>None,
            };
            if let Some(t)=tool_key{self.control.tool=Some(t);return;}
            if key==KeyCode::KeyG{self.control.grab=true;return;}
        }
        if key==KeyCode::F9{self.game.show_lines();return}
        if key==KeyCode::F10&&self.game.enabled(){self.game.lab_overlay=!self.game.lab_overlay;self.game.notify(if self.game.lab_overlay{"Developer Labs: ON"}else{"Developer Labs: OFF"});return}
        if self.game.gallery&&self.game.screen==Screen::Play&&matches!(key,KeyCode::KeyN|KeyCode::KeyM){
            let f=self.game.world.g.family;let id=self.game.world.g.id;
            let n_fam=self.game.catalog.families.len().max(1) as u8;
            self.game.gallery_world(if key==KeyCode::KeyN{f%n_fam+1}else{f},mix(id^641),false);return;
        }
        if key==KeyCode::F2&&self.game.gallery{self.game.force_next();return}
        if let Some(i)=action{
            if self.game.screen==Screen::Play{
                match i{4=>self.control.walk.jump=true,7=>self.control.interact=true,8=>self.game.nav(Nav::Atlas),9=>self.game.nav(Nav::Photo),10=>self.control.find=true,_=>{}}return;
            }
            if i==8&&self.game.screen==Screen::Atlas{self.game.nav(Nav::Atlas);return}
            if i==9&&self.game.screen==Screen::Photo{self.game.nav(Nav::Photo);return}
        }
        if let Some(nav)=nav_for_key(key){self.game.nav(nav);}
    }
    fn pad(&mut self,dt:f32){
        let Some(gilrs)=&mut self.pad else{return};
        while let Some(ev)=gilrs.next_event(){
            if let EventType::ButtonPressed(b,_) = ev.event{
                self.game.gamepad=true;
                let nav=match b{
                    Button::Start=>Some(Nav::Back),Button::South if self.game.screen==Screen::Play=>{self.control.walk.jump=true;None}
                    Button::South=>Some(Nav::Accept),Button::East if self.game.screen!=Screen::Play=>Some(Nav::Back),
                    Button::West=>{self.control.interact=true;None}Button::North=>Some(Nav::Photo),Button::Select=>Some(Nav::Atlas),
                    Button::RightTrigger=>{self.control.find=true;None}
                    Button::DPadLeft=>Some(Nav::Left),Button::DPadRight=>Some(Nav::Right),Button::DPadUp=>Some(Nav::Up),Button::DPadDown=>Some(Nav::Down),_=>None
                };
                if let Some(v)=nav{self.game.nav(v)}
            }
        }
        self.stick=Vec2::ZERO;
        if let Some((_,pad))=gilrs.gamepads().next(){
            let dz=|x:f32|(x.abs()-0.15).max(0.)*x.signum()/0.85;
            self.stick=vec2(dz(pad.value(Axis::LeftStickX)),dz(pad.value(Axis::LeftStickY)));
            let look=vec2(dz(pad.value(Axis::RightStickX)),-dz(pad.value(Axis::RightStickY)));
            if self.game.enabled(){self.game.look(look*dt*1080.);}
            self.control.walk.run|=pad.is_pressed(Button::LeftThumb);
            self.control.walk.crouch|=pad.is_pressed(Button::East);self.control.walk.up|=pad.is_pressed(Button::South);
        }
    }
    fn poll_data(&mut self){
        if self.stamp.elapsed()<Duration::from_millis(1260){return}self.stamp=Instant::now();
        let stamp=asset_stamp();if stamp==self.asset_time{return}
        self.asset_time=stamp;
        match self.renderer.reload_shaders(&content_root().join("shaders")){
            Ok(())=>{self.game.catalog=catalog();self.game.next=None;self.game.notify("Shaders and world recipes updated.");}
            Err(e)=>{log(&e);self.game.notify("Shader error. Previous version retained.");}
        }
    }
    fn atlas(&mut self){
        if self.game.screen!=Screen::Atlas{return}
        let Some(page)=self.game.run.atlas.get(self.game.page)else{return};
        if self.thumbnail==Some(page.world_id){self.game.thumbnail_visible=true;return}
        if let Some(store)=self.game.store.as_ref(){
            let path=store.thumbnail(self.game.run.universe_seed,page.world_id);
            if let Ok(img)=image::open(path){let data=img.to_rgba8();
                if data.dimensions()==(uf_ui::PHOTO_W,uf_ui::PHOTO_H){
                    self.renderer.atlas_region(uf_ui::PHOTO_X,uf_ui::PHOTO_Y,uf_ui::PHOTO_W,uf_ui::PHOTO_H,&data);
                    self.thumbnail=Some(page.world_id);self.game.thumbnail_visible=true;
                }
            }
        }
    }
    fn picture(&mut self){
        if self.game.thumbnail{
            self.game.thumbnail=false;
            if let Some(store)=&self.game.store{
                let path=store.thumbnail(self.game.run.universe_seed,self.game.world.g.id);
                if !path.exists(){
                    if let Ok(data)=self.renderer.pixels(){
                        let (w,h)=(self.renderer.width,self.renderer.height);
                        let _=std::thread::Builder::new().name("album".into()).spawn(move||{
                            if let Some(img)=image::RgbaImage::from_raw(w,h,data){
                                let img=image::imageops::thumbnail(&img,uf_ui::PHOTO_W,uf_ui::PHOTO_H);
                                let _=fs::create_dir_all(path.parent().unwrap());let _=img.save(path);
                            }
                        });
                    }
                }
            }
        }
        if self.game.screenshot{
            self.photo_seq+=1;self.game.screenshot=false;
            let dir=uf_save::root().join("Photos");
            let path=dir.join(format!("unfound-{}-{}.png",uf_save::now(),self.photo_seq));
            let result=fs::create_dir_all(&dir).map_err(|e|e.to_string()).and_then(|_|self.renderer.photograph(&path));
            self.game.notify(match result{Ok(())=>format!("{}  {}",if self.game.settings.turkish{"Kaydedildi"}else{"Saved to"},path.display()),Err(e)=>e});
        }
    }
    fn render(&mut self,events:&ActiveEventLoop){
        if self.game.quit||events.exiting(){events.exit();return}
        let now=Instant::now();
        let dt=(now-self.last).as_secs_f32().min(0.12);self.last=now;
        let a=self.movement;
        self.control.walk.axes=vec2(a[3]as u8 as f32-a[2]as u8 as f32,a[0]as u8 as f32-a[1]as u8 as f32);
        self.control.walk.run=a[5];self.control.walk.crouch=a[6];self.control.walk.up=a[4];
        if self.focused{self.pad(dt);}
        self.control.walk.axes=(self.control.walk.axes+self.stick).clamp_length_max(1.);
        self.control.walk.descend=self.control.walk.crouch;
        if self.hidden{self.control.walk.axes=Vec2::Y;self.control.interact=self.total==34||self.total==220;}
        self.game.update(if self.hidden{1./60.}else{dt},self.control);
        self.control=Controls::default();
        for cmd in self.game.commands.drain(..){if let Some(audio)=&self.audio{audio.send(cmd);}}
        if self.game.dirty_settings{
            self.game.dirty_settings=false;self.scale=self.game.settings.scale;
            if !self.no_save{if let Err(e)=self.game.settings.save(){self.game.notify(e);}}
        }
        self.sync_mouse();
        if self.game.want_clear{self.game.want_clear=false;self.renderer.clear_cache();}
        if cfg!(debug_assertions)||cfg!(feature="devtools"){self.poll_data();}
        self.atlas();
        self.canvas.begin(self.config.width,self.config.height);
        if !self.game.screenshot&&!self.game.thumbnail{self.game.overlay(&mut self.canvas,&self.fonts,&self.metrics);}
        if self.hidden{
            self.attempts+=1;
            if self.attempts>self.window_smoke+240{log("Window surface stayed unavailable.");events.exit();return}
        }
        let surface_texture=if !self.present{None}else{
            use wgpu::CurrentSurfaceTexture::*;
            match self.surface.get_current_texture(){
                Success(frame)|Suboptimal(frame)=>Some(frame),
                Outdated|Lost=>{self.surface.configure(&self.renderer.gpu.device,&self.config);return}
                _=>{return}
            }
        };
        let target=surface_texture.as_ref().map(|frame|frame.texture.create_view(&Default::default()));
        self.renderer.tier=self.game.settings.tier;
        self.renderer.scale=self.scale;
        let scene=self.game.scene();
        let active_lights=scene.lights.len();
        self.renderer.draw(&scene,self.game.preview().as_ref(),&self.canvas.vertices,target.as_ref());
        self.cpu_ms_acc+=now.elapsed().as_secs_f32()*1000.;
        if let Some(frame)=surface_texture{self.window.pre_present_notify();self.renderer.gpu.queue.present(frame);}
        self.picture();
        self.total+=1;self.frames+=1;
        let sec=(now-self.stat_start).as_secs_f32();
        if self.first_frame||sec>0.61{
            let stats=self.renderer.stats();
            self.metrics.fps=self.frames as f32/sec.max(0.001);
            self.metrics.millis=1000./self.metrics.fps.max(0.001);self.metrics.cpu_ms=self.cpu_ms_acc/self.frames.max(1) as f32;self.cpu_ms_acc=0.;
            self.metrics.gpu_mb=stats.pool_mb;self.metrics.triangles=stats.triangles;self.metrics.draws=stats.draws;self.metrics.instances=stats.instances;
            self.metrics.lights=active_lights;self.metrics.chunk_kb=self.game.world.tiles.values().map(|t|t.chunk.bytes()).sum::<usize>()/1024;self.metrics.size=stats.resolution;
            if self.game.settings.dynamic&&self.game.screen==Screen::Play&&!self.first_frame&&self.game.world.g.style!=1{
                let limit=self.game.settings.scale;
                if self.metrics.fps<48.&&self.scale>0.51{self.scale=(self.scale-0.06).max(0.5);}
                else if self.metrics.fps>58.&&self.scale<limit{self.scale=(self.scale+0.025).min(limit);}
            }
            self.quality=self.game.settings.tier;self.stat_start=now;self.frames=0;self.first_frame=false;
        }
        if self.hidden&&self.total>=self.window_smoke{
            log(&format!("Native loop OK, {} frames, {} triangles, present={}, family={}",self.total,self.renderer.stats().triangles,self.present,self.game.world.g.family));events.exit();
        }
    }
    fn resize(&mut self,w:u32,h:u32){if w<16||h<16{return}self.config.width=w;self.config.height=h;
        self.surface.configure(&self.renderer.gpu.device,&self.config);self.renderer.resize(w,h);}
}
impl ApplicationHandler for App{
    fn resumed(&mut self,events:&ActiveEventLoop){
        if self.run.is_some(){return}
        match Runtime::create(events,&self.args,self.data.clone()){
            Ok(rt)=>{self.run=Some(rt);events.set_control_flow(ControlFlow::Poll);}
            Err(e)=>{self.err=Some(e);events.exit();}
        }
    }
    fn window_event(&mut self,events:&ActiveEventLoop,_:WindowId,event:WindowEvent){
        let Some(s)=self.run.as_mut()else{return};
        match event{
            WindowEvent::CloseRequested=>{s.game.checkpoint();events.exit();}
            WindowEvent::Resized(size)=>s.resize(size.width,size.height),
            WindowEvent::Focused(v)=>{s.focused=v;if !v&&!s.hidden{s.game.focus_lost();s.keys.clear();s.movement.fill(false);}s.sync_mouse();}
            WindowEvent::RedrawRequested if !s.hidden=>s.render(events),
            WindowEvent::KeyboardInput{event,..}=>{if let PhysicalKey::Code(key)=event.physical_key{s.keyboard(key,event.state==ElementState::Pressed,event.repeat);}}
            WindowEvent::CursorMoved{position,..}=>{
                s.cursor=vec2(position.x as f32,position.y as f32);
                if !s.grab{
                    if let Some(i)=s.canvas.hit(s.cursor){s.game.nav(Nav::Hover(i));}
                }else if s.focused{
                    let p=PhysicalPosition::new(s.config.width/2,s.config.height/2);
                    if (s.cursor-vec2(p.x as f32,p.y as f32)).length_squared()>96.*96.{let _=s.window.set_cursor_position(p);}
                }
            }
            WindowEvent::MouseInput{state:ElementState::Pressed,button,..}=>{
                s.game.gamepad=false;
                if button==MouseButton::Left{
                    if s.game.screen==Screen::Play{s.control.interact=true;}
                    else if s.game.screen==Screen::Photo{s.game.screenshot=true;}
                    else if let Some(i)=s.canvas.hit(s.cursor){s.game.nav(Nav::Select(i));}
                }else if button==MouseButton::Right&&!s.game.enabled(){s.game.nav(Nav::Back);}
            }
            WindowEvent::MouseWheel{delta,..}=>{
                let y=match delta{MouseScrollDelta::LineDelta(_,v)=>v,MouseScrollDelta::PixelDelta(v)=>v.y as f32};
                if s.game.screen==Screen::Photo||s.game.screen==Screen::Settings{s.game.nav(if y>0.{Nav::Right}else{Nav::Left});}
                else if !s.game.enabled(){s.game.nav(if y>0.{Nav::Up}else{Nav::Down});}
            }
            _=>{}
        }
        s.sync_mouse();
    }
    fn device_event(&mut self,_:&ActiveEventLoop,_:DeviceId,e:DeviceEvent){
        if let Some(s)=&mut self.run{if s.grab&&s.focused{
            if let DeviceEvent::MouseMotion{delta:(x,y)}=e{s.game.look(vec2(x as f32,y as f32));}
        }}
    }
    fn about_to_wait(&mut self,events:&ActiveEventLoop){
        if let Some(s)=&mut self.run{
            if s.hidden{s.render(events);}
            else{
                if !s.focused||s.window.is_minimized()==Some(true){
                    events.set_control_flow(ControlFlow::WaitUntil(Instant::now()+Duration::from_millis(150)));
                }else{events.set_control_flow(ControlFlow::Poll);}
                if s.window.is_minimized()!=Some(true){s.window.request_redraw();}
            }
        }
    }
    fn exiting(&mut self,_:&ActiveEventLoop){
        if let Some(s)=self.run.take(){
            s.window.set_cursor_visible(true);let _=s.window.set_cursor_grab(CursorGrabMode::None);
            s.renderer.gpu.wait();
            let window=s.window.clone();
            drop(s);
            drop(window);
            log("Native resources released.");
        }
    }
}
