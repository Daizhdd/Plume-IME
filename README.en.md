<div align="center">

<img src="resources/icons/suyan.svg" width="64" alt="Plume IME logo">

# Plume IME · 轻羽输入法

**A fast, minimal, 100% offline Simplified Chinese IME built for Windows developers**

[![Version](https://img.shields.io/badge/version-v0.1.6-0067C0?style=flat-square)](https://github.com/lss1314dks/lyshen-pinyin/releases/tag/v0.1.6)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20(x64%20%26%20x86)-0078D6?style=flat-square)](CONTRIBUTING.md)
[![Stack](https://img.shields.io/badge/built%20with-Rust%20%2B%20GPUI%20%2B%20TSF-EA580C?style=flat-square)](Cargo.toml)
[![Engine](https://img.shields.io/badge/engine-librime%201.18.0%20(Patched)-16A34A?style=flat-square)](patches/librime-1.18.0)
[![Privacy](https://img.shields.io/badge/network-100%25%20Offline-0F766E?style=flat-square)](SECURITY.md)

[简体中文](README.md) · English · [User Guide](docs/guide.md) · [0.1.6 Performance Report (ZH)](docs/performance-optimization-0.1.6.md) · [Build & Contribute](CONTRIBUTING.md) · [Changelog](CHANGELOG.md)

<br>

<img src="docs/preview-ui.png" width="820" alt="Plume IME 0.1.6 UI preview (Practice, Candidate Popup, and Settings)">

</div>

---

## Why Plume IME?

Switching constantly between IDEs, terminals, log files, and chat windows exposes the worst flaws of conventional IMEs: floating toolbars, ad popups, awkward English/Chinese mixed typing, and sudden long-sentence input stalls. **Plume IME** (轻羽输入法, formerly lyshen Pinyin) focuses on doing one job cleanly:

- **Inline Pinyin + Lightweight Candidate Popup**: Unfinished Pinyin stays inline inside your editor; the floating popup shows only candidates. No persistent toolbar, no ads, no cloud calls.
- **Built for Developer Workflows**: Ships with curated developer vocabulary, Git/Cargo commands, and mixed-language terms—type `gitfenzhi` + Space for **Git分支**, `cargotest` for **cargo test** (or Enter to keep `cargotest`), and `3.14` / `12:30` with automatic ASCII separators.
- **Per-Application Mode Memory**: Tap `Shift` to toggle Chinese/English—keep your editor in English and chat apps in Chinese automatically.
- **Sub-Millisecond Long-Sentence Engine (`v0.1.6`)**: Two minimal, reversible `librime 1.18.0` patches plus end-to-end Rust/TSF/GPUI waste elimination bring 120-sentence P95 latency down to **`0.495 ms`** and 180-character stress peaks from `53–104 ms` to **`2.99 ms`** (zero timeouts).
- **Out-of-Process Engine Isolation**: Thin x64/x86 Windows TSF DLLs forward keystrokes over verified Named Pipes to an isolated Rust + GPUI background service so host applications stay responsive and stable.

---

## Key Highlights

| Area | Details |
| --- | --- |
| **Ultra-Low Latency** | 120 sentences P50 `0.19 ms` / P95 `0.50 ms`; 85 dev terms P50 `0.048 ms`; zero engine queries & zero text re-measurement on same-page `Up`/`Down` |
| **Developer Ergonomics** | `85` developer terms + `184` mixed-language entries; clean plain-text commits in terminals; custom phrase support via `phrases.tsv` |
| **Full Pinyin Support** | Full Pinyin, initials (`nh` → 你好, `beijdx` → 北京大学), continuous sentences, 3 independent fuzzy-Pinyin groups, and local user-dict learning |
| **Native-Feel GPUI** | Candidate popup, settings panel, and practice window rendered with [GPUI](https://github.com/zed-industries/zed); automatic Windows light/dark theme & per-monitor HiDPI |
| **100% Local & Private** | Zero telemetry or network dependencies; optional local-only migration script for Microsoft Pinyin personal entries (never bundled in installer) |
| **Auditable & Reversible** | SHA-256 pinned upstream sources/dicts; pass `-OfficialRime` to `scripts/build.ps1` to package unmodified upstream `librime` anytime |

<div align="center">
  <img src="docs/icons-0.1.2.png" width="520" alt="Light and dark mode taskbar icons">
  <br>
  <sub>Taskbar & language bar mode indicators across light and dark Windows themes</sub>
</div>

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

Download `Plume-IME-Setup.exe` from [GitHub Releases](https://github.com/lss1314dks/lyshen-pinyin/releases/tag/v0.1.6) and run it with administrator privileges.

- Keeps **Microsoft Pinyin** installed; no reboot required. Upgrading from **lyshen拼音** is seamless and preserves all settings, phrases, and personal dictionaries.
- Press **`Win + Space`** to select **轻羽输入法**, open Notepad, type `nihao`, and press `Space` to commit **你好**.
- Open **轻羽输入法设置** (Settings) or **轻羽输入法试打** (Practice) from the Start menu to customize page size (5–9), font size, theme, fuzzy Pinyin, learning, and dictionary export.

### Option 2: Build from Source

Prerequisites: Windows 10/11 x64, PowerShell 7, Git, Rustup, Visual Studio C++ desktop tools (x64/x86 MSVC, CMake, Ninja, Windows SDK). See [CONTRIBUTING.md](CONTRIBUTING.md).

```powershell
git clone https://github.com/lss1314dks/lyshen-pinyin.git
cd lyshen-pinyin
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

> See the [User Guide](docs/guide.md) for Microsoft Pinyin personal vocabulary migration (`python scripts/import_microsoft.py --check --apply`), backups, troubleshooting, and uninstallation.

---

## Architecture

```mermaid
flowchart LR
    Host["Host App\n(VS Code / Terminal / Browser)"] --> TSF["Windows TSF\n(x64 & x86 DLL)"]
    TSF -- "Named Pipe IPC\n(Process Verify + Tiered Timeouts)" --> Broker["Rust Broker\n(Session Pool + App Modes)"]
    Broker --> Engine["suyan-engine\n(RimeContext Reuse + Incremental Exact)"]
    Engine --> Rime["librime 1.18.0 (Patched)\n(Zero-Alloc DFS + Dominance Pruning)"]
    Broker -- "Diffed UI State" --> GPUI["GPUI Candidate Popup\n(Cached Width + Single Refresh)"]
    TSF -- "Inline Preedit & Commit" --> Host
```

### Source Map

| Path | Responsibility |
| --- | --- |
| [`platforms/tsf/`](platforms/tsf/src) | Windows x64/x86 TSF TIP: key handling, inline edit sessions, caret anchoring, language bar icon |
| [`crates/core/`](crates/core/src) | Shared IPC protocol, tiered timeout budgets, Named Pipe transport, zero-alloc peer verification, settings |
| [`crates/engine/`](crates/engine/src) | Rust session state machine, C adapter (`RimeContext.menu` reuse), `verify` benchmark & regression CLI |
| [`apps/`](apps/src) | `suyan-server` (Broker + GPUI popup), `suyan-settings` (settings UI), `suyan-playground` (practice UI) |
| [`patches/librime-1.18.0/`](patches/librime-1.18.0) | Two minimal, auditable, reversible performance patches for `librime 1.18.0` |
| [`resources/`](resources) | Rime schemas, developer & mixed-language dicts, light/dark SVG/ICO icons, third-party notices |
| [`scripts/`](scripts) | Dependency pinning, patched `librime` builder, dictionary compiler, sentence comparison, migration, packaging |
| [`installer/`](installer/Suyan.iss) | Inno Setup installer with side-by-side versioned TSF DLL upgrades |

---

## Validation & Documentation

- **[0.1.6 Performance Optimization & Verification Report (ZH)](docs/performance-optimization-0.1.6.md)**: `rime.pdb` stack profiling data, root-cause proof, module-by-module change list, A/B benchmarks, and release SHA-256 digests.
- **[0.1.5 Baseline Verification Report (ZH)](docs/input-verification-0.1.5.md)**: 26/26 checks on both x86 and x64 RichEdit hosts, isolated verification of 4,039 migrated personal entries, and Wanxiang language-model comparison (kept off by default due to latency and regressions).
- **Pending interactive checks**: Case-by-case interactive retesting inside JetBrains IDEs and Windows Terminal remains planned for future updates.

---

## Feedback, Privacy & Credits

- **Issues**: [Open an issue](https://github.com/lss1314dks/lyshen-pinyin/issues) with target app version, keystrokes, and expected output. Use synthetic examples and follow [SECURITY.md](SECURITY.md).
- **Credits**: Powered by [librime 1.18.0](https://github.com/rime/librime), [Rime Ice](https://github.com/iDvel/rime-ice), curated entries from [Wanxiang](https://github.com/amzxyz/rime-wanxiang) and [rime-pinyin-simp](https://github.com/rime/rime-pinyin-simp), [GPUI](https://github.com/zed-industries/zed), and [windows-rs](https://github.com/microsoft/windows-rs). See [NOTICE.md](NOTICE.md) for full attributions.
- **Licensing**: No open-source license has been selected for the original code yet; third-party components and dictionaries retain their original licenses.
