# The HTC radio shared memory item: what stock does (a specification, no code)

Written by a read-only researcher from the stock kernel's `drivers/htc_radio/htc_radio_smem.c` and `.h`, its Kconfig,
binding text, `msm_smem.c` and `msm8998-htc-common.dtsi` (branch android-msm-wahoo-4.4-android11; source
htc-radio-smem-wahoo). The driver on `topic/htc-radio-smem` was written from this page by a session that did not
open those files.

## The item

| Fact | Value |
|---|---|
| Item | vendor item 0 of the shared memory, number 134 (counted from the stock list; its build id item lands on 137, the number mainline's socinfo uses) |
| Host | any: the common (global) partition on SMEM version 12, the global heap on version 11; uncached |
| Size | 2048 bytes |

## Layout (integers little-endian 32-bit as the modem reads them; byte arrays as they are)

| Offset | Size | Field | From /chosen/radio |
|---|---|---|---|
| 0 | 4 | version | constant 0x20170119 |
| 4 | 4 | size | constant 2048 |
| 8 | 4 | pid | `htc_smem_pid`, one cell |
| 12 | 4 | app run mode | `htc_smem_app_run_mode`, one cell |
| 16 | 16 | rom version | `htc_rom_ver`, first 16 bytes |
| 32 | 48 | sku id | `sku_id`, first 48 bytes |
| 80 | 4 | factory reset | `htc_smem_factory_reset`, one cell |
| 84 | 4 | flag | `htc_smem_radio_dbg_flag`, one cell |
| 88 | 1960 | reserved | zero |

## Behaviour

- A platform driver on the compatible `htc,htc_radio_smem` (an empty node under soc), built in, at device-initcall
  level; SMEM is there earlier. Stock starts the modem later from userspace, so the item is written first (inferred
  from the initcall order; the stock modem start path was not read).
- It allocates or finds the item, zeroes all of it on every probe, and fills it when /chosen/radio is there; with
  no /chosen/radio the item stays allocated and all zero.
- Each cell is read as one big-endian device tree cell and stored little-endian. Stock ignores a failed property
  read and would then store what its variables last held (a defect: all six properties are present on this phone).
  Our driver stores zero for a property that is not there, and writes nothing without /chosen/radio.
- No other effect: no sysfs, no other item. The file gives the values no meaning.

## Mainline (v7.3, read in the local tree)

`qcom_smem_alloc(QCOM_SMEM_HOST_ANY, 134, 2048)` lands the item where stock puts it; allocating for the modem host
would put it in the apps-modem private partition instead. Every mainline writer (smsm.c, smp2p.c, qcom_glink_smem.c,
ipa_mem.c) allocates, accepts -EEXIST, gets the item and checks its size; `-EPROBE_DEFER` comes back from the
allocation until SMEM has probed. `qcom_q6v5_mss` does not start the modem by itself, so a built-in driver writes
first; items are never freed, so it stays through modem restarts.

## Prior art

None found: GitHub code search finds `htc_radio_smem` only in vendor kernel copies; the msm8998-mainline and
sdm845-mainline forks' default branches have nothing; no report of a Pixel 2, Pixel 2 XL or HTC U11 modem in
factory-test on mainline. NOT SEARCHED: lore.kernel.org, the postmarketOS wiki and pmaports (a bot check and empty
answers stood in the way).

## Not known yet

Whether the modem leaves factory-test once the item is written; whether it reads the item from the global partition;
which SMEM version the bootloader sets; whether item 134 already exists on our boots (then it is reused when its
size is 2048); the meaning of pid, run mode, flag and factory reset.
