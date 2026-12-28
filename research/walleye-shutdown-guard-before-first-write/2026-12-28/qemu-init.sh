#!/bin/busybox sh
# /init of the QEMU check, ARMED=0 or 1 from the kernel command line. The background line plays the
# lab's shutdown guard: after 20 s it writes sysrq s, then b. It is run, on the host, as:
#   initramfs (cpio newc, gzip): this file as /init, an arm64 static busybox as /bin/busybox, the .ko as
#   /lpoco_hang_shutdown.ko, empty /proc and /dev
#   qemu-system-aarch64 (build/qemu.nix) -M virt -cpu cortex-a57 -smp 2 -m 1024 -display none -serial stdio \
#     -monitor none -nic none -no-reboot -kernel .../kernel/026386a16a95/Image.gz -initrd INITRD \
#     -append "console=ttyAMA0 quiet ARMED=1 printk.time=1"
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t devtmpfs dev /dev
/bin/busybox insmod /lpoco_hang_shutdown.ko armed="$ARMED"
(/bin/busybox sleep 20; echo s >/proc/sysrq-trigger; /bin/busybox sleep 1; echo b >/proc/sysrq-trigger) &
/bin/busybox reboot -f
/bin/busybox sleep 60
