@group(1) @binding(0) var scene:texture_2d<f32>;
@group(1) @binding(1) var bilinear:sampler;
@group(1) @binding(2) var zbuf:texture_depth_2d;
@group(1) @binding(3) var small:texture_2d<f32>;
@group(1) @binding(4) var medium:texture_2d<f32>;
@group(1) @binding(5) var wide:texture_2d<f32>;
fn tap(uv:vec2f)->vec3f{return textureSampleLevel(scene,bilinear,uv,0.).rgb;}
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
// M-67. Neighboring depth curvature suppresses ambient light in creases.
fn contact(uv:vec2f,z:f32,d:f32)->vec2f{
    if z>=.99999||kind()==4u||style()==1u{return vec2f(1.,0.);}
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
// M-99. Thin lens circle of confusion. Disk samples follow a golden-angle sequence.
fn lens_color(uv:vec2f,z:f32,d:f32,source:vec3f)->vec3f{
    let focus=max(f.lens.x,.09);
    let coc=clamp(abs(1.-focus/max(.048,d))*f.lens.y*min(10.,28./focus),0.,13.);
    if coc<.75||kind()==4u||style()==1u{return source;}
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
fn curtain(uv:vec2f,t:f32,c:vec3f)->vec3f{
    let p=(uv-.5)*vec2f(f.output.x/f.output.y,1.);
    let r=length(p);let a=atan2(p.y,p.x);
    let dots=vec2f(a*12.,2./(.06+r)+time()*8.);
    let stream=noise(dots*vec2f(2.,.14))*noise(dots*.27);
    let glow=mix(f.accent.rgb,vec3f(.69,.78,1.),.53);
    let k=ramp(.0,.84,t);
    return mix(c,glow*(.52+stream*3.)+vec3f(.3,.22,.24)*(1.-r),k)+vec3f(.63,.74,.8)*sq(t);
}
// M-76 Narkowicz filmic curve, S-71.
fn film(v:vec3f)->vec3f{return clamp((v*(2.51*v+.03))/(v*(2.43*v+.59)+.14),vec3f(0.),vec3f(1.));}
fn dither(p:vec2u)->f32{
    let a=array<f32,16>(0.,8.,2.,10.,12.,4.,14.,6.,3.,11.,1.,9.,15.,7.,13.,5.);
    return (a[(p.x%4u)+(p.y%4u)*4u]-7.5)/16.;
}
@fragment fn lens(in:Screen)->@location(0) vec4f{
    var uv=in.uv;let px=1./f.output.zw;
    let pixel=style()==1u;
    if pixel{uv=(floor(uv*f.output.zw)+.5)*px;}
    if family()==15u{uv+=vec2f(.0011*cos(uv.y*35.+time()),.0015*sin(uv.x*43.+time()*.9));}
    if f.lens.w>0.{
        let v=uv-.5;uv=.5+v*(1.-.61*f.lens.w);
    }
    let z=depth(uv);let dist=length(world(uv,z)-f.eye.xyz);
    let source=tap(uv);
    var c=lens_color(uv,z,dist,source);
    let ao=contact(uv,z,dist);
    c*=ao.x;
    let bloom=textureSampleLevel(small,bilinear,uv,0.).rgb*.12+
        textureSampleLevel(medium,bilinear,uv,0.).rgb*.23+
        textureSampleLevel(wide,bilinear,uv,0.).rgb*.35;
    c+=bloom*select(.64,1.17,night());
    if rain()&&kind()!=5u{
        c+=vec3f(.26,.33,.45)*(.34*droplets(uv,.82,396.)+.16*droplets(uv,.64,637.));
    }
    if room(){
        let light=vec3f(-2.15,1.59,.03)-f.eye.xyz;
        let sun_project=f.vp*vec4f(f.eye.xyz+light,1.);
        let w=sun_project.xy/max(sun_project.w,.01)*vec2f(.5,-.5)+.5;
        let diff=uv-w;
        let intensity=exp(-3.4*length(diff));
        c+=select(vec3f(.35,.15,.045),vec3f(.06,.21,.34),kind()==2u)*intensity;
    }
    let v=uv-.5;
    let vignette=1.-dot(v,v)*select(.57,.81,room());
    c*=f.lens.z*vignette;
    if f.lens.w>0.{c=curtain(uv,f.lens.w,c);}
    if style()==4u{c*=vec3f(.95,1.01,1.12);}
    if style()==5u{c=mix(c,vec3f(luma(c)),.43)*vec3f(1.11,1.03,.85);}
    if style()==2u{c=mix(vec3f(luma(c)),c,1.18)*(1.-ao.y*.16);}
    c=film(max(c,vec3f(.0)));
    if style()==3u||style()==6u{
        let tone=luma(c);
        let stroke=sin((uv.x+uv.y*.6)*f.output.x*1.42+noise(uv*271.)*1.8);
        let ink=sat(tone+.09+.06*stroke*(1.-tone)-ao.y*.36);
        c=mix(vec3f(.022,.025,.03),select(vec3f(.96,.91,.8),vec3f(1.,.78,.53),style()==6u),ink);
    }
    if style()==7u{c*=1.-ao.y*.24;c*=.92+.13*random(vec2i(in.pos.xy));}
    if pixel{let d=dither(vec2u(uv*f.output.zw));c=sqvec(floor(sqrt(c)*32.+.5+d*.69)/32.);}
    if f.options.z==1.{c=vec3f(c.r*.7+c.g*.3,c.g*.7+c.b*.3,c.b*.82+c.r*.18);}
    if f.options.z==2.{c=mix(vec3f(luma(c)),c,.43);}
    let noiseValue=random(vec2i(in.pos.xy)+i32(time()*24.)*83)-.5;
    c+=vec3f(noiseValue)*f.origin.w*.012*sqrt(c+.012);
    return vec4f(c,1.);
}
fn sqvec(c:vec3f)->vec3f{return c*c;}
@fragment fn resolve(in:Screen)->@location(0) vec4f{
    let uv=in.uv;
    if style()==1u{return textureLoad(scene,vec2i(uv*f.output.zw),0);}
    let d=vec2f(.68)/f.output.zw;
    let center=tap(uv);
    let low=.25*(tap(uv+d)+tap(uv-d)+tap(uv+vec2f(d.x,-d.y))+tap(uv+vec2f(-d.x,d.y)));
    let contrast=abs(luma(center)-luma(low));
    return vec4f(center+clamp((center-low)*.5,vec3f(-.042),vec3f(.042))*(1.-ramp(.12,.33,contrast)),1.);
}
