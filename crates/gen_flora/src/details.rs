use super::*;
pub fn undergrowth(ctx:&Context<'_>,o:&mut Chunk){
    let mut r=ctx.rng(Label::Props);let g=ctx.g;let lod=ctx.lod;let pixel=g.kind==Kind::Pixel;
    let colors=leaf_colors(g);
    let flowers=match g.family{
        1=>[0xff3b64,0xffb317,0xf07edc,0x97e0ff,0xf7ffe5],
        2=>[0x6df7e5,0xffbc57,0x84cff8,0xff86be,0xfff8c0],
        16=>[0xc35538,0xfda52e,0xff733b,0xff454d,0xf9d071],
        12=>[0x4488ff,0x91efff,0xca38ef,0x45ffdc,0x33ffa2],
        _=>[g.accent,0xffaf31,0xf196ab,0xdaabff,0xffe9ce],
    };
    let mut count=if lod==0{if pixel{730}else{2260}}else{156};
    if g.family==50{count+=540;}
    let m=&mut o.mesh;
    for _ in 0..(count as f32*g.density)as usize{
        let p=base(ctx,r.f()*32.,r.f()*32.);
        if !ctx.clear(p,-1.05)&&r.chance(0.94){continue}
        let tall=if matches!(g.family,10|15|64){1.84}else{1.};
        let h=r.range(0.084,0.386)*tall;let width=r.range(0.018,0.054)*tall;
        let col=blend(r.pick(&colors),g.earth,0.36);
        let flower=r.index(10)==0||matches!(g.family,64|2|1|12)&&r.index(9)<2;
        if pixel{
            let a=p+vy(h*0.51);m.block(a,vec3(0.067,h,0.067),col,PIXEL);
            if flower{
                let shape=r.pick(&flowers);let q=p+vy(h);
                m.block(q,vec3(0.237,0.071,0.088),shape,PIXEL);m.block(q,vec3(0.082,0.087,0.228),shape,PIXEL);
                m.block(q+vy(0.06),Vec3::splat(0.092),0xffce34,SOFT);
            }
        }else{
            let angle=r.f()*TAU;
            for i in 0..if lod==0{4}else{2}{
                let ax=polar(angle+1.831*i as f32,width);
                let v=ax.cross(Vec3::Y);let low=p-vy(0.071)+v;
                let top=p+vy(h*r.range(0.66,1.12))+v*r.range(2.1,4.4)+vx(0.047);
                let n=vec3(ax.x,0.5,ax.z).normalize();
                let k=m.index();
                let c=tint(col,1.33);
                m.v.extend([Vertex::new(low-ax,n,tint(col,0.57),GRASS),Vertex::new(low+ax,n,col,GRASS),Vertex::new(top,n,c,GRASS)]);
                m.i.extend([k,k+1,k+2]);
            }
            if flower{
                let top=p+vy(h+0.064);
                let c=r.pick(&flowers);
                let mat=if matches!(g.family,2|10|12|15|21|48){SOFT}else{PETAL};
                let w=if g.family==64{0.137}else{0.074};
                m.beam(p-vy(0.064),top,0.012,0.01,col,RAW);
                for i in 0..5{
                    let a=polar(i as f32*TAU/5.,w);let b=a.cross(Vec3::Y)*0.56;
                    m.quad([top,top+a*0.6+b+vy(0.017),top+a+vy(0.026),top+a*0.6-b+vy(0.017)],c,mat);
                }
                m.crystal(top+vy(0.019),Vec3::splat(w*0.37),0xffcf52,EMIT);
            }
        }
    }
    if lod==0{
        for _ in 0..66{
            let p=base(ctx,r.f()*32.,r.f()*32.);
            if !ctx.clear(p,0.35){continue}
            let c=r.pick(&colors);let size=r.range(0.18,0.793);
            if r.chance(0.5){
                if pixel{m.block(p+vy(size*0.31),vec3(size,size*0.72,size),c,PIXEL);}
                else{
                    for i in 0..11{
                        let v=polar(i as f32*TAU/11.,size);let side=v.cross(Vec3::Y);
                        let b=p+v*0.69+vy(size*r.range(0.56,1.21));
                        let d=p+v+vy(size*0.54);
                        for s in [-1.,1.]{m.quad([p,b+side*0.18*s,d,b],tint(c,1.+s*0.13),LEAF);}
                    }
                }
            }else if !pixel{
                m.ellipsoid(p,vec3(size,0.43*size,0.67*size),r.rotation(),0x7f8579,ROCK,7);
            }
        }
    }
}
pub fn crystals(ctx:&Context<'_>,o:&mut Chunk,p:Vec3,k:f32,r:&mut Rng){
    let p=base(ctx,p.x,p.z);let col=ctx.g.accent;
    for i in 0..7{
        let a=polar(i as f32*2.4,0.45);
        let p=p+a*k*r.f()-vy(0.071);
        let q=p+(a*0.94+vy(r.range(0.46,2.07)))*k;
        let apex=q+(q-p)*0.32;
        let radius=r.range(0.072,0.17)*k;let c=if i%2==0{col}else{0x68dfff};
        o.mesh.tube(p,q,radius*0.8,radius,c,CRYSTAL,6);
        o.mesh.tube(q,apex,radius,0.,tint(c,1.28),EMIT,6);
    }
    o.light(p+vy(k),col,2.64,3.64);
}
pub fn island(ctx:&Context<'_>,o:&mut Chunk,r:&mut Rng,pixel:bool){
    let p=vec3(r.f()*32.,r.range(14.,42.),r.f()*32.);
    let size=r.range(2.1,6.5);let g=ctx.g;
    if pixel{
        for i in 0..5{let k=size*(1.-i as f32*0.159);
            o.mesh.block(p-vy(i as f32*size*0.303),vec3(k*2.,size*0.316,k*1.61),if i==0{g.earth}else{0x77442e},PIXEL);}
    }else{
        o.mesh.tube(p-vy(size*1.42),p,0.042,size,0x646363,ROCK,8);
        o.mesh.tube(p,p+vy(0.66),size*1.01,size*0.93,g.earth,LEAF,9);
        if ctx.lod<2{for i in 0..19{
            let q=p+polar(i as f32*2.4,0.864*size);
            let b=q-vy(r.range(1.,5.));
            o.mesh.tube(q,b,0.091,0.012,g.leaf,LEAF,4);
            o.mesh.crystal(b,Vec3::splat(0.138),g.accent,EMIT);
        }}
    }
}
pub fn ruin(ctx:&Context<'_>,o:&mut Chunk,r:&mut Rng){
    let pos=if ctx.has_portal(){vec3(if ctx.g.gate().x<16.{20.5}else{5.6},0.,4.2)}else{vec3(r.range(4.,27.),0.,r.range(4.,27.))};
    let p=base(ctx,pos.x,pos.z);let stone=0x8c9083;let gold=0xe6ba58;
    for i in 0..4{
        let x=(i%2) as f32*3.5;let z=(i/2) as f32*3.1;let p=base(ctx,p.x+x,p.z+z);
        let n=if i<2{9}else{r.index(6)+1};
        for j in 0..n{
            let w=if j==0||j==8{1.01}else{0.773};
            o.mesh.obb(p+vy(j as f32*0.549+0.12),vec3(w,0.551,w),rot(r.range(-0.058,0.057)),tint(stone,r.range(0.79,1.09)),ROCK);
            if j==3||j==7{o.mesh.block(p+vy(j as f32*0.549+0.102),vec3(0.827,0.081,0.827),gold,METAL);}
        }
        o.wall(p+vy(n as f32*0.265),vec3(0.781,n as f32*0.53,0.781));
        o.mesh.ball(p+vy(n as f32*0.55-0.09),vec3(0.67,0.22,0.58),0x7f9f48,LEAF,6);
    }
    let a=p+vy(4.83);let b=base(ctx,p.x+3.5,p.z)+vy(4.83);
    o.mesh.beam(a-vx(1.),b+vx(1.),1.112,0.563,stone,ROCK);
    o.mesh.beam(a-vx(0.91)+vy(0.33),b+vx(0.91)+vy(0.33),0.766,0.09,0x89a350,LEAF);
    o.mesh.ring((a+b)*0.5-vy(0.56)+vz(0.63),Vec3::Z,0.42,0.053,gold,METAL,23);
    o.mesh.crystal((a+b)*0.5-vy(0.58)+vz(0.63),vec3(0.147,0.266,0.147),ctx.g.accent,EMIT);
}
pub fn fungus(ctx:&Context<'_>,o:&mut Chunk,r:&mut Rng,p:Vec3,h:f32){
    let h=if ctx.g.family==12{h.min(9.)}else{h};
    let n=if ctx.lod==0{14}else{7};let k=h*0.235;let end=p+vy(h);
    o.mesh.tube(p-vy(1.),end,h*0.057,h*0.031,0xe4b395,BARK,n);
    let c=blend(ctx.g.leaf,ctx.g.accent,r.range(0.02,0.72));
    o.mesh.tube(end-vy(0.24),end,k*0.419,k,c,EMIT,n);
    o.mesh.tube(end,end+vy(k*0.41),k,k*0.81,c,FABRIC,n);
    o.mesh.tube(end+vy(k*0.41),end+vy(k*0.65),k*0.81,k*0.29,c,FABRIC,n);
    if ctx.lod==0{for i in 0..n{
        let q=end+polar(i as f32*TAU/n as f32,k*0.84);o.mesh.rod(q, end-vy(0.33),0.031,0xffcf79,EMIT,4);
        o.mesh.ball(q+vy(k*0.39),Vec3::splat(k*0.086),0xffdfa4,SOFT,6);
    }}
    o.wall(p+vy(h*0.5),vec3(h*0.09,h,h*0.09));
}
pub fn sunflower(o:&mut Chunk,p:Vec3,h:f32,r:&mut Rng,c:u32,lod:u8){
    let end=p+vy(h);o.mesh.rod(p-vy(0.2),end,0.048*h,0x52873f,BARK,6);
    let color=if r.chance(0.5){c}else{0xffc548};
    for k in 0..9{
        let v=polar(k as f32*TAU/9.,h*0.142);
        o.mesh.ellipsoid(end+v,vec3(h*0.16,h*0.048,h*0.067),rot(-k as f32*TAU/9.),color,PETAL,if lod==0{9}else{5});
    }
    o.mesh.ball(end,Vec3::splat(0.093*h),0xc17428,RAW,8);
}
pub fn cavern(ctx:&Context<'_>,o:&mut Chunk){
    let mut r=ctx.rng(Label::Layout);
    o.mesh.face(vec3(16.,18.,16.),vx(16.),vz(16.),0x131424,ROCK);
    for _ in 0..24{
        let p=vec3(r.f()*32.,18.,r.f()*32.);let a=p-vy(r.range(2.,11.));
        o.mesh.tube(a,p,0.091,r.range(1.3,4.8),0x30334b,ROCK,7);
        if r.chance(0.64){o.mesh.crystal(a,vec3(0.419,1.48,0.419),ctx.g.accent,EMIT);}
    }
    if ctx.lod==0{for _ in 0..5{let p=base(ctx,r.f()*32.,r.f()*32.);if ctx.clear(p,1.){crystals(ctx,o,p,1.,&mut r);}}}
}
pub fn coral(ctx:&Context<'_>,o:&mut Chunk,r:&mut Rng,p:Vec3,h:f32){
    let h=h.min(15.)*0.56;
    let c=r.pick(&[ctx.g.leaf,0xef964b,0xcf4374,0x8b5da2]);
    for j in 0..7{
        let b=p+polar(j as f32*2.4,h*0.28)+vy(h*r.range(0.46,0.83));
        o.mesh.tube(p,b,h*0.065,h*0.037,c,RAW,6);
        if ctx.lod<2{for k in 0..4{
            let end=b+polar(k as f32*2.1,h*0.091)+vy(h*r.range(0.094,0.29));
            o.mesh.tube(b,end,h*0.04,0.024,tint(c,1.22),RAW,6);
            o.mesh.ball(end,Vec3::splat(0.104),0xffdc97,EMIT,5);
        }}
    }
}
pub fn reef(ctx:&Context<'_>,o:&mut Chunk,r:&mut Rng){
    for _ in 0..3{
        let p=base(ctx,r.f()*32.,r.f()*32.);if !ctx.clear(p,2.){continue}
        let h=r.range(6.,21.);o.mesh.tube(p-vy(0.82),p+vy(h),2.13,1.41,0x406b75,WINDOW,12);
        for k in 0..6{o.mesh.ring(p+vy(k as f32*h/6.),Vec3::Y,2.,0.53,ctx.g.leaf,RAW,14);}
        o.wall(p+vy(h*0.5),vec3(3.2,h,3.2));
    }
}
pub fn cell(ctx:&Context<'_>,o:&mut Chunk,r:&mut Rng,p:Vec3,h:f32){
    let a=p+vy(h*0.4);let k=h*0.147;
    o.mesh.ball(a,Vec3::splat(k),ctx.g.leaf,CRYSTAL,12);
    for _ in 0..17{let n=r.sphere();o.mesh.rod(a+n*k,a+n*k*1.4,k*0.029,ctx.g.accent,EMIT,5);}
}
pub fn marsh(ctx:&Context<'_>,o:&mut Chunk,r:&mut Rng){
    for _ in 0..16{
        let p=base(ctx,r.f()*32.,r.f()*32.)+vy(r.range(0.42,1.56));
        o.mesh.ball(p,vec3(0.117,0.165,0.117),ctx.g.accent,EMIT,7);
        o.mesh.rod(p+vy(0.133),p+vy(0.191),0.081,0x302120,WOOD,7);
    }
    let p=base(ctx,6.,15.);
    for x in [-1.8,1.8]{for z in [-1.8,1.8]{
        o.mesh.rod(p+vec3(x,-1.1,z),p+vec3(x,4.15,z),0.083,0x552d22,WOOD,7);
    }}
    o.mesh.block(p+vy(1.74),vec3(4.5,0.22,4.5),0x6f4733,WOOD);
    o.mesh.block(p+vy(2.81),vec3(3.54,2.17,3.54),0x644b38,WOOD);
    o.mesh.block(p+vy(2.95),vec3(3.56,0.65,3.56),ctx.g.accent,EMIT);
    o.mesh.tube(p+vy(3.92),p+vy(5.48),3.36,0.1,0x584338,WOOD,5);
}
pub fn colossus(ctx:&Context<'_>,o:&mut Chunk,r:&mut Rng){
    if !ctx.has_portal()&&!r.chance(0.33){return}
    let p=base(ctx,5.,16.);let stone=0x95887b;
    o.mesh.ball(p+vy(2.),vec3(5.7,6.,11.),stone,ROCK,18);
    o.mesh.ellipsoid(p+vec3(0.,3.,-9.83),vec3(4.66,5.8,4.92),rot(0.55),stone,ROCK,14);
    for s in [-1.,1.]{
        o.mesh.ball(p+vec3(s*2.,3.86,-14.),vec3(1.39,0.154,0.43),0x413d3a,ROCK,9);
        o.mesh.ball(p+vec3(s*5.4,1.3,0.09),vec3(2.16,2.27,8.1),stone,ROCK,9);
    }
    o.wall(p+vy(2.),vec3(11.,8.,20.));
}
pub fn frozen(ctx:&Context<'_>,o:&mut Chunk,r:&mut Rng){
    for _ in 0..if ctx.lod==0{580}else{36}{
        let p=base(ctx,r.f()*32.,r.f()*32.)+vy(r.f()*7.);
        o.mesh.crystal(p,vec3(0.019,0.091,0.019),0xd8f6ff,CRYSTAL);
    }
}
