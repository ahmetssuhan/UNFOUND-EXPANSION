fn stars(p:vec2f,scale:f32,freq:f32)->vec3f{
    let uv=p*scale;
    let cell=vec2i(floor(uv));let v=random(cell);
    let q=(fract(uv)-.5)-.6*(vec2f(random(cell+33),random(cell-51))-.5);
    let d=length(q);let mag=ramp(1.-freq,1.,v);
    let intensity=mag*mag*(.008/(.003+d*d*2.)+ramp(.09,.0,d)*3.);
    return mix(vec3f(.6,.85,1.),vec3f(1.,.72,.45),random(cell-5))*intensity;
}
// M-90. Density waves with a tilted spiral disk (Berg, S-39).
fn galaxy(p:vec2f)->vec3f{
    let q=rot(.43)*p*vec2f(.78,1.71);
    let r=length(q);let a=atan2(q.y,q.x)+log(.061+r)*2.9;
    let n=fbm(q*7.+f.haze.w*21.);
    let arms=pow(.5+.5*cos(3.*a+n*3.),3.)*1.6+.14;
    let dust=noise(q*101.)*.42+.58;
    return (mix(f.sky.rgb*4.+vec3f(.055,.061,.18),f.accent.rgb*(.42+n),n)*arms*dust*sq(n)+
        vec3f(1.6,.98,.63)*exp(-17.*r))*exp(-2.4*r)+vec3f(1.,.82,.7)*.00095/(r*r+.00018);
}
fn planet(col:vec3f,d:vec3f,center:vec3f,r:f32,rings:bool)->vec3f{
    let side=normalize(cross(center,vec3f(0,1,0)));let up=cross(side,center);
    let p=rot(-.31)*vec2f(dot(d,side),dot(d,up))/r;
    let dist=length(p);
    if dot(d,center)<=0.||dist>2.2{return col;}
    var c=col;let u=vec2f(p.x,p.y*5.6);let a=length(u);
    let ringColor=mix(f.haze.rgb,vec3f(1.,.84,.56),.56);
    let ring=ramp(1.13,1.18,a)*ramp(2.09,1.91,a)*(.15+.58*noise(vec2f(a*120.,5.))+.21*noise(vec2f(a*24.,2.)))*(.3+.7*smoothstep(.01,.039,abs(a-1.71)));
    if rings&&p.y>0.{c=mix(c,ringColor,ring);}
    c+=mix(f.accent.rgb,vec3f(.28,.65,1.),.54)*.47*exp(-abs(dist-1.)*23.);
    if dist<1.{
        let z=sqrt(max(0.,1.-dist*dist));let normal=vec3f(p,z);
        let light=normalize(vec3f(-.74,.6,-.18));
        let nd=sat(dot(normal,light));
        let warp=fbm(p*5.+f.haze.w*7.);
        let lane=noise(vec2f(16.*p.y+warp*1.8,p.x))+noise(vec2f(97.*p.y+warp*10.,3.))*.24;
        let base=mix(f.accent.rgb,vec3f(1.,.72,.56),.26+.57*lane);
        let fres=pow(1.-z,2.);
        c=mix(c,base*(.029+nd*1.42)+vec3f(.16,.48,.92)*fres*(nd*2.+.62),ramp(1.,.995,dist));
    }
    if rings&&p.y<=0.{c=mix(c,ringColor*mix(.4,1.,smoothstep(-.04,.13,abs(p.x))),ring);}
    return c;
}
fn sky_color(d:vec3f)->vec3f{
    let y=d.y;let style_id=style();let fam=family();
    let elev=ramp(-.1,.74,y);
    let sun=dot(d,f.sun.xyz);
    let n=night();let space=kind()==3u;
    let uv=d.xy/(.56+.69*abs(d.z))*vec2f(1.,1.)+d.z*.55;
    var c=mix(f.haze.rgb,f.sky.rgb,pow(elev,.54));
    if space||kind()==2u{
        let q=uv+vec2f(.18,.36)+vec2f(f.haze.w*5.,0.);
        let dust=fbm(q*3.+fbm(q*1.7)*1.9);
        let cloud=pow(ramp(.29,.79,dust),3.);
        c=f.sky.rgb*.36+vec3f(.002,.003,.009)+mix(f.haze.rgb*.68,f.accent.rgb*.33,dust)*cloud*(.48+noise(q*11.));
        c+=galaxy(uv+vec2f(.13,.31))*1.28+stars(uv,98.,.065)+stars(uv,202.,.022);
        c=planet(c,d,normalize(vec3f(.49,.25,-1.)),.247,true);
        c=planet(c,d,normalize(vec3f(-.12,-.25,-1.)),.081,false);
        return c;
    }
    if kind()==6u{return vec3f(.007,.012,.04);}
    if kind()==4u{
        let p=(d.xy);let sun2=length((p-vec2f(.38,.28))*vec2f(1.,1.));
        c=mix(f.haze.rgb,f.sky.rgb,ramp(.04,.94,p.y));
        c+=vec3f(1.,.66,.35)*(ramp(.161,.16,sun2)+.34*exp(-sun2*5.));
        return c;
    }
    if n{
        c+=stars(uv,119.,.042)*smoothstep(.09,.44,y);
        if fam==19u||fam==53u||fam==58u{
            let u=d.x*1.4+d.z*.3;
            let t=time()*.033;let ribbon=.29+.17*sin(u*4.+t)+.15*noise(vec2f(u*6.,t));
            let v=d.y-ribbon;
            c+=mix(vec3f(.06,1.,.54),vec3f(.34,.27,.95),sat(v*3.6))*exp(-abs(v)*6.)*ramp(-.035,.02,v)*(.19+.43*noise(vec2f(151.*u,t)));
        }
    }
    let moon=select(.055,.207,fam==51u||fam==58u);
    if n||fam==2u||fam==1u||fam==40u{
        let dd=length(d-normalize(vec3f(.34,.26,-1.)));
        c+=vec3f(1.,.91,.74)*(.68*ramp(moon,moon*.98,dd)+.10*exp(-dd*6.));
    }
    if y>-.035{
        let p=d.xz/(max(.01,y)+.14)*1.38+vec2f(time()*.009*f.accent.w,f.haze.w*25.);
        let a=fbm(p);let b=fbm(p+vec2f(.18,.18));
        let t=select(.51,.37,rain());
        var cloud=ramp(t,t+.23,a)*ramp(-.035,.22,y);
        if style_id==1u||style_id==2u{cloud=floor(cloud*4.)*.25;}
        let lit=mix(f.sky.rgb,vec3f(1.,.92,.87),select(.81,.12,n));
        let col=mix(lit,mix(f.haze.rgb,f.sky.rgb,.55)*.76,ramp(.49,.72,b));
        c=mix(c,col,cloud*.83);
    }
    let warmth=vec3f(1.,.78,.49);
    if !n{c+=warmth*(.22*pow(sat(sun),8.)+.72*pow(sat(sun),73.)+4.*ramp(.9984,.9989,sun));}
    if fam==15u{c*=vec3f(.08,.46,.57);}
    return c;
}
@fragment fn sky_frag(in:Screen)->@location(0) vec4f{
    var d=ray(in.uv);
    if kind()==4u{d=vec3f((in.uv-.5)*vec2f(1.78,-1.),-1.);}
    return vec4f(sky_color(d),1.);
}
