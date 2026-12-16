use super::*;

#[derive(Clone,Debug,serde::Deserialize)]
pub struct Layout{
    pub version:u32,pub half_width:f32,pub half_depth:f32,pub ceiling:f32,
    pub wardrobe:[f32;3],pub desk:[f32;3],pub bed:[f32;3],pub shelf:[f32;3],pub chair:[f32;3],
    pub wall:u32,pub panel:u32,pub trim:u32,pub wood:u32,pub brass:u32,pub quilt:u32,pub rug:u32,
}
impl Layout{
    pub fn load(g:&Genome)->Self{
        let mut l:Self=ron::from_str(include_str!("../../../assets/data/room_zero.ron")).expect("bedroom data");
        if g.world_key!=WorldKey::ZERO{
            const PAL:[(u32,u32,u32,u32,u32,u32);12]=[
                (0x9a8f82,0x5a463a,0xd8cebc,0x85533b,0x57758a,0x6e473b),
                (0x9ea799,0x49594b,0xe2dfd4,0x7e5a3e,0x8a5b44,0x4d5b49),
                (0xa3978c,0x574841,0xe5dccf,0x6c4c39,0x475e78,0x745849),
                (0x8b95a3,0x3f4c5e,0xd6dce2,0x704e38,0x8f6b47,0x455064),
                (0xb09f89,0x68503c,0xebdcca,0x916344,0x5c7258,0x7a5143),
                (0x938c99,0x4d4357,0xddd6e2,0x6b4b3e,0x78566e,0x56465f),
                (0x889997,0x3e5252,0xd3dfdc,0x74503b,0xa36446,0x465b59),
                (0xa79e90,0x5b5247,0xe4ddd0,0x845d42,0x586b7d,0x66584b),
                (0x9c8e88,0x59423d,0xdfd3cd,0x734b39,0x4f6d65,0x6c4a46),
                (0x959aa3,0x484f5c,0xdadfe7,0x664938,0x916748,0x4b5361),
                (0xa49480,0x614c37,0xe6dac7,0x8c5f3f,0x5f6549,0x6e563f),
                (0x8f928b,0x4b4e47,0xd8dad3,0x74543e,0x725b4b,0x51554e),
            ];
            let (wall,panel,trim,wood,quilt,rug)=PAL[g.palette_idx as usize%PAL.len()];
            l.wall=wall;l.panel=panel;l.trim=trim;l.wood=wood;l.quilt=quilt;l.rug=rug;
            let ds=((g.room_shape%8) as f32-3.5)*0.02;
            l.ceiling=(l.ceiling+ds*0.5).clamp(2.74,2.98);
        }
        if g.kind==Kind::Parallel{
            l.panel=0x201e43;l.wall=blend(0x454976,g.leaf,0.45);l.wood=blend(0x394578,g.leaf,0.41);l.trim=0xbfa6c7;
            l.quilt=blend(0x536b9f,g.accent,0.36);l.rug=0x454280;l.brass=g.accent;
        }l
    }
}
#[derive(Clone,Copy,Debug,Default)]
pub struct RoomState{
    pub open:f32,pub exit:f32,pub handle:f32,pub drawer:f32,pub held:bool,pub stare:Option<Action>,pub leak:f32,pub kitchen_glow:f32,
}
fn walls(o:&mut Chunk,g:&Genome,l:&Layout){
    let mut r=Rng::new(161644);let(w,d,h)=(l.half_width,l.half_depth,l.ceiling);
    o.wall(vec3(0.,-0.058,0.),vec3(4.5,0.11,5.14));
    o.solid(vec3(0.,h+0.045,0.),vec3(w*2.,0.09,d*2.),0xb7afa3,PLASTER);
    o.solid(vec3(w,h*0.5,0.),vec3(0.12,h,2.*d),l.wall,PLASTER);
    let back=-d;
    for s in [-1.,1.]{
        o.solid(vec3(s*1.512,h*0.5,back),vec3(1.54,h,0.121),l.wall,PLASTER);
        o.solid(vec3(-w,h*0.5,s*1.717+0.09),vec3(0.12,h,1.66),l.wall,PLASTER);
    }
    o.solid(vec3(-w,0.466,0.09),vec3(0.12,0.932,1.9),l.panel,WOOD);
    o.solid(vec3(-w,2.68,0.09),vec3(0.12,0.42,1.9),l.wall,PLASTER);
    o.wall(vec3(-w,1.74,0.09),vec3(0.12,1.66,1.9));
    o.solid(vec3(0.,2.66,back),vec3(1.66,0.42,0.128),l.wall,PLASTER);
    let m=&mut o.mesh;
    let floor=if g.kind==Kind::Home{0x945d40}else{0x48345d};
    m.face(vy(-0.01),vz(d),vx(w),0x281b19,RAW);
    for i in 0..22{
        let x=(i as f32-10.5)*0.207;
        let mut z=-d;
        while z<d{
            let len=r.range(0.75,1.92).min(d-z);
            m.block(vec3(x,-0.024,z+len*0.5),vec3(0.205,0.048,(len-0.002).max(0.001)),tint(floor,r.range(0.82,1.15)),WOOD);z+=len;
        }
    }
    for i in 0..4{
        let first=m.index();let half=if i%2==0{w}else{d};
        let wall=if i%2==0{d}else{w};
        for(y,x,sz,col)in[(0.096,0.104,0.154,l.panel),(0.437,0.072,0.72,l.panel),(0.794,0.113,0.054,l.trim),(0.846,0.091,0.031,l.panel),(h-0.103,0.113,0.113,l.trim),(h-0.03,0.159,0.058,l.panel)]{
            if (i==2||i==0)&&y<2.52{
                let gap=if i==2{0.627}else{0.79};
                for s in [-1.,1.]{m.block(vec3(s*(half+gap)*0.5,y,-wall+x-0.03),vec3(half-gap,sz,0.06),col,WOOD);}
            }else{m.block(vec3(0.,y,-wall+x-0.03),vec3(half*2.,sz,0.06),col,WOOD);}
        }
        for j in -8..=8{
            let x=j as f32*0.269;
            if (i!=0&&i!=2)||x.abs()>0.72{
                m.block(vec3(x,0.436,-wall+0.091),vec3(0.031,0.638,0.025),tint(l.panel,1.18),WOOD);
                for k in 0..9{
                    let y=1.01+k as f32*0.198;let xx=x+(k%2) as f32*0.135;
                    if (i==1&&xx.abs()<1.02)||xx.abs()>half-0.11{continue}
                    star(m,vec3(xx,y,-wall+0.063),vx(0.012),vy(0.021),blend(l.wall,l.trim,0.28),PLASTER,4);
                }
            }
        }
        m.transform(first,Vec3::ZERO,rot(i as f32*HALF_PI),Vec3::ONE);
    }
    let center=vec3(0.022,0.011,0.14);
    m.block(center,vec3(1.81,0.018,2.34),l.rug,RUG);
    for (i,(w,d,col)) in [(0.89,1.15,l.trim),(0.854,1.116,l.panel),(0.81,1.076,l.trim),(0.782,1.048,0xdda562)].into_iter().enumerate(){
        for s in [-1.,1.]{
            let y=0.011+i as f32*0.0005;
            let a=if i==1{0.021}else{0.007};
            m.face(center+vec3(w*s,y,0.),vx(a),vz(d),col,FABRIC);m.face(center+vec3(0.,y,d*s),vx(w),vz(a),col,FABRIC);
        }
    }
    for i in 0..61{for s in [-1.,1.]{
        let p=center+vec3((i as f32-30.)*0.029,0.0,s*1.193);
        m.block(p,vec3(0.013,0.008,r.range(0.053,0.094)),0xceb088,FABRIC);
    }}
    m.ring(center+vy(0.013),Vec3::Y,0.32,0.037,0xe3ae69,FABRIC,12);
    star(m,center+vy(0.014),vx(0.25),vz(0.25),l.trim,FABRIC,8);
}
fn window(o:&mut Chunk,g:&Genome,l:&Layout){
    let m=&mut o.mesh;let home=g.kind==Kind::Home;
    for y in [0.93,2.46]{m.block(vec3(-2.159,y,0.09),vec3(0.135,0.099,1.931),l.trim,WOOD);}
    for z in [-0.812,0.086,0.98]{
        m.block(vec3(-2.192,1.68,z),vec3(0.102,1.526,0.068),l.trim,WOOD);
    }
    m.block(vec3(-2.109,0.902,0.09),vec3(0.282,0.065,2.08),l.trim,WOOD);
    m.block(vec3(-2.102,2.526,0.09),vec3(0.205,0.07,2.),l.panel,WOOD);
    if home{
        for i in 0..11{
            let h=2.425-i as f32*0.083;
            m.obb(vec3(-2.087,h,0.09),vec3(0.076,0.014,1.79),Quat::from_rotation_z(-0.035),0xc6a67e,WOOD);
        }
        for z in [-0.657,0.772]{
            m.rod(vec3(-2.092,2.5,z),vec3(-2.092,1.59,z),0.004,0x856549,RAW,5);
        }
    }
    for s in [-1.,1.]{
        for j in 0..8{
            let z=s*(0.831+0.051*j as f32)+0.09;
            let x=-2.038+(j%2) as f32*0.058;
            m.ellipsoid(vec3(x,1.577,z),vec3(0.071,1.036,0.077),Quat::IDENTITY,if home{0xb57045}else{0x89659d},CURTAIN,9);
        }
    }
    let mut r=Rng::new(61^(g.window_view as u64).wrapping_mul(0x9e3779b9));
    if home{
        let winter=g.season%4==3;
        let autumn=g.season%4==2;
        let spring=g.season%4==0;
        let roof_snow=if winter{0xe8eef4}else if autumn{0x744c34}else{0x573a35};
        let tree_col=if winter{0x6c777f}else if autumn{0xc26e32}else if spring{0xe8a7ba}else{0x4b7d4e};
        let view_mode=g.window_view%6;
        for layer in 0..3{
            for i in -17..18{
                let x=-14.-layer as f32*13.;
                let z=i as f32*3.63;
                let h=r.range(3.,9.)+layer as f32*1.2+if view_mode==2{layer as f32*4.5}else{0.};
                let w=r.range(2.4,4.4);
                m.block(vec3(x,h*0.5-7.,z),vec3(4.,h,w),r.pick(&[0x787779,0x775452,0x946f51,0x94786b]),WINDOW);
                m.block(vec3(x,h-7.,z),vec3(4.2,0.18,w+0.15),roof_snow,ROCK);
                if r.chance(0.6){m.rod(vec3(x,h-7.,z),vec3(x,h-5.3,z),0.04,DARK,METAL,5);}
                if layer==0&&i%3==0{
                    m.rod(vec3(x+3.1,-6.8,z),vec3(x+3.1,-4.2,z),0.12,0x594231,BARK,6);
                    m.ball(vec3(x+3.1,-3.6,z),vec3(1.1,1.3,1.1),tree_col,LEAF,9);
                }
            }
        }
        if view_mode==4{
            // Distant hillside ridge outside the window
            for k in -6..=6{
                m.ball(vec3(-58.,-4.,k as f32*9.),vec3(16.,8.5,11.),if winter{0xd9e3eb}else{0x4d6859},ROCK,8);
            }
        }
    }
    o.object(vec3(-2.12,1.66,0.09),vec3(0.14,1.63,1.84),Action::Window,15);
}
fn desk(o:&mut Chunk,g:&Genome,l:&Layout){
    let p=Vec3::from(l.desk);
    o.wall(p+vy(0.396),vec3(0.76,0.79,1.62));
    let mut r=Rng::new(325);let m=&mut o.mesh;
    table(m,p,0.72,1.66,l.wood);
    for dz in [-0.51,0.53]{m.block(p+vec3(0.,0.605,dz),vec3(0.64,0.179,0.446),l.wood,WOOD);}
    let c=p+vec3(-0.057,1.046,-0.286);
    m.block(c-vy(0.24),vec3(0.37,0.067,0.276),0x907969,RAW);
    m.block(c,vec3(0.379,0.428,0.47),0xb5a388,RAW);
    m.block(c+vx(0.153),vec3(0.124,0.433,0.511),0xcebfaa,RAW);
    m.block(c+vec3(0.219,0.021,0.),vec3(0.018,0.326,0.452),0x292433,RAW);
    m.block(c+vec3(0.228,0.021,0.),vec3(0.015,0.301,0.422),if g.kind==Kind::Home{0x263b42}else{g.accent},SCREEN);
    for j in 0..7{m.block(c+vec3(0.219,-0.18,0.178-j as f32*0.031),vec3(0.011,0.009,0.014),DARK,RAW);}
    m.ball(c+vec3(0.226,-0.17,-0.17),Vec3::splat(0.007),0x89fdd1,EMIT,8);
    let keyboard=p+vec3(0.262,0.794,-0.253);
    m.block(keyboard,vec3(0.166,0.027,0.41),0xb8a794,RAW);
    for x in 0..5{for z in 0..13{
        m.block(keyboard+vec3((x as f32-2.)*0.028,0.018,(z as f32-6.)*0.029),vec3(0.024,0.019,0.025),0xe0d6bc,RAW);
    }}
    for i in 0..6{
        m.obb(p+vec3(0.11,0.781+i as f32*0.003,0.303),vec3(0.31,0.003,0.23),rot(r.range(-0.17,0.24)),IVORY,PAPER);
    }
    let a=p+vec3(0.24,0.802,0.277);
    m.rod(a,a+vec3(-0.13,0.,0.054),0.006,0xff9526,WOOD,6);
    let lpos=p+vec3(-0.053,0.778,0.601);
    let light=if g.kind==Kind::Home{0xffb65b}else{g.accent};
    lamp(m,lpos,0.94,light);
    let mut y=0.;for i in 0..4{
        let t=r.range(0.028,0.059);m.obb(p+vec3(0.174,0.778+t*0.5+y,-0.675),vec3(0.24,t,0.156),rot(r.range(-0.24,0.23)),BOOKS[i],FABRIC);
        y+=t;
    }
    let chair_p=Vec3::from(l.chair);
    chair(m,chair_p,-1.39,l.wood);
    o.wall(chair_p+vy(0.34),vec3(0.464,0.687,0.45));
    o.object(chair_p+vy(0.565),vec3(0.56,0.81,0.56),Action::Sit,5);
    o.object(p+vec3(0.36,0.598,0.533),vec3(0.13,0.21,0.44),Action::Drawer,6);
    o.object(p+vec3(0.12,0.823,0.31),vec3(0.32,0.086,0.25),Action::Paper,7);
    o.light(lpos+vy(0.26),light,1.89,2.2);
}
fn toy(m:&mut Mesh,p:Vec3){
    let wool=0xb68560;
    m.ball(p+vy(0.154),vec3(0.126,0.159,0.11),wool,FABRIC,14);
    for s in [-1.,1.]{m.ball(p+vec3(s*0.112,0.06,0.072),vec3(0.069,0.053,0.083),wool,FABRIC,10);
        m.ball(p+vec3(s*0.129,0.196,0.013),vec3(0.048,0.081,0.051),wool,FABRIC,10);
        m.ellipsoid(p+vec3(s*0.076,0.45,-0.012),vec3(0.046,0.13,0.042),Quat::from_rotation_z(-s*0.26),wool,FABRIC,12);
    }
    m.ball(p+vy(0.323),vec3(0.149,0.125,0.124),0xcda27a,FABRIC,16);
    m.ball(p+vec3(0.,0.29,0.104),vec3(0.07,0.05,0.041),IVORY,FABRIC,12);
    m.ball(p+vec3(0.,0.306,0.142),vec3(0.019,0.012,0.012),DARK,RAW,8);
    for s in [-1.,1.]{m.ball(p+vec3(s*0.062,0.342,0.112),Vec3::splat(0.012),DARK,GLASS,8);}
    m.rod(p+vy(0.216),p+vy(0.245),0.109,0xba4031,FABRIC,16);
}
fn robot(m:&mut Mesh){
    let enamel=0x32888f;
    for s in [-1.,1.]{
        m.block(vec3(s*0.061,0.042,0.021),vec3(0.089,0.08,0.15),0x3a465d,RAW);
        m.rod(vec3(s*0.06,0.045,0.),vec3(s*0.06,0.153,0.),0.027,0xa78663,METAL,8);
        m.rod(vec3(s*0.12,0.231,0.),vec3(s*0.16,0.105,0.044),0.037,enamel,RAW,8);
        m.ball(vec3(s*0.16,0.105,0.047),Vec3::splat(0.042),0xe37841,RAW,8);
    }
    m.block(vy(0.194),vec3(0.214,0.167,0.133),enamel,RAW);
    m.block(vec3(0.,0.195,0.072),vec3(0.15,0.067,0.012),0xb4754c,METAL);
    m.rod(vy(0.272),vy(0.481),0.009,0xb4947a,METAL,8);
    m.ball(vy(0.482),Vec3::splat(0.026),0xffaa54,EMIT,10);
    m.block(vy(0.355),vec3(0.275,0.156,0.173),0xe2c487,RAW);
    m.block(vec3(0.,0.355,0.082),vec3(0.248,0.128,0.017),0x24263f,RAW);
    for s in [-1.,1.]{
        m.ball(vec3(s*0.057,0.363,0.093),vec3(0.027,0.034,0.012),0x9cffff,EMIT,10);
        m.ball(vec3(s*0.14,0.355,0.),vec3(0.019,0.045,0.049),enamel,METAL,8);
    }
}
fn bed(o:&mut Chunk,g:&Genome,l:&Layout){
    let p=Vec3::from(l.bed);let m=&mut o.mesh;
    let h=if g.kind==Kind::Home{0.}else{0.257};
    let p=p+vy(h);let c=l.wood;
    m.block(p+vy(0.268),vec3(1.12,0.19,2.04),c,WOOD);
    for x in [-0.524,0.524]{for z in [-0.974,0.974]{
        let y=if z<0.{0.92}else{0.52};
        m.block(p+vec3(x,y*0.5,z),vec3(0.082,y,0.079),c,WOOD);
        m.ball(p+vec3(x,y,z),Vec3::splat(0.063),tint(c,1.25),WOOD,12);
    }}
    m.block(p+vec3(0.,0.574,-0.98),vec3(1.045,0.497,0.066),c,WOOD);
    m.block(p+vec3(0.,0.816,-0.98),vec3(1.127,0.077,0.096),tint(c,1.18),WOOD);
    m.block(p+vy(0.478),vec3(1.083,0.255,1.935),0xd6c6af,FABRIC);
    m.ellipsoid(p+vec3(0.024,0.668,-0.641),vec3(0.491,0.146,0.286),Quat::from_rotation_x(0.19),IVORY,FABRIC,24);
    // Quilt sampled as a drape around the mattress, with stitched bands.
    let f=|i:i32,j:i32|{
        let x=i as f32/13.;let z=j as f32/24.;
        p+vec3(0.562*(x*1.35).clamp(-1.,1.)+0.026*x,0.651+0.012*(x*11.+z*8.).sin()+0.008*(x*29.-z*6.).cos()-0.273*smooth(0.736,1.,x.abs())-0.247*smooth(0.872,1.,z),-0.291+1.325*z+0.014*x)
    };
    for i in -13..13{for j in 0..24{
        let color=match j{0..=2=>0xdaa75b,3|6|17|20=>0xf2ce88,4|5|18|19=>0xad5838,_=>if i%5==0{tint(l.quilt,1.16)}else{l.quilt}};
        m.quad([f(i,j),f(i,j+1),f(i+1,j+1),f(i+1,j)],color,FABRIC);
        if j==11&&i%3==0&&i.abs()<10{star(m,f(i,j)+vy(0.018),vx(0.034),vz(0.068),IVORY,FABRIC,4);}
    }}
    let start=m.index();toy(m,Vec3::ZERO);
    m.transform(start,p+vec3(0.287,0.701,-0.376),rot(-0.78),Vec3::splat(0.91));
    let start=m.index();robot(m);m.transform(start,p+vec3(-0.19,0.659,-0.096),rot(-0.94),Vec3::splat(0.86));
    o.wall(p+vy(0.29),vec3(1.156,0.617,2.044));o.object(p+vy(0.55),vec3(1.19,0.412,2.115),Action::Sit,4);
}
fn bookshelf(o:&mut Chunk,l:&Layout){
    let p=Vec3::from(l.shelf);let m=&mut o.mesh;
    let mut r=Rng::new(417);let c=tint(l.wood,0.88);
    m.block(p+vec3(0.,0.804,-0.151),vec3(1.074,1.61,0.066),tint(c,0.47),WOOD);
    for s in [-1.,1.]{m.block(p+vec3(s*0.504,0.826,0.),vec3(0.056,1.64,0.347),c,WOOD);}
    for i in 0..=4{
        let y=0.094+i as f32*0.382;
        m.block(p+vy(y),vec3(if i==4{1.106}else{1.04},0.049,0.36),tint(c,1.18),WOOD);
        if i==4{break}
        let q=p+vec3(-0.463,y+0.025,-0.063);
        let width=[0.924,0.641,0.5,0.39][i];
        books(m,&mut r,q,width,0.306);
        if i==1{m.block(q+vec3(0.802,0.11,0.118),vec3(0.203,0.219,0.211),0xb96a46,WOOD);}
        if i==2{for j in 0..4{
            m.obb(q+vec3(0.711,0.031+j as f32*0.054,0.115),vec3(0.318,0.052,0.165),rot(r.range(-0.2,0.2)),BOOKS[j+5],FABRIC);
        }}
        if i==3{plant(m,&mut r,q+vec3(0.704,0.,0.072),0.73,0xac5a3b);}
    }
    plant(m,&mut r,p+vec3(0.296,1.648,0.),1.25,0xc97747);
    for i in 0..3{
        let a=p+vec3(-0.399+0.146*i as f32,1.721,0.015);
        m.obb(a,vec3(0.141,0.143,0.145),rot(i as f32*0.11),BOOKS[i+1],WOOD);
        star(m,a+vz(0.084),vx(0.045),vy(0.045),IVORY,WOOD,5);
    }
    o.wall(p+vy(0.84),vec3(1.08,1.69,0.42));
    let clock=vec3(1.463,0.773,-1.09);
    table(&mut o.mesh,vec3(1.463,-0.031,-1.09),0.698,0.533,l.wood);
    o.mesh.block(clock+vy(0.099),vec3(0.483,0.199,0.208),0x402b29,WOOD);
    o.mesh.block(clock+vec3(0.,0.1,0.105),vec3(0.441,0.139,0.023),0x0d101a,RAW);
    o.wall(clock-vy(0.364),vec3(0.716,0.814,0.556));
    o.object(clock+vy(0.099),vec3(0.58,0.28,0.34),Action::Clock,12);
}
fn ornaments(o:&mut Chunk,g:&Genome,l:&Layout){
    let m=&mut o.mesh;let mut r=Rng::new(647);
    let a=vec3(-1.52,1.728,-2.422);painting(m,a,0.837,1.11,0.,523);
    painting(m,vec3(1.426,2.169,-2.423),0.573,0.589,0.,83);
    painting(m,vec3(2.154,1.724,0.193),0.92,1.104,-HALF_PI,174);
    painting(m,vec3(2.154,1.889,1.23),0.53,0.654,-HALF_PI,123);
    if g.kind==Kind::Home{painting(m,vec3(-1.416,1.84,2.416),0.797,0.907,PI,43);}
    for _ in 0..36{
        let x=r.range(-2.,2.);let z=r.range(-2.,2.);
        let size=r.range(0.024,0.083);
        star(m,vec3(x,l.ceiling-0.009,z),vx(size),vz(size),if g.kind==Kind::Home{0xe7dd95}else{g.accent},SOFT,5);
    }
    // A hand-strung strand of lights slackens between its pins.
    let pins=[vec3(-2.14,2.62,-0.84),vec3(-0.756,2.56,-1.47),vec3(0.919,2.692,-1.584),vec3(2.065,2.61,-1.266),vec3(2.09,2.73,1.677)];
    for pair in pins.windows(2){
        let mut prev=pair[0];let count=(pair[1].distance(prev)*6.1) as i32;
        for i in 1..=count{
            let t=i as f32/count as f32;
            let a=pair[0].lerp(pair[1],t)-vy(0.862*t*(1.-t));
            m.rod(prev,a,0.004,DARK,RAW,5);m.rod(a,a-vy(0.037),0.014,0x584538,RAW,6);
            let color=if g.kind==Kind::Home{r.pick(&[0xffbc63,0xffdd7a,0xffdf99,0xff9645])}else{r.pick(&[0x79eafd,g.accent,0xc48afc])};
            m.ball(a-vy(0.052),vec3(0.021,0.032,0.021),color,NEON,9);prev=a;
        }
    }
    let c=vec3(-1.446,0.02,-1.706);
    m.block(c+vy(0.226),vec3(0.796,0.444,0.572),0x986340,WOOD);
    for i in [-1.,1.]{m.block(c+vec3(i*0.281,0.243,0.),vec3(0.058,0.471,0.59),0x533327,WOOD);}
    m.block(c+vy(0.474),vec3(0.832,0.058,0.601),0x714731,WOOD);
    for i in 0..6{
        let q=c+vec3(r.range(-0.254,0.12),0.572+i as f32*0.044,0.023);
        m.obb(q,vec3(0.242,0.043,0.24),rot(r.range(-0.4,0.4)),BOOKS[i],FABRIC);
    }
    // Brass & walnut music box (X40.2 leitmotif prop) + Room Zero hobby vignette (X57.3)
    let mbox=vec3(l.shelf[0]-0.18,1.652,l.shelf[2]+0.03);
    m.block(mbox+vy(0.032),vec3(0.14,0.064,0.10),0x523121,WOOD);
    m.block(mbox+vec3(0.,0.064,-0.042),vec3(0.14,0.014,0.092),0x69422b,WOOD);
    m.rod(mbox+vy(0.048),mbox+vx(0.055)+vy(0.048),0.011,l.brass,METAL,8);
    match g.hobby%6{
        1=>{ // Small corner brass telescope aimed toward window
            let tp=vec3(-1.68,0.,1.55);
            for k in 0..3{let a=k as f32*TAU/3.;m.rod(tp+vec3(a.cos()*0.28,0.,a.sin()*0.28),tp+vy(1.08),0.014,0x493124,WOOD,6);}
            m.rod(tp+vy(1.08),tp+vec3(-0.34,1.22,-0.16),0.028,l.brass,METAL,10);
        }
        2=>{ // Acoustic guitar resting near the bookshelf
            let gp=vec3(0.74,0.42,1.98);
            m.ball(gp,vec3(0.18,0.24,0.06),0xa96738,WOOD,12);
            m.rod(gp+vy(0.2),gp+vy(0.72),0.024,0x4b2c1d,WOOD,6);
        }
        3=>{ // Wooden model sail-boat on the trunk
            m.obb(c+vec3(0.18,0.54,0.),vec3(0.24,0.06,0.09),Quat::IDENTITY,0x6e442b,WOOD);
            m.tri(c+vec3(0.18,0.58,0.),c+vec3(0.18,0.84,0.),c+vec3(0.32,0.62,0.),IVORY,FABRIC);
        }
        4=>{ // Vintage camera on desk corner
            let cam=Vec3::from(l.desk)+vec3(-0.18,0.82,-0.58);
            m.block(cam,vec3(0.11,0.075,0.06),0x26262a,METAL);
            m.rod(cam,cam+vx(0.05),0.024,0xbabec5,GLASS,10);
        }
        5=>{ // Globe beside bed
            let gl=vec3(1.88,0.86,0.12);
            m.rod(gl-vy(0.18),gl,0.015,l.brass,METAL,8);
            m.ball(gl,Vec3::splat(0.12),0x4f7894,RAW,14);
        }
        _=>{}
    }
    o.wall(c+vy(0.25),vec3(0.853,0.52,0.611));
    o.object(vy(l.ceiling-0.05),vec3(4.,0.12,4.),Action::Stars,13);
    o.object(vec3(1.49,1.87,-0.877),vec3(0.0,0.0,0.0),Action::Listen,14);
}
pub fn bedroom(g:&Genome)->Chunk{
    let mut o=Chunk::default();let l=Layout::load(g);o.mesh.reserve(50000);
    walls(&mut o,g,&l);window(&mut o,g,&l);desk(&mut o,g,&l);bed(&mut o,g,&l);
    bookshelf(&mut o,&l);ornaments(&mut o,g,&l);
    door::wardrobe(&mut o,g,&l);door::hallway(&mut o,g,&l);
    o.object(vec3(-1.709,0.895,0.335),vec3(0.166,0.226,0.167),Action::Pick,8);
    if g.kind==Kind::Parallel{
        o.light(vec3(1.37,0.48,0.33),g.accent,2.3,2.5);
        o.light(vec3(-0.46,1.89,-0.99),0xa88bff,1.9,3.99);
        o.light(vec3(0.0,1.317,2.032),0x66ccff,1.68,2.06);
    }else{
        o.light(vec3(1.27,2.194,-1.428),0xff9b34,1.23,2.47);
        o.light(vec3(-1.746,1.603,0.18),0xffdb9c,1.65,3.43);
        o.light(vec3(-0.875,2.331,-1.486),0xff9a35,0.81,1.686);
    }
    o
}
pub fn cup(m:&mut Mesh,p:Vec3,angle:f32){
    let i=m.index();let c=0x3e97a2;
    m.tube(-vy(0.066),vy(0.067),0.047,0.059,c,RAW,18);
    m.rod(vy(0.063),vy(0.069),0.06,IVORY,RAW,18);
    m.rod(vy(0.069),vy(0.07),0.052,0x36201a,RAW,18);
    m.ring(vx(0.061),Vec3::Z,0.038,0.007,c,RAW,20);
    star(m,vz(0.056),vx(0.028),vy(0.028),IVORY,RAW,5);m.transform(i,p,rot(angle),Vec3::ONE);
}
fn digit(m:&mut Mesh,p:Vec3,n:usize,col:u32){
    let bits=[0x3f,6,0x5b,0x4f,0x66,0x6d,0x7d,7,0x7f,0x6f][n];
    for (i,(x,y)) in [(0,1),(1,1),(1,-1),(0,-1),(-1,-1),(-1,1),(0,0)].into_iter().enumerate(){
        let lit=bits&(1<<i)!=0;
        let size=if x==0{vec3(0.043,0.008,0.005)}else{vec3(0.008,0.041,0.005)};
        m.block(p+vec3(x as f32*0.025,y as f32*if x==0{0.048}else{0.024},0.),size,if lit{col}else{0x341f2a},if lit{EMIT}else{RAW});
    }
}
pub fn animate(m:&mut Mesh,g:&Genome,l:&Layout,state:&RoomState,t:f32){
    door::animate(m,g,l,state);
    let home=g.kind==Kind::Home;let color=if home{0xff5c32}else{g.accent};
    let a=vec3(1.463,0.873,-0.967);
    let minute=if t%60.>51.{5}else{4};
    for (i,n) in (if home{[1,6,4,minute]}else{[1,6,4,4]}).into_iter().enumerate(){
        digit(m,a+vx([-0.137,-0.061,0.054,0.131][i]),n,color);
    }
    if t.fract()<0.68{for s in [-1.,1.]{m.block(a+vy(s*0.026),Vec3::splat(0.01),color,NEON);}}
    let p=Vec3::from(l.desk)+vec3(0.352+0.288*ease(state.drawer),0.595,0.53);
    m.block(p,vec3(0.039,0.173,0.451),l.wood,WOOD);m.ball(p+vx(0.037),Vec3::splat(0.027),l.brass,METAL,10);
    if state.drawer>0.0{
        m.block(p+vec3(-0.17,-0.06,0.),vec3(0.341,0.018,0.424),l.wood,WOOD);
        for s in [-1.,1.]{m.block(p+vec3(-0.17,0.0,0.207*s),vec3(0.34,0.134,0.015),l.wood,WOOD);}
        m.obb(p+vec3(-0.13,-0.043,0.),vec3(0.16,0.016,0.247),rot(0.18),IVORY,PAPER);
    }
    if !state.held{cup(m,vec3(-1.709,0.849,0.335),0.75);}
    let mut r=Rng::new(174);
    for _ in 0..228{
        let p=vec3(r.range(-2.,2.),r.range(0.17,2.694),r.range(-1.756,2.27));
        let size=r.range(0.0008,0.0031)*if home{1.}else{1.55};
        m.crystal(p,Vec3::splat(size),if home{0xffd989}else{g.accent},DUST);
    }
    if home&&g.world_key!=WorldKey::ZERO{
        let col=match g.season%4{0=>0xf5c8d8,1=>0xe6f0ff,2=>0xd17335,_=>0xebf5ff};
        for i in 0..48{
            let h=(i as f32*1.37+t*if g.season%4==3{0.42}else{0.71}).rem_euclid(5.0);
            let p=vec3(-3.2-r.range(0.,6.5),3.2-h,r.range(-4.,4.5)+(t+i as f32).sin()*0.18);
            m.crystal(p,Vec3::splat(if g.season%4==3{0.018}else{0.024}),col,SOFT);
        }
    }
    let phase=(t+4.)%47.;
    if phase<9.{
        let p=vec3(-5.982,2.23+0.14*(phase*2.).sin(),(phase-4.5)*1.17);
        let v=0.134*(t*10.).sin();
        for side in [-1.,1.]{m.tri(p-vz(0.096),p+vz(0.035),p+vec3(0.237*side,v,0.051),0x2d2538,RAW);}
    }
    if !home||state.stare==Some(Action::Stars){
        let k=if home{state.leak}else{1.};
        for i in 0..168{
            let rad=0.13+1.68*(i as f32/168.).sqrt();let angle=rad*4.+(i%3)as f32*TAU/3.+r.range(-0.27,0.27)+t*0.117;
            let p=polar(angle,rad)+vy(2.65+r.range(-0.065,0.065)-rad*0.044);
            m.crystal(p,Vec3::splat(k*r.range(0.002,0.017)),r.pick(&[g.accent,0xd9ddff,0xffcb85]),NEON);
        }
    }
    if !home{
        for i in 0..12{
            let a=i as f32*TAU/12.+t*0.147;let p=vec3(1.417,1.85,0.095)+polar(a,0.473)+vy(a.sin()*0.37);
            m.obb(p,vec3(0.14,0.039,0.227),rot(a)*Quat::from_rotation_x(a*2.),BOOKS[i],PAPER);
        }
    }
    if state.stare==Some(Action::Paper)||!home{
        for j in 0..5{
            let a=t*1.86+j as f32;let amp=if home{state.leak}else{1.};
            let q=vec3(-1.645,0.847,0.19)+polar(a,0.172)+vy((0.263+a.sin()*0.119)*amp);
            for s in [-1.,1.]{m.tri(q-vz(0.05),q+vz(0.03),q+vec3(s*0.081,0.081*(a*5.).sin(),0.017)*amp,IVORY,SOFT);}
        }
    }
}
