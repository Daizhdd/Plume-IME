<img src="resources/icons/suyan.svg" width="64" alt="Light blue S">

# lyshen Pinyin

[简体中文](README.md) · English · [User guide](docs/guide.md) · [Build and contribute](CONTRIBUTING.md) · [Changelog](CHANGELOG.md)

lyshen Pinyin is a local Simplified Chinese input method for Windows. It keeps unfinished Pinyin in the text field and shows only candidates in a small popup. There is no persistent toolbar.

Try typing `gitfenzhi` and pressing Space to insert **Git分支**. Type `cargotest` and choose **cargo test**, or press Enter while composing to keep **cargotest**. Selecting a command in a terminal inserts text.

## Get started

Version **0.1.6** is distributed here as source. Build the installer on x64 Windows with PowerShell 7, Rustup, Visual Studio C++ desktop tools (including CMake/Ninja) and a Windows SDK. See the [build guide](CONTRIBUTING.md) for prerequisites.

```powershell
git clone https://github.com/lss1314dks/lyshen-pinyin.git
cd lyshen-pinyin
rustup target add i686-pc-windows-msvc
.\scripts\build.ps1
.\dist\lyshen-Setup.exe
```

> By default, `build.ps1` compiles `librime 1.18.0` with two minimal performance patches from [patches/librime-1.18.0](patches/librime-1.18.0). Pass `-OfficialRime` to package the unmodified upstream `rime.dll` instead.

Installation requires administrator privileges. Keep Microsoft Pinyin installed. Press **Win + Space** to select **lyshen拼音**. In Notepad, type `nihao`, look for 你好 and press Space to commit it. Use the same shortcut to switch back.

## Typing

| Action | Result |
| --- | --- |
| Type `nihao` or `nh` | Enter 你好 with full Pinyin or initials. Continuous sentence input is also supported. |
| Tap Shift | Toggle Chinese and English. New apps start in Chinese and remember their mode by default. |
| Space or a candidate number | Commit the first or numbered choice. Both the number row and numeric keypad work. |
| Enter or Esc during composition | Commit the original letters or cancel composition. |
| Type `3.14` or `12:30` | Keep ASCII separators while using Chinese punctuation elsewhere. |

The Start menu provides settings and a practice window. Adjust the candidate count, font size, theme and learning preferences there. See the [user guide](docs/guide.md) for migration, backups, troubleshooting and removal.

## How it works

Windows Text Services Framework (TSF) components handle keys, inline composition and the candidate window. A Rust server uses librime 1.18.0 to generate candidates locally. GPUI powers settings and the practice window. Rime Ice supplies the main dictionaries, supplemented by selected Wanxiang and Pinyin Simplified entries and developer vocabulary. Importing personal Microsoft Pinyin entries is optional. The installer contains no personal entries.

## Validation & Performance

- **0.1.6 performance & stability release**: See the [0.1.6 optimization & verification report, in Chinese](docs/performance-optimization-0.1.6.md). Two minimal, reversible `librime 1.18.0` patches (zero-allocation DFS `Table::Query` and per-vertex dominance pruning in `Syllabifier` for long inputs) combined with Rust/TSF/Broker/GPUI waste elimination and timeout-consistency fixes cut 120-sentence engine P95 latency to **< 1 ms** and 180-character stress peaks from 53–104 ms down to **~3 ms** (zero timeouts), while preserving **100/120 sentences**, **85/85 developer terms**, **184/184 mixed-language commits**, and fuzzy masks `0..7` parity.
- **0.1.5 baseline validation**: Both x86 and x64 RichEdit hosts passed 26 checks each in the [0.1.5 report, in Chinese](docs/input-verification-0.1.5.md). The optional Wanxiang model remains off by default. Case-by-case interactive retesting in JetBrains IDEs and Windows Terminal remains pending.

## Feedback and licensing

[Open an issue](https://github.com/lss1314dks/lyshen-pinyin/issues) with the app version, keystrokes and expected result. Use synthetic examples and follow the [privacy guidance](SECURITY.md).

No open-source license has been selected for the original code. Third-party components and data retain their respective licenses. See [attributions](NOTICE.md).
