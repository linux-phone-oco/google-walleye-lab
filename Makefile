# Thin entry point: this device's base is kept by tad; the standing tables follow grenudi/ideal-knowledge-base.
SHELL := /bin/bash
TAD ?= tad

LAND_BASE ?= origin/main

.PHONY: setup check canon verify land-regen land-check
land-check:       ## what land runs before it pushes: every image the change declares is named by a run and has its SHA256SUMS line (tools/walleye-images-complete; the lines only where ~/Projects/walleye-build is); each image the change touches is rebuilt from its recipe on the lab (nix sandbox) with the pinned lpoco-bringup and must equal its declared sha256; the slot fall-back's plan and the promote's put-back plan are dry-run anew with the pinned image-install, each held to this tree's device.toml, and must read as reviewed and as kept (procedures/steps, bin way-back-dry-runs; no phone); the pinned image-install still makes the reviewed first write (tools/walleye-proven-image --reviewed-write)
	@cargo run --locked -q --manifest-path tools/walleye-cmdline-budget/Cargo.toml
	@mkdir -p tools/walleye-images-complete/target && git show $(LAND_BASE):device.toml >tools/walleye-images-complete/target/landed-device.toml
	@cargo run --locked -q --manifest-path tools/walleye-images-complete/Cargo.toml -- --unchanged-in tools/walleye-images-complete/target/landed-device.toml $(addprefix --images-dir ,$(wildcard $(HOME)/Projects/walleye-build))
	@B=$$(sh bin/install-bringup.sh) && "$$B" image ensure --rebuild --changed-since $(LAND_BASE)
	@cargo run --locked -q --manifest-path procedures/steps/Cargo.toml --bin way-back-dry-runs || [ $$? = 2 ]
	@cargo run --locked -q --manifest-path tools/walleye-proven-image/Cargo.toml -- --reviewed-write --lab .
setup:            ## install tad and ikb from their pinned releases (checksums checked)
	./bin/install-tad.sh
	$(TAD) engine
	sh bin/install-ikb.sh
check:            ## every row and every rule across tables (tables.toml)
	$(TAD) check
canon:            ## rewrite the data in canonical form
	$(TAD) canon
land-regen: canon  ## what land runs after rebasing a branch onto a moved main (lab-machine bin/land, PR 79)
	ikb compose
verify: check     ## what CI runs: data is valid and canonical
	ikb compose --check
	@before="$$(find data -type f -print0 2>/dev/null | sort -z | xargs -0 sha256sum 2>/dev/null)"; \
	$(TAD) canon; \
	after="$$(find data -type f -print0 | sort -z | xargs -0 sha256sum)"; \
	if [ "$$before" != "$$after" ]; then \
	  echo "data/ was not canonical and has been rewritten. Review and commit:"; \
	  diff <(echo "$$before") <(echo "$$after") || true; exit 1; \
	fi; echo "verify: data canonical"

# Tracked text holds only stand-ins for hardware addresses, private network addresses and IMEI numbers: lab-tools'
# text-tidy at its pinned release. `make mask` puts them in, with this lab machine's own map
# (one map for the machine's labs: the same value has one stand-in in all of them).
TIDY_TAG := text-tidy-v0.1.0
TIDY := $(HOME)/.cache/text-tidy/$(TIDY_TAG)
TIDY_MAP ?= $(HOME)/.config/devlab/xiaomi-surya/stand-ins.txt
.PHONY: tidy mask gather-mask-hook
$(TIDY)/bin/text-tidy:
	cargo install --locked -q --git https://github.com/linux-phone-oco/lab-tools --tag $(TIDY_TAG) --root $(TIDY) text-tidy
tidy: $(TIDY)/bin/text-tidy
	$< check
# Only what differs from origin/main (changed, or new) is masked: a file the branch does not touch keeps what it holds,
# a name in a tool among it. New files are put in git's index first, so that they are seen.
# A map that the older tool wrote empty is refused, by --new-map too: delete it first.
mask: $(TIDY)/bin/text-tidy
	@set -e; git add -N .; base=$$(git merge-base origin/main HEAD); own=$$(git -c core.quotePath=false diff --name-only $$base); \
	rc=0; $< mask --map $(TIDY_MAP) || rc=$$?; \
	git -c core.quotePath=false diff --name-only $$base | grep -vxF -e "$$own" | xargs -r -d '\n' git checkout -q $$base --; \
	test $$rc -le 1; $< check; \
	echo "make mask: files that still hold a name of the map, left on purpose: $$(awk -F'\t' '$$1=="name"{print $$2}' $(TIDY_MAP) | git grep -liwF -f - | wc -l)"; \
	echo "make mask: only files that differ from origin/main are changed - read the diff (git diff) before you commit"
verify: tidy

# `gather --land` files a report as the phone wrote it. In the gathering's own clone a pre-commit hook puts the stand-ins
# in before anything is committed or pushed, and a commit that cannot be masked is not made. Until lab-tools' gather
# masks for itself; installed once on the lab machine, again if that clone is made anew.
GATHER_CLONE ?= $(HOME)/.local/state/devlab/google-walleye/places/google-walleye-lab
gather-mask-hook:
	printf '#!/bin/sh\nmake -s mask && git add -A\n' >$(GATHER_CLONE)/.git/hooks/pre-commit
	chmod 755 $(GATHER_CLONE)/.git/hooks/pre-commit
