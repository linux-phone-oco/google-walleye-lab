<!-- Generated from data/ by tad. Do not edit by hand. -->

# Upstreams

<a id="idealkb"></a>
### ideal-knowledge-base (idealkb)

Kind
: kb-instance

Address
: https://github.com/grenudi/ideal-knowledge-base

How
: A pull request to the repository with the change to the generic file; a base that changed a generic file sees it as the diff follow.sh reports (exit 3) - send that diff. Record it here as an upstream item (ikb upstream-item --upstream idealkb --form patch --file auto).

Contacts
: grenudi (owner); the ikb session

Notes
: Where the standing tables, the generic queries and records, ikb and install-ikb.sh come from; the pin is idealkb.toml.


<a id="device-template"></a>
### device-template

Kind
: kb-instance

Address
: https://github.com/linux-phone-oco/device-template

How
: A pull request to the template with what every device would need (a part of the parts contract, a phone query, a test-run change); a finding about the template is an upstream item of form information.

Contacts
: linux-phone-oco orchestration

Notes
: Where this base's device layer comes from: the parts contract (devicebase.toml), the phone queries, the records part, device, backlog-status, backlog-needs and test-run.


<a id="linux-arm-msm"></a>
### linux-arm-msm

Kind
: list

Address
: linux-arm-msm@vger.kernel.org

How
: git send-email to the list; Qualcomm maintainers and the DT binding reviewers in Cc (scripts/get_maintainer.pl)


<a id="linux-watchdog"></a>
### linux-watchdog (watchdog drivers) and its maintainers

Kind
: list

Address
: linux-watchdog@vger.kernel.org

How
: git send-email of a b4-prepared series, each patch passing scripts/checkpatch.pl --strict, signed off by the person who sends; recipients from scripts/get_maintainer.pl (copy of docs' upstream row of the same id; the outgoing series live in docs upstream/linux-watchdog/)

Contacts
: Wim Van Sebroeck, Guenter Roeck; pm8916_wdt binding: Krzysztof Kozlowski

Notes
: Subjects 'watchdog: pm8916_wdt: ...'; an AI agent adds no Signed-off-by (docs row has the full rule)


<a id="linux-sound"></a>
### linux-sound

Kind
: list

Address
: linux-sound@vger.kernel.org

How
: git send-email to the list; ASoC maintainers (Mark Brown, Liam Girdwood) and the DT binding reviewers in Cc (scripts/get_maintainer.pl)


<a id="linux-pm"></a>
### linux-pm

Kind
: list

Address
: linux-pm@vger.kernel.org

How
: git send-email to the list; power supply maintainer (Sebastian Reichel) and the DT binding reviewers in Cc (scripts/get_maintainer.pl)


<a id="fork-linux"></a>
### linux-phone-oco/linux (the lab's kernel fork)

Kind
: code-project

Address
: https://github.com/linux-phone-oco/linux

How
: topic branches topic/ITEM on a mainline tag, pushed to the fork; a patch is carried there until its upstream has it


<a id="linux-clk"></a>
### linux-clk

Kind
: list

Address
: linux-clk@vger.kernel.org

How
: git send-email to the list; clk maintainers (Michael Turquette, Stephen Boyd) and the Qualcomm clock maintainers in Cc (scripts/get_maintainer.pl)


<a id="linux-msm-rmtfs"></a>
### rmtfs (linux-msm)

Kind
: code-project

Address
: https://github.com/linux-msm/rmtfs

How
: a pull request on GitHub

Notes
: Qualcomm remote file system service for the modem, userspace; walleye patches it in build/modem-tools.nix. Not known yet: its maintainers' habits for new device entries.
