#!/bin/sh
# walleye's own check: a ramped (64, 256, 1024 MiB) O_DIRECT read of the card's first disk ends while the shell keeps answering every second.
# It passes when the 1024 MiB read finishes and no second passed without the shell running (a heartbeat gap of 3 s or more is silence);
# it fails naming the FIRST SILENT STEP (its size, its exit code, the longest gap) and keeps every step's line in /tmp/ramp.log.
# A step has a deadline of the check's own (60 s; run 35's longest step took 4 s): a read still running past it is killed and the step fails
# as a timeout naming the MiB read so far (rchar of the dd's /proc/PID/io), whether or not the dd dies - the check never waits on it, and
# the reader's own output goes nowhere, so a dd that cannot be killed holds neither the check nor the suite's report (item walleye-ufs-sustained-read-has-a-deadline).
# A step that has ended is never a timeout. The run's two small files (the dd's pid and status) are in a folder of its own beside the log, removed at the end:
# a reader that outlives its run writes nowhere, and no other run's file is read.
# Fails until the cause in research walleye-ufs-silent-under-load-causes-ranked is found and removed (backlog walleye-ufs-silent-ramped-pinned-build).
# Read only. Runs only where the UFS-on image is booted with the author's go: on any other kernel the card is not there and the check shows broken.
# Not run by the builder: queued for the keeper with the matched image's try (LPOCO_HEALTH_LIB, UFS_DISK, UFS_LOG, UFS_STEP_DEADLINE: test stand-ins only; tools/walleye-proven-image/tests/ufs_check.rs).
. "${LPOCO_HEALTH_LIB:-/usr/lib/devlab/health/lib.sh}"
d=${UFS_DISK:-/dev/sda}
log=${UFS_LOG:-/tmp/ramp.log}
deadline=${UFS_STEP_DEADLINE:-60}
case $deadline in '' | *[!0-9]*) check ufs-sustained-read storage-ufs false "UFS_STEP_DEADLINE is '$deadline', not a number of seconds: nothing read"; exit 0 ;; esac
[ -e "$d" ] && { [ -b "$d" ] || [ -n "$UFS_DISK" ]; } || { check ufs-sustained-read storage-ufs false "no $d: the UFS-on image is not what runs"; exit 0; }
run=$(mktemp -d "$(dirname "$log")/ramp.XXXXXX") || { check ufs-sustained-read storage-ufs false "no folder for the run's files beside $log: nothing read"; exit 0; }
now() { read -r up _ < /proc/uptime; echo "${up%.*}"; }
first_silent=""
for mb in 64 256 1024; do
  echo "step $mb MiB start uptime $(now)" >> "$log"
  rm -f "$run/rc" "$run/pid"
  (dd if="$d" of=/dev/null bs=1M count=$mb iflag=direct 2>/dev/null & echo $! > "$run/pid"; wait $!; echo $? > "$run/rc") > /dev/null 2>&1 &
  start=$(now); last=$start; gap=0; rc=""
  while [ ! -s "$run/rc" ]; do
    sleep 1; t=$(now)
    [ $((t - last)) -gt $gap ] && gap=$((t - last))
    last=$t
    if [ $((t - start)) -gt "$deadline" ] && [ ! -s "$run/rc" ]; then
      pid=$(cat "$run/pid" 2>/dev/null)
      mib=$(awk '$1 == "rchar:" { print int($2 / 1048576) }' "/proc/$pid/io" 2>/dev/null)
      [ -z "$pid" ] || kill -9 "$pid" 2>/dev/null
      rc="timeout after $deadline s, ${mib:-not known} MiB read"
      break
    fi
  done
  [ -n "$rc" ] || rc=$(cat "$run/rc")
  echo "step $mb MiB end rc=$rc longest-gap=${gap}s uptime $(now)" >> "$log"
  case $rc in
    0) [ "$gap" -ge 3 ] && first_silent="$mb MiB (dd rc=0, longest gap ${gap} s)" ;;
    timeout*) first_silent="$mb MiB (dd $rc, longest gap ${gap} s)" ;;
    *) first_silent="$mb MiB (dd rc=$rc, longest gap ${gap} s)" ;;
  esac
  [ -z "$first_silent" ] || break
done
mv "$run" "$run.gone" && rm -rf "$run.gone"   # moved first: a reader ending just now finds no folder to write its status into, so nothing is left behind
check ufs-sustained-read storage-ufs "$([ -z "$first_silent" ] && echo true)" "${first_silent:+first silent step $first_silent; }steps in $log"
