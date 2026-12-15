<div align="center">

<img src="resources/icons/suyan.svg" width="64" alt="Plume IME feather logo">

# Plume IME · 轻羽输入法

**Feather-light, sub-millisecond, 100% offline Simplified Chinese IME built for Windows developers**

[![Version](https://img.shields.io/github/v/release/lss1314dks/Plume-IME?color=0067C0?style=flat-square)](https://github.com/lss1314dks/Plume-IME/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20(x64%20%26%20x86)-0078D6?style=flat-square)](CONTRIBUTING.md)
[![Stack](https://img.shields.io/badge/built%20with-Rust%20%2B%20GPUI%20%2B%20TSF-EA580C?style=flat-square)](Cargo.toml)
[![Engine](https://img.shields.io/badge/engine-librime%201.18.0%20(Patched)-16A34A?style=flat-square)](patches/librime-1.18.0)
[![Privacy](https://img.shields.io/badge/typing-offline-0F766E?style=flat-square)](SECURITY.md)

[简体中文](README.md) · English · [Refactored UI](#refactored-gpui-interface--customization) · [Benchmarks](#v016-benchmark-results) · [Quick Start](#quick-start) · [User Guide](docs/guide.md) · [Perf Report (ZH)](docs/performance-optimization-0.1.6.md) · [Changelog](CHANGELOG.md)

<br>

<img src="docs/preview-ui.png" width="880" alt="Plume IME refactored native GPUI Settings Center: Light Input Settings and Dark Appearance with live candidate preview">

<sub>Newly refactored native GPUI Settings Center: Light Input Settings (left) and Dark Candidate Appearance with live preview (right)</sub>

</div>

---

## Why Plume IME?

Switching constantly between IDEs, terminals, log files, and chat windows exposes the worst flaws of conventional IMEs: floating toolbars, ad popups, awkward mixed-language typing, cluttered preference dialogs, and sudden long-sentence stalls. **Plume IME** (轻羽输入法, formerly lyshen Pinyin) focuses on keeping Windows Chinese typing clean, predictable, and effortlessly fast:

| Highlight | Details |
| --- | --- |
| **Distraction-Free Inline Input** | Unfinished Pinyin stays inline at your caret; the floating popup shows only candidates—no persistent toolbar, no ads, no telemetry or network calls while typing |
| **Refactored Native GPUI Design** | Modern two-column Fluent-inspired Settings Center with Light / Dark / System themes, 5–9 candidates per page, 14–22 px font sizing, and live candidate bar preview |
| **Built-In Dictionary & Phrase Tools** | Drag-and-drop UTF-8 TXT / TSV dictionary imports (up to 16 MB/file, auto-Pinyin generation, per-source management & merged export) plus a built-in custom phrase editor |
| **Built for Developer Workflows** | `85` developer terms + `184` mixed-language entries (`gitfenzhi` → **Git分支**, `cargotest` → **cargo test**, Enter keeps raw ASCII); automatic ASCII punctuation in `3.14` and `12:30` |
| **Per-Application Mode Memory** | Tap `Shift` to toggle Chinese/English—your IDE stays English while browsers and chat apps stay Chinese automatically |
| **Sub-Millisecond Engine (`v0.1.6`)** | Two minimal, reversible `librime 1.18.0` patches + end-to-end waste elimination bring 120-sentence P95 down to **`0.495 ms`** and 180-char stress peaks to **`2.99 ms`** (zero timeouts) |

---

## Refactored GPUI Interface & Customization

The Settings Center has been redesigned from the ground up in [GPUI](https://github.com/zed-industries/zed) into a four-tab desktop workspace with crisp HiDPI typography, native light/dark styling, inline help modals, and real-time feedback:

<div align="center">

<img src="docs/preview-gallery.png" width="880" alt="Plume IME Fuzzy Pinyin and Drag-and-Drop Dictionary Management UI">

<sub>Left: Fuzzy Pinyin master toggle & example pills · Right: Drag-and-drop multi-source Dictionary Manager</sub>

</div>

<br>

| Settings Tab | Capabilities |
| --- | --- |
| **Input Settings (`输入设置`)** | • **Input habits**: per-app Chinese/English memory, Chinese punctuation toggle, quick link to fuzzy Pinyin status<br>• **Vocabulary habits**: local frequency learning toggle (built-in `?` dialog to copy/open `rime_ice.userdb`), built-in **Custom Phrase Editor** with live validation & entry count<br>• One-click **Reload** and safe **Reset to Defaults** (preserves imported dictionaries and custom phrases) |
| **Fuzzy Pinyin (`模糊音`)** | • Dedicated **master toggle** that remembers your selected groups when turned off and restores them when re-enabled<br>• Independent toggles for **retroflex** (`z↔zh c↔ch s↔sh`), **nasals** (`an↔ang en↔eng in↔ing`), and **n/l** (`n↔l`) with clear example pills; exact matches always rank first |
| **Appearance (`候选外观`)** | • Configure **5–9** candidates per page, **14–22 px** font size, and **System / Light / Dark** color themes<br>• Built-in **live candidate bar preview** that updates immediately as you adjust every option |
| **Dictionaries (`词库管理`)** | • Drag-and-drop or multi-select UTF-8 `.txt` / `.tsv` files (up to 16 MB each); plain word lists auto-generate Pinyin, and polyphones accept `word<Tab>pinyin` or Rime export format<br>• Stored independently per source under `imports/` with detail inspection & safe deletion (never modifies original files or unrelated sources)<br>• One-click **Export Learned Vocabulary** (Rime format) or **Export Merged Dictionaries** (deduplicated) |

<details>
<summary><b>View taskbar & language bar mode indicators (Light / Dark Windows themes)</b></summary>

<div align="center">
  <br>
  <img src="docs/icons-0.1.2.png" width="480" alt="Light and dark mode taskbar icons">
  <br>
  <sub>Taskbar & language bar mode indicators across light and dark Windows themes</sub>
</div>

</details>

---

## `v0.1.6` Benchmark Results

Measured on Windows x64 (Intel Core i5-11400H, isolated `SUYAN_HOME`, 8 candidates per page) comparing unmodified `librime 1.18.0` (`v0.1.5`) against the final packaged `v0.1.6` build (`build/verify.exe` + `build/rime.dll`):

| Corpus | Metrics | `v0.1.5` Baseline | `v0.1.6` Final Build | Speedup |
| --- | --- | ---: | ---: | ---: |
| **120 Sentences** (`3,496` keys) | P95 / P99 / Max | `5.609 / 9.925 / 16.527 ms` | **`0.495 / 0.696 / 1.990 ms`** | **11.3× / 14.3× / 8.3×** |
| **85 Developer Terms** (`856` keys) | P95 / P99 / Max | `1.834 / 4.139 / 7.798 ms` | **`0.559 / 1.142 / 1.573 ms`** | **3.3× / 3.6× / 5.0×** |
| **184 Mixed-Language Terms** (`1,720` keys) | P95 / P99 / Max | `3.503 / 5.938 / 12.454 ms` | **`1.213 / 1.887 / 4.145 ms`** | **2.9× / 3.1× / 3.0×** |
| **180-Char Stress Test** (`180` keys) | Total / Tail Peak | `2,335.6 ms` / `53–104 ms` | **`285.3 ms` / `2.99 ms`** | **8.2× / 18–35× (0 timeouts)** |
| **Correctness Parity** | Top-1 & Diffs | `100/120` · `85/85` · `184/184` | **Exact match · `0` diffs on fuzzy `0..7`** | **Zero regressions** |

<details>
<summary><b>Under the hood: what changed in v0.1.6</b></summary>

1. **Two minimal `librime 1.18.0` patches ([patches/librime-1.18.0](patches/librime-1.18.0))**:
   - `0001-table-query-zero-alloc-dfs.patch`: replaces BFS `std::queue<pair<size_t, TableQuery>>` in `Table::Query` with a zero-allocation in-place 3-level DFS, short-circuits empty trie nodes, and removes duplicate `find_node` binary searches (100% bit-exact output).
   - `0002-syllabifier-per-vertex-dominance.patch`: applies per-vertex dominance pruning in `Syllabifier::BuildSyllableGraph` for long inputs (`farthest > 8`) so a single bare trailing initial no longer unlocks `kAbbreviation` explosions across the entire already-covered normal-spelling prefix, while keeping short inputs (`<= 8` chars) 100% unchanged.
2. **P0 Timeout & State-Consistency Fixes**: dedicated `Action::Focus` timeout budget (`500ms/600ms`), `had_session` tracking in TSF so timeout resets still emit `Action::Blur`, and periodic 30s broker session reclamation.
3. **Hot-Path Waste Elimination**: page-0 `RimeContext.menu` reuse, zero-query same-page `Up`/`Down`/`Prev`, incremental fuzzy `exact_rank` sync, zero-allocation ASCII server path verification, skipped unchanged TSF rewrites & redundant `Action::Hide` round-trips, and GPUI width caching + single-pass refresh.

Full details (in Chinese): [docs/performance-optimization-0.1.6.md](docs/performance-optimization-0.1.6.md)

</details>

---

## Quick Start

### Option 1: Install Prebuilt Setup (Recommended)

Download `Plume-IME-Setup.exe` from [GitHub Releases](https://github.com/lss1314dks/Plume-IME/releases/latest) and run it with administrator privileges.

Starting with 0.1.10, choose 检查更新 in Settings to check GitHub for stable releases. Confirm to download and verify the installer with SHA-256. Setup restarts the IME service. Reopen any applications still using the previous input module. Older versions require one manual upgrade.

- **Keeps Microsoft Pinyin & needs no reboot**: press **`Win + Space`** to select **轻羽输入法**, open Notepad, type `nihao`, and press `Space` to commit **你好**.
- **Lossless in-place upgrade**: existing **lyshen拼音** users can install directly over their current installation while keeping all settings, phrases, and personal dictionaries.
- **Included desktop tools**: open **轻羽输入法设置** (Settings) or **轻羽输入法试打** (Practice) from the Start menu.

### Option 2: Build from Source

Prerequisites: Windows 10/11 x64, PowerShell 7, Git, Rustup, Visual Studio C++ desktop tools (x64/x86 MSVC, CMake, Ninja, Windows SDK). See [CONTRIBUTING.md](CONTRIBUTING.md).

```powershell
git clone https://github.com/lss1314dks/Plume-IME.git
cd Plume-IME
rustup target add i686-pc-windows-msvc

# Full build (builds patched librime 1.18.0 + dictionaries + x64/x86 installer)
.\scripts\build.ps1

# Fast Rust-only rebuild reusing compiled dictionaries
.\scripts\build.ps1 -SkipData

# Optional: package unmodified upstream prebuilt rime.dll instead
.\scripts\build.ps1 -OfficialRime

# Launch installer
.\dist\Plume-IME-Setup.exe
```

---

## Everyday Shortcuts

| Shortcut / Input | Behavior | Examples |
| --- | --- | --- |
| **Full / Initial / Sentence** | Continuous Pinyin with mixed full & initial spelling | `nihao` / `nh` → 你好, `beijdx` → 北京大学 |
| **Developer & Mixed Terms** | `Space`/digit commits formatted term; `Enter` keeps raw ASCII | `gitfenzhi` → **Git分支**, `cargotest` → **cargo test**, `mcpfuwuqi` → **MCP服务器** |
| **Tap `Shift`** | Toggle Chinese / English (remembered per app) | English in IDE, Chinese in chat |
| **`Space` / `1-9` / Numpad** | Commit highlighted choice or pick by number | Numpad types digits when idle, picks candidates while composing |
| **`Enter` / `Esc`** | Commit raw input / cancel composition | Keep raw commands intact in terminals |
| **`↑` `↓` / `-` `=` / `PgUp` `PgDn`** | Move highlight / turn candidate pages | Zero engine re-query & zero layout churn on same-page moves |
| **`Ctrl + .` / `Shift + Space`** | Toggle Chinese punctuation / full-width | Preserves ASCII `.` and `:` in `3.14` and `12:30` |

> See the [User Guide](docs/guide.md) for custom phrase syntax, dictionary import formats, Microsoft Pinyin personal vocabulary migration (`python scripts/import_microsoft.py --check --apply`), backups, and uninstallation.

---

## Architecture

<div align="center">

<img src="docs/architecture-en.svg" width="880" alt="Plume IME system architecture diagram showing Host Process, Windows TSF, Named Pipe IPC, isolated Rust + GPUI service, patched librime 1.18.0, 4-tab Settings Center, and 100% local offline storage">

</div>

### Source Map

| Path | Responsibility |
| --- | --- |
| [`platforms/tsf/`](platforms/tsf/src) | Windows x64/x86 TSF TIP: key handling, inline edit sessions, caret anchoring, language bar icon |
| [`crates/core/`](crates/core/src) | Shared IPC protocol, tiered timeouts, zero-alloc peer verification, settings, imported dictionary storage (`dictionaries.rs`) |
| [`crates/engine/`](crates/engine/src) | Rust session state machine, C adapter (`RimeContext.menu` reuse), custom phrase & import integration, `verify` CLI |
| [`apps/`](apps/src) | `suyan-server` (Broker + GPUI popup), `suyan-settings` (4-tab Settings Center + `settings/` dictionary & phrase modules), `suyan-playground` |
| [`patches/librime-1.18.0/`](patches/librime-1.18.0) | Two minimal, auditable, reversible performance patches for `librime 1.18.0` |
| [`resources/`](resources) | Rime schemas, developer & mixed-language dicts, feather SVG/ICO icons, third-party notices |
| [`scripts/`](scripts) | Dependency pinning, patched `librime` builder, dictionary compiler, sentence comparison, migration, packaging |
| [`installer/`](installer/Suyan.iss) | Inno Setup installer with side-by-side versioned TSF DLL upgrades & lossless migration |

---

## Documentation, Privacy & Credits

- **Reports**: [0.1.6 Performance Optimization & Verification Report (ZH)](docs/performance-optimization-0.1.6.md) · [0.1.5 Baseline Verification Report (ZH)](docs/input-verification-0.1.5.md) (case-by-case interactive retesting inside JetBrains IDEs and Windows Terminal remains planned for future updates)
- **Issues**: [Open an issue](https://github.com/lss1314dks/Plume-IME/issues) with target app version, keystrokes, and expected output. Use synthetic examples and follow [SECURITY.md](SECURITY.md).
- **Credits**: Powered by [librime 1.18.0](https://github.com/rime/librime), [Rime Ice](https://github.com/iDvel/rime-ice), curated entries from [Wanxiang](https://github.com/amzxyz/rime-wanxiang) and [rime-pinyin-simp](https://github.com/rime/rime-pinyin-simp), [GPUI](https://github.com/zed-industries/zed), [windows-rs](https://github.com/microsoft/windows-rs), and [pinyin](https://crates.io/crates/pinyin). See [NOTICE.md](NOTICE.md) for full attributions.
- **Licensing**: No open-source license has been selected for the original code yet; third-party components and dictionaries retain their original licenses.
