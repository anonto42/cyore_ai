# Tasks

- [x] 1. Safety: add `beewave` to `BUILTINS`; `check_beewave` (zero/one arg, serial path only); tests
- [x] 2. Built-in: `agent/src/builtin/beewave.rs` read-only bounded serial capture; wire into `run`; tests
- [x] 3. Describe: `DEVICES` + `device_info` in `help.rs`; `DeviceInfoTool` in `tools.rs`; register in `agent.rs`; tests
- [x] 4. Docs: `agent/README.md`, `.agents/shared/rules/safety.md`, CHANGELOG
- [x] 5. `make check`, `openspec validate add-device-tools --strict`
