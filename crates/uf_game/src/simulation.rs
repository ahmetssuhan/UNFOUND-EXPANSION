//! Small repeatable movement probes shared by the regression suite and the native lab.
use super::*;
/// Drive the actual 60 Hz controller along the reserved arrival path, with all solid
/// props in the spawn chunk enabled. None indicates an obstruction or a missing exit.
pub fn arrival_route(g:&Genome,tile:&Chunk)->Option<u32>{
    let gate=tile.objects.iter().find(|o|o.action==Action::Portal)?;
    let goal=center(&gate.area);
    let mut p=reset_player(g);p.pitch=0.;p.yaw=g.gate_yaw();
    let mut walls=Vec::new();
    let movement=Input{axes:Vec2::Y,run:true,..Default::default()};
    for i in 0..540{
        let feet=p.pos.render(ORIGIN);
        let d=rot(g.gate_yaw())*(feet+vy(p.eye)-goal);
        if (if g.flat(){d.x.abs()<0.48}else{d.z.abs()<0.38&&d.x.abs()<0.98})&&d.y.abs()<1.7{return Some(i)}
        walls.clear();
        walls.extend(tile.solids.iter().copied().filter(|b|feet.distance_squared(feet.clamp(b.lo,b.hi))<9.&&
            (!g.flat()||b.hi.y<=feet.y+0.025&&p.velocity.y<=0.01&&b.hi.y<2.)));
        if !g.flat(){p.yaw=(goal.x-feet.x).atan2(feet.z-goal.z);}
        p.tick(movement,g,ORIGIN,&walls,|x,z|uf_world::height(g,ORIGIN,x,z));
    }
    None
}

/// Check ground connectivity on a half-metre lattice including the walker's footprint.
/// The 2D sheet, underwater space and zero gravity are covered by arrival_route.
pub fn ground_connected(g:&Genome,tile:&Chunk)->bool{
    use std::collections::VecDeque;
    if g.flat()||g.space()||g.family==15{return arrival_route(g,tile).is_some()}
    const N:usize=64;
    let goal=g.gate();
    let mut frontier=VecDeque::from([(32usize,51usize,0f32)]);
    let mut seen=[false;N*N];
    while let Some((x,z,old_y))=frontier.pop_front(){
        if seen[z*N+x]{continue}
        let p=vec3(x as f32*0.5,0.,z as f32*0.5);
        let mut y=uf_world::height(g,ORIGIN,p.x,p.z);let mut valid=true;
        for b in &tile.solids{
            if b.lo.y>=old_y+1.6||b.hi.y<old_y-0.45||p.xz().distance_squared(p.xz().clamp(b.lo.xz(),b.hi.xz()))>0.297*0.297{continue}
            if b.hi.y<=old_y+0.355{y=y.max(b.hi.y);}else{valid=false;break}
        }
        if !valid||y-old_y>0.355||y<old_y-0.5{continue}
        seen[z*N+x]=true;
        if p.xz().distance_squared(goal.xz())<0.72{return true}
        if x>0{frontier.push_back((x-1,z,y));}
        if z>0{frontier.push_back((x,z-1,y));}
        if x+1<N{frontier.push_back((x+1,z,y));}
        if z+1<N{frontier.push_back((x,z+1,y));}
    }
    false
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn all_arrivals(){
        let c=Catalog::default();
        for i in 1..=64{for seed in [161644,0,163,7077]{
            let g=c.showcase(i,seed);let tile=uf_world::generate(&g,ORIGIN,0);
            assert!(arrival_route(&g,&tile).is_some(),"F{i} seed {seed}, {:?}",g.gate());
            assert!(ground_connected(&g,&tile),"F{i} seed {seed}, {:?}",g.gate());
        }}
    }
    #[test]fn controller_edges(){
        let mut game=Game::new(Catalog::default(),Settings::default(),None,Some(109));
        game.begin(false);game.update(DT,Controls::default());
        assert!(game.player.grounded);
        let mut c=Controls::default();c.walk.jump=true;
        game.update(DT*0.31,c);game.update(DT*0.72,Controls::default());assert!(game.player.velocity.y>0.);
        for _ in 0..96{game.update(DT,Controls::default());}
        assert!(game.player.grounded);assert!(game.player.pos.render(ORIGIN).y.abs()<0.0002);
    }
    #[test]fn first_crossing(){
        let mut game=Game::new(Catalog::default(),Settings::default(),None,Some(161644));game.begin(false);
        let mut hits=0;let mut zeros=0;
        for frame in 0..560{
            let mut control=Controls::default();
            if !game.run.room_zero_sealed{control.walk.axes=Vec2::Y;control.interact=frame%16==0;}
            game.update(DT,control);game.commands.clear();
            if game.caption_time==0.{zeros+=1;}
            if game.departure_alpha()>0.{hits+=1;}
        }
        assert_eq!(zeros,1);assert!((375..=379).contains(&hits));
        assert!(game.run.room_zero_sealed);assert_eq!(game.run.atlas.len(),1);assert_eq!(game.world.g.kind,Kind::Parallel);
        let mut loaded=Universe::decode(&game.run.encode().unwrap()).unwrap();
        assert!(loaded.enter(&Genome::home(),pose(&game.player),&game.catalog).is_err());
        assert_eq!(game.caption,"Those I love, and those I don't, will never find me.");
    }
}
