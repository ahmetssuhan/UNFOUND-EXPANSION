#![forbid(unsafe_code)]
use gen_core::*;
use gen_terrain::height;
use mat::*;
mod details;
mod landscape;
use details::*;
pub const GEN_VERSION:u32=1;

fn base(ctx:&Context<'_>,x:f32,z:f32)->Vec3{vec3(x,height(ctx.g,ctx.c,x,z),z)}
fn sides(ctx:&Context<'_>)->u32{[9,6,5,4][ctx.lod as usize]}
fn leaf_colors(g:&Genome)->[u32;5]{
    let l=g.leaf;match g.family{
        1=>[tint(l,1.19),0x45cd74,0x98dc31,0x0a906b,0xff9c44],
        2=>[0x3b9272,l,0x8ec768,0xb4da73,0xe99dd5],
        16=>[0x9b3621,0xe47624,0xffc42e,0xc34a1c,0xebac31],
        33=>[l,0xf2cc92,0xee9272,0xb43638,0x742e40],
        50=>[0x287e48,0x3ca65e,0x0d654c,0x279456,0x78c844],
        64=>[0xa6bd46,0xa5d646,0x83b545,0xfc909e,l],
        _=>[l,tint(l,1.22),tint(l,0.76),blend(l,g.accent,0.28),blend(l,g.earth,0.4)]
    }
}
pub fn generate(ctx:&Context<'_>,o:&mut Chunk){
    let g=ctx.g;let f=g.family;
    if matches!(g.kind,Kind::Dune){landscape::generate(ctx,o);}
    if f==12{cavern(ctx,o);}
    if matches!(g.kind,Kind::Grove|Kind::Pixel|Kind::Cave){
        let mut r=ctx.rng(Label::Flora);
        let pixel=g.kind==Kind::Pixel;let lod=ctx.lod;
        let n=match f{1=>8,2=>9,10=>4,12=>10,14=>5,15=>8,16=>13,20=>2,21=>14,33=>5,42=>4,48=>5,50=>16,61=>2,64=>3,_=>6};
        // M-21. Stratified candidates, stable at all detail levels.
        let n=(n as f32*g.density).round()as u32;
        let mut accepted=Vec::<(Vec3,f32)>::new();
        for j in 0..n*3{
            if accepted.len()>=n as usize{break}
            let x=r.range(1.5,30.5);let z=r.range(1.5,30.5);let p=base(ctx,x,z);
            let giant=!ctx.has_portal()&&((j==0&&ctx.c[0].rem_euclid(3)==0&&ctx.c[2].rem_euclid(3)==0)||r.index(30)==0);
            let radius=if giant{6.5}else{1.12};
            if !ctx.clear(p,radius+1.5)||accepted.iter().any(|(a,b)|p.distance_squared(*a)<(b+radius+1.35).powi(2)){continue}
            if matches!(f,10|61)&&p.y< -0.54{continue}
            accepted.push((p,radius));
            let mut local=Rng::new(child(ctx.seed,Label::Flora,j as u64));
            let h=local.range(5.4,13.5)*g.scale.sqrt();
            let h=if giant{local.range(69.,122.)}else{h};
            match f{
                12|21=>fungus(ctx,o,&mut local,p,h*0.84),
                15=>coral(ctx,o,&mut local,p,h),
                48=>cell(ctx,o,&mut local,p,h),
                64 if !giant=>sunflower(o,p,h*0.79,&mut local,g.accent,lod),
                _ if pixel=>pixel_tree(ctx,o,&mut local,p,h,giant),
                _=>tree(ctx,o,&mut local,p,h,giant),
            }
        }
        if ctx.has_portal()&&lod<=1{
            // A pair of trunks and stepped roots frame the first vista but keep the route open.
            for s in [-1.,1.]{
                let z=if s<0.{11.3+g.hue*4.1}else{18.8-g.hue*4.};
                let p=base(ctx,g.trail_axis(z)+s*(6.4+g.scale*0.56),z);
                let mut local=Rng::new(ctx.seed^if s<0.{512}else{712});
                if f==1{pixel_tree(ctx,o,&mut local,p,21.,false);}
                if matches!(f,2|16|50){tree(ctx,o,&mut local,p,17.,false);}
                if f==2{crystals(ctx,o,p+vec3(-s*2.43,0.,2.6),1.22,&mut local);}
            }
        }
        if f==2||f==16||f==50{
            if r.chance(0.46)||ctx.has_portal(){ruin(ctx,o,&mut r);}
            if r.chance(0.56)||ctx.has_portal(){island(ctx,o,&mut r,false);}
        }
        if pixel&&(r.chance(0.37)||ctx.has_portal()){island(ctx,o,&mut r,true);}
        if f==10{marsh(ctx,o,&mut r);}
        if f==20{colossus(ctx,o,&mut r);}
        if f==14{frozen(ctx,o,&mut r);}
        if f==15{reef(ctx,o,&mut r);}
        if lod<=1{undergrowth(ctx,o);}
    }
}
fn crown(m:&mut Mesh,r:&mut Rng,p:Vec3,k:f32,c:u32,lod:u8){
    let radius=vec3(k,k*r.range(0.39,0.64),k*r.range(0.78,1.04));
    if lod>=2{
        m.ball(p,radius,c,LEAF,5);return
    }
    let start=m.index();m.ball(p,radius,c,LEAF,if lod==0{9}else{7});
    for v in &mut m.v[start as usize..]{
        let local=Vec3::from(v.p)-p;
        let rnd=hash3(0xaf,(local.x*2.).round()as i64,(local.y*2.).round()as i64,(local.z*2.).round()as i64);
        let shade=1.+local.y/k*0.34+signed(rnd)*0.137;
        v.p=(p+local*(1.+0.19*signed(rnd))).to_array();
        let q=tint(c,shade);v.color=[(q>>16) as u8,(q>>8) as u8,q as u8,LEAF];
    }
    for _ in 0..if lod==0{7}else{2}{
        let n=r.sphere();let size=r.range(0.13,0.38)*k;
        let a=p+radius*n*0.91;
        m.ball(a,vec3(size,size*0.67,size),tint(c,0.87+n.y*0.22+r.range(-0.067,0.19)),LEAF,5);
    }
}
/// M-25 / M-27. Whorls share a tapered parent. Root flares use a quadratic curve.
fn tree(ctx:&Context<'_>,o:&mut Chunk,r:&mut Rng,p:Vec3,h:f32,giant:bool){
    let g=ctx.g;let lod=ctx.lod;let n=sides(ctx);
    let bark=if g.family==33{0xe1c79f}else{r.pick(&[0x533e36,0x473735,0x654632,0x463a38])};
    let radius=(h*if giant{0.058}else{0.051}).max(0.24);
    let leaves=leaf_colors(g);let hue=if g.family==2&&r.index(6)==0{leaves[4]}else{r.pick(&leaves[..4])};
    let base=p-vy(radius*0.87+0.32);let bend=r.disc()*h*0.072;
    let mid=p+vec3(bend.x,h*0.41,bend.y);let top=mid+vec3(bend.y,h*0.396,-bend.x);
    o.wall(p+vy(h*0.29),vec3(radius*1.72,h*0.67,radius*1.72));
    let m=&mut o.mesh;
    m.tube(base,mid,radius*1.46,radius*0.73,bark,BARK,n);
    m.tube(mid,top,radius*0.775,radius*0.33,tint(bark,1.14),BARK,n);
    if lod==0||giant&&lod==1{
        for j in 0..if giant{8}else{5}{
            let v=polar(j as f32*2.4+r.range(-0.22,0.22),1.);
            let k=(radius*r.range(2.41,4.39)).min(if giant{8.4}else{3.4});
            let a=p+vy(radius*2.21);let b=p+v*k;
            let b=vec3(b.x,height(g,ctx.c,b.x,b.z)-0.24,b.z);
            let q=p+v*k*0.52+vy(radius*0.526);
            m.tube(a,q,radius*0.53,radius*0.42,bark,BARK,6);m.tube(q,b,radius*0.41,0.044,bark,BARK,6);
            m.tube(q+vy(radius*0.31),b+vy(0.053),radius*0.173,0.02,0x528244,LEAF,5);
        }
    }
    let count=if lod>=2{2}else{r.index(3)+4};
    for i in 0..count{
        let t=i as f32/count as f32;
        let p0=mid.lerp(top,t*0.98);
        let u=polar(i as f32*2.399+ctx.g.hue*TAU,h*r.range(0.155,0.277)*(1.-0.32*t));
        let a=p0+u*0.62+vy(h*0.06);
        let b=p0+u+vy(h*r.range(0.107,0.256));
        if lod<2{
            m.tube(p0,a,radius*(0.46-t*0.15),radius*0.21,bark,BARK,6);
            m.tube(a,b,radius*0.23,radius*0.09,bark,BARK,5);
        }else{m.tube(p0,b,radius*0.46,radius*0.11,bark,BARK,4);}
        let c=tint(hue,r.range(0.76,1.27));let k=h*r.range(0.14,0.221);
        crown(m,r,b,k,c,lod);
        if lod==0&&r.chance(0.77){
            for _ in 0..if g.family==50{8}else{3}{
                let p=b+polar(r.f()*TAU,k*0.73);
                let end=p-vy(r.range(0.6,3.7).min(h*0.39));
                m.rod(p,end,0.018,0x456041,BARK,4);
                if r.chance(0.58){m.ball(end,vec3(0.069,0.13,0.069),if g.family==2{0xffba56}else{g.accent},EMIT,6);}
                for i in 1..6{
                    let a=p.lerp(end,i as f32/6.);let v=polar(i as f32*2.18,0.14);
                    m.tri(a,a+v,a+v*0.57-vy(0.146),tint(hue,1.23),LEAF);
                }
            }
        }
    }
    crown(m,r,top+vy(h*0.136),h*0.24,tint(hue,1.18),lod);
}
fn pixel_tree(ctx:&Context<'_>,o:&mut Chunk,r:&mut Rng,p:Vec3,h:f32,giant:bool){
    let h=h.round();let radius=if giant{(h*0.071).round().min(7.)}else{(h*0.062*2.).round()*0.5};
    let p=base(ctx,p.x.floor(),p.z.floor());
    o.wall(p+vy(h*0.39),vec3(radius*1.94,h*0.84,radius*1.94));
    let m=&mut o.mesh;let wood=r.pick(&[0x85422e,0x643732,0x71452a,0x593735]);
    let leaf=r.pick(&leaf_colors(ctx.g));let lod=ctx.lod;
    let top=p+vy(h*0.79);
    m.block(p+vy(h*0.395-0.61),vec3(radius*2.,h*0.79+1.23,radius*2.),wood,PIXEL);
    if lod<2{
        for j in 0..4{
            let side=polar(j as f32*HALF_PI,radius*0.87);
            m.block(p+side+vy(h*0.26),vec3(radius,h*0.57,radius),tint(wood,1.26),PIXEL);
            let x=side.normalize_or_zero();
            for k in 0..3{let w=1.-k as f32*0.28;
                let q=p+x*radius*(1.18+k as f32*0.65);
                let floor=height(ctx.g,ctx.c,q.x,q.z)-0.37;
                let top=(p.y+radius*(w*1.79)).max(floor+0.49);
                m.block(vec3(q.x,(floor+top)*0.5,q.z),vec3(radius*0.85,top-floor,radius*0.85),wood,PIXEL);}
        }
    }
    for j in 0..if lod>=2{1}else{5}{
        let b=if j==0{top}else{top+polar(j as f32*HALF_PI,h*0.174).round()-vy((r.range(0.05,0.284)*h).round())};
        if j>0{
            let k=vec3(top.x,b.y-radius*0.5,top.z);
            m.block((k+b)*0.5,(k-b).abs()+Vec3::splat(radius*0.69),wood,PIXEL);
        }
        let size=((h*if j==0{0.229}else{0.147})*2.).round()*0.5;
        for layer in 0..if lod>=2{2}else{4}{
            let t=layer as f32;
            let w=(size*(1.-(t-1.).abs()*0.21)*2.).round()*0.5;
            let c=tint(leaf,0.69+t*0.216);
            m.block(b+vy((t-0.51)*size*0.394),vec3(2.*w,size*0.402,1.54*w),c,PIXEL);
            if lod<2{m.block(b+vy((t-0.51)*size*0.394),vec3(1.29*w,size*0.416,1.99*w),tint(c,1.086),PIXEL);}
        }
        if lod==0{
            for k in 0..10{
                let a=polar(k as f32*2.4,size*0.93);let b=b+(a*2.).round()*0.5;
                m.block(b+vy(r.range(-0.49,0.749)*size),Vec3::splat((size*0.9).round().max(1.)*0.5),tint(leaf,r.range(0.77,1.27)),PIXEL);
                if r.chance(0.27){
                    let length=r.range(0.6,2.4);m.block(b-vy(length*0.5),vec3(0.13,length,0.13),0x438e41,PIXEL);
                    m.block(b-vy(length),Vec3::splat(0.247),0xffdb4b,EMIT);
                }
            }
        }
    }
}
