#include "shared_bus.h"
static volatile uint8 g_hw_net_en = 1;

bool hw_is_network_enabled(void)
{
    return (g_hw_net_en != 0);
}

void hw_set_network_off(void)
{
    g_hw_net_en = 0;
}
