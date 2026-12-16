use gen_core::*;
use uf_render::*;
fn main(){
    let gpu=Gpu::new(&instance(),None,false).unwrap();
    let mut renderer=Renderer::new(gpu,1280,720,None).unwrap();renderer.tier=2;renderer.scale=1.;
    let mut live=Mesh::default();
    for i in 0..6{
        let g=if i<4{Genome::home()}else{Catalog::default().parallel(161644)};
        let chunk=gen_interior::bedroom(&g);
        let mut state=gen_interior::RoomState::default();if i==2{state.open=1.;}
        live.clear();gen_interior::animate(&mut live,&g,&gen_interior::Layout::load(&g),&state,1.3);
        let (eye,forward)=match i{
            0=>(vec3(0.,1.45,1.94),dir(0.,-0.062)),
            1=>(vec3(0.43,1.45,1.55),dir(-0.65,-0.14)),
            2=>(vec3(0.,1.45,0.43),dir(0.,-0.078)),
            3=>(vec3(-0.49,1.45,1.12),dir(0.83,-0.26)),
            4=>(vec3(0.,1.45,-1.25),dir(3.14,0.0)),
            _=>(vec3(-0.12,1.45,1.92),dir(0.16,-0.06)),
        };
        let s=Scene{g:&g,view:View{eye,forward,fov:89.,focus:3.,aperture:0.7,..Default::default()},draws:vec![Draw{key:Key(g.id,ORIGIN,0),delta:Vec3::ZERO,mesh:&chunk.mesh}],live:&live,lights:chunk.lights};
        renderer.draw(&s,None,&[],None);renderer.photograph(&std::env::temp_dir().join(format!("room{i}.png"))).unwrap();
        println!("{} triangles",renderer.stats().triangles);
    }
}
