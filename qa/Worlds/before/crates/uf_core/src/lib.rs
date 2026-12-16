#![forbid(unsafe_code)]
use glam::{DVec3,Vec3,Vec2,Quat};
use std::f32::consts::TAU;
pub mod blake3;
pub use blake3::{WorldKey,hash as blake3_hash,hash_xof_64 as blake3_xof_64,keyed_hash_64 as blake3_keyed_64,xof_stream as blake3_xof_stream};

pub const EDGE:f32=32.;
pub const VERSION:u32=1;
pub type Coord=[i64;3];
pub const ORIGIN:Coord=[0;3];
pub fn offset(from:Coord,to:Coord)->Vec3{
    Vec3::from_array(std::array::from_fn(|i|(to[i] as i128-from[i] as i128) as f32*EDGE))
}
pub fn relative(from:Coord,to:Vec3)->WorldPos{WorldPos::new(from,to)}

/// M-10. A canonical position remains precise even where f64 loses the fractional part.
#[derive(Clone,Copy,Default,Debug,PartialEq)]
pub struct WorldPos{pub chunk:Coord,pub local:Vec3}
impl WorldPos {
    pub fn new(chunk:Coord,local:Vec3)->Self{
        let mut s=Self{chunk,local};s.normalise();s
    }
    pub fn normalise(&mut self){
        for i in 0..3{
            // A negative subnormal divided by EDGE underflows to negative zero.
            if self.local[i]<0. && self.local[i]>-f32::MIN_POSITIVE*EDGE{self.local[i]=0.;}
            let c=(self.local[i]/EDGE).floor();
            self.chunk[i]=self.chunk[i].saturating_add(c as i64);
            self.local[i]-=c*EDGE;
            if self.local[i]>=EDGE{self.local[i]=0.;self.chunk[i]=self.chunk[i].saturating_add(1);}
        }
    }
    pub fn moved(self,d:DVec3)->Self{
        let whole=(d/EDGE as f64).floor();
        let delta=d-whole*EDGE as f64;
        let chunks=std::array::from_fn(|i|self.chunk[i].saturating_add(whole[i] as i64));
        Self::new(chunks,self.local+delta.as_vec3())
    }
    pub fn delta(self,b:Self)->DVec3{
        DVec3::from_array(std::array::from_fn(|i|(self.chunk[i] as i128-b.chunk[i] as i128) as f64*EDGE as f64))+self.local.as_dvec3()-b.local.as_dvec3()
    }
    pub fn render(self,origin:Coord)->Vec3{offset(origin,self.chunk)+self.local}
}
/// M-01. SplitMix64 finalizer, Steele, Lea and Flood.
pub const fn mix(mut x:u64)->u64{
    x=(x^(x>>30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x=(x^(x>>27)).wrapping_mul(0x94d049bb133111eb); x^(x>>31)
}
const GOLD:u64=0x9e3779b97f4a7c15;
pub fn splitmix(x:&mut u64)->u64{*x=x.wrapping_add(GOLD);mix(*x)}
/// M-02. Coordinates use two's complement. Arithmetic is deliberately wrapping.
pub fn hash2(s:u64,x:i64,y:i64)->u64{
    mix(s^mix(x as u64^mix((y as u64).wrapping_add(0x632be59bd9b4e019))))
}
pub fn hash3(s:u64,x:i64,y:i64,z:i64)->u64{
    mix(s^mix(x as u64^mix(y as u64^mix((z as u64).wrapping_add(0x8cb92ba72f3d8dd7)))))
}
pub fn hash4(s:u64,x:i64,y:i64,z:i64,w:i64)->u64{hash3(s^mix(w as u64),x,y,z)}
pub const fn fnv(data:&[u8])->u64{
    let mut h=0xcbf29ce484222325_u64;let mut i=0;
    while i<data.len(){h=(h^data[i] as u64).wrapping_mul(0x100000001b3);i+=1;}h
}
/// M-03. Exact 24-bit fixed point mapped into [0, 1).
pub fn u01(h:u64)->f32{(h>>40) as f32*(1./16777216.)}
pub fn rand_at(h:u64,i:u64)->f32{u01(mix(h^i.wrapping_mul(GOLD)))}
pub fn signed(h:u64)->f32{u01(h)*2.-1.}
pub fn vary(h:u64,i:u64,a:f32,b:f32)->f32{a+(b-a)*rand_at(h,i)}
/// M-04. Labels belong to the save format.
#[derive(Clone,Copy,Debug)]
#[repr(u64)]
pub enum Label{
    World=fnv(b"world"),Home=fnv(b"room_zero"),Threshold=fnv(b"threshold"),Genome=fnv(b"genome"),
    Layout=fnv(b"layout"),Flora=fnv(b"flora"),Life=fnv(b"life"),Sky=fnv(b"sky"),
    Palette=fnv(b"palette"),Music=fnv(b"music"),Props=fnv(b"props"),Names=fnv(b"names"),
    Anomaly=fnv(b"anomaly"),Landmark=fnv(b"landmarks"),Terrain=fnv(b"terrain"),
}
pub fn child(s:u64,label:Label,index:u64)->u64{mix(s^label as u64^mix(index.wrapping_mul(GOLD)))}
pub fn sub_seed(s:u64,label:Label,ints:&[i64])->u64{
    let mut h=child(s,label,ints.first().copied().unwrap_or_default() as u64);
    for i in ints.iter().skip(1){h=mix(h^mix((*i as u64).wrapping_mul(GOLD)));} h
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct UniverseSeed(pub u64);
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct WorldId(pub u64);
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct ChunkSeed(pub u64);
pub fn world_id_for_threshold(parent:WorldId,index:u64)->WorldId{
    WorldId(mix(parent.0^mix(index.wrapping_add(1))).max(1))
}
pub fn chunk_seed(world:WorldId,c:Coord)->ChunkSeed{ChunkSeed(hash3(world.0,c[0],c[1],c[2]))}
/// M-01. O'Neill 2014 PCG-XSH-RR (S-14).
#[derive(Clone,Debug)]
pub struct Rng{state:u64,inc:u64,spare:Option<f32>}
impl Rng{
    pub fn new(s:u64)->Self{Self::seed(mix(s),mix(s^0xda3e39cb94b95bdb))}
    pub fn seed(s:u64,q:u64)->Self{
        let mut r=Self{state:0,inc:(q<<1)|1,spare:None};r.u32();r.state=r.state.wrapping_add(s);r.u32();r
    }
    pub fn u32(&mut self)->u32{
        let old=self.state;self.state=old.wrapping_mul(6364136223846793005).wrapping_add(self.inc);
        ((((old>>18)^old)>>27) as u32).rotate_right((old>>59) as u32)
    }
    pub fn u64(&mut self)->u64{(self.u32() as u64)<<32|self.u32() as u64}
    pub fn f(&mut self)->f32{(self.u32()>>8) as f32*(1./16777216.)}
    pub fn range(&mut self,a:f32,b:f32)->f32{a+(b-a)*self.f()}
    pub fn chance(&mut self,p:f32)->bool{self.f()<p}
    pub fn index(&mut self,n:u32)->u32{
        assert!(n>0);
        loop{let m=self.u32() as u64*n as u64;
            if (m as u32)>=n.wrapping_neg()%n{return (m>>32) as u32;}
        }
    }
    pub fn pick<T:Copy>(&mut self,x:&[T])->T{x[self.index(x.len() as u32) as usize]}
    pub fn shuffle<T>(&mut self,x:&mut[T]){for i in (1..x.len()).rev(){x.swap(i,self.index(i as u32+1) as usize)}}
    /// M-07. Box-Muller polar pair.
    pub fn gaussian(&mut self)->f32{
        if let Some(x)=self.spare.take(){return x;}
        let a=(-2.*self.f().max(1e-7).ln()).sqrt();let (s,c)=(TAU*self.f()).sin_cos();
        self.spare=Some(s*a);c*a
    }
    /// M-06. Knuth's Poisson process and normal approximation for large counts.
    pub fn poisson(&mut self,lambda:f32)->u32{
        if lambda>=30.{return (lambda+lambda.sqrt()*self.gaussian()).max(0.).round() as u32}
        let mut v=1.;let stop=(-lambda).exp();let mut count=0;
        loop{v*=self.f();if v<=stop{return count}count+=1;}
    }
    /// M-08. Area and solid-angle uniform samples.
    pub fn disc(&mut self)->Vec2{Vec2::from_angle(TAU*self.f())*self.f().sqrt()}
    pub fn sphere(&mut self)->Vec3{
        let y=self.range(-1.,1.);let xz=Vec2::from_angle(TAU*self.f())*(1.-y*y).sqrt();Vec3::new(xz.x,y,xz.y)
    }
    /// M-09. Shoemake rotation.
    pub fn rotation(&mut self)->Quat{
        let u=self.f();let (a,b)=(TAU*self.f()).sin_cos();let (c,d)=(TAU*self.f()).sin_cos();
        let l=(1.-u).sqrt();let h=u.sqrt();Quat::from_xyzw(a*l,b*l,c*h,d*h)
    }
}
/// M-05. Vose's alias table (S-15).
pub struct Choice{prob:Vec<f64>,alias:Vec<usize>}
impl Choice{
    pub fn new(w:&[f64])->Self{
        let n=w.len();let sum:f64=w.iter().sum();assert!(sum>0.&&w.iter().all(|v|v.is_finite()&&*v>=0.));
        let mut prob:Vec<_>=w.iter().map(|&v|v*n as f64/sum).collect();
        let mut alias:Vec<_>=(0..n).collect();let (mut small,mut big):(Vec<_>,Vec<_>)=(0..n).partition(|&i|prob[i]<1.);
        while !small.is_empty()&&!big.is_empty(){
            let a=small.pop().unwrap();let b=big.pop().unwrap();alias[a]=b;prob[b]+=prob[a]-1.;
            if prob[b]<1.{small.push(b)}else{big.push(b)}
        }for i in big.into_iter().chain(small){prob[i]=1.;}
        Self{prob,alias}
    }
    pub fn draw(&self,r:&mut Rng)->usize{let i=r.index(self.prob.len() as u32) as usize;if (r.f() as f64)<self.prob[i]{i}else{self.alias[i]}}
}
/// M-02. Jarzynski & Olano 2020, S-13. Kept in lockstep with shaders/hash.wgsl.
pub mod gpu_hash{
    use std::num::Wrapping as W;
    pub fn pcg(v:u32)->u32{
        let s=v.wrapping_mul(747796405).wrapping_add(2891336453);
        let w=((s>>((s>>28)+4))^s).wrapping_mul(277803737);(w>>22)^w
    }
    pub fn pcg3(v:[u32;3])->[u32;3]{
        let [mut a,mut b,mut c]=v.map(|x|W(x)*W(1664525)+W(1013904223));
        a+=b*c;b+=c*a;c+=a*b;a^=a>>16;b^=b>>16;c^=c>>16;
        a+=b*c;b+=c*a;c+=a*b;[a.0,b.0,c.0]
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn pcg_reference(){let mut r=Rng::seed(42,54);assert_eq!(std::array::from_fn::<_,6,_>(|_|r.u32()),[0xa15c02b7,0x7b47f409,0xba1d3330,0x83d2f293,0xbfa4784b,0xcbed606e]);}
    #[test]fn distances(){
        let a=WorldPos::new([15000000000000000,0,-1],Vec3::new(-0.1,-32.,33.));
        assert_eq!(a.chunk,[14999999999999999,-1,0]);
        for i in 0..50000{let d=DVec3::new(i as f64*1000.,0.00003,-13.33);
            let b=a.moved(d);assert!((b.delta(a)-d).length()<1e-5);
            assert!((b.render(b.chunk)-b.local).length()<1e-5);}
    }
    #[test]fn distribution(){
        let mut r=Rng::new(321);let mut hist=[0;10];let mut sum=0.;
        for _ in 0..1_000_000{hist[r.index(10) as usize]+=1;let u=u01(r.u64());assert!((0.0..1.).contains(&u));sum+=u as f64;}
        assert!((sum/1e6-0.5).abs()<0.001);
        assert!(hist.iter().map(|n|(*n as f64-1e5).powi(2)/1e5).sum::<f64>()<27.877);
        let table=Choice::new(&[2.,4.,1.,3.,5.,6.,7.,8.,9.,10.]);let mut hist=[0;10];
        for _ in 0..1_000_000{hist[table.draw(&mut r)]+=1;}
        for (n,w) in hist.into_iter().zip([2.,4.,1.,3.,5.,6.,7.,8.,9.,10.]){assert!((n as f64/1e6-w/55.).abs()<0.001);}
        for l in [0.5,4.,50.]{let mut s=0.;let mut sq=0.;for _ in 0..200000{let x=r.poisson(l) as f64;s+=x;sq+=x*x;}
            let avg=s/2e5;let var=sq/2e5-avg*avg;assert!((avg/l as f64-1.).abs()<0.02&&(var/l as f64-1.).abs()<0.02);}
    }
    #[test]fn labels(){
        let mut ids:Vec<_>=(0..1_000_000).map(|i|child(42,Label::Threshold,i)).collect();
        ids.sort_unstable();ids.dedup();assert_eq!(ids.len(),1_000_000);assert_ne!(child(0,Label::Flora,0),child(0,Label::Props,0));
    }
}
