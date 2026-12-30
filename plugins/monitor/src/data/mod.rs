//! What is measured. A thread of its own takes one `Sample` a second; the window only reads the last one.
mod counters;
pub(crate) mod heat;
mod procs;
mod sampler;
pub(crate) mod services;
pub(crate) mod startup;
mod system;
mod traffic;

pub(crate) use sampler::start;
pub(crate) use traffic::stop;

/// One process as Windows counts it.
#[derive(Clone, Default, Debug)]
pub(crate) struct Proc {
    pub pid: u32,
    pub image: String,
    pub path: String,
    pub cpu: f32, // % of the whole processor
    pub gpu: f32, // % of its busiest engine
    pub mem: u64, // private working set, what Task Manager shows
    pub io: f64,  // bytes a second read and written
    pub net: f64, // bytes a second received and sent, when `Sample::traffic`
    pub links: u32, // connections to other machines
    pub threads: u32,
    pub handles: u32,
    pub started: u64, // FILETIME
    pub window: bool, // has a window of its own on the desktop
}

#[derive(Clone, Default, Debug)]
pub(crate) struct Gpu {
    pub name: String,
    pub load: f32,
    pub dedicated: u64,
    pub dedicated_max: u64,
    pub shared: u64,
    pub heat: Option<f32>, // °C
}

#[derive(Clone, Default, Debug)]
pub(crate) struct Volume {
    pub letter: char,
    pub free: u64,
    pub total: u64,
}

#[derive(Clone, Default, Debug)]
pub(crate) struct Battery {
    pub percent: u8,
    pub plugged: bool,
    pub charging: bool,
    pub seconds: Option<u32>,
    pub watts: f32, // drawn (positive) or taken in (negative)
    pub health: Option<(f32, f32)>, // Wh full now, Wh in it now
}

/// Everything at one moment.
#[derive(Clone, Default, Debug)]
pub(crate) struct Sample {
    pub procs: Vec<Proc>,
    pub cpu: f32,
    pub cores: Vec<f32>,
    pub mhz: f32,
    pub threads: u32,
    pub handles: u32,
    pub mem_used: u64,
    pub mem_total: u64,
    pub mem_cached: u64,
    pub commit: (u64, u64),
    pub gpu: f32,
    pub gpus: Vec<Gpu>,
    pub engines: Vec<(String, f32)>,
    pub disk: f32,
    pub disk_read: f64,
    pub disk_write: f64,
    pub volumes: Vec<Volume>,
    pub net_down: f64,
    pub net_up: f64,
    pub net_total: (u64, u64), // since Windows started
    pub net_name: String,
    pub traffic: bool, // the network was measured for each process
    pub ip: String,
    pub battery: Option<Battery>,
    pub uptime: u64, // seconds
    pub heat: heat::Heat,
}

/// What does not change while the program runs.
#[derive(Clone, Default, Debug)]
pub(crate) struct Machine {
    pub cpu: String,
    pub physical: u32,
    pub logical: u32,
    pub base_mhz: u32,
    pub ram: String,  // "DDR4, 2 x 8 GB"
    pub ram_mhz: u32, // what the modules run at; 0: not told
    pub ram_best: u32, // what the slowest of them could do
}

pub(crate) fn machine() -> Machine {
    system::machine()
}

/// How many seconds the graphs show.
pub(crate) const SPAN: usize = 60;

/// The last `SPAN` values of each graph, oldest first.
#[derive(Default)]
pub(crate) struct History {
    pub cpu: Vec<f32>,
    pub mem: Vec<f32>,
    pub gpu: Vec<f32>,
    pub disk: Vec<f32>,
    pub disk_read: Vec<f32>,
    pub disk_write: Vec<f32>,
    pub down: Vec<f32>,
    pub up: Vec<f32>,
    pub cores: Vec<Vec<f32>>,
    pub heat: std::collections::HashMap<String, Vec<f32>>, // by the part
}

fn push(v: &mut Vec<f32>, x: f32) {
    if v.len() >= SPAN {
        v.remove(0);
    }
    v.push(x);
}

impl History {
    /// The temperatures of this second. A part that is gone, or says nothing now, loses its line.
    pub fn warm(&mut self, now: Vec<(String, f32)>) {
        self.heat.retain(|k, _| now.iter().any(|n| n.0 == *k));
        for (k, t) in now { push(self.heat.entry(k).or_default(), t); }
    }

    pub fn add(&mut self, s: &Sample) {
        push(&mut self.cpu, s.cpu);
        push(&mut self.mem, if s.mem_total > 0 { s.mem_used as f32 * 100.0 / s.mem_total as f32 } else { 0.0 });
        push(&mut self.gpu, s.gpu);
        push(&mut self.disk, s.disk);
        push(&mut self.disk_read, s.disk_read as f32);
        push(&mut self.disk_write, s.disk_write as f32);
        push(&mut self.down, s.net_down as f32);
        push(&mut self.up, s.net_up as f32);
        self.cores.resize(s.cores.len(), Vec::new());
        for (h, &c) in self.cores.iter_mut().zip(&s.cores) {
            push(h, c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_graph_keeps_the_last_minute_only() {
        let mut h = History::default();
        for i in 0..100 {
            h.add(&Sample { cpu: i as f32, cores: vec![1.0, 2.0], mem_used: 1, mem_total: 4, ..Sample::default() });
        }
        assert_eq!((h.cpu.len(), h.cpu[0], h.cpu[59]), (SPAN, 40.0, 99.0));
        assert_eq!((h.cores.len(), h.cores[1].len(), h.mem[0]), (2, SPAN, 25.0));
        h.warm(vec![("a".into(), 40.0), ("b".into(), 50.0)]);
        h.warm(vec![("a".into(), 41.0)]);
        assert_eq!(h.heat, [("a".to_string(), vec![40.0, 41.0])].into());
    }
}
