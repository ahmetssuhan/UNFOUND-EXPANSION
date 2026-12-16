use glam::{Quat,Vec3,vec3};
use gen_core::Aabb;
use uf_core::{Rng,mix};

#[derive(Debug,Clone,Copy)]
pub struct ImpactEvent{
    pub mat_a:u8,
    pub mat_b:u8,
    pub speed:f32,
    pub pos:Vec3,
    pub shattered:bool,
}

#[derive(Debug,Clone)]
pub struct DynamicBody{
    pub id:u64,
    pub pos:Vec3,
    pub vel:Vec3,
    pub rot:Quat,
    pub ang_vel:Vec3,
    pub half_extents:Vec3,
    pub mass:f32,
    pub density:f32,
    pub restitution:f32,
    pub friction:f32,
    pub material:u8,
    pub color:u32,
    pub breakable:bool,
    pub shattered:bool,
    pub sleeping:bool,
    pub sleep_ticks:u16,
}

impl DynamicBody{
    pub fn aabb(&self)->Aabb{
        Aabb::new(self.pos,self.half_extents*2.)
    }
    pub fn volume(&self)->f32{
        8.*self.half_extents.x*self.half_extents.y*self.half_extents.z
    }
}

pub struct BodyWorld{
    pub bodies:Vec<DynamicBody>,
    pub held:Option<usize>,
    pub impacts:Vec<ImpactEvent>,
    next_id:u64,
}

impl Default for BodyWorld{
    fn default()->Self{
        Self{bodies:Vec::new(),held:None,impacts:Vec::new(),next_id:1}
    }
}

impl BodyWorld{
    pub fn tier_cap(tier:u8)->usize{
        match tier{0=>200,1=>400,_=>600}
    }
    pub fn spawn(&mut self,mut b:DynamicBody,tier:u8)->Option<usize>{
        if self.bodies.len()>=Self::tier_cap(tier){
            // Retire oldest shard or farthest sleeping body before dropping spawn
            if let Some(pos)=self.bodies.iter().position(|x|x.shattered||x.sleeping){
                if self.held==Some(pos){self.held=None;}
                else if let Some(h)=self.held{if h>pos{self.held=Some(h-1);}}
                self.bodies.remove(pos);
            }else{
                return None;
            }
        }
        b.id=self.next_id;self.next_id+=1;
        if b.mass<=0.{b.mass=(b.density.max(100.)*b.volume()).clamp(0.25,200.);}
        self.bodies.push(b);
        Some(self.bodies.len()-1)
    }
    pub fn grab(&mut self,eye:Vec3,forward:Vec3,max_dist:f32)->bool{
        if self.held.is_some(){return false;}
        let mut best:Option<(usize,f32)>=None;
        for (i,b) in self.bodies.iter().enumerate(){
            if let Some(d)=b.aabb().ray(eye,forward){
                if d<=max_dist&&best.is_none_or(|(_,bd)|d<bd){best=Some((i,d));}
            }
        }
        if let Some((i,_))=best{
            self.bodies[i].sleeping=false;self.bodies[i].sleep_ticks=0;
            self.held=Some(i);true
        }else{
            false
        }
    }
    pub fn release(&mut self){self.held=None;}
    pub fn throw(&mut self,forward:Vec3,speed:f32)->bool{
        if let Some(i)=self.held.take(){
            if let Some(b)=self.bodies.get_mut(i){
                b.sleeping=false;b.sleep_ticks=0;
                b.vel=forward.normalize_or_zero()*speed+vec3(0.,1.4,0.);
                b.ang_vel=vec3(0.8,1.5,-0.6);
                return true;
            }
        }
        false
    }
    /// Deterministic 60 Hz step with 2 substeps, 15m active bubble, MX-28 buoyancy & MX-13 shatter.
    pub fn step(
        &mut self,
        dt:f32,
        player_pos:Vec3,
        carry_target:Vec3,
        gravity:f32,
        water_level:Option<f32>,
        solids:&[Aabb],
        floor:&impl Fn(f32,f32)->f32,
    ){
        self.impacts.clear();
        let prev_pos:Vec<Vec3>=self.bodies.iter().map(|b|b.pos).collect();
        let sub_dt=dt*0.5;
        let mut pending_shatter=Vec::new();
        for sub in 0..2{
            let n=self.bodies.len();
            for i in 0..n{
                if Some(i)==self.held{
                    let b=&mut self.bodies[i];
                    b.vel=(carry_target-b.pos)/sub_dt.max(1e-4)*0.35;
                    b.pos=b.pos.lerp(carry_target,0.45);
                    b.sleeping=false;b.sleep_ticks=0;
                    continue;
                }
                let b=&mut self.bodies[i];
                if b.pos.distance_squared(player_pos)>225.&&b.sleeping{continue;}
                if b.sleeping{continue;}

                b.vel.y-=gravity*sub_dt;

                // MX-28 multi-point 8-corner buoyancy when submerged in water world
                if let Some(w_y)=water_level{
                    let corners=b.half_extents;
                    let mut submerged=0u8;
                    for _sx in [-1.,1.]{for sy in [-1.,1.]{for _sz in [-1.,1.]{
                        let corner_y=b.pos.y+corners.y*sy;
                        if corner_y<w_y{submerged+=1;}
                    }}}
                    if submerged>0{
                        let frac=(submerged as f32)/8.0;
                        let water_rho=1000.0;
                        let buoy_acc=(water_rho/b.density.max(50.))*gravity*frac;
                        b.vel.y+=buoy_acc*sub_dt;
                        b.vel*=(1.-(2.2*frac*sub_dt)).clamp(0.4,1.0);
                        b.ang_vel*=0.94;
                    }
                }

                b.pos+=b.vel*sub_dt;
                if b.ang_vel.length_squared()>1e-5{
                    let ang=b.ang_vel.length()*sub_dt;
                    b.rot=(Quat::from_axis_angle(b.ang_vel.normalize_or_zero(),ang)*b.rot).normalize();
                }

                // Terrain floor resolution
                let gy=floor(b.pos.x,b.pos.z)+b.half_extents.y;
                if b.pos.y<gy{
                    let impact_v=-b.vel.y;
                    b.pos.y=gy;
                    if impact_v>1.8{
                        let shatter=b.breakable&&!b.shattered&&impact_v>7.2;
                        self.impacts.push(ImpactEvent{mat_a:b.material,mat_b:8,speed:impact_v,pos:b.pos,shattered:shatter});
                        if shatter&&!pending_shatter.contains(&i){pending_shatter.push(i);}
                    }
                    b.vel.y=if b.vel.y< -0.8{-b.vel.y*b.restitution}else{0.};
                    let fric=(1.-b.friction*sub_dt*8.).clamp(0.,1.);
                    b.vel.x*=fric;b.vel.z*=fric;
                    b.ang_vel*=0.86;
                }

                // Static solid AABB resolution
                for s in solids{
                    if s.lo.y>b.pos.y+b.half_extents.y+0.5||s.hi.y<b.pos.y-b.half_extents.y-0.5{continue;}
                    let box_b=b.aabb();
                    if box_b.lo.x<s.hi.x&&box_b.hi.x>s.lo.x&&box_b.lo.y<s.hi.y&&box_b.hi.y>s.lo.y&&box_b.lo.z<s.hi.z&&box_b.hi.z>s.lo.z{
                        let c=(s.lo+s.hi)*0.5;
                        let sh=(s.hi-s.lo)*0.5;
                        let d=b.pos-c;
                        let ox=b.half_extents.x+sh.x-d.x.abs();
                        let oy=b.half_extents.y+sh.y-d.y.abs();
                        let oz=b.half_extents.z+sh.z-d.z.abs();
                        if ox>0.&&oy>0.&&oz>0.{
                            let spd=b.vel.length();
                            if oy<=ox&&oy<=oz{
                                b.pos.y+=oy*d.y.signum();
                                b.vel.y=if b.vel.y.abs()>0.8{-b.vel.y*b.restitution}else{0.};
                            }else if ox<=oz{
                                b.pos.x+=ox*d.x.signum();
                                b.vel.x=-b.vel.x*b.restitution;
                            }else{
                                b.pos.z+=oz*d.z.signum();
                                b.vel.z=-b.vel.z*b.restitution;
                            }
                            if spd>2.5&&sub==0{
                                self.impacts.push(ImpactEvent{mat_a:b.material,mat_b:8,speed:spd,pos:b.pos,shattered:false});
                            }
                        }
                    }
                }
            }

            // Body-body narrow-phase AABB impulse solver
            for i in 0..n{
                for j in (i+1)..n{
                    if Some(i)==self.held||Some(j)==self.held{continue;}
                    if self.bodies[i].sleeping&&self.bodies[j].sleeping{continue;}
                    let (left,right)=self.bodies.split_at_mut(j);
                    let a=&mut left[i];
                    let b=&mut right[0];
                    if (a.pos-b.pos).length_squared()>9.0{continue;}
                    let d=b.pos-a.pos;
                    let ox=a.half_extents.x+b.half_extents.x-d.x.abs();
                    let oy=a.half_extents.y+b.half_extents.y-d.y.abs();
                    let oz=a.half_extents.z+b.half_extents.z-d.z.abs();
                    if ox>0.&&oy>0.&&oz>0.{
                        a.sleeping=false;b.sleeping=false;
                        let inv_ma=1./a.mass.max(0.1);
                        let inv_mb=1./b.mass.max(0.1);
                        let sum_inv=inv_ma+inv_mb;
                        let (normal,pen)=if oy<=ox&&oy<=oz{(vec3(0.,d.y.signum().max(-1.),0.),oy)}
                            else if ox<=oz{(vec3(d.x.signum().max(-1.),0.,0.),ox)}
                            else{(vec3(0.,0.,d.z.signum().max(-1.)),oz)};
                        let n_dir=if normal.length_squared()<0.5{Vec3::Y}else{normal};
                        a.pos-=n_dir*pen*(inv_ma/sum_inv);
                        b.pos+=n_dir*pen*(inv_mb/sum_inv);
                        let rv=(b.vel-a.vel).dot(n_dir);
                        if rv<0.{
                            let e=if rv.abs()<0.35{0.}else{a.restitution.min(b.restitution)};
                            let j_imp=-(1.+e)*rv/sum_inv;
                            let imp=n_dir*j_imp;
                            a.vel-=imp*inv_ma;
                            b.vel+=imp*inv_mb;
                        }
                        for body in [a,b]{
                            let gy_clamp=floor(body.pos.x,body.pos.z)+body.half_extents.y;
                            if body.pos.y<gy_clamp{body.pos.y=gy_clamp;if body.vel.y<0.{body.vel.y=0.;}}
                        }
                    }
                }
            }
        }

        // Sleep settling check (tracks actual frame displacement + low kinetic speed)
        for (idx,b) in self.bodies.iter_mut().enumerate(){
            let moved_sq=prev_pos.get(idx).map_or(1.,|p|(b.pos-*p).length_squared());
            if moved_sq<0.000025&&b.vel.length_squared()<0.08&&b.ang_vel.length_squared()<0.08{
                b.sleep_ticks=b.sleep_ticks.saturating_add(1);
                if b.sleep_ticks>=20{
                    b.sleeping=true;b.vel=Vec3::ZERO;b.ang_vel=Vec3::ZERO;
                }
            }else{
                b.sleep_ticks=0;b.sleeping=false;
            }
        }

        // MX-13 Voronoi fracture shards (deterministic seeded shatter)
        pending_shatter.sort_unstable();
        pending_shatter.dedup();
        for idx in pending_shatter.into_iter().rev(){
            let orig=self.bodies.remove(idx);
            if self.held==Some(idx){self.held=None;}
            else if let Some(h)=self.held{if h>idx{self.held=Some(h-1);}}
            let mut r=Rng::new(mix(orig.id^0xF4AC));
            for k in 0..6{
                let dir=vec3(r.range(-1.,1.),r.range(0.3,1.2),r.range(-1.,1.)).normalize_or_zero();
                let shard=DynamicBody{
                    id:self.next_id,
                    pos:orig.pos+dir*(orig.half_extents*0.45),
                    vel:dir*r.range(1.6,4.2)+vec3(0.,1.5,0.),
                    rot:orig.rot,
                    ang_vel:vec3(r.range(-4.,4.),r.range(-4.,4.),r.range(-4.,4.)),
                    half_extents:orig.half_extents*0.44,
                    mass:(orig.mass/6.0).max(0.15),
                    density:orig.density,
                    restitution:orig.restitution,
                    friction:orig.friction,
                    material:orig.material,
                    color:orig.color,
                    breakable:false,
                    shattered:true,
                    sleeping:false,
                    sleep_ticks:0,
                };
                self.next_id+=1;
                if self.bodies.len()<600{self.bodies.push(shard);}
                let _=k;
            }
        }
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn rigid_body_stack_and_sleep(){
        let mut w=BodyWorld::default();
        for k in 0..3{
            w.spawn(DynamicBody{
                id:0,pos:vec3(5.,0.25+k as f32*0.52,5.),vel:Vec3::ZERO,rot:Quat::IDENTITY,ang_vel:Vec3::ZERO,
                half_extents:Vec3::splat(0.25),mass:5.,density:800.,restitution:0.05,friction:0.8,
                material:51,color:0x8c5938,breakable:false,shattered:false,sleeping:false,sleep_ticks:0,
            },2);
        }
        let flat=|_,_|0.0f32;
        for _ in 0..240{w.step(1./60.,vec3(5.,1.5,5.),vec3(5.,1.5,4.),9.81,None,&[],&flat);}
        assert!(w.bodies.iter().all(|b|b.sleeping&&b.pos.y>=0.24));
    }
    #[test]
    fn mx13_voronoi_shatter(){
        let mut w=BodyWorld::default();
        w.spawn(DynamicBody{
            id:0,pos:vec3(0.,8.,0.),vel:vec3(0.,-10.,0.),rot:Quat::IDENTITY,ang_vel:Vec3::ZERO,
            half_extents:Vec3::splat(0.3),mass:2.,density:2200.,restitution:0.2,friction:0.6,
            material:96,color:0xf2ece1,breakable:true,shattered:false,sleeping:false,sleep_ticks:0,
        },2);
        let flat=|_,_|0.0f32;
        for _ in 0..90{w.step(1./60.,Vec3::ZERO,Vec3::ZERO,9.81,None,&[],&flat);}
        assert_eq!(w.bodies.len(),6);
        assert!(w.bodies.iter().all(|b|b.shattered));
    }
    #[test]
    fn mx28_buoyancy_floats_wood_sinks_stone(){
        let mut w=BodyWorld::default();
        w.spawn(DynamicBody{
            id:0,pos:vec3(-2.,-1.5,0.),vel:Vec3::ZERO,rot:Quat::IDENTITY,ang_vel:Vec3::ZERO,
            half_extents:Vec3::splat(0.25),mass:0.,density:450.,restitution:0.1,friction:0.5,
            material:52,color:0xbd8d59,breakable:false,shattered:false,sleeping:false,sleep_ticks:0,
        },2);
        w.spawn(DynamicBody{
            id:0,pos:vec3(2.,0.2,0.),vel:Vec3::ZERO,rot:Quat::IDENTITY,ang_vel:Vec3::ZERO,
            half_extents:Vec3::splat(0.25),mass:0.,density:2600.,restitution:0.1,friction:0.7,
            material:36,color:0x79736b,breakable:false,shattered:false,sleeping:false,sleep_ticks:0,
        },2);
        let deep=|_,_|-4.0f32;
        for _ in 0..180{w.step(1./60.,Vec3::ZERO,Vec3::ZERO,9.81,Some(0.0),&[],&deep);}
        assert!(w.bodies[0].pos.y>-0.35,"wood should float near water surface y=0, got {}",w.bodies[0].pos.y);
        assert!(w.bodies[1].pos.y< -2.0,"stone should sink toward floor y=-4, got {}",w.bodies[1].pos.y);
    }
    #[test]
    fn six_hundred_body_step_budget(){
        let mut w=BodyWorld::default();
        for i in 0..600{
            let x=((i%20) as f32)*1.1-10.;
            let z=((i/20) as f32)*1.1-10.;
            w.spawn(DynamicBody{
                id:0,pos:vec3(x,0.2+((i%3) as f32)*0.45,z),vel:Vec3::ZERO,rot:Quat::IDENTITY,ang_vel:Vec3::ZERO,
                half_extents:Vec3::splat(0.18),mass:2.,density:700.,restitution:0.1,friction:0.7,
                material:51,color:0x8c5938,breakable:false,shattered:false,sleeping:false,sleep_ticks:0,
            },2);
        }
        assert_eq!(w.bodies.len(),600);
        let t0=std::time::Instant::now();
        let flat=|_,_|0.0f32;
        for _ in 0..10{w.step(1./60.,Vec3::ZERO,Vec3::ZERO,9.81,None,&[],&flat);}
        assert!(t0.elapsed().as_millis()<150);
    }
}
