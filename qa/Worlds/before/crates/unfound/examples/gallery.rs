use gen_core::*;
use uf_render::*;
use uf_world::*;
use std::time::Instant;
fn main(){
    let gpu=Gpu::new(&instance(),None,false).unwrap();
    let mut renderer=Renderer::new(gpu,1280,720,None).unwrap();
    let c=Catalog::default();
    let dir_path=std::env::temp_dir().join("unfound-gallery");std::fs::create_dir_all(&dir_path).unwrap();
    renderer.scale=1.;renderer.tier=1;
    for arg in std::env::args().skip(1){
        let i:u8=arg.parse().unwrap();let t=Instant::now();
        let g=c.showcase(i,161644);
        let (p,_)=spawn(&g);
        let mut live=Mesh::default();
        let mut stream=Stream::new(g.clone());
        stream.blocking(ORIGIN,if g.volume(){3}else if g.flat()||g.kind==Kind::Rooms{1}else{5},0);
        let mut eye=p.render(ORIGIN)+vy(1.45);
        let mut forward=dir(0.,if g.space(){0.07}else if g.kind==Kind::Urban{0.135}else{0.016});
        if g.flat(){
            eye+=vec3(2.,0.41,11.);forward=Vec3::NEG_Z;
            gen_flat2d::distant(&mut live,&g,ORIGIN,eye,0.);
            gen_flat2d::figure(&mut live,p.render(ORIGIN),1.,1.,1.,1.,false,false);
        }
        let view=View{eye,forward,fov:93.,focus:13.,aperture:0.64,gate:gen_anomaly::center(&g),ortho:if g.flat(){4.9}else{0.},..Default::default()};
        let s=stream.scene(view,&live,&[]);
        let gen_time=t.elapsed().as_millis();
        renderer.draw(&s,None,&[],None);
        renderer.photograph(&dir_path.join(format!("{i}.png"))).unwrap();
        let stats=renderer.stats();
        println!("{i} {}  {} ms / {} ms   {} tris   {} MB",g.name,gen_time,t.elapsed().as_millis(),stats.triangles,stats.uploaded>>20);
    }
}
