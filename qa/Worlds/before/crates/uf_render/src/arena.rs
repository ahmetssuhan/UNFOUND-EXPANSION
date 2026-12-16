use gen_core::*;
use std::collections::BTreeMap;
use wgpu::*;
use super::gpu::*;
const PAGE:u64=32<<20;
#[derive(Clone,Copy)]
struct Segment{at:u64,len:u64}
#[derive(Default)]
struct FreeList(Vec<Segment>);
impl FreeList{
    fn take(&mut self,len:u64)->Option<Segment>{
        let i=self.0.iter().enumerate().filter(|(_,s)|s.len>=len).min_by_key(|(_,s)|s.len).map(|(i,_)|i)?;
        let s=&mut self.0[i];let at=s.at;s.len-=len;s.at+=len;
        if s.len==0{self.0.remove(i);}
        Some(Segment{at,len})
    }
    fn release(&mut self,s:Segment){
        let i=self.0.partition_point(|a|a.at<s.at);self.0.insert(i,s);
        if i+1<self.0.len()&&s.at+s.len==self.0[i+1].at{
            let next=self.0.remove(i+1);self.0[i].len+=next.len;
        }
        if i>0&&self.0[i-1].at+self.0[i-1].len==self.0[i].at{
            let cur=self.0.remove(i);self.0[i-1].len+=cur.len;
        }
    }
}
struct Page{buf:Buffer,free:FreeList}
#[derive(Clone,Copy)]
struct Slice{page:usize,seg:Segment,idx:u64,n:u32,age:u64,lo:Vec3,hi:Vec3}
pub struct List{
    items:Vec<(Slice,bool,bool)>,instances:Buffer,offsets:Vec<[f32;4]>,live:Buffer,live_size:u64,live_idx:u64,live_count:u32,
    pub triangles:u32,pub count:usize
}
impl List{
    pub fn instances(&self)->usize{self.count+usize::from(self.live_count>0)}
}
const USAGE:BufferUsages=BufferUsages::VERTEX.union(BufferUsages::INDEX).union(BufferUsages::COPY_DST);
impl List{
    pub fn new(d:&Device)->Self{
        Self{items:Vec::new(),instances:buffer(d,"origins",16384*16,BufferUsages::VERTEX|BufferUsages::COPY_DST),offsets:vec![[0.;4]],
            live:buffer(d,"moving objects",4<<20,USAGE),live_size:4<<20,live_idx:0,live_count:0,triangles:0,count:0}
    }
    pub fn fill(&mut self,pool:&mut Arena,gpu:&Gpu,scene:&Scene<'_>,vp:Mat4,sun_vp:Mat4){
        self.items.clear();self.offsets.truncate(1);self.triangles=0;self.count=0;
        let planes=frustum(vp);let shadows=frustum(sun_vp);
        for draw in &scene.draws{
            if draw.mesh.i.is_empty(){continue}
            let s=pool.get(gpu,draw);
            let a=s.lo+draw.delta;let b=s.hi+draw.delta;
            let vis=inside(&planes,a,b);
            let shadow=draw.key.2%4<=1&&inside(&shadows,a,b);
            if !vis&&!shadow{continue}
            if vis{self.triangles+=s.n/3;self.count+=1;}
            self.items.push((s,vis,shadow));
            self.offsets.push(draw.delta.extend((draw.key.2%4) as f32).to_array());
        }
        gpu.queue.write_buffer(&self.instances,0,bytemuck::cast_slice(&self.offsets));
        let live=scene.live;let size=live.bytes() as u64;
        if size>self.live_size{self.live_size=size.next_power_of_two();self.live=buffer(&gpu.device,"moving objects",self.live_size,USAGE);}
        self.live_count=live.i.len() as u32;
        if self.live_count>0{self.live_idx=upload(&gpu.queue,&self.live,0,live);self.triangles+=self.live_count/3;}
    }
    pub fn draw(&self,p:&mut RenderPass<'_>,pool:&Arena,shadow:bool){
        p.set_vertex_buffer(1,self.instances.slice(..));
        if self.live_count>0{
            p.set_vertex_buffer(0,self.live.slice(..self.live_idx));p.set_index_buffer(self.live.slice(self.live_idx..),IndexFormat::Uint32);
            p.draw_indexed(0..self.live_count,0,0..1);
        }
        for (j,&(s,vis,casts)) in self.items.iter().enumerate(){
            if !(if shadow{casts}else{vis}){continue}
            let b=&pool.pages[s.page].buf;let k=j as u32+1;
            p.set_vertex_buffer(0,b.slice(s.seg.at..s.idx));p.set_index_buffer(b.slice(s.idx..s.idx+4*s.n as u64),IndexFormat::Uint32);
            p.draw_indexed(0..s.n,0,k..k+1);
        }
    }
}
fn upload(q:&Queue,b:&Buffer,at:u64,m:&Mesh)->u64{
    let idx=at+(m.v.len()*size_of::<Vertex>()) as u64;
    q.write_buffer(b,at,bytemuck::cast_slice(&m.v));
    q.write_buffer(b,idx,bytemuck::cast_slice(&m.i));idx
}
#[derive(Default)]pub struct Arena{pages:Vec<Page>,table:BTreeMap<Key,Slice>,pub frame:u64,pub uploaded:u64}
impl Arena{
    pub fn start(&mut self){
        self.frame+=1;self.uploaded=0;let t=self.frame;
        self.table.retain(|_,s|{
            if s.age+5>=t{true}else{self.pages[s.page].free.release(s.seg);false}
        });
    }
    pub fn clear(&mut self){
        self.table.clear();self.pages.clear();
    }
    pub fn allocated(&self)->usize{self.pages.len()*32}
    fn get(&mut self,gpu:&Gpu,draw:&Draw<'_>)->Slice{
        if let Some(e)=self.table.get_mut(&draw.key){e.age=self.frame;return *e;}
        let m=draw.mesh;let len=(m.bytes() as u64).next_multiple_of(256);
        let(page,seg)=self.pages.iter_mut().enumerate().find_map(|(i,p)|Some((i,p.free.take(len)?))).unwrap_or_else(||{
            let size=PAGE.max(len);let buf=buffer(&gpu.device,"chunk pool",size,USAGE);
            let mut free=FreeList(vec![Segment{at:0,len:size}]);let seg=free.take(len).unwrap();
            self.pages.push(Page{buf,free});(self.pages.len()-1,seg)
        });
        let idx=upload(&gpu.queue,&self.pages[page].buf,seg.at,m);self.uploaded+=len;
        let mut lo=Vec3::splat(f32::MAX);let mut hi=-lo;
        for v in &m.v{let p=Vec3::from(v.p);lo=lo.min(p);hi=hi.max(p);}
        let s=Slice{page,seg,idx,n:m.i.len() as u32,age:self.frame,lo:lo-1.,hi:hi+1.};
        self.table.insert(draw.key,s);s
    }
}
fn frustum(v:Mat4)->[Vec4;6]{let a=v.row(0);let b=v.row(1);let c=v.row(2);let d=v.row(3);[d+a,d-a,d+b,d-b,c,d-c]}
fn inside(planes:&[Vec4;6],a:Vec3,b:Vec3)->bool{
    planes.iter().all(|p|{let n=p.truncate();n.dot(Vec3::select(n.cmpge(Vec3::ZERO),b,a))+p.w>=0.})
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn coalesce(){
        let mut free=FreeList(vec![Segment{at:0,len:2048}]);
        let a=free.take(123).unwrap();let b=free.take(210).unwrap();let c=free.take(111).unwrap();
        free.release(b);free.release(a);free.release(c);assert_eq!(free.0.len(),1);assert_eq!(free.take(2048).unwrap().at,0);
    }
}
