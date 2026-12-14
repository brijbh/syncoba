#!/usr/bin/env bash
# Test transfers against a disposable loopback SFTP server with a pinned key.
set -eu
work=$(mktemp -d)
trap 'if [[ -n "${server:-}" ]]; then kill "$server" 2>/dev/null || true; fi; rm -rf "$work"' EXIT
mkdir "$work/remote"
for key in host client; do ssh-keygen -q -t ed25519 -N '' -f "$work/$key"; done
TEST_SFTP_PORT=$(python3 -c 'import socket;s=socket.socket();s.bind(("127.0.0.1",0));print(s.getsockname()[1])')
export TEST_SFTP_PORT TEST_SFTP_KEY="$work/client" SYNCOBA_KNOWN_HOSTS="$work/known_hosts"
awk -v addr="[127.0.0.1]:$TEST_SFTP_PORT" '{print addr,$1,$2}' "$work/host.pub" > "$SYNCOBA_KNOWN_HOSTS"
rclone serve sftp "$work/remote" --addr "127.0.0.1:$TEST_SFTP_PORT" --key "$work/host" --authorized-keys "$work/client.pub" --log-level ERROR &
server=$!
sleep 1
cargo test --manifest-path engine/Cargo.toml --test sftp -- --ignored
