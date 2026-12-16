use super::gpu::*;
use gen_core::*;
use wgpu::*;
use bytemuck::{Pod,Zeroable};

pub const HDR:TextureFormat=TextureFormat::Rgba16Float;
pub const DEPTH:TextureFormat=TextureFormat::Depth32Float;
pub const FINAL:TextureFormat=TextureFormat::Rgba8UnormSrgb;
pub struct Target{pub tex:Texture,pub view:TextureView}
impl Target{
    pub fn new(d:&Device,w:u32,h:u32,f:TextureFormat,label:&str)->Self{
        let tex=texture(d,w,h,f,TextureUsages::RENDER_ATTACHMENT|TextureUsages::COPY_SRC,label);
        let view=tex.create_view(&Default::default());Self{tex,view}
    }
}
pub fn attachment(view:&TextureView,clear:bool)->Option<RenderPassColorAttachment<'_>>{
    Some(RenderPassColorAttachment{view,depth_slice:None,resolve_target:None,ops:Operations{load:if clear{LoadOp::Clear(Color::BLACK)}else{LoadOp::Load},store:StoreOp::Store}})
}
pub fn zbuffer(t:&Target)->Option<RenderPassDepthStencilAttachment<'_>>{
    Some(RenderPassDepthStencilAttachment{view:&t.view,depth_ops:Some(Operations{load:LoadOp::Clear(1.),store:StoreOp::Store}),stencil_ops:None})
}
#[derive(Clone,Copy,Pod,Zeroable)]
#[repr(C)]
pub struct Uniform{
    pub vp:Mat4,pub inv:Mat4,pub shadow:Mat4,
    eye:Vec4,sun:Vec4,sky:Vec4,haze:Vec4,accent:Vec4,ambient:Vec4,params:Vec4,lens:Vec4,output:Vec4,
    origin:Vec4,gate:Vec4,options:Vec4,aperture:Vec4,
    zone:Vec4,recipe:Vec4,grading:Vec4,bubble:Vec4,
    light_pos:[Vec4;32],light_rgb:[Vec4;32],
}
fn linear(c:u32)->Vec3{rgb(c).powf(2.2)}
impl Uniform{
    pub fn new(scene:&Scene<'_>,w:u32,h:u32,sw:u32,sh:u32,tier:u8,preview:bool,has_preview:bool,economy:bool)->Self{
        let v=scene.view;let g=scene.g;let vp=v.matrix(w as f32/h as f32);
        let recipes=MaterialCatalog::global();
        let rid=v.recipe_override.unwrap_or(g.light_recipe);
        let rec=recipes.recipe(rid);
        let mut sun=g.sun();
        if v.recipe_override.is_some()||v.sun_elev_override.is_some(){
            let elev=v.sun_elev_override.unwrap_or(rec.sun_elev).to_radians();
            let azim=rec.sun_azim.to_radians();
            sun=vec3(azim.sin()*elev.cos(),elev.sin(),azim.cos()*elev.cos()).normalize_or_zero();
        }
        let radius=if g.room(){4.3}else if g.flat(){14.}else if g.kind==Kind::Rooms{26.}else{39.+tier as f32*8.};
        let center=if g.room(){-offset(ORIGIN,v.origin)}else{v.eye+v.forward*radius*0.32};
        let dist=if g.room(){16.}else{240.};
        let m=Mat4::look_to_rh(center+sun*dist,-sun,Vec3::Y);
        let mut shadow=Mat4::orthographic_rh(-radius,radius,-radius,radius,0.1,2.*dist)*m;
        let snap=if preview{256.}else if economy{384.}else{[512.,768.,1024.][tier as usize]};
        let target=shadow.w_axis*snap;
        shadow.w_axis.x+=((target.x).round()-target.x)/snap;shadow.w_axis.y+=(target.y.round()-target.y)/snap;
        let kind=match g.kind{Kind::Home=>1.,Kind::Parallel=>2.,Kind::Void=>3.,Kind::Flat=>4.,Kind::Rooms=>5.,Kind::Cave=>6.,Kind::Tower=>7.,Kind::Check=>8.,_=>0.};
        let base_int=match g.family{0=>2.7,3|8|12|19|27|35|38|47|51|53|58|63=>0.29,7=>0.78,15=>0.95,_=>1.65};
        let intensity=if v.recipe_override.is_some(){rec.lux}else{base_int};
        let wetness=if v.recipe_override.is_some(){rec.wetness}else{g.wetness.max(if g.weather==2{0.65}else{0.})};
        let sky_col=if v.recipe_override.is_some(){linear(rec.sun_rgb).lerp(linear(g.sky),0.55)}else{linear(g.sky)};
        let fog_val=if v.recipe_override.is_some(){rec.fog}else{g.fog};
        let portal_trans=if v.portal_transition>0{v.portal_transition}else{g.portal_transition};
        let mut u=Self{vp,inv:vp.inverse(),shadow,eye:v.eye.extend(v.time),sun:sun.extend(intensity),
            sky:sky_col.extend(fog_val),haze:linear(g.mist).extend(g.hue),accent:linear(g.accent).extend(g.wind),
            ambient:linear(g.leaf).extend(g.strange),params:vec4(g.family as f32,g.style as f32,kind,g.weather as f32),
            lens:vec4(v.focus,v.aperture,v.exposure*if v.recipe_override.is_some(){rec.bias}else{1.},v.passage),
            output:vec4(w as f32,h as f32,sw as f32,sh as f32),
            origin:vec4((v.origin[0].rem_euclid(512)*32) as f32,(v.origin[1].rem_euclid(512)*32) as f32,(v.origin[2].rem_euclid(512)*32) as f32,v.grain),
            gate:v.gate.extend(if has_preview{v.gate_on}else{0.}),
            aperture:vec4(g.gate_yaw().cos(),g.gate_yaw().sin(),g.hue,g.motif as f32),
            options:vec4(if economy{-1.}else{tier as f32},v.calm as u8 as f32,v.vision as f32,0.),
            zone:vec4(g.secondary_styles[0] as f32,g.secondary_styles[1] as f32,g.zone_scale,g.style_transition as f32),
            recipe:vec4(rid as f32,wetness,portal_trans as f32,v.style_debug as u8 as f32),
            grading:vec4(rec.bias,if g.kind==Kind::Tower{0.02}else{0.008},rec.purkinje,v.anomaly_fx as f32),
            bubble:Vec4::from_array(v.style_bubble),
            light_pos:[Vec4::ZERO;32],light_rgb:[Vec4::ZERO;32]};
        let max_lights=if economy{12}else if tier==0{24}else{32};
        for(i,l) in scene.lights.iter().take(max_lights).enumerate(){
            u.light_pos[i]=l.pos.extend(l.radius);u.light_rgb[i]=linear(l.color).extend(l.power);u.options.w+=1.;
        }u
    }
}

fn layout(d:&Device,types:&[BindingType])->BindGroupLayout{
    let entries:Vec<_>=types.iter().enumerate().map(|(i,ty)|BindGroupLayoutEntry{binding:i as u32,visibility:ShaderStages::VERTEX_FRAGMENT,ty:*ty,count:None}).collect();
    d.create_bind_group_layout(&BindGroupLayoutDescriptor{label:None,entries:&entries})
}
pub struct Pipelines{
    pub globals:BindGroupLayout,pub geom:BindGroupLayout,pub post:BindGroupLayout,pub sample:BindGroupLayout,
    pub shadow:RenderPipeline,pub sky:RenderPipeline,pub world:RenderPipeline,pub dof:RenderPipeline,
    pub resolve:RenderPipeline,pub bright:RenderPipeline,pub blur:RenderPipeline,pub ui:RenderPipeline,pub linear:Sampler,pub compare:Sampler,
}
const VERT:[VertexAttribute;3]=vertex_attr_array![0=>Float32x3,1=>Snorm8x4,2=>Uint8x4];
const INST:[VertexAttribute;1]=vertex_attr_array![3=>Float32x4];
const UI:[VertexAttribute;3]=vertex_attr_array![0=>Float32x2,1=>Float32x2,2=>Unorm8x4];
fn build(d:&Device,source:&ShaderModule,name:&str,vs:&str,fs:Option<&str>,groups:&[&BindGroupLayout],format:TextureFormat,depth:bool)->RenderPipeline{
    let layout=d.create_pipeline_layout(&PipelineLayoutDescriptor{label:Some(name),bind_group_layouts:&groups.iter().map(|l|Some(*l)).collect::<Vec<_>>(),immediate_size:0});
    let geom=[VertexBufferLayout{array_stride:20,step_mode:VertexStepMode::Vertex,attributes:&VERT},
        VertexBufferLayout{array_stride:16,step_mode:VertexStepMode::Instance,attributes:&INST}];
    let gui=[VertexBufferLayout{array_stride:20,step_mode:VertexStepMode::Vertex,attributes:&UI}];
    let buffers:&[VertexBufferLayout<'_>]=match vs{"full"=>&[],"gui"=>&gui,_=>&geom};
    let targets=[Some(ColorTargetState{format,blend:(vs=="gui").then_some(BlendState::ALPHA_BLENDING),write_mask:ColorWrites::ALL})];
    d.create_render_pipeline(&RenderPipelineDescriptor{
        label:Some(name),layout:Some(&layout),
        vertex:VertexState{module:source,entry_point:Some(vs),compilation_options:Default::default(),buffers:&buffers.iter().cloned().map(Some).collect::<Vec<_>>()},
        primitive:PrimitiveState::default(),
        depth_stencil:depth.then_some(DepthStencilState{format:DEPTH,depth_write_enabled:Some(vs!="full"),depth_compare:Some(CompareFunction::LessEqual),stencil:Default::default(),
            bias:if fs.is_none(){DepthBiasState{constant:2,slope_scale:1.65,clamp:0.}}else{Default::default()}}),
        multisample:Default::default(),
        fragment:fs.map(|f|FragmentState{module:source,entry_point:Some(f),compilation_options:Default::default(),targets:&targets}),
        multiview_mask:None,cache:None,
    })
}
pub const SHADERS:[(&str,&str);6]=[
    ("hash",include_str!("../../../shaders/hash.wgsl")),("common",include_str!("../../../shaders/common.wgsl")),
    ("sky",include_str!("../../../shaders/sky.wgsl")),("world",include_str!("../../../shaders/world.wgsl")),
    ("post",include_str!("../../../shaders/post.wgsl")),("ui",include_str!("../../../shaders/ui.wgsl")),
];
impl Pipelines{
    pub fn new(d:&Device,code:&[String])->Result<Self,String>{
        let guard=d.push_error_scope(ErrorFilter::Validation);
        let tex=BindingType::Texture{sample_type:TextureSampleType::Float{filterable:true},view_dimension:TextureViewDimension::D2,multisampled:false};
        let depth=BindingType::Texture{sample_type:TextureSampleType::Depth,view_dimension:TextureViewDimension::D2,multisampled:false};
        let sampler=BindingType::Sampler(SamplerBindingType::Filtering);
        let globals=layout(d,&[BindingType::Buffer{ty:BufferBindingType::Uniform,has_dynamic_offset:false,min_binding_size:None}]);
        let geom=layout(d,&[depth,BindingType::Sampler(SamplerBindingType::Comparison),tex,sampler]);
        let post=layout(d,&[tex,sampler,depth,tex,tex,tex]);
        let sample=layout(d,&[tex,sampler]);
        let module=|name,idx:&[usize]|d.create_shader_module(ShaderModuleDescriptor{label:Some(name),source:ShaderSource::Wgsl(idx.iter().map(|&i|code[i].as_str()).collect::<Vec<_>>().join("\n").into())});
        let worldcode=module("world",&[0,1,2,3]);let fx=module("optics",&[0,1,4]);let uicode=module("ui",&[5]);
        let shadow=build(d,&worldcode,"sun","vs_shadow",None,&[&globals],HDR,true);
        let sky=build(d,&worldcode,"sky","full",Some("sky_frag"),&[&globals],HDR,true);
        let world=build(d,&worldcode,"geometry","vs",Some("shade"),&[&globals,&geom],HDR,true);
        let dof=build(d,&fx,"lens","full",Some("lens"),&[&globals,&post],FINAL,false);
        let resolve=build(d,&fx,"upscale","full",Some("resolve"),&[&globals,&sample],FINAL,false);
        let bright=build(d,&fx,"bloom extract","full",Some("bright"),&[&globals,&sample],HDR,false);
        let blur=build(d,&fx,"bloom blur","full",Some("blur"),&[&globals,&sample],HDR,false);
        let ui=build(d,&uicode,"interface","gui",Some("letter"),&[&sample],FINAL,false);
        let linear=d.create_sampler(&SamplerDescriptor{mag_filter:FilterMode::Linear,min_filter:FilterMode::Linear,..Default::default()});
        let compare=d.create_sampler(&SamplerDescriptor{mag_filter:FilterMode::Linear,min_filter:FilterMode::Linear,compare:Some(CompareFunction::LessEqual),..Default::default()});
        if let Some(error)=pollster::block_on(guard.pop()){return Err(error.to_string())}
        Ok(Self{globals,geom,post,sample,shadow,sky,world,dof,resolve,bright,blur,ui,linear,compare})
    }
}
