//! X59 / X60 — Parallel Earth megacities, 40-240m setback skyscrapers, 12 road styles (MX-85),
//! straight-skeleton crowns (MX-84), city-specific landmarks, and MX-86 divergence dialing.
use super::*;
use serde::Deserialize;

#[derive(Clone,Debug,Deserialize)]
pub struct PECityProfile{
    pub family:u8,
    pub name:String,
    pub districts:Vec<u8>,
    pub road_style:u8,
    pub water_band:bool,
    pub canal:bool,
    pub hill_amp:f32,
    pub skyscraper_ratio:f32,
    pub transit:String,
    pub dome_prob:f32,
    pub arch_mix:Vec<u8>,
    pub sky_accent:u32,
    pub palm:bool,
}

#[derive(Clone,Debug,Deserialize)]
struct PECitiesFile{
    #[allow(dead_code)]
    version:u32,
    cities:Vec<PECityProfile>,
}

pub fn profile(family:u8)->Option<&'static PECityProfile>{
    static CACHE:std::sync::OnceLock<Vec<PECityProfile>>=std::sync::OnceLock::new();
    let list=CACHE.get_or_init(||{
        let f:PECitiesFile=ron::from_str(include_str!("../../../assets/data/parallel_cities.ron")).expect("parallel_cities.ron");
        f.cities
    });
    list.iter().find(|p|p.family==family)
}

pub fn pe_city_pool(family:u8,district:u8)->&'static [u8]{
    if let Some(p)=profile(family){
        let _=district;
        // Static slice mapping backed cleanly by city family ID.
        return match p.family{
            129=>&[64,65,66,67,68,0,16,81],
            130=>&[68,69,70,71,72,16,38,65],
            131=>&[73,74,75,76,20,21,50,110],
            132=>&[77,78,79,80,22,23,60,53],
            133=>&[81,82,83,84,0,1,16,106],
            134=>&[85,86,87,88,2,18,24,78],
            135=>&[89,90,91,92,0,16,17,106],
            136=>&[93,94,95,96,64,65,40,117],
            137=>&[97,98,99,100,32,33,38,113],
            138=>&[101,102,103,70,22,26,74],
            139=>&[104,105,106,81,82,0,89],
            140=>&[107,108,109,85,1,16,89],
            141=>&[110,111,112,73,20,60,75],
            142=>&[113,114,74,97,21,22,76],
            143=>&[115,116,89,69,0,16,104],
            144=>&[117,118,93,94,68,40,95],
            145=>&[119,120,24,25,38,1,107],
            146=>&[121,122,115,69,34,90,104],
            147=>&[123,124,78,52,53,73,88],
            148=>&[125,79,80,70,22,23,101],
            149=>&[77,78,79,80,47,60,21,23],
            150=>&[126,89,90,81,64,65,104],
            151=>&[127,85,86,104,105,2,107],
            152=>&[64,65,93,94,117,118,95],
            _=>&[64,73,77,81,85,89],
        };
    }
    &[0,1,4,16,21,24]
}

/// Deterministic chunk role inside colossal Parallel Earth / Urban megacities:
/// returns (is_water_channel, is_park, is_bridge, skyscraper_height_boost).
pub fn chunk_role(g:&Genome,cx:i64,cz:i64)->(bool,bool,bool,f32){
    let p=profile(g.family);
    let canal=p.is_some_and(|c|c.canal||(c.water_band&&((cx+cz).rem_euclid(7)==3)));
    let river_row=p.is_some_and(|c|c.water_band&&cx==2&&(g.family==129||g.family==130||g.family==133||g.family==134||g.family==135||g.family==140));
    let is_water=(canal||river_row)&&(cx!=0||cz!=0);
    let is_bridge=is_water&&(cz.rem_euclid(2)==0);
    let h_park=hash2(g.id^0x7A9C,cx,cz);
    let is_park=!is_water&&(cx!=0||cz!=0)&&(h_park%11==0);
    let core_dist=((cx*cx+cz*cz) as f32).sqrt();
    let ratio=p.map_or(0.25,|c|c.skyscraper_ratio);
    let tall=if ratio>0.15&&core_dist>0.5&&core_dist<8.5&&(h_park>>8)%3==0{
        (36.+ratio*165.*(1.0-(core_dist/10.0)).max(0.2)).clamp(24.,238.)
    }else{0.};
    (is_water,is_park,is_bridge,tall)
}

/// MX-85: 12 road, curb, sidewalk & crosswalk styles + drainage/tram-rail detailing.
pub fn road_and_sidewalks(ctx:&Context<'_>,o:&mut Chunk,road_style:u8,asphalt:u32,curb:u32){
    let lod=ctx.lod;
    let road_mat=match road_style{
        2|6|9=>gen_core::mat::COBBLESTONE,
        3|11=>249, // wet_basalt_cobble
        7|10=>gen_core::mat::STONE_ASHLAR,
        _=>ASPHALT,
    };
    o.mesh.face(vec3(16.,0.,16.),vz(16.),vx(16.),asphalt,road_mat);
    let walk_col=match road_style{4|5=>0xd2cbbd,6=>0xe6e0d4,8=>0x99958d,_=>tint(asphalt,1.35)};
    for &(sx,sz) in &[(-1.,-1.),(-1.,1.),(1.,-1.),(1.,1.)]{
        let q=vec3(16.+sx*10.16,0.08,16.+sz*10.16);
        o.solid(q,vec3(11.68,0.16,11.68),walk_col,TILE);
        if lod==0{
            o.mesh.block(vec3(16.+sx*4.34,0.12,16.+sz*10.16),vec3(0.18,0.18,11.68),curb,248);
            o.mesh.block(vec3(16.+sx*10.16,0.12,16.+sz*4.34),vec3(11.68,0.18,0.18),curb,248);
        }
    }
    let m=&mut o.mesh;
    if lod<=1{
        // Dashed lane markings & zebra pedestrian crosswalks at chunk junction
        let lane_col=match road_style{3|0=>0xe6bf3a,_=>0xeae8e1};
        for s in [-1.,1.]{
            for i in 0..4{
                let t=if i<2{2.2+i as f32*4.8}else{24.6+(i-2) as f32*4.8};
                m.face(vec3(16.+s*0.14,0.014,t),vx(0.055),vz(1.45),lane_col,ROAD_MARKINGS);
                m.face(vec3(t,0.014,16.+s*0.14),vz(0.055),vx(1.45),lane_col,ROAD_MARKINGS);
            }
        }
        if lod==0{
            // Zebra crosswalk stripes around intersection
            for k in -4..=4{
                let x=16.+k as f32*0.72;
                m.face(vec3(x,0.015,10.65),vx(0.22),vz(1.15),0xeae8e1,253);
                m.face(vec3(x,0.015,21.35),vx(0.22),vz(1.15),0xeae8e1,253);
                m.face(vec3(10.65,0.015,x),vz(0.22),vx(1.15),0xeae8e1,253);
                m.face(vec3(21.35,0.015,x),vz(0.22),vx(1.15),0xeae8e1,253);
            }
            // Embedded tram steel rails along main boulevard when road_style uses tramway
            if matches!(road_style,2|3|4|5|8|9){
                for side in [-0.72f32,0.72]{
                    m.block(vec3(16.+side,0.012,16.),vec3(0.06,0.02,32.),0x7e858f,237);
                }
            }
            // Curbside drain grate + cast-iron manhole cover
            m.block(vec3(12.0,0.013,12.0),vec3(0.44,0.016,0.34),0x3b3d42,172);
            m.rod(vec3(16.0,0.004,16.0),vec3(16.0,0.015,16.0),0.36,0x3b3d42,254,10);
        }
    }
}

/// High-rise 40-240m setback skyscraper massing with podium, mullions, crown & obstruction beacon.
pub fn setback_skyscraper(m:&mut Mesh,q:Vec3,w:f32,d:f32,total_h:f32,base_col:u32,accent:u32,mat:u8,trim:u8,seed:u64,lod:u8){
    let mut r=Rng::new(seed);
    let p_h=8.5;
    m.block(q+vy(p_h*0.5),vec3(d+0.8,p_h,w+0.8),tint(base_col,0.86),trim);
    let tiers=if total_h>110.{3}else{2};
    let mut y0=p_h;
    let tier_h=(total_h-p_h)/tiers as f32;
    for t in 0..tiers{
        let shrink=1.0-(t as f32)*0.18;
        let tw=w*shrink;let td=d*shrink;
        let yc=y0+tier_h*0.5;
        let col=tint(base_col,1.0-(t as f32)*0.04);
        m.block(q+vy(yc),vec3(td,tier_h,tw),col,mat);
        if lod==0{
            let band_count=((tier_h/3.8) as usize).min(18);
            for b in 0..band_count{
                let by=y0+1.9+(b as f32)*(tier_h/band_count as f32);
                let win_col=if r.chance(0.55){0xf6dc9e}else{0x537396};
                m.block(q+vy(by),vec3(td+0.12,0.95,tw+0.12),win_col,WINDOW);
            }
        }
        m.block(q+vy(y0+tier_h),vec3(td+0.35,0.32,tw+0.35),tint(base_col,1.18),trim);
        y0+=tier_h;
    }
    // Mechanical penthouse + twin spire antenna + aviation warning light
    m.block(q+vy(total_h+2.2),vec3(d*0.36,4.4,w*0.36),tint(base_col,0.72),trim);
    let spire_h=(total_h*0.14).clamp(6.,24.);
    m.rod(q+vy(total_h+4.4),q+vy(total_h+4.4+spire_h),0.14,0x8a929c,METAL,8);
    m.ball(q+vy(total_h+4.4+spire_h),Vec3::splat(0.32),if r.chance(0.5){0xff4738}else{accent},EMIT,8);
}

/// Iconic silhouette accents for Parallel Earth cities (X59/X60): cupolas, harbor bastions, palm trees, torii/arches.
pub fn pe_landmark_accent(ctx:&Context<'_>,o:&mut Chunk){
    let Some(prof)=profile(ctx.g.family)else{return};
    let mut r=ctx.rng(Label::Landmark);
    let lod=ctx.lod;
    // Roadside palm or plane trees on sidewalk corners (clear of arrival path)
    let tree_spots=[vec3(11.6,0.16,20.4),vec3(20.4,0.16,11.6)];
    for &tp in &tree_spots{
        if !ctx.clear(tp,2.4){continue;}
        if prof.palm{
            o.mesh.rod(tp,tp+vy(5.2),0.18,0x785c47,228,7);
            for k in 0..6{
                let a=k as f32*TAU/6.+r.range(-0.1,0.1);
                o.mesh.obb(tp+vec3(a.cos()*1.1,5.25,a.sin()*1.1),vec3(2.2,0.12,0.55),rot(-a),0x4d7d43,227);
            }
        }else{
            o.mesh.rod(tp,tp+vy(2.8),0.14,0x6e5947,BARK,6);
            let can_col=if ctx.g.family==137&&r.chance(0.45){0xf5c4d2}else{ctx.g.leaf};
            o.mesh.ball(tp+vy(3.8),vec3(1.5,1.35,1.5),can_col,LEAF,9);
        }
        o.wall(tp+vy(1.2),vec3(0.5,2.4,0.5));
    }
    if lod==0&&r.chance(prof.dome_prob){
        let dp=vec3(26.2,13.5,26.2);
        o.mesh.rod(dp,dp+vy(2.0),4.6,0xd9cbb8,193,16);
        o.mesh.ball(dp+vy(2.0),vec3(4.3,3.2,4.3),0x5c9480,159,16);
        o.mesh.rod(dp+vy(5.2),dp+vy(7.1),0.16,0xe6be54,METAL,8);
    }
    if prof.family==130&&lod<=1&&ctx.c[0]==1&&ctx.c[2]==0{
        let fp=vec3(25.5,0.16,8.0);
        o.mesh.rod(fp,fp+vy(22.0),4.8,0xa64e3d,194,8);
        for k in 0..8{
            let a=k as f32*TAU/8.;
            o.mesh.block(fp+vec3(a.cos()*4.3,22.8,a.sin()*4.3),vec3(1.2,1.6,1.2),0x8f4032,194);
        }
        o.wall(fp+vy(11.),vec3(9.2,22.,9.2));
    }else if prof.family==129&&lod<=1&&ctx.c[0]==-1&&ctx.c[2]==0{
        let gp=vec3(6.5,0.16,8.5);
        o.mesh.rod(gp,gp+vy(28.0),3.4,0xc2b29b,193,16);
        o.mesh.tube(gp+vy(28.0),gp+vy(35.0),3.6,0.12,0x6f7882,METAL,16);
        o.wall(gp+vy(14.),vec3(6.8,28.,6.8));
    }
    if ctx.g.divergence>0.55&&lod==0&&r.chance(0.25){
        let p=vec3(16.+r.pick(&[-1.,1.])*9.5,14.+r.range(2.,8.),r.range(6.,26.));
        o.mesh.ball(p,Vec3::splat(0.45),prof.sky_accent,NEON,10);
    }
}
