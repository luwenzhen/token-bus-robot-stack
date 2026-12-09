#include "shared_bus.h"
#define MAX_SERVO 12
static uint16_t servo_angle[MAX_SERVO] = {0};

int servo_set_angle(uint8_t id, uint16_t angle)
{
    if(id >= MAX_SERVO) return -1;
    servo_angle[id] = angle;
    return 0;
}
