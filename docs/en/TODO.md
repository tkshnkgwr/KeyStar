# KeyStar: Development Roadmap & Checklist (TODO)

## 0. Development Philosophy

`KeyStar` revives the core essence of the legendary "CraftLaunch 2" (single-line, instant response, keyboard-driven, registered shortcuts execution) in modern **Rust (Edition 2024)**.

---

## 📊 Phase Matrix Table

| Phase                       | Core Focus & Deliverables                             | Key Tech Stack               |    Status     |
| :-------------------------- | :---------------------------------------------------- | :--------------------------- | :-----------: |
| **Phase 0: Environment**    | Agent rules, skills, CI & formatting baselines        | Rust 2024, `.agents`         | **Completed** |
| **Phase 1: Core Logic**     | Math engine, shortcut indexer, completion engine      | `evalexpr`, `std::fs`        | **Completed** |
| **Phase 2: GUI Prototype**  | Single-line input frame, candidate dropdown rendering | `eframe`, `egui`             | **Completed** |
| **Phase 3: OS Integration** | Global hotkeys, clipboard copy, system tray           | `global-hotkey`, `tray-icon` | **Completed** |
| **Phase 3.5: Command Ext**  | Slash commands (/task), launch arguments, mutex guard | `windows-sys`, `open`        | **Completed** |
| **Phase 4: Settings GUI**   | Settings dialog, config persistence (`config.toml`)   | `egui`, `serde`, `toml`      | **Completed** |
| **Phase 5: Optimization**   | Single-binary LTO optimization, portable ZIP release  | Cargo Release, ZIP           | **Completed** |
| **Phase 6: Extensions**     | /version command, utility features                    | Windows API, Cargo           | **Completed** |
| **Phase 7: Memory Opt**     | Switch `eframe` from `wgpu` to `glow` backend         | Cargo features (`glow`)      | **Completed** |

---

## 📝 Task Checklist

### Phase 0: Project Setup & Baseline (Completed)
- [x] Establish Git policies and pre-commit checks (`RULES.md`, `.agents/rules/git_policy.md`)
- [x] Markdown table vertical alignment skill (`.agents/skills/markdown-table/`)
- [x] Rust verification workflow (`.agents/skills/rust-verification/`)
- [x] Obsidian Vault fleeting note persistence skill (`.agents/skills/vault-memo/`)
- [x] MIT License (`LICENSE`)
- [x] Bilingual README (`README.md` & `README_JA.md`)
- [x] Core dependencies (`eframe`, `evalexpr`, `open`) verified

### Phase 1: Core Logic Implementation (Completed)
- [x] **Math Evaluation Engine (`src/calc.rs`)**:
  - [x] `is_evaluable(expr: &str) -> bool` expression validation
  - [x] Basic arithmetic, parentheses, and real division (`10 / 4 = 2.5`)
  - [x] Comma formatting (`1280 * 1.1` $\to$ `= 1,408`)
  - [x] Unit & integration tests for zero division and edge cases
- [x] **Shortcut Indexer (`src/indexer.rs`)**:
  - [x] `%USERPROFILE%\commands` and `./shortcuts` path resolution
  - [x] Supported extensions (`.lnk`, `.url`, `.bat`, `.cmd`, `.exe`, `.ps1`)
  - [x] In-memory file cache with deduplication
  - [x] Directory timestamp change detection (`needs_rescan`)
- [x] **Incremental Completion Engine (`src/search.rs`)**:
  - [x] Prefix match and substring match scoring
  - [x] Case-insensitive filtering
  - [x] Calculator result prioritized to index 0

### Phase 2: GUI Window & Keyboard Handling (Completed)
- [x] **Minimal 1-Line Input Window (`src/ui.rs`)**:
  - [x] Borderless frameless window with `egui`
  - [x] Automatic focus on single-line TextEdit
  - [x] Dynamic candidate dropdown (shows 5–10 items only when query exists)
  - [x] Visual highlighting for calculator evaluation rows (`= 1,408`)
- [x] **Keyboard Interaction Handling**:
  - [x] `Enter`: Launch shortcut or copy math result
  - [x] `Esc`: Dismiss window immediately
  - [x] `Tab` / `Shift+Tab` & `Ctrl+n` / `Ctrl+p` & `Down` / `Up`: Candidate navigation

### Phase 3: OS Integration & Tray Resident (Completed)
- [x] Global hotkey `Alt + Space` via `global-hotkey` (`src/hotkey.rs`)
- [x] System tray resident via `tray-icon` (`src/tray.rs`)
- [x] Clipboard copy integration via `arboard` (`src/clipboard.rs`)

### Phase 3.5: Command Extensions & Shell Integration (Completed)
- [x] **Single Instance Mutex Guard (`src/single_instance.rs`)**:
  - [x] Windows Named Mutex `Local\KeyStar_SingleInstance_Mutex` prevention of duplicate processes
- [x] **Subsystem Windows Suppression**:
  - [x] `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` suppresses console window on Explorer launch
- [x] **Launch Arguments & ShellExecuteW (`src/search.rs` / `src/ui.rs`)**:
  - [x] Separation of command word and arguments (`split_command_and_args`)
  - [x] Preserve matching candidates while typing arguments
  - [x] Native `ShellExecuteW` passing arguments to `.lnk`, `.bat`, `.exe`
  - [x] PowerShell script (`.ps1`) execution policy bypass launch
- [x] **Built-in Slash Commands (`src/command.rs`)**:
  - [x] Dedicated incremental matching when query starts with `/`
  - [x] Task Manager launch (`/task`)
  - [x] Open configuration dialog / commands directories (`/config`, `/cmd`)
  - [x] Rescan shortcuts (`/reload`), restart KeyStar (`/restart`)
  - [x] Clipboard utilities: date, time, local IP (`/date`, `/today`, `/time`, `/ip`)
  - [x] System control: lock workstation (`/lock`), sleep (`/sleep`), shutdown (`/shutdown`)
  - [x] Help list (`/help`), quit application (`/exit`)
- [x] **Single-Stroke Escape Dismissal**:
  - [x] `Esc` immediately hides window cleanly under all input conditions

### Phase 4: GUI Settings Dialog (Completed)
- [x] **【Settings Window】 GUI Configuration Dialog (`src/settings/` / `src/ui/mod.rs`)**:
  - [x] **Tray Menu & Slash Command Wiring**: Open independent settings dialog upon selecting "Settings" from system tray menu or `/config`
  - [x] **Configuration Persistence (`config.toml`)**:
    - [x] `serde` / `toml` loading and serialization (prefers portable `./config.toml`, fallbacks to `%APPDATA%\KeyStar\config.toml`)
    - [x] Schema definition (hotkey bindings, monitored directories, max candidates, target extensions, window dimensions, calculator formatting)
  - [x] **Settings Dialog UI Design (`egui`)**:
    - [x] Window size: 480 × 460 px (with title bar, Esc/close button support, dark theme)
    - [x] Section 1 "General":
      - Global hotkey modification (`Alt + Space`, `Ctrl + Space`, `Win + Space`, or custom key capture)
      - Auto-start with Windows (`HKCU\...\Run` startup registry toggle)
    - [x] Section 2 "Shortcuts & Search":
      - Monitored directory list (list view, Add/Remove buttons, native folder picker dialog via `SHBrowseForFolderW`)
      - Max visible candidates slider (3–15 items, default: 8)
      - Target extension toggles (`.lnk`, `.url`, `.bat`, `.cmd`, `.exe`, `.ps1`)
    - [x] Section 3 "Appearance & Calculator":
      - Launcher window width slider (400px–800px, default: 500px)
      - Font size selector (12px–20px, default: 15px)
      - Calculator clipboard format (Plain raw number `1408` vs Comma-separated `1,408`)
    - [x] Bottom action buttons: "Save & Apply", "Cancel", "Reset to Defaults"

---

### Phase 5: Optimization & Distribution (Completed)
- [x] **Release Binary Optimization**:
  - [x] Configure `profile.release` in `Cargo.toml`: `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`
  - [x] Sub-millisecond cold start (<50ms) and minimal resident RAM (<10MB)
- [x] **Package Distribution (Scoop / Winget / ZIP)**:
  - [x] Standalone portable ZIP distribution
  - [ ] Custom Scoop bucket manifest configuration

---

### Phase 6: Feature Extensions & Utility Commands (Completed)
- [x] **New `/version` Slash Command**:
  - [x] Shows KeyStar version (e.g. `v1.1.0`) in completion candidate list on `/version` or `/ver`
  - [x] Displays native OS version information dialog (`MessageBoxW`) and copies version string to clipboard on Enter

---

### Phase 7: Memory & Backend Optimization (Completed / Measured 2026-11-17)
- [x] **Switch `eframe` Rendering Backend from Default `wgpu` to `glow` (OpenGL) (`Cargo.toml`, `src/ui/mod.rs`)**:
  - **Background**: Process inspection on 2026-11-16 revealed `KeyStar.exe` consumes **285.41 MB** Private Memory because `eframe = "0.37.0"` enables `wgpu` by default, loading heavy DX12/Vulkan/DXC shader compiler DLLs at startup (verified in `clondar-native` benchmark: `wgpu` 293.06 MB $\to$ `glow` 68.45 MB, **-76.6%** reduction).
  - [x] Updated `Cargo.toml` to `eframe = { version = "0.37.0", default-features = false, features = ["clipboard", "default_fonts", "glow", "system_fonts"] }` and explicitly set `Renderer::Glow` in `src/ui/mod.rs`.
  - [x] Transitioned the settings dialog from `show_viewport_immediate` to single-window in-place view switching (`show_in_root`) to avoid the `eframe 0.37.0` (`glow_integration.rs`) multi-viewport GL context panic.
  - [x] Verified frameless window, CJK system font rendering, clipboard integration, settings dialog, and all test suites in release build.
  - [x] Re-measured before/after switching: **Private Memory reduced from 284.78 MB to 45.99 MB (-238.79 MB / -83.9%)**, and **release binary size reduced from 8.40 MB to 5.53 MB (-2.87 MB / -34.2%)**.

---

### Phase 8: Dependency Upgrades, Maintenance & Operations (Not Started)
- [x] **Silent Startup (Hide Input Window on Startup)**:
  - Added `--silent` / `-s` CLI flag support and appended `--silent` to Windows autostart registry entries so KeyStar starts silently in the system tray without showing the input window.
- [x] **Implement Auto-Update Feature (Porting `vivivi`'s `moult-update` Architecture)**:
  - Ported `vivivi`'s `moult-update` engine (v1.4.0–v1.5.0) to `src/updater/`, supporting GitHub Releases version checks, download, and safe self-replacement of the resident binary.
  - **Triggers**: Supports `/update` / `/updatecheck` slash commands and the "Check for Updates" tray menu item (startup background check to be considered later).
  - Includes OS-native TLS certificate verification (`platform-verifier`), Windows system proxy support, and `update.log` output with 256 KiB single-generation rotation.
- [x] **Upgrade `eframe` / `egui` to `0.38+` & Handle Breaking API Changes (`Cargo.toml`, `src/ui/`)**:
  - Upgraded from `eframe 0.37.0` (`glow` backend) to `0.38.1` and verified tests and Clippy pass.

---

## 🎨 GUI Settings Dialog Specification & Wireframe

```text
┌──────────────────────────────────────────────────────────────┐
│  KeyStar Settings                                         ✕  │
├──────────────────────────────────────────────────────────────┤
│ ┌─ General ────────────────────────────────────────────────┐ │
│ │ Global Hotkey:          [ Alt + Space             ▼ ]    │ │
│ │ [x] Launch automatically on Windows startup              │ │
│ └──────────────────────────────────────────────────────────┘ │
│ ┌─ Shortcuts & Search ─────────────────────────────────────┐ │
│ │ Monitored Directories:                                   │ │
│ │  • %USERPROFILE%\commands                                │ │
│ │  • ./shortcuts                                           │ │
│ │  [ + Add Folder... ]  [ Remove Selected ]                │ │
│ │ Max Candidates:   [=======●=============]  8 items       │ │
│ └──────────────────────────────────────────────────────────┘ │
│ ┌─ Appearance & Calculator ────────────────────────────────┐ │
│ │ Window Width:     [============●========]  500 px        │ │
│ │ Font Size:        [========●============]  15 pt         │ │
│ │ Calc Copy Format: (●) Raw Number (1408)  ( ) Comma-sep   │ │
│ └──────────────────────────────────────────────────────────┘ │
│                                                              │
│              [ Reset ]          [ Cancel ]    [ Save & Apply ] │
└──────────────────────────────────────────────────────────────┘
```
