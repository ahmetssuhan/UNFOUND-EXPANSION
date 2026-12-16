#![forbid(unsafe_code)]
use gen_core::*;
use fontdue::{Font,FontSettings};
use std::path::PathBuf;

pub const SIDE:u32=2048;
pub const PHOTO_X:u32=0;
pub const PHOTO_Y:u32=1656;
pub const PHOTO_W:u32=640;
pub const PHOTO_H:u32=360;
pub const WHITE:u32=0xf5f0e5;
pub const GOLD:u32=0xe5bf82;
pub const BLUE:u32=0xa9e2ed;
pub const DIM:u32=0xb8b9c2;
pub const NIGHT:u32=0x0b0e18;
#[derive(Clone,Copy,Default)]
struct Glyph{uv:Vec2,wh:Vec2,offset:Vec2,advance:f32}
#[derive(Clone,Copy)]
pub enum Face{Body,Serif,Thin}
impl Face{
    fn size(self)->f32{match self{Self::Body=>52.,Self::Serif=>64.,Self::Thin=>118.}}
}
pub struct Fonts{glyphs:[[Glyph;96];3]}
fn font(files:&[&str])->Result<Font,String>{
    let dir=std::env::var_os("WINDIR").map(PathBuf::from).unwrap_or_else(||PathBuf::from("C:/Windows")).join("Fonts");
    for name in files.iter().copied().chain(["arial.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf","/System/Library/Fonts/Supplemental/Arial.ttf"]){
        if let Ok(data)=std::fs::read(dir.join(name)){if let Ok(font)=Font::from_bytes(data,FontSettings::default()){return Ok(font)}}
    }
    Err("No readable interface typeface".into())
}
impl Fonts{
    pub fn load()->Result<(Self,Vec<u8>),String>{
        let mut glyphs=[[Glyph::default();96];3];let mut atlas=vec![0u8;(SIDE*SIDE*4)as usize];
        let mut x=8;let mut y=4;let mut row=4;
        for (i,face) in [Face::Body,Face::Serif,Face::Thin].into_iter().enumerate(){
            let f=match face{
                Face::Body=>font(&["segoeui.ttf","calibri.ttf"])?,
                Face::Serif=>font(&["georgia.ttf","times.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"])?,
                Face::Thin=>font(&["segoeuil.ttf","calibril.ttf","segoeui.ttf"])?,
            };
            for code in 32..=126{
                let (info,pixels)=f.rasterize(code as u8 as char,face.size());
                if x+info.width+4>=SIDE as usize{x=4;y+=row+6;row=0;}
                if y+info.height>PHOTO_Y as usize{return Err("Glyph atlas overflow".into())}
                for j in 0..info.height{for k in 0..info.width{
                    let i=((y+j)*SIDE as usize+x+k)*4;
                    atlas[i..i+4].copy_from_slice(&[255,255,255,pixels[j*info.width+k]]);
                }}
                glyphs[i][code-32]=Glyph{uv:vec2(x as f32,y as f32),wh:vec2(info.width as f32,info.height as f32),
                    offset:vec2(info.xmin as f32,-(info.ymin+info.height as i32) as f32),advance:info.advance_width};
                x+=info.width+6;row=row.max(info.height);
            }
        }
        for y in 0..4{for x in 0..4{atlas[(y*SIDE as usize+x)*4..(y*SIDE as usize+x)*4+4].fill(255);}}
        Ok((Self{glyphs},atlas))
    }
    fn glyph(&self,face:Face,ch:char)->Glyph{
        let c=match ch{'’'|'‘'=>'\'','—'|'–'=>'-','ö'=>'o','…'=>'.',other if other.is_ascii_graphic()=>other,_=>' '};
        self.glyphs[face as usize][c as usize-32]
    }
    pub fn width(&self,s:&str,face:Face,sz:f32,spacing:f32)->f32{
        (s.chars().map(|c|self.glyph(face,c).advance*sz/face.size()+spacing).sum::<f32>()-spacing).max(0.)
    }
}
#[derive(Clone,Copy,Debug)]pub struct Hotspot{pub id:usize,pub pos:Vec2,pub size:Vec2}
#[derive(Default)]
pub struct Canvas{pub vertices:Vec<UiVertex>,pub hits:Vec<Hotspot>,pub width:f32,pub height:f32,pub scale:f32}
fn rgba(c:u32,a:f32)->[u8;4]{[(c>>16) as u8,(c>>8) as u8,c as u8,(a.clamp(0.,1.)*255.)as u8]}
impl Canvas{
    pub fn begin(&mut self,w:u32,h:u32){
        self.vertices.clear();self.hits.clear();self.scale=(w as f32/1600.).min(h as f32/900.);
        self.width=w as f32/self.scale;self.height=h as f32/self.scale;
    }
    pub fn center(&self)->Vec2{vec2(self.width,self.height)*0.5}
    pub fn hit(&self,cursor:Vec2)->Option<usize>{
        let p=cursor/self.scale;self.hits.iter().rev().find(|hot|p.cmpge(hot.pos).all()&&p.cmple(hot.pos+hot.size).all()).map(|h|h.id)
    }
    pub fn button(&mut self,id:usize,p:Vec2,size:Vec2){self.hits.push(Hotspot{id,pos:p,size});}
    fn emit(&mut self,points:[Vec2;4],uv:Vec2,uv_size:Vec2,cols:[[u8;4];4]){
        let tex=[uv,uv+Vec2::X*uv_size.x,uv+uv_size,uv+Vec2::Y*uv_size.y];
        let verts:[UiVertex;4]=std::array::from_fn(|i|{
            let xy=points[i]*vec2(2./self.width,-2./self.height)+vec2(-1.,1.);
            UiVertex{xy:xy.to_array(),uv:(tex[i]/SIDE as f32).to_array(),rgba:cols[i]}
        });for k in [0,1,2,0,2,3]{self.vertices.push(verts[k]);}
    }
    fn quad(&mut self,p:Vec2,size:Vec2,uv:Vec2,wh:Vec2,color:[u8;4]){
        self.emit([p,p+vec2(size.x,0.),p+size,p+vec2(0.,size.y)],uv,wh,[color;4]);
    }
    pub fn rect(&mut self,p:Vec2,size:Vec2,c:u32,alpha:f32){self.quad(p,size,Vec2::splat(2.),Vec2::ZERO,rgba(c,alpha));}
    pub fn fade(&mut self,p:Vec2,size:Vec2,c:u32,a:f32,b:f32){
        self.emit([p,p+vec2(size.x,0.),p+size,p+vec2(0.,size.y)],Vec2::splat(2.),Vec2::ZERO,[rgba(c,a),rgba(c,a),rgba(c,b),rgba(c,b)]);
    }
    pub fn photo(&mut self,p:Vec2,size:Vec2){self.quad(p,size,vec2(PHOTO_X as f32,PHOTO_Y as f32),vec2(PHOTO_W as f32,PHOTO_H as f32),[255;4]);}
    pub fn cover(&mut self,c:u32,a:f32){self.rect(Vec2::ZERO,vec2(self.width,self.height),c,a);}
    pub fn line(&mut self,a:Vec2,b:Vec2,w:f32,c:u32,alpha:f32){
        let u=(b-a).normalize_or_zero().perp()*(w*0.5);
        self.emit([a-u,b-u,b+u,a+u],Vec2::splat(2.),Vec2::ZERO,[rgba(c,alpha);4]);
    }
    pub fn circle(&mut self,p:Vec2,r:f32,w:f32,c:u32,a:f32){
        let n=(r*1.34).clamp(16.,128.)as i32;
        let mut prev=p+Vec2::X*r;for j in 1..=n{let q=p+Vec2::from_angle(j as f32*TAU/n as f32)*r;
            self.line(prev,q,w,c,a);prev=q;}
    }
    pub fn diamond(&mut self,p:Vec2,r:f32,c:u32,alpha:f32){
        self.emit([p-Vec2::Y*r*1.42,p+Vec2::X*r,p+Vec2::Y*r*1.42,p-Vec2::X*r],Vec2::splat(2.),Vec2::ZERO,[rgba(c,alpha);4]);
    }
    pub fn mark(&mut self,p:Vec2,k:f32,a:f32){
        self.circle(p,23.*k,1.31*k,GOLD,a);
        self.diamond(p,7.*k,GOLD,a);
        for i in 0..8{let d=Vec2::from_angle(i as f32*TAU/8.);let len=if i%2==0{30.}else{18.};self.line(p+d*11.*k,p+d*len*k,1.17*k,GOLD,a);}
    }
    /// Text positions refer to the visual centerline. Alignment 0 / 0.5 / 1 means left / center / right.
    pub fn text(&mut self,f:&Fonts,s:&str,p:Vec2,sz:f32,face:Face,align:f32,tracking:f32,c:u32,alpha:f32){
        let width=f.width(s,face,sz,tracking);let mut start=p+vec2(-align*width,sz*0.328);
        let scale=sz/face.size();let color=rgba(c,alpha);
        for ch in s.chars(){
            let glyph=f.glyph(face,ch);
            if glyph.wh.x>0.{self.quad(start+glyph.offset*scale,glyph.wh*scale,glyph.uv,glyph.wh,color);}
            start.x+=glyph.advance*scale+tracking;
        }
    }
    pub fn label(&mut self,f:&Fonts,s:&str,p:Vec2,sz:f32,c:u32){self.text(f,s,p,sz,Face::Body,0.,0.28,c,1.);}
    pub fn center_text(&mut self,f:&Fonts,s:&str,p:Vec2,sz:f32,c:u32){self.text(f,s,p,sz,Face::Body,0.5,0.39,c,1.);}
    pub fn overline(&mut self,f:&Fonts,s:&str,p:Vec2,c:u32){self.text(f,s,p,15.7,Face::Body,0.,3.86,c,1.);}
    pub fn subtitle(&mut self,f:&Fonts,text:&str,sz:f32,opacity:f32,box_bg:bool){
        let center=vec2(self.width*0.5,self.height*0.849);
        let size=(35.6*sz).min(1350./f.width(text,Face::Serif,1.,0.));
        let width=f.width(text,Face::Serif,size,0.);
        if box_bg{self.rect(center-vec2(width*0.5+22.,size),vec2(width+44.,2.*size),0x000000,0.64*opacity);}
        else{self.fade(vec2(0.,self.height*0.654),vec2(self.width,self.height*0.346),0x090814,0.,0.59*opacity);}
        for d in [vec2(1.6,2.2),vec2(-1.,0.0)]{self.text(f,text,center+d,size,Face::Serif,0.5,0.,0x060512,0.66*opacity);}
        self.text(f,text,center,size,Face::Serif,0.5,0.,0xffffff,opacity);
    }
    pub fn hint(&mut self,f:&Fonts,key:&str,label:&str){
        let c=self.center();let width=f.width(label,Face::Body,21.,0.39)+f.width(key,Face::Body,18.,0.39)+71.;
        let p=vec2(c.x-width*0.5,self.height-116.);
        self.rect(p,vec2(width,49.),0x10101a,0.74);
        let w=f.width(key,Face::Body,18.,0.39)+22.;
        self.rect(p+vec2(10.,9.),vec2(w,31.),WHITE,0.94);
        self.center_text(f,key,p+vec2(10.+w*0.5,24.),18.,NIGHT);
        self.label(f,label,p+vec2(w+24.,24.),21.,WHITE);
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn pointer(){let mut c=Canvas::default();c.begin(1024,768);c.button(51,c.center()-Vec2::splat(32.),Vec2::splat(64.));assert_eq!(c.hit(vec2(512.,384.)),Some(51));}
}
