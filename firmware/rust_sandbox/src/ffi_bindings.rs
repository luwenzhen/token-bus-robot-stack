extern "C" {
    pub fn hw_is_network_enabled() -> bool;
    pub fn bus_pkt_send(pkt: *const u8) -> i32;
}
