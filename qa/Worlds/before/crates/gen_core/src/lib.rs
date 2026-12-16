#![forbid(unsafe_code)]
mod mesh;
mod genome;
pub mod materials;
pub mod kits;
pub mod composer;
pub mod astronomy;
pub use mesh::*;
pub use genome::*;
pub use materials::*;
pub use kits::*;
pub use composer::*;
pub use glam::{vec2,vec3,vec4,Mat4,Vec2,Vec3,Vec4,Quat,Vec3Swizzles};
pub use uf_core::{self,Coord,ORIGIN,Label,Rng,WorldKey,WorldPos,child,hash2,hash3,mix,offset,rand_at,signed,u01,vary};
pub use std::f32::consts::{TAU,PI,FRAC_PI_2 as HALF_PI};
pub const GEN_VERSION:u32=1;

pub fn ease(v:f32)->f32{let t=v.clamp(0.,1.);t*t*(3.-2.*t)}
pub fn smooth(a:f32,b:f32,x:f32)->f32{ease((x-a)/(b-a))}
pub fn dir(yaw:f32,pitch:f32)->Vec3{
    let (sy,cy)=yaw.sin_cos();let (sp,cp)=pitch.sin_cos();vec3(sy*cp,sp,-cy*cp)
}
pub fn polar(a:f32,r:f32)->Vec3{vec3(a.cos()*r,0.,a.sin()*r)}
pub fn rot(a:f32)->Quat{Quat::from_rotation_y(a)}
pub fn vx(v:f32)->Vec3{Vec3::X*v}
pub fn vy(v:f32)->Vec3{Vec3::Y*v}
pub fn vz(v:f32)->Vec3{Vec3::Z*v}

#[derive(Clone,Copy,Debug)]
pub struct Aabb{pub lo:Vec3,pub hi:Vec3}
impl Aabb{
    pub fn new(p:Vec3,size:Vec3)->Self{Self{lo:p-size*0.5,hi:p+size*0.5}}
    pub fn at(self,d:Vec3)->Self{Self{lo:self.lo+d,hi:self.hi+d}}
    pub fn contains(self,p:Vec3)->bool{self.lo.cmple(p).all()&&self.hi.cmpge(p).all()}
    pub fn ray(&self,p:Vec3,d:Vec3)->Option<f32>{
        let dir=Vec3::select(d.abs().cmplt(Vec3::splat(1e-8)),Vec3::splat(1e-8),d);
        let a=(self.lo-p)/dir;let b=(self.hi-p)/dir;
        let near=a.min(b).max_element().max(0.);let far=a.max(b).min_element();
        (near<=far).then_some(near)
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Action{Wardrobe,Hall,Exit,Sit,Pick,Drawer,Window,Clock,Paper,Stars,Portal,Elevator,Listen}
#[derive(Clone,Copy,Debug)]
pub struct Object{pub area:Aabb,pub action:Action,pub id:u64}
#[derive(Clone,Copy,Debug)]
pub struct Light{pub pos:Vec3,pub color:u32,pub power:f32,pub radius:f32}
/// A room or a group of small objects. Its collision stays active while the
/// contents are outside the camera's useful radius.
#[derive(Debug)]
pub struct Detail{pub at:Vec3,pub range:f32,pub mesh:Mesh}
#[derive(Default,Debug)]
pub struct Chunk{
    pub mesh:Mesh,pub details:Vec<Detail>,pub solids:Vec<Aabb>,pub objects:Vec<Object>,pub lights:Vec<Light>,
}
impl Chunk{
    pub fn detail(&mut self,at:Vec3,range:f32,start:u32){
        if start>=self.mesh.index(){return}
        debug_assert!(self.details.len()<61);
        let begin=self.mesh.i.iter().rposition(|&v|v<start).map_or(0,|i|i+1);
        let mut i=self.mesh.i.split_off(begin);
        for v in &mut i{*v-=start;}
        let v=self.mesh.v.split_off(start as usize);
        self.details.push(Detail{at,range,mesh:Mesh{v,i}});
    }
    pub fn meshes(&self)->impl Iterator<Item=&Mesh>{std::iter::once(&self.mesh).chain(self.details.iter().map(|d|&d.mesh))}
    pub fn bytes(&self)->usize{self.meshes().map(Mesh::bytes).sum()}
    pub fn object(&mut self,p:Vec3,size:Vec3,action:Action,id:u64){self.objects.push(Object{action,id,area:Aabb::new(p,size)})}
    pub fn wall(&mut self,p:Vec3,size:Vec3){self.solids.push(Aabb::new(p,size))}
    pub fn solid(&mut self,p:Vec3,size:Vec3,c:u32,m:u8){self.mesh.block(p,size,c,m);self.wall(p,size)}
    pub fn light(&mut self,p:Vec3,c:u32,power:f32,radius:f32){self.lights.push(Light{pos:p,color:c,power,radius})}
}

#[derive(Clone,Copy,Debug)]
pub struct Context<'a>{pub g:&'a Genome,pub c:Coord,pub seed:u64,pub lod:u8}
impl<'a> Context<'a>{
    pub fn new(g:&'a Genome,c:Coord,lod:u8)->Self{
        Self{g,c,lod,seed:hash3(g.id^GEN_VERSION as u64,c[0],c[1],c[2])}
    }
    pub fn rng(&self,l:Label)->Rng{Rng::new(child(self.seed,l,0))}
    pub fn has_portal(&self)->bool{self.c[0].rem_euclid(4)==0&&self.c[2].rem_euclid(4)==0&&self.c[1].rem_euclid(4)==0}
    pub fn clear(&self,p:Vec3,r:f32)->bool{
        !(self.has_portal()&&self.g.trail_distance(p.x,p.z)<2.4+r)
    }
}

/// A snapshot passed to the renderer. All positions are relative to the camera chunk.
#[derive(Clone,Copy)]
pub struct View{
    pub origin:Coord,pub eye:Vec3,pub forward:Vec3,pub up:Vec3,pub fov:f32,
    pub ortho:f32,pub time:f32,pub focus:f32,pub aperture:f32,pub exposure:f32,
    pub passage:f32,pub gate:Vec3,pub gate_on:f32,pub grain:f32,pub calm:bool,pub vision:u8,
    pub style_debug:bool,pub recipe_override:Option<u8>,pub sun_elev_override:Option<f32>,
    pub portal_transition:u8,pub anomaly_fx:u32,pub style_bubble:[f32;4],
}
impl Default for View{
    fn default()->Self{Self{
        origin:ORIGIN,eye:Vec3::ZERO,forward:Vec3::NEG_Z,up:Vec3::Y,fov:80.,ortho:0.,time:0.,focus:4.,aperture:1.,exposure:1.,
        passage:0.,gate:Vec3::ZERO,gate_on:0.,grain:1.,calm:false,vision:0,
        style_debug:false,recipe_override:None,sun_elev_override:None,portal_transition:0,anomaly_fx:0,style_bubble:[0.;4],
    }}
}
impl View{
    pub fn projection(&self,aspect:f32)->Mat4{
        if self.ortho>0.{let h=self.ortho;Mat4::orthographic_rh(-h*aspect,h*aspect,-h,h,0.025,2000.)}
        else{Mat4::perspective_rh(2.*((self.fov.to_radians()*0.5).tan()/(16./9.)).atan(),aspect,0.024,3000.)}
    }
    pub fn matrix(&self,aspect:f32)->Mat4{self.projection(aspect)*Mat4::look_to_rh(self.eye,self.forward,self.up)}
}
#[derive(Clone,Copy,bytemuck::Pod,bytemuck::Zeroable)]
#[repr(C)]
pub struct UiVertex{pub xy:[f32;2],pub uv:[f32;2],pub rgba:[u8;4]}

#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct Key(pub u64,pub Coord,pub u8);
pub struct Draw<'a>{pub key:Key,pub delta:Vec3,pub mesh:&'a Mesh}
pub struct Scene<'a>{pub g:&'a Genome,pub view:View,pub draws:Vec<Draw<'a>>,pub live:&'a Mesh,pub lights:Vec<Light>}
