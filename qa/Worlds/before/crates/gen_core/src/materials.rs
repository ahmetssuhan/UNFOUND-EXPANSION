use crate::*;
use serde::{Deserialize,Serialize};
use std::collections::BTreeMap;

#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub enum MaterialClass{
    Masonry,Wood,Metal,Glass,Ceramic,Fabric,Paper,Synthetic,Natural,Organic,Industrial,Steampunk,Abstract,
}

#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct MaterialDef{
    pub code:u8,
    pub id:String,
    pub class:MaterialClass,
    pub density:f32,
    pub friction:f32,
    pub restitution:f32,
    pub footstep:String,
    pub impact:String,
    pub rgb:u32,
    pub rough:f32,
    pub metal:f32,
    pub pattern:u8,
}

#[derive(Clone,Debug,Deserialize)]
struct MaterialFile{
    #[allow(dead_code)]
    version:u32,
    materials:Vec<MaterialDef>,
}

#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct StyleDef{
    pub id:u8,
    pub name:String,
    pub slug:String,
    pub fallback:u8,
    pub pixel_lines:u16,
    pub outline:bool,
}

#[derive(Clone,Debug,Deserialize)]
struct StylesFile{
    #[allow(dead_code)]
    version:u32,
    styles:Vec<StyleDef>,
}

#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct LightRecipe{
    pub id:u8,
    pub name:String,
    pub sun_elev:f32,
    pub sun_azim:f32,
    pub sun_rgb:u32,
    pub lux:f32,
    pub fog:f32,
    pub wetness:f32,
    pub purkinje:f32,
    pub bias:f32,
}

#[derive(Clone,Debug,Deserialize)]
struct LightRecipesFile{
    #[allow(dead_code)]
    version:u32,
    recipes:Vec<LightRecipe>,
}

#[derive(Clone,Copy,Debug)]
pub struct MaterialVariant{
    pub code:u8,
    pub rgb:u32,
    pub roughness:f32,
    pub metallic:f32,
    pub wear:f32,
    pub variant_hash:u64,
}

#[derive(Clone,Debug)]
pub struct MaterialCatalog{
    pub defs:Vec<MaterialDef>,
    by_code:BTreeMap<u8,usize>,
    by_id:BTreeMap<String,usize>,
    pub styles:Vec<StyleDef>,
    pub recipes:Vec<LightRecipe>,
}

impl Default for MaterialCatalog{
    fn default()->Self{Self::load()}
}

impl MaterialCatalog{
    pub fn global()->&'static Self{
        static CACHE:std::sync::OnceLock<MaterialCatalog>=std::sync::OnceLock::new();
        CACHE.get_or_init(Self::load)
    }
    pub fn load()->Self{
        let mut mf:MaterialFile=ron::from_str(include_str!("../../../assets/data/materials.ron")).expect("materials.ron");
        let mf2:MaterialFile=ron::from_str(include_str!("../../../assets/data/materials_exp2.ron")).expect("materials_exp2.ron");
        mf.materials.extend(mf2.materials);
        let sf:StylesFile=ron::from_str(include_str!("../../../assets/data/styles.ron")).expect("styles.ron");
        let lf:LightRecipesFile=ron::from_str(include_str!("../../../assets/data/light_recipes.ron")).expect("light_recipes.ron");
        let mut by_code=BTreeMap::new();
        let mut by_id=BTreeMap::new();
        for (i,m) in mf.materials.iter().enumerate(){
            by_code.entry(m.code).or_insert(i);
            by_id.insert(m.id.clone(),i);
        }
        Self{defs:mf.materials,by_code,by_id,styles:sf.styles,recipes:lf.recipes}
    }
    pub fn get(&self,id:&str)->Option<&MaterialDef>{self.by_id.get(id).map(|&i|&self.defs[i])}
    pub fn by_code(&self,code:u8)->Option<&MaterialDef>{self.by_code.get(&code).map(|&i|&self.defs[i])}
    pub fn code_or(&self,id:&str,fallback:u8)->u8{self.get(id).map_or(fallback,|d|d.code)}
    pub fn recipe(&self,id:u8)->&LightRecipe{
        let idx=(id as usize).min(self.recipes.len().saturating_sub(1));
        &self.recipes[idx]
    }
    pub fn style(&self,id:u8)->&StyleDef{
        let idx=(id as usize).min(self.styles.len().saturating_sub(1));
        &self.styles[idx]
    }
    /// MX-04. Seeded material variant per (world_seed, placement_key, mat_code) capped by MX-07.
    pub fn resolve_variant(&self,world_seed:u64,place_key:u64,id:&str,tier:u8)->MaterialVariant{
        let Some(def)=self.get(id) else{
            return MaterialVariant{code:mat::RAW,rgb:0x999999,roughness:0.75,metallic:0.0,wear:0.2,variant_hash:place_key};
        };
        let bucket_limit=if tier==0{24}else{48};
        let bucket=(place_key^(def.code as u64))%bucket_limit;
        let h=child(world_seed,Label::Palette,bucket^((def.code as u64)<<16));
        let mut r=Rng::new(h);
        let shift=r.range(0.76,1.24);
        let hue_r=r.range(-0.06,0.06);
        let hue_g=r.range(-0.04,0.04);
        let hue_b=r.range(-0.06,0.06);
        let c=rgb(def.rgb);
        let tinted=vec3((c.x*shift+hue_r).clamp(0.04,0.92),(c.y*shift+hue_g).clamp(0.04,0.92),(c.z*shift+hue_b).clamp(0.04,0.92));
        MaterialVariant{
            code:def.code,
            rgb:hex(tinted),
            roughness:(def.rough+r.range(-0.12,0.12)).clamp(0.04,0.98),
            metallic:def.metal,
            wear:r.range(0.0,0.85),
            variant_hash:h,
        }
    }
    pub fn physical_friction(&self,code:u8)->f32{
        self.by_code(code).map_or(0.68,|d|d.friction)
    }
    pub fn physical_restitution(&self,code:u8)->f32{
        self.by_code(code).map_or(0.10,|d|d.restitution)
    }
}

/// Approximate OKLab perceptual delta E between two 24-bit sRGB hex colors (for X5 acceptance tests).
pub fn delta_e_oklab(c1:u32,c2:u32)->f32{
    let to_lab=|c:u32|->Vec3{
        let v=rgb(c).powf(2.2);
        let l=(0.41222147*v.x+0.53633254*v.y+0.05144599*v.z).max(0.).cbrt();
        let m=(0.21190350*v.x+0.68069955*v.y+0.10739696*v.z).max(0.).cbrt();
        let s=(0.08830246*v.x+0.28171884*v.y+0.62997870*v.z).max(0.).cbrt();
        vec3(
            0.21045426*l+0.79361779*m-0.00407205*s,
            1.97799850*l-2.42859220*m+0.45059371*s,
            0.02590404*l+0.78277177*m-0.80867577*s,
        )
    };
    to_lab(c1).distance(to_lab(c2))
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn catalogue_completeness(){
        let cat=MaterialCatalog::load();
        assert!(cat.defs.len()>=344,"Expected >=344 X5.4+X58 material concepts, got {}",cat.defs.len());
        assert_eq!(cat.styles.len(),24,"Expected all 24 X6.2 render styles");
        assert_eq!(cat.recipes.len(),40,"Expected all 40 X7.3 light recipes");
        for i in 0..160u8{
            assert!(cat.by_code(33+i).is_some(),"Missing material code {}",33+i);
        }
        for c in 193..=255u8{
            assert!(cat.by_code(c).is_some(),"Missing Exp2 material code {c}");
        }
    }
    #[test]
    fn seeded_variants_differ(){
        let cat=MaterialCatalog::load();
        let mut diff=0;
        for m in &cat.defs{
            let a=cat.resolve_variant(161644,10,&m.id,2);
            let b=cat.resolve_variant(998877,11,&m.id,2);
            if delta_e_oklab(a.rgb,b.rgb)>0.025{diff+=1;}
        }
        assert!(diff>=128,"Expected >=80% concepts with visible seeded delta_e, got {diff}/160");
    }
}
