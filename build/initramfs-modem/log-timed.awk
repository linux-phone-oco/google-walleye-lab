# log-timed.awk: each line of a daemon's output gets the kernel's time in front, so the four logs line up with dmesg (item walleye-modem-image-fsg-oem-timed, decision 2026-12-22-walleye-modem-fsg-oem-and-timed-logs).
#   DAEMON 2>&1 | awk -f /bin/log-timed.awk > /tmp/DAEMON.log      (modem-up; busybox awk)
# The time is /proc/uptime's first number - seconds since boot to 1/100 s (the kernel's boot clock: the monotonic one while the phone never sleeps, as in this ramdisk; fs/proc/uptime.c) -
# read when the line arrives, laid out as dmesg lays its own: "[" the number right-aligned in 12 "] ". Each line is written out at once (fflush), so the file is whole while the daemon runs.
{
	getline up < "/proc/uptime"
	close("/proc/uptime")
	split(up, part, " ")
	printf "[%12s] %s\n", part[1], $0
	fflush()
}
