@group(1) @binding(0) var shade_tex:texture_depth_2d;
@group(1) @binding(1) var shade_sampler:sampler_comparison;
@group(1) @binding(2) var glimpse:texture_2d<f32>;
@group(1) @binding(3) var linear_filter:sampler;
struct Input{
    @location(0) pos:vec3f,@location(1) normal:vec4f,@location(2) color:vec4u,@location(3) chunk:vec4f
}
struct Surface{
    @builtin(position) pos:vec4f,@location(0) point:vec3f,@location(1) n:vec3f,@location(2) base:vec3f,
    @location(3) @interpolate(flat) mat:u32,@location(4) projected:vec4f,@location(5) @interpolate(flat) ov_style:i32,
}
fn move_vertex(v:Input)->vec3f{
    let m=v.color.w;var p=v.pos+v.chunk.xyz;let q=p+f.origin.xyz;
    var t=time();
    if style()==14u{t=floor(t*12.)/12.;}
    let w=f.accent.w;
    if m==5u||m==6u||m==21u||m==28u||m==135u||m==136u||m==169u{
        let strength=select(.053,.012,m==28u);
        let wave=sin(t*1.56+q.x*1.7+q.z*.8)+.42*sin(t*3.7+q.z*2.4);
        p.x+=strength*w*wave*select(.68,1.,m==6u||m==135u||m==136u);
        p.z+=strength*w*.47*cos(q.y*2.+q.z+t*1.2);
    }
    if m==14u||(m>=149u&&m<=152u){
        // MX-37 Gerstner multi-swell wave motion
        let w1=sin(q.x*.28+q.z*.14+t*1.65)*.14;
        let w2=sin(q.x*.52-q.z*.39+t*2.35)*.07;
        p.y+=w1+w2;
    }
    if m==20u||m==170u{p+=vec3f(.083*sin(t*.67+q.z*5.),.10*cos(t*.57+q.x*7.),.04*sin(t*.81+q.y*2.));}
    if m==29u{p.x+=sin(t*.053+q.z*.008)*3.;}
    if m==31u{p.y+=sin(t+q.y*.36)*.14;}
    // MX-36 Megastructure curved horizon (Ringworld / Dyson cylinder upward bend)
    let fam=family();
    if !room()&&(fam==65u||fam==66u||fam==107u){
        let d_hor=length(p.xz-f.eye.xz);
        p.y+=min(d_hor*d_hor*0.00085,82.0);
    }
    if f.lens.w>0.01&&(u32(f.recipe.z)==7u||u32(f.recipe.z)==24u){
        let k=f.lens.w*sin(p.y*.8+t*6.);
        p.x+=k*.42;p.z+=k*.28;
    }
    return p;
}
@vertex fn vs_shadow(v:Input)->@builtin(position) vec4f{
    if (v.color.w>=15u&&v.color.w<=21u)||v.color.w==25u||v.color.w==29u||v.color.w==31u||v.color.w==132u||v.color.w==133u{
        return vec4f(2.,2.,2.,1.);
    }
    return f.shadow*vec4f(move_vertex(v),1.);
}
@vertex fn vs(v:Input)->Surface{
    let p=move_vertex(v);var clip=f.vp*vec4f(p,1.);
    let ov=i32(round(v.normal.w*127.));
    let active_st=select(i32(style()),ov-1,ov>0);
    // MX-08 PS1 retro vertex snapping.
    if active_st==13&&clip.w>0.001{
        let grid=vec2f(160.,120.);
        let ndc=clip.xy/clip.w;
        clip=vec4f(round(ndc*grid)/grid*clip.w,clip.z,clip.w);
    }
    let col=vec3f(v.color.xyz)/255.;
    return Surface(clip,p,v.normal.xyz,col*col,v.color.w,clip,ov);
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
// X6.3 + X6.5 Voronoi spatial style zones & 8 transition masks.
fn resolve_style(q:vec3f,dist:f32,ov:i32)->u32{
    if ov>0{return u32(ov-1);}
    if f.bubble.w>0.5{
        let rad=f.bubble.w%1000.;
        if length(q-f.bubble.xyz)<rad{return u32(floor(f.bubble.w/1000.))%24u;}
    }
    if f.zone.z>1.&&!room()&&kind()!=4u{
        let cell=q.xz/f.zone.z;
        let ci=vec2i(floor(cell));
        var d1=99.0;var d2=99.0;var id1=0u;var id2=0u;
        for(var dx=-1;dx<=1;dx++){for(var dz=-1;dz<=1;dz++){
            let k=ci+vec2i(dx,dz);
            let off=vec2f(random(k+17),random(k-31))*0.76+0.12;
            let dd=length(cell-(vec2f(k)+off));
            let sid=u32(floor(random(k*7+vec2i(13,29))*3.));
            if dd<d1{d2=d1;id2=id1;d1=dd;id1=sid;}
            else if dd<d2{d2=dd;id2=sid;}
        }}
        let s1=select(select(style(),u32(f.zone.x),id1==1u),u32(f.zone.y),id1==2u);
        let s2=select(select(style(),u32(f.zone.x),id2==1u),u32(f.zone.y),id2==2u);
        if s1!=s2{
            let edge=d2-d1;
            let band=.075;
            if edge<band{
                let mode=u32(f.zone.w)%8u;
                var mask=edge/band;
                if mode==0u{mask+=noise(q.xz*.35+time()*.2)*.45-.22;}
                else if mode==1u{mask+=fbm(q.xz*.18)*.5-.25;}
                else if mode==2u{mask+=random(vec2i(floor(q.xz*1.4)))*.45-.2;}
                else if mode==3u{mask+=abs(sin(q.x*3.+q.z*2.))*.35-.18;}
                else if mode==4u{mask+=(fract(q.x*.6+noise(q.xz*.5))-.5)*.4;}
                else if mode==5u{mask+=sin(q.y*12.+time()*2.)*.3;}
                else if mode==6u{return select(s1,s2,dist>28.);}
                if mask<.18{return s2;}
            }
        }
        return s1;
    }
    return style();
}
// MX-21 Interior Mapping behind non-enterable city windows.
fn interior_windows(uv:vec2f,q:vec3f,view:vec3f,n:vec3f,h:f32)->vec4f{
    let a=uv/vec2f(1.62,2.82);let t=fract(a);let i=vec2i(floor(a));
    let r=random(i+vec2i(i32(h*103.)));
    let win=step(.105,t.x)*step(t.x,.9)*step(.21,t.y)*step(t.y,.88);
    let room_uv=t*2.-1.;
    let parallax=(view.xy-n.xy*dot(view,n))*0.35;
    let back=clamp(room_uv+parallax,vec2f(-1.),vec2f(1.));
    let wall_band=mix(vec3f(.12,.11,.15),vec3f(.24,.21,.19),step(0.0,back.y));
    let shade=.54+.46*t.y;
    let on=step(select(.85,.66,night()),r);
    let tint=mix(vec3f(1.,.59,.22),vec3f(.38,.85,1.),step(.46,random(i-16)));
    let lit=(tint*(0.35+0.65*smoothstep(.7,.1,length(back)))+wall_band*.4)*shade*on*win*select(.56,1.48,night());
    return vec4f(lit,win);
}
fn mat_pattern_group(m:u32)->u32{
    if m==12u||(m>=33u&&m<=35u)||m==49u||m==197u||m==219u||m==249u{return 1u;} // brick & cobble
    if m==8u||m==2u||(m>=36u&&m<=48u)||m==50u||m==150u||m==162u||(m>=193u&&m<=195u)||(m>=201u&&m<=204u)||m==220u||m==235u||m==248u||m>=253u{return 2u;} // stone/plaster/tuff/concrete
    if m==1u||m==7u||(m>=51u&&m<=66u)||m==155u||m==156u||m==157u||m==187u||m==198u||m==217u||m==224u||m==231u||m==238u{return 3u;} // wood/bark
    if m==4u||(m>=67u&&m<=82u)||m==175u||(m>=183u&&m<=188u)||m==200u||m==211u||m==221u||m==229u||m==230u||m==237u||m==251u{return 4u;} // metal
    if m==10u||m==11u||m==22u||(m>=83u&&m<=90u)||m==148u||m==149u||m==165u||m==166u||m==209u||(m>=214u&&m<=216u)||(m>=239u&&m<=242u){return 5u;} // glass/crystal/ice
    if m==26u||(m>=91u&&m<=100u)||m==126u||m==127u||m==131u||m==152u||m==164u||m==196u||m==199u||m==218u||m==222u||m==228u||m==236u{return 6u;} // tiles/ceramic
    if m==3u||m==13u||m==28u||(m>=101u&&m<=114u)||m==121u||m==129u||(m>=225u&&m<=227u)||m==247u{return 7u;} // fabric/weave
    if m==24u||(m>=115u&&m<=120u)||m==122u||m==210u||m==245u||m==246u||m==252u{return 8u;} // paper
    if m==5u||m==6u||m==32u||m==21u||(m>=135u&&m<=147u)||m==153u||m==154u||m==169u||(m>=205u&&m<=208u)||m==213u||m==223u||m==232u||m==250u{return 9u;} // natural
    if m==9u||(m>=171u&&m<=174u){return 11u;} // asphalt/road
    if m==27u||(m>=176u&&m<=182u)||m==212u||m==243u||m==244u{return 12u;} // industrial/circuit
    if m==15u||m==16u||m==132u||m==133u||m==151u||m==170u||m==233u||m==234u{return 13u;} // emissive
    if m>=189u&&m<=192u{return 14u;} // abstract (VoidStar, LiquidMirror, StaticScreen, InfiniteChecker)
    return 0u;
}
fn tex_color(m:u32,uv:vec2f,q:vec3f,n:vec3f,c:vec3f)->vec3f{
    var a=c;let h=f.haze.w;let grp=mat_pattern_group(m);
    if grp==3u{
        let k=select(uv,uv.yx,m==7u||abs(n.y)>.75);let g=k*vec2f(3.1,24.)+h*8.;
        let bend=noise(g*vec2f(.61,.24))*1.73;
        let f1=noise(g+bend);let strip=sin((g.y+bend*2.+f1)*3.8);
        a*=.85+.22*f1+.077*strip+.073*noise(g*6.);
        if m==7u||(m>=155u&&m<=157u){a*=.68+.48*noise(g*.63);a=mix(a,f.ambient.rgb*.48,.43*ramp(.49,.72,noise(uv*.8)+n.y*.28));}
    }else if grp==1u||grp==2u||grp==8u{
        let weather=noise(uv*2.1+h*10.);
        let grain=noise(uv*128.);
        a*=.80+.18*weather+.14*grain+.056*noise(uv*25.);
        if grp==2u{a*=.72+.48*noise(uv*5.4+weather*2.);}
        if grp==1u{
            let u=uv*vec2f(2.1,5.);let t=vec2f(u.x+floor(u.y)*.5,u.y);let d=abs(fract(t)-.5);
            let joint=max(smoothstep(.45,.48,d.x),smoothstep(.42,.46,d.y));a=mix(a*(.75+random(vec2i(floor(t)))*.44),a*1.75,joint*.65);
        }
    }else if grp==7u{
        let weave=.037*(cos(1027.*uv.x)+sin(1161.*uv.y))*ramp(5.,1.,length(f.eye.xyz-(q-f.origin.xyz)));
        a*=.81+noise(uv*191.)*.24+weave+.13*noise(uv*7.);
        if m==13u||m==107u{
            let b=abs(fract((uv+.5)*vec2f(4.,3.))-.5);
            let d=b.x+b.y;let line=ramp(.04,.012,abs(d-.37));
            a=mix(a,vec3f(.85,.52,.23),line*.46+step(d,.11)*.73);
        }
    }else if grp==9u{
        a*=.79+.27*noise(q.xz*1.4+h*13.)+.16*noise(q.xz*27.)+.14*sat(n.y);
    }else if grp==4u{
        let brush=noise(vec2f(uv.x*8.,uv.y*96.));
        a*=.84+.22*brush;
        if m==183u||m==184u{
            let riv=length(fract(uv*3.5)-.5);
            a*=1.-.3*ramp(.14,.08,riv);
        }
    }else if m==23u{
        a*=.86+.24*random(vec2i(floor(uv*8.)));
    }else if grp==6u||grp==11u{
        let grain=noise(uv*119.);let n1=noise(uv*3.);a*=.65+.22*n1+.44*grain;
        if grp==6u{let t=abs(fract(uv*1.5)-.5);a*=1.-.48*ramp(.48,.498,max(t.x,t.y));}
        if m==98u{let chk=(i32(floor(uv.x*2.))+i32(floor(uv.y*2.)))&1;a*=select(.35,1.25,chk==0);}
        if grp==11u{a*=.79+.44*noise(.59*uv+n1);}
    }else if grp==12u{
        let grid=max(smoothstep(.46,.49,abs(fract(uv.x*4.)-.5)),smoothstep(.46,.49,abs(fract(uv.y*4.)-.5)));
        a=mix(a,a*1.35,grid*.5);
    }
    return a;
}
// M-44 GGX / Smith-Schlick PBR Microfacet specular term.
fn ggx_spec(n:vec3f,v:vec3f,l:vec3f,rough:f32,f0:vec3f)->vec3f{
    let h=normalize(v+l);
    let ndh=sat(dot(n,h));let ndv=max(dot(n,v),.001);let ndl=max(dot(n,l),.001);let ldh=sat(dot(l,h));
    let a=max(rough*rough,.015);let a2=a*a;
    let d=a2/(PI*sq(ndh*ndh*(a2-1.)+1.));
    let k=(rough+1.)*(rough+1.)/8.;
    let g=(ndv/(ndv*(1.-k)+k))*(ndl/(ndl*(1.-k)+k));
    let fres=f0+(1.-f0)*pow(1.-ldh,5.);
    return (d*g*fres)/(4.*ndv*ndl);
}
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
    if room(){c=mix(vec3f(.02,.06,.21),vec3f(.64,.91,1.),field*.73+.14*spiral)+glints*.69;}
    else if kind()==3u{
        let r=length(xy)/2.19;let a=atan2(xy.y,xy.x);
        let warp=vec2f(a*2.,log(.016+r)*7.-t*1.78);
        let band=.61+.44*noise(warp*3.+f.aperture.z*41.);
        let accretion=exp(-abs(r-.443)*17.)*band;
        c=glow*(.034+.21*field)+glints*.7;c*=ramp(.39,.62,r);
        c+=mix(gold,vec3f(.38,.61,1.),sat(.5+.49*cos(a+t)))*accretion*4.6;
        c+=gold*.43*exp(-abs(xy.y+.13*xy.x)*9.6)*ramp(.24,.97,r);
    }else if fam==1u||fam==61u{
        let v=vec2i(floor(xy*9.));let beat=floor(t*3.);let h=random(v+vec2i(2,i32(beat)));
        c=vec3f(.049,.021,.155)+mix(vec3f(.22,.83,.66),vec3f(.55,.2,.96),field)*(.067+.24*h+.7*step(.91,h));
    }else if fam==3u||fam==27u{
        let v=vec2i(floor(xy*19.));let rows=.57+.41*sin(xy.y*302.+t*7.);
        c=vec3f(.046,.003,.123)+mix(vec3f(.0,.84,1.),vec3f(1.,.029,.32),.5+.5*sin(t+xy.y*2.))*(.01+.28*random(v)+.51*spiral)*rows;
    }else if fam==5u{
        let r=length(xy);let a=atan2(xy.x,xy.y);
        c=vec3f(.078,.025,.008)+gold*(.18*field+sq(ramp(.62,1.352,r))*.97+abs(sin(a*15.))*.28*smoothstep(.89,1.25,r));
    }else if kind()==5u{
        let s=xy.x+xy.y*.58;
        c=mix(vec3f(.008,.021,.099),vec3f(.51,.73,.86),.16+.25*field+.21*sin(s*1.4+t*.5))+.18*glints+gold*exp(-11.*abs(s-.32));
    }else if fam==2u||fam==33u||fam==16u{
        glow=vec3f(.31,.69,.93);
        c=vec3f(.013,.03,.096)+mix(glow,gold,field*field)*(.24*spiral+.64*sq(field+.06))+glints*.83;
    }
    let star=pow(sat(1.-abs(xy.x)*8.-abs(xy.y)*1.9),2.)+pow(sat(1.-abs(xy.y)*10.-abs(xy.x)*2.2),2.);
    if !room()&&kind()!=3u&&fam!=5u{c+=star*vec3f(1.,.84,.48)*2.8;}
    let mask=ramp(4.,1.8,length(q))*f.gate.w;
    return mix(c,opening*1.04+glow*(.028+field*.082)+glints*.18,mask*.991);
}
@fragment fn shade(v:Surface,@builtin(front_facing) front:bool)->@location(0) vec4f{
    let m=v.mat;let p=v.point;let q=p+f.origin.xyz;
    let dv=f.eye.xyz-p;let dist=max(.001,length(dv));let view=dv/dist;
    var n=normalize(v.n);
    let eff_style=resolve_style(q,dist,v.ov_style);
    if eff_style==9u||eff_style==12u{n=normalize(cross(dpdx(p),dpdy(p)));}
    if dot(view,n)<0.{n=-n;}
    let uv=base_uv(q,n);let screen=v.projected.xy/v.projected.w*vec2f(.5,-.5)+.5;
    let fam=family();let h=f.haze.w;let t=time();
    let b=v.base;let in_room=room();
    if m==18u{return vec4f(portal(p,screen),f32(eff_style));}
    if m==19u{return vec4f(sky_color(-view),f32(eff_style));}
    if m==25u{return vec4f(b*3.3,f32(eff_style));}
    var col=b;
    let grp=mat_pattern_group(m);
    let self_lit=(m>=15u&&m<=17u)||m==20u||m==27u||m==30u||m==31u||grp==13u;
    if self_lit{
        var e=1.;
        if m==15u{e=2.56;}if m==16u||m==132u{e=4.8;}if m==17u{e=1.08;}
        if m==20u||m==170u{e=2.1;}
        if m==27u||m==133u{e=(1.1+.1*cos(uv.y*761.+t*2.))*(.94+.16*noise(uv*81.+floor(t*10.)));}
        if m==31u{e=.67;}if m==151u{e=3.2;}
        col=b*e;
    }else{
        let far=ramp(22.,92.,dist);
        var color=b;
        if far<1.{color=mix(tex_color(m,uv,q,n,b),b,far);}
        // X7.4 Weathering: subtle cavity grime, north-face moss, and wetness puddles.
        let wetness=sat(f.recipe.y);
        if wetness>0.01&&!in_room{
            let pudd=ramp(.52,.78,noise(q.xz*.95+noise(q.xz*.2)*1.5))*sat(n.y)*wetness;
            color*=mix(1.,.64,wetness*0.55+pudd*0.35);
        }
        if !in_room&&grp==2u&&dist<55.{
            let grime=ramp(.55,.85,noise(uv*4.2+h*5.))*0.18;
            color*=(1.-grime);
            if n.z< -0.3&&p.y<6.{color=mix(color,f.ambient.rgb*0.42,ramp(-0.3,-0.8,n.z)*0.22);}
        }
        var shadow=1.;
        if kind()!=4u&&(f.options.x>=0.||(!(kind()==5u||kind()==3u)&&dist<52.)){shadow=shadows(p,n);}
        let ndl=max(dot(n,f.sun.xyz),0.);
        let up=sat(.5+.5*n.y);
        var sun_color=mix(vec3f(1.,.88,.71),f.haze.rgb,.19)*f.sun.w;
        var amb=mix(vec3f(.19,.156,.185),vec3f(.5,.65,.79),up);
        // MX-62 Bounced sky/earth GI fill
        amb+=mix(vec3f(.12,.09,.07),f.sky.rgb*.34,up)*.16;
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
        let water=m==14u||(m>=149u&&m<=152u);
        let metal=grp==4u;
        let wet=(rain()&&(m==9u||m==26u||grp==11u))||water||(wetness>0.25&&sat(n.y)>0.7);
        var rough=select(.72,.28,metal||grp==5u||grp==6u);
        if m==77u||m==190u{rough=0.06;}
        if wet{rough=mix(rough,0.12,sat(wetness+select(0.,0.7,water)));}
        let metallic=select(0.0,0.88,metal);
        let f0=mix(vec3f(.04),color,metallic);
        var lit=ndl;
        if eff_style==2u||eff_style==10u{lit=mix(ndl,floor(ndl*3.99)*.32,.68);}
        let fres=pow(1.-sat(dot(n,view)),4.);
        let leaf=m==5u||m==6u||m==21u||m==135u||m==136u||m==169u;
        if leaf{lit=.26+.74*abs(dot(n,f.sun.xyz));amb+=vec3f(.08,.14,.034);}
        let diff_color=color*(1.-metallic*0.85);
        col=diff_color*(amb+lit*sun_color*shadow);
        if ndl>0.{
            let spec_main=ggx_spec(n,view,f.sun.xyz,rough,f0)*sun_color*ndl*shadow;
            // Brushed metal anisotropy shimmer
            let aniso=select(1.,1.+0.22*sin(uv.x*80.),metal);
            col+=spec_main*aniso;
            // Clearcoat specular layer (lacquer, car paint, porcelain, ice)
            if m==10u||m==77u||m==214u||m==216u||m==242u{
                col+=ggx_spec(n,view,f.sun.xyz,0.05,vec3f(0.04))*sun_color*ndl*shadow*0.55;
            }
        }
        // Fabric grazing sheen (Charlie/velvet approximation)
        if grp==7u{col+=color*(0.15+0.25*fres)*(0.4+0.6*ndl)*sun_color;}
        // MX-64 Thin-film interference iridescence (soap bubbles, mother-of-pearl, beetle shell, glass)
        if m==22u||m==215u||m==241u||m==242u{
            let film_phase=6.28318*(0.38+0.42*sat(dot(n,view)));
            let iri=vec3f(.5+.5*cos(film_phase),.5+.5*cos(film_phase+2.094),.5+.5*cos(film_phase+4.188));
            col+=iri*(0.14+0.36*fres);
        }
        let reflection=reflect(-view,n);
        let env=mix(f.haze.rgb,f.sky.rgb,sat(reflection.y));
        if metal||grp==5u{col+=color*(.10+fres*.46)+env*(.05+.38*fres);if m==10u||grp==5u{col=mix(col,env,.48);}}
        if m==11u&&abs(n.y)<.5{
            let w=interior_windows(uv,q,view,n,h);
            col=mix(col,col*.35+env*.17,w.w)+w.rgb;
        }
        if m==22u||m==166u{col+=b*(.36+fres*1.2+.36*abs(n.y));}
        if m==4u&&fam==5u{col+=vec3f(.14,.054,.009);}
        if wet{
            let wave=noise(q.xz*vec2f(2.1,13.)+t*.61);
            if water{
                col=mix(color*.54,env*(.53+.32*wave),sat(.32+fres));
                col+=vec3f(.9,.88,.68)*ramp(.68,.94,wave)*.32;
                if fam==18u{col=b*(1.4+wave*1.6);}
            }else{
                let puddle=ramp(.46,.72,noise(q.xz*1.12+wave*.06))*max(wetness,select(0.,0.85,rain()));
                col=mix(col,col*.46+env*.29,puddle);
                if fam==3u{col+=mix(f.accent.rgb,vec3f(1.,.028,.26),noise(q.xz*vec2f(.74,.031)+h))*(.08+.57*puddle)*(.22+.8*fres)*wave;}
            }
        }
        // M-73 Clustered/Windowed Local Lights (up to 32).
        for(var i=0u;i<u32(f.options.w);i++){
            let delta=f.light_pos[i].xyz-p;let d2=dot(delta,delta);
            let range=f.light_pos[i].w;
            if d2<range*range{
                let light_dir=delta*inverseSqrt(max(d2,.0001));
                let win=sq(sat(1.-d2/(range*range)));
                let energy=f.light_rgb[i].w*win/(.42+d2);
                let diff=max(.0,dot(light_dir,n));
                let spec=ggx_spec(n,view,light_dir,rough,f0)*select(.18,1.2,metal||wet);
                col+=f.light_rgb[i].rgb*(diff_color*(.07+diff)+spec)*energy;
            }
        }
        if f.gate.w>.0{
            let dl=f.gate.xyz-p;let attenuation=1./(.24+dot(dl,dl));
            col+=mix(vec3f(.37,.81,1.),f.accent.rgb,.32)*attenuation*color*1.4;
        }
        if grp==14u{
            if m==189u{col=vec3f(.005,.006,.012)+stars(view.xy,140.,0.03);}
            else if m==190u{col=env*1.15;}
            else if m==191u{col=vec3f(random(vec2i(floor(uv*24.))+i32(t*24.)));}
            else{let sc=dist*0.4;let ck=(i32(floor(uv.x*sc))+i32(floor(uv.y*sc)))&1;col=mix(b*0.2,f.accent.rgb,f32(ck));}
        }
        if fam==15u{col*=vec3f(.48,1.,1.18)*(.81+.61*sq(noise(p.xz*3.+t*.66)));}
        if fam==42u{col=col*(.8+.66*cos(2.*view+vec3f(1.,3.,5.)+p.y));}
        if eff_style==8u||eff_style==15u{
            let g=abs(fract(uv)-.5);let k=ramp(.45,.491,max(g.x,g.y));
            col=select(vec3f(.004,.007,.016)+f.accent.rgb*k*1.8,vec3f(.01,.05,.09)+vec3f(.2,.95,1.)*k*1.9,eff_style==15u);
        }else if eff_style==22u&&abs(n.y)>.6{
            let g=abs(fract(q.xz*.5)-.5);let line=ramp(.46,.49,max(g.x,g.y));
            col=mix(col*.35,vec3f(1.,.2,.85),line*0.9);
        }
    }
    if !in_room&&kind()!=4u&&kind()!=3u{
        let density=f.sky.w;
        // M-95 Analytic height-exponential fog.
        let h_fall=exp(-max(0.,p.y)*f.grading.y);
        let fog=1.-exp2(-density*h_fall*max(0.,dist-4.)*(.64+.004*dist));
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
    return vec4f(max(col,vec3f(0.)),f32(eff_style));
}
