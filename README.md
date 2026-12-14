<div align="center">

<img src="resources/icons/suyan.svg" width="64" alt="轻羽输入法 (Plume IME) 图标">

# 轻羽输入法 · Plume IME

**面向 Windows 开发者的极速、克制、100% 本地离线简体中文输入法**

[![Version](https://img.shields.io/badge/version-v0.1.6-0067C0?style=flat-square)](https://github.com/lss1314dks/lyshen-pinyin/releases/tag/v0.1.6)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20(x64%20%26%20x86)-0078D6?style=flat-square)](CONTRIBUTING.md)
[![Stack](https://img.shields.io/badge/built%20with-Rust%20%2B%20GPUI%20%2B%20TSF-EA580C?style=flat-square)](Cargo.toml)
[![Engine](https://img.shields.io/badge/engine-librime%201.18.0%20(Patched)-16A34A?style=flat-square)](patches/librime-1.18.0)
[![Privacy](https://img.shields.io/badge/network-100%25%20Offline-0F766E?style=flat-square)](SECURITY.md)

简体中文 · [English](README.en.md) · [使用指南](docs/guide.md) · [0.1.6 性能优化报告](docs/performance-optimization-0.1.6.md) · [构建与开发](CONTRIBUTING.md) · [更新记录](CHANGELOG.md)

<br>

<img src="docs/preview-ui.png" width="820" alt="轻羽输入法 (Plume IME) 0.1.6 界面预览（试打、候选浮窗与设置）">

</div>

---

## 为什么做轻羽输入法（Plume IME）？

在 IDE、终端、日志排查和即时聊天之间高频切换时，传统输入法常常存在**弹窗广告、工具栏遮挡、英文/命令混输别扭、长句偶发卡顿**等痛点。**轻羽输入法（Plume IME，原名 lyshen拼音）** 专注于把一件事做到极致：

- **内联拼音 + 极简候选浮窗**：未上屏拼音直接留在光标处，浮窗只呈现候选词，无常驻状态栏、无广告、无联网请求。
- **为开发者顺手打磨**：原生收录开发工具、Git/Cargo 命令与中英混输词条——敲 `gitfenzhi` 空格得 **Git分支**，敲 `cargotest` 选 **cargo test**、回车保留 `cargotest`；数字后的 `3.14`、`12:30` 自动保持半角符号。
- **按应用记忆中英文**：单按 `Shift` 瞬切中英文，编辑器保持英文、聊天窗口保持中文，互不干扰。
- **亚毫秒级长句响应（`v0.1.6`）**：通过 `librime 1.18.0` 两份极简可回退核心补丁 + 全链路零浪费优化，120 条整句引擎 P95 压至 **`0.495 ms`**，180 字母连续长输入峰值从 `53～104 ms` 降至 **`2.99 ms`**（零超时）。
- **独立后台隔离**：32/64 位 Windows TSF 组件仅做轻量文本交互，Rime 引擎与 GPUI 渲染运行在独立 Rust 进程中，不拖慢宿主应用。

---

## 核心特性一览

| 维度 | 特性说明 |
| --- | --- |
| **极速输入** | 120 整句 P50 `0.19 ms` / P95 `0.50 ms`；85 开发词 P50 `0.048 ms`；同页方向键选词零引擎查询、零重复测量 |
| **开发友好** | 内置 `85` 条开发术语 + `184` 条中英混输词；终端选词纯文本写入；支持自定义短语 `phrases.tsv` |
| **完整拼音能力** | 全拼、简拼（`nh` → 你好、`beijdx` → 北京大学）、整句连打、3 组独立模糊音开关、本地用户词频学习 |
| **原生质感 UI** | 基于 [GPUI](https://github.com/zed-industries/zed) 绘制候选窗、设置面板与独立试打窗口，自动适配 Windows 深色/浅色主题与多屏高 DPI |
| **隐私与可控** | 100% 本机离线运行；提供独立脚本安全迁移本机微软拼音自学习词表，安装包不含任何个人数据 |
| **可审计可回退** | 词库、依赖与补丁全部 SHA-256 锁定；支持 `-OfficialRime` 一键回退官方未修改 `librime` |

<div align="center">
  <img src="docs/icons-0.1.2.png" width="520" alt="浅色与深色任务栏模式图标">
  <br>
  <sub>浅色 / 深色系统主题下的托盘与语言栏模式图标示意（品牌图标 · 中 · A）</sub>
</div>

---

## `v0.1.6` 性能实测对比

在 Windows x64（i5-11400H，隔离 `SUYAN_HOME`、每页 8 候选）上，对比官方 `librime 1.18.0`（`v0.1.5`）与 `v0.1.6` 最终打包产物（`build/verify.exe` + `build/rime.dll`）：

| 测试集 | 指标 | `v0.1.5` 官方基线 | `v0.1.6` 最终打包版 | 提速倍数 |
| --- | --- | ---: | ---: | ---: |
| **120 条日常与开发整句** (`3,496` 键) | P95 / P99 / Max | `5.609 / 9.925 / 16.527 ms` | **`0.495 / 0.696 / 1.990 ms`** | **11.3× / 14.3× / 8.3×** |
| **85 条开发术语** (`856` 键) | P95 / P99 / Max | `1.834 / 4.139 / 7.798 ms` | **`0.559 / 1.142 / 1.573 ms`** | **3.3× / 3.6× / 5.0×** |
| **184 条中英混输词** (`1,720` 键) | P95 / P99 / Max | `3.503 / 5.938 / 12.454 ms` | **`1.213 / 1.887 / 4.145 ms`** | **2.9× / 3.1× / 3.0×** |
| **180 字母极限压测** (`180` 键) | 总耗时 / 尾键峰值 | `2,335.6 ms` / `53～104 ms` | **`285.3 ms` / `2.99 ms`** | **8.2× / 18～35×（0 超时）** |
| **正确性与兼容性** | 命中 & 差分 | 整句 `100/120` · 开发 `85/85` · 混输 `184/184` | **完全保持 · 模糊音 `0..7` 零差异** | **零退化** |

<details>
<summary><b>展开查看 v0.1.6 关键优化原理（完整数据见性能优化报告）</b></summary>

1. **`librime 1.18.0` 两份极简补丁（[patches/librime-1.18.0](patches/librime-1.18.0)）**：
   - `0001-table-query-zero-alloc-dfs.patch`：将 `Table::Query` 原本每步深拷贝 4 个 `std::vector` 的 BFS 改为单例原地回溯 3 层 DFS，空节点提前返回并合并重复二分查找，消除 42%～52% 的堆分配开销（100% 比特级等价）。
   - `0002-syllabifier-per-vertex-dominance.patch`：修复 `Syllabifier::BuildSyllableGraph` 对长输入（`farthest > 8`）因尾部单个裸声母抬升全局阈值而放开整句前半段 `kAbbreviation` 爆炸的问题；短输入（`<= 8` 字母）严格保留原行为。
2. **P0 超时预算与状态一致性**：`Action::Focus` 独立超时预算（`500ms/600ms`），修复 TSF 超时重置漏发 `Action::Blur` 导致的孤儿会话与候选窗残留，Broker 增加每 30 秒周期维护。
3. **热路径零浪费**：第 0 页复用 `RimeContext.menu`、同页 `Up/Down/Prev` 零引擎查询、模糊音 `exact_rank` 增量同步、TSF 跳过无变化重绘与冗余 `Action::Hide`、GPUI 缓存候选宽度并消除双重刷新。

详见：[docs/performance-optimization-0.1.6.md](docs/performance-optimization-0.1.6.md)

</details>

---

## 快速开始

### 方式一：直接安装（推荐）

前往 [GitHub Releases](https://github.com/lss1314dks/lyshen-pinyin/releases/tag/v0.1.6) 下载最新的 `Plume-IME-Setup.exe` 并以管理员权限运行安装。

- 安装过程**保留系统原有的微软拼音**，无需重启即可使用；已安装旧版 **lyshen拼音** 的用户可直接覆盖安装，完整保留配置、短语与个人词库。
- 按 **`Win + 空格`** 切换到 **轻羽输入法**，在记事本输入 `nihao` 按空格上屏“你好”即验证完成。
- 开始菜单内置 **轻羽输入法设置**（候选数 5～9、字号、主题、模糊音、学习开关、词库导出）与 **轻羽输入法试打**。

### 方式二：从源码本地构建

环境要求：Windows 10/11 x64、PowerShell 7、Git、Rustup、Visual Studio C++ 桌面开发工具（含 x64/x86 MSVC、CMake、Ninja 与 Windows SDK），详见 [CONTRIBUTING.md](CONTRIBUTING.md)。

```powershell
git clone https://github.com/lss1314dks/lyshen-pinyin.git
cd lyshen-pinyin
rustup target add i686-pc-windows-msvc

# 完整构建（自动应用 librime 性能补丁 + 编译词库 + 打包 x64/x86 安装包）
.\scripts\build.ps1

# 仅修改 Rust 代码时复用已有词库
.\scripts\build.ps1 -SkipData

# 如需改用上游未修改的官方预编译 rime.dll
.\scripts\build.ps1 -OfficialRime

# 启动安装向导
.\dist\Plume-IME-Setup.exe
```

---

## 日常输入与快捷键

| 操作 | 效果 | 示例 |
| --- | --- | --- |
| **全拼 / 简拼 / 整句** | 连续输入拼音，支持全简混输与长句连打 | `nihao` / `nh` → 你好，`beijdx` → 北京大学 |
| **开发术语与混输** | 空格/数字提交格式化词条，回车提交原始字母 | `gitfenzhi` → **Git分支**，`cargotest` → **cargo test**，`mcpfuwuqi` → **MCP服务器** |
| **单按 `Shift`** | 切换中 / 英文模式（默认按应用记忆） | 编辑器保持英文，微信保持中文 |
| **`Space` / `1-9` / 小键盘** | 提交当前高亮候选 / 按编号选词 | 无候选时小键盘直接输数字，有候选时按编号选词 |
| **`Enter` / `Esc`** | 提交原始字母 / 取消当前组合 | 命令行敲英文路径直接回车不打断 |
| **`↑` `↓` / `-` `=` / `PgUp` `PgDn`** | 同页移动高亮 / 候选翻页 | 同页移动零引擎重算、零窗口闪烁 |
| **`Ctrl + .` / `Shift + Space`** | 切换中英文标点 / 全半角 | `3.14`、`12:30` 自动保持半角小数点与冒号 |

> 更多设置、微软拼音个人自学习词表迁移（`python scripts/import_microsoft.py --check --apply`）、备份与卸载步骤请参阅 [使用指南](docs/guide.md)。

---

## 系统架构

```mermaid
flowchart LR
    Host["宿主应用\n(VS Code / 终端 / 浏览器)"] --> TSF["Windows TSF\n(x64 & x86 DLL)"]
    TSF -- "Named Pipe IPC\n(进程身份校验 + 分级超时)" --> Broker["Rust Broker\n(会话池 + 状态记忆)"]
    Broker --> Engine["suyan-engine\n(RimeContext 复用 + 增量 exact)"]
    Engine --> Rime["librime 1.18.0 (Patched)\n(零分配 DFS + 逐顶点支配剪枝)"]
    Broker -- "有状态差量更新" --> GPUI["GPUI 候选浮窗\n(宽度缓存 + 单次重绘)"]
    TSF -- "内联 Preedit & Commit" --> Host
```

### 代码导航

| 路径 | 职责 |
| --- | --- |
| [`platforms/tsf/`](platforms/tsf/src) | Windows 32/64 位 TSF 组件：按键拦截、内联编辑会话、光标锚点定位、语言栏图标 |
| [`crates/core/`](crates/core/src) | 共享协议、分级超时预算、Named Pipe IPC、零分配服务端进程校验、配置读写 |
| [`crates/engine/`](crates/engine/src) | Rust 输入会话状态机、C 适配层（`RimeContext.menu` 复用）、`verify` 基准与回归工具 |
| [`apps/`](apps/src) | `suyan-server`（Broker + GPUI 候选窗）、`suyan-settings`（设置面板）、`suyan-playground`（试打窗） |
| [`patches/librime-1.18.0/`](patches/librime-1.18.0) | 两份极简、可独立审阅/回退的 `librime 1.18.0` 性能补丁 |
| [`resources/`](resources) | Rime 方案、开发词表、混输词表、深浅色 SVG/ICO 图标与许可声明 |
| [`scripts/`](scripts) | 依赖校验、`librime` 补丁构建、词库部署、整句对比、微软词表迁移与一键打包脚本 |
| [`installer/`](installer/Suyan.iss) | Inno Setup 打包脚本（支持无重启热升级 TSF DLL 与旧版迁移） |

---

## 验证范围与文档索引

- **[0.1.6 性能优化方案与验收报告](docs/performance-optimization-0.1.6.md)**：完整的 `rime.pdb` 栈采样数据、算法根因分析、全链路改动明细、实测对比表与产物 SHA-256。
- **[0.1.5 基础功能验收记录](docs/input-verification-0.1.5.md)**：32 位与 64 位 RichEdit 宿主各 26 项集成测试、微软拼音 4,039 条个人词表隔离迁移验证、万象语法模型对照实验（因延迟与退步项默认关闭）。
- **待补齐项**：JetBrains IDE 与 Windows Terminal 的逐项交互实机复测仍将在后续版本持续补齐。

---

## 反馈、隐私与致谢

- **问题反馈**：请前往 [GitHub Issues](https://github.com/lss1314dks/lyshen-pinyin/issues) 提交，附带目标应用版本、按键顺序与预期结果；提交前请使用虚构例句并参阅 [隐私与安全](SECURITY.md)。
- **词库与开源致谢**：输入引擎基于 [librime 1.18.0](https://github.com/rime/librime)，主词库来自 [雾凇拼音 (rime-ice)](https://github.com/iDvel/rime-ice)，补充词条精选自 [万象拼音](https://github.com/amzxyz/rime-wanxiang) 与 [袖珍简化字拼音](https://github.com/rime/rime-pinyin-simp)，界面基于 [GPUI](https://github.com/zed-industries/zed) 与 [windows-rs](https://github.com/microsoft/windows-rs)。完整许可与署名见 [NOTICE.md](NOTICE.md)。
- **许可说明**：原创代码暂未指定开源许可证；第三方组件与词库各自适用其原有许可。
