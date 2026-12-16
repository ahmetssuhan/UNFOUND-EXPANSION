use wgpu::*;
use std::sync::mpsc;
use pollster::block_on;
pub struct Gpu{
    pub device:Device,pub queue:Queue,pub adapter:Adapter,pub name:String,pub integrated:bool,
}
pub fn instance()->Instance{Instance::new(InstanceDescriptor::new_without_display_handle_from_env())}
impl Gpu{
    pub fn new(instance:&Instance,surface:Option<&Surface<'_>>,low_power:bool)->Result<Self,String>{
        let power_preference=if low_power{PowerPreference::LowPower}else{PowerPreference::HighPerformance};
        let adapter=block_on(instance.request_adapter(&RequestAdapterOptions{power_preference,compatible_surface:surface,force_fallback_adapter:false,..Default::default()})).map_err(|e|e.to_string())?;
        // Older Intel Windows ICDs can fail inside vkCreateDevice. Prefer the
        // matching Direct3D adapter on those systems before opening the device.
        let info=adapter.get_info();
        let intel_vulkan=cfg!(windows)&&info.backend==Backend::Vulkan&&info.vendor==0x8086;
        let adapter=if intel_vulkan{
            block_on(instance.enumerate_adapters(Backends::DX12)).into_iter().find(|a|{
                let id=a.get_info();id.vendor==info.vendor&&id.device==info.device&&surface.is_none_or(|s|a.is_surface_supported(s))
            }).ok_or_else(||"Intel graphics requires the Direct3D 12 backend on Windows. Remove any Vulkan-only override.".to_string())?
        }else{adapter};
        let info=adapter.get_info();
        let integrated=matches!(info.device_type,DeviceType::IntegratedGpu|DeviceType::Cpu);
        let name=format!("{} / {:?}",info.name,info.backend);
        let(device,queue)=block_on(adapter.request_device(&DeviceDescriptor{label:Some("Unfound"),..Default::default()})).map_err(|e|e.to_string())?;
        Ok(Self{device,queue,adapter,name,integrated})
    }
    pub fn wait(&self){let _=self.device.poll(PollType::wait_indefinitely());}
    pub fn download(&self,b:&Buffer)->Result<Vec<u8>,String>{
        let (tx,rx)=mpsc::channel();
        b.slice(..).map_async(MapMode::Read,move |status|{let _=tx.send(status);});
        self.wait();rx.recv().map_err(|e|e.to_string())?.map_err(|e|e.to_string())?;
        let data=b.slice(..).get_mapped_range().map_err(|e|e.to_string())?.to_vec();b.unmap();Ok(data)
    }
    pub fn read(&self,tex:&Texture)->Result<Vec<u8>,String>{
        let w=tex.width();let h=tex.height();let stride=(w*4).next_multiple_of(256);
        let buffer=buffer(&self.device,"photograph",h as u64*stride as u64,BufferUsages::MAP_READ|BufferUsages::COPY_DST);
        let mut enc=self.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(tex.as_image_copy(),TexelCopyBufferInfo{buffer:&buffer,layout:TexelCopyBufferLayout{offset:0,bytes_per_row:Some(stride),rows_per_image:Some(h)}},tex.size());
        self.queue.submit([enc.finish()]);
        let bytes=self.download(&buffer)?;let mut data=Vec::with_capacity((w*h*4) as usize);
        for row in bytes.chunks_exact(stride as usize){data.extend_from_slice(&row[..w as usize*4]);}
        if matches!(tex.format(),TextureFormat::Bgra8Unorm|TextureFormat::Bgra8UnormSrgb){for p in data.chunks_exact_mut(4){p.swap(0,2)}}
        Ok(data)
    }
    pub fn parity(&self)->Result<(),String>{
        use uf_core::{gpu_hash::*,Rng};
        let dev=&self.device;
        let mut r=Rng::new(4444);
        let input:Vec<[u32;4]>=(0..10_000).map(|_|std::array::from_fn(|_|r.u32())).collect();
        let len=160000;
        let data=buffer(dev,"pcg",len,BufferUsages::STORAGE|BufferUsages::COPY_DST|BufferUsages::COPY_SRC);
        let out=buffer(dev,"parity",len,BufferUsages::COPY_DST|BufferUsages::MAP_READ);
        self.queue.write_buffer(&data,0,bytemuck::cast_slice(&input));
        let code=concat!(include_str!("../../../shaders/hash.wgsl"),"\n",include_str!("../../../shaders/parity.wgsl"));
        let shader=dev.create_shader_module(ShaderModuleDescriptor{label:Some("PCG parity"),source:ShaderSource::Wgsl(code.into())});
        let pipe=dev.create_compute_pipeline(&ComputePipelineDescriptor{label:None,layout:None,module:&shader,entry_point:Some("verify"),compilation_options:Default::default(),cache:None});
        let bind=bindings(dev,&pipe.get_bind_group_layout(0),&[data.as_entire_binding()]);
        let mut enc=dev.create_command_encoder(&Default::default());
        {
            let mut pass=enc.begin_compute_pass(&Default::default());
            pass.set_pipeline(&pipe);pass.set_bind_group(0,&bind,&[]);pass.dispatch_workgroups(157,1,1);
        }
        enc.copy_buffer_to_buffer(&data,0,&out,0,len);
        self.queue.submit([enc.finish()]);
        let result=self.download(&out)?;
        for (i,(&[x,y,z,w],bytes)) in input.iter().zip(result.chunks_exact(16)).enumerate(){
            let [a,b,c]=pcg3([x,y,z]);if bytes!=bytemuck::bytes_of(&[a,b,c,pcg(w)]){return Err(format!("hash parity at {i}"))}
        }Ok(())
    }
}

pub fn buffer(device:&Device,name:&str,size:u64,usage:BufferUsages)->Buffer{
    device.create_buffer(&BufferDescriptor{label:Some(name),size,usage,mapped_at_creation:false})
}
pub fn texture(device:&Device,w:u32,h:u32,f:TextureFormat,extra:TextureUsages,name:&str)->Texture{
    device.create_texture(&TextureDescriptor{label:Some(name),size:Extent3d{width:w,height:h,depth_or_array_layers:1},mip_level_count:1,sample_count:1,dimension:TextureDimension::D2,format:f,
        usage:TextureUsages::TEXTURE_BINDING|extra,view_formats:&[]})
}
pub fn bindings(device:&Device,layout:&BindGroupLayout,resources:&[BindingResource<'_>])->BindGroup{
    let entries:Vec<_>=resources.iter().enumerate().map(|(binding,r)|BindGroupEntry{binding:binding as u32,resource:r.clone()}).collect();
    device.create_bind_group(&BindGroupDescriptor{label:Some("pass resources"),layout,entries:&entries})
}
