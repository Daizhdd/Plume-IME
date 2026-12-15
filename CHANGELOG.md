# 更新记录 · Changelog

## 0.1.8

- 新增低开销 Emoji 快捷面板与短码输入：中文模式下输入冒号 `:` 弹出原生 GPUI 表情面板（`8×5` 网格分页、多分类切换、最近常用 MRU 本地持久化），支持英文短码（如 `:smile`）与拼音关键词（如 `:xiao`）检索、数字键快选及 `::` 直接输入冒号；设置中心「输入设置」新增「Emoji 快捷面板」开关与 `?` 说明。Added a low-overhead native GPUI Emoji Quick Picker & shortcode input (`:` in Chinese mode) featuring an `8×5` paginated grid, category tabs, persistent MRU history, English shortcode & Pinyin keyword search, `::` literal colon passthrough, and a toggle in Settings.
- 候选框高刷与突发更新优化：解除非激活候选弹窗的 GPUI 默认 30 Hz 限帧（`inactive_frame_interval: None`），新增 7 ms 突发更新合并与独立点击回调序号追踪，避免仅序号变化触发冗余重绘；实测 60/120 次/秒档覆盖率达 100%（帧间隔 P95 分别为 17.52 ms / 9.33 ms），并配套提供压测工具 `scripts/stress-candidate.ps1` 与[第一阶段性能验证报告](docs/performance-candidate-phase1.md)。Lifted GPUI's default 30 Hz inactive-window cap (`inactive_frame_interval: None`) on the candidate popup, added 7 ms burst coalescing and isolated click-serial tracking to eliminate redundant redraws, achieving 100% draw coverage at 60/120 Hz (P95 frame gap 17.52 ms / 9.33 ms), along with `scripts/stress-candidate.ps1` and [performance verification report](docs/performance-candidate-phase1.md).
- 中文半角空格修复与文档优化：修复中文半角模式下未组词时单按空格键无法正常上屏的问题，并将中英文 README 架构图替换为高清晰矢量 SVG。Fixed pressing `Space` while idle in Chinese half-width mode failing to commit a space, and replaced Mermaid diagrams in READMEs with crisp bilingual SVG architecture diagrams.

## 0.1.7

- 品牌更名与图标焕新：正式更名为 **轻羽输入法 · Plume IME**，启用全新羽毛主图标，安装包更名为 `Plume-IME-Setup.exe`；完整保留 TSF 标识、安装 ID 与 `%LOCALAPPDATA%\SuyanIME` 数据目录，支持从 `lyshen拼音` 无损原地升级。Renamed to **Plume IME (轻羽输入法)** with a new feather icon and `Plume-IME-Setup.exe` installer while preserving TSF CLSID, AppId, and user data paths for lossless in-place upgrades.
- 全新重构 GPUI 设置中心与视觉美化：采用四分页双栏布局（输入设置 / 模糊音 / 候选外观 / 词库管理），内置窗口羽毛图标、浅/深色自适应、14～22 px 字体与候选栏实时预览、模糊音总开关与分组记忆、内置自定义短语编辑器与 `?` 说明弹窗。Redesigned the GPUI Settings Center into a 4-tab sidebar UI with an embedded feather icon, live candidate bar preview (14–22 px, light/dark/system), fuzzy master toggle, built-in custom phrase editor, and contextual help dialogs.
- 新增拖拽式多来源词库管理：支持拖放或批量导入 UTF-8 `.txt`/`.tsv` 词库（单文件上限 16 MB，纯文本自动生成拼音，支持 `词条 + Tab + 拼音` 与 Rime 导出格式），按来源独立存档/查看详情/安全删除，并支持一键导出学习记录与去重合并词库。Added drag-and-drop multi-source UTF-8 TXT/TSV dictionary import/export (auto-Pinyin generation, per-source storage & safe deletion, merged export, and Rime learning export).

## 0.1.6

- 根治长句与裸声母尖峰延迟：基于 `rime.pdb` 栈采样定位 `librime 1.18.0` 核心热点，提供两份可独立回退补丁（`Table::Query` 零分配原地回溯 DFS + 长输入 `Syllabifier` 逐顶点支配剪枝）与可复现构建脚本 `scripts/build-librime.ps1`；120 条整句引擎 P95 提速 **7～11×**、180 字母压测峰值耗时从 53～104 ms 降至 **~3 ms**（零超时）。Eliminated long-sentence and bare-initial latency spikes via two minimal, reversible `librime 1.18.0` patches (zero-alloc DFS `Table::Query` + per-vertex dominance pruning in `Syllabifier` for long inputs) and reproducible `scripts/build-librime.ps1`, reducing 180-char stress peaks from 53–104 ms to ~3 ms with zero timeouts.
- 修复冷聚焦超时与状态一致性风险：`Action::Focus` 独立超时预算（500 ms / 600 ms），修复 TSF 超时 `reset()` 漏发 `Action::Blur` 导致的孤儿会话与候选窗残留；Broker 增加周期维护与空候选自动隐藏。Fixed cold-focus 80 ms timeout breaches, missing `Action::Blur` after IPC timeout resets, and idle-only broker maintenance.
- 消除热路径冗余计算与重复渲染：第 0 页复用 `RimeContext.menu`、同页 `Up/Down/Prev` 零引擎查询、模糊音 `exact_rank` 增量同步、`peer::verify` 零堆分配 ASCII 路径校验、TSF 跳过无变化重绘与冗余 `Action::Hide`、GPUI 缓存候选宽度并消除双重刷新。Eliminated duplicate candidate iteration, same-page navigation snapshots, full-string fuzzy `exact_rank` re-parses, redundant TSF rewrites/`Hide` round-trips, and double GPUI refreshes.

[性能优化方案与 0.1.6 验收报告 / Optimization & Verification](docs/performance-optimization-0.1.6.md)

## 0.1.5

- 支持本机微软拼音自学习词表迁移和隔离验证。Added local import and isolated verification of Microsoft Pinyin personal entries.
- 新增 85 个开发词条。Added 85 developer entries covering tools, commands and mixed-language terms.
- 增加整句对比工具，默认保持基础方案。Added sentence comparisons while keeping the baseline ranking enabled.

[验收记录 / Verification](docs/input-verification-0.1.5.md)

## 0.1.4

补充中文词条与中英混输词汇。Expanded Chinese and mixed-language vocabulary.

[验收记录 / Verification](docs/input-verification-0.1.4.md)

## 历史验收 · Earlier reports

[0.1.2](docs/input-verification-0.1.2.md) · [0.1.1](docs/input-verification-0.1.1.md)
