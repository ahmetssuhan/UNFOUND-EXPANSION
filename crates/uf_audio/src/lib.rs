#![forbid(unsafe_code)]
use cpal::{traits::{DeviceTrait,HostTrait,StreamTrait},SampleFormat,FromSample,SizedSample};
use crossbeam_channel::{bounded,Receiver,Sender};
use std::f32::consts::TAU;
use uf_core::{Rng,child,Label};
#[derive(Clone,Copy,Debug)]
pub enum Sound{Step,Tick,Knock,Handle,Drawer,Wardrobe,Close,Cross,Chime,Page,Seat,Click,Flap}
#[derive(Clone,Copy,Debug)]
pub enum Command{
    World{seed:u64,family:u8},Mix{master:f32,bed:f32,music:f32,gate:f32,water:bool,paused:bool},
    Cue(Sound),Pan(f32),
}
pub struct Audio{tx:Sender<Command>,_stream:cpal::Stream}
impl Audio{
    pub fn open()->Result<Self,String>{
        let device=cpal::default_host().default_output_device().ok_or("No playback device")?;
        let config=device.default_output_config().map_err(|e|e.to_string())?;
        let (tx,rx)=bounded(256);
        let stream=match config.sample_format(){
            SampleFormat::F32=>build::<f32>(&device,config.into(),rx),
            SampleFormat::I16=>build::<i16>(&device,config.into(),rx),
            SampleFormat::U16=>build::<u16>(&device,config.into(),rx),
            SampleFormat::I32=>build::<i32>(&device,config.into(),rx),
            _=>return Err("Audio format unavailable".into()),
        }?;
        stream.play().map_err(|e|e.to_string())?;Ok(Self{tx,_stream:stream})
    }
    pub fn send(&self,c:Command){let _=self.tx.try_send(c);}
}
fn build<T:SizedSample+FromSample<f32>>(d:&cpal::Device,c:cpal::StreamConfig,rx:Receiver<Command>)->Result<cpal::Stream,String>{
    let channels=c.channels as usize;let mut synth=Mixer::new(c.sample_rate);
    d.build_output_stream(c,move |out:&mut[T],_|{
        for cmd in rx.try_iter(){synth.command(cmd);}
        for frame in out.chunks_mut(channels){
            let [a,b]=synth.next_frame();
            for(i,v)in frame.iter_mut().enumerate(){*v=T::from_sample(if channels==1{(a+b)*0.5}else if i==0{a}else if i==1{b}else{0.});}
        }
    },|e|eprintln!("Audio: {e}"),None).map_err(|e|e.to_string())
}
#[derive(Clone,Copy,Default)]
struct Voice{freq:f32,bend:f32,phase:f32,env:f32,decay:f32,attack:f32,age:f32,noise:f32,pan:f32,delay:f32,music:bool}
struct Delay{data:Vec<f32>,i:usize}
impl Delay{
    fn new(n:usize)->Self{Self{data:vec![0.;n.max(1)],i:0}}
    fn push(&mut self,x:f32)->f32{let d=self.data[self.i];self.data[self.i]=x;self.i=(self.i+1)%self.data.len();d}
}
pub struct Mixer{
    rate:f32,dt:f32,family:u8,master:f32,target:f32,music:f32,bed:f32,gate:f32,gate_now:f32,pan:f32,under:bool,
    rng:Rng,melody:Rng,voices:[Voice;32],voice:usize,tick:u64,next_note:u64,beat:u64,root:f32,noise:[f32;3],
    air:f32,wind:f32,echo:[Delay;4],feedback:[f32;4],low:[f32;2],level:f32,odd:bool,
}
impl Mixer{
    pub fn new(sample_rate:u32)->Self{
        let rate=sample_rate as f32;
        Self{rate,dt:1./rate,family:0,master:0.,target:0.5,music:0.55,bed:0.78,gate:0.,gate_now:0.,pan:0.,under:false,
        rng:Rng::new(161644),melody:Rng::new(41),voices:[Voice::default();32],voice:0,tick:0,next_note:0,beat:0,root:146.83,
        noise:[0.;3],air:0.,wind:0.,echo:[0.0577,0.0747,0.0931,0.1277].map(|s|Delay::new((s*rate)as usize)),feedback:[0.;4],low:[0.;2],level:0.,odd:false}
    }
    fn tone(&mut self,f:f32,bend:f32,amp:f32,length:f32,noise:f32,pan:f32,delay:f32,music:bool){
        self.voices[self.voice]=Voice{freq:f,bend,phase:0.,env:amp,decay:(-5.*self.dt/length).exp(),attack:if music{0.13}else{0.007},age:0.,noise,pan,delay,music};
        self.voice=(self.voice+1)%self.voices.len();
    }
    pub fn command(&mut self,c:Command){
        match c{
            Command::World{seed,family}=>{
                self.family=family;self.melody=Rng::new(child(seed,Label::Music,0));
                self.root=self.melody.pick(&[98.,110.,130.813,146.83,164.814,174.614,196.]);
                self.next_note=self.tick+(self.rate*1.2)as u64;self.beat=0;
                for v in &mut self.voices{if v.music{v.decay=(-self.dt*2.1).exp();}}
            }
            Command::Pan(p)=>self.pan=p.clamp(-1.,1.),
            Command::Mix{master,bed,music,gate,water,paused}=>{
                self.target=if paused{master*0.43}else{master};self.bed=bed;self.music=music;self.gate=gate;self.under=water;
            }
            Command::Cue(s)=>match s{
                Sound::Step=>{
                    self.odd=!self.odd;let pan=if self.odd{0.22}else{-0.22};
                    let freq=match self.family{0|7|23=>131.,3..=6=>88.,8=>39.,_=>62.}*self.rng.range(0.88,1.11);
                    self.tone(freq,-74.,0.24,0.196,0.28,pan,0.,false);
                    self.tone(freq*1.86,-58.,0.093,0.134,0.72,pan,0.057,false);
                }
                Sound::Tick=>self.tone(1688.,-371.,0.049,0.049,0.53,-0.42,0.,false),
                Sound::Knock|Sound::Close=>{
                    self.tone(77.,-63.,0.32,0.71,0.17,-0.21,0.,false);self.tone(156.,-313.,0.27,0.261,0.43,0.14,0.042,false);
                }
                Sound::Drawer|Sound::Seat=>self.tone(129.,-44.,0.17,0.46,0.58,0.15,0.,false),
                Sound::Wardrobe=>{
                    self.tone(173.,247.,0.123,1.48,0.18,-0.56,0.0,false);self.tone(311.,-76.,0.092,1.78,0.1,0.46,0.17,false);
                    self.tone(64.,23.,0.196,1.1,0.24,0.,0.41,false);
                }
                Sound::Handle=>{self.tone(217.,-73.,0.28,0.217,0.29,0.0,0.0,false);self.tone(583.,0.0,0.112,0.102,0.38,0.0,0.17,false);}
                Sound::Chime|Sound::Page|Sound::Click=>{
                    let f=match s{Sound::Click=>467.,Sound::Chime=>721.,_=>324.};
                    self.tone(f,0.,0.096,0.48,0.16,0.2,0.,false);self.tone(f*1.5,0.,0.06,0.63,0.073,-0.25,0.021,false);
                }
                Sound::Cross=>{
                    for(i,h)in[0.5,1.,1.5,2.,3.,4.].into_iter().enumerate(){self.tone(146.83*h,0.66,0.151/h.sqrt(),4.9,0.018,(i as f32-2.)*0.23,i as f32*0.109,false);}
                }
                Sound::Flap=>self.tone(426.,-66.,0.119,0.147,0.67,-0.482,0.,false),
            }
        }
    }
    fn score(&mut self){
        let scale=match self.family{
            0|4|7|23|51=>[0,2,3,7,9,12,15,19],3|6|8|47=>[0,5,7,10,14,17,19,24],_=>[0,2,4,7,9,12,16,19]
        };
        let i=self.beat%8;
        if i==0{
            let f=self.root*self.melody.pick(&[0.5,0.667,0.75,0.5]);
            for k in [1.,1.501,2.003]{
                self.tone(f*k,0.,0.144/k,15.6,0.0,k-1.53,0.0,true);
                let idx=(self.voice+31)%32;self.voices[idx].attack=2.1;
            }
        }
        if self.melody.chance(if self.family==0{0.24}else{0.68}){
            let key=if i==1{scale[3]}else{self.melody.pick(&scale)};
            let hz=self.root*2_f32.powf(key as f32/12.);
            let pan=self.melody.range(-0.56,0.56);
            self.tone(hz,0.,0.174,6.8,0.,pan,0.,true);
            self.tone(hz*2.001,0.0,0.056,2.68,0.0,-pan,0.,true);
            self.tone(hz*3.002,0.0,0.022,1.316,0.0,-pan,0.,true);
        }
        if matches!(self.family,1|2|10|16|50|64)&&self.melody.chance(0.21){
            self.tone(1687.,2166.,0.048,0.26,0.014,0.67,0.53,false);
            self.tone(2164.,-1817.,0.031,0.32,0.017,0.46,0.73,false);
        }
        self.beat+=1;
        self.next_note=self.tick+(self.rate*match self.family{1|9=>0.777,3|5=>1.18,0|8=>2.24,_=>1.62})as u64;
    }
    /// M-84..88. A deterministic stereo instrument, filtered wind, four coupled delay lines.
    pub fn next_frame(&mut self)->[f32;2]{
        if self.tick>=self.next_note{self.score();}
        self.tick+=1;let dt=self.dt;
        self.master+=(self.target-self.master)*dt*7.;self.gate_now+=(self.gate-self.gate_now)*dt*6.;
        self.air=(self.air+dt*TAU*73.416)%TAU;self.wind=(self.wind+dt*0.38)%TAU;
        let white=self.rng.f()*2.-1.;
        self.noise[0]+=(white-self.noise[0])*0.039;
        self.noise[1]+=(white-self.noise[1])*0.004;
        self.noise[2]+=(white-self.noise[2])*0.41;
        let windy=(self.wind.sin()*0.37+0.63)*self.noise[0];
        let nature=match self.family{
            3|50|59=>self.noise[2]*0.101+self.noise[0]*0.243,
            5|6|31=>self.noise[1]*0.49+windy*0.17,
            0|7|23=>self.noise[1]*0.16+self.noise[0]*0.046,
            8=>self.noise[1]*0.17,
            _=>windy*0.236+self.noise[1]*0.166
        };
        let hum=(self.air.sin()*0.091+(self.air*3.+self.wind.sin()).sin()*0.03)*self.gate_now;
        let mut a=(nature+hum*(1.-self.pan*0.6))*self.bed;
        let mut b=(nature+hum*(1.+self.pan*0.6))*self.bed;
        for v in &mut self.voices{
            if v.env<0.00012{continue}if v.delay>0.{v.delay-=dt;continue}
            v.age+=dt;v.freq+=v.bend*dt;v.phase=(v.phase+v.freq*TAU*dt)%TAU;
            let attack=(v.age/v.attack).min(1.);
            let raw=(v.phase.sin()*(1.-v.noise)+self.noise[2]*v.noise)*attack*v.env;
            let s=raw*if v.music{self.music}else{1.};v.env*=v.decay;
            a+=s*(1.-v.pan);b+=s*(1.+v.pan);
        }
        let total=self.feedback.iter().sum::<f32>()*0.5;
        let decay=if matches!(self.family,8|12|23|37|63){0.814}else{0.58};
        for i in 0..4{
            let src=if i%2==0{a}else{b};
            let x=self.echo[i].push(src*0.37+(total-self.feedback[i])*decay);
            self.feedback[i]+=(x-self.feedback[i])*0.77;
        }
        a+=self.feedback[0]+self.feedback[2];b+=self.feedback[1]+self.feedback[3];
        let k=if self.under{0.053}else{0.81};
        self.low[0]+=(a-self.low[0])*k;self.low[1]+=(b-self.low[1])*k;
        self.level=(self.level*0.9999).max(a.abs()).max(b.abs());
        self.low.map(|x|(x*self.master*1.42/(1.+self.level*0.48)).tanh())
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn bounded_audio(){
        let mut s=Mixer::new(24000);let mut sum=0.;
        for i in 0..200000{if i%5100==0{s.command(Command::Cue(Sound::Step));}
            let [l,r]=s.next_frame();assert!(l.abs()<=1.&&r.abs()<=1.);sum+=l.abs()+r.abs();}
        assert!(sum>100.);
    }
}
