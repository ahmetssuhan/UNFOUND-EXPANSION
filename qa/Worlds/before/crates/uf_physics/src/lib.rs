#![forbid(unsafe_code)]
use gen_core::*;
use glam::DVec3;
pub mod bodies;
pub mod water_sim;
pub mod deformation;
pub mod traversal;
pub use bodies::{BodyWorld,DynamicBody,ImpactEvent};
pub const DT:f32=1./60.;
pub const RADIUS:f32=0.295;
const SKIN:f32=0.006;
#[derive(Clone,Copy,Debug)]
pub struct EnvModifiers{
    pub gravity_scale:f32,
    pub friction_scale:f32,
    pub bounce:f32,
    pub umbrella_glide:bool,
}
impl Default for EnvModifiers{
    fn default()->Self{
        Self{gravity_scale:1.0,friction_scale:1.0,bounce:0.0,umbrella_glide:false}
    }
}
#[derive(Clone,Copy,Debug,Default)]
pub struct Input{
    pub axes:Vec2,pub jump:bool,pub run:bool,pub crouch:bool,pub up:bool,pub descend:bool,
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub enum Mode{#[default]Ground,Air,Swim,Float,Flat,Sit}
#[derive(Clone,Debug)]
pub struct Walker{
    pub pos:WorldPos,pub old:WorldPos,pub velocity:Vec3,pub yaw:f32,pub pitch:f32,pub eye:f32,pub stride:f32,pub dip:f32,pub step:f32,
    pub mode:Mode,pub grounded:bool,pub floor_normal:Vec3,pub safe:WorldPos,pub crouched:bool,pub sprint:f32,
    coyote:f32,jump:f32,dip_vel:f32,step_timer:f32,
}
impl Walker{
    pub fn new(p:WorldPos,yaw:f32)->Self{
        Self{pos:p,old:p,velocity:Vec3::ZERO,yaw,pitch:-0.061,eye:1.45,stride:0.,dip:0.,step:0.,mode:Mode::Ground,
            grounded:false,floor_normal:Vec3::Y,safe:p,crouched:false,sprint:0.,coyote:0.,jump:0.,dip_vel:0.,step_timer:0.}
    }
    pub fn place(&mut self,p:WorldPos){self.pos=p;self.old=p;self.safe=p;self.velocity=Vec3::ZERO;self.grounded=false;self.step=0.;self.coyote=0.;self.jump=0.;self.mode=Mode::Air;}
    pub fn camera(&self,alpha:f32,bob:f32)->WorldPos{
        let sway=if self.grounded{(self.stride*2.).sin()*0.014*(self.velocity.xz().length()*0.31).min(1.)*bob}else{0.};
        let delta=self.old.delta(self.pos)*(1.-alpha.clamp(0.,1.)) as f64;
        self.pos.moved(delta+DVec3::Y*(self.eye+self.dip*bob+sway+self.step)as f64)
    }
    pub fn forward(&self)->Vec3{dir(self.yaw,self.pitch)}
    pub fn look(&mut self,delta:Vec2){self.yaw=(self.yaw+delta.x).rem_euclid(TAU);self.pitch=(self.pitch+delta.y).clamp(-1.553,1.553);}
    /// M-60..64. Acceleration is time based. The horizontal capsule footprint slides along edges.
    /// Collision data and the floor function use the same small frame as the caller.
    pub fn tick(&mut self,input:Input,g:&Genome,origin:Coord,obstacles:&[Aabb],floor:impl Fn(f32,f32)->f32)->bool{
        self.tick_with_env(input,g,origin,obstacles,EnvModifiers::default(),floor)
    }
    pub fn tick_with_env(&mut self,input:Input,g:&Genome,origin:Coord,obstacles:&[Aabb],env:EnvModifiers,floor:impl Fn(f32,f32)->f32)->bool{
        self.old=self.pos;let mut p=self.pos.render(origin);
        let was_grounded=self.grounded;
        let swimming=g.water().is_some_and(|w|p.y+0.87<w);
        let floating=g.space();let flat=g.flat();
        let fast=input.run&&input.axes.length_squared()>0.01;
        let wants_crouch=input.crouch&&!swimming&&!floating;
        let blocked_above=obstacles.iter().any(|b|b.lo.y>p.y+0.9&&b.lo.y<p.y+1.604&&overlap(p,b));
        self.crouched=wants_crouch||blocked_above;
        let height=if self.crouched{1.}else{1.6};
        let sitting=self.mode==Mode::Sit;
        self.eye+=((if sitting{1.045}else{height-0.15})-self.eye)*0.186;
        self.sprint+=((if fast&&!self.crouched{1.}else{0.})-self.sprint)*0.126;
        if sitting{self.velocity=Vec3::ZERO;return false;}
        if input.jump{self.jump=0.12;}else{self.jump=(self.jump-DT).max(0.);}
        if self.grounded{self.coyote=0.12;}else{self.coyote=(self.coyote-DT).max(0.);}
        let right=vec3(self.yaw.cos(),0.,self.yaw.sin());
        // A small level band permits looking slightly above the horizon without drifting off the route.
        let pitch=if floating||swimming{self.pitch*smooth(0.12,0.26,self.pitch.abs())}else{0.};
        let forward=dir(self.yaw,pitch);
        let mut target=if flat{vx((input.axes.x+input.axes.y).clamp(-1.,1.))}else{input.axes.y*forward+input.axes.x*right};
        if floating||swimming{target.y+=input.up as u8 as f32-input.descend as u8 as f32;}
        let speed=if floating{if fast{16.}else{6.2}}else if swimming{if fast{5.4}else{3.2}}else if self.crouched{1.6}else if fast{5.5}else{3.2};
        let target=target.clamp_length_max(1.)*speed;
        let base_accel=if floating{0.067}else if swimming{0.11}else if self.grounded{0.29*env.friction_scale.clamp(0.15,1.5)}else{0.086};
        self.velocity.x+=(target.x-self.velocity.x)*base_accel;self.velocity.z+=(target.z-self.velocity.z)*base_accel;
        if floating||swimming{
            self.velocity.y+=(target.y-self.velocity.y)*base_accel;
            self.mode=if floating{Mode::Float}else{Mode::Swim};
            if swimming&&input.up{self.velocity.y=self.velocity.y.max(3.35);}
        }else{
            let gravity=9.81*g.gravity*env.gravity_scale.clamp(0.2,2.5);
            if self.jump>0.&&self.coyote>0.&&!self.crouched{
                self.velocity.y=(2.*gravity*0.9).sqrt()+gravity*DT*0.5;self.jump=0.;self.coyote=0.;self.grounded=false;
            }
            self.velocity.y=(self.velocity.y-gravity*DT).max(-48.);
            if env.umbrella_glide&&!self.grounded&&self.velocity.y< -2.2{self.velocity.y=-2.2;}
            self.mode=if flat{Mode::Flat}else if self.grounded{Mode::Ground}else{Mode::Air};
        }
        // Use short sweeps for high velocity and for thin fixtures.
        let count=((self.velocity.length()*DT/0.098).ceil() as usize).clamp(1,16);
        let dt=DT/count as f32;
        let mut landing=0.;
        for _ in 0..count{
            let start=p;
            let shift=vec3(self.velocity.x,0.,self.velocity.z)*dt;
            p+=shift;
            let mut ground=floor(p.x,p.z);
            if ground>start.y+0.355&&self.grounded{
                let a=floor(start.x,p.z);let b=floor(p.x,start.z);
                if a>start.y+0.355{p.z=start.z;self.velocity.z=0.;}
                if b>start.y+0.355{p.x=start.x;self.velocity.x=0.;}
                ground=floor(p.x,p.z);
                if ground>start.y+0.355{p=start;ground=floor(p.x,p.z);}
            }
            for _ in 0..4{
                let mut moved=false;
                for b in obstacles{
                    if b.hi.y<=p.y+0.001||b.lo.y>=p.y+height||!overlap(p,b){continue}
                    if b.hi.y<=p.y+0.351&&self.grounded&&self.velocity.y<=0.&&
                        !obstacles.iter().any(|other|other.lo.y>=p.y+height&&other.lo.y<b.hi.y+height&&overlap(p,other)){
                        ground=ground.max(b.hi.y);continue;
                    }
                    // Ledge mantling (0.36m .. 1.35m) when jumping/moving cleanly onto a clear ledge
                    if (input.jump||!was_grounded)&&self.velocity.y>= -2.5&&input.axes.length_squared()>0.1&&b.hi.y>p.y+0.355&&b.hi.y<=p.y+1.35{
                        let headroom_clear=!obstacles.iter().any(|other|other.lo.y>=b.hi.y&&other.lo.y<b.hi.y+height&&overlap(p,other));
                        if headroom_clear{
                            ground=ground.max(b.hi.y);p.y=b.hi.y;self.velocity.y=self.velocity.y.max(0.);continue;
                        }
                    }
                    let nearest=p.xz().clamp(b.lo.xz(),b.hi.xz());let diff=p.xz()-nearest;
                    let len=diff.length();
                    let axis=if len>0.000001{diff/len}else{(start.xz()-(b.lo.xz()+b.hi.xz())*0.5).try_normalize().unwrap_or(Vec2::X)};
                    let normal=vec3(axis.x,0.,axis.y);
                    p+=normal*(RADIUS+SKIN-len);
                    self.velocity-=normal*self.velocity.dot(normal).min(0.);moved=true;
                }
                if !moved{break}
            }
            let mut ceiling=f32::INFINITY;
            for b in obstacles{
                if !overlap(p,b){continue;}
                if b.hi.y<=start.y+0.001{ground=ground.max(b.hi.y);}
                if b.lo.y>=start.y+height-0.001{ceiling=ceiling.min(b.lo.y-height);}
            }
            p.y+=self.velocity.y*dt;
            if p.y>ceiling{p.y=ceiling;self.velocity.y=self.velocity.y.min(0.);}
            if p.y<=ground+0.0001||(self.grounded&&!floating&&!swimming&&self.velocity.y<=0.&&p.y-ground<=0.30){
                if !self.grounded&&self.velocity.y< -2.{landing=self.velocity.y;}
                if self.grounded&&(ground-start.y).abs()>0.037{self.step=(self.step+start.y-ground).clamp(-0.34,0.34);}
                p.y=ground;
                if env.bounce>0.05&&landing< -2.0{
                    self.velocity.y=(-landing*env.bounce).clamp(3.8,14.0);
                    self.grounded=false;
                }else{
                    self.velocity.y=self.velocity.y.max(0.);self.grounded=true;
                    self.safe=WorldPos::new(origin,p);
                }
            }else{self.grounded=false;}
        }
        if flat{p.z=16.;self.velocity.z=0.;}
        self.pos=WorldPos::new(origin,p);
        if !floating&&self.pos.delta(self.safe).y< -200.{self.place(self.safe);}
        if self.grounded{
            let h1=floor(p.x-0.12,p.z)-floor(p.x+0.12,p.z);
            let h2=floor(p.x,p.z-0.12)-floor(p.x,p.z+0.12);self.floor_normal=vec3(h1,0.24,h2).normalize();
        }
        self.dip_vel+=landing.max(-12.)*0.114;
        self.dip_vel-=self.dip*117.*DT;self.dip_vel*=0.81;self.dip+=self.dip_vel*DT;
        self.step*=0.78;
        let ds=self.velocity.xz().length()*DT;
        self.stride+=ds*3.6;
        let mut sound=false;
        if self.grounded&&!floating{self.step_timer+=ds;if self.step_timer>if fast{1.81}else{1.39}{self.step_timer=0.;sound=true;}}
        sound||(!was_grounded&&landing< -2.5)
    }
}
fn overlap(p:Vec3,b:&Aabb)->bool{
    let q=p.xz();q.distance_squared(q.clamp(b.lo.xz(),b.hi.xz()))<(RADIUS+SKIN).powi(2)-1e-7
}
#[cfg(test)]mod tests{
    use super::*;
    fn prepare()->Walker{Walker::new(WorldPos::default(),0.)}
    #[test]fn wall_slide(){
        let mut a=prepare();let wall=Aabb::new(vz(-1.),vec3(88.,4.,0.05));
        for _ in 0..120{a.tick(Input{axes:Vec2::ONE,..Default::default()},&Genome::home(),ORIGIN,&[wall],|_,_|0.);}
        let p=a.pos.render(ORIGIN);assert!(p.x>3.&&p.z>-0.68&&p.z< -0.5);
    }
    #[test]fn quick_thin(){
        let mut a=prepare();let wall=Aabb::new(vz(-0.54),vec3(88.,4.,0.05));
        a.velocity.z=-20.;a.tick(Input::default(),&Genome::home(),ORIGIN,&[wall],|_,_|0.);
        assert!(a.pos.render(ORIGIN).z>-0.23);
    }
    #[test]fn stairs(){
        let mut a=prepare();let walls:Vec<_>=(0..5).map(|i|Aabb::new(vec3(0.,0.15+0.3*i as f32,-1.-i as f32),vec3(2.,0.30,1.))).collect();
        for _ in 0..86{a.tick(Input{axes:Vec2::Y,..Default::default()},&Genome::home(),ORIGIN,&walls,|_,_|0.);}
        assert!((a.pos.render(ORIGIN).y-1.5).abs()<0.01);
    }
    #[test]fn land(){
        let mut a=prepare();let mut max=0_f32;
        for i in 0..180{a.tick(Input{jump:i==1,..Default::default()},&Genome::home(),ORIGIN,&[],|x,_|x*0.12);
            max=max.max(a.pos.local.y);if i>72{assert!(a.grounded);assert_eq!(a.velocity.y,0.)}}
        assert!((max-0.9).abs()<0.02);
    }
    #[test]fn ledge_mantle(){
        let mut a=prepare();let ledge=Aabb::new(vec3(0.,0.45,-2.6),vec3(2.,0.9,4.0));
        for i in 0..90{a.tick(Input{axes:Vec2::Y,jump:i<8,..Default::default()},&Genome::home(),ORIGIN,&[ledge],|_,_|0.);}
        assert!(a.pos.render(ORIGIN).y>=0.88,"mantle failed: {:?}",a.pos.render(ORIGIN));
    }
    #[test]fn umbrella_glide_and_bounce(){
        let mut a=Walker::new(WorldPos::new(ORIGIN,vy(12.)),0.);
        let env=EnvModifiers{umbrella_glide:true,..Default::default()};
        for _ in 0..60{a.tick_with_env(Input::default(),&Genome::home(),ORIGIN,&[],env,|_,_|0.);}
        assert!(a.velocity.y>= -2.21,"umbrella cap exceeded: {}",a.velocity.y);
        let mut b=Walker::new(WorldPos::new(ORIGIN,vy(4.)),0.);
        let bounce=EnvModifiers{bounce:0.85,..Default::default()};
        let mut bounced=false;
        for _ in 0..90{
            b.tick_with_env(Input::default(),&Genome::home(),ORIGIN,&[],bounce,|_,_|0.);
            if b.velocity.y>3.0{bounced=true;break;}
        }
        assert!(bounced);
    }
}
