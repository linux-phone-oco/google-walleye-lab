# The kernel's own print formats the glass read parses

Read 2026-12-23 in `~/Projects/linux-phone-oco/linux` at `int/walleye/ufs-off-panel-series/v7.3/4` (d883f0113d09) with
`git show` and `git grep`, nothing checked out. Over `drm_debugfs_crc.c`, `drivers/gpu/drm/msm`, `drivers/video/fbdev/core`,
`drm_fb_helper.c` and `drm_atomic.c` the tag equals v7.3, so these are stock v7.3 texts. NOTHING here was printed by the phone:
procedures/steps/src/glass_read.rs reads these formats, procedures/steps/src/glass_fake.rs writes them, and the keeper's first
run (item walleye-glass-read-known-case) keeps the phone's own text.

## debugfs names

- `drm_debugfs.c:840` `kasprintf(GFP_KERNEL, "crtc-%d", crtc->index)`; `:864` `"encoder-%d", encoder->index` - a hyphen, the
  index, not the object id. The item's note said `encoderK`.
- `drm_debugfs_crc.c:376-380`: `crtc-M/crc/control` (0644) and `crtc-M/crc/data` (0444).
- `dpu_encoder.c:2523`: `encoder-K/status` (0600).

## CRC

- `control` takes one source name (`drm_debugfs_crc.c:144-158`); DPU accepts `none`, `auto`, `lm`, `encoder`
  (`dpu_crtc.c:68-77`); `auto` is the layer mixer. `layer_mixer` is refused (the earlier source row dpu-crc-and-te-v7-3 named it).
  DPU has no `get_crc_sources`, so reading `control` prints nothing. The source a CRTC starts with is `auto` (`drm_crtc.c:143`).
- A `data` line (`drm_debugfs_crc.c:330-337`): `sprintf(buf, "0x%08x", entry->frame)` or `"XXXXXXXXXX"`, then per value
  `" 0x%08x"`, then `"\n"`; each read returns one record whose last byte is a NUL (`LINE_LEN`, `:282`).
- `open` of `data` (`:209-246`): `-EIO` when the CRTC is not active, `-EINVAL` for a source with no values, `-EBUSY` for a second
  reader; it turns the capture on. `read` blocks until a line exists. `release` turns the capture off (`:269`).
- DPU (`dpu_crtc.c`): one value per layer mixer (`:91-92`); the capture holds a vblank reference (`:159-166`); the first two
  frames are skipped (`:257`); a line is added from the vblank callback with the vblank count as its frame (`:226-227`, `:650`);
  no line when the MISR is not ready (`dpu_hw_util.c:526-530`). Inferred, not read: on a command-mode panel a vblank with no
  new frame may add no line.

## The encoder's status (`dpu_encoder.c:2504-2511`)

    seq_printf(s, "intf:%d  wb:%d  vsync:%8d     underrun:%8d    frame_done_cnt:%d", ...);
    seq_printf(s, "mode: %s\n", dpu_encoder_helper_get_intf_type(phys->intf_mode));

One line per physical encoder, nothing between the two prints; `frame_done_cnt` is the frame-done TIMEOUT count
(`frame_done_timeout_cnt`); the mode words are `INTF_MODE_VIDEO`, `INTF_MODE_CMD`, `INTF_MODE_WB_BLOCK`, `INTF_MODE_WB_LINE`,
`INTF_MODE_UNKNOWN` (`:413-426`). In command mode the vsync count rises in the read-pointer (tearing-effect) interrupt
(`dpu_encoder_phys_cmd.c:114-122`, `dpu_encoder.c:1475`), on the master only; the interrupt is held while the encoder's own
interrupts are on or a vblank reference is held (`dpu_encoder_phys_cmd.c:277-318`). After a logged pingpong timeout the
callback is unregistered (`:203-204`). Whether MSM8998 uses the INTF's TE or the pingpong's read pointer: not known yet.

## Kernel log

- `dsi_host.c:1575` `pr_err_ratelimited("%s: status=%x\n", __func__, status)`: `dsi_err_worker: status=HEX`.
- DPU prints NO underrun line: `dpu_encoder_underrun_callback` (`dpu_encoder.c:1491-1507`) only counts (the status file).
- `dpu_encoder.c:2730` `DPU_ERROR_ENC_RATELIMITED(dpu_enc, "frame done timeout\n")`:
  `[drm:dpu_encoder_frame_done_timeout:2730] [dpu error]encN frame done timeout`.
- `dpu_encoder_phys_cmd.c:196` `DRM_ERROR("id:%d pp:%d kickoff timeout %d cnt %d koff_cnt %d\n", ...)`.
- `DPU_ERROR` is `pr_err("[dpu error]" fmt)` (`dpu_kms.h:43-44`).

## Blank and the DRM state

- `fbsysfs.c:272-285`, `fbmem.c:407-412`, `drm_fb_helper.c:194-211`: 4 written to `fb0/blank` is DPMS off, 0 is DPMS on;
  `drm_fb_helper_blank` returns 0 whatever happened, so the CRTC's `active` in the state is what shows it took.
- `drm_atomic.c:545-556`: `crtc[%u]: %s`, then tab-indented `enable=%d`, `active=%d`, `connector_mask=%x`, `encoder_mask=%x`;
  `:1429-1430`: `connector[%u]: %s`, `crtc=%s` (`(null)` when not routed). The CRTC's name is its debugfs folder (`drm_crtc.c:288`).
  A phone printed this text: procedures/steps/fixtures/drm-state-display-defconfig-run-20261130-195140.txt (its pty made each tab 8 spaces).

## When the encoder counts at all (the review's finding, read in the same tag)

- CRTC off: `dpu_encoder_phys_cmd_disable` turns the tearcheck off (`dpu_encoder_phys_cmd.c:543-566`) and
  `dpu_encoder_phys_cmd_irq_disable` unregisters the underrun, read-pointer and pingpong callbacks (`:327-340`). So after
  `echo 4 > fb0/blank` nothing counts the panel's TE: the status file's vsync stands still whatever the panel does.
- CRTC on, idle: msm8998 has idle power collapse (`catalog/dpu_3_0_msm8998.h:15` `.has_idle_pc = true`); on
  `DPU_ENC_RC_EVENT_ENTER_IDLE` the encoder's interrupts are disabled (`dpu_encoder.c:1057-1083`). Only a vblank reference
  keeps the read-pointer interrupt: the open CRC capture takes one (`dpu_crtc.c:159-166`).
- So the TE rate is counted only lit, during an open capture. The decision's known case - "blanked gives 30 or none against
  60 lit" - cannot be answered by blanking through fbdev: blanked always reads a standing counter. The glass read shows that
  reading as "not known yet" and the raw counter beside it (`vsync_counter_moved`).

## The rehearsal's output

`rehearsal-display-image-readings.txt` beside this file: the side-by-side the rehearsal kept for its fake display image
(run 2026-12-23, 25 of 25 steps passed; fake text, no phone).
