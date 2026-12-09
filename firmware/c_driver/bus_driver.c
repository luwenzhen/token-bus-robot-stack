#include "shared_bus.h"
volatile uint32_t token_bus_token = 0;

extern uint32_t bus_token_atomic_load(volatile uint32_t *addr);
extern int bus_token_atomic_try_acquire(volatile uint32_t *addr, uint32_t val);
extern void bus_dmb(void);

static BusPkt tx_buf;

int bus_pkt_send(const BusPkt *pkt)
{
    bus_dmb();
    tx_buf = *pkt;
    return 0;
}

int bus_call(uint8_t node, uint8_t prio)
{
    BusPkt pkt = {
        .src_node_id = node,
        .sig = BUS_CALL,
        .priority = prio,
        .seq_check = 0xAA0001
    };
    return bus_pkt_send(&pkt);
}

int bus_cancel(uint8_t node)
{
    BusPkt pkt = {
        .src_node_id = node,
        .sig = BUS_CANCEL
    };
    return bus_pkt_send(&pkt);
}

int bus_hold(void)
{
    BusPkt pkt = {.sig = BUS_HOLD};
    return bus_pkt_send(&pkt);
}

int bus_release(void)
{
    BusPkt pkt = {.sig = BUS_RELEASE};
    return bus_pkt_send(&pkt);
}
