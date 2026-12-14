NAME := custom_fan_speed
KDIR := /lib/modules/$(shell uname -r)/build

obj-m += $(NAME).o

.PHONY: default

default: compile_commands.json $(NAME).ko
	-sudo rmmod $(NAME)
	sudo insmod ./$(NAME).ko

$(NAME).ko: $(NAME).c
	$(MAKE) -C $(KDIR) M=$(CURDIR) modules

compile_commands.json:
	$(MAKE) -C $(KDIR) M=$(CURDIR) compile_commands.json
