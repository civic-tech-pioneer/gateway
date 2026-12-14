#!/bin/sh
# The gateway's gate (factory/config.toml `gate`; TECHNICAL 5): docs and spec, the shared copies,
# format and lints of each crate, `watane-dev test` of the gateway and the fake with their grants,
# then the page test.
set -eu
cd "$(dirname "$0")"
.claude/factory/check-docs.sh
# A failing spec-lint shows its findings before the gate stops.
if ! lint=$(.claude/factory/spec-lint.sh 2>&1); then
  printf '%s\n' "$lint"
  exit 1
fi
printf '%s\n' "$lint" | tail -1
# The fake shares these byte for byte (TECHNICAL 2); F-FAKE-2: one contract file for both mods.
for shared in logic/src/rules.rs wit/send.wit tests/send.json; do
  cmp "$shared" "fake/$shared" || { echo "gate: fake/$shared is not a copy of $shared"; exit 1; }
done
sh tests/gate.test.sh
for crate in logic fake/logic; do
  cargo fmt --manifest-path "$crate/Cargo.toml" --check
  cargo clippy --quiet --manifest-path "$crate/Cargo.toml" --target wasm32-wasip3 --all-targets -- -D warnings
done
WATANE_HOME=$(mktemp -d); export WATANE_HOME  # never the real home
trap 'rm -rf "$WATANE_HOME"' EXIT
watane-dev doctor --json >/dev/null
# The contract tests hold for the watane CI pins; another version fails them with a misleading error.
pin=$(sed -n 's/^ *WATANE_VERSION: *\([0-9A-Za-z.-]*\).*/\1/p' .github/workflows/factory-ci.yml | head -1)
have=$(watane-dev --version)
[ "$have" = "watane-dev $pin" ] || { echo "gate: $have, but CI pins watane $pin"; exit 1; }
# Contract files cannot hold comments; what the ones without a unit twin prove: tests/redirect.json
# F-SEND-5 (watane refuses a 3xx: upstream-failure); tests/authorization-route.json F-SEND-4 and
# F-SECRET-1 (watane accepts a mod's own Authorization; set-cookie dropped, no credential returned);
# tests/route-header-refused.json F-SEND-2 (the route's header is appended: watane refuses
# Connection, upstream-failure, TECHNICAL 4 step 5).
for dir in . fake; do
  watane-dev test --json --dir "$dir" | python3 -c '
import json, sys
d = json.load(sys.stdin)
r = d["result"] or {}
# F-HOST-1: the any-host grant, no named host, no environment; the fake: storage only (F-FAKE-1).
grants = {".": ["storage", "call mods:vault/read@0.2.0 from local/vault", "http-any"],
          "fake": ["storage"]}[sys.argv[1]]
if d["ok"] and sorted(r["check"]["grants"]) != sorted(grants):
    print(sys.argv[1], "grants", r["check"]["grants"], "expected", grants); sys.exit(1)
print(sys.argv[1], "ok" if d["ok"] else "FAILED", "unit", (r.get("unit") or {}).get("passed"),
      "contract", (r.get("contract") or {}).get("passed"), d["warnings"] or "")
if not d["ok"]:
    print(json.dumps(d["errors"], indent=1)); sys.exit(1)' "$dir"
done
node tests/page.test.js  # the page's form, table and texts (TECHNICAL 5)
