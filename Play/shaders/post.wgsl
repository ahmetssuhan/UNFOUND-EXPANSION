@group(1) @binding(0) var scene:texture_2d<f32>;
@group(1) @binding(1) var bilinear:sampler;
@group(1) @binding(2) var zbuf:texture_depth_2d;
@group(1) @binding(3) var small:texture_2d<f32>;
@group(1) @binding(4) var medium:texture_2d<f32>;
@group(1) @binding(5) var wide:texture_2d<f32>;
fn tap(uv:vec2f)->vec3f{return textureSampleLevel(scene,bilinear,uv,0.).rgb;}
fn style_at(uv:vec2f)->u32{
    let res=vec2i(f.output.zw);
    let p=clamp(vec2i(uv*f.output.zw),vec2i(0),res-1);
    return u32(clamp(round(textureLoad(scene,p,0).a),0.,23.));
}
fn down(uv:vec2f,sz:f32)->vec3f{
    let d=vec2f(sz)/vec2f(textureDimensions(scene));let e=vec2f(-d.x,d.y);
    return .25*(tap(uv+d)+tap(uv-d)+tap(uv+e)+tap(uv-e));
}
@fragment fn bright(in:Screen)->@location(0) vec4f{
    let a=down(in.uv,1.);let mag=max(max(a.x,a.y),a.z);
    return vec4f(a*ramp(.64,1.7,mag),1.);
}
@fragment fn blur(in:Screen)->@location(0) vec4f{
    return vec4f(.4*down(in.uv,.65)+.4*down(in.uv,1.65)+.2*tap(in.uv),1.);
}
fn depth(uv:vec2f)->f32{
    let res=vec2i(textureDimensions(zbuf));
    return textureLoad(zbuf,clamp(vec2i(uv*vec2f(res)),vec2i(0),res-1),0);
}
fn contact(uv:vec2f,z:f32,d:f32,st:u32)->vec2f{
    if z>=.99999||kind()==4u||st==1u||st==13u{return vec2f(1.,0.);}
    let px=1./f.output.zw;
    let radius=select(2.,4.,f.options.x>=1.);
    let scale=1./max(.00001,1.-z);
    var ao=0.;var edge=0.;
    var delta=vec2f(radius,0.);
    let cheap=f.options.x<0.;let turns=select(4u,2u,cheap);
    for(var i=0u;i<turns;i++){
        let v=delta*px;
        let a=(z-depth(uv+v))*scale;
        let b=(z-depth(uv-v))*scale;
        ao+=sat((a+b-.0015)*21.)*ramp(.54,.03,max(abs(a),abs(b)));
        edge+=ramp(.035,.19,max(-a,-b));
        delta=select(mat2x2f(.707,.707,-.707,.707)*delta,vec2f(-delta.y,delta.x),cheap);
    }
    return vec2f(1.-ao*select(.123,.194,cheap),sat(edge*.7));
}
fn lens_color(uv:vec2f,z:f32,d:f32,source:vec3f,st:u32)->vec3f{
    let focus=max(f.lens.x,.09);
    let macro_boost=select(1.,2.2,st==23u);
    let coc=clamp(abs(1.-focus/max(.048,d))*f.lens.y*macro_boost*min(10.,28./focus),0.,13.);
    if coc<.75||kind()==4u||st==1u||st==13u{return source;}
    var sum=source*2.;var total=2.;
    let n=select(select(16,7,f.options.x<0.),select(32,48,f.options.x>1.),f.options.x>0.);
    var k=vec2f(1.,0.);
    for(var i=0;i<n;i++){
        k=mat2x2f(-.737369,.67549,-.67549,-.737369)*k;
        let next=uv+k*sqrt((f32(i)+.5)/f32(n))*coc/f.output.xy;
        let c=tap(next);let w=select(.088,1.,(z-depth(next))<.19*(1.-z)+.000004||d<focus);
        let a=w*(1.+sat(luma(c)-.6));
        sum+=a*c;total+=a;
    }
    return mix(source,sum/total,ramp(.65,2.,coc));
}
fn droplets(uv:vec2f,speed:f32,n:f32)->f32{
    let p=vec2f(uv.x+uv.y*.125+time()*.01,uv.y-time()*speed)*vec2f(n,n*.036);
    let id=vec2i(floor(p));
    return ramp(.12,.01,abs(fract(p.x)-.5))*ramp(.4,.0,abs(fract(p.y)-.5))*step(.76,random(id));
}
// X10.3 All 24 portal transition shader modes.
fn curtain(uv:vec2f,t:f32,c:vec3f)->vec3f{
    let mode=u32(f.recipe.z)%24u;
    let p=(uv-.5)*vec2f(f.output.x/f.output.y,1.);
    let r=length(p);let a=atan2(p.y,p.x);
    let glow=mix(f.accent.rgb,vec3f(.69,.78,1.),.53);
    if mode==18u{return mix(c,vec3f(.01,.012,.02),ramp(.0,.85,t));} // slow fade
    if mode==22u{return c+vec3f(1.,.96,.88)*sq(t)*2.6;} // white light bloom
    if mode==4u{ // paper tear
        let seam=abs(p.x+0.12*sin(p.y*9.+noise(uv*12.)*2.4));
        let k=ramp(t*0.95-0.06,t*0.95+0.02,seam);
        return mix(vec3f(.95,.91,.82)*(0.7+0.3*noise(uv*45.)),c,k);
    }
    if mode==5u{ // pixel cascade
        let blk=floor(uv*vec2f(48.,27.));
        let drop=t*1.4-random(vec2i(blk))*0.55;
        return select(c,glow*0.2,drop>0.5);
    }
    if mode==6u{ // ink flood
        let ink=ramp(1.3-t*1.4,0.8-t*1.4,r+fbm(p*4.)*.35);
        return mix(c,vec3f(.02,.02,.03),ink);
    }
    if mode==9u{ // underwater bubbles
        let bub=sin(uv.x*40.+time()*4.)*cos(uv.y*25.-time()*6.);
        return mix(c,vec3f(.06,.24,.36)+vec3f(.1,.22,.28)*sat(bub),ramp(0.,.85,t));
    }
    if mode==15u{ // TV static
        let snow=random(vec2i(uv*320.)+i32(time()*60.)*37);
        return mix(c,vec3f(snow)*(0.8+0.2*sin(uv.y*480.)),ramp(0.,.65,t));
    }
    if mode==23u{ // kaleidoscope 6-fold
        let ka=abs((a%1.04719)-.52359);
        let kuv=.5+vec2f(cos(ka),sin(ka))*r;
        return mix(c,tap(kuv)*1.2,ramp(0.,.7,t));
    }
    let dots=vec2f(a*12.,2./(.06+r)+time()*8.);
    let stream=noise(dots*vec2f(2.,.14))*noise(dots*.27);
    let k=ramp(.0,.84,t);
    return mix(c,glow*(.52+stream*3.)+vec3f(.3,.22,.24)*(1.-r),k)+vec3f(.63,.74,.8)*sq(t);
}
// MX-95 AgX-inspired filmlike highlight roll-off blended with crisp ACES shoulder.
fn film(v:vec3f)->vec3f{
    let x=max(v,vec3f(0.));
    let aces=clamp((x*(2.51*x+.03))/(x*(2.43*x+.59)+.14),vec3f(0.),vec3f(1.));
    let lum=dot(x,vec3f(.2126,.7152,.0722));
    let desat=mix(x,vec3f(lum),ramp(0.85,3.4,lum)*0.45);
    let agx=clamp(desat/(vec3f(1.)+desat),vec3f(0.),vec3f(1.));
    return mix(aces,pow(agx,vec3f(.92)),0.35);
}
fn kuwahara_light(uv:vec2f,base:vec3f)->vec3f{
    let d=2.0/f.output.zw;
    let s1=tap(uv+vec2f(d.x,0.))+tap(uv-vec2f(d.x,0.));
    let s2=tap(uv+vec2f(0.,d.y))+tap(uv-vec2f(0.,d.y));
    return mix(base,(s1+s2)*0.25,0.48);
}
@fragment fn lens(in:Screen)->@location(0) vec4f{
    var uv=in.uv;
    if family()==201u{let d=uv-.5;uv=clamp(.5+d*(1.+dot(d,d)*.094),vec2f(.0),vec2f(1.));}
    let px=1./f.output.zw;
    let st=style_at(uv);
    if family()==15u{uv+=vec2f(.0011*cos(uv.y*35.+time()),.0015*sin(uv.x*43.+time()*.9));}
    if f.lens.w>0.{let v=uv-.5;uv=.5+v*(1.-.61*f.lens.w);}
    let z=depth(uv);let dist=length(world(uv,z)-f.eye.xyz);
    let source=tap(uv);
    var c=lens_color(uv,z,dist,source,st);
    if st==2u||st==19u{c=kuwahara_light(uv,c);}
    let ao=contact(uv,z,dist,st);
    // Z27 short screen-space contact shadow trace on Med/High
    var contact_sh=1.0;
    if f.options.x>=1.&&z<0.9999&&kind()!=4u&&!room()&&dist<45.{
        let sun_scr=(f.vp*vec4f(f.eye.xyz+f.sun.xyz*4.0,1.)).xy;
        let step_uv=normalize(sun_scr+vec2f(1e-4))*px*2.2;
        for(var s_k=1;s_k<=4;s_k++){
            let z_s=depth(uv+step_uv*f32(s_k));
            if z-z_s>0.00018&&z-z_s<0.006{contact_sh-=0.085;}
        }
    }
    c*=ao.x*max(contact_sh,0.62);
    let bloom=textureSampleLevel(small,bilinear,uv,0.).rgb*.12+
        textureSampleLevel(medium,bilinear,uv,0.).rgb*.23+
        textureSampleLevel(wide,bilinear,uv,0.).rgb*.35;
    let neon_world=st==22u||st==4u||family()==204u||family()==205u||family()==207u||family()==209u||family()==210u||family()==212u||family()==214u;
    let bloom_str=select(select(.075,.16,night()),.24,neon_world||st==5u);
    c+=bloom*bloom_str;
    if rain()&&kind()!=5u{c+=vec3f(.26,.33,.45)*(.12*droplets(uv,.82,396.)+.06*droplets(uv,.64,637.));}
    if room(){
        let light=vec3f(-2.15,1.59,.03)-f.eye.xyz;
        let sun_project=f.vp*vec4f(f.eye.xyz+light,1.);
        let w=sun_project.xy/max(sun_project.w,.01)*vec2f(.5,-.5)+.5;
        let intensity=exp(-3.4*length(uv-w));
        c+=select(vec3f(.35,.15,.045),vec3f(.06,.21,.34),kind()==2u)*intensity;
    }
    // Purkinje scotopic blue shift when active in dark recipes.
    let purk=f.grading.z*ramp(0.25,0.02,luma(c));
    c=mix(c,vec3f(.62,.76,1.08)*luma(c),purk);
    let v=uv-.5;
    let vignette=1.-dot(v,v)*select(.24,.56,room());
    c*=f.lens.z*vignette;
    if f.lens.w>0.{c=curtain(uv,f.lens.w,c);}
    // Adaptive local contrast micro-sharpen so textures stay crisp (zero soft/144p look)
    if st!=1u&&st!=2u&&st!=19u&&f.lens.w<0.01&&f.lens.y<0.25{
        let blur4=.25*(tap(uv+vec2f(px.x,0.))+tap(uv-vec2f(px.x,0.))+tap(uv+vec2f(0.,px.y))+tap(uv-vec2f(0.,px.y)));
        c=max(c+clamp((source-blur4)*0.34,vec3f(-0.07),vec3f(0.07))*f.lens.z,vec3f(0.));
    }
    if st==4u{c=mix(vec3f(luma(c)),c,.42)*vec3f(.95,1.02,1.15);}
    else if st==5u{c=mix(c,vec3f(luma(c)),.38)*vec3f(1.12,1.04,.92)+vec3f(.04,.025,.04);}
    else if st==2u||st==10u{c=mix(vec3f(luma(c)),c,1.18)*(1.-ao.y*select(.16,.52,st==10u));}
    else if st==19u{c=mix(vec3f(luma(c)),c,1.25)*(0.94+0.12*noise(uv*120.));}
    else if st==14u{c=mix(c,vec3f(.96,.88,.76),0.08)*(1.-ao.y*.1);}
    c=film(max(c,vec3f(.0)));
    if st==3u||st==6u||st==20u{
        let tone=luma(c);
        let hatch1=sin((uv.x+uv.y*.6)*f.output.x*1.35+noise(uv*240.)*1.6);
        let hatch2=sin((uv.x-uv.y*.7)*f.output.x*1.35);
        let stroke=select(hatch1,min(hatch1,hatch2),tone<.38);
        let ink=sat(tone+.08+.08*stroke*(1.-tone)-ao.y*.42);
        var paper=select(vec3f(.96,.91,.8),vec3f(1.,.86,.64),st==6u);
        if st==20u&&c.r>c.b*1.6&&c.r>.3{paper=vec3f(.86,.14,.12);} // Sumi-e vermilion accent
        c=mix(vec3f(.022,.025,.03),paper,ink);
    }else if st==7u{
        let gran=0.90+0.14*noise(uv*180.)+0.06*fbm(uv*36.);
        c=mix(c,vec3f(.97,.94,.87),0.12)*gran*(1.-ao.y*.42);
    }else if st==8u||st==15u{
        let grid=max(step(.97,fract(uv.x*32.)),step(.97,fract(uv.y*18.)));
        c=vec3f(.03,.08,.22)+vec3f(.35,.82,1.)*(ao.y*1.2+grid*.22);
    }else if st==16u{
        let h=sat(luma(c)*1.3);
        c=mix(mix(vec3f(.06,.04,.35),vec3f(.95,.2,.25),ramp(0.,.55,h)),vec3f(1.,.95,.55),ramp(.45,1.,h));
    }else if st==17u{
        let l=luma(c);c=clamp(c*(1.-l)/max(l,.05),vec3f(0.),vec3f(1.));
    }else if st==21u{
        let off=vec2f(2.5/f.output.x,1.2/f.output.y);
        let r=luma(tap(uv+off));let b=luma(tap(uv-off));
        c=vec3f(r*.95,b*.78,b*.88)*(1.-ao.y*.3);
    }else if st==22u{
        c=vec3f(c.r*1.05,c.g*.99,c.b*1.09);
    }
    if family()==201u{c*=.96+.04*sin(in.pos.y*2.42);}
    if st!=0u&&family()==198u{c=vec3f(.022,.054,.046)+vec3f(.88,.905,.74)*(ao.y*.9+luma(c)*.77);}
    if st!=0u&&family()==193u{c=mix(vec3f(.04,.13,.24),mix(vec3f(.72,.30,.18),vec3f(.96,.88,.70),sat(luma(c)*1.5)),ramp(.13,.92,luma(c)));}
    if f.options.z==1.{c=vec3f(c.r*.7+c.g*.3,c.g*.7+c.b*.3,c.b*.82+c.r*.18);}
    if f.options.z==2.{c=mix(vec3f(luma(c)),c,.43);}
    if f.recipe.w>0.5{
        let dbg=vec3f(f32((st*7u)%24u)/23.,f32((st*13u+5u)%24u)/23.,f32((st*19u+11u)%24u)/23.);
        c=mix(c,dbg,0.38);
    }
    let noiseValue=random(vec2i(in.pos.xy)+i32(time()*24.)*83)-.5;
    c+=vec3f(noiseValue)*f.origin.w*select(.004,.011,night()||room())*sqrt(c+.012);
    return vec4f(c,1.);
}
@fragment fn resolve(in:Screen)->@location(0) vec4f{
    let uv=in.uv;
    let d=vec2f(.68)/f.output.zw;
    let center=tap(uv);
    let low=.25*(tap(uv+d)+tap(uv-d)+tap(uv+vec2f(d.x,-d.y))+tap(uv+vec2f(-d.x,d.y)));
    let contrast=abs(luma(center)-luma(low));
    return vec4f(center+clamp((center-low)*.5,vec3f(-.042),vec3f(.042))*(1.-ramp(.12,.33,contrast)),1.);
}
