# Proposal

## Why

The owner runs Cyore on a small aarch64 Linux tablet (the "walpad.8g" recovery device) and wants
to plug sibling hardware into it:

- **BeeWave** (an ESP32 Wi-Fi/BLE security monitor, *strictly receive-only*) over USB, where it
  appears as a CDC-ACM serial device (`/dev/ttyACM*` / `/dev/ttyUSB*`) carrying the board's debug
  log. (BeeWave's actual Wi-Fi/BLE telemetry is binary frames over Bluetooth LE to its PWA, not the
  serial port, so Cyore reads the log, not the telemetry.)
- A **ZT9101** USB Wi-Fi dongle over OTG, whose patched driver can do monitor mode and packet
  injection (aircrack-ng/aireplay/airodump).

Today Cyore knows nothing about any of these, so a question like "what is BeeWave" or "what is the
zt9101 dongle" is labelled `unknown`, and there is no way to read the passive BeeWave stream.

This change teaches Cyore two things, and *only* those two, keeping every safety invariant:

1. To **describe** the three devices from built-in offline knowledge (like `SECURITY_TOOLS`
   answers "what is sqlmap"), including stating plainly what it will and will not do with each.
2. To **read** BeeWave's serial debug log through a new read-only built-in, `beewave`,
   which matches the receive-only philosophy and the existing native built-ins
   (`portscan`/`netscan`/`whois`).

The ZT9101's offensive capability (monitor mode, injection, deauth, handshake capture, cracking)
is **out of scope by design**: it maps to attack tools Cyore already refuses (safety rule 11).
Cyore will describe the dongle and say it will not drive those attacks; it adds no capability to.

Stage: Stage 3 (agent). No model or dataset change — both new behaviours sit *before* the model
(a describe tool and a built-in typed command), so the embedded model is untouched.

## What Changes

- **Describe devices (reference knowledge).** A `DEVICES` table in `help.rs` (name, aliases,
  one-paragraph description) for BeeWave, the ZT9101 dongle, and the WalPad host, plus
  `device_info(step)` that answers a *definitional* question ("what is beewave", "tell me about
  the zt9101 dongle") with the description. A `DeviceInfoTool` (mirroring `SecurityToolInfoTool`)
  claims only definitional questions and is inserted before `HelpTool`, so bare `beewave` still
  runs the built-in and a typed sentence still reaches the model.
- **Read BeeWave (passive built-in).** A new `beewave` built-in (`agent/src/builtin/beewave.rs`,
  std only) opens an allowed serial device **read-only**, captures a bounded snapshot of its serial
  log output (byte cap, idle and deadline cap), prints it, and never writes a byte. `beewave` with
  no argument defaults to `/dev/ttyACM0`; with one argument it must be `/dev/ttyACM<n>` or
  `/dev/ttyUSB<n>`.
- **Safety.** `beewave` joins `BUILTINS`. A new argument rule (`check_beewave`) accepts zero or one
  argument and, if present, only an allowed serial-device path. Like every built-in it still runs
  only through the runner after `safety::check` and an explicit `y`.

### Non-goals
- No monitor mode, no association, no injection, no attack tooling, and no driver bring-up
  (`iw`/`wpa_supplicant`/`insmod` stay off the allowlist). The ZT9101 is described, never driven.
- Cyore never *writes* to the serial device (no configuration, no commands to the ESP32).
- No model/dataset change: natural-language routing to `beewave` (e.g. "show me what BeeWave
  sees") is not added; the owner types `beewave`, and "what is beewave" is answered before the
  model. A dataset intent + retrain could be a later change.
- No new dependency: the built-in is Rust std only (Linux serial read via a non-blocking fd).

### Invariants
- Nothing runs without `y`. `beewave` passes `safety::check`, is shown, and needs confirmation.
- The device path is restricted to `/dev/ttyACM*` / `/dev/ttyUSB*`; the built-in re-validates it
  defensively and opens the device read-only, never for writing.
- Describing a device is reference knowledge, never an action and never an attack instruction.

## Capabilities

### Modified Capabilities
- `command-agent`: describe the sibling devices; read BeeWave's serial debug log.

## Impact
- New `agent/src/builtin/beewave.rs`; changes to `agent/src/builtin/mod.rs`, `agent/src/safety.rs`
  (BUILTINS + `check_beewave`), `agent/src/help.rs` (`DEVICES`, `device_info`), `agent/src/tools.rs`
  (`DeviceInfoTool`), `agent/src/agent.rs` (register the tool). Docs: `agent/README.md`,
  `.agents/shared/rules/safety.md`, CHANGELOG.
