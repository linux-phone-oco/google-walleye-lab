# Notes for agents


**Owner**: `lc-w-o--lane-coordinator--walleye--owner` - the lane coordinator of the Pixel 2 (the top coordinator is its parent). It queues the lane (tad q phone-next, lane-next), starts the keeper, builder and research launchers, decides what needs no hands and records it here; the keeper (`walleye-keeper`) holds the phone, the builder and research sessions never touch it. Others land here too: the keeper, builder and research launchers it starts, and orchestration's rhizoid pin bumps (`rhizoid/bump` branches).

Principles of linux-phone-oco, cited and never restated ([`tad q principles`](https://github.com/linux-phone-oco/docs) in docs): [as-good-as-android](https://github.com/linux-phone-oco/docs/blob/main/docs/concepts.md#as-good-as-android), [measured-not-claimed](https://github.com/linux-phone-oco/docs/blob/main/docs/concepts.md#measured-not-claimed), [mainline-first](https://github.com/linux-phone-oco/docs/blob/main/docs/concepts.md#mainline-first), [no-manual-steps](https://github.com/linux-phone-oco/docs/blob/main/docs/concepts.md#no-manual-steps), [rust-with-argenv](https://github.com/linux-phone-oco/docs/blob/main/docs/concepts.md#rust-with-argenv).

- **Text taken off a phone or the lab machine is committed with stand-ins**: `make mask` puts them in (this lab machine
  keeps the map), `make tidy` and CI refuse the rest without printing it.
- **Everything about the phone is in `device.toml`.** No script in this repository names the phone; a
  tool that needs a fact about it reads the manifest. A fact that is missing goes into the manifest -
  and, if it is new for every phone, into lpoco lab's manifest model (linux-phone-oco/lab-tools).
- **Reach the phone through lpoco lab** (`lpoco lab phone sh|root` with the commands on standard input, or the
  `lpoco lab mcp` tools) - never by hand-written ssh with nested quoting. **What answers depends on what is booted:** Android
  (adb; root only while "rooted debugging" is on), a test image's ramdisk (a passwordless telnet shell on 172.16.43.1), or, once our
  osfact root has started, its sshd as root by the test-image key (`device.toml` `[install.root_connection]`; first from the slot in
  run 38). `lpoco lab phone`, `suite` and `health` need an
  ssh user and its password in `~/.config/devlab/google-walleye/password`: that file does not exist and is **never
  created**, and its absence is NOT a blocker. Read the phone with `tests/host/phone-state.sh`, `idle-android.sh`,
  `battery-ok.sh`, `mainline-shell-read.sh` and the procedures in `procedures/`; say 'suite not read: no login' in the record.
- **Keep the phone known-working.** A test kernel is a second boot entry tried once by boot counting,
  falling back to stock by itself; never the initramfs debug shell on an unattended try. Every change
  ends with the phone's health report - read it.
- **Measured, not claimed** ([principle](https://github.com/linux-phone-oco/docs/blob/main/docs/concepts.md#measured-not-claimed)): a check that cannot measure says `skip`
  and why; a part never working yet is a `gap` in `[health]`.
- **A fresh worktree needs the images link:** `ln -s ~/Projects/walleye-build build/images` (gitignored; the attended programs read `[images] dir = "build/images"` from device.toml) before a real run.
- **Keeper's battery rule** (item walleye-battery-watch): before every try run `sh tests/host/battery-ok.sh`; it prints the voltage
  and exits 1 below the manifest's [health] battery_floor_mv (exit 2, `skip`, when nothing answers within 15 s: not known yet; stop and record too) - then do not try: stop, record the value, and leave the phone charging in Android. Never park the phone
  in fastboot between tries (fastboot draws power and charges little). End every session with the phone up on its default on a
  good slot: since 2026-12-28 (run 83) proven/10 from slot a, marked, read through `devlab phone root --connection root`; Android on slot b when slot a is not well (`fastboot reboot`, then adb, and `sh tests/host/idle-android.sh`'s line). Record which as the end state. `sh tests/host/battery-selftest.sh`
  proves both scripts against fake fastboot and adb, never touching the phone.
- **A keeper releases its lease before it removes its worktree, and reads it back.** The last step of a keeper run is `lpoco-lab keeper release walleye-keeper` run INSIDE the worktree (or with `--device PATH-to-device.toml`), then `lpoco-lab keeper status` must say `free`. Cause found 2026-11-21 (orchestration): `release` fails loudly with "no device.toml here or above" from a folder without one, and keepers ran it from ~/Projects/linux-phone-oco after removing their worktree, in a chain that went on, so three runs left the lease held and the lab tool update waited. A lease unrenewed for 90 minutes lapses by itself; lab-tools item keeper-release-from-anywhere will make release find the lease from any folder.
- **Where is the phone? Ask `sh tests/host/phone-state.sh`** (item walleye-phone-state-witnesses): a verdict over adb, fastboot, the USB bus by sysfs and the tty's answer - `android`, `fastboot`, `mainline-answering`, `mainline-silent` ("NOT KNOWN"), `not-known`, `gone`; it never says hung. A recipe that waits for the phone's return calls it (the slot fall-back does), and gadget-up.sh prints its verdict when no gadget is found; lsusb alone is one witness and proves nothing (research walleye-c3-hang-unproven). `sh tests/host/phone-state-selftest.sh` proves it against fakes.
- **Before a test a person must witness** (listening, looking), say what to expect and what to check,
  and wait for their go.
- **A script that changes state needs explicit intent** (a verb such as `now`); lists are passed as
  arguments, never spliced into a shell string. Secrets stay on the lab machine, mode 600.
- **The base is followed, not copied.** Its standing tables and statements come from grenudi/ideal-knowledge-base (`idealkb.toml`), its device layer - the phone's queries and records and the tables between `# device:begin` and `# device:end` in `tables.toml` - from linux-phone-oco/docs (`devicebase.toml`: source, version, own). Both pins are moved by idealkb's hourly job; change a followed file at its source, or name it in `own` with its reason under `[why]`. Our own tables sit outside the markers.
- **Record as you go** in this device's own base (data/, kept by tad): `ikb --help`, then `ikb help RECORD` - decisions with
  what was rejected, research, the backlog (`ikb backlog`; `ikb backlog-needs` for the phone's queue), the log, and
  the parts (`ikb part`: what is claimed of each part, its evidence and date - docs pulls them and derives the
  device's support status, so type nothing of it there). What helps every device goes to linux-phone-oco/docs. The
  record of the work itself is the commits and pull requests; land with `land`. A record changes what `docs/composed/`
  says: run `ikb compose` after recording and commit the pages with it (CI fails a stale one; `land` composes only when it
  has to rebase).

<!-- idealkb:begin - kept by grenudi/ideal-knowledge-base at the release idealkb.toml names: change it there -->
## Finding what is known
Ask a query; never read `data/` or `docs/` to answer - they are the database's files and the pages for people.

| To know | Ask |
|---|---|
| how a subject stands, then all that is known of it | `tad q about --subject S` (`--whole true` for every record in full; `tad q about` lists the subjects, and where a summary is due) |
| the work ahead (an item closed without doing is `--status dropped`, with its note: why, and whose word) | `tad q next` (`--about S` for one subject) |
| what you may take now, and why the rest may not | `tad q ready --for keeper\|builder\|research` (`--show ready` for the picks only) - the one picking query; a brief names it and carries no picking SQL. An item `--witness person` is skipped ("needs a witness") until a person's go is open: `ikb backlog-go --id ID --until "$(date -Is -d +1hour)" --outcomes "if X then it proves Y"` (a go lists its outcomes; they go into the item's note; `--image-sha256` names the image the go covers, exactly 64 lowercase hex, kept as the item's own field `image_sha256` for a gate to read). An item with no rank shows `finding: unranked` and comes first, not last |
| the author's turn as said, with the moment, tied to what it led to | `ikb turn --at "$(date -Is)" --text "his words verbatim" --about ID [--after TURN_ID]` - the base of the question's owner keeps it; `tad q about ID` and `tad q recent` show it |
| a thing, its kind, and its answers to the eleven questions (which are left) | `ikb thing --title T --kind K [--level kind\|variant\|one]`, `ikb answer --thing ID --question q-which --says "..."` (or `--to ROW`; not known yet is said: `--says "not known yet"`), then `tad q unanswered [--thing ID]`; the kinds and the questions are rows (`tad q row --id q-why`), never copied into a skill |
| how far what we send has got, per target and stage | `tad q upstreaming` (`--upstream U`); `tad q upstreaming-counts` for the totals |
| where something is said | `tad q find --text WORDS` |
| one record whole | `tad q row --id ID` |
| what was recorded lately | `tad q recent` (`--days N`) |
| anything else | `tad statements`: every query and record, with its parameters |

At a task's start ask only about its subject (`about --subject S`, or `next --about S`) and act. Every
answer gives each record by its brief, its one line. Read deeper - `row --id`, `--whole true`, a file past
its first paragraph, another subject, `tad statements` - only when a step needs more. Long answers read best
with `--format csv`.

## Recording
Record with `ikb` (`sh bin/install-ikb.sh` once installs it): `ikb --help` lists the records of this base, one line each; `ikb help RECORD` gives the one you need, its options written from `records/*.sql`. Then `ikb RECORD --option value`: long text from a file or stdin (`--found @-`), the id made from the brief, canon done after - never SQL, never by hand. A .sql file of queries/ or records/ is laid out by `tad fmt` (sql-formatter under the folder's `.sql-formatter.json`, the same every time); the ones ikb lays are laid out already, so a base's `tad fmt` leaves them as they are. Each record names what it is about (`--about`) and, for a decision or a research, its brief (the record in one line; the title is the brief of the rest), then land. A change to a row no record covers (a status, a wait, a field of a decision, a source taken away): `ikb set TABLE --key K --field NAME=VALUE`, `ikb remove TABLE --key K` - checked, never `tad sql`. Where `tad q about` says a summary is due for a subject you recorded into, renew it: `ikb summary --about S --says ...` - how it stands now, naming the records that carry it.
A purpose's name is its record's id: made without a date it is cut at 24 characters and said on a line `name ID`; an agent working on it is called ABBR--ROLE--DOMAIN--PURPOSE, which `ikb name --role R --purpose ID [--domain D]` prints (DOMAIN is this repository, or a lane by `--domain`; ABBR is one part per name part: initials, a thing's `--abbr` kept whole - ideal-knowledge-base is ikb).
A thing there are many of with one shape is a row; prose read once in order is a file (README, this entry,
a brief), and a file opens with its own brief: its first paragraph says what it holds. Research is both: its finding a row, its own material - notes, excerpts, measurements - a dated
folder the row names (`--material auto` makes `research/ABOUT/DATE/`); redone, a new row `--supersedes` the old.
Work headed to others (a patch, finding, correction or question for a project, list, wiki, standard, person or another base) is an upstream item: `tad q upstream` shows where each stands; record with `ikb upstream-item --from-work ID`. A prepared series, its cover letter and send notes go in `upstream/DESTINATION/ITEM/` (`--file auto` makes it), or the base's own place for them - any path in the repository, a file or a folder (a contributing base keeps a round's drafts in `actions-taken/N-NAME.md`); never `research/`, which keeps only the material behind it. A patch carried in a fork until its upstream has it names the fork (`--carried-in FORK-ID/BRANCH`; the fork is an upstream of its own: `ikb upstream --fork-of ORIGINAL`); `tad q carried` says which to keep and which to drop at the next rebase. Its tag column - UPSTREAM, FROMGIT, FROMLIST, OURS - is how far the patch has travelled, read off the item's state; the fork's commit subjects carry it as `FROMLIST(item-id): subject` (`bin/check-fork-tags.sh BASE REPO RANGE` finds one that disagrees). A workaround standing in for an upstream fault is marked `WORKAROUND(item-id)` in place and its place goes in the item's `--local-ref`; it ends when the item lands. Move an item on as the replies come (`ikb upstream-state --state accepted --reviewed-by "Name"`), never leave it as it was sent.
A page for people written whole by one query (its `md` column) is a composed page: `ikb composed-page --page docs/composed/NAME.md --query Q --about S --brief "..." [--param V]` records it, `ikb compose` writes every page from its query, and `ikb compose --check` (run it in CI after `tad engine` and `tad canon`; it needs tad's engine installed) fails when a page is not what its query writes or a page under docs/composed/ or one the base's `.composed-pages` lists (every page compose wrote, a path a line; commit it) is named by no row (compose takes that one out, whether it stands in docs/composed/ or in docs/) - never a hand-kept loop; a base lists its pages in docs/composed/README.md, itself a composed page (query page-index); `ikb record`, `ikb set` and `ikb remove` rewrite the pages after canon, so none stands behind its rows. A base that keeps its own tables.toml declares the composed_pages table itself (the release lays none of it). A conflict in a composed page is never merged by hand (a base marks the pages it generates in its own `.gitattributes` lines: `docs/composed/** merge=binary linguist-generated=true`, only where it has such pages): where the base declares `make land-regen`, land takes main's side and writes the page again, so that target runs `ikb compose`.
What docs/ holds: pages for people and never an answer for an agent, which asks a query. They are composed pages only (`docs/composed/`), written by `ikb compose`; tad has had no render since 2026-12-11, so a page headed "Generated from data/ by tad" is old and `sh bin/drop-rendered.sh` takes it out (one a README names stays until it is a composed page). A base's docs/README.md says this and no more.
A value that comes from observing something - a version, a count, a state - is a field with the day it was observed and what it was observed from, or it is not stored and the query asks; a row never carries one without its age.
A decision never edited when it changes: a new one `--supersedes` it whole or `--amends` it in part, says who it binds (`--scope`) and the backlog item that carries it out (`--tracked-by`); `tad q decided` reads where each stands - superseded, in work, carried out, untracked - from that work.
<!-- idealkb:end -->
