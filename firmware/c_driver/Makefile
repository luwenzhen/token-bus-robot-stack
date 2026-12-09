CC = arm-linux-gnueabihf-gcc
AS = arm-linux-gnueabihf-as
LD = arm-linux-gnueabihf-ld
CFLAGS = -O2 -mcpu=cortex-a7 -Wall -I.

OBJS = bus_driver.o hw_mode.o rt_kernel.o servo_driver.o irq_handler.o ../asm/bus_atomic.o

all: firmware.elf

firmware.elf: $(OBJS)
 $(LD) $(OBJS) -o $@

%.o: %.c
 $(CC) $(CFLAGS) -c $< -o $@

../asm/bus_atomic.o: ../asm/bus_atomic.S
 $(AS) $< -o $@

clean:
 rm -f *.o *.elf
