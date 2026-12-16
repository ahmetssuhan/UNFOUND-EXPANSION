#![forbid(unsafe_code)]
mod gpu;
mod pipeline;
mod arena;
pub mod stock;
pub use gpu::*;
pub use wgpu;
use arena::*;
use gen_core::*;
use pipeline::*;
use wgpu::*;

struct Layer{
    hdr:Target,depth:Target,shadow:Target,
    globals:Buffer,frame:BindGroup,geom:BindGroup,list:List,shadow_cache:Option<(u64,Coord,Mat4)>,
}
impl Layer{
    fn new(d:&Device,p:&Pipelines,w:u32,h:u32,shadow:u32,preview:&TextureView)->Self{
        let hdr=Target::new(d,w,h,HDR,"color");
        let depth=Target::new(d,w,h,DEPTH,"camera depth");
        let shadow=Target::new(d,shadow,shadow,DEPTH,"sun visibility");
        let globals=buffer(d,"frame",size_of::<Uniform>() as u64,BufferUsages::UNIFORM|BufferUsages::COPY_DST);
        let frame=bindings(d,&p.globals,&[globals.as_entire_binding()]);
        let geom=bindings(d,&p.geom,&[BindingResource::TextureView(&shadow.view),BindingResource::Sampler(&p.compare),BindingResource::TextureView(preview),BindingResource::Sampler(&p.linear)]);
        Self{hdr,depth,shadow,globals,frame,geom,list:List::new(d),shadow_cache:None}
    }
    fn render(&mut self,encoder:&mut CommandEncoder,p:&Pipelines,gpu:&Gpu,pool:&mut Arena,scene:&Scene<'_>,mut u:Uniform,eco:bool){
        let current=(scene.g.id,scene.view.origin);
        let refresh=if let Some((id,c,last))=self.shadow_cache{
            if (id,c)==current&&eco&&!pool.frame.is_multiple_of(4){u.shadow=last;false}else{true}
        }else{true};
        self.shadow_cache=Some((current.0,current.1,u.shadow));
        gpu.queue.write_buffer(&self.globals,0,bytemuck::bytes_of(&u));
        self.list.fill(pool,gpu,scene,u.vp,u.shadow);
        if refresh{
            let mut pass=encoder.begin_render_pass(&RenderPassDescriptor{label:Some("sun"),color_attachments:&[],depth_stencil_attachment:zbuffer(&self.shadow),..Default::default()});
            pass.set_pipeline(&p.shadow);pass.set_bind_group(0,&self.frame,&[]);if !scene.g.flat()&&!(eco&&(scene.g.space()||scene.g.kind==Kind::Rooms)){self.list.draw(&mut pass,pool,true);}
        }
        {
            let mut pass=encoder.begin_render_pass(&RenderPassDescriptor{label:Some("geometry"),color_attachments:&[attachment(&self.hdr.view,true)],depth_stencil_attachment:zbuffer(&self.depth),..Default::default()});
            pass.set_pipeline(&p.world);pass.set_bind_group(0,&self.frame,&[]);pass.set_bind_group(1,&self.geom,&[]);
            self.list.draw(&mut pass,pool,false);
            pass.set_pipeline(&p.sky);pass.draw(0..3,0..1);
        }
    }
}
struct Targets{
    main:Layer,portal:Layer,bloom:[Target;3],sources:[BindGroup;3],post:BindGroup,developed:Option<(Target,BindGroup)>,sw:u32,sh:u32,
}
impl Targets{
    fn new(d:&Device,p:&Pipelines,sw:u32,sh:u32,tier:u8,eco:bool)->Self{
        let dummy=Target::new(d,1,1,HDR,"recursion stop");
        let pw=[256,384,512][tier as usize];
        let portal=Layer::new(d,p,pw,pw,512,&dummy.view);
        let main=Layer::new(d,p,sw,sh,if eco{768}else{[1024,1536,2048][tier as usize]},&portal.hdr.view);
        let developed=eco.then(||{
            let tex=Target::new(d,sw,sh,FINAL,"optics at rendering resolution");
            let bind=bindings(d,&p.sample,&[BindingResource::TextureView(&tex.view),BindingResource::Sampler(&p.linear)]);
            (tex,bind)
        });
        let bloom=[4,8,16].map(|k|Target::new(d,(sw/k).max(1),(sh/k).max(1),HDR,"bloom"));
        let sources=std::array::from_fn(|i|{
            let tex=if i==0{&main.hdr.view}else{&bloom[i-1].view};
            bindings(d,&p.sample,&[BindingResource::TextureView(tex),BindingResource::Sampler(&p.linear)])
        });
        let post=bindings(d,&p.post,&[BindingResource::TextureView(&main.hdr.view),BindingResource::Sampler(&p.linear),BindingResource::TextureView(&main.depth.view),
            BindingResource::TextureView(&bloom[0].view),BindingResource::TextureView(&bloom[1].view),BindingResource::TextureView(&bloom[2].view)]);
        Self{main,portal,bloom,sources,post,developed,sw,sh}
    }
}
pub struct Stats{pub triangles:u32,pub draws:usize,pub instances:usize,pub pool_mb:usize,pub uploaded:u64,pub resolution:(u32,u32)}
pub struct Renderer{
    pub gpu:Gpu,pipes:Pipelines,targets:Targets,arena:Arena,atlas:Texture,ui:BindGroup,ui_buffer:Buffer,
    output:Target,blit:Option<util::TextureBlitter>,pub width:u32,pub height:u32,pub tier:u8,pub scale:f32,last_tier:u8,last_portal:u64,
}
fn atlas_bind(d:&Device,p:&Pipelines,t:&Texture)->BindGroup{
    bindings(d,&p.sample,&[BindingResource::TextureView(&t.create_view(&Default::default())),BindingResource::Sampler(&p.linear)])
}
fn atlas_texture(gpu:&Gpu,w:u32,h:u32,rgba:&[u8])->Texture{
    let t=texture(&gpu.device,w,h,FINAL,TextureUsages::COPY_DST,"glyphs");
    gpu.queue.write_texture(t.as_image_copy(),rgba,TexelCopyBufferLayout{offset:0,bytes_per_row:Some(4*w),rows_per_image:Some(h)},t.size());t
}
impl Renderer{
    pub fn new(gpu:Gpu,width:u32,height:u32,format:Option<TextureFormat>)->Result<Self,String>{
        let d=&gpu.device;
        let pipes=Pipelines::new(d,&SHADERS.map(|(_,s)|s.to_owned()))?;
        let targets=Targets::new(d,&pipes,width*3/4,height*3/4,0,gpu.integrated);
        let atlas=atlas_texture(&gpu,1,1,&[255;4]);let ui=atlas_bind(d,&pipes,&atlas);
        let ui_buffer=buffer(d,"ui",4<<20,BufferUsages::VERTEX|BufferUsages::COPY_DST);
        let output=Target::new(d,width,height,FINAL,"developed");
        let blit=format.map(|f|util::TextureBlitter::new(d,f));
        Ok(Self{gpu,pipes,targets,arena:Arena::default(),atlas,ui,ui_buffer,output,blit,width,height,tier:0,scale:0.75,last_tier:0,last_portal:0})
    }
    pub fn reload_shaders(&mut self,root:&std::path::Path)->Result<(),String>{
        let code:Vec<_>=SHADERS.iter().map(|(name,embedded)|std::fs::read_to_string(root.join(format!("{name}.wgsl"))).unwrap_or_else(|_|(*embedded).into())).collect();
        let d=&self.gpu.device;let p=Pipelines::new(d,&code)?;
        self.targets=Targets::new(d,&p,self.targets.sw,self.targets.sh,self.tier,self.gpu.integrated&&self.tier==0);
        self.ui=atlas_bind(d,&p,&self.atlas);self.pipes=p;Ok(())
    }
    pub fn clear_cache(&mut self){self.arena.clear();self.last_portal=0;}
    pub fn set_atlas(&mut self,w:u32,h:u32,rgba:&[u8]){
        self.atlas=atlas_texture(&self.gpu,w,h,rgba);self.ui=atlas_bind(&self.gpu.device,&self.pipes,&self.atlas);
    }
    pub fn atlas_region(&self,x:u32,y:u32,w:u32,h:u32,rgba:&[u8]){
        let mut dst=self.atlas.as_image_copy();dst.origin=Origin3d{x,y,z:0};
        self.gpu.queue.write_texture(dst,rgba,TexelCopyBufferLayout{offset:0,bytes_per_row:Some(w*4),rows_per_image:Some(h)},Extent3d{width:w,height:h,depth_or_array_layers:1});
    }
    pub fn resize(&mut self,w:u32,h:u32){
        if w==self.width&&h==self.height{return}
        self.width=w.max(16);self.height=h.max(16);
        self.output=Target::new(&self.gpu.device,self.width,self.height,FINAL,"developed");
    }
    pub fn pixels(&self)->Result<Vec<u8>,String>{self.gpu.read(&self.output.tex)}
    pub fn photograph(&self,path:&std::path::Path)->Result<(),String>{
        image::save_buffer(path,&self.pixels()?,self.width,self.height,image::ColorType::Rgba8).map_err(|e|e.to_string())
    }
    pub fn stats(&self)->Stats{
        let list=&self.targets.main.list;
        Stats{triangles:list.triangles,draws:list.count,instances:list.instances(),pool_mb:self.arena.allocated(),uploaded:self.arena.uploaded,resolution:(self.targets.sw,self.targets.sh)}
    }
    pub fn draw(&mut self,scene:&Scene<'_>,portal:Option<&Scene<'_>>,ui:&[UiVertex],output:Option<&TextureView>){
        let d=&self.gpu.device;let p=&self.pipes;let(w,h)=(self.width,self.height);
        self.tier=self.tier.min(2);
        let eco=self.gpu.integrated&&self.tier==0;
        let budget=if eco{if scene.g.flat(){756.}else if scene.g.room(){612.}else if scene.g.kind==Kind::Urban{432.}else{522.}}else{f32::MAX};
        let scale=if scene.g.style==1{([270.,360.,480.][self.tier as usize]/h as f32).min(1.)}else{self.scale.clamp(0.4,1.).min(budget/h as f32)};
        let sw=(w as f32*scale).round().max(1.) as u32;let sh=(h as f32*scale).round().max(1.) as u32;
        if self.targets.sw!=sw||self.targets.sh!=sh||self.last_tier!=self.tier{
            self.targets=Targets::new(d,p,sw,sh,self.tier,eco);self.last_tier=self.tier;self.last_portal=0;
        }
        let targets=&mut self.targets;
        let mut enc=d.create_command_encoder(&Default::default());
        self.arena.start();
        if let Some(next)=portal{
            if self.last_portal!=next.g.id||self.arena.frame.is_multiple_of(3-self.tier as u64){
                let u=Uniform::new(next,w,h,sw,sh,self.tier,true,false,eco);
                targets.portal.render(&mut enc,p,&self.gpu,&mut self.arena,next,u,eco);self.last_portal=next.g.id;
            }
        }
        let u=Uniform::new(scene,w,h,sw,sh,self.tier,false,portal.is_some(),eco);
        targets.main.render(&mut enc,p,&self.gpu,&mut self.arena,scene,u,eco);
        for i in 0..if eco{5}else{4}{
            let (dst,pipe,bind)=if i==4{(&self.output.view,&p.resolve,&targets.developed.as_ref().unwrap().1)}
                else if i==3{(targets.developed.as_ref().map_or(&self.output.view,|a|&a.0.view),&p.dof,&targets.post)}else{(&targets.bloom[i].view,if i==0{&p.bright}else{&p.blur},&targets.sources[i])};
            let mut pass=enc.begin_render_pass(&RenderPassDescriptor{label:Some("optics"),color_attachments:&[attachment(dst,true)],..Default::default()});
            pass.set_pipeline(pipe);pass.set_bind_group(0,&targets.main.frame,&[]);pass.set_bind_group(1,bind,&[]);pass.draw(0..3,0..1);
        }
        if !ui.is_empty(){
            let bytes=bytemuck::cast_slice(ui);if bytes.len() as u64>self.ui_buffer.size(){
                self.ui_buffer=buffer(d,"ui",bytes.len().next_power_of_two() as u64,BufferUsages::VERTEX|BufferUsages::COPY_DST);
            }
            self.gpu.queue.write_buffer(&self.ui_buffer,0,bytes);
            let mut pass=enc.begin_render_pass(&RenderPassDescriptor{label:Some("interface"),color_attachments:&[attachment(&self.output.view,false)],..Default::default()});
            pass.set_pipeline(&p.ui);pass.set_bind_group(0,&self.ui,&[]);pass.set_vertex_buffer(0,self.ui_buffer.slice(..));pass.draw(0..ui.len() as u32,0..1);
        }
        if let (Some(blit),Some(dst))=(&self.blit,output){blit.copy(d,&mut enc,&self.output.view,dst);}
        self.gpu.queue.submit([enc.finish()]);
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn pcg_parity(){
        let gpu=Gpu::new(&instance(),None,false).unwrap();println!("{}",gpu.name);gpu.parity().unwrap();
        let mut r=Renderer::new(gpu,384,216,None).unwrap();
        let g=Genome::test(false);let mut live=Mesh::default();
        live.ball(vec3(0.,0.,-3.),Vec3::ONE,0xb15123,mat::WOOD,30);
        let s=Scene{g:&g,view:View::default(),draws:vec![],live:&live,lights:vec![]};
        r.draw(&s,None,&[],None);
        let p=r.pixels().unwrap();assert!(p.chunks_exact(4).any(|c|c[0]>50));
        r.photograph(&std::env::temp_dir().join("unfound_smoke.png")).unwrap();
    }
}
