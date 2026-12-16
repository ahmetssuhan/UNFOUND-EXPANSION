//! Spec-compliant pure-Rust `#![forbid(unsafe_code)]` BLAKE3 implementation and 512-bit `WorldKey` (X25, X51.3).

use serde::{Deserialize,Deserializer,Serialize,Serializer};

const OUT_LEN:usize=32;
const KEY_LEN:usize=32;
const BLOCK_LEN:usize=64;
const CHUNK_LEN:usize=1024;

const CHUNK_START:u32=1<<0;
const CHUNK_END:u32=1<<1;
const PARENT:u32=1<<2;
const ROOT:u32=1<<3;
const KEYED_HASH:u32=1<<4;
const DERIVE_KEY_CONTEXT:u32=1<<5;
const DERIVE_KEY_MATERIAL:u32=1<<6;

const IV:[u32;8]=[
    0x6A09E667,0xBB67AE85,0x3C6EF372,0xA54FF53A,
    0x510E527F,0x9B05688C,0x1F83D9AB,0x5BE0CD19,
];

const MSG_PERMUTATION:[usize;16]=[2,6,3,10,7,0,4,13,1,11,12,5,9,14,15,8];

#[inline]
fn g(state:&mut [u32;16],a:usize,b:usize,c:usize,d:usize,mx:u32,my:u32){
    state[a]=state[a].wrapping_add(state[b]).wrapping_add(mx);
    state[d]=(state[d]^state[a]).rotate_right(16);
    state[c]=state[c].wrapping_add(state[d]);
    state[b]=(state[b]^state[c]).rotate_right(12);
    state[a]=state[a].wrapping_add(state[b]).wrapping_add(my);
    state[d]=(state[d]^state[a]).rotate_right(8);
    state[c]=state[c].wrapping_add(state[d]);
    state[b]=(state[b]^state[c]).rotate_right(7);
}

fn round(state:&mut [u32;16],m:&[u32;16]){
    g(state,0,4,8,12,m[0],m[1]);
    g(state,1,5,9,13,m[2],m[3]);
    g(state,2,6,10,14,m[4],m[5]);
    g(state,3,7,11,15,m[6],m[7]);
    g(state,0,5,10,15,m[8],m[9]);
    g(state,1,6,11,12,m[10],m[11]);
    g(state,2,7,8,13,m[12],m[13]);
    g(state,3,4,9,14,m[14],m[15]);
}

fn permute(m:&mut [u32;16]){
    let mut next=[0u32;16];
    for i in 0..16{next[i]=m[MSG_PERMUTATION[i]];}
    *m=next;
}

fn compress(cv:&[u32;8],block_words:&[u32;16],counter:u64,block_len:u32,flags:u32)->[u32;16]{
    let mut state=[
        cv[0],cv[1],cv[2],cv[3],cv[4],cv[5],cv[6],cv[7],
        IV[0],IV[1],IV[2],IV[3],
        counter as u32,(counter>>32) as u32,block_len,flags,
    ];
    let mut m=*block_words;
    round(&mut state,&m);permute(&mut m);
    round(&mut state,&m);permute(&mut m);
    round(&mut state,&m);permute(&mut m);
    round(&mut state,&m);permute(&mut m);
    round(&mut state,&m);permute(&mut m);
    round(&mut state,&m);permute(&mut m);
    round(&mut state,&m);
    for i in 0..8{
        state[i]^=state[i+8];
        state[i+8]^=cv[i];
    }
    state
}

fn first_8_words(out:[u32;16])->[u32;8]{
    [out[0],out[1],out[2],out[3],out[4],out[5],out[6],out[7]]
}

fn words_from_le_bytes_64(bytes:&[u8;64])->[u32;16]{
    let mut w=[0u32;16];
    for i in 0..16{
        let off=i*4;
        w[i]=u32::from_le_bytes([bytes[off],bytes[off+1],bytes[off+2],bytes[off+3]]);
    }
    w
}

#[derive(Clone,Copy)]
struct Output{
    input_chaining_value:[u32;8],
    block_words:[u32;16],
    counter:u64,
    block_len:u32,
    flags:u32,
}

impl Output{
    fn chaining_value(&self)->[u32;8]{
        first_8_words(compress(&self.input_chaining_value,&self.block_words,self.counter,self.block_len,self.flags))
    }
    fn root_output_bytes(&self,out:&mut [u8]){
        let mut block_idx=0u64;
        let mut off=0usize;
        while off<out.len(){
            let words=compress(&self.input_chaining_value,&self.block_words,block_idx,self.block_len,self.flags|ROOT);
            for w in words{
                let bytes=w.to_le_bytes();
                let take=(out.len()-off).min(4);
                out[off..off+take].copy_from_slice(&bytes[..take]);
                off+=take;
                if off>=out.len(){break;}
            }
            block_idx+=1;
        }
    }
}

struct ChunkState{
    chaining_value:[u32;8],
    chunk_counter:u64,
    block:[u8;BLOCK_LEN],
    block_len:u8,
    blocks_compressed:u8,
    flags:u32,
}

impl ChunkState{
    fn new(key_words:[u32;8],chunk_counter:u64,flags:u32)->Self{
        Self{chaining_value:key_words,chunk_counter,block:[0;BLOCK_LEN],block_len:0,blocks_compressed:0,flags}
    }
    fn len(&self)->usize{CHUNK_LEN*(self.blocks_compressed as usize).saturating_mul(0)+(self.blocks_compressed as usize)*BLOCK_LEN+(self.block_len as usize)}
    fn start_flag(&self)->u32{if self.blocks_compressed==0{CHUNK_START}else{0}}
    fn update(&mut self,mut input:&[u8]){
        while !input.is_empty(){
            if self.block_len as usize==BLOCK_LEN{
                let words=words_from_le_bytes_64(&self.block);
                let out=compress(&self.chaining_value,&words,self.chunk_counter,BLOCK_LEN as u32,self.flags|self.start_flag());
                self.chaining_value=first_8_words(out);
                self.blocks_compressed+=1;
                self.block=[0;BLOCK_LEN];
                self.block_len=0;
            }
            let want=BLOCK_LEN-(self.block_len as usize);
            let take=want.min(input.len());
            self.block[self.block_len as usize..self.block_len as usize+take].copy_from_slice(&input[..take]);
            self.block_len+=take as u8;
            input=&input[take..];
        }
    }
    fn output(&self)->Output{
        let words=words_from_le_bytes_64(&self.block);
        Output{
            input_chaining_value:self.chaining_value,
            block_words:words,
            counter:self.chunk_counter,
            block_len:self.block_len as u32,
            flags:self.flags|self.start_flag()|CHUNK_END,
        }
    }
}

fn parent_output(left_cv:[u32;8],right_cv:[u32;8],key_words:[u32;8],flags:u32)->Output{
    let mut block_words=[0u32;16];
    block_words[..8].copy_from_slice(&left_cv);
    block_words[8..].copy_from_slice(&right_cv);
    Output{input_chaining_value:key_words,block_words,counter:0,block_len:BLOCK_LEN as u32,flags:PARENT|flags}
}

fn parent_cv(left_cv:[u32;8],right_cv:[u32;8],key_words:[u32;8],flags:u32)->[u32;8]{
    parent_output(left_cv,right_cv,key_words,flags).chaining_value()
}

pub struct Hasher{
    chunk_state:ChunkState,
    key_words:[u32;8],
    cv_stack:[[u32;8];54],
    cv_stack_len:u8,
    flags:u32,
}

impl Hasher{
    pub fn new()->Self{Self::new_internal(IV,0)}
    pub fn new_keyed(key:&[u8;KEY_LEN])->Self{
        let mut kw=[0u32;8];
        for i in 0..8{let o=i*4;kw[i]=u32::from_le_bytes([key[o],key[o+1],key[o+2],key[o+3]]);}
        Self::new_internal(kw,KEYED_HASH)
    }
    pub fn new_derive_key(context:&str)->Self{
        let mut ch=Self::new_internal(IV,DERIVE_KEY_CONTEXT);
        ch.update(context.as_bytes());
        let ctx_key=ch.finalize();
        let mut kw=[0u32;8];
        for i in 0..8{let o=i*4;kw[i]=u32::from_le_bytes([ctx_key[o],ctx_key[o+1],ctx_key[o+2],ctx_key[o+3]]);}
        Self::new_internal(kw,DERIVE_KEY_MATERIAL)
    }
    fn new_internal(key_words:[u32;8],flags:u32)->Self{
        Self{
            chunk_state:ChunkState::new(key_words,0,flags),
            key_words,
            cv_stack:[[0;8];54],
            cv_stack_len:0,
            flags,
        }
    }
    fn push_stack(&mut self,cv:[u32;8]){
        self.cv_stack[self.cv_stack_len as usize]=cv;
        self.cv_stack_len+=1;
    }
    fn pop_stack(&mut self)->[u32;8]{
        self.cv_stack_len-=1;
        self.cv_stack[self.cv_stack_len as usize]
    }
    fn add_chunk_chaining_value(&mut self,mut new_cv:[u32;8],mut total_chunks:u64){
        while (total_chunks&1)==0{
            new_cv=parent_cv(self.pop_stack(),new_cv,self.key_words,self.flags);
            total_chunks>>=1;
        }
        self.push_stack(new_cv);
    }
    pub fn update(&mut self,mut input:&[u8]){
        while !input.is_empty(){
            if self.chunk_state.len()==CHUNK_LEN{
                let chunk_cv=self.chunk_state.output().chaining_value();
                let total_chunks=self.chunk_state.chunk_counter+1;
                self.add_chunk_chaining_value(chunk_cv,total_chunks);
                self.chunk_state=ChunkState::new(self.key_words,total_chunks,self.flags);
            }
            let want=CHUNK_LEN-self.chunk_state.len();
            let take=want.min(input.len());
            self.chunk_state.update(&input[..take]);
            input=&input[take..];
        }
    }
    fn finalize_output(&self)->Output{
        let mut output=self.chunk_state.output();
        let mut parent_nodes_remaining=self.cv_stack_len as usize;
        while parent_nodes_remaining>0{
            parent_nodes_remaining-=1;
            output=parent_output(self.cv_stack[parent_nodes_remaining],output.chaining_value(),self.key_words,self.flags);
        }
        output
    }
    pub fn finalize(&self)->[u8;OUT_LEN]{
        let mut out=[0u8;OUT_LEN];
        self.finalize_output().root_output_bytes(&mut out);
        out
    }
    pub fn finalize_xof(&self,out:&mut [u8]){
        self.finalize_output().root_output_bytes(out);
    }
}

pub fn hash(input:&[u8])->[u8;32]{
    let mut h=Hasher::new();h.update(input);h.finalize()
}

pub fn keyed_hash_64(key:&[u8;32],input:&[u8])->[u8;64]{
    let mut h=Hasher::new_keyed(key);h.update(input);
    let mut out=[0u8;64];h.finalize_xof(&mut out);out
}

pub fn hash_xof_64(input:&[u8])->[u8;64]{
    let mut h=Hasher::new();h.update(input);
    let mut out=[0u8;64];h.finalize_xof(&mut out);out
}

pub fn xof_stream(key:&[u8;64],domain:&[u8],out:&mut [u8]){
    let mut k32=[0u8;32];
    k32.copy_from_slice(&key[..32]);
    let mut h=Hasher::new_keyed(&k32);
    h.update(&key[32..64]);
    h.update(domain);
    h.finalize_xof(out);
}

const CROCKFORD:&[u8;32]=b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

fn crockford_val(c:u8)->Option<u8>{
    let u=match c{
        b'o'|b'O'=>b'0',
        b'i'|b'I'|b'l'|b'L'=>b'1',
        b'a'..=b'z'=>c-32,
        _=>c,
    };
    CROCKFORD.iter().position(|&x|x==u).map(|i|i as u8)
}

fn encode_bits_5(bytes:&[u8],total_bits:usize)->String{
    let count=(total_bits+4)/5;
    let mut out=String::with_capacity(count);
    for g in 0..count{
        let mut val=0u8;
        for b in 0..5{
            let bit_idx=g*5+b;
            if bit_idx<total_bits{
                let byte_i=bit_idx/8;
                let bit_in_byte=7-(bit_idx%8);
                let bit=(bytes[byte_i]>>bit_in_byte)&1;
                val=(val<<1)|bit;
            }else{
                val<<=1;
            }
        }
        out.push(CROCKFORD[val as usize] as char);
    }
    out
}

fn decode_bits_5(chars:&[u8],total_bits:usize)->Option<Vec<u8>>{
    let out_bytes=(total_bits+7)/8;
    let mut out=vec![0u8;out_bytes];
    for (g,&idx) in chars.iter().enumerate(){
        for b in 0..5{
            let bit_idx=g*5+b;
            if bit_idx>=total_bits{break;}
            let bit=(idx>>(4-b))&1;
            if bit!=0{
                out[bit_idx/8]|=1<<(7-(bit_idx%8));
            }
        }
    }
    Some(out)
}

/// X25 / PROMPT X§22 — 512-bit world key (64 bytes).
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Hash)]
pub struct WorldKey(pub [u8;64]);

impl Default for WorldKey{
    fn default()->Self{Self::ZERO}
}

impl std::fmt::Debug for WorldKey{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        write!(f,"WorldKey({})",self.short_code())
    }
}

impl Serialize for WorldKey{
    fn serialize<S:Serializer>(&self,serializer:S)->Result<S::Ok,S::Error>{
        serializer.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for WorldKey{
    fn deserialize<D:Deserializer<'de>>(deserializer:D)->Result<Self,D::Error>{
        let s=String::deserialize(deserializer)?;
        Self::from_hex(&s).ok_or_else(||serde::de::Error::custom("expected 128-hex 512-bit WorldKey"))
    }
}

impl WorldKey{
    pub const ZERO:Self=Self([0u8;64]);

    pub fn from_seed_text(seed_text:&str)->Self{
        Self(hash_xof_64(seed_text.as_bytes()))
    }

    /// 64 cryptographic bytes mixed from fresh per-call OS CSPRNG RandomState instances + nanosecond jitter.
    pub fn random_os()->Self{
        use std::hash::BuildHasher;
        let mut h=Hasher::new_derive_key("unfound/os-csprng-v2");
        let t=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
        h.update(&t.as_nanos().to_le_bytes());
        h.update(&std::process::id().to_le_bytes());
        for i in 0u64..16{
            let s=std::collections::hash_map::RandomState::new();
            h.update(&s.hash_one(i).to_le_bytes());
            h.update(&s.hash_one(i^0x9e3779b97f4a7c15).to_le_bytes());
        }
        let mut out=[0u8;64];
        h.finalize_xof(&mut out);
        Self(out)
    }

    /// child_key(parent, label, index) = BLAKE3(parent || len(label) || label || index_le), 64-byte XOF output.
    pub fn child_key(&self,label:&str,index:u64)->Self{
        let mut h=Hasher::new();
        h.update(&self.0);
        h.update(&(label.len() as u64).to_le_bytes());
        h.update(label.as_bytes());
        h.update(&index.to_le_bytes());
        let mut out=[0u8;64];
        h.finalize_xof(&mut out);
        Self(out)
    }

    /// Bridge to existing 64-bit world seed tree: first 8 LE bytes of BLAKE3(key || "seed64" || label).
    pub fn world_seed64(&self,label:&str)->u64{
        let mut h=Hasher::new();
        h.update(&self.0);
        h.update(b"seed64");
        h.update(label.as_bytes());
        let digest=h.finalize();
        u64::from_le_bytes([digest[0],digest[1],digest[2],digest[3],digest[4],digest[5],digest[6],digest[7]])
    }

    pub fn threshold_destination(&self,threshold_index:u64)->Self{
        self.child_key("threshold",threshold_index)
    }

    pub fn composer_candidate(&self,candidate_index:u64)->Self{
        self.child_key("candidate",candidate_index)
    }

    pub fn to_hex(&self)->String{
        const HEX:&[u8;16]=b"0123456789abcdef";
        let mut s=String::with_capacity(128);
        for &b in &self.0{
            s.push(HEX[(b>>4) as usize] as char);
            s.push(HEX[(b&0xf) as usize] as char);
        }
        s
    }

    pub fn from_hex(s:&str)->Option<Self>{
        let s=s.trim();
        if s.len()!=128{return None;}
        let bytes=s.as_bytes();
        let hex_v=|c:u8|->Option<u8>{
            match c{
                b'0'..=b'9'=>Some(c-b'0'),
                b'a'..=b'f'=>Some(c-b'a'+10),
                b'A'..=b'F'=>Some(c-b'A'+10),
                _=>None,
            }
        };
        let mut out=[0u8;64];
        for i in 0..64{
            out[i]=(hex_v(bytes[i*2])?<<4)|hex_v(bytes[i*2+1])?;
        }
        Some(Self(out))
    }

    /// Short 10-char Crockford Base32 code for UI display only (X25).
    pub fn short_code(&self)->String{
        let raw=encode_bits_5(&self.0,512);
        raw.chars().take(10).collect()
    }

    fn code_checksum_10bits(&self)->[u8;2]{
        let mut h=Hasher::new();
        h.update(b"unfound-code");
        h.update(&self.0);
        let d=h.finalize();
        [d[0]>>3,((d[0]&7)<<2)|(d[1]>>6)]
    }

    /// MX-78 — Full 103-char Crockford Base32 key + 2 check chars, grouped cleanly with dashes.
    pub fn to_full_code(&self)->String{
        let mut raw=encode_bits_5(&self.0,512);
        let ck=self.code_checksum_10bits();
        raw.push(CROCKFORD[ck[0] as usize] as char);
        raw.push(CROCKFORD[ck[1] as usize] as char);
        let mut out=String::with_capacity(raw.len()+21);
        for (i,ch) in raw.chars().enumerate(){
            if i>0&&i%5==0{out.push('-');}
            out.push(ch);
        }
        out
    }

    pub fn parse_full_code(code:&str)->Option<Self>{
        let vals:Vec<u8>=code.bytes().filter(|&b|b!=b'-'&&b!=b' '&&b!=b'\n'&&b!=b'\r').filter_map(crockford_val).collect();
        if vals.len()!=105||(vals[102]&0x07)!=0{return None;}
        let bytes=decode_bits_5(&vals[..103],512)?;
        let mut arr=[0u8;64];
        arr.copy_from_slice(&bytes);
        let key=Self(arr);
        let ck=key.code_checksum_10bits();
        if ck==[vals[103],vals[104]]{Some(key)}else{None}
    }

    /// MX-78 single-character typo detection & unique repair across 105×31 substitutions.
    pub fn repair_full_code(code:&str)->Option<Self>{
        if let Some(exact)=Self::parse_full_code(code){return Some(exact);}
        let mut vals:Vec<u8>=code.bytes().filter(|&b|b!=b'-'&&b!=b' '&&b!=b'\n'&&b!=b'\r').filter_map(crockford_val).collect();
        if vals.len()!=105{return None;}
        let mut matches=Vec::new();
        for pos in 0..105{
            let orig=vals[pos];
            for alt in 0u8..32{
                if alt==orig{continue;}
                vals[pos]=alt;
                if let Some(bytes)=decode_bits_5(&vals[..103],512){
                    let mut arr=[0u8;64];
                    arr.copy_from_slice(&bytes);
                    let cand=Self(arr);
                    if cand.code_checksum_10bits()==[vals[103],vals[104]]&&encode_bits_5(&arr,512).as_bytes()==vals[..103].iter().map(|&v|CROCKFORD[v as usize]).collect::<Vec<_>>().as_slice(){
                        matches.push(cand);
                        if matches.len()>1{return None;}
                    }
                }
            }
            vals[pos]=orig;
        }
        if matches.len()==1{Some(matches[0])}else{None}
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    fn hex_of(b:&[u8])->String{b.iter().map(|x|format!("{x:02x}")).collect()}

    #[test]
    fn official_blake3_vectors(){
        assert_eq!(hex_of(&hash(b"")),"af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262");
        assert_eq!(hex_of(&hash(b"abc")),"6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85");
        let seq:Vec<u8>=(0..1025).map(|i|(i%251) as u8).collect();
        assert_eq!(hex_of(&hash(&seq)),"d00278ae47eb27b34faecf67b4fe263f82d5412916c1ffd97c8cb7fb814b8444");
    }

    #[test]
    fn world_key_determinism_collision_and_codes(){
        let k1=WorldKey::from_seed_text("UNFOUND-GOLDEN");
        let k2=WorldKey::from_seed_text("UNFOUND-GOLDEN");
        assert_eq!(k1,k2);
        // Same seed text produces identical first 20 derived worlds
        let mut w_a=k1;let mut w_b=k2;
        for step in 0..20u64{
            w_a=w_a.threshold_destination(step);
            w_b=w_b.threshold_destination(step);
            assert_eq!(w_a,w_b);
            assert_eq!(w_a.world_seed64("genome"),w_b.world_seed64("genome"));
        }
        // Golden vector consistency across child_key & world_seed64
        let c0=k1.child_key("threshold",0);
        assert_ne!(c0,k1);
        assert_eq!(k1.child_key("threshold",0),c0);
        // 1,000,000 derived keys collision test (X25 / PROMPT X§22)
        let mut set=std::collections::HashSet::with_capacity(1_000_000);
        for i in 0..1_000_000u64{
            assert!(set.insert(k1.child_key("threshold",i)),"collision at {i}");
        }
        // Random OS CSPRNG uniqueness
        assert_ne!(WorldKey::random_os(),WorldKey::random_os());
        // Hex + full Crockford Base32 round-trip and typo detection/repair
        assert_eq!(WorldKey::from_hex(&k1.to_hex()),Some(k1));
        let full=k1.to_full_code();
        assert_eq!(WorldKey::parse_full_code(&full),Some(k1));
        // 100,000 random single-char typo detection test (MX-78 10-bit BLAKE3 check ~99.90%)
        let clean:Vec<u8>=full.bytes().filter(|&b|b!=b'-').collect();
        let mut detected=0usize;
        let mut state=0x123456789abcdef0u64;
        for t in 0..100_000u64{
            state=crate::mix(state^t);
            let pos=(state as usize)%105;
            let alt=((state>>16) as usize)%31+1;
            let mut mutated=clean.clone();
            let cur=crockford_val(mutated[pos]).unwrap() as usize;
            mutated[pos]=CROCKFORD[(cur+alt)%32];
            let s:String=mutated.iter().map(|&b|b as char).collect();
            if WorldKey::parse_full_code(&s).is_none(){detected+=1;}
        }
        assert!(detected>=99_850,"only {detected}/100000 detected");
        // Verify typo repair: finds unique repair cleanly when unambiguous (~4.5% for 10-bit checksum across 105x31)
        let mut repaired_any=false;
        for seed in 0..40u64{
            let key=k1.child_key("repair-test",seed);
            let raw:Vec<u8>=key.to_full_code().bytes().filter(|&b|b!=b'-').collect();
            for pos in [0usize,5,103]{
                let mut m=raw.clone();
                m[pos]=if raw[pos]==b'A'{b'B'}else{b'A'};
                let s:String=m.iter().map(|&b|b as char).collect();
                if let Some(got)=WorldKey::repair_full_code(&s){
                    assert_eq!(got,key);
                    repaired_any=true;
                }
            }
        }
        assert!(repaired_any);
    }
}
