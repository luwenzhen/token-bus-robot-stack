#[derive(Debug, Default)]
pub struct LatencyHistogram {
    buckets: [u32;8],
}

impl LatencyHistogram {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn record_us(&mut self, us: u32) {
        let idx = match us {
            0..=10 => 0,
            11..=50 =>1,
            51..=100=>2,
            101..=200=>3,
            201..=500=>4,
            501..=1000=>5,
            1001..=5000=>6,
            _ =>7,
        };
        self.buckets[idx] +=1;
    }
    pub fn get_buckets(&self) -> [u32;8] {
        self.buckets
    }
    pub fn reset(&mut self) {
        self.buckets.fill(0);
    }
}
