# The touch image's ramdisk (item walleye-touch-image): the nfc image's files (init, busybox, walleye-nfc-up, udhcpd.conf, each equal to the control's)
# with the tag's two RMI4 modules (rmi_core, rmi_i2c), their depmod files and modules.list (the init insmods it, in dependency order, before the gadget). Parents before children (research walleye-nfc-ramdisk-spec-folder-order).
dir /bin 755 0 0
dir /sbin 755 0 0
dir /etc 755 0 0
dir /dev 755 0 0
dir /proc 755 0 0
dir /sys 755 0 0
dir /tmp 1777 0 0
dir /run 755 0 0
nod /dev/console 600 0 0 c 5 1
nod /dev/null 666 0 0 c 1 3
file /bin/busybox bin/busybox 755 0 0
slink /bin/sh busybox 777 0 0
file /bin/walleye-nfc-up bin/walleye-nfc-up 755 0 0
file /init init 755 0 0
file /etc/udhcpd.conf etc/udhcpd.conf 644 0 0
file /modules.list modules.list 644 0 0
dir /lib 755 0 0
dir /lib/modules 755 0 0
dir /lib/modules/7.3.0-00013-g68069613c5c7 755 0 0
dir /lib/modules/7.3.0-00013-g68069613c5c7/kernel 755 0 0
dir /lib/modules/7.3.0-00013-g68069613c5c7/kernel/drivers 755 0 0
dir /lib/modules/7.3.0-00013-g68069613c5c7/kernel/drivers/input 755 0 0
dir /lib/modules/7.3.0-00013-g68069613c5c7/kernel/drivers/input/rmi4 755 0 0
file /lib/modules/7.3.0-00013-g68069613c5c7/kernel/drivers/input/rmi4/rmi_i2c.ko lib/modules/7.3.0-00013-g68069613c5c7/kernel/drivers/input/rmi4/rmi_i2c.ko 644 0 0
file /lib/modules/7.3.0-00013-g68069613c5c7/kernel/drivers/input/rmi4/rmi_core.ko lib/modules/7.3.0-00013-g68069613c5c7/kernel/drivers/input/rmi4/rmi_core.ko 644 0 0
file /lib/modules/7.3.0-00013-g68069613c5c7/modules.alias lib/modules/7.3.0-00013-g68069613c5c7/modules.alias 644 0 0
file /lib/modules/7.3.0-00013-g68069613c5c7/modules.alias.bin lib/modules/7.3.0-00013-g68069613c5c7/modules.alias.bin 644 0 0
file /lib/modules/7.3.0-00013-g68069613c5c7/modules.builtin lib/modules/7.3.0-00013-g68069613c5c7/modules.builtin 644 0 0
file /lib/modules/7.3.0-00013-g68069613c5c7/modules.builtin.alias.bin lib/modules/7.3.0-00013-g68069613c5c7/modules.builtin.alias.bin 644 0 0
file /lib/modules/7.3.0-00013-g68069613c5c7/modules.builtin.bin lib/modules/7.3.0-00013-g68069613c5c7/modules.builtin.bin 644 0 0
file /lib/modules/7.3.0-00013-g68069613c5c7/modules.dep lib/modules/7.3.0-00013-g68069613c5c7/modules.dep 644 0 0
file /lib/modules/7.3.0-00013-g68069613c5c7/modules.dep.bin lib/modules/7.3.0-00013-g68069613c5c7/modules.dep.bin 644 0 0
file /lib/modules/7.3.0-00013-g68069613c5c7/modules.devname lib/modules/7.3.0-00013-g68069613c5c7/modules.devname 644 0 0
file /lib/modules/7.3.0-00013-g68069613c5c7/modules.order lib/modules/7.3.0-00013-g68069613c5c7/modules.order 644 0 0
file /lib/modules/7.3.0-00013-g68069613c5c7/modules.softdep lib/modules/7.3.0-00013-g68069613c5c7/modules.softdep 644 0 0
file /lib/modules/7.3.0-00013-g68069613c5c7/modules.symbols lib/modules/7.3.0-00013-g68069613c5c7/modules.symbols 644 0 0
file /lib/modules/7.3.0-00013-g68069613c5c7/modules.symbols.bin lib/modules/7.3.0-00013-g68069613c5c7/modules.symbols.bin 644 0 0
file /lib/modules/7.3.0-00013-g68069613c5c7/modules.weakdep lib/modules/7.3.0-00013-g68069613c5c7/modules.weakdep 644 0 0
