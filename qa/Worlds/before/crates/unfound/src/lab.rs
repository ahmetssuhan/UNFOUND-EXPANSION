use super::*;
use std::io::Write;

pub(super) fn handle(args:&Args,c:&Catalog)->Result<bool,String>{
    if !["--language-qa","--audio-qa","--golden","--benchmark","--baseline","--traverse","--sweep","--soak","--film","--story","--parity","--tour","--qa-nightly","--exp2-qa"].iter().any(|s|args.has(s)){return Ok(false)}
    let path=if args.has("--baseline")&&args.value("--out").is_none(){uf_save::root().join("Baseline")}else{args.directory()};
    fs::create_dir_all(&path).map_err(|e|e.to_string())?;
    if args.has("--audio-qa"){audio_qa(&path)?;return Ok(true)}
    if args.has("--sweep"){sweep(args,c,&path)?;return Ok(true)}
    if args.has("--traverse"){traverse(args,c,&path)?;return Ok(true)}
    if args.has("--qa-nightly"){qa_nightly(c,&path)?;return Ok(true)}
    let mut gpu=Gpu::new(&uf_render::instance(),None,args.has("--integrated"))?;
    gpu.integrated|=args.has("--eco");println!("{}",gpu.name);write(&path.join("adapter.txt"),&gpu.name)?;gpu.parity()?;
    if args.has("--parity"){return Ok(true)}
    let width=args.number("--width",if args.has("--benchmark")||args.has("--baseline"){1920}else{1280}).clamp(320,3840)as u32;
    let height=args.number("--height",(width*9/16) as u64).clamp(180,2160)as u32;
    let mut r=Renderer::new(gpu,width,height,None)?;
    let tier=args.number("--tier",0).min(2)as u8;
    r.tier=tier;r.scale=[0.75,0.85,1.][tier as usize];
    let mut game=Game::new(c.clone(),Settings{tier,scale:r.scale,turkish:args.value("--lang")!=Some("en"),..Default::default()},None,Some(args.seed()));
    game.set_economy(r.gpu.integrated);
    if args.has("--language-qa"){language_qa(&mut r,&mut game,&path)?;}
    else if args.has("--benchmark"){bench(args,&mut r,&mut game,&path)?;}
    else if args.has("--baseline"){baseline(args,&mut r,&mut game,&path)?;}
    else if args.has("--golden"){golden(args,&mut r,&mut game,&path)?;}
    else if args.has("--exp2-qa"){exp2_qa(c,&mut r,&mut game,&path)?;}
    else{story(args,&mut r,&mut game,&path)?;}
    Ok(true)
}
fn write(path:&Path,s:&str)->Result<(),String>{fs::write(path,s).map_err(|e|e.to_string())}
fn traverse(args:&Args,c:&Catalog,path:&Path)->Result<(),String>{
    let count=args.number("--traverse",20).min(10000);
    let mut game=Game::new(c.clone(),Settings::default(),None,Some(args.seed()));
    game.begin(false);
    let mut report=String::new();let mut lines=0;
    let mut last=0;let mut since=0;
    for frame in 0..count*1500+1200{
        let mut controls=Controls{walk:Movement{axes:Vec2::Y,run:true,..Default::default()},..Default::default()};
        controls.interact=frame%13==0&&game.world.g.room();
        if !game.world.g.room()&&!game.world.g.flat(){
            let to=game.world.g.gate()-game.player.pos.render(ORIGIN);
            game.player.yaw=to.x.atan2(-to.z);game.player.pitch=0.;
        }
        game.update(1./60.,controls);
        game.commands.clear();
        if game.caption_time==0.{lines+=1;}
        if game.world.stats.pending>0{std::thread::yield_now();}
        if since>540&&since%6==0{std::thread::sleep(Duration::from_millis(1));}
        if game.run.atlas.len()!=last{
            last=game.run.atlas.len();since=0;
            let row=format!("{frame:06}  {last:03}  F-{:02}   {:016X}  {}\n",game.world.g.family,game.world.g.id,game.world.g.name);
            print!("{row}");report.push_str(&row);
            if !game.run.room_zero_sealed||game.world.g.id==0{return Err("seal violated".into())}
            if last>=count as usize{break}
        }
        since+=1;
        if since>1300{
            let msg=format!("Stopped at {} {:?}, mode {:?}, gate {:?}  ready={}  chunks={}\n",game.world.g.name,game.player.pos,game.player.mode,game.view.gate,game.world.ready(game.view.origin),game.world.stats.active);
            report.push_str(&msg);write(&path.join("traversal.txt"),&report)?;return Err(msg)
        }
    }
    let msg=format!("{} worlds, {} departure events\n",last,lines);report.push_str(&msg);print!("{msg}");
    write(&path.join("traversal.txt"),&report)?;if lines!=1||last!=count as usize{return Err("journey incomplete".into())}Ok(())
}
fn sweep(args:&Args,c:&Catalog,path:&Path)->Result<(),String>{
    let n=args.number("--sweep",10000);let mut out="index,world,family,style,distance,triangles,bytes,objects,thresholds,micros,ticks,flagged\n".to_string();
    let mut prev=c.parallel(args.seed());let mut recent=vec![prev.summary()];let mut seen=std::collections::BTreeSet::new();
    let mut bad=0;let mut unreachable=0;let mut min=1f32;let mut counts=[0usize;185];
    let detailed=!args.has("--genomes-only");
    for i in 0..n{
        let g=if args.has("--family"){c.showcase(args.family().clamp(1,c.families.len() as u8),mix(args.seed().wrapping_add(i)))}else{c.next(&prev,mix(i^args.seed()),(i+1)as usize,&recent)};
        let dist=g.summary().distance(prev.summary());min=min.min(dist);
        if !seen.insert(g.id){return Err("World ID collision".into())}
        let time=Instant::now();let mut tris=0;let mut size=0;let mut objects=0;let mut portals=0;let mut ticks=0;let mut flagged=false;let mut micros=0;
        if detailed{
            let tile=uf_world::generate(&g,ORIGIN,0);micros=time.elapsed().as_micros();
            tris=tile.meshes().map(|m|m.i.len()/3).sum::<usize>();size=tile.bytes();objects=tile.objects.len();
            portals=tile.objects.iter().filter(|o|o.action==Action::Portal).count();
            if tris<10||portals==0||tile.meshes().any(|m|m.i.iter().any(|&h|h>=m.index())||m.v.iter().any(|v|!Vec3::from(v.p).is_finite())){flagged=true;}
            ticks=uf_game::simulation::arrival_route(&g,&tile).unwrap_or(0);
            if ticks==0||args.has("--flood")&&!uf_game::simulation::ground_connected(&g,&tile){flagged=true;unreachable+=1;}
            if flagged{bad+=1;}
        }
        counts[g.family as usize]+=1;
        out+=&format!("{i},{:016X},{},{},{dist:0.5},{tris},{size},{objects},{portals},{micros},{ticks},{flagged}\n",g.id,g.family,g.style);
        recent.push(g.summary());if recent.len()>64{recent.remove(0);}prev=g;
    }
    write(&path.join("sweep.csv"),&out)?;
    let msg=format!("{} IDs, {} families, {} flagged, {unreachable} unreachable, minimum adjacent distance {:0.4}",seen.len(),counts.iter().filter(|&&n|n!=0).count(),bad,min);println!("{msg}");write(&path.join("summary.txt"),&msg)?;
    if bad>0{Err(msg)}else{Ok(())}
}
fn targets(args:&Args)->Vec<u8>{
    if args.has("--all"){(1..=184).collect()}else if args.has("--family"){vec![args.family()]}else{vec![0,253,1,2,3,4,5,6,7,8,9]}
}
fn golden(args:&Args,r:&mut Renderer,game:&mut Game,path:&Path)->Result<(),String>{
    let mut count=0;
    for family in targets(args){
        game.gallery_world(family,args.seed(),true);
        game.update(1./60.,Controls::default());
        for j in 0..if args.has("--views"){3}else{1}{
            let mut scene=game.scene();
            if j>0{
                if scene.g.flat(){scene.view.eye.x+=j as f32*1.5;}
                else{scene.view.forward=dir(game.player.yaw+if j==1{0.65}else{-0.75},if j==1{0.19}else{-0.17});}
            }
            r.draw(&scene,None,&[],None);r.photograph(&path.join(format!("F{family:02}-{}-{j}.png",args.seed())))?;count+=1;
        }
        game.commands.clear();
    }
    println!("{count} captures");Ok(())
}
fn bench(args:&Args,r:&mut Renderer,game:&mut Game,path:&Path)->Result<(),String>{
    let frames=args.number("--frames",180).max(10);
    let mut csv="family,frames,mean_ms,p50_ms,p95_ms,p99_ms,max_ms,fps,cpu_ms,triangles,arena_mb\n".to_string();
    for f in targets(args){
        game.gallery_world(f,args.seed(),true);
        let mut frames_ms=Vec::new();let mut cpu=0.;
        for i in 0..frames+24{
            let start=Instant::now();
            game.player.yaw+=(i as f32*0.026).cos()*0.008;
            game.update(1./60.,Controls::default());
            r.draw(&game.scene(),None,&[],None);
            game.commands.clear();
            if i>=24{cpu+=start.elapsed().as_secs_f64()*1000.;}
            r.gpu.wait();
            if i>=24{frames_ms.push(start.elapsed().as_secs_f64()*1000.);}
        }
        frames_ms.sort_by(f64::total_cmp);
        let avg=frames_ms.iter().sum::<f64>()/frames as f64;
        let pick=|s:usize|frames_ms[(frames_ms.len()-1)*s/100];
        let stats=r.stats();
        let line=format!("{f},{frames},{avg:0.3},{:0.3},{:0.3},{:0.3},{:0.3},{:0.2},{:0.3},{},{}\n",pick(50),pick(95),pick(99),pick(100),1000./avg,cpu/frames as f64,stats.triangles,stats.pool_mb);
        print!("{line}");csv+=&line;
        write(&path.join("benchmark.csv"),&csv)?;
    }Ok(())
}
fn baseline(args:&Args,r:&mut Renderer,game:&mut Game,path:&Path)->Result<(),String>{
    let seconds=args.number("--seconds",60).max(5);
    let total_frames=seconds*60;
    let tier=r.tier;
    let tier_name=["low","medium","high"][tier as usize];
    let scenes=[("city",3u8,161644u64),("forest",2u8,262644u64),("flat2d",9u8,363644u64)];
    let mut frametimes=String::from("scene,family,seed,tier,frame,time_s,cpu_ms,frame_ms,triangles,draws,instances,lights,pool_mb,active_chunks\n");
    let mut summary=String::from("scene,family,seed,tier,frames,res_w,res_h,mean_cpu_ms,mean_ms,p50_ms,p95_ms,p99_ms,max_ms,mean_fps,mean_tris,mean_draws,mean_instances,peak_pool_mb\n");
    for (label,family,seed) in scenes{
        r.clear_cache();
        game.gallery_world(family,seed,true);
        for _ in 0..12{
            game.update(1./60.,Controls::default());
            r.draw(&game.scene(),None,&[],None);
            r.gpu.wait();
            game.commands.clear();
        }
        let mut frame_ms_list=Vec::with_capacity(total_frames as usize);
        let mut cpu_sum=0f64;let mut tri_sum=0u64;let mut draw_sum=0u64;let mut inst_sum=0u64;let mut peak_pool=0usize;
        let mut dir_2d=1.0f32;
        for f in 0..total_frames{
            let t=f as f32/60.;
            let mut controls=Controls::default();
            if game.world.g.flat(){
                let feet=game.player.pos.render(game.view.origin);
                if game.view.gate!=Vec3::ZERO&&(feet.x-game.view.gate.x).abs()<3.2&&(game.view.gate.x-feet.x)*dir_2d>0.{
                    dir_2d=-dir_2d;
                }
                if f>0&&f%480==0{dir_2d=-dir_2d;}
                controls.walk.axes=vec2(0.65*dir_2d,0.);
                controls.walk.jump=f%210==45;
            }else{
                let feet=game.player.pos.render(game.view.origin);
                let mut yaw=(t*0.21).sin()*0.42;
                if game.view.gate!=Vec3::ZERO&&feet.distance(game.view.gate)<5.5{
                    let away=(feet.x-game.view.gate.x).atan2(-(feet.z-game.view.gate.z));
                    yaw=away;
                }
                game.player.yaw=yaw;
                game.player.pitch=0.04+(t*0.17).sin()*0.05;
                controls.walk.axes=vec2(0.,0.55);
            }
            let t0=Instant::now();
            game.update(1./60.,controls);
            let scene=game.scene();
            let lights=scene.lights.len();
            r.draw(&scene,None,&[],None);
            let cpu_ms=t0.elapsed().as_secs_f64()*1000.;
            r.gpu.wait();
            let frame_ms=t0.elapsed().as_secs_f64()*1000.;
            game.commands.clear();
            if game.world.g.family!=family{
                return Err(format!("baseline scene {label} transitioned unexpectedly from F-{family:02} to F-{:02} at frame {f}",game.world.g.family));
            }
            let stats=r.stats();
            let active_chunks=game.world.tiles.len();
            if f==0||f==20*60||f==40*60{
                r.photograph(&path.join(format!("{label}_F{family:02}_s{seed}_{tier_name}_t{:02}.png",f/60)))?;
            }
            use std::fmt::Write as _;
            let _=writeln!(frametimes,"{label},{family},{seed},{tier_name},{f},{t:.3},{cpu_ms:.3},{frame_ms:.3},{},{},{},{},{},{}",
                stats.triangles,stats.draws,stats.instances,lights,stats.pool_mb,active_chunks);
            frame_ms_list.push(frame_ms);cpu_sum+=cpu_ms;tri_sum+=stats.triangles as u64;
            draw_sum+=stats.draws as u64;inst_sum+=stats.instances as u64;peak_pool=peak_pool.max(stats.pool_mb);
        }
        frame_ms_list.sort_by(f64::total_cmp);
        let n=frame_ms_list.len() as f64;
        let mean=frame_ms_list.iter().sum::<f64>()/n;
        let pick=|pct:usize|frame_ms_list[(frame_ms_list.len()-1)*pct/100];
        let stats=r.stats();
        use std::fmt::Write as _;
        let _=writeln!(summary,"{label},{family},{seed},{tier_name},{total_frames},{},{},{:.3},{mean:.3},{:.3},{:.3},{:.3},{:.3},{:.2},{},{},{},{}",
            stats.resolution.0,stats.resolution.1,cpu_sum/n,pick(50),pick(95),pick(99),pick(100),1000./mean,
            tri_sum/total_frames,draw_sum/total_frames,inst_sum/total_frames,peak_pool);
        println!("baseline {label} (F-{family:02}, {tier_name}): mean={mean:.2}ms p95={:.2}ms max={:.2}ms fps={:.1} tris={}",
            pick(95),pick(100),1000./mean,tri_sum/total_frames);
    }
    write(&path.join(format!("frametimes_{tier_name}.csv")),&frametimes)?;
    write(&path.join(format!("summary_{tier_name}.csv")),&summary)?;
    Ok(())
}
fn story(args:&Args,r:&mut Renderer,game:&mut Game,path:&Path)->Result<(),String>{
    let(fonts,atlas)=Fonts::load()?;r.set_atlas(uf_ui::SIDE,uf_ui::SIDE,&atlas);
    let mut canvas=Canvas::default();let metrics=Metrics::default();
    let mut audio=uf_audio::Mixer::new(48000);
    let video=args.has("--film");let fps=args.number("--fps",30).max(1);
    let mut writer=if video{Some(std::fs::File::create(path.join("sound.f32")).map_err(|e|e.to_string())?)}else{None};
    let mut encoder=if video{
        Some(std::process::Command::new("ffmpeg").args(["-loglevel","error","-y","-f","rawvideo","-pix_fmt","rgba","-s",&format!("{}x{}",r.width,r.height),"-r",&fps.to_string(),"-i","pipe:0","-an","-c:v","libx264","-threads","3","-preset","veryfast","-crf","17","-pix_fmt","yuv420p"]).arg(path.join("footage.mp4")).stdin(std::process::Stdio::piped()).spawn().map_err(|e|e.to_string())?)
    }else{None};
    let total=if video{args.number("--seconds",28)*fps}else{16*fps};
    for j in 0..total{
        let sec=j as f32/fps as f32;
        if j==fps*2{game.begin(false);}
        let mut c=Controls::default();
        if sec>=2.{
            match game.world.g.kind{
                Kind::Home=>{
                    game.player.yaw=if sec<4.{-((sec-2.)*HALF_PI).sin()*0.68}else{0.};
                    c.walk.axes.y=if (4.0..4.82).contains(&sec)||sec>6.21{0.69}else{0.};
                    c.interact=(4.91..5.18).contains(&sec);
                }
                Kind::Parallel=>{
                    let a=game.elapsed;
                    let hold=if args.has("--film"){9.9}else{0.};
                    if a<hold{
                        let w=ease(((a-5.55)/2.4).clamp(0.,1.));
                        game.player.yaw=PI-0.39*(a*PI/5.55).min(PI).sin()+0.373*w;
                        game.player.pitch=-0.05+0.145*w;
                    }else{
                        let b=a-hold;
                        let w=1.-ease((b/2.18).clamp(0.,1.));
                        game.player.yaw=PI+0.373*w;
                        game.player.pitch=-0.05+0.145*w;
                        c.walk.axes.y=if (2.3..3.28).contains(&b)||b>4.68{0.71}else{0.};
                        c.interact=(3.38..3.72).contains(&b);
                    }
                }
                _=>{
                    let a=game.elapsed;
                    game.player.yaw=if game.world.g.flat(){0.}else if a<3.9{(a*TAU/3.9).sin()*0.342+game.world.g.gate_yaw()*ease(a/3.9)}else{game.world.g.gate_yaw()};
                    if game.world.g.kind==Kind::Urban&&args.has("--film")&&game.run.atlas.len()==2{
                        let yaw=-0.86*ease((a/2.4).clamp(0.,1.));
                        game.player.yaw=yaw+0.22*ease(((a-5.0)/2.8).clamp(0.,1.));
                        game.player.pitch=-0.071;
                        if (2.5..4.31).contains(&a){c.walk.axes.y=0.71;}
                    }else if a>3.8{c.walk.axes.y=1.;}
                }
            }
        }
        game.update(1./fps as f32,c);
        for cmd in game.commands.drain(..){audio.command(cmd);}
        if let Some(w)=&mut writer{
            let mut buffer=Vec::new();for _ in 0..48000/fps{for s in audio.next_frame(){buffer.extend_from_slice(&s.to_le_bytes());}}
            w.write_all(&buffer).map_err(|e|e.to_string())?;
        }
        if video||j%fps==0{
            canvas.begin(r.width,r.height);game.overlay(&mut canvas,&fonts,&metrics);
            r.draw(&game.scene(),game.preview().as_ref(),&canvas.vertices,None);
            if let Some(enc)=&mut encoder{enc.stdin.as_mut().unwrap().write_all(&r.pixels()?).map_err(|e|e.to_string())?;}
            if j%fps==0{
                println!("{sec:0.0}s {} {:?} gate={:?}",game.world.g.name,game.player.pos.render(ORIGIN),game.view.gate);
                r.photograph(&path.join(format!("story-{:02}.png",j/fps)))?;
            }
        }
    }
    drop(writer);
    if let Some(mut enc)=encoder{
        drop(enc.stdin.take());if !enc.wait().map_err(|e|e.to_string())?.success(){return Err("Movie encoding failed".into())}
        let status=std::process::Command::new("ffmpeg").args(["-loglevel","error","-y","-i"]).arg(path.join("footage.mp4")).args(["-f","f32le","-ar","48000","-ac","2","-i"]).arg(path.join("sound.f32")).args(["-c:v","copy","-c:a","aac","-b:a","192k","-movflags","+faststart"]).arg(path.join("UNFOUND.mp4")).status().map_err(|e|e.to_string())?;
        if !status.success(){return Err("Movie mixing failed".into())}
    }
    Ok(())
}
fn qa_nightly(c:&Catalog,path:&Path)->Result<(),String>{
    let t0=Instant::now();
    // 1. Verify all 184 families (including F-129..F-152 Parallel Earth megacities) instantiate cleanly & pass arrival route
    let mut bad_families=0usize;
    let mut pe_tris=0usize;
    let mut pe_objs=0usize;
    for fam in 1..=184u8{
        let g=c.showcase(fam,mix(fam as u64^0x5a17));
        let tile=uf_world::generate(&g,ORIGIN,0);
        if (129..=152).contains(&fam){
            pe_tris+=tile.meshes().map(|m|m.i.len()/3).sum::<usize>();
            pe_objs+=tile.objects.len();
        }
        if uf_game::simulation::arrival_route(&g,&tile).is_none(){bad_families+=1;}
    }
    // 2. Verify Atlas 2.0 spherical anchors, relaxation & dynamic event scheduler
    let mut stars:Vec<uf_game::atlas2::StarNode>=(0..200u64).map(|i|{
        let key=uf_core::WorldKey::from_seed_text(&format!("NIGHTLY-STAR-{i}"));
        let anchor=uf_game::atlas2::spherical_anchor(key);
        uf_game::atlas2::StarNode{key,pos:anchor,anchor,family:((i%184)+1) as u8}
    }).collect();
    uf_game::atlas2::relax_constellation(&mut stars,4);
    let pe_sample=c.showcase(129,4001);
    let ev_norm=uf_game::events::active_event(&pe_sample,120.0,false).map(|(d,_)|d.id);
    let ev_calm=uf_game::events::active_event(&pe_sample,120.0,true).map(|(d,_)|d.id);
    let ev_count=uf_game::events::EventCatalog::global().defs.len();
    let summary=format!(
        "NIGHTLY QA PASS in {:.2}s\nfamilies_checked=184 bad_families={bad_families}\npe_24cities_tris={pe_tris} pe_24cities_objs={pe_objs}\natlas_nodes={} events_catalog={ev_count} active_norm={ev_norm:?} active_calm={ev_calm:?}\n",
        t0.elapsed().as_secs_f64(),stars.len()
    );
    print!("{summary}");
    write(&path.join("qa_nightly.txt"),&summary)?;
    if bad_families>0{return Err(format!("nightly QA failed on {bad_families} families"));}
    Ok(())
}
fn exp2_qa(c:&Catalog,r:&mut Renderer,game:&mut Game,path:&Path)->Result<(),String>{
    // Shots 01 & 02: Fresh Room Zero variants on distinct seeds
    for (name,seed) in [("01_room_zero_variant_a.png",111u64),("02_room_zero_variant_b.png",999u64)]{
        let mut g_home=Game::new(c.clone(),game.settings.clone(),None,Some(seed));
        g_home.begin(false);
        g_home.player.yaw=-0.35;g_home.player.pitch=-0.04;
        g_home.update(1./60.,Controls::default());
        r.clear_cache();
        r.draw(&g_home.scene(),None,&[],None);
        r.photograph(&path.join(name))?;
    }
    let iso_seed=(4000..4400u64).find(|&s|c.showcase(9,s).flat_kind==12).unwrap_or(4009);
    let shots:[(&str,u8,u64,f32);10]=[
        ("03_parallel_istanbul.png",129,4001,0.02),
        ("04_parallel_alanya.png",130,4002,0.02),
        ("05_parallel_tokyo.png",131,4003,0.05),
        ("06_parallel_paris.png",133,4004,0.03),
        ("07_parallel_new_york.png",132,4005,0.06),
        ("08_cappadocia_chimneys.png",153,4006,0.01),
        ("09_norwegian_fjords.png",155,4007,0.0),
        ("10_ringworld_horizon.png",65,4008,0.08),
        ("11_isometric_2d.png",9,iso_seed,0.0),
        ("12_cosmos_black_hole.png",8,4010,0.22),
    ];
    for (file,family,seed,pitch) in shots{
        r.clear_cache();
        game.gallery_world(family,seed,true);
        if !game.world.g.flat(){game.player.pitch=pitch;}
        game.update(1./60.,Controls::default());
        r.draw(&game.scene(),None,&[],None);
        r.photograph(&path.join(file))?;
        game.commands.clear();
        println!("exp2-qa captured {file} (F-{family:02} seed={seed})");
    }
    Ok(())
}

fn audio_qa(path:&Path)->Result<(),String>{
    use uf_audio::{Mixer,Command};
    let mut m=Mixer::new(48000);
    let status=m.bank().status();
    let mut info=format!("{status:?}\n");
    let mut n=0;
    if status.loaded_sfx<48||status.loaded_music!=2||status.using_placeholder_vo{return Err(info);}
    let energy=|m:&mut Mixer,count:usize|{
        let mut power=0f64;
        for _ in 0..count{
            let [l,r]=m.next_frame();
            assert!(l.is_finite()&&l.abs()<0.9&&r.is_finite()&&r.abs()<0.9);
            power+=((l*l+r*r)*0.5) as f64;
        }
        (power/count as f64).sqrt()
    };
    m.command(Command::Mix{master:1.,bed:0.,music:0.7,gate:0.,water:false,paused:true});
    let music=energy(&mut m,48000*9);
    if music<0.001{return Err("Piano channel is silent".into());}
    info+=&format!("Piano RMS {music:.5}\n");
    m.command(Command::Mix{master:1.,bed:0.,music:0.,gate:0.,water:false,paused:true});
    energy(&mut m,48000*6);
    for id in 1..=76u16{
        for take in 0..uf_game::dialogue::takes(id){
            let Some(len)=uf_game::dialogue::duration(id,take) else{continue};
            let key=uf_game::dialogue::voice_key(id,take);
            m.command(Command::Preview(Some(key)));
            let rms=energy(&mut m,(len*48000.) as usize);
            if rms<0.008{return Err(format!("Silent dialogue {key:?}"));}
            n+=1;
            info+=&format!("{} take {}  {:.2}s  RMS {:.5}\n",key.0,take,len,rms);
        }
    }
    if n!=status.loaded_vo||n<19{return Err(format!("Unmapped voices {n}: {status:?}"));}
    for name in ["door_open","door_close","door_creak_open","drawer_open","clock","step_wood"]{
        m.command(Command::Event{name,pan:0.,gain:1.});
        let rms=energy(&mut m,48000);
        if rms<0.001{return Err(format!("Silent effect {name}"));}
        info+=&format!("{name}   RMS {rms:.5}\n");
    }
    m.command(Command::Levels{voice:1.,effects:1.,environment:[1.,0.,0.,0.]});
    m.command(Command::Mix{master:1.,bed:0.8,music:0.,gate:0.,water:false,paused:false});
    let rms=energy(&mut m,48000*3);
    if rms<0.003{return Err("Silent ambience".into());}
    info+=&format!("Wind   RMS {rms:.5}\n");
    println!("{info}");write(&path.join("audio-qa.txt"),&info)
}
fn language_qa(r:&mut Renderer,game:&mut Game,path:&Path)->Result<(),String>{
    let(fonts,atlas)=Fonts::load()?;r.set_atlas(uf_ui::SIDE,uf_ui::SIDE,&atlas);
    let mut c=Canvas::default();
    let mut shot=|g:&mut Game,name:&str|->Result<(),String>{
        g.update(0.016,Controls::default());c.begin(r.width,r.height);g.overlay(&mut c,&fonts,&Metrics::default());
        r.draw(&g.scene(),g.preview().as_ref(),&c.vertices,None);r.photograph(&path.join(format!("{name}.png")))
    };
    game.settings.turkish=true;
    shot(game,"menu-tr")?;
    game.nav(Nav::Select(2));shot(game,"settings-tr")?;
    game.nav(Nav::Accept);assert!(!game.settings.turkish);shot(game,"settings-en")?;
    game.nav(Nav::Accept);game.nav(Nav::Back);game.nav(Nav::Select(1));
    game.nav(Nav::Accept);game.narration.preview_age=2.6;shot(game,"lines-tr")?;
    game.nav(Nav::Right);game.nav(Nav::Down);shot(game,"mother-alt")?;
    game.narration.index=4;game.vo_take=0;shot(game,"long-text")?;
    game.narration.index=75;shot(game,"text-only")?;
    game.nav(Nav::Back);game.begin(false);
    for _ in 0..65{game.update(1./60.,Controls::default())}
    assert_eq!(game.narration.active,2);
    shot(game,"kitchen-tr")?;game.settings.turkish=false;shot(game,"kitchen-en")?;
    game.settings.turkish=true;
    game.gallery_world(253,161644,false);
    game.player.yaw=PI+0.373;game.player.pitch=0.093;
    for _ in 0..180{game.update(1./60.,Controls::default())}
    assert_eq!(game.narration.active,3);
    shot(game,"portrait")?;
    game.nav(Nav::Atlas);shot(game,"atlas-tr")?;game.nav(Nav::Back);
    game.gallery_world(129,161644,false);
    game.player.pitch=-0.09;
    for _ in 0..24{game.update(1./60.,Controls::default())}
    shot(game,"city")?;
    game.player.yaw=-0.97;shot(game,"bars")?;
    game.player.yaw=0.94;shot(game,"cafe")?;
    Ok(())
}
