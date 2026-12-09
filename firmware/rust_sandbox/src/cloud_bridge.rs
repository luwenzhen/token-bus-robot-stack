use crate::bus_scheduler::TokenBusScheduler;
use crate::ffi_bindings::hw_is_network_enabled;
use crate::proto::robot_bridge::{RobotTelemetry, JointState};
use prost::Message;
use tokio::net::TcpStream;

pub struct CloudSink {
    robot_sn: u32,
}
impl CloudSink {
    pub fn new(sn: u32) -> Self {
        Self { robot_sn: sn }
    }
    pub async fn report_metrics(&self, sched: &TokenBusScheduler) -> Result<(), ()> {
        if !hw_is_network_enabled() {
            return Err(());
        }
        let tel = RobotTelemetry {
            robot_sn: self.robot_sn,
            total_token_cycle: sched.total_cycles,
            hold_event_cnt: sched.hold_count,
            lost_pkt_cnt: sched.loss_counter,
            latency_histogram_bucket: sched.latency_hist.get_buckets().to_vec(),
            hardware_online_enable: true,
            joints: Vec::new(),
        };
        let buf = tel.encode_to_vec();
        if let Ok(mut stream) = TcpStream::connect("127.0.0.1:9000").await {
            let _ = stream.write_all(&buf).await;
        }
        Ok(())
    }
}
