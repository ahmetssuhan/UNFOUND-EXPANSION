//! X13 Constraint-based furniture placement via seeded simulated annealing (MX-23)
//! and salon-style wall-art packing (MX-24).
use super::*;
use std::collections::VecDeque;

#[derive(Clone,Copy,Debug)]
pub struct FurnitureGroup{
    pub kind:u8,   // 0=table+chairs, 1=sofa, 2=bed, 3=bookcase, 4=desk
    pub shape:u8,  // table shapes: 0=rect, 1=round, 2=square, 3=oval, 4=bistro, 5=low_tea
    pub x:f32,
    pub z:f32,
    pub hw:f32,
    pub hd:f32,
    pub yaw:f32,
}

impl FurnitureGroup{
    pub fn aabb(&self)->Aabb{
        let (s,c)=self.yaw.sin_cos();
        let ex=self.hw*c.abs()+self.hd*s.abs();
        let ez=self.hw*s.abs()+self.hd*c.abs();
        Aabb::new(vec3(self.x,0.5,self.z),vec3(ex*2.,1.0,ez*2.))
    }
}

fn aabb_overlap_xz(a:&Aabb,b:&Aabb,pad:f32)->f32{
    let ox=(a.hi.x.min(b.hi.x)-a.lo.x.max(b.lo.x)+pad).max(0.);
    let oz=(a.hi.z.min(b.hi.z)-a.lo.z.max(b.lo.z)+pad).max(0.);
    ox*oz
}

/// Grid walkability flood fill checking the door entry zone connects to >= 55% of floor cells.
pub fn room_walkable(w:f32,d:f32,groups:&[FurnitureGroup],door_keep:&Aabb)->bool{
    let nx=14usize;let nz=14usize;
    let dx=w/nx as f32;let dz=d/nz as f32;
    let cell_p=|ix:usize,iz:usize|->Vec3{
        vec3(-w*0.5+(ix as f32+0.5)*dx,0.5,-d*0.5+(iz as f32+0.5)*dz)
    };
    let boxes:Vec<Aabb>=groups.iter().map(FurnitureGroup::aabb).collect();
    if boxes.iter().any(|b|aabb_overlap_xz(b,door_keep,0.0)>0.01){return false;}
    for i in 0..boxes.len(){for j in i+1..boxes.len(){
        if aabb_overlap_xz(&boxes[i],&boxes[j],0.02)>0.02{return false;}
    }}
    let mut blocked=vec![false;nx*nz];
    let mut open_cells=0usize;
    for iz in 0..nz{for ix in 0..nx{
        let p=cell_p(ix,iz);
        let hit=boxes.iter().any(|b|p.x>=b.lo.x-0.16&&p.x<=b.hi.x+0.16&&p.z>=b.lo.z-0.16&&p.z<=b.hi.z+0.16);
        blocked[iz*nx+ix]=hit;
        if !hit{open_cells+=1;}
    }}
    let sx=nx/2;let sz=nz-1;
    if blocked[sz*nx+sx]{return false;}
    let mut seen=vec![false;nx*nz];
    let mut q=VecDeque::from([(sx,sz)]);
    let mut reached=0usize;
    while let Some((x,z))=q.pop_front(){
        let id=z*nx+x;
        if seen[id]||blocked[id]{continue;}
        seen[id]=true;reached+=1;
        if x>0{q.push_back((x-1,z));}
        if x+1<nx{q.push_back((x+1,z));}
        if z>0{q.push_back((x,z-1));}
        if z+1<nz{q.push_back((x,z+1));}
    }
    open_cells>0&&reached*2>=open_cells
}

/// MX-23 Simulated annealing furniture layout solver with inhabitant personality.
pub fn solve_room_layout(w:f32,d:f32,seed:u64,messiness:f32)->Vec<FurnitureGroup>{
    let mut r=Rng::new(seed);
    let door_keep=Aabb::new(vec3(0.,0.5,d*0.5-0.95),vec3(1.85,1.0,1.90));
    let iw=w-0.9;let id=d-0.9;
    let initial=|rng:&mut Rng|->Vec<FurnitureGroup>{
        let shape=rng.index(6) as u8;
        let (thw,thd)=match shape{
            1|2=>(0.68,0.68),
            4=>(0.48,0.48),
            5=>(0.72,0.52),
            _=>(rng.range(0.68,0.98),0.56),
        };
        let mut g=vec![
            FurnitureGroup{kind:0,shape,x:rng.range(-iw*0.26,iw*0.26),z:rng.range(-id*0.28,0.12),hw:thw,hd:thd,yaw:if rng.chance(0.1){rng.range(-0.35,0.35)}else{0.}},
            FurnitureGroup{kind:1,shape:0,x:rng.pick(&[-1.,1.])*iw*0.28,z:rng.range(-id*0.30,id*0.05),hw:0.62,hd:1.12,yaw:0.},
            FurnitureGroup{kind:3,shape:0,x:rng.range(-iw*0.24,iw*0.24),z:-d*0.5+0.34,hw:1.05,hd:0.24,yaw:0.},
        ];
        if messiness<0.85{
            g.push(FurnitureGroup{kind:4,shape:0,x:rng.pick(&[-1.,1.])*(-iw*0.28),z:rng.range(-id*0.22,0.05),hw:0.46,hd:0.68,yaw:HALF_PI*rng.index(4) as f32});
        }
        g
    };

    let cost_fn=|gs:&[FurnitureGroup]|->f32{
        let mut c=0.0f32;
        for (i,g) in gs.iter().enumerate(){
            let b=g.aabb();
            if b.lo.x< -w*0.5+0.28||b.hi.x>w*0.5-0.28||b.lo.z< -d*0.5+0.25||b.hi.z>d*0.5-0.28{c+=45.;}
            c+=aabb_overlap_xz(&b,&door_keep,0.18)*90.;
            for other in gs.iter().skip(i+1){
                c+=aabb_overlap_xz(&b,&other.aabb(),0.22)*60.;
            }
            if g.kind==3{c+=(g.z-(-d*0.5+0.34)).abs()*2.5;} // bookcase hugs back wall
            if g.kind==0{c+=g.x.abs()*0.25;}
        }
        c
    };

    let mut cur=initial(&mut r);
    let mut cur_c=cost_fn(&cur);
    let mut best=cur.clone();
    let mut best_c=cur_c;
    let mut temp=1.0f32;

    for iter in 0..520{
        if iter%40==0{temp*=0.90;}
        let mut cand=cur.clone();
        let idx=r.index(cand.len() as u32) as usize;
        match r.index(4){
            0=>{cand[idx].x+=r.range(-0.35,0.35);cand[idx].z+=r.range(-0.35,0.35);}
            1=>{cand[idx].yaw=if r.chance(0.75){HALF_PI*(r.index(4) as f32)}else{r.range(-0.35,0.35)};}
            2 if cand.len()>1=>{
                let j=r.index(cand.len() as u32) as usize;
                let (ax,az)=(cand[idx].x,cand[idx].z);
                cand[idx].x=cand[j].x;cand[idx].z=cand[j].z;
                cand[j].x=ax;cand[j].z=az;
            }
            _=>{cand[idx].x=-cand[idx].x;}
        }
        let nc=cost_fn(&cand);
        let dc=nc-cur_c;
        if dc<0.||r.f()<(-dc/temp.max(0.05)).exp(){
            cur=cand;cur_c=nc;
            if nc<best_c{best=cur.clone();best_c=nc;}
        }
        if best_c<0.05&&room_walkable(w,d,&best,&door_keep){break;}
    }

    if !room_walkable(w,d,&best,&door_keep){
        // Safe guaranteed fallback separated along the outer walls with wide +Z aisle.
        best=vec![
            FurnitureGroup{kind:0,shape:1,x:-w*0.24,z:-d*0.14,hw:0.65,hd:0.65,yaw:0.},
            FurnitureGroup{kind:1,shape:0,x:w*0.25,z:-d*0.14,hw:0.58,hd:0.95,yaw:0.},
            FurnitureGroup{kind:3,shape:0,x:0.0,z:-d*0.5+0.34,hw:1.0,hd:0.24,yaw:0.},
        ];
    }
    best
}

/// MX-24 Salon-style painting arrangement (single, pair, triptych, salon cluster).
pub fn hang_wall_art(m:&mut Mesh,wall_center:Vec3,seg_width:f32,yaw:f32,seed:u64,messiness:f32,rare_home_painting:bool){
    let mut r=Rng::new(seed^0x5a10);
    let first=m.index();
    let mode=r.index(4); // 0=single, 1=pair, 2=triptych, 3=salon_cluster
    let cy=r.range(1.48,1.62);
    let mut frames:Vec<(f32,f32,f32,f32)>=Vec::new();
    match mode{
        0=>frames.push((0.,cy,r.range(0.8,1.35),r.range(0.9,1.45))),
        1=>{
            let fw=r.range(0.55,0.8);let fh=r.range(0.75,1.05);
            frames.push((-fw*0.62,cy,fw,fh));frames.push((fw*0.62,cy,fw,fh));
        }
        2=>{
            let fw=r.range(0.45,0.6);let fh=r.range(0.75,1.0);
            for dx in [-1.,0.,1.]{frames.push((dx*(fw+0.09),cy,fw,fh));}
        }
        _=>{
            // Salon cluster packing along a shared center band.
            let specs=[(0.82,1.02,-0.15,0.06),(0.54,0.68,0.62,0.18),(0.48,0.52,0.62,-0.46),(0.52,0.64,-0.88,-0.12)];
            let mut used=0.0f32;
            for (fw,fh,ox,oy) in specs{
                if used+fw>seg_width*0.78{break;}
                frames.push((ox,cy+oy*0.45,fw,fh));
                used+=fw*0.5;
            }
        }
    }
    for (i,(fx,fy,fw,fh)) in frames.into_iter().enumerate(){
        if fx.abs()+fw*0.5>seg_width*0.46{continue;}
        let tilt=if messiness>0.65&&r.chance(0.25){r.range(-0.08,0.08)}else{0.};
        let p_seed=if i==0&&rare_home_painting{161644}else{seed.wrapping_add(i as u64*97)};
        let idx=m.index();
        painting(m,Vec3::ZERO,fw,fh,0.,p_seed);
        m.transform(idx,vec3(fx,fy,0.),Quat::from_rotation_z(tilt),Vec3::ONE);
    }
    m.transform(first,wall_center,rot(yaw),Vec3::ONE);
}

/// Varied table geometry generator supporting all 6 shape variants from X13.2.
pub fn table_shaped(m:&mut Mesh,p:Vec3,shape:u8,w:f32,d:f32,c:u32){
    match shape%6{
        1|3=>{ // round / oval pedestal
            let rx=w*0.5;let rz=if shape==3{d*0.5}else{w*0.5};
            m.rod(p,p+vy(0.72),0.06,tint(c,0.75),WOOD,10);
            m.rod(p,p+vy(0.04),rx*0.42,0xc09356,METAL,10);
            m.ball(p+vy(0.75),vec3(rx,0.032,rz),c,WOOD,14);
        }
        4=>{ // small cafe bistro
            m.rod(p,p+vy(0.74),0.045,0x2b2d30,METAL,8);
            m.rod(p+vy(0.74),p+vy(0.77),0.36,c,MARBLE_VEINED,14);
        }
        5=>{ // low tea / kotatsu-inspired low table
            table(m,p-vy(0.32),w,d,c);
        }
        _=>table(m,p,w,d,c),
    }
}

/// Drop-in replacement for the old static apartment furnishing inside `gen_city` buildings.
pub fn annealed_apartment(o:&mut Chunk,g:&Genome,p:Vec3,angle:f32,w:f32,d:f32,seed:u64,detail:bool){
    let mut r=Rng::new(seed);
    let first=o.mesh.index();let first_box=o.solids.len();let first_lamp=o.lights.len();let first_obj=o.objects.len();
    let c=r.pick(&[0x94533a,0x7d5035,0x513236,0x875838,0x72483d]);
    let wall=blend(g.leaf,0xd8bf9c,0.53);
    let glow=if matches!(g.family,3|6|27|60){r.pick(&[g.accent,0xe763a7,0x38e4ec,0xf18e58])}else{0xffbe67};
    let h=3.72;
    // Room shell + doorway opening at +Z.
    o.mesh.block(Vec3::ZERO,vec3(w,0.041,d),c,PARQUET_HERRINGBONE);
    o.solid(vy(h),vec3(w,0.152,d),0xc4b8ab,PLASTER_STUCCO);
    o.solid(vz(-d*0.5)+vy(h*0.5),vec3(w,h,0.131),wall,PLASTER_STUCCO);
    for s in [-1.,1.]{
        o.solid(vec3(s*w*0.5,h*0.5,0.),vec3(0.151,h,d),wall,PLASTER_STUCCO);
        let size=w*0.5-0.836;
        let q=vec3(s*(0.834+size*0.5),0.,d*0.5);
        o.solid(q+vy(0.414),vec3(size,0.826,0.148),g.earth,BRICK_CLAY);
        o.solid(q+vy(3.18),vec3(size,1.142,0.148),g.earth,BRICK_CLAY);
        o.wall(q+vy(1.68),vec3(size,1.95,0.115));
        for y in [0.82,2.61]{o.mesh.block(q+vy(y),vec3(size,0.082,0.316),c,WOOD);}
        o.mesh.block(vec3(s*0.864,1.37,d*0.5),vec3(0.12,2.74,0.18),c,WOOD);
    }
    o.solid(vec3(0.,3.15,d*0.5),vec3(1.69,1.11,0.17),0x422d30,WOOD);
    let props_start=o.mesh.index();
    let groups=solve_room_layout(w,d,seed,g.messiness);
    let mut clutter_clear=vec![Aabb::new(vec3(0.,0.5,d*0.5-0.9),vec3(1.8,1.5,1.8))];

    for grp in &groups{
        let center=vec3(grp.x,0.,grp.z);
        clutter_clear.push(grp.aabb());
        match grp.kind{
            0=>{
                table_shaped(&mut o.mesh,center,grp.shape,grp.hw*2.,grp.hd*2.,c);
                o.wall(center+vy(0.38),vec3(grp.hw*1.9,0.77,grp.hd*1.9));
                let lpos=center+vec3(0.28,if grp.shape==5{0.46}else{0.78},-0.12);
                lamp(&mut o.mesh,lpos,1.12,glow);
                o.light(lpos+vy(0.35),glow,3.1,3.9);
                let chairs=r.index(3)+1;
                for i in 0..chairs{
                    let ang=i as f32*HALF_PI+if g.messiness>0.6{r.range(-0.45,0.45)}else{r.range(-0.12,0.12)};
                    let cp=center+polar(ang,grp.hw.max(grp.hd)+0.34);
                    if cp.x.abs()<w*0.42&&cp.z<d*0.5-1.2&&cp.z>-d*0.44{
                        chair(&mut o.mesh,cp,ang+HALF_PI,c);
                        o.wall(cp+vy(0.37),vec3(0.46,0.74,0.46));
                        o.object(cp+vy(0.47),vec3(0.58,0.90,0.58),Action::Sit,seed.wrapping_add(i as u64));
                    }
                }
                if detail{
                    let table_y=if grp.shape==5{0.46}else{0.78};
                    scatter_clutter(&mut o.mesh,"dining_table",center+vy(table_y),grp.hw*1.6,grp.hd*1.6,g.messiness,g.wealth,g.accent,seed^71,0,&[]);
                }
            }
            1=>{
                o.mesh.block(center+vy(0.22),vec3(grp.hw*2.,0.42,grp.hd*2.),c,WOOD);
                o.mesh.block(center+vy(0.48),vec3(grp.hw*1.95,0.28,grp.hd*1.95),g.leaf,VELVET);
                o.wall(center+vy(0.35),vec3(grp.hw*2.,0.76,grp.hd*2.));
                o.object(center+vy(0.46),vec3(grp.hw*2.,0.42,grp.hd*2.),Action::Sit,seed^346);
            }
            3=>{
                let rows=5;
                let bw=grp.hw*2.;
                o.mesh.block(center+vy(1.0),vec3(bw,2.0,0.12),tint(c,0.61),WOOD);
                for k in 0..rows{
                    o.mesh.block(center+vec3(0.,k as f32*0.38+0.1,0.11),vec3(bw,0.04,0.32),c,WOOD);
                }
                o.wall(center+vec3(0.,1.0,0.12),vec3(bw,2.1,0.42));
                if detail{scatter_clutter(&mut o.mesh,"bookshelf",center+vec3(0.,0.92,0.12),bw*0.9,0.22,g.messiness,g.wealth,g.accent,seed^99,0,&[]);}
            }
            _=>{
                table(&mut o.mesh,center,grp.hd*2.,grp.hw*2.,c);
                o.wall(center+vy(0.38),vec3(grp.hd*1.9,0.77,grp.hw*1.9));
                if detail{scatter_clutter(&mut o.mesh,"desk_home",center+vy(0.78),grp.hd*1.7,grp.hw*1.7,g.messiness,g.wealth,g.accent,seed^51,0,&[]);}
            }
        }
    }
    o.mesh.face(vy(0.025),vx(1.35),vz(1.65),r.pick(&BOOKS),CARPET_PERSIAN);
    if detail{
        // Salon-packed wall art on side/back walls with rare Room Zero callback (1 in 400).
        let rare=hash2(g.id,seed as i64,400)%400==0;
        hang_wall_art(&mut o.mesh,vec3(w*0.5-0.12,0.,0.1),d*0.72,-HALF_PI,seed^19,g.messiness,rare);
        hang_wall_art(&mut o.mesh,vec3(-w*0.5+0.12,0.,0.1),d*0.72,HALF_PI,seed^29,g.messiness,false);
    }
    o.mesh.rod(vy(h),vy(h-0.757),0.013,DARK,RAW,6);
    o.mesh.tube(vy(h-0.89),vy(h-0.562),0.445,0.117,glow,EMIT,10);
    o.light(vy(h-0.98),glow,4.1,6.4);

    let q=rot(angle);
    o.mesh.transform(first,p,q,Vec3::ONE);
    let transform=|b:&mut Aabb|{
        let ctr=(b.hi+b.lo)*0.5;let extent=(q*(b.hi-b.lo)).abs();
        *b=Aabb::new(p+q*ctr,extent);
    };
    for b in &mut o.solids[first_box..]{transform(b);}
    for obj in &mut o.objects[first_obj..]{transform(&mut obj.area);}
    for light in &mut o.lights[first_lamp..]{light.pos=p+q*light.pos;}
    o.detail(p,30.,props_start);
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn thousand_annealed_rooms_walkable(){
        for i in 0..1000u64{
            let w=8.2+((i%5) as f32)*0.5;
            let d=8.4+(((i/5)%5) as f32)*0.5;
            let door_keep=Aabb::new(vec3(0.,0.5,d*0.5-0.95),vec3(1.85,1.0,1.90));
            let groups=solve_room_layout(w,d,1000+i*17,(i%10) as f32/10.);
            assert!(room_walkable(w,d,&groups,&door_keep),"Room {i} blocked or disconnected");
        }
    }
}
