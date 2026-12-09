#ifndef SHARED_BUS_H
#define SHARED_BUS_H
#include <stdint.h>

typedef enum {
    BUS_CALL,
    BUS_CANCEL,
    BUS_HOLD,
    BUS_RELEASE,
    BUS_DATA_PAYLOAD
} BusSignalType;

typedef struct {
    uint8_t src_node_id;
    uint8_t dst_node_id;
    uint8_t priority;
    BusSignalType sig;
    uint16_t payload_len;
    uint8_t payload[64];
    uint32_t seq_check;
} BusPkt;

extern volatile uint32_t token_bus_token;

uint32_t bus_token_atomic_load(volatile uint32_t *addr);
int bus_token_atomic_try_acquire(volatile uint32_t *addr, uint32_t val);
void bus_dmb(void);
void bus_dsb(void);

int bus_pkt_send(const BusPkt *pkt);
int bus_call(uint8_t node, uint8_t prio);
int bus_cancel(uint8_t node);
int bus_hold(void);
int bus_release(void);

bool hw_is_network_enabled(void);
void hw_set_network_off(void);
#endif
