#include "shared_bus.h"
void gpio_net_switch_isr(void)
{
    uint8 pin_val = 1;
    if(pin_val == 0) {
        hw_set_network_off();
    }
}
