# 构建与贡献 · Build and contribute

[中文](README.md) · [English](README.en.md) · [操作指南 / User guide](docs/guide.md)

## 环境 · Prerequisites

- Windows x64，PowerShell 7，Git，Rustup。使用 x64 MSVC 默认工具链，版本由 [rust-toolchain.toml](rust-toolchain.toml) 固定。
- Visual Studio Build Tools，选择“使用 C++ 的桌面开发”，包含 x64/x86 MSVC、Windows SDK 和资源编译器。
- 首次构建需要联网。Python 仅用于可选的词表处理。

Use x64 Windows, PowerShell 7, Git and Rustup with the x64 MSVC host. Install the Visual Studio Desktop development with C++ workload including x86/x64 compilers and the Windows SDK. The first build needs network access. Python is optional for dictionary tools.

## 从源码构建 · Build from source

从仓库根目录运行 / Run from the repository root.

```powershell
rustup show active-toolchain
rustup target add i686-pc-windows-msvc
.\scripts\build.ps1
Get-FileHash .\dist\Plume-IME-Setup.exe -Algorithm SHA256
```

[依赖脚本](scripts/dependencies.ps1)下载并校验 librime、雾凇拼音、Inno Setup 和许可文件。[librime 补丁构建脚本](scripts/build-librime.ps1)基于官方 `librime 1.18.0` 源码与固定依赖应用 [patches/librime-1.18.0](patches/librime-1.18.0) 并编译优化版 `rime.dll`（传 `-OfficialRime` 可一键回退官方预编译库）。[构建脚本](scripts/build.ps1)编译词库、图标、64 位程序和两种位数的 TSF 组件，再生成安装包。修改词表或方案后运行完整构建。仅修改 Rust 时可用 `-SkipData` 复用已有词库。

The dependency script downloads pinned artifacts and checks their digests. `scripts/build-librime.ps1` applies the minimal patches under `patches/librime-1.18.0` to upstream `librime 1.18.0` (pass `-OfficialRime` to `build.ps1` to use the unmodified upstream DLL). The build compiles dictionaries, icons, x64 apps and both TSF architectures, then packages the installer. Use `-SkipData` only when reusing unchanged compiled dictionaries. Building does not register the IME.

## 代码导航 · Source map

| 路径 / Path | 职责 / Responsibility |
| --- | --- |
| [platforms/tsf](platforms/tsf/src) | Windows 注册、按键、组合文本、候选窗 / Registration, keys, composition and candidate UI |
| [crates/core](crates/core/src) | 设置、按键规则、进程通信 / Settings, key rules and IPC |
| [crates/engine](crates/engine/src) | Rust 会话和 librime C 接口 / Rust sessions and librime adapter |
| [apps](apps/src) | 后台、设置与试打 / Server, settings and practice apps |
| [resources](resources) | 方案、词条、图标和署名 / Schemas, vocabulary, icons and credits |
| [installer](installer/Suyan.iss) | 安装、升级和卸载 / Installation, upgrades and removal |

历史名称 `suyan` 保留在内部包名和数据目录中。The internal name `suyan` remains in package names and data paths for compatibility.

## 验证改动 · Verification

```powershell
cargo test --locked -p suyan-core
```

完整构建在打包前自动运行 [候选回归门禁](scripts/test-candidates.ps1)：隔离测试目录、Release 测试和 120 句公开语料（首选至少 100 句，见[基线](docs/performance-optimization-0.1.6.md)）。引擎集成测试需要已编译的词库。用 [Windows 宿主清单](docs/windows-regression.md) 单独记录真实应用结果。

The build runs release tests and a public corpus gate before packaging. Engine integration tests require compiled dictionaries. Record real app results separately using the [Windows checklist](docs/windows-regression.md).

完整构建后，在单独的 PowerShell 窗口使用隔离目录检查候选。退出窗口后环境变量失效。

After a full build, run candidate checks in a separate PowerShell session with isolated data. Close that session afterwards.

```powershell
$env:SUYAN_HOME = Join-Path $PWD ".cache\manual-check"
$env:SUYAN_DATA = Join-Path $PWD "build\data"
.\build\verify.exe 0 nihao nh gitfenzhi cargotest
```

整句对比使用[测试语料](docs/sentences.tsv)和[补充语料](docs/sentences-extra.tsv)。可用 [compare-sentences.ps1](scripts/compare-sentences.ps1) 的 `-Model` 参数指定匹配[固定摘要](scripts/env.ps1)的本地模型。模型不随仓库提供。

For optional sentence comparisons pass a local model matching the pinned digest to the comparison script via `-Model`. The model is excluded from Git. Keep evaluation sentences out of the dictionaries.

提交时说明改动、复现步骤和验证环境。涉及 TSF 时分别记录两种位数的宿主结果和真实应用结果。更新词库需注明来源及许可。禁止提交私人词表。

Describe the change, reproduction steps and test environment. Report host tests separately from real app checks for TSF changes. Credit dictionary sources and licenses. Keep personal data out of commits.
