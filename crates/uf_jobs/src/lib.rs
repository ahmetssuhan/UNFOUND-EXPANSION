#![forbid(unsafe_code)]
use crossbeam_channel::{Sender,Receiver,bounded};
use std::{thread::{self,JoinHandle},sync::{Arc,atomic::{AtomicBool,Ordering}}};

#[derive(Clone,Default)]
pub struct Cancel(Arc<AtomicBool>);
impl Cancel{
    pub fn stop(&self){self.0.store(true,Ordering::Release)}
    pub fn stopped(&self)->bool{self.0.load(Ordering::Acquire)}
}
type Job=Box<dyn FnOnce()+Send>;
/// The finite queue bounds stale work on world changes. The main thread never waits on submit.
pub struct Pool{tx:Option<Sender<Job>>,workers:Vec<JoinHandle<()>>}
impl Pool{
    pub fn new(n:usize,capacity:usize)->Self{
        let(tx,rx)=bounded::<Job>(capacity);
        let workers=(0..n.max(1)).map(|i|{let rx=rx.clone();
            thread::Builder::new().name(format!("weaver-{i}")).spawn(move||{
                while let Ok(job)=rx.recv(){job()}
            }).expect("thread creation")
        }).collect();Self{tx:Some(tx),workers}
    }
    pub fn submit(&self,task:impl FnOnce()+Send+'static)->bool{self.tx.as_ref().unwrap().try_send(Box::new(task)).is_ok()}
    pub fn queued(&self)->usize{self.tx.as_ref().unwrap().len()}
}
impl Drop for Pool{fn drop(&mut self){self.tx.take();for t in self.workers.drain(..){let _=t.join();}}}
pub struct Inbox<T>{pub tx:Sender<T>,pub rx:Receiver<T>}
impl<T> Default for Inbox<T>{fn default()->Self{let(tx,rx)=crossbeam_channel::unbounded();Self{tx,rx}}}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn canceled_job(){
        let pool=Pool::new(2,5);let q=Inbox::default();let flag=Cancel::default();flag.stop();let tx=q.tx.clone();
        assert!(pool.submit(move||if !flag.stopped(){tx.send(1).unwrap()}));
        let tx=q.tx.clone();assert!(pool.submit(move||tx.send(2).unwrap()));drop(pool);assert_eq!(q.rx.try_iter().collect::<Vec<_>>(),[2]);
    }
}
