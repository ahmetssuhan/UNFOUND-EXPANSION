fn stars(p:vec2f,scale:f32,freq:f32)->vec3f{
    let uv=p*scale;
    let cell=vec2i(floor(uv));let v=random(cell);
    let q=(fract(uv)-.5)-.64*(vec2f(random(cell+33),random(cell-51))-.5);
    let d=length(q);let mag=ramp(1.-freq,1.,v);
    // Y9 physical magnitude distribution (sharp point PSF, realistic blackbody star temperatures 3000K..24000K)
    let intensity=pow(mag,2.6)*(.0042/(.0016+d*d*3.4)+ramp(.055,.0,d)*3.4);
    let temp=random(cell-5);
    let col=select(mix(vec3f(1.,.74,.48),vec3f(1.,.96,.90),temp*2.),mix(vec3f(1.,.96,.90),vec3f(.66,.84,1.),(temp-.5)*2.),temp>.5);
    return col*intensity;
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
    let light=normalize(vec3f(-.74,.6,-.18));
    let ringColor=mix(f.haze.rgb,vec3f(1.,.84,.56),.56);
    // Analytic planet shadow cast onto back half of the ring plane
    let ring_shadow=mix(0.18,1.0,smoothstep(-0.35,0.22,p.x*0.7+p.y*1.4+0.35));
    let ring=ramp(1.13,1.18,a)*ramp(2.09,1.91,a)*(.15+.58*noise(vec2f(a*120.,5.))+.21*noise(vec2f(a*24.,2.)))*(.3+.7*smoothstep(.01,.039,abs(a-1.71)));
    if rings&&p.y>0.{c=mix(c,ringColor*ring_shadow,ring);}
    // MX-131 Rayleigh + Mie + ozone limb scattering edge
    let sunset_limb=mix(vec3f(0.24,0.62,1.0),vec3f(1.0,0.52,0.28),ramp(0.25,-0.25,p.x));
    c+=mix(f.accent.rgb,sunset_limb,.62)*.52*exp(-abs(dist-1.)*22.);
    if dist<1.{
        let z=sqrt(max(0.,1.-dist*dist));let normal=vec3f(p,z);
        let nd=sat(dot(normal,light));
        let warp=fbm(p*5.+f.haze.w*7.);
        let zonal=fbm(vec2f(p.x*3.5,p.y*14.0+warp*1.4));
        let lane=noise(vec2f(16.*p.y+warp*1.8,p.x))+noise(vec2f(97.*p.y+warp*10.,3.))*.24;
        // Ring shadow projected onto planet surface
        let r_cast=select(1.0,mix(0.32,1.0,smoothstep(0.02,0.16,abs(p.y+0.18-p.x*0.08))),rings);
        let limb_dark=1.0-0.48*(1.0-z);
        let base=mix(f.accent.rgb,vec3f(1.,.72,.56),.26+.45*lane+.18*zonal);
        let fres=pow(1.-z,2.4);
        let terminator_warm=exp(-abs(dot(normal,light))*9.0)*0.32;
        c=mix(c,(base*(.032+nd*1.45*r_cast)*limb_dark+sunset_limb*fres*(nd*1.8+.58)+vec3f(0.98,0.46,0.22)*terminator_warm),ramp(1.,.995,dist));
    }
    if rings&&p.y<=0.{c=mix(c,ringColor*mix(.4,1.,smoothstep(-.04,.13,abs(p.x))),ring);}
    return c;
}
fn sky_color(d:vec3f)->vec3f{
    let y=d.y;let style_id=style();let fam=family();let anom=u32(f.grading.w);
    let elev=ramp(-.1,.74,y);
    let sun=dot(d,f.sun.xyz);
    let n=night();let space=kind()==3u;
    let uv=d.xy/(.56+.69*abs(d.z))*vec2f(1.,1.)+d.z*.55;
    // M-93 + Z27 Hillaire multi-scatter atmospheric Rayleigh zenith + ozone band + Mie horizon forward scattering.
    let rayleigh=mix(f.haze.rgb,f.sky.rgb,pow(elev,.54));
    let ozone=vec3f(0.03,0.06,0.14)*smoothstep(0.02,0.38,y)*select(0.55,0.2,n);
    let mie=pow(sat(sun),6.)*vec3f(1.,.76,.48)*exp(-max(0.,y)*3.8)*select(0.52,0.09,n);
    var c=rayleigh+mie+ozone;
    if fam==185u||fam==186u{
        let k=select(.12,.32,fam==186u);
        let delta=length(d-normalize(vec3f(k,.163,-1.)));
        let base=mix(vec3f(.85,.066,.22),vec3f(.061,.014,.175),ramp(-.045,.42,y));
        let nightfall=mix(base,vec3f(.007,.005,.054),ramp(.31,.64,y));
        let glow=vec3f(1.,.165,.035)*.47*exp(-6.*delta);
        let rim=ramp(.145,.143,delta);
        let mask=ramp(.12,.142,fract(y*46.+pow(sat(y*4.),2.)*1.9)) + ramp(.125,.162,y);
        let disc=mix(vec3f(2.,.03,.13),vec3f(3.,1.96,.28),ramp(.038,.283,y));
        return mix(nightfall+glow+stars(uv,183.,.012)*ramp(.21,.58,y)*.53,disc,rim*sat(mask));
    }
    if fam==207u||fam==212u{
        let sp=fbm(uv*3.+f.haze.w*8.);
        let gas=pow(ramp(.42,.88,sp),2.);
        return vec3f(.002,.009,.041)+gas*mix(vec3f(.29,.068,.49),vec3f(.04,.42,.68),fbm(uv*5.))+stars(uv,196.,.049);
    }
    if fam==203u||fam==243u{
        let delta=length(d-normalize(vec3f(.27,.241,-1.)));
        let paper=mix(vec3f(.935,.749,.52),vec3f(.058,.112,.242),ramp(-.11,.66,y));
        // Y17 Nocturne sky: delicate celestial 5-line musical staff arcs & star-note constellations
        let arc_y=y-0.28-0.06*sin(d.x*3.2);
        let staff=ramp(0.42,0.47,abs(fract(arc_y*26.)-0.5))*step(abs(arc_y),0.095)*ramp(0.05,0.22,y);
        let melody=stars(uv,135.,.032)*ramp(0.16,0.46,y)*vec3f(1.,.88,.62);
        return paper*(.94+.08*noise(uv*185.))+vec3f(1.26,.84,.42)*(ramp(.087,.084,delta)+.33*exp(-5.1*delta))+vec3f(.95,.82,.52)*staff*0.28+melody;
    }
    if fam==194u||fam==198u{return mix(f.sky.rgb*.19,f.sky.rgb*.67,ramp(-.3,.37,y));}
    if space||kind()==2u{
        // Y9 Physical deep space: dark first, physical H-alpha/O-III dust-laned nebula, blackbody stars & Doppler black hole
        let q=uv+vec2f(.18,.36)+vec2f(f.haze.w*5.,0.);
        let dust=fbm(q*2.8+fbm(q*1.6)*1.8);
        let lane=smoothstep(0.38,0.68,fbm(q*4.5+vec2f(2.1,-1.3)));
        let cloud=pow(ramp(.36,.84,dust),3.2)*(1.0-0.55*lane);
        let h_alpha=vec3f(.58,.11,.16);
        let o_iii=vec3f(.08,.44,.52);
        let neb=mix(h_alpha,o_iii,fbm(q*2.2+vec2f(4.1,1.7)))*cloud*0.38;
        c=vec3f(.0015,.002,.0055)+f.sky.rgb*.08+neb;
        c+=galaxy(uv+vec2f(.13,.31))*0.78+stars(uv,108.,.055)+stars(uv,235.,.018);
        // MX-74 Physical black hole accretion disk with asymmetric Doppler beaming + Einstein photon ring
        let bh_dir=normalize(vec3f(-0.32,0.22,-1.0));
        let bh_d=length(d-bh_dir);
        if bh_d<0.25{
            let dx_bh=d.x-bh_dir.x;
            let doppler=clamp(1.0-dx_bh*4.2,0.45,1.85);
            let ring_glow=exp(-abs(bh_d-0.068)*115.0);
            let disk_band=exp(-abs(d.y-bh_dir.y+0.12*dx_bh)*88.0)*ramp(0.056,0.22,bh_d);
            let temp_col=mix(vec3f(1.0,0.48,0.16),vec3f(0.95,0.94,1.0),clamp(doppler*0.55-0.1,0.0,1.0));
            let einstein=temp_col*(ring_glow*2.3+disk_band*1.75*doppler);
            c=mix(c,vec3f(0.001,0.001,0.002),ramp(0.064,0.049,bh_d))+einstein;
        }
        c=planet(c,d,normalize(vec3f(.49,.25,-1.)),.247,true);
        c=planet(c,d,normalize(vec3f(-.12,-.25,-1.)),.081,false);
        if fam>=240u&&fam<=242u{
            c=planet(c,d,normalize(vec3f(-0.46,0.34,-0.82)),.142,fam==240u);
            c=planet(c,d,normalize(vec3f(0.18,0.44,-0.88)),.052,false);
        }
        return c;
    }
    if kind()==6u{return vec3f(.007,.012,.04);}
    if kind()==4u{
        let p=(d.xy);let sun2=length((p-vec2f(.38,.28))*vec2f(1.,1.));
        c=mix(f.haze.rgb,f.sky.rgb,ramp(.04,.94,p.y));
        c+=vec3f(1.,.66,.35)*(ramp(.161,.16,sun2)+.34*exp(-sun2*5.));
        return c;
    }
    if n||anom==121u{
        c+=stars(uv,126.,.042)*smoothstep(.08,.44,y);
        // Subtle Milky Way dust band on clear night skies
        let mw_y=abs(d.y-0.36-0.28*d.x);
        let mw=exp(-mw_y*5.5)*ramp(0.05,0.35,y)*(0.45+0.55*fbm(uv*4.2+f.haze.w*9.));
        c+=vec3f(0.11,0.14,0.22)*mw*0.55;
        if fam==19u||fam==53u||fam==58u||fam==145u||fam==155u||anom==57u||(f.haze.w>0.84&&fam<129u){
            let u=d.x*1.4+d.z*.3;
            let t=time()*.033;let ribbon=.29+.17*sin(u*4.+t)+.15*noise(vec2f(u*6.,t));
            let v=d.y-ribbon;
            let curtains=exp(-abs(v)*6.2)*ramp(-.035,.02,v)*(.22+.52*noise(vec2f(151.*u,t)));
            c+=mix(vec3f(.08,.96,.52),vec3f(.68,.18,.62),sat(v*4.2))*curtains;
        }
    }
    // Y22 SkyGenome planetary ring arch & rising ringed giant on exotic / heavy-tailed seeds
    let exotic_sky=(fam<129u||fam==202u||fam==65u||fam==66u)&&!rain()&&(fam==65u||fam==66u||fam==202u||f.haze.w>0.79);
    if exotic_sky&&y>0.02{
        let ring_axis=normalize(vec3f(0.32,0.84,-0.42));
        let proj=dot(d,ring_axis);
        let ring_band=exp(-abs(proj-0.22)*42.0)*(0.35+0.65*noise(vec2f(proj*220.,d.x*3.)))*ramp(0.02,0.16,y);
        let shadow_cut=smoothstep(-0.18,0.14,d.x+0.12);
        c+=mix(f.haze.rgb,vec3f(1.,.90,.74),0.55)*ring_band*select(0.24,0.42,n)*select(1.0,shadow_cut,n);
    }
    let moon=select(.055,.207,fam==51u||fam==58u||anom==120u);
    if n||fam==2u||fam==1u||fam==40u||anom==153u||(f.haze.w>0.68&&fam<129u){
        let mdir=normalize(vec3f(.34,.26,-1.));
        let dd=length(d-mdir);
        let phase_lit=smoothstep(-0.04,0.04,d.x-mdir.x+0.025);
        c+=vec3f(1.,.92,.78)*(.72*ramp(moon,moon*.975,dd)*mix(0.18,1.0,phase_lit)+.11*exp(-dd*6.5));
        if anom==153u||f.haze.w>0.88{
            let dd2=length(d-normalize(vec3f(-.28,.33,-1.)));
            c+=vec3f(.84,.93,1.)*(.58*ramp(moon*.78,moon*.75,dd2)+.09*exp(-dd2*7.));
        }
    }
    if y>-.035{
        let p=d.xz/(max(.01,y)+.14)*1.38+vec2f(time()*.009*f.accent.w,f.haze.w*25.);
        let a=fbm(p);let b=fbm(p+vec2f(.18,.18));
        let cirrus=fbm(p*2.6+vec2f(-time()*.004,1.7))*ramp(.48,.76,fbm(p*1.9));
        let t=select(.51,.37,rain());
        var cloud=sat(ramp(t,t+.23,a)+cirrus*0.32)*ramp(-.035,.22,y);
        if style_id==1u||style_id==10u{cloud=floor(cloud*4.)*.25;}
        let lit=mix(f.sky.rgb,vec3f(1.,.92,.87),select(.81,.12,n));
        let col=mix(lit,mix(f.haze.rgb,f.sky.rgb,.55)*.76,ramp(.49,.72,b));
        let rimLight=pow(sat(sun),8.)*ramp(.016,.17,a-b+.055);
        let detail=(noise(p*13.)-.5)*.18+(noise(p*39.)-.5)*.065;
        cloud=sat(cloud+detail*cloud*(1.-cloud)*2.);
        c=mix(c,col*(.85+.31*sat(.5+(a-b)*2.))+vec3f(.86,.59,.37)*rimLight*select(.69,.1,n),cloud*.91);
    }
    let warmth=vec3f(1.,.78,.49);
    if !n{
        if anom==55u{c=mix(c,vec3f(0.01,0.01,0.02),ramp(.997,.9985,sun));}
        else{c+=warmth*(.22*pow(sat(sun),8.)+.72*pow(sat(sun),73.)+4.*ramp(.9984,.9989,sun));}
        if anom==56u{
            let sun2=dot(d,normalize(vec3f(-f.sun.x,f.sun.y*.85,-f.sun.z)));
            c+=vec3f(.72,.86,1.)*(.16*pow(sat(sun2),8.)+2.8*ramp(.9985,.999,sun2));
        }
        // MX-47: 22-deg Ice Halo around high-latitude/alpine suns & Double Rainbow near anti-solar axis
        let ang=acos(clamp(sun,-1.0,1.0));
        if fam==19u||fam==156u||fam==164u||fam==180u{
            c+=vec3f(0.75,0.85,1.0)*exp(-abs(ang-0.384)*32.0)*0.18;
        }
        let anti=acos(clamp(-sun,-1.0,1.0));
        if rain()||fam==155u||fam==166u||fam==168u||fam==113u{
            let arch=exp(-abs(anti-0.733)*36.0)*sat(y*4.0);
            let band=vec3f(0.85,0.28,0.18)*exp(-sq((anti-0.75)*52.0))+vec3f(0.25,0.85,0.35)*exp(-sq((anti-0.73)*52.0))+vec3f(0.25,0.45,0.95)*exp(-sq((anti-0.71)*52.0));
            c+=band*(arch*0.35+0.12*exp(-abs(anti-0.89)*30.0));
        }
    }
    if anom==122u{
        let crack=abs(fract(fbm(uv*3.4)*4.0)-0.5);
        c+=f.accent.rgb*ramp(0.028,0.005,crack)*1.4;
    }
    if fam==15u{c*=vec3f(.08,.46,.57);}
    return c;
}
@fragment fn sky_frag(in:Screen)->@location(0) vec4f{
    var d=ray(in.uv);
    if kind()==4u{d=vec3f((in.uv-.5)*vec2f(1.78,-1.),-1.);}
    return vec4f(sky_color(d),f32(style()));
}
