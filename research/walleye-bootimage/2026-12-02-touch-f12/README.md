# The touch image with RMI4 F12 (2026-12-02, item walleye-touch-topic-enables-rmi4-f12)

Built on the lab; no phone touched.

- topic/walleye-touch rewritten: its defconfig commit now also sets `CONFIG_RMI4_F12=y` (654b75d1c114 -> c326b2bc93ce; the dts commit 1385702a03ec is unchanged; `git range-diff` shows only that one line added). Old tip kept as branch `wip/walleye/touch-before-f12`; both pushed and read back with `git ls-remote`. `make defconfig` on the new tip reads RMI4_CORE=m, RMI4_I2C=m, RMI4_2D_SENSOR=y, RMI4_F12=y.
- tag `int/walleye/ufs-off-touch/v7.3/2` (commit 8d928f690d21, 7.3.0-00013-g8d928f690d21) made by `lpoco bringup kernel assemble ufs-off-touch`, published.
- kernel: build-kernel.sh.txt (as /1's, in the /2 worktree); built .config reads RMI4_CORE=m, RMI4_I2C=m, RMI4_F12=y. Image.gz 98d64b86.
- ramdisk: ramdisk.spec and modules.list (the release name in the module paths changed), rmi_core and rmi_i2c from this build, fresh depmod: 310fe205. dtb unchanged (5f3ac41b; the dts commit is unchanged).
- image `touch-defconfig` 4176b4eb (was de62d24f): swap onto `nfc`, twice equal; `image check` 12 ok; `image ensure --seed --rebuild` equal to the declared sha256. Old image kept in ~/Projects/walleye-build/images-touch-defconfig/prev-de62d24f.
- proof test: tests/host/kernel-touch-f12.sh, seen failing on the /1 image's config ("# CONFIG_RMI4_F12 is not set"), passes on /2's; its selftest runs on the captured /1 lines (tests/fixtures/kernel-text/touch-defconfig-1-rmi4.txt). Other host checks on the new image: dtb-overlay-targets-stubbed (touch-defconfig pass; the old `modem` image fails, not this change), i2c-qup-after-merge pass, image-recipe pass, check-device-toml pass.

## Not known yet

That the image boots and the S3708AR reports touch events (a person's touch is the witness; the old run item is dropped, touch is tested on the composed base, item walleye-touch-composed-guided-run). dtbs_check not run.

Fixture note: tests/fixtures/kernel-text/touch-defconfig-1-rmi4.txt is `grep RMI4` of the built .config of the /1 image (de62d24f), taken from ~/Projects/walleye-build/touch-defconfig/kernel.config before it was replaced; the whole .config was not kept.
