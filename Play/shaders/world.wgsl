@group(1) @binding(0) var shade_tex:texture_depth_2d;
@group(1) @binding(1) var shade_sampler:sampler_comparison;
@group(1) @binding(2) var glimpse:texture_2d<f32>;
@group(1) @binding(3) var linear_filter:sampler;
@group(1) @binding(4) var albedo_array:texture_2d_array<f32>;
@group(1) @binding(5) var normals_array:texture_2d_array<f32>;
@group(1) @binding(6) var tile_filter:sampler;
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
    let fam=family();
    if (fam==203u||fam==243u)&&m==24u{
        // MX-132 Subtle forte musical paper breathe/tremble
        let forte=max(0.,sin(t*0.314)*0.6+0.4);
        p.y+=forte*0.008*sin(t*12.5+q.x*1.8+q.z*1.3);
    }
    if m==5u||m==6u||m==21u||m==28u||m==135u||m==136u||m==169u{
        let strength=select(.053,.012,m==28u);
        // MX-127 3-layer foliage wind: trunk sway + branch wave + leaf flutter
        let trunk_sway=sin(t*0.65+q.x*0.09+q.z*0.08)*clamp(v.pos.y*0.02,0.,0.12);
        let wave=sin(t*1.56+q.x*1.7+q.z*.8)+.42*sin(t*3.7+q.z*2.4);
        let flutter=0.18*sin(t*6.8+q.x*9.3+q.y*7.1);
        p.x+=trunk_sway+strength*w*(wave+flutter)*select(.68,1.,m==6u||m==135u||m==136u);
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
fn surface_layer(m:u32,fam:u32)->i32{
    let arid=fam==11u||fam==17u||fam==22u||fam==34u||fam==44u||fam==55u||fam==59u||fam==101u||fam==108u||fam==153u||fam==157u||fam==159u||fam==169u||fam==179u||fam==193u;
    if m==12u||m==33u||m==34u||m==35u||m==197u||m==219u{return 0;}
    if m==43u||m==249u{return 1;}
    if m==26u||m==36u||m==37u||m==38u||(m>=40u&&m<=42u)||(m>=44u&&m<=48u)||(m>=91u&&m<=97u)||(m>=193u&&m<=196u)||(m>=202u&&m<=204u)||m==220u||m==248u||m==253u{return 2;}
    if m==9u||(m>=171u&&m<=174u){return 3;}
    if m==2u||m==50u||m==235u{return 4;}
    if m==1u||m==7u||(m>=51u&&m<=66u)||(m>=155u&&m<=157u)||m==198u||m==217u||m==224u||m==231u||m==238u{return 5;}
    if m==39u||m==201u{return 6;}
    if m==49u||m==199u{return 7;}
    if m==100u||m==218u||m==222u{return 8;}
    if m==32u||m==6u||(m>=135u&&m<=147u)||m==153u||m==154u||(m>=205u&&m<=208u)||m==223u||m==250u{
        if arid{return 11;}
        return 9;
    }
    if m==8u||m==150u||m==162u{
        if arid{return 11;}
        return 10;
    }
    if m==70u||m==71u||m==72u||m==73u{return 15;}
    return -1;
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
        let far=ramp(32.,140.,dist);
        var color=b;
        if far<1.{color=mix(tex_color(m,uv,q,n,b),b,far);}
        var rough_map=-1.;
        let layer=surface_layer(m,fam);
        let use_maps=layer>=0 && (fam<185u||fam==187u||fam==188u||fam==200u||fam==208u||fam==211u||fam==214u||(fam>=217u&&fam!=243u&&fam!=248u)) && eff_style!=1u && eff_style!=8u && eff_style!=12u;
        let metres=select(select(2.25,3.25,layer==3||layer==9||layer==10||layer==11),1.65,layer==5);
        var st=uv*vec2f(1.,-1.)/metres;
        let dx=dpdx(st);let dy=dpdy(st);
        let tangent=select(vec3f(1.,0.,0.),vec3f(0.,0.,1.),abs(n.x)>max(abs(n.y),abs(n.z)));
        let bitan=select(vec3f(0.,-1.,0.),vec3f(0.,0.,-1.),abs(n.y)>max(abs(n.x),abs(n.z)));
        var micro_ao=1.0;
        if use_maps&&dist<185.{
            // MX-125 Stochastic UV cell jitter + 6-step Parallax Occlusion Mapping (Med/High)
            if f.options.x>=1.{
                let sc=vec2i(floor(st*0.5));
                let jitter=vec2f(random(sc),random(sc+vec2i(37,91)))*0.18;
                st+=jitter;
                if dist<24.&&!in_room{
                    let v_ts=vec3f(dot(view,tangent),dot(view,bitan),max(abs(dot(view,n)),0.25));
                    let p_dir=v_ts.xy/v_ts.z*0.032;
                    var cur_h=1.0;var cur_uv=st;let dh=1./6.;
                    for(var s_i=0;s_i<6;s_i++){
                        let h_samp=textureSampleGrad(normals_array,tile_filter,cur_uv,layer,dx,dy).b;
                        if cur_h<=h_samp{break;}
                        cur_h-=dh;cur_uv-=p_dir*dh;
                    }
                    st=cur_uv;
                }
            }
            let detail=textureSampleGrad(albedo_array,tile_filter,st,layer,dx,dy);
            let nh_samp=textureSampleGrad(normals_array,tile_filter,st,layer,dx,dy);
            let micro=nh_samp.rg*2.-1.;
            micro_ao=mix(0.68,1.0,nh_samp.a);
            // Dual-scale rotated high-frequency micro-detail pass kills any soft/144p look up close
            let st_hi=rot(.68)*st*3.45;
            let near_fade=1.-ramp(7.,28.,dist);
            let detail_hi=textureSampleGrad(albedo_array,tile_filter,st_hi,layer,dx*3.45,dy*3.45);
            let micro_hi=textureSampleGrad(normals_array,tile_filter,st_hi,layer,dx*3.45,dy*3.45).rg*2.-1.;
            let macro_var=0.88+0.24*fbm(q.xz*0.048+h*7.0);
            let strength=1.-ramp(78.,185.,dist);
            let comb_n=micro+micro_hi*(0.38*near_fade);
            n=normalize(n+strength*(comb_n.x*tangent+comb_n.y*bitan)*select(.64,.38,in_room));
            let neutral=select(select(.23,.47,layer==4||layer==6),.104,layer==3||layer==9||layer==10);
            let hi_luma=clamp(luma(detail_hi.rgb)/max(neutral,0.06),0.72,1.28);
            let base_factor=clamp((detail.rgb/neutral)*mix(1.0,hi_luma,0.34*near_fade)*macro_var,vec3f(.20),vec3f(2.45));
            let result=mix(b*base_factor,detail.rgb*macro_var,select(.34,.14,in_room||layer==5));
            color=mix(color,result,select(.93,.62,in_room)*strength);
            rough_map=mix(detail.a,detail_hi.a,0.35*near_fade);
        }else if dist<42.&&m!=14u&&(m<149u||m>152u){
            // Crisp analytical micro-bump normals for procedural fabric, metal, paper, foliage & voxel bevels
            let freq=select(select(18.,44.,grp==7u||grp==8u),96.,grp==4u);
            let e=0.015;
            let h0=noise(uv*freq);
            let hx=noise((uv+vec2f(e,0.))*freq)-h0;
            let hy=noise((uv+vec2f(0.,e))*freq)-h0;
            let bump=(1.-ramp(16.,42.,dist))*select(0.28,0.42,grp==7u);
            n=normalize(n+(hx*tangent+hy*bitan)*bump);
        }
        // Y14.2 Crisp 5% bevel highlight & subtle per-voxel variation for tiny-cube voxel worlds
        if m==23u||eff_style==1u{
            let vgrid=select(4.0,1.0,fam==1u||fam==61u);
            let cell=fract(q*vgrid);
            let edge3=min(cell,1.-cell);
            let bevel=smoothstep(0.0,0.06,min(edge3.x,min(edge3.y,edge3.z)));
            let vid=vec2i(floor(q.xz*vgrid))+vec2i(i32(floor(q.y*vgrid))*37);
            color*=(0.94+0.12*random(vid))*(0.86+0.14*bevel);
        }
        // MX-132 Paper-Score World: engraved 5-line staves + barlines + MIDI-synced glowing noteheads (zero dots)
        if (fam==203u||fam==243u)&&m==24u{
            let suv=select(uv,q.xz,abs(n.y)>0.65);
            let lane=fract(suv.x*0.14);
            let staff=abs(fract(lane*10.)-0.5);
            let in_band=step(0.20,lane)*step(lane,0.70);
            let ink_line=ramp(0.42,0.47,staff)*in_band*ramp(52.,8.,dist);
            let bar_pos=fract(suv.y*0.11);
            let bar_line=ramp(0.485,0.498,abs(bar_pos-0.5))*in_band*ramp(46.,8.,dist);
            color=mix(color,vec3f(0.07,0.06,0.11),max(ink_line*0.64,bar_line*0.50));
            // Animated play cursor & warm gold glowing note pulses along staff coordinates
            let play_u=fract(suv.y*0.05-t*0.18);
            let cursor=exp(-abs(play_u-0.5)*42.0)*in_band*ramp(44.,6.,dist);
            let note_cell=floor(suv*vec2f(1.4,0.85));
            let active_note=step(0.72,random(vec2i(note_cell)+i32(floor(t*1.6))))*cursor;
            color+=f.accent.rgb*(cursor*0.22+active_note*1.45);
        }
        // MX-134 F-FRACTAL (F-248): Mandelbulb orbit-trap mineral coloration & iteration AO (Decision #47)
        if fam==248u&&dist<95.{
            var fz=vec3f(q.x*0.065,q.y*0.085,q.z*0.065);
            var trap=100.0;
            let iters=select(select(6,8,f.options.x>=1.),10,f.options.x>=2.);
            for(var fi=0;fi<iters;fi++){
                let fr=max(length(fz),0.001);
                if fr>2.2{break;}
                trap=min(trap,fr);
                let theta=acos(clamp(fz.z/fr,-1.,1.));
                let phi=atan2(fz.y,fz.x);
                let fr8=pow(fr,4.0);
                fz=fr8*vec3f(sin(theta*4.)*cos(phi*4.),sin(theta*4.)*sin(phi*4.),cos(theta*4.))+vec3f(0.32,0.18,0.24);
            }
            let orb=sat(trap*0.65);
            color=mix(color*0.72,mix(f.accent.rgb,f.ambient.rgb,orb),0.45)*mix(0.68,1.08,orb);
        }
        // F-196 Knitted World: crisp tactile yarn stitch ribbing
        if fam==196u&&grp==7u&&dist<40.{
            let k_u=fract(uv*vec2f(14.,28.));
            let stitch=sin(k_u.x*TAU+abs(k_u.y-0.5)*4.5)*0.5+0.5;
            color*=0.84+0.26*stitch;
        }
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
        // MX-62 + Z27 Bounced sky/earth & room-bounded GI fill
        amb+=mix(vec3f(.12,.09,.07),f.sky.rgb*.34,up)*.18;
        amb*=micro_ao;
        if night(){amb=mix(vec3f(.089,.073,.14),f.sky.rgb*.51+vec3f(.24,.29,.45),up)*micro_ao;}
        if kind()==6u||kind()==5u{sun_color*=.17;amb*=.35;}
        if kind()==3u{amb=vec3f(.08,.09,.17);sun_color=vec3f(.95,.82,.69)*1.7;}
        if in_room{
            let wall=.46+.54*ramp(.0,.44,min(2.36-abs(p.x),2.71-abs(p.z)));
            let occl=mix(.57,1.,ramp(0.,.54,p.y));
            let aa=select(wall,occl,abs(n.y)<.63);
            let bounce=mix(vec3f(.22,.14,.10),vec3f(.18,.22,.28),up)*0.22;
            let window=sat(1.-length((p-vec3f(-2.14,1.55,.1))*vec3f(.22,.31,.27)));
            if kind()==1u{
                sun_color=vec3f(3.2,1.93,.82);
                amb=(mix(vec3f(.28,.17,.16),vec3f(.34,.34,.43),up)+vec3f(.35,.42,.55)*window+bounce)*aa;
            }else{
                sun_color=vec3f(.34,.58,1.6);
                amb=(mix(vec3f(.19,.12,.32),vec3f(.24,.44,.64),up)+vec3f(.28,.46,.76)*window+bounce)*aa;
            }
        }
        let water=m==14u||(m>=149u&&m<=152u);
        let metal=grp==4u;
        let wet=(rain()&&(m==9u||m==26u||grp==11u))||water||(wetness>0.25&&sat(n.y)>0.7);
        var rough=select(.72,.28,metal||grp==5u||grp==6u);
        if rough_map>=0.{rough=clamp(mix(rough,rough_map,.78),.15,.97);}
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
        if leaf{
            // MX-127 Backlit chlorophyll subsurface transmission
            let sss=pow(sat(dot(-view,f.sun.xyz)),3.0);
            col+=color*vec3f(0.45,0.72,0.14)*sss*sun_color*(0.45+0.55*shadow);
        }
        if ndl>0.{
            let spec_main=ggx_spec(n,view,f.sun.xyz,rough,f0)*sun_color*ndl*shadow;
            // MX-124 Conductor Metal BRDF: colored Fresnel, brushed anisotropy & aged patina warmth
            let aniso=select(1.,1.+0.26*sin(uv.x*92.+q.y*14.),metal);
            let k_patina=select(0.0,ramp(0.42,0.82,fbm(q.xz*1.3+h*4.))*0.35,metal&&!in_room);
            let cond_f0=mix(f0,vec3f(0.95,0.68,0.34),select(0.,0.35,metal&&(fam==5u||fam==245u)));
            let spec_cond=select(spec_main,ggx_spec(n,view,f.sun.xyz,rough*(1.+k_patina),cond_f0)*sun_color*ndl*shadow,metal);
            col+=spec_cond*aniso;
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
                // Y15.2 + Y15.3 Multi-swell wave normals, Schlick Fresnel (n=1.333), Beer-Lambert absorption & caustics
                let w_a=vec2f(sin(q.x*1.85+q.z*0.65+t*1.62)+0.6*sin(q.x*3.7-q.z*1.9+t*2.4),
                              cos(q.z*2.15-q.x*0.55+t*1.48)+0.6*cos(q.z*4.1+q.x*1.6-t*2.1))*0.075;
                let w_micro=(vec2f(noise(q.xz*9.5+t*0.9),noise(q.xz*9.5-vec2f(t*0.7,t*1.1)))-0.5)*0.14;
                let wn=normalize(vec3f(w_a.x+w_micro.x,1.0,w_a.y+w_micro.y));
                let ndv_w=sat(abs(dot(wn,view)));
                let fres_w=0.02+0.98*pow(1.0-ndv_w,5.0);
                let rr=reflect(-view,wn);
                let mirror=mix(f.haze.rgb,f.sky.rgb,ramp(0.0,0.62,max(rr.y,0.0)));
                // MX-104 Beer-Lambert spectral absorption (red absorbs fastest, teal/blue penetrate deepest)
                let est_depth=clamp(0.4+2.8*(1.0-ndv_w)+fbm(q.xz*0.18)*2.4,0.2,6.0);
                let absorb=exp(-vec3f(0.45,0.09,0.035)*est_depth);
                let caust=pow(sat(sin(q.x*3.4+t*1.8)*cos(q.z*3.1-t*1.5)+0.5),4.0)*0.32*ramp(36.,6.,dist);
                let body_col=color*absorb*(0.62+0.48*sat(dot(wn,f.sun.xyz)))+vec3f(0.24,0.68,0.72)*caust;
                let foam=ramp(0.68,0.88,noise(q.xz*2.6+w_a*3.5)+w_micro.x*1.2)*0.36;
                col=mix(body_col,mirror,clamp(0.18+0.78*fres_w,0.0,0.96))+vec3f(0.88,0.94,0.98)*foam;
                col+=vec3f(1.,.90,.68)*pow(sat(dot(rr,f.sun.xyz)),380.)*4.8;
                // Y15.3 Style-specific water shading (same wave physics underneath)
                if eff_style==1u||fam==216u{
                    let vc=floor(q.xz*4.0);
                    let vf=step(0.84,random(vec2i(vc)+i32(t*2.0)));
                    col=mix(mix(color*0.58,mirror,0.45),vec3f(0.95,0.98,1.0),vf*0.42);
                }else if eff_style==10u||fam==193u{
                    let band=floor(est_depth*1.6)/4.0;
                    col=mix(color*(0.45+0.4*band),vec3f(0.95,0.96,0.98),step(0.26,foam));
                }else if fam==203u||fam==243u{
                    let staff_r=ramp(0.44,0.49,abs(fract((q.x+w_a.x*1.4)*1.1)-0.5))*0.24;
                    col=mix(vec3f(.012,.018,.038),mirror,.16+fres_w*.48)+vec3f(0.92,0.72,0.34)*staff_r;
                }else if fam==185u||fam==186u{
                    let g_w=abs(fract((q.xz+w_a*1.8)*0.28)-0.5);
                    let line_w=ramp(0.46,0.495,max(g_w.x,g_w.y));
                    col=mix(vec3f(0.02,0.01,0.07),mirror,0.35+0.55*fres_w)+f.accent.rgb*line_w*0.65;
                }else if fam==18u{col=b*(1.4+wave*1.6);}
            }else{
                let puddle=ramp(.46,.72,noise(q.xz*1.12+wave*.06))*max(wetness,select(0.,0.85,rain()));
                col=mix(col,col*.46+env*.29,puddle);
                if fam==3u||fam==188u{col+=mix(f.accent.rgb,vec3f(1.,.028,.26),noise(q.xz*vec2f(.74,.031)+h))*(.08+.57*puddle)*(.22+.8*fres)*wave;}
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
        }else if eff_style==22u&&m==0u{
            let g=abs(fract(q.xz*.28)-.5);let line=ramp(.472,.496,max(g.x,g.y));
            let ride=select(vec3f(.68,.024,.51),vec3f(.055,.64,1.),fam==186u);
            col=mix(vec3f(.021,.009,.061)+col*.19,ride,line*.8*ramp(86.,19.,dist));
        }
    }
    if v.ov_style==1 && grp==7u{
        let rim=pow(1.-sat(dot(n,view)),3.);
        let texture=.85+.15*noise(uv*280.);
        col=mix(col,b*(.53+.37*sat(n.y)+.21*abs(dot(n,f.sun.xyz)))*texture,.8)+vec3f(.075,.102,.14)*rim;
    }
    if m==214u{ // clear-coated painted body panel
        let ray=reflect(-view,n);let horizon=ramp(-.14,.43,ray.y);
        let sheen=mix(vec3f(.015,.019,.024),f.sky.rgb+vec3f(.18,.22,.24),horizon);
        let fr=.03+.61*pow(1.-sat(dot(n,view)),4.);
        let flakes=.97+.059*noise(q.zy*490.);
        col=mix(col*.38+b*(.29+.67*sat(n.y))*flakes,sheen,fr)+.135*sheen;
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
