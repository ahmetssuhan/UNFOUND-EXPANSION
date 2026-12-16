use super::*;

fn bookcase(m:&mut Mesh,r:&mut Rng,p:Vec3,w:f32,rows:usize,col:u32,detail:bool){
    let h=rows as f32*0.387;
    m.block(p+vy(h*0.5),vec3(w,h,0.091),tint(col,0.61),WOOD);
    for s in [-1.,1.]{m.block(p+vec3(s*w*0.5,h*0.5,0.108),vec3(0.054,h,0.313),col,WOOD);}
    for k in 0..rows{
        let a=p+vy(k as f32*0.387);
        m.block(a+vz(0.126),vec3(w,0.042,0.338),col,WOOD);
        if detail{books(m,r,a+vec3(-w*0.5+0.032,0.024,0.057),w-0.064,0.331);}
        else{m.block(a+vec3(0.,0.174,0.109),vec3(w-0.067,0.293,0.147),r.pick(&BOOKS),BRICK);}
    }
    m.block(p+vec3(0.,h,0.128),vec3(w+0.09,0.066,0.357),col,WOOD);
}

/// A local fixture frame is transformed once, together with collision and interaction bounds.
/// The entrance at +Z and the 1.8 m approach aisle are always kept free.
pub fn apartment(o:&mut Chunk,g:&Genome,p:Vec3,angle:f32,w:f32,d:f32,seed:u64,detail:bool){
    let mut r=Rng::new(seed);
    let first=o.mesh.index();let first_box=o.solids.len();let first_lamp=o.lights.len();let first_obj=o.objects.len();
    let c=r.pick(&[0x94533a,0x7d5035,0x513236,0x875838,0x72483d]);
    let wall=blend(g.leaf,0xd8bf9c,0.53);
    let glow=if matches!(g.family,3|6|27|60){r.pick(&[g.accent,0xe763a7,0x38e4ec,0xf18e58])}else{0xffbe67};
    let h=3.72;
    o.mesh.block(Vec3::ZERO,vec3(w,0.041,d),c,WOOD);
    o.solid(vy(h),vec3(w,0.152,d),0xc4b8ab,PLASTER);
    o.solid(vz(-d*0.5)+vy(h*0.5),vec3(w,0.0+h,0.131),wall,PLASTER);
    for s in [-1.,1.]{
        o.solid(vec3(s*w*0.5,h*0.5,0.),vec3(0.151,h,d),wall,PLASTER);
        let size=w*0.5-0.836;
        let q=vec3(s*(0.834+size*0.5),0.,d*0.5);
        o.solid(q+vy(0.414),vec3(size,0.826,0.148),g.earth,BRICK);
        o.solid(q+vy(3.18),vec3(size,1.142,0.148),g.earth,BRICK);
        o.wall(q+vy(1.68),vec3(size,1.95,0.115));
        for dx in [-0.46,0.,0.46]{o.mesh.block(q+vx(size*dx)+vy(1.711),vec3(0.106,1.89,0.132),c,WOOD);}
        for y in [0.82,2.61]{o.mesh.block(q+vy(y),vec3(size,0.082,0.316),c,WOOD);}
        o.mesh.block(vec3(s*0.864,1.37,d*0.5),vec3(0.12,2.74,0.18),c,WOOD);
    }
    o.solid(vec3(0.,3.15,d*0.5),vec3(1.69,1.11,0.17),0x422d30,WOOD);
    let props_start=o.mesh.index();
    let table_pos=vec3(r.pick(&[-1.,1.])*w*0.193,0.023,r.range(-0.194,0.052)*d);
    let length=r.range(1.32,2.36);
    table(&mut o.mesh,table_pos,length,1.041,c);o.wall(table_pos+vy(0.381),vec3(length,0.77,1.06));
    let light_pos=table_pos+vec3(0.382,0.78,-0.174);lamp(&mut o.mesh,light_pos,1.24,glow);
    o.light(light_pos+vy(0.37),glow,3.3,3.84);
    let chairs=r.index(3)+1;
    for i in 0..chairs{
        let s=if i==0{1.}else{-1.};
        let a=table_pos+vec3(if i==2{-0.471}else{0.271},0.,s*r.range(0.83,1.12));
        let orient=if s<0.{PI}else{0.}+r.range(-0.25,0.25);
        chair(&mut o.mesh,a,orient,c);o.wall(a+vy(0.376),vec3(0.496,0.742,0.496));
        o.object(a+vy(0.471),vec3(0.613,0.925,0.632),Action::Sit,seed.wrapping_add(i as u64));
    }
    let rug=table_pos+vy(0.011);
    o.mesh.face(rug,vx(length*0.825),vz(1.66),r.pick(&BOOKS),RUG);
    let a=vec3(-w*0.276,0.0,-d*0.5+0.19);
    bookcase(&mut o.mesh,&mut r,a,2.45,6,c,detail);
    o.wall(a+vec3(0.,1.18,0.127),vec3(2.55,2.36,0.43));
    if detail{
        painting(&mut o.mesh,vec3(w*0.207,1.93,-d*0.5+0.183),1.467,1.944,0.,seed);
        plant(&mut o.mesh,&mut r,table_pos+vec3(-0.372,0.78,0.061),1.28,0xc4855f);
        for k in 0..3{
            o.mesh.obb(table_pos+vec3(-0.291,0.831+k as f32*0.043,-0.287),vec3(0.31,0.054,0.224),rot(r.range(-0.14,0.14)),r.pick(&BOOKS),PAPER);
        }
        for s in [-1.,1.]{let p=vec3(s*w*0.368,0.032,d*0.32);
            plant(&mut o.mesh,&mut r,p,3.8,0x724633);}
    }
    let a=vec3(-table_pos.x,0.25,r.range(-2.24,-0.78));
    o.mesh.block(a,vec3(1.448,0.416,2.56),c,WOOD);
    o.mesh.block(a+vy(0.319),vec3(1.445,0.285,2.54),g.leaf,FABRIC);
    for sx in [-0.319,0.319]{o.mesh.ball(a+vec3(sx,0.542,-0.882),vec3(0.336,0.144,0.273),IVORY,FABRIC,8);}
    o.wall(a+vy(0.122),vec3(1.46,0.76,2.6));o.object(a+vy(0.376),vec3(1.46,0.373,2.62),Action::Sit,seed^346);
    o.mesh.rod(vy(h),vy(h-0.757),0.013,DARK,RAW,6);
    o.mesh.tube(vy(h-0.89),vy(h-0.562),0.445,0.117,glow,EMIT,10);
    o.light(vy(h-0.98),glow,4.1,6.4);
    let q=rot(angle);
    o.mesh.transform(first,p,q,Vec3::ONE);
    let transform=|b:&mut Aabb|{
        let center=(b.hi+b.lo)*0.5;let extent=(q*(b.hi-b.lo)).abs();
        *b=Aabb::new(p+q*center,extent);
    };
    for b in &mut o.solids[first_box..]{transform(b);}
    for obj in &mut o.objects[first_obj..]{transform(&mut obj.area);}
    for light in &mut o.lights[first_lamp..]{light.pos=p+q*light.pos;}
    o.detail(p,30.,props_start);
}
pub fn generate(ctx:&Context<'_>,o:&mut Chunk){
    let g=ctx.g;let f=g.family;let mut r=ctx.rng(Label::Layout);
    let h=match f{23=>11.,30=>7.,37=>18.,39=>32.,60=>12.,_=>5.6};
    let stone=match f{23|7=>WOOD,30|54|60=>TILE,63|37=>ROCK,_=>PLASTER};
    let glow=if matches!(f,23|31|63){0xffb75c}else{g.accent};
    o.mesh.face(vec3(16.,0.,16.),vz(16.),vx(16.),g.earth,stone);
    o.mesh.face(vec3(16.,h,16.),vx(16.),vz(16.),tint(g.earth,0.78),stone);
    if f==39{
        let first=o.mesh.index();table(&mut o.mesh,Vec3::ZERO,1.13,0.88,0x9e6341);
        chair(&mut o.mesh,vz(0.665),0.27,0x8f5d3d);lamp(&mut o.mesh,vy(0.788),0.841,glow);
        super::cup(&mut o.mesh,vec3(0.374,0.861,0.12),0.);
        o.mesh.transform(first,vec3(6.,0.,10.),rot(0.23),Vec3::splat(12.));
        o.light(vec3(7.,13.,10.),glow,41.,16.);
        for _ in 0..35{
            let p=vec3(r.f()*32.,0.41,r.f()*32.);if !ctx.clear(p,0.499){continue}
            o.mesh.obb(p,Vec3::splat(0.82),rot(r.f()),r.pick(&BOOKS),WOOD);
        }
    }
    for x in 0..4{for z in 0..4{
        let p=vec3(4.+x as f32*8.,0.,4.+z as f32*8.);
        let decor=child(ctx.seed,Label::Props,x+z*4);
        let mut local=Rng::new(decor);
        let c=if f==63{0x908075}else{blend(g.earth,local.pick(&BOOKS),0.44)};
        let full=ctx.lod==0&&x<3&&z<3;
        if f==7||f==54||f==31{
            let q=p-vz(4.);
            for sign in [-1.,1.]{
                if !(ctx.has_portal()&&((x==1&&sign>0.)||(x==2&&sign<0.))){o.solid(q+vec3(sign*2.5,h*0.5,0.),vec3(3.,h,0.21),c,PLASTER);}
                if x!=2&&f!=31{o.solid(p+vec3(-4.,h*0.5,sign*2.5),vec3(0.21,h,3.),c,PLASTER);}
                o.mesh.block(q+vec3(1.*sign,1.55,0.0),vec3(0.15,3.1,0.38),g.leaf,WOOD);
            }
            o.solid(q+vy(h*0.5+1.54),vec3(2.,h-3.08,0.23),c,PLASTER);
            if f==31{
                for sx in [-2.8,2.8]{
                    let v=p+vx(sx);if !ctx.clear(v,0.83){continue}o.solid(v+vy(0.464),vec3(1.62,0.872,1.39),0x663529,FABRIC);
                    o.mesh.block(v+vec3(0.,1.2,0.51),vec3(1.62,0.97,0.37),0x743d30,FABRIC);
                }
            }else if full{
                table(&mut o.mesh,p,1.54,0.935,c);chair(&mut o.mesh,p+vz(1.),0.36,c);
                o.wall(p+vy(0.39),vec3(1.56,0.782,0.991));o.wall(p+vz(1.)+vy(0.482),vec3(0.49,0.963,0.49));
                o.object(p+vz(1.)+vy(0.52),vec3(0.51,0.93,0.51),Action::Sit,decor);
                lamp(&mut o.mesh,p+vy(0.789),1.29,glow);
                if !ctx.has_portal()||x!=1{painting(&mut o.mesh,q+vec3(2.52,2.,0.153),1.5,2.1,0.,decor);}
            }
            if f==54{for i in 0..5{o.mesh.ring(p+vy(3.),polar(i as f32*PI/5.,1.),2.36,0.046,g.accent,NEON,12);}}
        }else if f==23{
            let pos=p-vz(1.24);
            bookcase(&mut o.mesh,&mut local,pos,4.44,24,c,full&&x==1&&z==2);
            o.wall(pos+vy(4.7),vec3(4.52,9.4,0.54));
            table(&mut o.mesh,p+vz(1.53),2.28,1.24,c);lamp(&mut o.mesh,p+vec3(0.4,0.785,1.6),1.13,glow);
            o.wall(p+vec3(0.,0.394,1.53),vec3(2.28,0.79,1.24));
        }else if f==37||f==63{
            o.mesh.rod(p,p+vy(h),0.74,c,ROCK,12);o.wall(p+vy(h*0.5),vec3(1.47,h,1.47));
            for axis in [Vec3::X,Vec3::Z]{
                let mid=p+axis*4.+vy(h*0.56);
                o.mesh.ring(mid,axis.cross(Vec3::Y),4.,0.273,c,ROCK,30);
                if f==37{for i in 0..14{
                    let a=mid+axis*3.31*(i as f32*0.4488).sin()+vy(3.31*(i as f32*0.4488).cos());
                    let b=mid+axis*3.31*((i+1)as f32*0.4488).sin()+vy(3.31*((i+1)as f32*0.4488).cos());
                    o.mesh.tri(mid,a,b,local.pick(&BOOKS),EMIT);
                }}
            }
            if f==63{for i in 0..10{
                let q=p+polar(i as f32*0.6283,1.36);let h=local.range(0.22,0.49);
                o.mesh.rod(q,q+vy(h),0.06,IVORY,RAW,6);o.mesh.crystal(q+vy(h+0.081),vec3(0.037,0.103,0.037),glow,NEON);
            }}
        }else if f==30||f==60{
            o.mesh.rod(p,p+vy(h),0.496,c,METAL,10);
            o.wall(p+vy(h*0.5),vec3(0.97,h,0.97));
            for i in 0..3{o.mesh.ring(p+vy(h*0.3+i as f32*1.468),Vec3::Y,1.247,0.09,glow,EMIT,18);}
            plant(&mut o.mesh,&mut local,p+vz(1.),6.,0x876653);
            if f==60{o.mesh.ring(p+vy(6.),Vec3::X,5.41,0.27,0xa6a59c,METAL,36);}
            else{o.mesh.block(p+vy(4.2),vec3(6.,0.33,8.),c,ROCK);}
        }
        let lamp=p+vy(3.697);o.mesh.rod(lamp,p+vy(h),0.028,0x332e36,METAL,5);
        o.mesh.ball(lamp,vec3(0.27,0.16,0.27),glow,EMIT,8);o.light(lamp-vy(0.16),glow,8.36,7.);
    }}
}
