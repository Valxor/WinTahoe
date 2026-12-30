//! The thread that measures.
use super::{Gpu, Sample, counters::Counters, heat, procs, system, traffic};
use std::{sync::mpsc::Sender, time::{Duration, Instant}};

/// Measures once a second and hands each sample to `out`, then calls `ready`. Ends when nobody listens any more.
pub(crate) fn start(out: Sender<Sample>, ready: impl Fn() + Send + 'static) {
    std::thread::spawn(move || {
        let cards = system::cards();
        let mut counters = Counters::new();
        let mut tracker = procs::Tracker::default();
        let mut times = procs::processor_times();
        tracker.take(1.0, times.len());
        let mut net = system::network();
        let (mut ip, mut volumes, mut battery) = (String::new(), Vec::new(), None);
        let (heat, mut zone) = (heat::start(cards.clone()), heat::Zone::default());
        let counted = traffic::start();
        let mut at = Instant::now();
        let mut wait = Duration::from_millis(350); // the first numbers come soon
        for turn in 0u64.. {
            std::thread::sleep(wait);
            wait = Duration::from_secs(1);
            let secs = at.elapsed().as_secs_f64().max(0.05);
            at = Instant::now();
            let mut s = Sample::default();
            let now = procs::processor_times();
            s.cores = now.iter().zip(&times).map(|(n, o)| {
                let all = (n.1 - o.1).max(1) as f32;
                (100.0 - (n.0 - o.0) as f32 * 100.0 / all).clamp(0.0, 100.0)
            }).collect();
            s.cpu = s.cores.iter().sum::<f32>() / s.cores.len().max(1) as f32;
            times = now;
            s.procs = tracker.take(secs, times.len());
            let c = counters.take();
            let (net_by, links) = (traffic::drain(), traffic::links());
            for p in &mut s.procs {
                p.gpu = c.by_pid.get(&p.pid).copied().unwrap_or(0.0);
                p.net = net_by.get(&p.pid).map_or(0.0, |n| (n.0 + n.1) as f64 / secs);
                p.links = links.get(&p.pid).copied().unwrap_or(0);
            }
            s.traffic = counted;
            s.heat = heat.lock().unwrap().clone();
            let zone = zone.take(c.zone);
            s.heat.cpu = s.heat.cpu.or(zone);
            s.gpus = cards.iter().zip(&s.heat.cards).map(|((id, name, max), heat)| {
                let of = |m: &std::collections::HashMap<_, u64>| m.get(id).copied().unwrap_or(0);
                Gpu { name: name.clone(), load: c.cards.get(id).copied().unwrap_or(0.0), dedicated: of(&c.dedicated), dedicated_max: *max, shared: of(&c.shared), heat: *heat }
            }).collect::<Vec<Gpu>>();
            // a card that also stands for a remote or virtual screen comes twice: the idle one is left out
            for k in (1..s.gpus.len()).rev() {
                if s.gpus[k].dedicated + s.gpus[k].shared == 0 && s.gpus[..k].iter().any(|g| g.name == s.gpus[k].name) { s.gpus.remove(k); }
            }
            s.gpu = s.gpus.iter().map(|g| g.load).fold(0.0, f32::max);
            (s.engines, s.mhz) = (c.engines, c.speed);
            (s.disk, s.disk_read, s.disk_write) = (c.disk, c.read, c.write);
            system::memory(&mut s);
            s.mem_cached = (s.mem_total - s.mem_used).saturating_sub(c.empty);
            let n = system::network();
            s.net_down = n.0.saturating_sub(net.0) as f64 / secs;
            s.net_up = n.1.saturating_sub(net.1) as f64 / secs;
            (s.net_total, s.net_name) = ((n.0, n.1), n.2.clone());
            net = n;
            if turn % 10 == 0 {
                (ip, volumes, battery) = (system::address(), system::drives(), system::battery());
            }
            (s.ip, s.volumes, s.battery) = (ip.clone(), volumes.clone(), battery.clone());
            if out.send(s).is_err() {
                return;
            }
            ready();
        }
    });
}
