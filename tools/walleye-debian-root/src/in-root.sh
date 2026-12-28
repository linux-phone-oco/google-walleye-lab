#!/bin/sh
# in-root.sh DEB TIMER... - run by enter.sh inside the packed arm64 root: installs DEB (the layer's package the root
# does not take), then prints what it reads. It judges nothing: walleye-debian-root does (src/proof.rs).
set -eu
deb=$1
shift
echo '== install'
dpkg -i "$deb"
echo '== audit'
dpkg --audit
echo '== packages'
dpkg-query -W -f '${Package} ${Version} ${db:Status-Status}\n'
echo '== host-keys'
ls /etc/ssh
echo '== keygen-unit'
systemctl --root=/ list-unit-files --no-legend sshd-keygen.service
# the root has no host keys (made at the first start): sshd -T asks for some, in this throwaway copy only
ssh-keygen -A >/dev/null
mkdir -p /run/sshd
echo '== sshd'
sshd -T
echo '== units'
systemctl --root=/ is-enabled "$@" || true
echo '== own-lease'
cat /etc/lpoco-health/up.env 2>/dev/null || true
systemctl --root=/ is-enabled lpoco-up.timer 2>/dev/null || true
# the root's own health check of its shutdown bound, placed by the part shutdown-ends/sysrq; none where it is not taken
echo '== shutdown-bound'
sh /usr/lib/lpoco-health/checks/base/99-shutdown-bound.sh 2>&1 || true
echo '== end'
