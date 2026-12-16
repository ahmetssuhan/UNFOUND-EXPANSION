//! X12 Unique enterable shop interiors across all 56 shop types + MX-22 uniqueness checks.
use super::*;
use serde::Deserialize;

#[derive(Clone,Debug,Deserialize)]
pub struct ShopType{
    pub id:u8,
    pub slug:String,
    pub title:String,
    pub layout:u8,
    pub floor:u8,
    pub wall:u8,
    pub counter:u8,
    pub accent:u32,
    pub light:u32,
    pub quirk:String,
    pub style_ov:Option<u8>,
}
#[derive(Clone,Debug,Deserialize)]
struct ShopFile{
    #[allow(dead_code)]
    version:u32,
    shops:Vec<ShopType>,
}
pub struct ShopCatalog{
    pub shops:Vec<ShopType>,
}
impl ShopCatalog{
    pub fn global()->&'static Self{
        static CACHE:std::sync::OnceLock<ShopCatalog>=std::sync::OnceLock::new();
        CACHE.get_or_init(||{
            let f:ShopFile=ron::from_str(include_str!("../../../assets/data/shop_types.ron")).expect("shop_types.ron");
            Self{shops:f.shops}
        })
    }
    pub fn get(&self,id:u8)->&ShopType{
        let idx=(id as usize)%self.shops.len();
        &self.shops[idx]
    }
}

#[derive(Clone,Copy,Debug)]
pub struct ShopSignature{
    pub shop_type:u8,
    pub layout:u8,
    pub fixtures_mask:u16,
    pub accent:u32,
    pub quirk_id:u8,
}

/// MX-22. Compute shop signature distance across recent visits (target d >= 0.35).
pub fn shop_distance(a:&ShopSignature,b:&ShopSignature)->f32{
    let t=if a.shop_type!=b.shop_type{0.30}else{0.};
    let l=if a.layout!=b.layout{0.20}else{0.};
    let union=(a.fixtures_mask|b.fixtures_mask).count_ones().max(1) as f32;
    let inter=(a.fixtures_mask&b.fixtures_mask).count_ones() as f32;
    let jaccard=0.20*(1.-inter/union);
    let color=0.20*(delta_e_oklab(a.accent,b.accent)/0.2).clamp(0.,1.);
    let quirk=if a.quirk_id!=b.quirk_id{0.10}else{0.};
    t+l+jaccard+color+quirk
}

pub fn pick_unique_shop(recent:&[ShopSignature],world_seed:u64,lot_key:u64)->ShopSignature{
    let cat=ShopCatalog::global();
    let mut best=None;
    let mut best_d=-1.0f32;
    for attempt in 0..5u64{
        let mut r=Rng::new(child(world_seed,Label::Props,lot_key^(attempt*104729)));
        let st=cat.get(r.index(cat.shops.len() as u32) as u8);
        let layout=(st.layout+(attempt as u8%3))%3;
        let fixtures_mask=0x1u16|((r.u32() as u16)&0x3e);
        let accent=shade(st.accent,r.u64(),0.24);
        let sig=ShopSignature{shop_type:st.id,layout,fixtures_mask,accent,quirk_id:(r.index(6) as u8).wrapping_add(st.id)};
        let min_d=recent.iter().rev().take(30).map(|prev|shop_distance(&sig,prev)).fold(1.0f32,f32::min);
        if min_d>=0.35{return sig;}
        if min_d>best_d{best_d=min_d;best=Some(sig);}
    }
    best.unwrap()
}

/// Build a full enterable shop interior with storefront, shelving, hero piece, back room & clutter.
pub fn build_shop(o:&mut Chunk,g:&Genome,p:Vec3,angle:f32,w:f32,d:f32,seed:u64,detail:bool,sig:ShopSignature){
    let st=ShopCatalog::global().get(sig.shop_type);
    let mut r=Rng::new(seed^0x5409);
    let first=o.mesh.index();let first_box=o.solids.len();let first_lamp=o.lights.len();let first_obj=o.objects.len();
    let h=3.85;
    let style_ov=st.style_ov;

    // Structural shell (+Z glazed storefront with openable wide doorway).
    let mats=MaterialCatalog::global();
    let floor_col=mats.resolve_variant(g.id,seed,mats.by_code(st.floor).map_or("oak_planks",|m|&m.id),0).rgb;
    let wall_col=mats.resolve_variant(g.id,seed^3,mats.by_code(st.wall).map_or("plaster_stucco",|m|&m.id),0).rgb;
    let cnt_col=mats.resolve_variant(g.id,seed^7,mats.by_code(st.counter).map_or("walnut_veneer",|m|&m.id),0).rgb;
    o.mesh.block(Vec3::ZERO,vec3(w,0.05,d),floor_col,st.floor);
    o.solid(vy(h),vec3(w,0.16,d),tint(wall_col,0.92),mat::PLASTER_STUCCO);
    o.solid(vz(-d*0.5)+vy(h*0.5),vec3(w,h,0.15),wall_col,st.wall);
    for s in [-1.,1.]{
        o.solid(vec3(s*w*0.5,h*0.5,0.),vec3(0.15,h,d),wall_col,st.wall);
        let sw=w*0.5-0.95;
        let q=vec3(s*(0.95+sw*0.5),0.,d*0.5);
        o.solid(q+vy(0.42),vec3(sw,0.84,0.16),cnt_col,st.counter);
        o.solid(q+vy(3.25),vec3(sw,1.20,0.16),cnt_col,st.counter);
        o.wall(q+vy(1.75),vec3(sw,1.9,0.10));
        o.mesh.block(q+vy(1.75),vec3(sw,1.8,0.03),0x9ad8eb,mat::GLASS_CLEAR);
    }
    o.solid(vec3(0.,3.22,d*0.5),vec3(1.9,1.25,0.18),cnt_col,st.counter);
    // Illuminated hanging shop sign frame & invented glyph bar over the doorway.
    o.mesh.block(vec3(0.,3.18,d*0.5+0.24),vec3(2.8,0.62,0.14),0x1a1c28,mat::METAL);
    o.mesh.block(vec3(0.,3.18,d*0.5+0.32),vec3(2.5,0.44,0.03),sig.accent,mat::NEON);

    let props_start=o.mesh.index();
    let table_id=match st.id{
        0|1=>"bakery_rack",2|3=>"cafe_counter",4..=6=>"spice_shelf",7=>"aquarium_stand",8|9=>"florist_bench",
        10|11=>"bookshop_table",12..=14=>"stationery_shelf",16=>"clock_workbench",17..=19=>"lens_display",
        20..=22=>"record_bin",23|24=>"toy_shelf",25|26=>"arcade_counter",33=>"lamp_showroom",
        36|37=>"pottery_shelf",38=>"candle_table",39|40=>"perfume_shelf",43|55=>"apothecary_rack",
        48|49=>"map_table",_=>"curiosity_shelf",
    };

    // Counter placement based on layout (0=back counter, 1=side island, 2=browsing maze shelves).
    let cnt_pos=match sig.layout{
        0=>vec3(0.,0.,-d*0.26),
        1=>vec3(w*0.22,0.,-0.4),
        _=>vec3(-w*0.24,0.,-d*0.20),
    };
    let cw=if sig.layout==0{w*0.58}else{2.2};
    o.solid(cnt_pos+vy(0.48),vec3(cw,0.96,0.72),cnt_col,st.counter);
    lamp(&mut o.mesh,cnt_pos+vec3(cw*0.32,0.98,0.05),1.0,st.light);
    o.light(cnt_pos+vec3(0.,1.65,0.),st.light,4.4,5.6);
    if detail{scatter_clutter(&mut o.mesh,table_id,cnt_pos+vy(0.97),cw*0.85,0.58,g.messiness,g.wealth,sig.accent,seed^13,0,&[]);}

    // Side merchandising shelves keeping >= 1.1m central aisle completely clear.
    for s in [-1.,1.]{
        let sx=s*(w*0.5-0.42);
        for shelf_z in [-d*0.24,0.2,d*0.22]{
            let sp=vec3(sx,0.,shelf_z);
            o.solid(sp+vy(1.05),vec3(0.48,2.1,1.35),cnt_col,st.counter);
            if detail{
                for sy in [0.58,1.12,1.66]{
                    scatter_clutter(&mut o.mesh,table_id,sp+vy(sy),0.36,1.15,g.messiness,g.wealth,sig.accent,seed^((sy*100.) as u64)^(shelf_z as i64 as u64),0,&[]);
                }
            }
        }
    }

    // Hero sculptural display piece + quirk object per shop type.
    if detail{
        let hero_p=if sig.layout==1{vec3(-w*0.18,0.95,-0.5)}else{vec3(0.,2.85,0.2)};
        match st.id%4{
            0=>{ // brass gear/clockwork chandelier
                o.mesh.ring(hero_p,Vec3::Y,0.75,0.05,sig.accent,mat::BRASS_POLISHED,14);
                for k in 0..6{let a=k as f32*TAU/6.;prop_kit(&mut o.mesh,"bottle",hero_p+polar(a,0.72)-vy(0.24),a,sig.accent,&mut r,0);}
            }
            1=>{ // stacked display prism/crystals
                for k in 0..5{o.mesh.crystal(hero_p+polar(k as f32*1.2,0.22),vec3(0.08,0.28,0.08),sig.accent,mat::CRYSTAL_CUT);}
            }
            2=>{ // spiral folio/box monument
                for k in 0..7{o.mesh.obb(vec3(-w*0.2,0.12+k as f32*0.14,-0.3),vec3(0.46,0.12,0.34),rot(k as f32*0.42),sig.accent,st.accent as u8%2+mat::WOOD);}
            }
            _=>{ // glowing terrarium/aquarium glass orb
                o.mesh.ball(hero_p,Vec3::splat(0.45),st.light,mat::GLASS_CLEAR,12);
                o.mesh.crystal(hero_p,vec3(0.14,0.28,0.14),sig.accent,mat::NEON);
            }
        }
        // Back room partition & kettle (40% of shops).
        if seed%5<2{
            let bz=-d*0.38;
            o.mesh.block(vec3(w*0.24,1.3,bz),vec3(w*0.45,2.6,0.12),wall_col,st.wall);
            o.mesh.tube(vec3(w*0.28,0.98,-d*0.43),vec3(w*0.28,1.16,-d*0.43),0.09,0.06,0xb58d52,mat::BRASS_POLISHED,8);
        }
    }
    o.mesh.tube(vy(h-0.55),vy(h-0.25),0.48,0.14,st.light,mat::EMIT,10);
    o.light(vy(h-0.75),st.light,4.8,7.2);

    if let Some(sov)=style_ov{o.mesh.set_style_override(first,sov);}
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
    fn fifty_six_shops_and_mx22_uniqueness(){
        assert_eq!(ShopCatalog::global().shops.len(),56);
        let mut recent=Vec::new();
        let mut pass=0;
        for i in 0..100u64{
            let sig=pick_unique_shop(&recent,161644+i/30,i);
            if recent.is_empty()||recent.iter().rev().take(30).map(|b|shop_distance(&sig,b)).fold(1.,f32::min)>=0.35{
                pass+=1;
            }
            recent.push(sig);
        }
        assert!(pass>=90,"Expected >=90/100 unique shops, got {pass}");
    }
}
