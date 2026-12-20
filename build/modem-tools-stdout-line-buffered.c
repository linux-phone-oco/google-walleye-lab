/*
 * Linked into every daemon of build/modem-tools.nix (rmtfs, qrtr-ns, tqftpserv, diag-router): stdout is line-buffered
 * before main runs, so a log file holds each line when it is printed.
 *
 * Why (research modem-diag-packet-read, 3): musl writes a file's first stdout line at once and block-buffers the
 * rest, so /tmp/diag-router.log and /tmp/tqftpserv.log of run modem-boot-20261220-142459 ended mid-line. musl's
 * setvbuf marks the stream as set by the program (F_SVB), and its first write then leaves the line mode alone
 * (musl src/stdio/setvbuf.c, src/stdio/__stdout_write.c).
 *
 * The proof on the built file itself (tools/walleye-modem-logs-whole): with WALLEYE_STDOUT_PROBE=line-buffered the
 * program prints two lines here, says "ready" past stdio and waits, never reaching main - both lines are in the
 * file while it runs. With WALLEYE_STDOUT_PROBE=libc-default it prints them without the setvbuf: the second is not
 * in the file, the fault as it was. Any other value, an empty one too, is no probe; modem-up never sets the variable.
 *
 * C, not Rust: it has to run inside the C daemons before their main (the item allowed a small C patch).
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

#define PROBE "WALLEYE_STDOUT_PROBE"
#define READY "stdout-probe: ready\n"

__attribute__((constructor)) static void stdout_line_buffered(void)
{
	const char *probe = getenv(PROBE);
	int libc_default = probe && !strcmp(probe, "libc-default");

	if (!libc_default)
		setvbuf(stdout, NULL, _IOLBF, 0);
	if (!libc_default && !(probe && !strcmp(probe, "line-buffered")))
		return;
	printf("stdout-probe: line 1\n");
	printf("stdout-probe: line 2\n");
	if (write(STDOUT_FILENO, READY, sizeof(READY) - 1) < 0)
		_exit(1);
	for (;;)
		pause();
}
