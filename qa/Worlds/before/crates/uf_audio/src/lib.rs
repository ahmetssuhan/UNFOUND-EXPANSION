#![forbid(unsafe_code)]
use cpal::{traits::{DeviceTrait,HostTrait,StreamTrait},FromSample,SampleFormat,SizedSample};
use crossbeam_channel::{bounded,Receiver,Sender};
use serde::Deserialize;
use std::collections::{BTreeMap,HashMap};
use std::f32::consts::PI;
use std::f32::consts::TAU;
use std::path::{Path,PathBuf};
use std::sync::Arc;
use uf_core::Rng;

#[derive(Clone,Copy,Debug)]
pub enum Sound{Step,Tick,Knock,Handle,Drawer,Wardrobe,Close,Cross,Chime,Page,Seat,Click,Flap}

#[derive(Clone,Copy,Debug)]
pub enum Command{
    World{seed:u64,family:u8},
    Mix{master:f32,bed:f32,music:f32,gate:f32,water:bool,paused:bool},
    Cue(Sound),
    Pan(f32),
    Voice{id:&'static str,take:usize,spatial:Option<[f32;3]>,occlusion:u8},
    Preview(Option<(&'static str,usize)>),
    Levels{voice:f32,effects:f32,environment:[f32;4]},
    Listener{pos:[f32;3],forward:[f32;3],right:[f32;3]},
    KitchenBed{active:bool,swell:f32,lpf_hz:f32},
    Duck{target_db:f32,fade_s:f32},
    SealCut,
    SurfaceStep{surface:u8,run:bool},
    Impact{mat_a:u8,mat_b:u8,impulse:f32,mass:f32,pan:f32},
    Reverb{rt60:f32,wet:f32},
    Event{name:&'static str,pan:f32,gain:f32},
}

#[derive(Clone,Debug,Default)]
pub struct AudioStatus{
    pub loaded_vo:usize,
    pub loaded_music:usize,
    pub loaded_sfx:usize,
    pub using_placeholder_vo:bool,
}

#[derive(Clone,Debug,Deserialize)]
pub struct SfxEntry{
    pub id:String,
    #[allow(dead_code)]
    cat:String,
    #[allow(dead_code)]
    looping:bool,
    #[allow(dead_code)]
    target_lufs:f32,
    pub pitch_jit:f32,
    pub gain_db:f32,
    pub no_repeat:usize,
    pub max_inst:usize,
    pub cooldown_ms:u32,
}
#[derive(Clone,Debug,Deserialize)]
struct SfxCatalogueFile{
    #[allow(dead_code)]
    version:u32,
    prefer_stock:bool,
    events:Vec<SfxEntry>,
}

/// Shared bank of PCM clips loaded from `assets/audio/` or `%LOCALAPPDATA%/UNFOUND-Expansion/assets/audio/`.
#[derive(Clone,Default)]
pub struct AudioBank{
    pub vo:HashMap<String,Arc<Vec<f32>>>,
    music:Vec<Arc<Vec<u8>>>,
    pub sfx:HashMap<String,Vec<Arc<Vec<f32>>>>,
    pub meta:HashMap<String,SfxEntry>,
    pub prefer_stock:bool,
    pub using_placeholder_vo:bool,
}

fn db_to_lin(db:f32)->f32{10_f32.powf(db/20.)}

fn candidate_audio_roots()->Vec<PathBuf>{
    let mut roots=Vec::new();
    if let Ok(p)=std::env::current_exe(){
        if let Some(dir)=p.parent(){roots.push(dir.join("assets/audio"));}
    }
    roots.push(PathBuf::from("assets/audio"));
    if let Some(custom)=std::env::var_os("UNFOUND_ASSETS"){
        roots.push(PathBuf::from(custom).join("audio"));
    }
    if let Some(local)=std::env::var_os("LOCALAPPDATA"){
        roots.push(PathBuf::from(local).join("UNFOUND-Expansion/assets/audio"));
    }
    roots
}

/// Pure-Rust PCM WAV decoder (16-bit PCM, 24-bit PCM, 32-bit IEEE float; mono/stereo -> mono f32).
pub fn decode_wav(bytes:&[u8],target_rate:u32)->Option<Vec<f32>>{
    if bytes.len()<44||&bytes[0..4]!=b"RIFF"||&bytes[8..12]!=b"WAVE"{return None;}
    let mut pos=12usize;
    let mut fmt_tag=0u16;
    let mut channels=0u16;
    let mut src_rate=0u32;
    let mut bits=0u16;
    let mut data_slice:Option<&[u8]>=None;
    while pos+8<=bytes.len(){
        let id=&bytes[pos..pos+4];
        let size=u32::from_le_bytes(bytes[pos+4..pos+8].try_into().ok()?) as usize;
        let start=pos+8;
        let end=start.saturating_add(size).min(bytes.len());
        if id==b"fmt "&&end-start>=16{
            fmt_tag=u16::from_le_bytes([bytes[start],bytes[start+1]]);
            channels=u16::from_le_bytes([bytes[start+2],bytes[start+3]]);
            src_rate=u32::from_le_bytes(bytes[start+4..start+8].try_into().ok()?);
            bits=u16::from_le_bytes([bytes[start+14],bytes[start+15]]);
        }else if id==b"data"{
            data_slice=Some(&bytes[start..end]);
        }
        pos=start+size+(size&1);
    }
    let raw=data_slice?;
    if channels==0||src_rate==0{return None;}
    let ch=channels as usize;
    let mono:Vec<f32>=match (fmt_tag,bits){
        (1,16)=>{
            let step=2*ch;
            raw.chunks_exact(step).map(|f|{
                let mut acc=0f32;
                for c in 0..ch{
                    let v=i16::from_le_bytes([f[c*2],f[c*2+1]]) as f32/32768.;
                    acc+=v;
                }
                acc/ch as f32
            }).collect()
        }
        (1,24)=>{
            let step=3*ch;
            raw.chunks_exact(step).map(|f|{
                let mut acc=0f32;
                for c in 0..ch{
                    let b=&f[c*3..c*3+3];
                    let raw24=((b[2] as i8 as i32)<<16)|((b[1] as i32)<<8)|(b[0] as i32);
                    acc+=raw24 as f32/8388608.;
                }
                acc/ch as f32
            }).collect()
        }
        (3,32)=>{
            let step=4*ch;
            raw.chunks_exact(step).map(|f|{
                let mut acc=0f32;
                for c in 0..ch{
                    acc+=f32::from_le_bytes([f[c*4],f[c*4+1],f[c*4+2],f[c*4+3]]);
                }
                acc/ch as f32
            }).collect()
        }
        _=>return None,
    };
    if mono.is_empty(){return None;}
    if src_rate==target_rate||target_rate==0{return Some(mono);}
    let ratio=src_rate as f64/target_rate as f64;
    let out_len=((mono.len() as f64/ratio).ceil() as usize).max(1);
    let mut out=Vec::with_capacity(out_len);
    for i in 0..out_len{
        let p=i as f64*ratio;
        let idx=(p.floor() as usize).min(mono.len()-1);
        let next=(idx+1).min(mono.len()-1);
        let frac=(p-idx as f64) as f32;
        out.push(mono[idx]*(1.-frac)+mono[next]*frac);
    }
    Some(out)
}

fn load_wav_file(path:&Path,target_rate:u32)->Option<Arc<Vec<f32>>>{
    let bytes=std::fs::read(path).ok()?;
    decode_wav(&bytes,target_rate).map(Arc::new)
}

// Keep source audio on disk. New VL-###.wav files take precedence on the next launch.
fn voice_dirs()->Vec<PathBuf>{
    let mut dirs=Vec::new();
    if let Some(local)=std::env::var_os("LOCALAPPDATA"){
        dirs.push(PathBuf::from(local).join("UNFOUND-Expansion/art_inbox/voice"));
    }
    dirs.extend(candidate_audio_roots().into_iter().map(|p|p.join("lines")));
    dirs
}
fn voice_files()->BTreeMap<String,PathBuf>{
    let mut out=BTreeMap::new();
    for dir in voice_dirs(){
        let Ok(entries)=std::fs::read_dir(&dir) else{continue};
        for f in entries.flatten(){
            let path=f.path();
            let Some(stem)=path.file_stem().and_then(|s|s.to_str()) else{continue};
            if !stem.starts_with("VL-")||!path.extension().is_some_and(|s|s.eq_ignore_ascii_case("wav")){continue;}
            out.entry(stem.to_owned()).or_insert(path);
        }
    }
    out
}
pub fn voice_times()->BTreeMap<String,f32>{
    voice_files().into_iter().filter_map(|(key,path)|{
        let clip=load_wav_file(&path,24000)?;
        Some((key,clip.len() as f32/24000.0))
    }).collect()
}
fn load_piano(path:&Path)->Option<Arc<Vec<u8>>>{
    // Importer writes canonical WAV PCM16 stereo at 44100 Hz.
    let bytes=std::fs::read(path).ok()?;
    if bytes.len()<52||&bytes[..4]!=b"RIFF"||&bytes[8..16]!=b"WAVEfmt "||
       &bytes[20..24]!=[1,0,2,0]||bytes[24..28]!=44100u32.to_le_bytes()||
       &bytes[34..36]!=[16,0]||&bytes[36..40]!=b"data"{return None;}
    Some(Arc::new(bytes))
}

impl AudioBank{
    pub fn load(target_rate:u32)->Self{
        let mut bank=Self{prefer_stock:true,..Default::default()};
        if let Ok(cat)=ron::from_str::<SfxCatalogueFile>(include_str!("../../../assets/data/sfx_catalogue.ron")){
            bank.prefer_stock=cat.prefer_stock;
            for e in cat.events{bank.meta.insert(e.id.clone(),e);}
        }
        for (key,path) in voice_files(){
            if let Some(mut clip)=load_wav_file(&path,target_rate){
                let rms=(clip.iter().map(|v|v*v).sum::<f32>()/clip.len().max(1) as f32).sqrt();
                let gain=(0.128/rms.max(0.001)).clamp(0.55,3.0);
                for v in Arc::make_mut(&mut clip){*v*=gain;}
                bank.vo.insert(key,clip);
            }
        }
        let roots=candidate_audio_roots();
        for name in ["nocturne.wav","ballade.wav"]{
            if let Some(bytes)=roots.iter().find_map(|dir|load_piano(&dir.join("music").join(name))){
                bank.music.push(bytes);
            }
        }
        let mut loaded=std::collections::BTreeSet::new();
        for root in roots{
            let sfx_dir=root.join("sfx");
            if sfx_dir.is_dir(){
                if let Ok(entries)=std::fs::read_dir(&sfx_dir){
                    let mut paths:Vec<_>=entries.flatten().map(|e|e.path()).collect();
                    paths.sort();
                    for p in paths{
                        if p.extension().and_then(|s|s.to_str()).map_or(true,|e|!e.eq_ignore_ascii_case("wav")){continue;}
                        let Some(stem)=p.file_stem().and_then(|s|s.to_str()) else{continue;};
                        // Group "<event>_01" variations under "<event>" as well as exact "<event>".
                        let base=stem.rsplit_once('_').and_then(|(a,b)|if b.chars().all(|c|c.is_ascii_digit()){Some(a)}else{None}).unwrap_or(stem);
                        if !loaded.insert(stem.to_owned()){continue}
                        if let Some(clip)=load_wav_file(&p,target_rate){
                            bank.sfx.entry(base.to_string()).or_default().push(clip);
                        }
                    }
                }
            }
        }
        bank.prefer_stock=true;
        bank
    }
    pub fn status(&self)->AudioStatus{
        AudioStatus{
            loaded_music:self.music.len(),
            loaded_vo:self.vo.len(),
            loaded_sfx:self.sfx.values().map(Vec::len).sum(),
            using_placeholder_vo:self.using_placeholder_vo,
        }
    }
    fn get_vo(&self,id:&str,take:usize)->Option<Arc<Vec<f32>>>{
        if take>0{
            let k=format!("{id}_take{take:02}");
            return self.vo.get(&k).cloned();
        }
        self.vo.get(id).cloned()
    }
}

/// M-84. RBJ Audio EQ Cookbook second-order biquad filter.
#[derive(Clone,Copy,Debug,Default)]
pub struct Biquad{
    b0:f32,b1:f32,b2:f32,a1:f32,a2:f32,z1:f32,z2:f32,
}
impl Biquad{
    pub fn identity()->Self{Self{b0:1.,b1:0.,b2:0.,a1:0.,a2:0.,z1:0.,z2:0.}}
    pub fn lowpass(hz:f32,q:f32,rate:f32)->Self{
        let fc=hz.clamp(20.,rate*0.45);let w0=TAU*fc/rate;
        let alpha=w0.sin()/(2.*q.max(0.1));let cosw=w0.cos();
        let a0=1.+alpha;
        Self{b0:(1.-cosw)*0.5/a0,b1:(1.-cosw)/a0,b2:(1.-cosw)*0.5/a0,a1:-2.*cosw/a0,a2:(1.-alpha)/a0,z1:0.,z2:0.}
    }
    pub fn highpass(hz:f32,q:f32,rate:f32)->Self{
        let fc=hz.clamp(20.,rate*0.45);let w0=TAU*fc/rate;
        let alpha=w0.sin()/(2.*q.max(0.1));let cosw=w0.cos();
        let a0=1.+alpha;
        Self{b0:(1.+cosw)*0.5/a0,b1:-(1.+cosw)/a0,b2:(1.+cosw)*0.5/a0,a1:-2.*cosw/a0,a2:(1.-alpha)/a0,z1:0.,z2:0.}
    }
    #[inline]
    pub fn process(&mut self,x:f32)->f32{
        let y=self.b0*x+self.z1;
        self.z1=self.b1*x-self.a1*y+self.z2;
        self.z2=self.b2*x-self.a2*y;
        y
    }
}

pub struct Audio{tx:Sender<Command>,_stream:cpal::Stream,status:AudioStatus}
impl Audio{
    pub fn open()->Result<Self,String>{
        let device=cpal::default_host().default_output_device().ok_or("No playback device")?;
        let config=device.default_output_config().map_err(|e|e.to_string())?;
        let rate=config.sample_rate();
        let bank=AudioBank::load(rate);
        let status=bank.status();
        let (tx,rx)=bounded(512);
        let stream=match config.sample_format(){
            SampleFormat::F32=>build::<f32>(&device,config.into(),rx,bank),
            SampleFormat::I16=>build::<i16>(&device,config.into(),rx,bank),
            SampleFormat::U16=>build::<u16>(&device,config.into(),rx,bank),
            SampleFormat::I32=>build::<i32>(&device,config.into(),rx,bank),
            _=>return Err("Audio format unavailable".into()),
        }?;
        stream.play().map_err(|e|e.to_string())?;
        Ok(Self{tx,_stream:stream,status})
    }
    pub fn send(&self,c:Command){let _=self.tx.try_send(c);}
    pub fn status(&self)->&AudioStatus{&self.status}
}
fn build<T:SizedSample+FromSample<f32>>(d:&cpal::Device,c:cpal::StreamConfig,rx:Receiver<Command>,bank:AudioBank)->Result<cpal::Stream,String>{
    let channels=c.channels as usize;
    let mut synth=Mixer::with_bank(c.sample_rate,bank);
    d.build_output_stream(c,move |out:&mut[T],_|{
        for cmd in rx.try_iter(){synth.command(cmd);}
        for frame in out.chunks_mut(channels){
            let [a,b]=synth.next_frame();
            for(i,v)in frame.iter_mut().enumerate(){
                *v=T::from_sample(if channels==1{(a+b)*0.5}else if i==0{a}else if i==1{b}else{0.});
            }
        }
    },|e|eprintln!("Audio: {e}"),None).map_err(|e|e.to_string())
}

#[derive(Clone)]
struct ClipVoice{
    clip:Arc<Vec<f32>>,
    cursor:f64,
    step:f64,
    gain:f32,
    pan:f32,
    active:bool,
}

struct DialogueVoice{
    clip:Arc<Vec<f32>>,
    cursor:f64,
    step:f64,
    gain:f32,
    occlusion:u8,
    spatial:Option<[f32;3]>,
    hpf:Biquad,
    lpf:Biquad,
    shadow_lpf:Biquad,
    itd:Delay,
    tail_env:f32,
}

struct Delay{data:Vec<f32>,i:usize}
impl Delay{
    fn new(n:usize)->Self{Self{data:vec![0.;n.max(1)],i:0}}
    fn push(&mut self,x:f32)->f32{let d=self.data[self.i];self.data[self.i]=x;self.i=(self.i+1)%self.data.len();d}
    fn tap(&self,back:usize)->f32{let len=self.data.len();self.data[(self.i+len-(back%len))%len]}
}

pub struct Mixer{
    rate:f32,dt:f32,family:u8,master:f32,target:f32,music:f32,bed:f32,gate:f32,gate_now:f32,pan:f32,under:bool,
    rng:Rng,tick:u64,echo:[Delay;4],feedback:[f32;4],low:[f32;2],level:f32,odd:bool,
    song:usize, song_frame:f64, music_gain:f32, speech:f32, effects:f32,
    beds:[Option<Arc<Vec<f32>>>;4], bed_gain:[f32;4], environment:[f32;4],
    paused:bool, preview:Option<DialogueVoice>,
    bank:AudioBank,
    clips:Vec<ClipVoice>,
    dialogues:Vec<DialogueVoice>,
    last_var:BTreeMap<String,[usize;2]>,
    last_tick:BTreeMap<String,u64>,
    listener_pos:[f32;3],
    listener_fwd:[f32;3],
    listener_right:[f32;3],
    kitchen_active:bool,
    kitchen_swell:f32,
    kitchen_lpf:Biquad,
    duck_gain:f32,
    duck_target:f32,
    duck_rate:f32,
    rt60:f32,
    reverb_wet:f32,
    vo_tail:f32,
}

impl Mixer{
    pub fn new(sample_rate:u32)->Self{
        Self::with_bank(sample_rate,AudioBank::load(sample_rate))
    }
    pub fn with_bank(sample_rate:u32,bank:AudioBank)->Self{
        let rate=sample_rate.max(8000) as f32;
        Self{
            rate,dt:1./rate,family:0,master:0.,target:0.5,music:0.55,bed:0.78,gate:0.,gate_now:0.,pan:0.,under:false,
            rng:Rng::new(161644),tick:0,song:0,song_frame:4.0*44100.,music_gain:0.,speech:1.,effects:0.8,paused:false,preview:None,
            beds:["wind","birds","river","rain"].map(|n|bank.sfx.get(n).and_then(|p|p.first()).cloned()),
            bed_gain:[0.;4],environment:[0.06,0.,0.,0.],
            echo:[0.0577,0.0747,0.0931,0.1277].map(|s|Delay::new((s*rate)as usize)),
            feedback:[0.;4],low:[0.;2],level:0.,odd:false,bank,clips:Vec::new(),dialogues:Vec::new(),
            last_var:BTreeMap::new(),last_tick:BTreeMap::new(),
            listener_pos:[0.,1.45,0.],listener_fwd:[0.,0.,-1.],listener_right:[1.,0.,0.],
            kitchen_active:false,kitchen_swell:0.,kitchen_lpf:Biquad::lowpass(1800.,0.707,rate),
            duck_gain:1.,duck_target:1.,duck_rate:1.,rt60:0.7,reverb_wet:1.,vo_tail:0.,
        }
    }
    pub fn bank(&self)->&AudioBank{&self.bank}
    fn play_event(&mut self,name:&str,pan:f32,gain:f32){
        let entry=self.bank.meta.get(name).cloned();
        let cooldown_samples=entry.as_ref().map_or(2400,|e|(e.cooldown_ms as f32*0.001*self.rate) as u64);
        if let Some(&prev)=self.last_tick.get(name){
            if self.tick.saturating_sub(prev)<cooldown_samples{return;}
        }
        let max_inst=entry.as_ref().map_or(8,|e|e.max_inst.max(1));
        if self.clips.len()>=24{self.clips.remove(0);}
        if !self.bank.prefer_stock{return;}
        let Some(pool)=self.bank.sfx.get(name) else{return;};
        if pool.is_empty(){return;}
        let n=pool.len();
        let last=self.last_var.get(name).copied().unwrap_or([usize::MAX;2]);
        let nr=entry.as_ref().map_or(2,|e|e.no_repeat);
        let mut chosen=self.rng.index(n as u32) as usize;
        if nr>=2&&n>2&&(chosen==last[0]||chosen==last[1]){
            for _ in 0..4{
                let c=self.rng.index(n as u32) as usize;
                if c!=last[0]&&c!=last[1]{chosen=c;break;}
            }
        }else if nr>=1&&n>=2&&chosen==last[0]{
            chosen=(chosen+1)%n;
        }
        self.last_var.insert(name.to_string(),[chosen,last[0]]);
        self.last_tick.insert(name.to_string(),self.tick);
        let pj=entry.as_ref().map_or(0.05,|e|e.pitch_jit);
        let gd=entry.as_ref().map_or(1.0,|e|e.gain_db);
        let step=(1.+self.rng.range(-pj,pj)) as f64;
        let g=gain*db_to_lin(self.rng.range(-gd,gd));
        if self.clips.iter().filter(|c|c.active).count()>=max_inst+8{return;}
        self.clips.push(ClipVoice{clip:pool[chosen].clone(),cursor:0.,step,gain:g,pan:pan.clamp(-1.,1.),active:true});
    }
    fn play_voice(&mut self,id:&str,take:usize,spatial:Option<[f32;3]>,occlusion:u8){
        self.dialogues.clear();
        if let Some(clip)=self.bank.get_vo(id,take){
            let (hpf_hz,lpf_hz,occ_db,step)=match occlusion{
                1=>(100.,4200.,-0.8,1.0),
                2=>(120.,1500.,-6.,1.0),
                _=>(80.,16000.,0.,1.0),
            };
            self.dialogues.push(DialogueVoice{
                clip,cursor:0.,step,gain:db_to_lin(occ_db)*1.25,occlusion,spatial,
                hpf:Biquad::highpass(hpf_hz,0.707,self.rate),
                lpf:Biquad::lowpass(lpf_hz,0.707,self.rate),
                shadow_lpf:Biquad::lowpass(2600.,0.707,self.rate),
                itd:Delay::new((self.rate*0.002) as usize),
                tail_env:if occlusion==2{1.0}else{0.0},
            });
        }
    }
    pub fn impact_event_for_pair(mat_a:u8,mat_b:u8,impulse:f32,mass:f32)->Option<(&'static str,f32)>{
        let j_min=0.05*mass.max(0.2);
        if impulse<j_min{return None;}
        let is_soft=|m:u8|matches!(m,3|13|24|28|33..=40|105..=118);
        let hard=if is_soft(mat_a)&&!is_soft(mat_b){mat_b}else{mat_a};
        let softness=match (is_soft(mat_a),is_soft(mat_b)){(true,true)=>1.0,(true,false)|(false,true)=>0.4,_=>0.0};
        let gain_db=(20.*(impulse/(mass.max(1.)*1.2)).max(0.01).log10()).clamp(-24.,0.)-softness*6.;
        let event=match hard{
            1|7|41..=56=>"impact_wood",
            4|16|161..=188=>"impact_metal",
            10|11|22|27|69..=76=>"impact_glass",
            26|77..=86=>"impact_ceramic",
            3|13|28|87..=100=>"impact_cloth",
            24|101..=108=>"impact_paper",
            _=>"impact_stone",
        };
        Some((event,db_to_lin(gain_db)))
    }
    pub fn command(&mut self,c:Command){
        match c{
            Command::World{seed,family}=>{
                self.family=family;self.rng=Rng::new(seed);self.kitchen_active=family==0;
            }
            Command::Levels{voice,effects,environment}=>{
                self.speech=voice;self.effects=effects;self.environment=environment;
            }
            Command::Preview(selection)=>{
                self.preview=None;
                if let Some((id,take))=selection{
                    let suspended=std::mem::take(&mut self.dialogues);
                    self.play_voice(id,take,None,0);
                    self.preview=self.dialogues.pop();
                    self.dialogues=suspended;
                }
            }
            Command::Pan(p)=>self.pan=p.clamp(-1.,1.),
            Command::Mix{master,bed,music,gate,water,paused}=>{
                self.paused=paused;
                self.target=master;
                self.bed=bed;self.music=music;self.gate=gate;self.under=water;
            }
            Command::Voice{id,take,spatial,occlusion}=>self.play_voice(id,take,spatial,occlusion),
            Command::Listener{pos,forward,right}=>{
                self.listener_pos=pos;self.listener_fwd=forward;self.listener_right=right;
            }
            Command::KitchenBed{active,swell,lpf_hz}=>{
                self.kitchen_active=active;
                self.kitchen_swell=swell.clamp(0.,12.);
                self.kitchen_lpf=Biquad::lowpass(lpf_hz.max(120.),0.707,self.rate);
            }
            Command::Duck{target_db,fade_s}=>{
                self.duck_target=db_to_lin(target_db).clamp(0.05,1.0);
                self.duck_rate=1./fade_s.max(0.05);
            }
            Command::SealCut=>{
                self.preview=None;self.dialogues.clear();
                self.feedback=[0.;4];
                self.vo_tail=0.;
                self.kitchen_active=false;
            }
            Command::SurfaceStep{surface,run}=>{
                self.odd=!self.odd;let pan=if self.odd{0.22}else{-0.22};
                let ev=match surface{
                    1|2=>"step_wood",5|10=>"step_gravel",6=>"step_grass",7=>"step_water",8|14=>"step_metal",
                    13=>return,_=>"step_boots",
                };
                self.play_event(ev,pan,if run{0.61}else{0.41});
            
            }
            Command::Impact{mat_a,mat_b,impulse,mass,pan}=>{
                if let Some((ev,g))=Self::impact_event_for_pair(mat_a,mat_b,impulse,mass){
                    let effect=match ev{
                        "impact_metal"=>"clang_metal","impact_glass"|"impact_ceramic"=>"clang_glass",
                        "impact_cloth"|"impact_paper"=>"turn_page","impact_wood"=>"floor_creak",_=>"step_gravel"
                    };
                    self.play_event(effect,pan,g*0.46);
                }
            }
            Command::Reverb{rt60,wet}=>{
                self.rt60=rt60.clamp(0.25,6.0);
                self.reverb_wet=wet.clamp(0.1,2.0);
            }
            Command::Event{name,pan,gain}=>self.play_event(name,pan,gain),
            Command::Cue(s)=>{
                let (effect,gain)=match s{
                    Sound::Step=>{
                        let surface=match self.family{0|7|23|39=>1,3..=5|24..=28=>4,6|31|52|60=>8,8|45=>13,11|17..=19=>5,_=>6};
                        self.command(Command::SurfaceStep{surface,run:false});return;
                    }
                    Sound::Tick=>("clock",0.17),Sound::Knock=>("cant_open",0.19),Sound::Handle=>("cant_open",0.65),
                    Sound::Drawer=>("drawer_open",0.7),Sound::Wardrobe=>("door_creak_open",0.88),
                    Sound::Close=>("door_close",0.64),Sound::Cross=>("floor_creak",0.21),
                    Sound::Chime=>("bell",0.15),Sound::Page|Sound::Flap=>("turn_page",0.51),
                    Sound::Seat=>("floor_creak",0.45),Sound::Click=>("switch_on",0.36),
                };
                self.play_event(effect,self.pan*0.38,gain);
            }
        }
    }
    // Play complete stereo recordings in order. World changes never restart a piece.
    fn piano(&mut self)->[f32;2]{
        let Some(track)=self.bank.music.get(self.song) else{return [0.;2];};
        let frames=(track.len()-44)/4;
        let i=self.song_frame as usize;
        if i+1>=frames{
            self.song=(self.song+1)%self.bank.music.len();self.song_frame=if self.song==0{4.0*44100.}else{0.};
            return [0.;2]
        }
        let f=(self.song_frame-i as f64) as f32;
        self.song_frame+=44100./self.rate as f64;
        let x=44+4*i;
        let sample=|j|i16::from_le_bytes([track[j],track[j+1]]) as f32/32768.;
        [x,x+2].map(|k|sample(k)*(1.-f)+sample(k+4)*f)
    }
    pub fn next_frame(&mut self)->[f32;2]{
        self.tick+=1;let dt=self.dt;
        self.master+=(self.target-self.master)*dt*7.;
        self.gate_now+=(self.gate-self.gate_now)*dt*6.;
        self.duck_gain+=(self.duck_target-self.duck_gain)*(dt*self.duck_rate*3.0).min(1.);
        let mut room=0.;
        for j in 0..4{
            self.bed_gain[j]+=(self.environment[j]-self.bed_gain[j])*dt*1.7;
            if let Some(clip)=&self.beds[j]{
                if !clip.is_empty(){room+=clip[self.tick as usize%clip.len()]*self.bed_gain[j];}
            }
        }
        if self.kitchen_active{room=self.kitchen_lpf.process(room)*(1.+self.kitchen_swell*0.04);}
        let speaking=(self.preview.is_some()||(!self.paused&&!self.dialogues.is_empty()))&&self.speech>0.;
        let focus=if speaking{0.41}else if self.paused{1.42}else{1.5};
        self.music_gain+=(focus*self.music-self.music_gain)*dt*if speaking{12.}else{1.35};
        let ambient=room*self.bed*self.duck_gain*(1.+self.gate_now*0.12)*if self.paused{0.42}else{1.};
        let (mut a,mut b)=(ambient,ambient);

        // PCM SFX clips.
        for c in &mut self.clips{
            if !c.active{continue;}
            let idx=c.cursor as usize;
            if idx+1>=c.clip.len(){c.active=false;continue;}
            let frac=(c.cursor-idx as f64) as f32;
            let s=(c.clip[idx]*(1.-frac)+c.clip[idx+1]*frac)*c.gain*self.duck_gain*self.effects;
            c.cursor+=c.step;
            let angle=(c.pan+1.)*0.25*PI;
            a+=s*angle.cos();b+=s*angle.sin();
        }
        self.clips.retain(|c|c.active);

        // Reverb FDN (modulated by Sabine RT60 estimate MX-26).
        let total=self.feedback.iter().sum::<f32>()*0.5;
        let base_decay:f32=if matches!(self.family,8|12|23|37|63){0.814}else{0.58};
        let rt_decay=(0.001_f32).powf(0.09/self.rt60.max(0.25)).clamp(0.35,0.92);
        let decay=base_decay.max(rt_decay);
        for i in 0..4{
            let src=if i%2==0{a}else{b};
            let x=self.echo[i].push(src*0.37+(total-self.feedback[i])*decay);
            self.feedback[i]+=(x-self.feedback[i])*0.77;
        }
        a+=(self.feedback[0]+self.feedback[2])*self.reverb_wet;
        b+=(self.feedback[1]+self.feedback[3])*self.reverb_wet;
        let [left,right]=self.piano();
        a+=left*self.music_gain;b+=right*self.music_gain;
        let mut vo_send=0f32;
        let voices=if let Some(p)=&mut self.preview{std::slice::from_mut(p)}
            else if self.paused{&mut []}else{&mut self.dialogues[..]};
        for d in voices{
            let idx=d.cursor as usize;
            let sample=if idx+1<d.clip.len(){
                let frac=(d.cursor-idx as f64) as f32;
                let s=d.clip[idx]*(1.-frac)+d.clip[idx+1]*frac;
                d.cursor+=d.step;
                s
            }else{
                d.tail_env*=0.9992;
                0.
            };
            let filtered=d.lpf.process(d.hpf.process(sample))*d.gain*self.speech;
            if let Some(pos)=d.spatial{
                let dx=pos[0]-self.listener_pos[0];
                let dy=pos[1]-self.listener_pos[1];
                let dz=pos[2]-self.listener_pos[2];
                let dist=(dx*dx+dy*dy+dz*dz).sqrt().max(0.5);
                let inv=1./dist;
                let dir=[dx*inv,dy*inv,dz*inv];
                let dot_r=(dir[0]*self.listener_right[0]+dir[1]*self.listener_right[1]+dir[2]*self.listener_right[2]).clamp(-1.,1.);
                let atten=1./(1.+0.08*dist);
                // M-85 HRTF-lite: ITD delay + contralateral head-shadow low-pass.
                let itd_samples=((dot_r.abs()*0.00062)*self.rate) as usize;
                let _=d.itd.push(filtered*atten);
                let delayed=d.itd.tap(itd_samples.max(1));
                let shadowed=d.shadow_lpf.process(delayed);
                let near=filtered*atten;
                let (l,r)=if dot_r>=0.{(shadowed*(1.-dot_r*0.35),near)}else{(near,shadowed*(1.+dot_r*0.35))};
                a+=l;b+=r;
                if d.occlusion==2{vo_send+=(l+r)*0.22*d.tail_env;}
            }else{
                // Dry centered inner-monologue / Departure voice + tiny -24 dB plate.
                a+=filtered;b+=filtered;
                vo_send+=filtered*0.063;
            }
        }
        if self.preview.as_ref().is_some_and(|p|p.cursor as usize+1>=p.clip.len()){self.preview=None;}
        self.vo_tail=self.vo_tail*0.97+vo_send*0.02;
        a+=self.vo_tail;b+=self.vo_tail;
        self.dialogues.retain(|d|(d.cursor as usize)+1<d.clip.len()||d.tail_env>0.01);

        let k=if self.under{0.053}else{0.81};
        self.low[0]+=(a-self.low[0])*k;self.low[1]+=(b-self.low[1])*k;
        self.level=(self.level*0.9999).max(a.abs()).max(b.abs());
        // Master bus soft-limiter capped safely below -1 dBFS (0.891) when hot.
        self.low.map(|x|((x*self.master*1.32/(1.+self.level*0.48)).tanh())*0.89)
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    fn synth_wav_pcm16(samples:&[i16],rate:u32)->Vec<u8>{
        let data_bytes=(samples.len()*2) as u32;
        let mut out=Vec::with_capacity(44+data_bytes as usize);
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36+data_bytes).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes()); // PCM
        out.extend_from_slice(&1u16.to_le_bytes()); // mono
        out.extend_from_slice(&rate.to_le_bytes());
        out.extend_from_slice(&(rate*2).to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_bytes.to_le_bytes());
        for &s in samples{out.extend_from_slice(&s.to_le_bytes());}
        out
    }
    #[test]fn bounded_audio(){
        let mut bank=AudioBank::default();bank.prefer_stock=true;
        bank.sfx.insert("step_wood".into(),vec![Arc::new(vec![0.18;2200])]);
        let mut s=Mixer::with_bank(24000,bank);let mut sum=0.;
        for i in 0..200000{if i%5100==0{s.command(Command::Cue(Sound::Step));}
            let [l,r]=s.next_frame();assert!(l.abs()<=0.90&&r.abs()<=0.90);sum+=l.abs()+r.abs();}
        assert!(sum>100.);
    }
    #[test]fn wav_decode_and_resample(){
        let src:Vec<i16>=(0..2400).map(|i|((i as f32*0.1).sin()*16000.) as i16).collect();
        let wav=synth_wav_pcm16(&src,24000);
        let decoded=decode_wav(&wav,48000).unwrap();
        assert_eq!(decoded.len(),4800);
        assert!(decoded.iter().all(|v|v.abs()<=1.));
    }
    #[test]fn biquad_occludes_high_freq(){
        let mut f=Biquad::lowpass(700.,0.707,48000.);
        let mut out_hi=0f32;
        for i in 0..1000{
            let x=(i as f32*TAU*4000./48000.).sin();
            let y=f.process(x);
            if i>400{out_hi=out_hi.max(y.abs());}
        }
        assert!(out_hi<0.1,"Expected strong LPF attenuation at 4kHz, got {out_hi}");
    }
    #[test]fn impact_selection_mx30(){
        assert!(Mixer::impact_event_for_pair(1,8,0.01,5.0).is_none());
        let (ev,g)=Mixer::impact_event_for_pair(4,8,12.0,5.0).unwrap();
        assert_eq!(ev,"impact_metal");
        assert!(g>0.1&&g<=1.0);
    }

    #[test] fn missing_assets_and_missing_voice_are_silent(){
        let mut m=Mixer::with_bank(48000,AudioBank::default());
        m.command(Command::Voice{id:"VL-009",take:0,spatial:None,occlusion:0});
        m.command(Command::Cue(Sound::Wardrobe));
        for _ in 0..48000{assert_eq!(m.next_frame(),[0.;2]);}
    }
    #[test] fn paused_story_is_independent_of_audition(){
        let mut bank=AudioBank::default();
        bank.vo.insert("VL-001".into(),Arc::new(vec![0.25;3000]));
        bank.vo.insert("VL-002".into(),Arc::new(vec![0.22;110]));
        let mut m=Mixer::with_bank(44100,bank);
        m.command(Command::Voice{id:"VL-001",take:0,spatial:None,occlusion:0});
        for _ in 0..32{m.next_frame();}
        let pause=|paused|Command::Mix{master:1.,bed:1.,music:1.,gate:0.,water:false,paused};
        m.command(pause(true));m.command(Command::Preview(Some(("VL-002",0))));
        for _ in 0..300{m.next_frame();}
        assert!(m.preview.is_none());assert_eq!(m.dialogues[0].cursor,32.);
        m.command(pause(false));m.next_frame();assert_eq!(m.dialogues[0].cursor,33.);
    }
    #[test] fn stereo_recordings_rotate_and_retain_position_across_worlds(){
        let bank=AudioBank::load(44100);if bank.music.is_empty(){return}
        assert_eq!(bank.music.len(),2);
        let mut m=Mixer::with_bank(44100,bank);
        for song in 0..2{
            let start=m.song_frame;m.command(Command::World{seed:4,family:1});
            assert_eq!(start,m.song_frame);
            let mut peak=0f32;let mut stereo=0f32;
            for _ in 0..44100*9{
                let [l,r]=m.piano();peak=peak.max(l.abs());stereo=stereo.max((l-r).abs());
            }
            assert!(peak>0.025&&stereo>0.001);
            m.song_frame=((m.bank.music[song].len()-44)/4-1)as f64;m.piano();
            assert_eq!(m.song,(song+1)%2);
        }
    }
}
