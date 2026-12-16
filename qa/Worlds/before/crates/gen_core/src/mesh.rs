use crate::*;
use bytemuck::{Pod,Zeroable};

pub mod mat{
    pub const RAW:u8=0;
    pub const WOOD:u8=1;
    pub const PLASTER:u8=2;
    pub const FABRIC:u8=3;
    pub const METAL:u8=4;
    pub const LEAF:u8=5;
    pub const GRASS:u8=6;
    pub const BARK:u8=7;
    pub const ROCK:u8=8;
    pub const ROAD:u8=9;
    pub const GLASS:u8=10;
    pub const WINDOW:u8=11;
    pub const BRICK:u8=12;
    pub const RUG:u8=13;
    pub const WATER:u8=14;
    pub const EMIT:u8=15;
    pub const NEON:u8=16;
    pub const SOFT:u8=17;
    pub const PORTAL:u8=18;
    pub const SKY:u8=19;
    pub const DUST:u8=20;
    pub const PETAL:u8=21;
    pub const CRYSTAL:u8=22;
    pub const PIXEL:u8=23;
    pub const PAPER:u8=24;
    pub const STAR:u8=25;
    pub const TILE:u8=26;
    pub const SCREEN:u8=27;
    pub const CURTAIN:u8=28;
    pub const CLOUD:u8=29;
    pub const UNLIT:u8=30;
    pub const MIST:u8=31;
    pub const GROUND:u8=32;
    pub const BRICK_CLAY:u8=33;
    pub const BRICK_GLAZED:u8=34;
    pub const STONE_ASHLAR:u8=36;
    pub const MARBLE_VEINED:u8=39;
    pub const COBBLESTONE:u8=43;
    pub const CONCRETE_BRUTALIST:u8=47;
    pub const PLASTER_STUCCO:u8=50;
    pub const OAK_PLANKS:u8=51;
    pub const PINE_BOARDS:u8=52;
    pub const PARQUET_HERRINGBONE:u8=53;
    pub const WALNUT_VENEER:u8=54;
    pub const STEEL_BRUSHED:u8=67;
    pub const CORRUGATED_IRON:u8=69;
    pub const CAST_IRON_ORNATE:u8=71;
    pub const COPPER_VERDIGRIS:u8=73;
    pub const BRASS_POLISHED:u8=74;
    pub const BRASS_TARNISHED:u8=75;
    pub const CHROME:u8=77;
    pub const GOLD_LEAF:u8=80;
    pub const GLASS_CLEAR:u8=83;
    pub const GLASS_STAINED:u8=85;
    pub const CRYSTAL_CUT:u8=90;
    pub const SUBWAY_TILE:u8=91;
    pub const IZNIK_TILE:u8=94;
    pub const CHECKER_TILE:u8=98;
    pub const TERRACOTTA_TILE:u8=95;
    pub const PORCELAIN_WHITE:u8=96;
    pub const ROOF_TILE_CLAY:u8=100;
    pub const VELVET:u8=102;
    pub const LEATHER_AGED:u8=105;
    pub const CARPET_PERSIAN:u8=107;
    pub const CANVAS_TARP:u8=111;
    pub const PAPER_CREAM:u8=115;
    pub const WALLPAPER_DAMASK:u8=119;
    pub const BOOK_CLOTH:u8=121;
    pub const RUBBER:u8=125;
    pub const NEON_TUBE_GLASS:u8=132;
    pub const BARK_OAK:u8=155;
    pub const MUSHROOM_CAP:u8=158;
    pub const MUSHROOM_GILLS:u8=159;
    pub const CRYSTAL_GEODE:u8=166;
    pub const ASPHALT:u8=171;
    pub const ASPHALT_WET:u8=172;
    pub const RIVETED_BOILER:u8=183;
    pub const BRASS_GEARWORK:u8=184;
    pub const VOID_BLACK:u8=189;
    pub const MIRROR_INFINITE:u8=190;
    pub fn is_valid(code:u8)->bool{code<=192}
}
pub fn rgb(c:u32)->Vec3{vec3((c>>16&255) as f32,(c>>8&255) as f32,(c&255) as f32)/255.}
pub fn hex(color:Vec3)->u32{let v=(color.clamp(Vec3::ZERO,Vec3::ONE)*255.+0.5).as_uvec3();v.x<<16|v.y<<8|v.z}
pub fn tint(c:u32,f:f32)->u32{hex(rgb(c)*f)}
pub fn blend(a:u32,b:u32,t:f32)->u32{hex(rgb(a).lerp(rgb(b),t))}
pub fn shade(c:u32,h:u64,amount:f32)->u32{tint(c,1.+amount*signed(h))}
/// M-40, Ottosson (S-48). OKLCH hue in turns to display RGB.
pub fn lch(l:f32,c:f32,h:f32)->u32{
    let (s,t)=(h*TAU).sin_cos();let a=t*c;let b=s*c;
    let q=vec3(l+0.39633778*a+0.21580376*b,l-0.105561346*a-0.06385417*b,l-0.08948418*a-1.2914855*b);
    let v=q*q*q;
    let linear=vec3(v.dot(vec3(4.0767417,-3.3077116,0.23096994)),v.dot(vec3(-1.268438,2.6097574,-0.3413194)),v.dot(vec3(-0.0041960863,-0.7034186,1.7076147)));
    hex(linear.max(Vec3::ZERO).powf(1./2.2))
}

#[repr(C)]
#[derive(Clone,Copy,Debug,Pod,Zeroable)]
pub struct Vertex{pub p:[f32;3],pub normal:[i8;4],pub color:[u8;4]}
impl Vertex{
    #[inline]pub fn new(p:Vec3,n:Vec3,c:u32,m:u8)->Self{
        let v=(n*127.).round().as_ivec3();
        Self{p:p.to_array(),normal:[v.x as i8,v.y as i8,v.z as i8,0],color:[(c>>16) as u8,(c>>8) as u8,c as u8,m]}
    }
}
#[derive(Default,Debug)]
pub struct Mesh{pub v:Vec<Vertex>,pub i:Vec<u32>}
impl Mesh{
    pub fn reserve(&mut self,n:usize){self.v.reserve(n);self.i.reserve(n*2);}
    pub fn clear(&mut self){self.v.clear();self.i.clear()}
    pub fn bytes(&self)->usize{self.v.len()*20+self.i.len()*4}
    pub fn index(&self)->u32{self.v.len() as u32}
    pub fn set_style_override(&mut self,start:u32,style_id:u8){
        let tag=(style_id.min(23) as i8)+1;
        for v in &mut self.v[start as usize..]{v.normal[3]=tag;}
    }
    pub fn transform(&mut self,start:u32,t:Vec3,q:Quat,scale:Vec3){
        for v in &mut self.v[start as usize..]{
            v.p=(q*(Vec3::from(v.p)*scale)+t).to_array();
            let tag=v.normal[3];
            let n=vec3(v.normal[0] as f32,v.normal[1] as f32,v.normal[2] as f32);
            let normal=(q*(n/scale).normalize_or_zero()*127.).round();
            v.normal=[normal.x as i8,normal.y as i8,normal.z as i8,tag];
        }
    }
    pub fn tri(&mut self,a:Vec3,b:Vec3,c:Vec3,col:u32,m:u8){
        let n=(b-a).cross(c-a).normalize_or_zero();let j=self.index();
        self.v.extend([a,b,c].map(|p|Vertex::new(p,n,col,m)));self.i.extend([j,j+1,j+2]);
    }
    pub fn quad(&mut self,pts:[Vec3;4],c:u32,m:u8){self.quad_colors(pts,[c;4],m)}
    pub fn quad_colors(&mut self,pts:[Vec3;4],colors:[u32;4],m:u8){
        let n=(pts[1]-pts[0]).cross(pts[3]-pts[0]).normalize_or_zero();
        self.face_n(pts,n,colors,m)
    }
    pub fn face_n(&mut self,pts:[Vec3;4],n:Vec3,colors:[u32;4],m:u8){
        let j=self.index();
        for k in 0..4{self.v.push(Vertex::new(pts[k],n,colors[k],m))}
        self.i.extend([j,j+1,j+2,j,j+2,j+3]);
    }
    /// Rectangle spanned by half-vectors u,v.
    pub fn face(&mut self,p:Vec3,u:Vec3,v:Vec3,c:u32,m:u8){
        self.quad([p-u-v,p+u-v,p+u+v,p-u+v],c,m)
    }
    pub fn block(&mut self,p:Vec3,s:Vec3,c:u32,m:u8){self.axes(p,vx(s.x*0.5),vy(s.y*0.5),vz(s.z*0.5),c,m)}
    pub fn obb(&mut self,p:Vec3,s:Vec3,q:Quat,c:u32,m:u8){self.axes(p,q*vx(s.x*0.5),q*vy(s.y*0.5),q*vz(s.z*0.5),c,m)}
    pub fn axes(&mut self,p:Vec3,x:Vec3,y:Vec3,z:Vec3,c:u32,m:u8){
        self.face(p+x,y,z,c,m);self.face(p-x,z,y,c,m);
        self.face(p+y,z,x,c,m);self.face(p-y,x,z,c,m);
        self.face(p+z,x,y,c,m);self.face(p-z,y,x,c,m);
    }
    pub fn beam(&mut self,a:Vec3,b:Vec3,w:f32,d:f32,c:u32,m:u8){
        let k=b-a;let l=k.length();if l<1e-6{return}
        self.obb((a+b)*0.5,vec3(w,l,d),Quat::from_rotation_arc(Vec3::Y,k/l),c,m)
    }
    pub fn rod(&mut self,a:Vec3,b:Vec3,r:f32,c:u32,m:u8,n:u32){self.tube(a,b,r,r,c,m,n)}
    /// M-29. Tapered prism with a stable orthonormal frame and closed end caps.
    pub fn tube(&mut self,a:Vec3,b:Vec3,ra:f32,rb:f32,c:u32,m:u8,n:u32){
        let z=(b-a).normalize_or_zero();if z==Vec3::ZERO{return}
        let x=z.any_orthonormal_vector();let y=z.cross(x);
        let mut prev=x;
        let j=self.index();
        self.v.push(Vertex::new(a,-z,c,m));self.v.push(Vertex::new(b,z,c,m));
        for k in 1..=n{
            let (s,t)=(k as f32*(TAU/n as f32)).sin_cos();let u=x*t+y*s;
            let pa=a+prev*ra;let pb=b+prev*rb;let qa=a+u*ra;let qb=b+u*rb;
            if rb<1e-6{self.tri(pa,qa,b,c,m)}
            else if ra<1e-6{self.tri(a,qb,pb,c,m)}
            else{self.quad([pa,qa,qb,pb],c,m);}
            let h=self.index();self.v.extend([Vertex::new(pa,-z,c,m),Vertex::new(pb,z,c,m)]);
            let next=if k==n{j+2+if ra<1e-6||rb<1e-6{3}else{4}}else{h+2+if ra<1e-6||rb<1e-6{3}else{4}};
            if ra>0.{self.i.extend([j,next,h])}
            if rb>0.{self.i.extend([j+1,h+1,next+1])}
            prev=u;
        }
    }
    pub fn ball(&mut self,p:Vec3,r:Vec3,c:u32,m:u8,n:u32){self.ellipsoid(p,r,Quat::IDENTITY,c,m,n)}
    pub fn ellipsoid(&mut self,p:Vec3,r:Vec3,q:Quat,c:u32,m:u8,n:u32){
        let ny=(n/2).max(3);let j=self.index();
        let begin=self.v.len();let inv=r.max(Vec3::splat(0.00001)).recip();
        for v in 0..=ny{
            let (s,h)=(PI*(v as f32/ny as f32-0.5)).sin_cos();
            for i in 0..n{
                let dir=polar(i as f32*TAU/n as f32,h)+vy(s);
                self.v.push(Vertex::new(p+q*(dir*r),q*(dir*inv).normalize_or_zero(),c,m));
                if v>0{let a=j+(v-1)*n+i;let b=j+(v-1)*n+(i+1)%n;
                    if v>1{self.i.extend([a,a+n,b]);}if v<ny{self.i.extend([b,a+n,b+n]);}}
            }
        }debug_assert_eq!(self.v.len()-begin,((ny+1)*n) as usize);
    }
    pub fn ring(&mut self,p:Vec3,axis:Vec3,r:f32,w:f32,c:u32,m:u8,n:u32){
        let x=axis.any_orthonormal_vector();let y=axis.cross(x);let mut a=x;
        for i in 1..=n{let (s,t)=(TAU*i as f32/n as f32).sin_cos();let b=x*t+y*s;
            self.quad([p+a*(r-w),p+a*(r+w),p+b*(r+w),p+b*(r-w)],c,m);a=b;}
    }
    pub fn arc(&mut self,a:Vec3,mid:Vec3,b:Vec3,r:f32,c:u32,m:u8,n:u32){
        let mut prev=a;for k in 1..=n{let t=k as f32/n as f32;let next=a.lerp(mid,t).lerp(mid.lerp(b,t),t);
            self.rod(prev,next,r,c,m,5);prev=next;}
    }
    pub fn crystal(&mut self,p:Vec3,size:Vec3,c:u32,m:u8){
        let base=[vx(size.x),vz(size.z),-vx(size.x),-vz(size.z)];
        for i in 0..4{let a=p+base[i];let b=p+base[(i+1)%4];
            self.tri(a,p+vy(size.y),b,c,m);self.tri(a,b,p-vy(size.y),c,m);}
    }
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn format(){assert_eq!(size_of::<Vertex>(),20);assert_eq!(size_of::<UiVertex>(),20);}
    #[test]fn index_bounds(){let mut m=Mesh::default();
        for r in [0.,1.]{m.tube(Vec3::ZERO,Vec3::Y,1.,r,0,0,11);assert!(m.i.iter().all(|&i|i<m.index()));}
        m.ball(Vec3::ZERO,Vec3::ONE,0,0,13);assert!(m.i.iter().all(|&i|i<m.index()));
    }
}
