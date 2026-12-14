# gateway: where things are, for agents

An incubating watane mod: credentialed HTTPS for other mods, the key added from a vault. Part of the watane-mods collection
(`../projects.toml`); its sibling is `../vault`.

| You need | Read |
|---|---|
| Why, goals, non-goals, priorities | `design/VISION.md` |
| What it does | `spec/FUNCTIONAL.md` |
| How: the interface, formats, security | `spec/TECHNICAL.md` |
| What is built, what is next | `factory/PLAN.md` |
| How the build process works | `.claude/factory/README.md` |
| watane's own rules | `spec/` in the watane checkout (`../../watane`) |

The chain decides: `design/VISION.md`, then `spec/FUNCTIONAL.md`, then `spec/TECHNICAL.md`, then code.
`design/LOG.md` (spec changes) and `design/NOTES.md` (why, and the human's words) are records:
read them for why, never cite them as a rule.

## Two mods, one package

The repository root is the gateway; `fake/` is "Gateway (scripted)", the scripted fake that
consumers build against. Both are `mods:gateway@0.1.0` and share `logic/src/rules.rs`,
`wit/send.wit` and `tests/send.json` byte for byte (`spec/TECHNICAL.md` 2): edit the root's copy,
then copy it into `fake/`.

## Tests

`./check.sh` is the gate (about 20 s warm): docs, spec-lint, the shared copies,
`tests/gate.test.sh`, `cargo fmt` and `clippy` of each crate, `watane-dev test` of the gateway and
the fake with their grants, then the page test (`node tests/page.test.js`). It needs `watane-dev`
and `watane` of the version CI pins (`.github/workflows/factory-ci.yml`) and `wasm32-wasip3` on
stable; a cloud session installs them at start (`.claude/factory/cloud-setup.sh`). There is no
slow test.
