#!/usr/bin/env bash
set -euo pipefail
host="${1:?usage: kotisivu/microvm/deploy.sh user@host [ssh options...]}"
shift
here="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$here"
kotisivu/build.sh
cargo test -p kotisivu
CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER="${SPEDE_LINKER:-rust-lld}" \
  cargo build --release -p kotisivu --bin kotisivu-palvelin --target x86_64-unknown-linux-musl
stage="spedescript-deploy"
ssh "$@" "$host" "rm -rf /tmp/$stage && install -d -m 0700 /tmp/$stage"
scp "$@" target/x86_64-unknown-linux-musl/release/kotisivu-palvelin \
  kotisivu/microvm/net-up kotisivu/microvm/net-down kotisivu/microvm/config.json \
  kotisivu/microvm/spedescript-vm.service kotisivu/microvm/spedescript.Caddyfile \
  "$host:/tmp/$stage/"
ssh "$@" "$host" "STAGE=/tmp/$stage bash -s" <<'REMOTE'
set -euo pipefail
firecracker_version="v1.18.0"
firecracker_sha256="1ac8eec866dd5eea14efecf6323e22b23eea24054545338a5b34bc5bca6623cd"
kernel_url="https://s3.amazonaws.com/spec.ccfc.min/firecracker-ci/v1.15/x86_64/vmlinux-6.1.155"
kernel_sha256="e20e46d0c36c55c0d1014eb20576171b3f3d922260d9f792017aeff53af3d4f2"
vm=/opt/spedescript-vm
cd "$STAGE"

id spedevm >/dev/null 2>&1 || useradd --system --no-create-home --shell /usr/sbin/nologin spedevm
install -d -m 0755 "$vm" /usr/local/lib/spedescript-vm
install -d -m 0750 -g spedevm /etc/spedescript-vm

matches() { [ -f "$2" ] && echo "$1  $2" | sha256sum -c --quiet 2>/dev/null; }
if ! matches "$kernel_sha256" "$vm/vmlinux"; then
  if matches "$kernel_sha256" /opt/korsosql-vm/vmlinux; then
    cp /opt/korsosql-vm/vmlinux vmlinux
  else
    curl -fsSL -o vmlinux "$kernel_url"
  fi
  matches "$kernel_sha256" vmlinux
  install -m 0644 vmlinux "$vm/vmlinux"
fi
if [ ! -x "$vm/firecracker" ] || [ "$(cat "$vm/firecracker.version" 2>/dev/null)" != "$firecracker_version" ]; then
  curl -fsSL -o firecracker.tgz "https://github.com/firecracker-microvm/firecracker/releases/download/$firecracker_version/firecracker-$firecracker_version-x86_64.tgz"
  matches "$firecracker_sha256" firecracker.tgz
  tar xzf firecracker.tgz
  install -m 0755 "release-$firecracker_version-x86_64/firecracker-$firecracker_version-x86_64" "$vm/firecracker"
  echo "$firecracker_version" > "$vm/firecracker.version"
fi

tree="$(mktemp -d)"
trap 'rm -rf "$tree" "$STAGE"' EXIT
mkdir -p "$tree/dev" "$tree/proc" "$tree/sys" "$tree/tmp"
install -m 0555 kotisivu-palvelin "$tree/kotisivu-palvelin"
truncate -s 16M rootfs.ext4
mkfs.ext4 -q -F -L spederoot -E root_owner=0:0 -d "$tree" rootfs.ext4
[ -f "$vm/rootfs.ext4" ] && cp -p "$vm/rootfs.ext4" "$vm/rootfs.ext4.previous"
install -m 0644 rootfs.ext4 "$vm/rootfs.ext4.new"
mv "$vm/rootfs.ext4.new" "$vm/rootfs.ext4"

install -m 0755 net-up net-down /usr/local/lib/spedescript-vm/
install -m 0640 -g spedevm config.json /etc/spedescript-vm/config.json
install -m 0644 spedescript-vm.service /etc/systemd/system/spedescript-vm.service
systemctl daemon-reload
systemctl enable spedescript-vm.service >/dev/null
systemctl restart spedescript-vm.service

answers() {
  for _ in $(seq 1 30); do
    if [ "$(curl -fsS --max-time 2 http://172.30.98.2:8098/terve 2>/dev/null)" = "eheheh" ]; then return 0; fi
    sleep 1
  done
  return 1
}
if ! answers; then
  echo "Voe rähmä: the microVM did not answer"
  journalctl -u spedescript-vm -n 30 --no-pager -o cat
  if [ -f "$vm/rootfs.ext4.previous" ]; then
    cp -p "$vm/rootfs.ext4.previous" "$vm/rootfs.ext4"
    systemctl restart spedescript-vm.service
    echo "went back to the previous root filesystem"
  else
    systemctl disable --now spedescript-vm.service
  fi
  exit 1
fi

main=/etc/caddy/Caddyfile
site=/etc/caddy/spedescript.Caddyfile
backup="/etc/caddy/Caddyfile.pre-spedescript-$(date +%F)"
changed=0
had_site=0
[ -f "$site" ] && had_site=1 && cp -p "$site" "$STAGE/site.previous"
if ! cmp -s spedescript.Caddyfile "$site"; then
  install -m 0644 spedescript.Caddyfile "$site"
  changed=1
fi
added_import=0
if ! grep -q "import spedescript.Caddyfile" "$main"; then
  cp -p "$main" "$backup"
  sed -i "s/^\(\s*\)import korsosql.Caddyfile$/&\n\1import spedescript.Caddyfile/" "$main"
  grep -q "import spedescript.Caddyfile" "$main" || { cp -p "$backup" "$main"; echo "could not add the import line"; exit 1; }
  added_import=1
  changed=1
fi
if [ "$changed" = 1 ]; then
  if ! caddy validate --config "$main" --adapter caddyfile >/dev/null 2>"$STAGE/caddy.err"; then
    cat "$STAGE/caddy.err"
    [ "$added_import" = 1 ] && cp -p "$backup" "$main"
    if [ "$had_site" = 1 ]; then cp -p "$STAGE/site.previous" "$site"; else rm -f "$site"; fi
    echo "caddy config invalid: restored the previous configuration, caddy not reloaded"
    exit 1
  fi
  systemctl reload caddy
fi
systemctl is-active spedescript-vm.service
for _ in $(seq 1 30); do
  code="$(curl -sS -o /dev/null -w '%{http_code}' --max-time 5 --resolve spedescript.256.fi:443:127.0.0.1 https://spedescript.256.fi/terve 2>/dev/null || true)"
  [ "$code" = 200 ] && break
  sleep 2
done
echo "through caddy $code"
[ "$code" = 200 ]
REMOTE
