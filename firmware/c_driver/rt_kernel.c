#include "shared_bus.h"
#define MAX_TASKS 8
typedef void (*TaskFn)(void);
static TaskFn task_list[MAX_TASKS] = {0};

void rt_task_register(int idx, TaskFn fn)
{
    if(idx >=0 && idx < MAX_TASKS) {
        task_list[idx] = fn;
    }
}

void rt_tick_isr(void)
{
    for(int i=0; i<MAX_TASKS; i++) {
        if(task_list[i]) task_list[i]();
    }
}
