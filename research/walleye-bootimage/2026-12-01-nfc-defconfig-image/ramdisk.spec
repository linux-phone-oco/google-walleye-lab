# The NFC defconfig image's ramdisk (item walleye-parts-into-topics, the NFC part): the nfc image's files (init, busybox, walleye-nfc-up, udhcpd.conf, each equal to the control's)
# with the tag's five NFC modules, their depmod files and modules.list (the init insmods it, in dependency order, before the gadget).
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
dir /lib/modules/7.3.0-00012-g551243abf00a 755 0 0
dir /lib/modules/7.3.0-00012-g551243abf00a/kernel 755 0 0
dir /lib/modules/7.3.0-00012-g551243abf00a/kernel/drivers 755 0 0
dir /lib/modules/7.3.0-00012-g551243abf00a/kernel/drivers/nfc 755 0 0
dir /lib/modules/7.3.0-00012-g551243abf00a/kernel/drivers/nfc/nxp-nci 755 0 0
dir /lib/modules/7.3.0-00012-g551243abf00a/kernel/net 755 0 0
dir /lib/modules/7.3.0-00012-g551243abf00a/kernel/net/nfc 755 0 0
dir /lib/modules/7.3.0-00012-g551243abf00a/kernel/net/nfc/nci 755 0 0
dir /lib/modules/7.3.0-00012-g551243abf00a/kernel/net/rfkill 755 0 0
file /lib/modules/7.3.0-00012-g551243abf00a/kernel/drivers/nfc/nxp-nci/nxp-nci_i2c.ko lib/modules/7.3.0-00012-g551243abf00a/kernel/drivers/nfc/nxp-nci/nxp-nci_i2c.ko 644 0 0
file /lib/modules/7.3.0-00012-g551243abf00a/kernel/drivers/nfc/nxp-nci/nxp-nci.ko lib/modules/7.3.0-00012-g551243abf00a/kernel/drivers/nfc/nxp-nci/nxp-nci.ko 644 0 0
file /lib/modules/7.3.0-00012-g551243abf00a/kernel/net/nfc/nci/nci.ko lib/modules/7.3.0-00012-g551243abf00a/kernel/net/nfc/nci/nci.ko 644 0 0
file /lib/modules/7.3.0-00012-g551243abf00a/kernel/net/nfc/nfc.ko lib/modules/7.3.0-00012-g551243abf00a/kernel/net/nfc/nfc.ko 644 0 0
file /lib/modules/7.3.0-00012-g551243abf00a/kernel/net/rfkill/rfkill.ko lib/modules/7.3.0-00012-g551243abf00a/kernel/net/rfkill/rfkill.ko 644 0 0
file /lib/modules/7.3.0-00012-g551243abf00a/modules.alias.bin lib/modules/7.3.0-00012-g551243abf00a/modules.alias.bin 644 0 0
file /lib/modules/7.3.0-00012-g551243abf00a/modules.alias lib/modules/7.3.0-00012-g551243abf00a/modules.alias 644 0 0
file /lib/modules/7.3.0-00012-g551243abf00a/modules.builtin.alias.bin lib/modules/7.3.0-00012-g551243abf00a/modules.builtin.alias.bin 644 0 0
file /lib/modules/7.3.0-00012-g551243abf00a/modules.builtin.bin lib/modules/7.3.0-00012-g551243abf00a/modules.builtin.bin 644 0 0
file /lib/modules/7.3.0-00012-g551243abf00a/modules.builtin lib/modules/7.3.0-00012-g551243abf00a/modules.builtin 644 0 0
file /lib/modules/7.3.0-00012-g551243abf00a/modules.dep.bin lib/modules/7.3.0-00012-g551243abf00a/modules.dep.bin 644 0 0
file /lib/modules/7.3.0-00012-g551243abf00a/modules.dep lib/modules/7.3.0-00012-g551243abf00a/modules.dep 644 0 0
file /lib/modules/7.3.0-00012-g551243abf00a/modules.devname lib/modules/7.3.0-00012-g551243abf00a/modules.devname 644 0 0
file /lib/modules/7.3.0-00012-g551243abf00a/modules.order lib/modules/7.3.0-00012-g551243abf00a/modules.order 644 0 0
file /lib/modules/7.3.0-00012-g551243abf00a/modules.softdep lib/modules/7.3.0-00012-g551243abf00a/modules.softdep 644 0 0
file /lib/modules/7.3.0-00012-g551243abf00a/modules.symbols.bin lib/modules/7.3.0-00012-g551243abf00a/modules.symbols.bin 644 0 0
file /lib/modules/7.3.0-00012-g551243abf00a/modules.symbols lib/modules/7.3.0-00012-g551243abf00a/modules.symbols 644 0 0
file /lib/modules/7.3.0-00012-g551243abf00a/modules.weakdep lib/modules/7.3.0-00012-g551243abf00a/modules.weakdep 644 0 0
