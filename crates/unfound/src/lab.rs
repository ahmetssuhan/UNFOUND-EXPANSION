use super::*;
use std::io::Write;

pub(super) fn handle(args:&Args,c:&Catalog)->Result<bool,String>{
    if !["--golden","--benchmark","--traverse","--sweep","--soak","--film","--story","--parity","--tour"].iter().any(|s|args.has(s)){return Ok(false)}
    let path=args.directory();fs::create_dir_all(&path).map_err(|e|e.to_string())?;
    if args.has("--sweep"){sweep(args,c,&path)?;return Ok(true)}
    if args.has("--traverse"){traverse(args,c,&path)?;return Ok(true)}
    let mut gpu=Gpu::new(&uf_render::instance(),None,args.has("--integrated"))?;
    gpu.integrated|=args.has("--eco");println!("{}",gpu.name);write(&path.join("adapter.txt"),&gpu.name)?;gpu.parity()?;
    if args.has("--parity"){return Ok(true)}
    let width=args.number("--width",if args.has("--benchmark"){1920}else{1280}).clamp(320,3840)as u32;
    let height=args.number("--height",(width*9/16) as u64).clamp(180,2160)as u32;
    let mut r=Renderer::new(gpu,width,height,None)?;
    let tier=args.number("--tier",0).min(2)as u8;
    r.tier=tier;r.scale=[0.75,0.85,1.][tier as usize];
    let mut game=Game::new(c.clone(),Settings{tier,scale:r.scale,..Default::default()},None,Some(args.seed()));
    game.set_economy(r.gpu.integrated);
    if args.has("--benchmark"){bench(args,&mut r,&mut game,&path)?;}
    else if args.has("--golden"){golden(args,&mut r,&mut game,&path)?;}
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
    let mut bad=0;let mut unreachable=0;let mut min=1f32;let mut counts=[0usize;65];
    let detailed=!args.has("--genomes-only");
    for i in 0..n{
        let g=if args.has("--family"){c.showcase(args.family().clamp(1,64),mix(args.seed().wrapping_add(i)))}else{c.next(&prev,mix(i^args.seed()),(i+1)as usize,&recent)};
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
    if args.has("--all"){(1..=64).collect()}else if args.has("--family"){vec![args.family()]}else{vec![0,65,1,2,3,4,5,6,7,8,9]}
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
                    game.player.yaw=PI+if a<5.7{(a*TAU/5.7).sin()*0.521}else{0.};
                    c.walk.axes.y=if (5.74..6.72).contains(&a)||a>8.1{0.71}else{0.};
                    c.interact=(6.87..7.2).contains(&a);
                }
                _=>{
                    let a=game.elapsed;
                    game.player.yaw=if game.world.g.flat(){0.}else if a<3.9{(a*TAU/3.9).sin()*0.342+game.world.g.gate_yaw()*ease(a/3.9)}else{game.world.g.gate_yaw()};
                    if a>3.8{c.walk.axes.y=1.;}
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
