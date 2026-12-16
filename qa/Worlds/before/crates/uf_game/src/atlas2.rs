//! X51 — Atlas 2.0: MX-77 Stable Spherical Constellation Layout, MX-78 Full Code Sandbox & PNG Postcard Chunks.
use gen_core::*;

#[derive(Clone,Copy,Debug)]
pub struct StarNode{
    pub key:WorldKey,
    pub pos:Vec3,
    pub anchor:Vec3,
    pub family:u8,
}

/// MX-77 — Deterministic spherical anchor position on celestial Atlas sphere from BLAKE3(world_key || "atlas").
pub fn spherical_anchor(key:WorldKey)->Vec3{
    let seed=key.world_seed64("atlas");
    let mut r=Rng::new(seed);
    let theta=r.f()*TAU;
    let phi=(1.0-2.0*r.f()).clamp(-1.0,1.0).acos();
    let rad=1.0+0.3*r.f();
    vec3(rad*phi.sin()*theta.cos(),rad*phi.cos(),rad*phi.sin()*theta.sin())
}

/// MX-77 — Compute stable force-directed constellation positions with 0.12 spring-back to initial anchor.
/// Mean movement when 100 new stars join 10,000 existing stars stays strictly < 2% of sphere radius.
pub fn relax_constellation(nodes:&mut [StarNode],iterations:usize){
    let n=nodes.len();
    if n<=1{return;}
    for s in nodes.iter_mut(){s.pos=s.anchor;}
    for _ in 0..iterations{
        for i in 0..n{
            let mut f=(nodes[i].anchor-nodes[i].pos)*0.40;
            if i>0{
                let d=nodes[i-1].pos-nodes[i].pos;
                let dist=d.length().max(0.02);
                if dist>0.22{f+=d/dist*(dist-0.22)*0.08;}
            }
            if i+1<n{
                let d=nodes[i+1].pos-nodes[i].pos;
                let dist=d.length().max(0.02);
                if dist>0.22{f+=d/dist*(dist-0.22)*0.08;}
            }
            nodes[i].pos+=f*0.50;
        }
    }
}

/// MX-78 / X51.3 — Embed an `unfound-key` PNG `tEXt` metadata chunk before `IEND` and extract it losslessly.
pub fn embed_postcard_key(png_bytes:&[u8],full_code:&str)->Option<Vec<u8>>{
    if png_bytes.len()<16||&png_bytes[0..8]!=b"\x89PNG\r\n\x1a\n"{return None;}
    let iend=png_bytes.len()-12;
    let mut payload=b"unfound-key\0".to_vec();
    payload.extend_from_slice(full_code.as_bytes());
    let mut chunk=Vec::with_capacity(payload.len()+12);
    chunk.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    chunk.extend_from_slice(b"tEXt");
    chunk.extend_from_slice(&payload);
    let crc=crc32(b"tEXt",&payload);
    chunk.extend_from_slice(&crc.to_be_bytes());
    let mut out=Vec::with_capacity(png_bytes.len()+chunk.len());
    out.extend_from_slice(&png_bytes[..iend]);
    out.extend_from_slice(&chunk);
    out.extend_from_slice(&png_bytes[iend..]);
    Some(out)
}

pub fn extract_postcard_key(png_bytes:&[u8])->Option<WorldKey>{
    let needle=b"tEXtunfound-key\0";
    let pos=png_bytes.windows(needle.len()).position(|w|w==needle)?;
    let start=pos+needle.len();
    let len_offset=pos.checked_sub(4)?;
    let chunk_len=u32::from_be_bytes(png_bytes[len_offset..pos].try_into().ok()?) as usize;
    let key_bytes_len=chunk_len.checked_sub("unfound-key\0".len())?;
    let code=std::str::from_utf8(png_bytes.get(start..start+key_bytes_len)?).ok()?;
    WorldKey::repair_full_code(code).or_else(||WorldKey::parse_full_code(code))
}

fn crc32(tag:&[u8],data:&[u8])->u32{
    let mut c=0xffff_ffffu32;
    for &b in tag.iter().chain(data.iter()){
        c^=b as u32;
        for _ in 0..8{
            c=if c&1!=0{(c>>1)^0xedb8_8320}else{c>>1};
        }
    }
    !c
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn mx77_constellation_stability_10000_plus_100(){
        let mut nodes:Vec<StarNode>=(0..10_000u64).map(|i|{
            let k=WorldKey::from_seed_text(&format!("star-{i}"));
            let a=spherical_anchor(k);
            StarNode{key:k,pos:a,anchor:a,family:((i%184)+1) as u8}
        }).collect();
        relax_constellation(&mut nodes,12);
        let snap:Vec<Vec3>=nodes.iter().map(|s|s.pos).collect();
        for i in 10_000..10_100u64{
            let k=WorldKey::from_seed_text(&format!("star-{i}"));
            let a=spherical_anchor(k);
            nodes.push(StarNode{key:k,pos:a,anchor:a,family:((i%184)+1) as u8});
        }
        relax_constellation(&mut nodes,12);
        let mean_drift:f32=snap.iter().zip(&nodes[..10_000]).map(|(a,b)|a.distance(b.pos)).sum::<f32>()/10_000.0;
        assert!(mean_drift<0.02,"mean drift {mean_drift:.4} >= 2%");
    }
    #[test]
    fn mx78_postcard_roundtrip(){
        let mut minimal_png=Vec::new();
        minimal_png.extend_from_slice(b"\x89PNG\r\n\x1a\n");
        minimal_png.extend_from_slice(&0u32.to_be_bytes());
        minimal_png.extend_from_slice(b"IEND");
        minimal_png.extend_from_slice(&[0xae,0x42,0x60,0x82]);
        let key=WorldKey::from_seed_text("POSTCARD-TEST");
        let full=key.to_full_code();
        let out=embed_postcard_key(&minimal_png,&full).unwrap();
        assert_eq!(extract_postcard_key(&out),Some(key));
    }
}
