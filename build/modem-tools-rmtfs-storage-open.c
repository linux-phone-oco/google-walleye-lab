/*
 * One open of rmtfs's own storage.c, as build/modem-tools.nix patches it (modem-tools-rmtfs-fsg-oem.patch) and as
 * modem-up runs it (`rmtfs -r -o DIR`: read-only, each open a copy in memory):
 *
 *   rmtfs-storage-open DIR PATH BYTES
 *
 * storage_open(PATH) is asked the way rmtfs asks it on a modem's open request (rmtfs.c rmtfs_open). Refused, the
 * program ends 1 and storage.c's own line is on stderr. Opened, the first BYTES bytes of what the modem would read
 * go to stdout (in sectors, as rmtfs_iovec reads), then one sector is written at 0, as a modem's write would be:
 * with -r it must stay in memory, and tools/walleye-rmtfs-fsg-oem reads the file again to see that it did.
 *
 * Why a program of its own (item walleye-modem-image-fsg-oem-timed): the built rmtfs cannot be asked on the lab
 * host - it binds QRTR port 14, which the kernel gives only with CAP_NET_ADMIN (net/qrtr/af_qrtr.c
 * qrtr_port_assign) - so the table is asked through the same source file, built by the same compiler.
 * It only passes the question on: which names, which bytes and what counts as good are the Rust tool's.
 *
 * C, not Rust: it links rmtfs's C source.
 */
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/types.h>
#include <unistd.h>
#include "rmtfs.h"

int main(int argc, char **argv)
{
	static char slot_suffix[SLOT_SUFFIX_LEN]; /* rmtfs.c: empty unless -S names a slot, which modem-up does not */
	static char sector[SECTOR_SIZE];
	struct rmtfd *opened;
	long left;
	char *end;

	if (argc != 4) {
		fprintf(stderr, "usage: rmtfs-storage-open DIR PATH BYTES\n");
		return 2;
	}
	left = strtol(argv[3], &end, 10);
	if (*end || left < 0) {
		fprintf(stderr, "rmtfs-storage-open: BYTES is not a count: %s\n", argv[3]);
		return 2;
	}
	storage_init(argv[1], true, false);
	opened = storage_open(1, argv[2], slot_suffix);
	if (!opened)
		return 1;
	for (off_t at = 0; left > 0; at += SECTOR_SIZE, left -= SECTOR_SIZE) {
		size_t n = left < SECTOR_SIZE ? (size_t)left : SECTOR_SIZE;

		storage_pread(opened, sector, SECTOR_SIZE, at);
		if (fwrite(sector, 1, n, stdout) != n)
			return 3;
	}
	if (fflush(stdout))
		return 3;
	memset(sector, 0xa5, sizeof(sector));
	if (storage_pwrite(opened, sector, sizeof(sector), 0) != (ssize_t)sizeof(sector))
		return 4;
	storage_exit();
	return 0;
}
