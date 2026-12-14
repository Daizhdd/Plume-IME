<div align="center">

<img src="resources/icons/suyan.svg" width="64" alt="轻羽输入法 (Plume IME) 羽毛图标">

# 轻羽输入法 · Plume IME

**轻如羽，快如风 —— 面向 Windows 开发者的极速、克制、100% 本地离线简体中文输入法**

[![Version](https://img.shields.io/badge/version-v0.1.6-0067C0?style=flat-square)](https://github.com/lss1314dks/Plume-IME/releases/tag/v0.1.6)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20(x64%20%26%20x86)-0078D6?style=flat-square)](CONTRIBUTING.md)
[![Stack](https://img.shields.io/badge/built%20with-Rust%20%2B%20GPUI%20%2B%20TSF-EA580C?style=flat-square)](Cargo.toml)
[![Engine](https://img.shields.io/badge/engine-librime%201.18.0%20(Patched)-16A34A?style=flat-square)](patches/librime-1.18.0)
[![Privacy](https://img.shields.io/badge/network-100%25%20Offline-0F766E?style=flat-square)](SECURITY.md)

简体中文 · [English](README.en.md) · [全新界面](#全新界面与个性化体验) · [性能实测](#v016-性能实测对比) · [快速开始](#快速开始) · [使用指南](docs/guide.md) · [优化报告](docs/performance-optimization-0.1.6.md) · [更新记录](CHANGELOG.md)

<br>

<img src="docs/preview-ui.png" width="880" alt="轻羽输入法 (Plume IME) 重构后的原生 GPUI 设置中心：浅色输入设置与深色候选外观实时预览">

<sub>全新重构的原生 GPUI 设置中心：左侧为浅色「输入设置」，右侧为深色「候选外观」及实时候选栏预览</sub>

</div>

---

## 为什么做轻羽输入法？

在 IDE、终端、日志排查与即时聊天之间高频切换时，传统输入法常常充斥着**常驻浮动条、弹窗广告、中英混输别扭、配置繁杂、长句偶发卡顿**等痛点。**轻羽输入法（Plume IME，原名 lyshen拼音）** 只专注于把桌面中文输入打磨得顺手、干净且可预测：

| 特性 | 说明 |
| --- | --- |
| **零打扰内联输入** | 未上屏拼音直接留在宿主光标处，候选浮窗仅展示候选词；无常驻工具栏、无广告、无联网与遥测 |
| **原生 GPUI 美化界面** | 全新双栏 Fluent 风格设置中心，支持浅色 / 深色 / 跟随系统主题、每页 5～9 候选、14～22 px 字号及候选栏实时预览 |
| **开箱即用的词库与短语管理** | 拖拽导入 TXT / TSV 词库（单文件上限 16 MB，自动生成拼音、按来源独立管理与合并导出），内置自定义短语编辑器 |
| **为开发者顺手打磨** | 内置 `85` 条开发术语 + `184` 条中英混输词——`gitfenzhi` 得 **Git分支**、`cargotest` 得 **cargo test**（回车保留原文）；`3.14`、`12:30` 自动半角标点 |
| **按应用记忆中英文** | 单按 `Shift` 瞬切中英文，代码编辑器保持英文、浏览器/聊天保持中文，切换窗口自动沿用 |
| **亚毫秒级长句引擎** | `v0.1.6` 通过两份可回退 `librime 1.18.0` 核心补丁 + 全链路降噪，120 条整句 P95 达 **`0.495 ms`**，180 字母压测峰值仅 **`2.99 ms`**（零超时） |

---

## 全新界面与个性化体验

设置面板已基于 [GPUI](https://github.com/zed-industries/zed) 全面重构为四分页双栏布局，图标、卡片层级、深浅色调与交互反馈均针对 Windows 桌面高 DPI 体验逐项打磨：

<div align="center">

<img src="docs/preview-gallery.png" width="880" alt="轻羽输入法 模糊音配置与拖拽式词库管理界面">

<sub>左侧：带总开关与读音示例胶囊的「模糊音」面板 · 右侧：支持拖拽与按来源管理的「词库管理」面板</sub>

</div>

<br>

| 设置分页 | 核心能力 |
| --- | --- |
| **输入设置** | • **输入习惯**：按应用记住中英文、中文标点切换、模糊音状态快捷入口<br>• **用词习惯**：本地词频学习开关（点击 `?` 可一键打开/复制 `rime_ice.userdb` 目录）、内置**自定义短语编辑器**（实时校验格式与条数统计）<br>• 支持一键**重新加载**与安全**恢复默认设置**（自动保留已导入词库与短语） |
| **模糊音** | • 独立**总开关**，关闭后自动保留各分组勾选状态，再次开启即刻恢复<br>• **平翘舌**（`z↔zh c↔ch s↔sh`）、**前后鼻音**（`an↔ang en↔eng in↔ing`）、**鼻音和边音**（`n↔l`）独立开关配直观示例胶囊，准确读音始终优先 |
| **候选外观** | • 支持 **5～9 个**每页候选、**14～22 px** 字体大小、**跟随系统 / 浅色 / 深色**三套配色<br>• 下方内置**实时效果预览卡片**，所见即所得调整候选栏视觉比例 |
| **词库管理** | • 拖放或批量选择 UTF-8 编码的 `.txt` / `.tsv` 文件（单文件最高 16 MB）；纯词表自动生成拼音，多音字支持 `词条 + Tab + 拼音` 与 Rime 导出格式<br>• 按来源文件独立存档于用户目录 `imports/`，支持查看导入详情与安全删除（不影响原文件与其他词库）<br>• 一键**导出学习记录**（Rime 格式）或**导出合并词库**（跨来源去重） |

<details>
<summary><b>查看任务栏与语言栏输入模式图标（浅色 / 深色系统主题）</b></summary>

<div align="center">
  <br>
  <img src="docs/icons-0.1.2.png" width="480" alt="浅色与深色任务栏模式图标">
  <br>
  <sub>浅色 / 深色系统主题下的托盘与语言栏模式图标示意（品牌图标 · 中 · A）</sub>
</div>

</details>

---

## `v0.1.6` 性能实测对比

在 Windows x64（Intel Core i5-11400H，隔离 `SUYAN_HOME`、每页 8 候选）上，对比官方未修改 `librime 1.18.0`（`v0.1.5`）与 `v0.1.6` 最终打包产物（`build/verify.exe` + `build/rime.dll`）：

| 测试集 | 指标 | `v0.1.5` 官方基线 | `v0.1.6` 最终打包版 | 提速倍数 |
| --- | --- | ---: | ---: | ---: |
| **120 条日常与开发整句** (`3,496` 键) | P95 / P99 / Max | `5.609 / 9.925 / 16.527 ms` | **`0.495 / 0.696 / 1.990 ms`** | **11.3× / 14.3× / 8.3×** |
| **85 条开发术语** (`856` 键) | P95 / P99 / Max | `1.834 / 4.139 / 7.798 ms` | **`0.559 / 1.142 / 1.573 ms`** | **3.3× / 3.6× / 5.0×** |
| **184 条中英混输词** (`1,720` 键) | P95 / P99 / Max | `3.503 / 5.938 / 12.454 ms` | **`1.213 / 1.887 / 4.145 ms`** | **2.9× / 3.1× / 3.0×** |
| **180 字母极限压测** (`180` 键) | 总耗时 / 尾键峰值 | `2,335.6 ms` / `53～104 ms` | **`285.3 ms` / `2.99 ms`** | **8.2× / 18～35×（0 超时）** |
| **正确性与兼容性** | 命中 & 差分 | 整句 `100/120` · 开发 `85/85` · 混输 `184/184` | **完全保持 · 模糊音 `0..7` 零差异** | **零退化** |

<details>
<summary><b>展开查看 v0.1.6 核心优化原理（完整采样数据见性能优化报告）</b></summary>

1. **`librime 1.18.0` 两份极简补丁（[patches/librime-1.18.0](patches/librime-1.18.0)）**：
   - `0001-table-query-zero-alloc-dfs.patch`：将 `Table::Query` 原本每步深拷贝 4 个 `std::vector` 的 BFS 改为单例原地回溯 3 层 DFS，空节点提前返回并合并重复二分查找，消除 42%～52% 堆分配开销（100% 比特级等价）。
   - `0002-syllabifier-per-vertex-dominance.patch`：修复 `Syllabifier::BuildSyllableGraph` 对长输入（`farthest > 8`）因尾部单个裸声母抬升全局阈值而放开整句前半段 `kAbbreviation` 爆炸的问题；短输入（`<= 8` 字母）严格保留原行为。
2. **P0 超时预算与状态一致性**：`Action::Focus` 独立超时预算（`500ms/600ms`），修复 TSF 超时重置漏发 `Action::Blur` 导致的孤儿会话与候选窗残留，Broker 增加每 30 秒周期维护。
3. **热路径零浪费**：第 0 页复用 `RimeContext.menu`、同页 `Up/Down/Prev` 零引擎查询、模糊音 `exact_rank` 增量同步、TSF 跳过无变化重绘与冗余 `Action::Hide`、GPUI 缓存候选宽度并消除双重刷新。

详见：[docs/performance-optimization-0.1.6.md](docs/performance-optimization-0.1.6.md)

</details>

---

## 快速开始

### 方式一：直接安装（推荐）

前往 [GitHub Releases](https://github.com/lss1314dks/Plume-IME/releases/tag/v0.1.6) 下载最新的 `Plume-IME-Setup.exe` 并以管理员权限运行安装。

- **保留系统微软拼音，无需重启**：安装后按 **`Win + 空格`** 切换到 **轻羽输入法**，在记事本输入 `nihao` 按空格上屏“你好”即可开始使用。
- **无损原地升级**：已安装旧版 **lyshen拼音** 的用户可直接覆盖安装，完整保留原有设置、自定义短语与个人词库。
- **内置配套应用**：开始菜单提供 **轻羽输入法设置** 与独立 **轻羽输入法试打** 窗口。

### 方式二：从源码本地构建

环境要求：Windows 10/11 x64、PowerShell 7、Git、Rustup、Visual Studio C++ 桌面开发工具（含 x64/x86 MSVC、CMake、Ninja 与 Windows SDK），详见 [CONTRIBUTING.md](CONTRIBUTING.md)。

```powershell
git clone https://github.com/lss1314dks/Plume-IME.git
cd Plume-IME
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
| **开发术语与混输** | 空格/数字提交格式化词条，回车保留原始字母 | `gitfenzhi` → **Git分支**，`cargotest` → **cargo test**，`mcpfuwuqi` → **MCP服务器** |
| **单按 `Shift`** | 切换中 / 英文模式（默认按应用记忆） | IDE 保持英文，微信保持中文 |
| **`Space` / `1-9` / 小键盘** | 提交当前高亮候选 / 按编号选词 | 无候选时小键盘输数字，有候选时按编号选词 |
| **`Enter` / `Esc`** | 提交原始字母 / 取消当前组合 | 终端输入英文命令直接回车不打断 |
| **`↑` `↓` / `-` `=` / `PgUp` `PgDn`** | 同页移动高亮 / 候选翻页 | 同页移动零引擎重算、零窗口闪烁 |
| **`Ctrl + .` / `Shift + Space`** | 切换中英文标点 / 全半角 | `3.14`、`12:30` 自动保持半角小数点与冒号 |

> 更多设置说明、自定义短语语法、导入词库格式与微软拼音个人自学习词表迁移（`python scripts/import_microsoft.py --check --apply`）请参阅 [使用指南](docs/guide.md)。

---

## 系统架构

```mermaid
flowchart LR
    Host["宿主应用\n(VS Code / 终端 / 浏览器)"] --> TSF["Windows TSF\n(x64 & x86 DLL)"]
    TSF -- "Named Pipe IPC\n(进程身份校验 + 分级超时)" --> Broker["Rust Broker\n(会话池 + 状态记忆)"]
    Broker --> Engine["suyan-engine\n(RimeContext 复用 + 增量 exact + 导入词库)"]
    Engine --> Rime["librime 1.18.0 (Patched)\n(零分配 DFS + 逐顶点支配剪枝)"]
    Broker -- "有状态差量更新" --> GPUI["GPUI 候选浮窗 & 设置中心\n(宽度缓存 + 四分页 Fluent UI)"]
    TSF -- "内联 Preedit & Commit" --> Host
```

### 代码导航

| 路径 | 职责 |
| --- | --- |
| [`platforms/tsf/`](platforms/tsf/src) | Windows 32/64 位 TSF 组件：按键拦截、内联编辑会话、光标锚点定位、语言栏图标 |
| [`crates/core/`](crates/core/src) | 共享 IPC 协议、分级超时预算、进程身份校验、配置读写、导入词库存储（`dictionaries.rs`） |
| [`crates/engine/`](crates/engine/src) | Rust 输入会话状态机、C 适配层（`RimeContext.menu` 复用）、短语/导入词库整合、`verify` 压测工具 |
| [`apps/`](apps/src) | `suyan-server`（Broker + GPUI 候选窗）、`suyan-settings`（四分页设置中心 + `settings/` 词库与短语模块）、`suyan-playground`（试打窗） |
| [`patches/librime-1.18.0/`](patches/librime-1.18.0) | 两份极简、可独立审阅/回退的 `librime 1.18.0` 性能补丁 |
| [`resources/`](resources) | Rime 方案、开发词表、混输词表、羽毛主标 SVG/ICO 与第三方许可声明 |
| [`scripts/`](scripts) | 依赖校验、`librime` 补丁构建、词库部署、整句对比、微软词表迁移与一键打包脚本 |
| [`installer/`](installer/Suyan.iss) | Inno Setup 打包脚本（无重启热升级 TSF DLL 与旧版无损迁移） |

---

## 文档、隐私与致谢

- **技术报告**：[0.1.6 性能优化方案与验收报告](docs/performance-optimization-0.1.6.md) · [0.1.5 基础功能验收记录](docs/input-verification-0.1.5.md)（JetBrains IDE 与 Windows Terminal 的逐项交互实机复测仍将在后续版本持续补齐）
- **问题反馈**：前往 [GitHub Issues](https://github.com/lss1314dks/Plume-IME/issues) 提交，附带目标应用版本、按键顺序与预期结果；提交前请使用虚构例句并参阅 [隐私与安全](SECURITY.md)。
- **开源致谢**：输入引擎基于 [librime 1.18.0](https://github.com/rime/librime)，主词库来自 [雾凇拼音 (rime-ice)](https://github.com/iDvel/rime-ice)，补充词条精选自 [万象拼音](https://github.com/amzxyz/rime-wanxiang) 与 [袖珍简化字拼音](https://github.com/rime/rime-pinyin-simp)，界面与工具链基于 [GPUI](https://github.com/zed-industries/zed)、[windows-rs](https://github.com/microsoft/windows-rs) 与 [pinyin](https://crates.io/crates/pinyin)。完整许可与署名见 [NOTICE.md](NOTICE.md)。
- **许可说明**：原创代码暂未指定开源许可证；第三方组件与词库各自适用其原有许可。
