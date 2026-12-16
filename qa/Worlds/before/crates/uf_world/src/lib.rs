#![forbid(unsafe_code)]
use gen_core::*;
use uf_jobs::{Cancel,Pool,Inbox};
use std::{collections::{BTreeMap,VecDeque},sync::Arc,time::Instant};
pub use gen_terrain::height;
pub use gen_city;
pub mod ecosystem;
pub use gen_anomaly::{center as gate_center,noun as gate_name};
pub use uf_jobs::Pool as Workers;
pub const GEN_VERSION:u32=1;

pub fn spawn(g:&Genome)->(WorldPos,f32){
    let p=match g.kind{
        Kind::Home=>vec3(0.,0.,1.965),
        Kind::Parallel=>vec3(0.,0.,-1.224),
        Kind::Flat=>vec3(5.,0.,16.),
        _=>vec3(16.,0.,25.5),
    };
    (WorldPos::new(ORIGIN,p),if g.kind==Kind::Parallel{PI}else{0.})
}
pub fn origin(g:&Genome,p:WorldPos)->Coord{
    if g.room(){ORIGIN}else if g.flat(){[p.chunk[0],0,0]}else if g.volume(){p.chunk}else{[p.chunk[0],0,p.chunk[2]]}
}
fn make(ctx:&Context<'_>,stop:&Cancel)->Chunk{
    let mut chunk=Chunk::default();
    match ctx.g.kind{
        Kind::Home|Kind::Parallel=>return gen_interior::bedroom(ctx.g),
        Kind::Pixel|Kind::Grove|Kind::Dune|Kind::Cave|Kind::Check|Kind::Test=>{
            gen_terrain::generate(ctx,&mut chunk);
            if stop.stopped(){return chunk;}
            if !matches!(ctx.g.kind,Kind::Check|Kind::Test){gen_flora::generate(ctx,&mut chunk);}
        }
        Kind::Urban|Kind::Tower=>gen_city::generate(ctx,&mut chunk),
        Kind::Rooms=>gen_interior::generate(ctx,&mut chunk),
        Kind::Void=>gen_space::generate(ctx,&mut chunk),
        Kind::Flat=>gen_flat2d::generate(ctx,&mut chunk,|x|height(ctx.g,ctx.c,x,16.)),
    }
    if !stop.stopped()&&!matches!(ctx.g.kind,Kind::Check|Kind::Test){
        gen_anomaly::dress(ctx,&mut chunk);
        if ctx.has_portal(){gen_anomaly::threshold(ctx,&mut chunk);}
    }
    chunk
}
pub fn generate(g:&Genome,c:Coord,lod:u8)->Chunk{make(&Context::new(g,c,lod),&Cancel::default())}
pub fn checksum(chunk:&Chunk)->u64{
    let bytes=|a:Vec3,b:Vec3|uf_core::fnv(bytemuck::cast_slice(&[a.to_array(),b.to_array()]));
    let mut v=0;
    for mesh in chunk.meshes(){
        v=mix(v^uf_core::fnv(bytemuck::cast_slice(&mesh.v)));
        v=mix(v^uf_core::fnv(bytemuck::cast_slice(&mesh.i)));
    }
    for d in &chunk.details{v=mix(v^bytes(d.at,Vec3::splat(d.range)));}
    for o in &chunk.objects{v=mix(v^o.id^(o.action as u64)^bytes(o.area.lo,o.area.hi));}
    for l in &chunk.lights{v=mix(v^l.color as u64^bytes(l.pos,vec3(l.power,l.radius,0.)));}
    for b in &chunk.solids{v=mix(v^uf_core::fnv(bytemuck::cast_slice(&[b.lo.to_array(),b.hi.to_array()])));}
    v
}

pub struct Tile{pub chunk:Chunk,pub lod:u8,pub micros:u64}
struct Finished{coord:Coord,tile:Tile,token:u64}
struct Task{lod:u8,stop:Cancel,token:u64}
#[derive(Clone,Copy,Default,Debug)]
pub struct Stats{pub pending:usize,pub active:usize,pub queued:usize,pub integrated:usize,pub bytes:usize,pub micros:u64,pub jobs_us:u64}
pub struct Stream{
    pub economy:bool,pub g:Arc<Genome>,pub tiles:BTreeMap<Coord,Tile>,
    tasks:BTreeMap<Coord,Task>,inbox:Inbox<Finished>,wanted:BTreeMap<Coord,u8>,queue:VecDeque<(Coord,u8)>,
    retired:VecDeque<Tile>,waiting:Option<Finished>,serial:u64,center:Coord,tier:u8,radius:i64,pub stats:Stats,
}
impl Drop for Stream{fn drop(&mut self){for t in self.tasks.values(){t.stop.stop();}}}
fn priority(c:Coord,center:Coord,lod:u8,forward:Vec3,velocity:Vec3)->i64{
    let delta=offset(center,c);let d=delta.length()/32.;
    let dir=delta.normalize_or_zero();
    let predict=velocity.dot(dir).clamp(-8.,8.);
    ((d+if d<1.5{0.}else{(1.-forward.dot(dir)).max(0.)*0.62-predict*0.08}+lod as f32*1.86)*1000.) as i64
}
impl Stream{
    pub fn new(g:Genome)->Self{
        Self{economy:false,g:Arc::new(g),tiles:BTreeMap::new(),tasks:BTreeMap::new(),inbox:Inbox::default(),wanted:BTreeMap::new(),queue:VecDeque::new(),
            retired:VecDeque::new(),waiting:None,serial:0,center:[i64::MIN;3],tier:0,radius:-1,stats:Stats::default()}
    }
    pub fn room(g:Genome)->Self{
        let mut s=Self::new(g);s.blocking(ORIGIN,0,0);s
    }
    pub fn ready(&self,at:Coord)->bool{self.tiles.get(&at).is_some_and(|v|v.lod==0)}
    pub fn primed(&self,at:Coord)->bool{
        self.ready(at)&&self.wanted.iter().filter(|(c,_)|offset(at,**c).length_squared()<=2049.).all(|(c,_)|self.ready(*c))
    }
    fn plan(&mut self,center:Coord,forward:Vec3,velocity:Vec3,tier:u8,radius:i64){
        if center==self.center&&self.tier==tier&&self.radius==radius{return}
        self.center=center;self.radius=radius;self.tier=tier;self.wanted.clear();self.queue.clear();
        let room=self.g.room();let vol=self.g.volume();let flat=self.g.flat();
        let r=if room{0}else{radius};
        let ry=if vol{(r*2/3).max(1)}else{0};
        let rz=if flat{0}else{r};
        let mut requests=Vec::new();
        for y in -ry..=ry{for z in -rz..=rz{for x in -r..=r{
            let d2=(x*x+z*z+y*y)as f32;
            if d2>(r as f32+0.49).powi(2){continue}
            let c=[center[0]+x,center[1]+y,center[2]+z];
            let eco=self.economy&&tier==0;
            let city=self.g.kind==Kind::Urban;
            let near=if eco{if vol{2.1}else{2.01}}else if vol{3.1+tier as f32}else if city{2.1+2.*tier as f32}else{4.1+2.*tier as f32};
            let medium=if eco{if city{5.1}else{6.3}}else{(3.5+tier as f32*0.55).powi(2)};
            let far=if eco{13.1}else{36.};
            let lod=if d2<=near{0}else if d2<=medium{1}else if d2<=far{2}else{3};
            self.wanted.insert(c,lod);
            if self.tiles.get(&c).is_some_and(|v|v.lod==lod){continue}
            if self.tasks.get(&c).is_some_and(|v|v.lod==lod){continue}
            requests.push((priority(c,center,lod,forward,velocity),c,lod));
        }}}
        requests.sort_unstable();self.queue.extend(requests.into_iter().map(|(_,c,l)|(c,l)));
        self.tasks.retain(|c,t|{let keep=self.wanted.get(c)==Some(&t.lod);if !keep{t.stop.stop()}keep});
        let kill:Vec<_>=self.tiles.keys().copied().filter(|&c|offset(center,c).length_squared()>((r as f32+1.56)*32.).powi(2)).collect();
        for c in kill{self.retired.push_back(self.tiles.remove(&c).unwrap());}
    }
    pub fn blocking(&mut self,center:Coord,radius:i64,tier:u8){
        self.plan(center,Vec3::NEG_Z,Vec3::ZERO,tier,radius);
        for (&c,&lod) in &self.wanted{
            if self.tiles.get(&c).is_some_and(|v|v.lod==lod){continue;}
            let t=Instant::now();let chunk=generate(&self.g,c,lod);
            self.tiles.insert(c,Tile{chunk,lod,micros:t.elapsed().as_micros() as u64});
        }
        self.queue.clear();self.retired.clear();self.stats.active=self.tiles.len();
    }
    pub fn tick(&mut self,pool:&Pool,pos:WorldPos,forward:Vec3,velocity:Vec3,tier:u8,preparing:bool){
        let start=Instant::now();let center=origin(&self.g,pos);
        let tier=tier.min(2);
        let radius=if self.g.room(){0}else if preparing{2}
            else if self.economy&&tier==0{match self.g.kind{Kind::Rooms=>2,Kind::Flat=>3,Kind::Void|Kind::Tower=>3,Kind::Urban=>5,_=>4}}
            else{match self.g.kind{
                Kind::Flat=>4,Kind::Rooms=>2,Kind::Void=>4+tier as i64,Kind::Tower=>4+tier as i64,
                Kind::Urban=>8+tier as i64*2,_=>6+tier as i64*2,
            }};
        self.plan(center,forward,velocity,tier,radius);
        let mut stats=Stats::default();
        for _ in 0..if preparing{1}else{2}{
            if start.elapsed().as_micros()>=1350{break}
            let Some(done)=self.waiting.take().or_else(||self.inbox.rx.try_recv().ok())else{break};
            if self.tasks.get(&done.coord).is_none_or(|t|t.token!=done.token){continue}
            let size=done.tile.chunk.bytes();
            if stats.integrated>0&&stats.bytes+size>4<<20{self.waiting=Some(done);break;}
            self.tasks.remove(&done.coord);stats.bytes+=size;stats.jobs_us+=done.tile.micros;stats.integrated+=1;
            if let Some(old)=self.tiles.insert(done.coord,done.tile){self.retired.push_back(old);}
        }
        for _ in 0..4{if self.retired.pop_front().is_none(){break;}}
        while self.tasks.len()<if preparing{4}else{10}{
            let Some(&(c,lod))=self.queue.front()else{break};
            let stop=Cancel::default();let cancel=stop.clone();let world=self.g.clone();let tx=self.inbox.tx.clone();self.serial+=1;
            let token=self.serial;
            if !pool.submit(move||{
                if cancel.stopped(){return}
                let t=Instant::now();let chunk=make(&Context::new(&world,c,lod),&cancel);
                let tile=Tile{lod,chunk,micros:t.elapsed().as_micros() as u64};
                if !cancel.stopped(){let _=tx.send(Finished{coord:c,tile,token});}
            }){break;}
            self.tasks.insert(c,Task{stop,lod,token});self.queue.pop_front();
        }
        stats.active=self.tiles.len();stats.queued=self.queue.len();stats.pending=self.tasks.len();stats.micros=start.elapsed().as_micros() as u64;self.stats=stats;
    }
    pub fn nearby(&self,origin:Coord,player:Vec3,solids:&mut Vec<Aabb>,objects:&mut Vec<Object>){
        solids.clear();objects.clear();
        for (&coord,t) in &self.tiles{
            let d=offset(origin,coord);
            if d.length_squared()>132.*132.{continue}
            if d.length_squared()<=60.*60.{
                for b in &t.chunk.solids{
                    let b=b.at(d);
                    if player.distance_squared(player.clamp(b.lo,b.hi))<9.{solids.push(b);}
                }
            }
            for &obj in &t.chunk.objects{objects.push(Object{area:obj.area.at(d),..obj});}
        }
    }
    pub fn scene<'a>(&'a self,view:View,live:&'a Mesh,extra:&[Light])->Scene<'a>{
        let mut draws=Vec::with_capacity(self.tiles.len());let mut lights=extra.to_vec();
        for (&c,t) in &self.tiles{
            let d=offset(view.origin,c);
            draws.push(Draw{key:Key(self.g.id,c,t.lod),delta:d,mesh:&t.chunk.mesh});
            for (i,detail) in t.chunk.details.iter().enumerate(){
                let delta=detail.at+d-view.eye;
                let range=detail.range*if self.economy&&self.tier==0{0.74}else{1.+0.2*self.tier as f32};
                if delta.length_squared()<=range*range&&delta.dot(view.forward)>-9.{
                    draws.push(Draw{key:Key(self.g.id,c,4+4*i as u8+t.lod),delta:d,mesh:&detail.mesh});
                }
            }
            if d.length_squared()<100.*100.{for &l in &t.chunk.lights{
                let k=l.pos+d-view.eye;
                if k.length_squared()<(l.radius+30.).powi(2)&&k.dot(view.forward)>-l.radius*0.86{
                    lights.push(Light{pos:l.pos+d,..l});
                }
            }}
        }
        // Front-to-back submission lets the GPU reject occluded surfaces early.
        let target=view.eye-vec3(16.,if self.g.volume(){16.}else{0.},16.);
        draws.sort_by(|a,b|a.delta.distance_squared(target).total_cmp(&b.delta.distance_squared(target)));
        lights.sort_by(|a,b|a.pos.distance_squared(view.eye).total_cmp(&b.pos.distance_squared(view.eye)));
        lights.truncate(12);
        Scene{g:&self.g,view,draws,live,lights}
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn chunk_order_independence(){
        let c=Catalog::default();
        for (family,seed) in [(2u8,262644u64),(3u8,161644u64),(9u8,363644u64)]{
            let g=c.showcase(family,seed);
            let mut coords=Vec::new();
            for z in -1..=1{for x in -1..=1{coords.push([x,0,z]);}}
            let forward:BTreeMap<Coord,u64>=coords.iter().map(|&k|(k,checksum(&generate(&g,k,0)))).collect();
            let mut rev=coords.clone();rev.reverse();
            let reverse:BTreeMap<Coord,u64>=rev.iter().map(|&k|(k,checksum(&generate(&g,k,0)))).collect();
            assert_eq!(forward,reverse,"reverse order differed for F-{family:02}");
            let mut perm=coords;
            let mut r=Rng::new(seed^0x5a5a);
            r.shuffle(&mut perm);
            let shuffled:BTreeMap<Coord,u64>=perm.iter().map(|&k|(k,checksum(&generate(&g,k,0)))).collect();
            assert_eq!(forward,shuffled,"shuffled order differed for F-{family:02}");
        }
    }
}
