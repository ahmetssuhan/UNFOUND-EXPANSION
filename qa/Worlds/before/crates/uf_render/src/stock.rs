//! X58 / X59 — Verified CC0 Internet Stock Texture Index + MX-79 Dynamic Scale Controller.
use std::path::PathBuf;

#[derive(Clone,Debug,Default)]
pub struct StockTextureIndex{
    pub root:PathBuf,
    pub available_sets:Vec<String>,
    pub map_count:usize,
}

impl StockTextureIndex{
    pub fn scan_default()->Self{
        let root=std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("UNFOUND-Expansion")
            .join("assets")
            .join("textures")
            .join("stock");
        Self::scan_at(root)
    }

    pub fn scan_at(root:PathBuf)->Self{
        let mut available_sets=Vec::new();
        let mut map_count=0usize;
        if let Ok(entries)=std::fs::read_dir(&root){
            for e in entries.flatten(){
                let p=e.path();
                if p.is_dir(){
                    let name=e.file_name().to_string_lossy().into_owned();
                    let mut maps=0;
                    for ch in ["albedo.jpg","normal.jpg","roughness.jpg","albedo.png","normal.png","roughness.png"]{
                        if p.join(ch).is_file(){maps+=1;}
                    }
                    if maps>0{
                        available_sets.push(name);
                        map_count+=maps;
                    }
                }
            }
        }
        available_sets.sort();
        Self{root,available_sets,map_count}
    }
}

/// MX-79 — Hysteresis-damped dynamic render-scale controller keeping GPU frame time <= target_ms (16.6 ms on LOW).
#[derive(Clone,Copy,Debug)]
pub struct DynamicScaler{
    pub scale:f32,
    pub target_ms:f32,
    pub min_scale:f32,
    pub max_scale:f32,
}

impl Default for DynamicScaler{
    fn default()->Self{
        Self{scale:0.75,target_ms:15.2,min_scale:0.65,max_scale:1.0}
    }
}

impl DynamicScaler{
    pub fn update(&mut self,frame_ms:f32)->f32{
        if frame_ms>self.target_ms+1.1{
            self.scale=(self.scale-0.025).max(self.min_scale);
        }else if frame_ms<self.target_ms-2.2{
            self.scale=(self.scale+0.012).min(self.max_scale);
        }
        self.scale
    }
}
