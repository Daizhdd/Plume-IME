<img src="resources/icons/suyan.svg" width="64" alt="Light blue S">

# lyshen Pinyin

[简体中文](README.md) · English · [User guide](docs/guide.md) · [Build and contribute](CONTRIBUTING.md) · [Changelog](CHANGELOG.md)

lyshen Pinyin is a local Simplified Chinese input method for Windows. It keeps unfinished Pinyin in the text field and shows only candidates in a small popup. There is no persistent toolbar.

Try typing `gitfenzhi` and pressing Space to insert **Git分支**. Type `cargotest` and choose **cargo test**, or press Enter while composing to keep **cargotest**. Selecting a command in a terminal inserts text.

## Get started

Version **0.1.5** is distributed here as source. Build the installer on x64 Windows with PowerShell 7, Rustup, Visual Studio C++ desktop tools and a Windows SDK. See the [build guide](CONTRIBUTING.md) for prerequisites.

```powershell
git clone https://github.com/lss1314dks/lyshen-pinyin.git
cd lyshen-pinyin
rustup target add i686-pc-windows-msvc
.\scripts\build.ps1
.\dist\lyshen-Setup.exe
```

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

## Validation

Both x86 and x64 RichEdit hosts passed 26 checks each in the [0.1.5 report, in Chinese](docs/input-verification-0.1.5.md). The default configuration matched the expected first candidate on 100 of 120 hand-written sentences. The optional Wanxiang model scored 105 but broke nine previously correct cases and increased latency. It remains off by default. JetBrains IDEs and Windows Terminal have not been retested case by case for this version.

## Feedback and licensing

[Open an issue](https://github.com/lss1314dks/lyshen-pinyin/issues) with the app version, keystrokes and expected result. Use synthetic examples and follow the [privacy guidance](SECURITY.md).

No open-source license has been selected for the original code. Third-party components and data retain their respective licenses. See [attributions](NOTICE.md).
