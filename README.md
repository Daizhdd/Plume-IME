<img src="resources/icons/suyan.svg" width="64" alt="浅蓝色 S">

# lyshen拼音

简体中文 · [English](README.en.md) · [使用指南](docs/guide.md) · [构建与开发](CONTRIBUTING.md) · [更新记录](CHANGELOG.md)

lyshen拼音是一款面向 Windows 的本地简体中文输入法，适合在写代码、查日志和聊天之间频繁切换。拼音直接显示在输入框里，浮窗只显示候选词，没有常驻工具栏。

输入 `gitfenzhi`，按空格可提交 **Git分支**。输入 `cargotest`，选词可得到 **cargo test**，按回车则保留 **cargotest**。在终端中，选词只是写入文本。

## 开始使用

当前版本为 **0.1.6**。仓库提供源码，安装包由本地构建生成。准备 x64 Windows、PowerShell 7、Rustup、Visual Studio C++ 桌面开发工具（含 CMake / Ninja）和 Windows SDK，详见[构建指南](CONTRIBUTING.md)。

```powershell
git clone https://github.com/lss1314dks/lyshen-pinyin.git
cd lyshen-pinyin
rustup target add i686-pc-windows-msvc
.\scripts\build.ps1
.\dist\lyshen-Setup.exe
```

> 默认构建会自动应用 [patches/librime-1.18.0](patches/librime-1.18.0) 中的两份极简性能优化补丁并自编 `rime.dll`；如需使用官方预编译 `rime.dll`，可运行 `.\scripts\build.ps1 -OfficialRime`。

安装需要管理员权限。保留微软拼音，用 **Win + 空格** 选中 lyshen拼音。在记事本输入 `nihao`，确认候选出现“你好”，按空格提交。可随时用同一快捷键切回。

## 日常输入

| 操作 | 效果 |
| --- | --- |
| 输入 `nihao` 或 `nh` | 用全拼或简拼输入“你好”，也支持连续输入整句 |
| 单按 Shift | 切换中英文，默认按应用记忆，首次使用中文 |
| 空格 / 数字键 | 提交首选 / 按编号选词，主键盘和小键盘都能选词 |
| 回车 / Esc | 提交原始字母 / 取消当前拼音 |
| 输入 `3.14`、`12:30` | 保留半角分隔符，中文常用标点随模式切换 |

开始菜单中有设置和试打入口。可调整候选数、字号、主题和学习选项。[使用指南](docs/guide.md)介绍个人词表迁移、备份、故障排查和卸载。

## 输入是怎样处理的

Windows TSF 组件负责按键、输入框中的拼音和候选窗。Rust 后台通过 librime 1.18.0 生成候选，GPUI 用于设置与试打。主词库来自雾凇拼音，另有万象、袖珍简化字拼音的精选词条和开发术语。输入转换在本机完成。微软拼音个人词表可自行导入，安装包不含个人词条。

## 验证范围与性能优化

- **0.1.6 性能与稳定性优化**：详见[0.1.6 性能优化方案与验收报告](docs/performance-optimization-0.1.6.md)。通过 `librime 1.18.0` 两份极简补丁（`Table::Query` 零分配原地回溯 DFS + 长输入 `Syllabifier` 逐顶点支配剪枝）与本仓全链路降噪/超时一致性修复，在保持 **120 句整句 100/120、85 开发词 85/85、184 混输词 177/184 首选（184/184 可见提交）及模糊音 0～7 掩码零退化**的前提下，120 句整句引擎 P95 降至 **< 1 ms**，180 字母连续输入峰值从 53～104 ms 降至 **~3 ms**（彻底消除 80 ms 客户端超时风险）。
- **0.1.5 基础功能验收**：[0.1.5 验收记录](docs/input-verification-0.1.5.md)中，32 位和 64 位 RichEdit 宿主各通过 26 项；可选万象模型仍默认关闭。JetBrains IDE 和 Windows Terminal 的逐项交互复测仍待后续版本补齐。

## 反馈与许可

遇到问题可[提交 Issue](https://github.com/lss1314dks/lyshen-pinyin/issues)，请附应用版本、按键顺序和预期结果。请使用虚构例句，参阅[隐私与安全](SECURITY.md)。

原创代码尚未指定开源许可证。第三方代码、词库和模型各自适用其原有许可，详见[来源与署名](NOTICE.md)。
