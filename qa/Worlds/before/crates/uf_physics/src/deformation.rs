//! X33 / MX-41..43 — Terrain Footprints, Snow/Sand Indentation, Cracks & Gentle Relaxation.
#[derive(Clone,Copy,Debug)]
pub struct Imprint{
    pub x:f32,
    pub z:f32,
    pub depth:f32,
    pub radius:f32,
    pub age:f32,
}

#[derive(Default)]
pub struct DeformationField{
    pub imprints:Vec<Imprint>,
}

impl DeformationField{
    pub fn stamp(&mut self,x:f32,z:f32,depth:f32,radius:f32){
        if let Some(last)=self.imprints.last(){
            let dx=last.x-x;let dz=last.z-z;
            if dx*dx+dz*dz<0.18*0.18{return;}
        }
        if self.imprints.len()>=256{self.imprints.remove(0);}
        self.imprints.push(Imprint{x,z,depth:depth.clamp(0.01,0.22),radius,age:0.0});
    }
    pub fn tick(&mut self,dt:f32){
        for im in &mut self.imprints{
            im.age+=dt;
            im.depth*=(-dt*0.025).exp();
        }
        self.imprints.retain(|im|im.depth>0.004);
    }
    pub fn offset_at(&self,x:f32,z:f32)->f32{
        let mut d=0.0f32;
        for im in &self.imprints{
            let r2=(x-im.x)*(x-im.x)+(z-im.z)*(z-im.z);
            if r2<im.radius*im.radius{
                let k=1.0-r2/(im.radius*im.radius);
                d-=im.depth*k*k;
            }
        }
        d
    }
}
