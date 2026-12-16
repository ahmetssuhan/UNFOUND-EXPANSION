@group(1) @binding(0) var shade_tex:texture_depth_2d;
@group(1) @binding(1) var shade_sampler:sampler_comparison;
@group(1) @binding(2) var glimpse:texture_2d<f32>;
@group(1) @binding(3) var linear_filter:sampler;
struct Input{
    @location(0) pos:vec3f,@location(1) normal:vec4f,@location(2) color:vec4u,@location(3) chunk:vec4f
}
struct Surface{
    @builtin(position) pos:vec4f,@location(0) point:vec3f,@location(1) n:vec3f,@location(2) base:vec3f,
    @location(3) @interpolate(flat) mat:u32,@location(4) projected:vec4f,
}
fn move_vertex(v:Input)->vec3f{
    let m=v.color.w;var p=v.pos+v.chunk.xyz;let q=p+f.origin.xyz;let t=time();let w=f.accent.w;
    if m==5u||m==6u||m==21u||m==28u{
        let strength=select(.053,.012,m==28u);
        let wave=sin(t*1.56+q.x*1.7+q.z*.8)+.42*sin(t*3.7+q.z*2.4);
        p.x+=strength*w*wave*select(.68,1.,m==6u);
        p.z+=strength*w*.47*cos(q.y*2.+q.z+t*1.2);
    }
    if m==14u{p.y+=.034*sin(q.x*1.17+q.z*.4+t)*cos(q.z*1.6+t*.94);}
    if m==20u{p+=vec3f(.083*sin(t*.67+q.z*5.),.10*cos(t*.57+q.x*7.),.04*sin(t*.81+q.y*2.));}
    if m==29u{p.x+=sin(t*.053+q.z*.008)*3.;}
    if m==31u{p.y+=sin(t+q.y*.36)*.14;}
    return p;
}
@vertex fn vs_shadow(v:Input)->@builtin(position) vec4f{
    if (v.color.w>=15u&&v.color.w<=21u)||v.color.w==25u||v.color.w==29u||v.color.w==31u{return vec4f(2.,2.,2.,1.);}
    return f.shadow*vec4f(move_vertex(v),1.);
}
@vertex fn vs(v:Input)->Surface{
    let p=move_vertex(v);let clip=f.vp*vec4f(p,1.);
    let col=vec3f(v.color.xyz)/255.;
    return Surface(clip,p,v.normal.xyz,col*col,v.color.w,clip);
}
fn shadows(p:vec3f,n:vec3f)->f32{
    let offset=select(.025,.00195,room());
    let q=(f.shadow*vec4f(p+n*offset,1.)).xyz;
    let uv=q.xy*vec2f(.5,-.5)+.5;
    let edge=max(abs(q.x),abs(q.y));if edge>1.||q.z>1.||q.z<0.{return 1.;}
    let light=textureSampleCompareLevel(shade_tex,shade_sampler,uv,q.z-.000017);
    var amount=light;
    if f.options.x>0.||(room()&&f.options.x>=0.){
        let d=vec2f(.86,.33)/vec2f(textureDimensions(shade_tex));
        let k=vec2f(-d.y,d.x);
        amount=(light*2.+textureSampleCompareLevel(shade_tex,shade_sampler,uv+d,q.z-.000017)+textureSampleCompareLevel(shade_tex,shade_sampler,uv-d,q.z-.000017)+textureSampleCompareLevel(shade_tex,shade_sampler,uv+k,q.z-.000017)+textureSampleCompareLevel(shade_tex,shade_sampler,uv-k,q.z-.000017))/6.;
    }
    return mix(amount,1.,ramp(.82,1.,edge));
}
fn base_uv(p:vec3f,n:vec3f)->vec2f{
    let v=abs(n);if v.y>max(v.x,v.z){return p.xz;}if v.x>v.z{return p.zy;}return p.xy;
}
fn windows(uv:vec2f,n:vec3f,h:f32)->vec4f{
    let a=uv/vec2f(1.62,2.82);let t=fract(a);let i=vec2i(floor(a));let r=random(i+vec2i(i32(h*103.)));
    let win=step(.105,t.x)*step(t.x,.9)*step(.21,t.y)*step(t.y,.88);
    let shade=.54+.46*t.y;
    let on=step(select(.86,.68,night()),r);
    let tint=mix(vec3f(1.,.59,.22),vec3f(.38,.85,1.),step(.46,random(i-16)));
    let lit=tint*shade*on*win*select(.56,1.48,night());
    return vec4f(lit,win);
}
fn tex_color(m:u32,uv:vec2f,q:vec3f,n:vec3f,c:vec3f)->vec3f{
    var a=c;let h=f.haze.w;
    if m==1u||m==7u{
        let k=select(uv,uv.yx,m==7u||abs(n.y)>.75);let g=k*vec2f(3.1,24.)+h*8.;
        let bend=noise(g*vec2f(.61,.24))*1.73;
        let f1=noise(g+bend);let strip=sin((g.y+bend*2.+f1)*3.8);
        a*=.85+.22*f1+.077*strip+.073*noise(g*6.);
        if m==7u{a*=.68+.48*noise(g*.63);a=mix(a,f.ambient.rgb*.48,.43*ramp(.49,.72,noise(uv*.8)+n.y*.28));}
    }
    if m==2u||m==24u||m==8u||m==12u{
        let weather=noise(uv*2.1+h*10.);
        let grain=noise(uv*128.);
        a*=.80+.18*weather+.14*grain+.056*noise(uv*25.);
        if m==8u{a*=.66+.6*noise(uv*5.4+weather*2.);}
        if m==12u{
            let u=uv*vec2f(2.1,5.);let t=vec2f(u.x+floor(u.y)*.5,u.y);let d=abs(fract(t)-.5);
            let joint=max(smoothstep(.45,.48,d.x),smoothstep(.42,.46,d.y));a=mix(a*(.75+random(vec2i(floor(t)))*.44),a*1.75,joint*.65);
        }
    }
    if m==3u||m==13u||m==28u{
        let weave=.037*(cos(1027.*uv.x)+sin(1161.*uv.y))*ramp(5.,1.,length(f.eye.xyz-(q-f.origin.xyz)));
        a*=.81+noise(uv*191.)*.24+weave+.13*noise(uv*7.);
        if m==13u{
            let b=abs(fract((uv+.5)*vec2f(4.,3.))-.5);
            let d=b.x+b.y;let line=ramp(.04,.012,abs(d-.37));
            a=mix(a,vec3f(.85,.52,.23),line*.46+step(d,.11)*.73);
        }
    }
    if m==32u{a*=.77+.29*noise(q.xz*1.3+h*13.)+.14*noise(q.xz*31.);}
    if m==5u||m==6u{a*=.83+.25*noise(q.xz*1.46)+.18*sat(n.y);}
    if m==23u{a*=.86+.24*random(vec2i(floor(uv*8.)));}
    if m==9u||m==26u{
        let grain=noise(uv*119.);let n1=noise(uv*3.);a*=.65+.22*n1+.44*grain;
        if m==26u{let t=abs(fract(uv*1.5)-.5);a*=1.-.48*ramp(.48,.498,max(t.x,t.y));}
        if m==9u{a*=.79+.44*noise(.59*uv+n1);}
    }
    return a;
}
// A distant opening borrows its surface from the object. Nearby it resolves to
// the destination camera at the same projected screen coordinates.
fn portal(p:vec3f,screen:vec2f)->vec3f{
    let q=p-f.gate.xyz;
    let fam=family();
    var xy=vec2f(dot(q.xz,f.aperture.xy),q.y);
    if room(){xy=q.xy;}
    if length(q)>6.{xy=fract(p.xy*.5)*2.-1.;}
    let t=time()*select(1.,.23,f.options.y>.5);
    let wave=vec2f(sin((q.y+t)*6.),cos((q.x+t)*7.));
    let opening=textureSampleLevel(glimpse,linear_filter,screen+wave*.0011,0.).rgb;
    let field=fbm(xy*1.831+vec2f(.12*t,-t*.42)+f.aperture.z*15.);
    let radius=length(xy*vec2f(1.,.72));
    let spiral=.5+.5*cos(14.*radius+field*6.-t*1.6);
    let glints=stars(xy*.2+vec2f(0.,t*.014),91.,.086);
    let gold=vec3f(1.,.51,.12);
    var glow=mix(vec3f(.04,.67,.99),f.accent.rgb,.49);
    var c=mix(vec3f(.024,.018,.09),glow,sq(field+.17*spiral))+.38*pow(sat(radius*.87),4.)*glow+glints*.61;
    if room(){
        c=mix(vec3f(.02,.06,.21),vec3f(.64,.91,1.),field*.73+.14*spiral)+glints*.69;
    }else if kind()==3u{
        let r=length(xy)/2.19;let a=atan2(xy.y,xy.x);
        let warp=vec2f(a*2.,log(.016+r)*7.-t*1.78);
        let band=.61+.44*noise(warp*3.+f.aperture.z*41.);
        let accretion=exp(-abs(r-.443)*17.)*band;
        c=glow*(.034+.21*field)+glints*.7;
        c*=ramp(.39,.62,r);
        c+=mix(gold,vec3f(.38,.61,1.),sat(.5+.49*cos(a+t)))*accretion*4.6;
        c+=gold*.43*exp(-abs(xy.y+.13*xy.x)*9.6)*ramp(.24,.97,r);
    }else if fam==1u||fam==61u{
        let v=vec2i(floor(xy*9.));let beat=floor(t*3.);
        let h=random(v+vec2i(2,i32(beat)));
        let stripe=step(.95,random(vec2i(v.y,i32(beat))));
        c=vec3f(.049,.021,.155)+mix(vec3f(.22,.83,.66),vec3f(.55,.2,.96),field)*(.067+.24*h+.7*step(.91,h)+stripe*.27);
    }else if fam==3u||fam==27u{
        let v=vec2i(floor(xy*19.));
        let rows=.57+.41*sin(xy.y*302.+t*7.);
        c=vec3f(.046,.003,.123)+mix(vec3f(.0,.84,1.),vec3f(1.,.029,.32),.5+.5*sin(t+xy.y*2.))*(.01+.28*random(v)+.51*spiral)*rows;
    }else if fam==4u{
        let e=random(vec2i(floor(xy*171.))+i32(floor(t*18.)));
        let line=.06+.7*ramp(.075,.0,abs(fract(.5*xy.y+.31*t)-.5));
        c=vec3f(.63,.92,.74)*(.047+.34*e+line)*(.65+.35*sin(xy.y*218.));
    }else if fam==5u{
        let r=length(xy);let a=atan2(xy.x,xy.y);
        c=vec3f(.078,.025,.008)+gold*(.18*field+sq(ramp(.62,1.352,r))*.97+abs(sin(a*15.))*.28*smoothstep(.89,1.25,r));
        let v=vec2f(sin(t*.56),cos(t*.56));let u=vec2f(sin(t*.05+1.4),cos(t*.05+1.4));
        c+=gold*1.73*ramp(.047,.032,min(length(xy-v*clamp(dot(xy,v),0.,1.17)),length(xy-u*clamp(dot(xy,u),0.,.76))));
        c+=gold*ramp(.15,.12,r);
    }else if kind()==5u{
        let s=xy.x+xy.y*.58;
        c=mix(vec3f(.008,.021,.099),vec3f(.51,.73,.86),.16+.25*field+.21*sin(s*1.4+t*.5))+.18*glints+gold*exp(-11.*abs(s-.32));
    }else if fam==2u||fam==33u||fam==16u{
        glow=vec3f(.31,.69,.93);
        c=vec3f(.013,.03,.096)+mix(glow,gold,field*field)*(.24*spiral+.64*sq(field+.06))+glints*.83;
    }
    // The child's star appears in quite different materials.
    let star=pow(sat(1.-abs(xy.x)*8.-abs(xy.y)*1.9),2.)+pow(sat(1.-abs(xy.y)*10.-abs(xy.x)*2.2),2.);
    if !room()&&kind()!=3u&&fam!=5u{c+=star*vec3f(1.,.84,.48)*2.8;}
    let mask=ramp(4.,1.8,length(q))*f.gate.w;
    return mix(c,opening*1.04+glow*(.028+field*.082)+glints*.18,mask*.991);
}
@fragment fn shade(v:Surface,@builtin(front_facing) front:bool)->@location(0) vec4f{
    let m=v.mat;let p=v.point;let q=p+f.origin.xyz;
    let dv=f.eye.xyz-p;let dist=max(.001,length(dv));let view=dv/dist;
    var n=normalize(v.n);if dot(view,n)<0.{n=-n;}
    let uv=base_uv(q,n);let screen=v.projected.xy/v.projected.w*vec2f(.5,-.5)+.5;
    let fam=family();let style_id=style();let h=f.haze.w;let t=time();
    let b=v.base;let in_room=room();
    if m==18u{return vec4f(portal(p,screen),1.);}
    if m==19u{return vec4f(sky_color(-view),1.);}
    if m==25u{return vec4f(b*3.3,1.);}
    var col=b;
    let self_lit=(m>=15u&&m<=17u)||m==20u||m==27u||m==30u||m==31u;
    if self_lit{
        var e=1.;
        if m==15u{e=2.56;}
        if m==16u{e=4.8;}
        if m==17u{e=1.08;}
        if m==20u{e=2.1;}
        if m==27u{e=(1.1+.1*cos(uv.y*761.+t*2.))*(.94+.16*noise(uv*81.+floor(t*10.)));}
        if m==31u{e=.67;}
        col=b*e;
    }else{
        let far=ramp(22.,92.,dist);
        var color=b;
        if far<1.{color=mix(tex_color(m,uv,q,n,b),b,far);}
        var shadow=1.;
        if kind()!=4u&&(f.options.x>=0.||(!(kind()==5u||kind()==3u)&&dist<52.)){shadow=shadows(p,n);}
        let ndl=max(dot(n,f.sun.xyz),0.);
        let up=sat(.5+.5*n.y);
        var sun_color=mix(vec3f(1.,.88,.71),f.haze.rgb,.19)*f.sun.w;
        var amb=mix(vec3f(.19,.156,.185),vec3f(.5,.65,.79),up);
        if night(){amb=mix(vec3f(.089,.073,.14),f.sky.rgb*.51+vec3f(.24,.29,.45),up);}
        if kind()==6u||kind()==5u{sun_color*=.17;amb*=.35;}
        if kind()==3u{amb=vec3f(.08,.09,.17);sun_color=vec3f(.95,.82,.69)*1.7;}
        if in_room{
            let wall=.46+.54*ramp(.0,.44,min(2.36-abs(p.x),2.71-abs(p.z)));
            let occl=mix(.57,1.,ramp(0.,.54,p.y));
            let aa=select(wall,occl,abs(n.y)<.63);
            let window=sat(1.-length((p-vec3f(-2.14,1.55,.1))*vec3f(.22,.31,.27)));
            if kind()==1u{
                sun_color=vec3f(3.2,1.93,.82);
                amb=(mix(vec3f(.28,.17,.16),vec3f(.34,.34,.43),up)+vec3f(.35,.42,.55)*window)*aa;
            }else{
                sun_color=vec3f(.34,.58,1.6);
                amb=(mix(vec3f(.19,.12,.32),vec3f(.24,.44,.64),up)+vec3f(.28,.46,.76)*window)*aa;
            }
        }
        let water=m==14u;
        let metal=m==4u||m==10u||m==11u||m==22u;
        let wet=(rain()&&(m==9u||m==26u))||water;
        var lit=ndl;
        if style_id==2u{lit=mix(ndl,floor(ndl*3.99)*.32,.65);}
        let fres=pow(1.-sat(dot(n,view)),4.);
        let leaf=m==5u||m==6u||m==21u;
        if leaf{lit=.26+.74*abs(dot(n,f.sun.xyz));amb+=vec3f(.08,.14,.034);}
        col=color*(amb+lit*sun_color*shadow);
        let phong=pow(sat(dot(n,normalize(f.sun.xyz+view))),select(44.,112.,metal));
        col+=phong*sun_color*shadow*select(.049,.78,metal||wet);
        let reflection=reflect(-view,n);
        let env=mix(f.haze.rgb,f.sky.rgb,sat(reflection.y));
        if metal{col+=color*(.12+fres*.54)+env*(.047+.36*fres);if m==10u{col=mix(col,env,.53);}}
        if m==11u&&abs(n.y)<.5{
            let w=windows(uv,n,h);
            col=mix(col,col*.35+env*.17,w.w)+w.rgb;
        }
        if m==22u{col+=b*(.36+fres*1.2+.36*abs(n.y));}
        if m==4u&&fam==5u{col+=vec3f(.14,.054,.009);}
        if wet{
            let wave=noise(q.xz*vec2f(2.1,13.)+t*.61);
            if water{
                col=mix(color*.54,env*(.53+.32*wave),sat(.32+fres));
                col+=vec3f(.9,.88,.68)*ramp(.68,.94,wave)*.32;
                if fam==18u{col=b*(1.4+wave*1.6);}
            }else{
                let puddle=ramp(.46,.72,noise(q.xz*1.12+wave*.06));
                col=mix(col,col*.46+env*.29,puddle);
                if fam==3u{col+=mix(f.accent.rgb,vec3f(1.,.028,.26),noise(q.xz*vec2f(.74,.031)+h))*(.08+.57*puddle)*(.22+.8*fres)*wave;}
            }
        }
        for(var i=0u;i<u32(f.options.w);i++){
            let delta=f.light_pos[i].xyz-p;let d2=dot(delta,delta);
            let range=f.light_pos[i].w;
            if d2<range*range{
                let light_dir=delta*inverseSqrt(max(d2,.0001));
                let energy=f.light_rgb[i].w*sq(1.-d2/(range*range))/(.42+d2);
                let diff=max(.0,dot(light_dir,n));
                let spec=pow(sat(dot(n,normalize(light_dir+view))),42.)*select(.05,1.4,metal||wet);
                col+=f.light_rgb[i].rgb*(color*(.07+diff)+spec)*energy;
            }
        }
        if f.gate.w>.0{
            let dl=f.gate.xyz-p;let attenuation=1./(.24+dot(dl,dl));
            col+=mix(vec3f(.37,.81,1.),f.accent.rgb,.32)*attenuation*color*1.4;
        }
        if fam==15u{col*=vec3f(.48,1.,1.18)*(.81+.61*sq(noise(p.xz*3.+t*.66)));}
        if fam==42u{col=col*(.8+.66*cos(2.*view+vec3f(1.,3.,5.)+p.y));}
        if style_id==8u{
            let g=abs(fract(uv)-.5);let k=ramp(.45,.491,max(g.x,g.y));
            col=vec3f(.004,.007,.016)+f.accent.rgb*k*1.8;
        }
    }
    if !in_room&&kind()!=4u&&kind()!=3u{
        let density=f.sky.w;
        let heightfade=select(1.,1.+.5*sat(abs(p.y)/44.),kind()==7u);
        let fog=1.-exp2(-density*heightfade*max(0.,dist-4.)*(.64+.004*dist));
        let glow=pow(sat(dot(-view,f.sun.xyz)),12.);
        var air=mix(f.haze.rgb,f.sky.rgb,ramp(.0,.74,-view.y));
        if !night(){air+=vec3f(.21,.15,.094)*glow;}
        if kind()==5u||kind()==6u{air*=.19;}
        col=mix(col,air,fog*select(1.,.71,self_lit));
    }
    if in_room{
        let shaft=ramp(-.61,.9,-p.x)*ramp(2.5,1.2,abs(p.z));
        col+=select(vec3f(.085,.038,.012),vec3f(.018,.039,.11),kind()==2u)*shaft;
    }
    return vec4f(max(col,vec3f(0.)),1.);
}
