#!/bin/sh
# check.sh stops on a drifted shared copy (TECHNICAL 2, F-FAKE-2): a copy of the gate whose
# fake/tests/send.json differs must name it and stop before the next step.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
mkdir -p "$dir/.claude/factory" "$dir/tests" "$dir/logic/src" "$dir/wit" "$dir/fake/logic/src" "$dir/fake/wit" "$dir/fake/tests"
cp "$root/check.sh" "$dir/check.sh"
printf '#!/bin/sh\nexit 0\n' > "$dir/.claude/factory/check-docs.sh"
printf '#!/bin/sh\necho "SPEC-LINT PASS"\n' > "$dir/.claude/factory/spec-lint.sh"
chmod +x "$dir/.claude/factory/"*.sh
printf 'echo "gate-went-on-7d1a"\n' > "$dir/tests/gate.test.sh"
for shared in logic/src/rules.rs wit/send.wit tests/send.json; do
  cp "$root/$shared" "$dir/$shared"
  cp "$root/$shared" "$dir/fake/$shared"
done
echo ' ' >> "$dir/fake/tests/send.json"
if out=$(sh "$dir/check.sh" 2>&1); then
  echo "gate: check.sh passed a drifted copy"; exit 1
fi
case $out in
  *gate-went-on-7d1a*) echo "gate: check.sh went on past a drifted copy"; exit 1 ;;
  *"fake/tests/send.json is not a copy"*) echo "gate: a drifted shared copy stops the gate: passed" ;;
  *) echo "gate: check.sh did not name the drifted copy; it printed:"; printf '%s\n' "$out"; exit 1 ;;
esac
