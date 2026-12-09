use super::latency_histogram::LatencyHistogram;
use std::collections::BinaryHeap;
use std::cmp::Reverse;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct BusRequest {
    pub node_id: u8,
    pub prio: u8,
    pub seq: u32,
}
impl Ord for BusRequest {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        Reverse(self.prio).cmp(&Reverse(other.prio))
    }
}
impl PartialOrd for BusRequest {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Default)]
pub struct TokenBusScheduler {
    pub token_owner: Option<u8>,
    pub wait_queue: BinaryHeap<BusRequest>,
    pub loss_counter: u32,
    pub total_cycles: u64,
    pub hold_count: u32,
    pub latency_hist: LatencyHistogram,
}

impl TokenBusScheduler {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn tick(&mut self) {
        self.total_cycles +=1;
    }
    pub fn recv_pkt(&mut self, src_node_id:u8, priority:u8, sig:u8, seq_check:u32) {
        match sig {
            0 => {
                self.wait_queue.push(BusRequest {
                    node_id: src_node_id,
                    prio: priority,
                    seq: seq_check
                });
            }
            1 => {}
            2 => {
                self.hold_count +=1;
            }
            3 => {
                self.token_owner = None;
                self.dispatch_next();
            }
            _ => {}
        }
    }
    fn dispatch_next(&mut self) {
        if let Some(req) = self.wait_queue.pop() {
            self.token_owner = Some(req.node_id);
        }
    }
}
