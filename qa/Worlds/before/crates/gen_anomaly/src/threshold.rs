//! Objects with a second camera behind their surface.
//! All dimensions are local to the foot of the threshold. The aperture remains
//! unobstructed at eye height even when the decorative shell is very irregular.
use super::*;
const INK:u32=0x19172c;
const HONEY:u32=0xd59b47;
const PALE:u32=0xffda89;
const LIGHT:u32=0xffedbd;
const FRAME:u32=0x392330;
const IVORY:u32=0xe4d8b1;
const IRON:u32=0x353040;

fn disc(m:&mut Mesh,p:Vec3,rx:f32,ry:f32,c:u32,mat:u8,n:u32){
    let mut a=p+vx(rx);
    for i in 1..=n{let(s,t)=(TAU*i as f32/n as f32).sin_cos();let b=p+vec3(t*rx,s*ry,0.);
        m.tri(p,a,b,c,mat);a=b;}
}
fn oval(m:&mut Mesh,p:Vec3,rx:f32,ry:f32,w:f32,c:u32,mat:u8,n:u32){
    let mut before=vec2(1.,0.);
    let v=|u:Vec2,k:f32|p+vec3(u.x*(rx+k),u.y*(ry+k),0.);
    for i in 1..=n{
        let u=Vec2::from_angle(i as f32*TAU/n as f32);
        m.quad([v(before,-w),v(before,w),v(u,w),v(u,-w)],c,mat);
        before=u;
    }
}
fn bolt(m:&mut Mesh,p:Vec3,r:f32,c:u32){m.rod(p,p+vz(0.066),r,c,METAL,6);}
fn panel(m:&mut Mesh,p:Vec3,w:f32,h:f32,c:u32){
    m.face(p,vx(w*0.5),vy(h*0.5),c,PORTAL);
}
fn jewel(m:&mut Mesh,p:Vec3,r:f32,c:u32){
    for sign in [-1.,1.]{
        m.tri(p+vx(sign*0.24*r),p+vy(r),p-vy(r),c,EMIT);
        m.tri(p+vy(sign*0.22*r),p+vx(0.8*r),p-vx(0.8*r),c,EMIT);
    }
}
fn pixel(m:&mut Mesh,a:Vec3,g:&Genome,r:&mut Rng){
    let side=|x:f32|a+vx(x);
    let c=blend(0x67f7c3,g.accent,0.32);
    let wood=shade(0x673832,g.id,0.18);
    // Hollow trunk, viewed through a shifting rectangular tile field.
    panel(m,a+vec3(0.,1.405,-0.128),2.05,2.81,c);
    panel(m,a+vec3(0.,2.97,-0.128),1.37,0.32,c);
    for s in [-1.,1.]{
        for z in -1..=1{
            for i in 0..5{
                let x=i as f32*0.378;
                let k=(if i==0{3.91}else{r.range(4.75,6.4)})-z as f32*0.2;
                let p=side(s*(1.192+x))+vz(z as f32*0.6);
                m.block(p+vy(k*0.48),vec3(0.393,k*1.12,0.603),tint(wood,r.range(0.72,1.28)),PIXEL);
                if z==1{
                    for _ in 0..4{
                        m.block(p+vec3(r.range(-0.14,0.14),r.range(0.1,k),0.329),vec3(0.082,r.range(0.14,0.52),0.063),tint(wood,r.range(0.43,0.69)),PIXEL);
                    }
                    let k=r.range(0.24,0.96);let v=r.range(0.1,0.86);
                    m.block(p+vec3(0.,k*0.5,0.62),vec3(0.42,k,v+0.66),wood,PIXEL);
                    m.block(p+vec3(0.,k,0.62),vec3(0.44,0.158,v+0.7),g.leaf,PIXEL);
                }
            }
        }
        m.block(a+vec3(s*0.866,3.098,0.105),vec3(0.348,0.582,0.822),wood,PIXEL);
        let q=a+vec3(s*1.04,1.4,-0.077);
        m.block(q,vec3(0.084,2.79,0.08),c,EMIT);
        for j in 0..3{
            let p=a+vec3(s*r.range(1.3,2.31),0.75+j as f32*0.66,1.);
            m.block(p,vec3(0.69,0.16,0.49),if j==1{0xf65837}else{0xe5864c},PIXEL);
            m.block(p+vy(0.13),vec3(0.413,0.12,0.31),0xffcd8c,PIXEL);
        }
    }
    m.block(a+vy(4.536),vec3(2.15,2.788,1.76),wood,PIXEL);
    for i in -5i32..=5{
        let h=4.4+r.range(0.31,1.31);
        let q=a+vec3(i as f32*0.639,h,0.94);
        m.block(q,vec3(1.42,r.range(1.31,2.2),r.range(1.53,3.41)),r.pick(&[g.leaf,0x60ab34,0x95cb46,0x389344]),PIXEL);
        let n=if i.abs()<2{r.index(2)}else{2+r.index(8)};
        for j in 0..n{
            let q=q+vec3(0.121*(j%2)as f32,-0.73-j as f32*0.319,1.246);
            m.block(q,vec3(0.24,0.34,0.26),if j+1==n{c}else{0x51a135},if j+1==n{EMIT}else{PIXEL});
        }
    }
    // An eight-point rune shared with the bedroom.
    for (i,row) in [4u8,4,14,31,14,4,4].iter().copied().enumerate(){
        for k in 0..5{if (row>>k)&1==1{
            m.block(a+vec3((k as f32-2.)*0.106,3.702+(i as f32-3.)*0.103,1.04),Vec3::splat(0.109),PALE,EMIT);
        }}
    }
}
fn shrine(m:&mut Mesh,a:Vec3,g:&Genome,r:&mut Rng){
    let red=shade(0xa93b29,g.id,0.21);
    let stone=0x514857;
    let c=blend(g.accent,0xffc165,0.47);
    panel(m,a+vec3(0.,1.491,-0.204),2.182,2.998,c);
    for s in [-1.,1.]{
        let p=a+vx(s*1.314);
        m.tube(p-vy(0.07),p+vy(4.36),0.252,0.172,red,WOOD,13);
        for (y,w,h,col) in [(0.,0.42,0.21,stone),(0.2,0.32,0.38,stone),(0.548,0.34,0.066,HONEY),(0.675,0.251,0.046,HONEY),(2.25,0.257,0.066,HONEY),(2.35,0.257,0.046,INK),(3.59,0.27,0.17,HONEY),(3.98,0.3,0.22,IRON)]{
            m.rod(p+vy(y),p+vy(y+h),w,col,METAL,12);
        }
        let lamp=a+vec3(s*2.092,2.574,0.021);
        m.rod(lamp,lamp+vy(1.46),0.016,FRAME,WOOD,5);
        m.ball(lamp,vec3(0.226,0.381,0.226),0xff8631,EMIT,12);
        for j in -3..=3{let y=j as f32*0.078;
            m.ring(lamp+vy(y),Vec3::Y,0.226*(1.-(y/0.382).powi(2)).sqrt(),0.012,red,WOOD,16);}
        for y in [-0.314,0.314]{m.rod(lamp+vy(y-0.041),lamp+vy(y+0.049),0.159,FRAME,WOOD,10);}
        m.rod(lamp-vy(0.326),lamp-vy(0.626),0.016,c,EMIT,6);
        let stone_base=a+vec3(s*2.32,0.,1.26);
        for (y,h,w) in [(0.12,0.39,0.792),(0.51,0.639,0.376),(0.872,0.112,0.736),(0.965,0.09,0.546),(1.357,0.14,0.753),(1.471,0.091,0.594)]{
            m.block(stone_base+vy(y),vec3(w,h,w),stone,ROCK);}
        m.block(stone_base+vy(1.136),vec3(0.45,0.339,0.45),0xffbf55,EMIT);
        for x in [-0.21,0.21]{for z in [-0.21,0.21]{m.block(stone_base+vec3(x,1.172,z),vec3(0.062,0.363,0.062),stone,ROCK);}}
        m.tube(stone_base+vy(1.52),stone_base+vy(1.99),0.462,0.051,stone,ROCK,4);
        for i in 0..4{
            let p=a+vec3(s*(1.49+i as f32*0.41),3.78+i as f32*0.072,0.);
            m.block(p,vec3(0.256,0.79,0.73),red,WOOD);
        }
    }
    m.block(a+vy(3.119),vec3(3.926,0.189,0.36),red,WOOD);
    m.block(a+vy(3.914),vec3(4.935,0.301,0.731),red,WOOD);
    m.block(a+vy(4.119),vec3(5.267,0.131,0.867),HONEY,METAL);
    for i in -17..=17{
        let x=i as f32*0.171;let p=a+vec3(x,4.24+0.071*x*x,0.);
        let q=Quat::from_rotation_z(0.14*x);
        m.obb(p,vec3(0.221,0.209,1.42),q,0x294052,TILE);
        m.rod(p+vy(0.113)-vz(0.72),p+vy(0.113)+vz(0.724),0.059,0x345769,TILE,8);
        m.obb(p+vy(0.24),vec3(0.239,0.13,0.25),q,0x426071,TILE);
    }
    m.block(a+vec3(0.,3.622,0.389),vec3(0.61,0.933,0.116),HONEY,METAL);
    m.block(a+vec3(0.,3.622,0.46),vec3(0.524,0.828,0.056),0x26313a,WOOD);
    jewel(m,a+vec3(0.,3.61,0.492),0.278,PALE);
    let q=a+vec3(0.,3.128,0.245);
    m.arc(q-vx(1.318),q-vy(0.63),q+vx(1.318),0.027,0xfac77c,FABRIC,22);
    for i in -4..=4{
        let x=i as f32*0.25;let v=q+vec3(x,-0.314*(1.-(x/1.318).powi(2)),0.043);
        for k in 0..3{
            let d=if k%2==0{0.49}else{-0.49};
            m.obb(v+vec3(0.034*(k%2)as f32,-0.052-k as f32*0.091,0.018*k as f32),vec3(0.097,0.143,0.012),Quat::from_rotation_z(d),if r.chance(0.9){IVORY}else{PALE},PAPER);
        }
    }
}
fn hollow(m:&mut Mesh,a:Vec3,g:&Genome,r:&mut Rng){
    let coral=g.family==15;
    let mushroom=matches!(g.family,12|21);
    let color=if coral||mushroom{g.accent}else{0xf6c98a};
    let bark=if coral{g.leaf}else if mushroom{0xc7978a}else{blend(0x604236,g.earth,0.29)};
    let center=a+vy(1.53);
    disc(m,center,1.22,1.79,color,PORTAL,38);
    for s in [-1.,1.]{
        let start=a+vx(s*1.317);
        for j in 0..4{
            let q=start+vec3(s*j as f32*0.304,-0.29,r.range(-0.45,0.45));
            let top=a+vec3(s*r.range(0.02,0.46),3.38+j as f32*0.273,r.range(-0.31,0.21));
            m.arc(q,q+vec3(s*0.52,3.45,0.02),top,0.226,bark,BARK,10);
            for _ in 0..3{
                let p=q+vec3(s*r.range(0.02,0.76),r.range(1.,3.92),0.37);
                let h=r.range(0.24,1.42);let d=vec3(s*r.range(0.2,0.85),h,0.24);
                m.tube(p,p+d,0.119,0.04,bark,BARK,8);
                if mushroom{
                    m.tube(p+d-vy(0.074),p+d+vy(0.33),0.454,0.13,color,CRYSTAL,10);
                    m.rod(p+d-vy(0.091),p+d-vy(0.041),0.434,IVORY,EMIT,10);
                }else if coral{m.ball(p+d,Vec3::splat(0.186),color,EMIT,8);}
                else{m.ball(p+d,vec3(0.62,0.39,0.6),shade(g.leaf,r.u64(),0.31),LEAF,8);}
            }
        }
        for _ in 0..6{
            let q=a+vec3(s*r.range(1.12,2.8),0.,r.range(0.28,1.49));let h=r.range(0.16,0.79);
            m.tube(q-vy(0.39),q+vy(h),0.12,0.05,bark,BARK,8);m.ball(q+vy(h),vec3(0.216,0.116,0.22),color,EMIT,7);
        }
    }
    oval(m,center+vz(0.021),1.165,1.739,0.018,color,EMIT,46);
}
fn arcade(m:&mut Mesh,a:Vec3,g:&Genome,r:&mut Rng){
    let ink=0x171428;
    let cyan=blend(0x37ddff,g.accent,0.14);let pink=0xff3b73;
    let c=r.pick(&[cyan,pink]);
    let screen=a+vec3(0.,1.67,-0.078);
    panel(m,screen,1.853,2.279,c);
    for s in [-1.,1.]{
        let q=a+vec3(s*1.057,1.696,-0.297);
        m.block(q,vec3(0.292,3.371,1.294),ink,METAL);
        m.block(q+vz(0.662),vec3(0.165,3.376,0.066),0x4d396b,METAL);
        m.block(q+vz(0.7),vec3(0.052,3.376,0.048),cyan,NEON);
        m.block(q+vec3(-s*0.141,0.032,0.237),vec3(0.059,2.269,0.067),pink,NEON);
        for j in 0..4{
            let p=q+vec3(s*0.159,0.1+j as f32*0.173,0.207);
            m.obb(p,vec3(0.024,0.068,0.61),Quat::from_rotation_x(-0.38),c,NEON);
        }
    }
    // Intentionally knee-high to step over when crossing.
    m.block(a+vy(0.246),vec3(1.99,0.573,0.728),ink,METAL);
    m.obb(a+vec3(0.,0.581,0.263),vec3(1.946,0.174,0.651),Quat::from_rotation_x(0.26),0x614a89,METAL);
    for x in [-0.556,0.388]{
        let p=a+vec3(x,0.71,0.365);
        m.rod(p,p+vy(0.174),0.034,0x958ca5,METAL,7);
        m.ball(p+vy(0.189),Vec3::splat(0.082),pink,EMIT,9);
        for j in 0..3{let d=p+vx(0.146+j as f32*0.112);
            m.rod(d-vy(0.076),d+vy(0.01),0.047,if j==2{pink}else{cyan},EMIT,7);}
    }
    m.block(a+vec3(0.,3.091,0.026),vec3(2.437,0.618,1.46),ink,METAL);
    let p=a+vec3(0.,3.082,0.768);
    for s in [-1.,1.]{
        m.block(p+vy(0.261*s),vec3(2.424,0.039,0.048),pink,NEON);
        for k in 0..3{
            let v=p+vx(s*(0.45+k as f32*0.183));
            m.beam(v+vy(0.132),v-vx(s*0.118),0.062,0.052,cyan,NEON);
            m.beam(v-vy(0.132),v-vx(s*0.118),0.062,0.052,cyan,NEON);
        }
        m.block(a+vec3(0.,0.108+s*0.039,0.376),vec3(1.732,0.024,0.013),c,EMIT);
    }
    jewel(m,p+vz(0.048),0.19,PALE);
}
fn tv(m:&mut Mesh,a:Vec3,g:&Genome,r:&mut Rng){
    let c=blend(0x655040,g.earth,0.25);
    let p=a+vec3(-0.124,1.399,0.313);
    panel(m,p,1.96,1.576,IVORY);
    for s in [-1.,1.]{
        m.block(p+vec3(s*1.084,0.,-0.471),vec3(0.213,1.99,0.976),c,WOOD);
        m.block(p+vec3(0.,s*0.889,-0.471),vec3(2.344,0.222,0.976),c,WOOD);
        m.block(p+vx(s*0.979),vec3(0.046,1.609,0.104),IRON,METAL);
        m.block(p+vy(s*0.801),vec3(1.959,0.035,0.122),IRON,METAL);
        for t in [-1.,1.]{
            m.beam(a+vec3(0.912*s,-0.064,0.482*t-0.16),a+vec3(0.823*s,0.495,0.342*t-0.17),0.109,0.109,c,WOOD);
        }
        m.rod(p+vec3(0.,0.982,-0.388),p+vec3(0.94*s,1.832,-0.4),0.013,0x826351,METAL,6);
        m.ball(p+vec3(0.94*s,1.832,-0.4),Vec3::splat(0.036),PALE,EMIT,6);
    }
    let q=p+vx(1.35);
    m.block(q-vz(0.476),vec3(0.411,2.,1.005),0x8f8065,METAL);
    for y in [0.54,0.17]{m.rod(q+vy(y),q+vy(y)+vz(0.112),0.148,IRON,METAL,14);
        m.block(q+vec3(0.034,y+0.059,0.119),vec3(0.021,0.084,0.025),PALE,EMIT);}
    for i in 0..12{m.block(q+vec3(0.,-0.111-i as f32*0.056,0.043),vec3(0.283,0.021,0.038),INK,METAL);}
    for j in 0..8{
        let x=r.range(-1.06,0.85);let p=a+vec3(x,2.401,0.382);
        let end=p+vec3(0.168*r.range(-1.,1.),-r.range(0.084,0.855),0.064);
        m.rod(p,end,0.012,0x40502c,BARK,4);
        for i in 0..4{m.ball(p.lerp(end,i as f32*0.33),vec3(0.086,0.06,0.055),r.pick(&[0x7e8c47,0x587045]),LEAF,6);}
        if j<5{
            let q=a+vec3(r.pick(&[-1.,1.])*r.range(1.617,2.347),r.range(0.0,0.131),r.range(-1.42,0.4));
            m.obb(q,vec3(0.757,0.58,0.655),r.rotation(),r.pick(&[0x725545,0x6c6e69,0x9b8c74]),ROCK);
        }
    }
}
fn clock(m:&mut Mesh,a:Vec3,g:&Genome,r:&mut Rng){
    let p=a+vy(1.647);
    let trim=shade(HONEY,g.id,0.11);
    disc(m,p,1.34,1.34,PALE,PORTAL,48);
    for (rad,w,z,col,mat) in [(1.342,0.038,0.021,PALE,EMIT),(1.498,0.131,0.035,0x643c29,METAL),(1.633,0.056,0.041,trim,METAL),(1.782,0.111,0.014,IRON,METAL),(1.922,0.058,0.031,trim,METAL)]{
        m.ring(p+vz(z),Vec3::Z,rad,w,col,mat,52);}
    for i in 0..60{
        let q=Quat::from_rotation_z(TAU*i as f32/60.);
        let main=i%5==0;
        m.obb(p+q*vy(1.501)+vz(0.119),vec3(if main{0.061}else{0.026},if main{0.224}else{0.096},0.038),q,if main{PALE}else{trim},if main{EMIT}else{METAL});
        if i%3==0{bolt(m,p+q*vy(1.777)+vz(0.132),0.065,trim);}
        if i%2==0{m.obb(p+q*vy(2.017),vec3(0.173,0.204,0.391),q,trim,METAL);}
    }
    for s in [-1.,1.]{
        for j in 0..2{
            let h=r.range(1.58,2.57);let q=a+vec3(s*(1.71+j as f32*0.267),0.,-0.182);
            m.rod(q-vy(0.061),q+vy(h),0.113,trim,METAL,10);
            for y in [0.271,0.83,h-0.066]{m.rod(q+vy(y-0.066),q+vy(y+0.066),0.151,IRON,METAL,10);}
            m.arc(q+vy(h),q+vy(h+0.54),q+vy(h+0.54)-vx(s*0.711),0.095,trim,METAL,8);
        }
        m.block(a+vec3(s*1.382,0.421,0.),vec3(0.724,0.861,0.81),FRAME,WOOD);
    }
    let q=p+vy(1.799);
    m.ring(q,Vec3::Z,0.417,0.044,trim,METAL,24);jewel(m,q+vz(0.116),0.209,PALE);
}
fn lift(m:&mut Mesh,a:Vec3,g:&Genome){
    let c=blend(g.accent,0xedf9ff,0.59);
    panel(m,a+vy(1.47),2.016,2.939,c);
    for s in [-1.,1.]{
        let p=a+vec3(s*1.259,1.663,0.);
        m.block(p,vec3(0.511,3.378,1.427),0x304159,METAL);
        m.block(p+vz(0.723),vec3(0.312,3.35,0.082),0x8ea3b7,METAL);
        m.block(p+vec3(-s*0.173,0.,0.701),vec3(0.04,3.271,0.033),c,EMIT);
        m.block(p+vec3(s*0.19,1.43,0.),vec3(0.105,31.,0.109),INK,METAL);
        if s>0.{
            m.block(p+vz(0.798),vec3(0.231,0.595,0.07),INK,METAL);
            for k in [-1.,1.]{bolt(m,p+vy(k*0.119)+vz(0.846),0.061,HONEY);}
        }
    }
    m.block(a+vec3(0.,3.19,0.041),vec3(3.109,0.521,1.536),IRON,METAL);
    let q=a+vec3(0.,3.188,0.856);
    for s in [-1.,1.]{m.ring(q+vx(0.136*s),Vec3::Z,0.137,0.018,c,NEON,20);}
    m.block(q+vx(0.457),vec3(0.176,0.028,0.052),c,NEON);
    m.block(q+vx(0.457),vec3(0.028,0.176,0.052),c,NEON);
    m.block(q+vx(0.646),vec3(0.034,0.192,0.052),c,NEON);
}
fn mirror(m:&mut Mesh,a:Vec3,g:&Genome){
    let p=a+vy(1.557);let c=blend(HONEY,g.accent,0.17);
    disc(m,p,1.033,1.496,0x98c8e4,PORTAL,42);
    for (x,y,w,z,col) in [(1.048,1.479,0.045,0.038,LIGHT),(1.148,1.587,0.078,0.063,FRAME),(1.251,1.685,0.054,0.084,c)]{
        oval(m,p+vz(z),x,y,w,col,METAL,44);}
    for i in 0..40{
        let(s,t)=(i as f32*TAU/40.).sin_cos();
        m.ball(p+vec3(1.157*t,1.584*s,0.165),vec3(0.037,0.037,0.025),c,METAL,6);}
    for s in [-1.,1.]{
        let q=p+vx(s*1.33);
        m.rod(q-vy(1.5),q+vy(0.34),0.069,FRAME,WOOD,8);
        m.arc(q-vy(1.2),q-vy(1.18)+vz(0.42),q-vy(1.61)+vz(0.528),0.056,FRAME,WOOD,8);
        m.arc(q-vy(1.2),q-vy(1.18)-vz(0.42),q-vy(1.61)-vz(0.528),0.056,FRAME,WOOD,8);
        m.ball(q+vy(0.37),Vec3::splat(0.093),c,METAL,10);
        for i in 0..3{
            let d=p+vec3(s*(0.136+i as f32*0.147),1.762-0.05*i as f32,0.);
            m.ellipsoid(d,vec3(0.077,0.228,0.06),Quat::from_rotation_z(-s*(0.52+0.32*i as f32)),c,METAL,9);
        }
    }
    jewel(m,p+vec3(0.,1.773,0.019),0.273,PALE);
}
fn page(m:&mut Mesh,a:Vec3,g:&Genome){
    let p=a+vec3(0.,1.477,-0.471);let pale=blend(IVORY,g.mist,0.14);
    m.face(p-vz(0.12),vx(1.134),vy(1.511),pale,PAPER);
    for i in 0..3{
        m.obb(p-vz(0.183+i as f32*0.033),vec3(2.32,3.148,0.039),Quat::from_rotation_z(0.04*i as f32),tint(pale,0.93-i as f32*0.08),PAPER);}
    panel(m,p,1.85,2.716,0xe3a089);
    let top=p+vec3(1.136,1.511,0.011);
    m.tri(top-vx(0.77),top-vy(0.77),top-vx(0.77)-vy(0.77),g.accent,UNLIT);
    for i in 0..13{let q=p+vec3(-1.12,1.323-i as f32*0.222,0.029);m.ring(q,Vec3::Z,0.081,0.029,INK,UNLIT,9);}
}
fn geode(m:&mut Mesh,a:Vec3,g:&Genome,r:&mut Rng){
    let q=a+vy(1.535);let c=g.accent;
    disc(m,q,1.282,1.689,c,PORTAL,30);
    for i in 0..25{
        let t=i as f32*TAU/25.;let (s,b)=t.sin_cos();
        let p=q+vec3(1.428*s,1.873*b,r.range(-0.09,0.142));
        let start=m.index();m.crystal(Vec3::ZERO,vec3(0.271,r.range(0.393,1.073),0.224),shade(c,r.u64(),0.38),CRYSTAL);
        m.transform(start,p,Quat::from_rotation_z(-t),Vec3::ONE);
    }
    oval(m,q+vz(0.081),1.236,1.64,0.02,PALE,EMIT,35);
}
fn rift(m:&mut Mesh,a:Vec3,g:&Genome,r:&mut Rng){
    let c=g.accent;
    let p=a+vy(1.59);
    let mut prev=p+vy(1.75);
    for i in 1..=29{
        let t=TAU*i as f32/29.;let(s,b)=t.sin_cos();
        let d=vec3(s*1.01,b*1.71,0.);
        let q=if i==29{p+vy(1.75)}else{p+d*r.range(0.91,1.138)};
        m.tri(prev,q,p,c,PORTAL);
        m.beam(prev,q,0.038,0.038,c,EMIT);prev=q;
        let j=q+d.normalize_or_zero()*r.range(0.118,0.836);
        let col=if i%4==0{c}else{blend(g.earth,g.leaf,r.f())};
        if g.style==8{m.block(j,Vec3::splat(r.range(0.068,0.262)),c,NEON);}
        else{m.obb(j,vec3(0.216,r.range(0.219,0.659),0.263),Quat::from_rotation_z(-t),col,if i%4==0{EMIT}else{ROCK});}
    }
}
fn void_gate(m:&mut Mesh,p:Vec3,g:&Genome,r:&mut Rng){
    let c=blend(g.accent,0x9ff8ff,0.63);
    disc(m,p,2.19,2.19,c,PORTAL,60);
    for i in 0..3{
        let col=if i==1{c}else{0x5b6272};
        m.ring(p+vz(i as f32*0.022),Vec3::Z,2.176+i as f32*0.245,0.041,col,if i==1{NEON}else{METAL},64);
    }
    for i in 0..29{
        let q=Quat::from_rotation_z(i as f32*TAU/29.);
        let h=r.range(0.32,1.16);let p=p+q*vy(2.738)+vz(r.range(-0.072,0.31));
        m.obb(p,vec3(0.376,h,0.331),q,0x282633,METAL);
        m.obb(p+vz(0.166),vec3(0.094,h*0.69,0.071),q,c,EMIT);
        if i%4==0{m.obb(p+q*vy(h),vec3(0.17,0.2,0.32),q,LIGHT,EMIT);}
    }
    for i in 0..3{
        let v=vec3(0.68,1.,0.3+i as f32*0.112).normalize();
        m.ring(p,v,3.36+i as f32*0.296,0.019,if i==1{c}else{0x977c96},EMIT,58);}
}
pub fn build(m:&mut Mesh,p:Vec3,ctx:&Context<'_>){
    let g=ctx.g;let a=p-vy(1.56);let mut r=ctx.rng(Label::Threshold);
    match g.kind{
        Kind::Void=>void_gate(m,p,g,&mut r),
        Kind::Tower=>lift(m,a,g),
        Kind::Flat=>page(m,a,g),
        Kind::Pixel=>pixel(m,a,g,&mut r),
        Kind::Grove if matches!(g.family,2|16|33|50)=>shrine(m,a,g,&mut r),
        Kind::Grove|Kind::Cave=>hollow(m,a,g,&mut r),
        Kind::Urban if g.family==4=>tv(m,a,g,&mut r),
        Kind::Urban if g.family==5=>clock(m,a,g,&mut r),
        Kind::Urban if matches!(g.family,3|27)=>arcade(m,a,g,&mut r),
        Kind::Urban if g.family==25=>lift(m,a,g),
        Kind::Rooms|Kind::Urban=>mirror(m,a,g),
        _ if matches!(g.family,11|14|18|19|36|41|53|58)=>geode(m,a,g,&mut r),
        _=>rift(m,a,g,&mut r),
    }
}
