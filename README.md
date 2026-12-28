# Segotep BeAced

Rust reimplementation of Segotep **BeAced** digital-display control.

- **GUI** (default): egui window (~760×760) with live metrics, display toggle, theme, and launch-on-startup — assets redrawn, not copied
- Close minimizes to the **system tray** (display keeps updating); use **Quit completely** to exit
- **CLI** still available for headless use
- Vendor binaries stay under [`official/`](official/) (read-only reference)

## Features

- GUI — control window (opens when run with no args, or `gui`)
- `--tray` — start hidden in the system tray (used by login autostart)
- `list` — enumerate HID devices and highlight BeAced IDs
- `info` — flash profile + matched device + live sensor snapshot
- `daemon` — headless poll + HID push (`--once`, `--dry-run`, `--screen-off`, `--background`)
- `screen on|off` — one-shot screen toggle report
- `validate` — dump packets for USB capture comparison
- `init-config` — write default `config.json` in `%LOCALAPPDATA%\Segotep Be Aced` if missing

## Protocol summary

Two HID paths (auto-detected; override with `--mode`):

| Mode                                                     | VID: PID                  | Report   | Official path      |
| -------------------------------------------------------- | ------------------------- | -------- | ------------------ |
| `screen` (default when `official/screen` marker present) | `0x0416:0x6001` (Nuvoton) | 11 bytes | `SendScreenValues` |
| `legacy`                                                 | `0x1A86:0xA001`           | 34 bytes | `SendLatestValues` |

Packet builders live in [`src/services/protocol_service.rs`](src/services/protocol_service.rs).

## Build

```bash
cargo build --release
```

That command also builds `sensor-bridge` (LibreHardwareMonitor) and embeds it into the exe (extracted beside the binary on first run). Needs **MSVC** (or a Windows Rust toolchain) + **. NET 8 SDK** on PATH for the bridge build.

Then run:

```bash
.\target\release\segotep-be-aced.exe
```

Approve the UAC prompt (Administrator) — required for CPU temperature/power and reliable HID access, same as official. The app also checks for the **. NET 8 Windows Desktop** runtime used by `sensor-bridge` and can offer to install it.

### Windows release (installer + portable)

Both x64 packages are written under `dist\`:

- `segotep-be-aced-setup-{version}-x64.exe`
- `segotep-be-aced-portable-{version}-x64.exe`

1. Install [Inno Setup 7](https://jrsoftware.org/isinfo.php)
2. From the repo root:

```powershell
cargo release
# or: .\scripts\build-installer.ps1
```

The setup installer copies the release exe (sensor-bridge is still embedded and extracted on first run), creates Start Menu shortcuts, optional desktop icon, and uninstall support.

### Update check (Firebase Remote Config)

`build.rs` embeds `FIREBASE_PROJECT_ID`, `FIREBASE_APP_ID`, `FIREBASE_APP_KEY` and `FIREBASE_REMOTE_KEY` from `.env` into the exe. The app then reads the Remote Config parameter named by `FIREBASE_REMOTE_KEY` (`segotep_be_aced`, type JSON):

```json
{
  "version": "1.6.0",
  "windows_x64_installer": "https://…/segotep-be-aced-setup-1.6.0-x64.exe",
  "windows_x64_portable": "https://…/segotep-be-aced-portable-1.6.0-x64.exe"
}
```

Other fields (`windows_arm64_*`, `android_apk`, `ios_ipa`) are ignored. `version` must match the version inside the uploaded files, otherwise the app keeps offering the same update.

To release: upload both files first, then update the parameter and choose **Publish changes** in the Firebase console.

## Usage

```bash
# GUI (same as double-clicking the release exe)
cargo run --release
# or
cargo run --release -- gui

# start hidden in tray (login autostart uses this)
cargo run --release -- --tray

# optional: ensure default config in %LOCALAPPDATA%\Segotep Be Aced
cargo run --release -- init-config

# CLI helpers
cargo run --release -- list
cargo run --release -- info
cargo run --release -- daemon --once
cargo run --release -- screen off
cargo run --release -- validate --mode screen
```

Close the official Segotep Digital app before using this tool so HID access is free.

### Config

Runtime file in `%LOCALAPPDATA%\Segotep Be Aced` (created on first run):

| File                         | Purpose                                                                             |
| ---------------------------- | ----------------------------------------------------------------------------------- |
| [`config.json`](config.json) | Poll interval, UI theme (`system` / `light` / `dark`), flash profile, sensor labels |

Legacy [`be-aced.toml`](be-aced.toml) and older `theme.json` are migrated automatically into `config.json` when present.

Sensor labels / flash profile can also be merged **read-only** from `official/config` and `official/flashValue` when `--official` (default: `official`) exists.

```bash
RUST_LOG=debug cargo run --release -- daemon --once
```

## Notes

- Close the official app before `daemon` / `screen` — it may hold the HID device exclusively.
- CPU temperature / load / clock / package power come from `sysinfo` + `sensor-bridge` (LibreHardwareMonitor). Values default to `0` when unavailable.
- Closing the window keeps a background daemon + tray icon; quit from the tray menu or **Quit completely** in Settings.
- Launch on startup registers a scheduled task that starts elevated with `--tray` (no UAC prompt at login).
- UI typeface is **Inter** (`assets/fonts/`).

## Layout

```text
.
├── official/              # vendor app (do not modify)
├── sensor-bridge/         # .NET 8 LibreHardwareMonitor sidecar
├── assets/images/         # app icon (logo.ico) + master logo (logo.png)
├── assets/fonts/          # Inter (UI typeface) + OFL license
├── installer/             # Inno Setup script (be-aced.iss)
├── scripts/               # build-installer.ps1
├── dist/                  # generated Setup.exe (gitignored)
├── config.json            # optional repo sample; the app stores the real file in %LOCALAPPDATA%
├── be-aced.toml           # legacy config (auto-migrated)
├── build.rs               # embed icon, bridge payload, admin manifest
├── Cargo.toml
└── src/
    ├── main.rs            # CLI + entry
    ├── app/
    │   ├── api/           # Firebase Remote Config update client
    │   ├── helpers/       # admin, tray, autostart, logo, payload, storage
    │   ├── services/      # HID, protocol, sensors, daemon, background, update
    │   ├── states/        # desktop state (HomeState, Metric)
    │   └── utils/         # modular utils (app/constants, locale/i18n, ui/fonts+theme)
    ├── config/            # AppConfig, flash, sensors
    ├── locale/            # JSON translations (en.json, id.json)
    └── views/             # egui pages / layouts / partials / components
```
