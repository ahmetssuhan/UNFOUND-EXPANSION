#![forbid(unsafe_code)]
use gen_core::*;
use mat::*;
pub mod caves;
pub mod earth_nature;
pub const GEN_VERSION:u32=1;
/// M-15..16. Smooth value noise on an integer lattice with f64 fractional coordinates.
/// The cell and its fraction are kept separate until interpolation.
pub fn noise(seed:u64,x:f64,z:f64)->f32{
    let i=x.floor() as i64;let j=z.floor() as i64;
    let a=ease((x-i as f64) as f32);let b=ease((z-j as f64) as f32);
    let u=signed(hash2(seed,i,j));let v=signed(hash2(seed,i+1,j));let w=signed(hash2(seed,i,j+1));let t=signed(hash2(seed,i+1,j+1));
    (u+(v-u)*a)*(1.-b)+(w+(t-w)*a)*b
}
fn field(g:&Genome,x:f64,z:f64)->f32{
    let s=child(g.id,Label::Terrain,0);
    let dx=noise(s^71,x/87.,z/87.) as f64*11.;let dz=noise(s^13,x/92.,z/92.) as f64*9.;
    let a=noise(s,(x+dx)/135.,(z+dz)/135.);
    let b=noise(s^2,(x+dx)/43.,(z+dz)/43.);
    let c=noise(s^3,x/13.,z/13.);
    let d=noise(s^4,x/5.,z/5.);

    let base=a*6.4+b*2.6+c*0.74+d*0.17;
    let mut h=match g.family{
        11|34|44|55|157|169=>{let wind=(x*0.24+z*0.11+dx*0.44) as f32;base*0.67+wind.sin()*0.72+(wind*0.5).cos()*0.82}
        10|12|61|59|154|167=>base*0.38-0.29,
        17|35|38|47|49=>0.,
        13|40|43|53=>base*0.28,
        22|29|36|58|153|155|156|159|162|165|168=>base*1.36+(a*0.7+b*0.3).abs()*4.,
        51=>base*0.26,
        _=>base,
    };
    // MX-31 Hybrid World (X28): spatially blend secondary family terrain along Voronoi/sigmoid seam
    if g.hybrid_family>0{
        let warp=noise(s^0x5EA3,x/96.,z/96.)*24.0;
        let seam=((x as f32*0.021+z as f32*0.017+warp*0.03).sin()+1.0)*0.5;
        let blend_w=ease((seam-0.35)/0.30);
        let alt_h=base*(if g.hybrid_family%3==0{1.42}else if g.hybrid_family%3==1{0.42}else{0.9})+noise(g.id^(g.hybrid_family as u64),x/27.,z/27.)*2.4;
        h=h*(1.0-blend_w)+alt_h*blend_w;
    }
    let u=(x+48.).rem_euclid(128.)as f32-48.;
    let v=(z+48.).rem_euclid(128.)as f32-48.;
    h*smooth(1.69,15.,g.trail_distance(u,v))* (0.46+0.54*smooth(12.,29.,(u-16.).abs().max((v-16.).abs())))
}
/// Ground is evaluated from exactly the same coordinates for terrain, physics and props.
pub fn height(g:&Genome,c:Coord,x:f32,z:f32)->f32{
    let x=c[0] as f64*32.+x as f64;let z=c[2] as f64*32.+z as f64;
    match g.kind{
        Kind::Pixel=>(field(g,x.floor()+0.5,z.floor()+0.5)*4.).round()*0.25,
        Kind::Test|Kind::Grove|Kind::Dune|Kind::Cave=>field(g,x,z),
        Kind::Flat=>{let step=x.floor();let t=smooth(0.,15.,((step-16.+64.).rem_euclid(128.)-64.).abs() as f32-14.);
            (noise(g.id,step/12.,0.)*4.).round()*0.25*t}
        Kind::Void|Kind::Tower=>-1e6,
        _=>0.,
    }
}
pub fn normal(g:&Genome,c:Coord,x:f32,z:f32)->Vec3{
    vec3(height(g,c,x-0.5,z)-height(g,c,x+0.5,z),1.,height(g,c,x,z-0.5)-height(g,c,x,z+0.5)).normalize()
}
fn color(ctx:&Context<'_>,x:f32,z:f32,h:f32)->u32{
    let g=ctx.g;
    let wx=ctx.c[0] as f64*32.+x as f64;let wz=ctx.c[2] as f64*32.+z as f64;
    let k=noise(ctx.g.id^439,wx/5.,wz/5.);
    let b=noise(ctx.g.id^324,wx/25.,wz/25.);
    let mut c=blend(g.earth,g.leaf,(0.23+0.19*b+0.16*k).clamp(0.,1.));
    if ctx.has_portal()&&matches!(g.kind,Kind::Grove|Kind::Pixel){
        let path=g.trail_distance(x+k*0.81+(z*0.48+g.hue*12.).sin()*0.491,z);
        c=blend(c,if g.family==61{0xe8d49b}else{0xc9a36c},0.79*smooth(1.78,0.42,path));
    }
    if let Some(level)=g.water(){c=blend(c,if g.family==18{0x281422}else{0x9f996a},smooth(level+0.51,level,h));}
    tint(c,1.+0.11*k+0.10*b)
}
pub fn generate(ctx:&Context<'_>,out:&mut Chunk){
    let g=ctx.g;let mesh=&mut out.mesh;
    if g.kind==Kind::Check{
        mesh.face(vec3(16.,0.,16.),vz(16.),vx(16.),if (ctx.c[0]^ctx.c[2])&1==0{0x43897d}else{0x4664b1},RAW);
        return
    }
    let step=[1,2,4,8][ctx.lod.min(3) as usize];let side=32/step;
    if g.kind==Kind::Pixel&&ctx.lod<=1{
        pixel(ctx,mesh);
    }else{
        let first=mesh.index();
        for i in 0..=side{for j in 0..=side{
            let x=(j*step) as f32;let z=(i*step) as f32;let y=height(g,ctx.c,x,z);
            let p=vec3(x,y,z);let col=color(ctx,x,z,y);
            let n=if ctx.lod<=1{normal(g,ctx.c,x,z)}else{Vec3::Y};
            mesh.v.push(Vertex::new(p,n,col,if matches!(g.kind,Kind::Grove|Kind::Test){GROUND}else{ROCK}));
            if i>0&&j>0{
                let a=first+(i-1)*(side+1)+j-1;let b=a+side+1;
                mesh.i.extend([a,b,a+1,a+1,b,b+1]);
            }
        }}
        // Skirts absorb LOD differences. Edges at the same level share identical field samples.
        for i in 0..side{
            for (a,b) in [(i,i+1),(i*(side+1),(i+1)*(side+1)),(side*(side+1)+i,side*(side+1)+i+1),(side+i*(side+1),side+(i+1)*(side+1))]{
                let a=Vec3::from(mesh.v[(first+a)as usize].p);let b=Vec3::from(mesh.v[(first+b)as usize].p);
                mesh.quad([a,b,b-vy(4.),a-vy(4.)],g.earth,ROCK);
            }
        }
    }
    if let Some(level)=g.water(){
        let count=if ctx.lod==0{12}else{2};let r=16./count as f32;
        let col=match g.family{18=>0xff611f,61=>0x24bad5,59=>0x295565,10=>0x42546e,17=>0x93bad7,_=>0x29969a};
        for i in 0..count{for j in 0..count{
            mesh.face(vec3((i as f32*2.+1.)*r,level,(j as f32*2.+1.)*r),vz(r),vx(r),col,WATER);
        }}
    }
    caves::generate(ctx,out);
    earth_nature::dress_landforms(ctx,out);
}
fn pixel(ctx:&Context<'_>,m:&mut Mesh){
    // M-52. Sample a halo once and emit only exposed sides, merging equal runs.
    let mut h=[[0.;34];34];
    for (z,row) in h.iter_mut().enumerate(){for(x,v)in row.iter_mut().enumerate(){
        *v=height(ctx.g,ctx.c,x as f32-1.,z as f32-1.);
    }}
    for z in 1..=32{
        let mut x=1;
        while x<=32{
            let y=h[z][x];let mut span=1;
            while x+span<=32&&h[z][x+span]==y&&span<4{span+=1;}
            let p=vec3(x as f32-1.+span as f32*0.5,y,z as f32-0.5);
            let c=color(ctx,p.x,p.z,y);
            m.face(p,vz(0.5),vx(span as f32*0.5),c,PIXEL);
            for k in x..x+span{
                let center=vec3(k as f32-0.5,y,z as f32-0.5);
                for (dy,ax,side) in [(h[z][k-1],-vx(0.5),vz(0.5)),(h[z][k+1],vx(0.5),vz(0.5)),(h[z-1][k],-vz(0.5),vx(0.5)),(h[z+1][k],vz(0.5),vx(0.5))]{
                    if dy<y{let d=(y-dy)*0.5;m.face(center+ax-vy(d),side,vy(d),tint(c,0.73),PIXEL);}
                }
            }x+=span;
        }
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn seams(){for f in [1,2,11,19]{
        let g=Catalog::default().showcase(f,1);for x in [-1_562_500,-1,0,1,99999]{
            for i in 0..=64{let z=i as f32*0.5;assert_eq!(height(&g,[x,0,-8],32.,z),height(&g,[x+1,0,-8],0.,z));}
        }
    }}
    #[test]fn corridor(){let c=Catalog::default();for f in 1..=64{let g=c.showcase(f,42);
        if matches!(g.kind,Kind::Grove|Kind::Dune|Kind::Pixel|Kind::Cave){for z in (g.gate().z as usize)..29{assert_eq!(height(&g,ORIGIN,g.trail_axis(z as f32),z as f32),0.);}}
    }}
}
