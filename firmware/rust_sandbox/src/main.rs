mod ffi_bindings;
mod bus_scheduler;
mod cloud_bridge;
mod command_parser;
mod secure_storage;
mod latency_histogram;
mod proto;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum BusError {
    #[error("hardware offline, cloud upload rejected")]
    HardwareOffline,
    #[error("bus packet checksum fail")]
    ChecksumFail,
}

fn main() -> Result<(), BusError> {
    println!("Token bus sandbox start");
    let mut scheduler = bus_scheduler::TokenBusScheduler::new();
    let bridge = cloud_bridge::CloudSink::new(10001);
    loop {
        scheduler.tick();
        if ffi_bindings::hw_is_network_enabled() {
            let _ = futures::executor::block_on(bridge.report_metrics(&scheduler));
        }
    }
}
