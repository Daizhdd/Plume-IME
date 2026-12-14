# 轻羽输入法（Plume IME）0.1.6 性能优化方案与验收报告

| 项目 | 信息 |
| --- | --- |
| 发布版本 | `v0.1.6`（基于 `v0.1.5` / `e62fe87`） |
| 测试平台 | Windows x64（Intel Core i5-11400H @ 2.70 GHz） |
| 输入引擎 | `librime 1.18.0`（含两份可独立回退的最小性能补丁，`ENABLE_LOGGING=ON`） |
| 界面 / 接入 | GPUI + Windows TSF（x64 / x86 双架构） |
| 优化约束 | 不增加常驻资源、不减少能力、不牺牲正确性与可维护性、全路径可独立回退 |

---

## 一、背景与根因定位

在 `0.1.5` 的多轮隔离基准与分阶段剖析中，发现普通短词输入延迟已足够低（P50 约 `0.12 ms`），但连续整句与长拼音输入的计算成本急剧上升，部分长输入按键甚至击穿了客户端 `80 ms` / 后台 `100 ms` 的同步超时预算，带来潜在的状态失步与输入中断风险。

进一步基于官方 `rime.pdb`（52.9 MB 完整 C++ 符号）对 `RimeProcessKey` 执行进程内无锁栈采样（`RtlVirtualUnwind`）与逐键耗时跟踪，得出以下实测结论：

### 1. 锯齿状 20～54 倍尖峰集中在裸声母/残缺音节边界
- 在 38 键长句 `woxiangyongzhegemoxingshengchengtupian`（总耗时 `205.75 ms`）中，仅 **11 个尾部出现裸声母/残缺音节的按键**（如 `...shengcheng` + `t` 从 `0.94 ms` 骤升至 `31.99 ms`，再按 `u` 立刻回落至 `1.45 ms`）就消耗了 **`187.4 ms`（占全句 91.1%）**。
- 在 180 字母压测串中，第 178 键 `...woxiangyong`（完整音节）仅需 `4.28 ms`，追加第 179 键 `z` 后骤升至 `57.6～103.9 ms`（直接超过 80 ms 客户端超时）。

### 2. `rime.pdb` C++ 栈采样分布
| `librime 1.18.0` 内部阶段 | 尖峰键 (`...shengcheng+t`) | 3 条完整长句全量按键 | 180 字母压测全量按键 |
| --- | ---: | ---: | ---: |
| `ScriptTranslation::MakeSentence` (`script_translator.cc:743`) | **95.68%** | **89.57%** | **91.43%** |
| ├─ `PrepareForMakingSentence` (`script_translator.cc:713`) | **94.62%** | **88.70%** | **89.52%** |
| │  ├─ `Dictionary::Lookup` → `Table::Query` (`table.cc:698`) | **72.17%** | **76.52%** | **71.90%** |
| │  └─ `EnrollEntries` → `marisa::LoudsTrie::reverse_lookup` | **7.01%** | **3.48%** | **2.86%** |
| └─ `Poet::MakeSentence`（DP / BeamSearch 组句打分） | **~1.06%** | **~0.87%** | **~1.90%** |
| `Syllabifier::BuildSyllableGraph`（构图本身） | **3.86%** | **6.96%** | **7.62%** |
| 英文/个人词表翻译器与去重过滤器 | **< 0.5%** | **~0.87%** | **< 1%** |

### 3. 锁定两大核心算法根因
1. **根因 A — `Syllabifier::BuildSyllableGraph` 全局阈值导致单裸声母放开整句前半段简拼爆炸**：
   - `syllabifier.cc:178-198` 在回溯剪枝阶段使用单一全局阈值 `last_type = max(vertices[farthest], kFuzzySpelling)`。
   - 当整句全部由完整音节覆盖时，`last_type = kFuzzySpelling`，所有内部 `kAbbreviation` 边被干净剪枝（哪怕 178 字母也仅 `4.3 ms`）。
   - 一旦尾部刚敲入一个裸声母（输入每个新词首字母时必然发生），`vertices[farthest]` 变为 `kAbbreviation`，全局阈值抬升，导致前面已完整拼好的 `wo`（`w+o`）、`yong`（`y+o+n+g`）、`sheng`（`s+h+e+n+g`）等全部音节重新展开大量 15～25 路简拼边，随后在 `PrepareForMakingSentence` 中对全句 `0..N` 每一个顶点做 `Table::Query` BFS 查表。
   - 对照验证：同为 33 字母且尾随裸 `t` 的 `zhizhizhizhizhizhizhizhizhizhihet`（因 `i` 无法独立成音节，前半段简拼边自动死路剪枝）仅耗时 `0.96 ms`，比 `woxiangyongzhegemoxingshengchengt`（`22.68 ms`）快 **24 倍**。
2. **根因 B — `Table::Query` 内层 BFS 堆分配风暴占总 CPU 42%～52%**：
   - `table.cc:654-713` 使用 `std::queue<pair<size_t, TableQuery>>` 做广度优先遍历，每次入队/出队均深拷贝包含 4 个 `std::vector` 的 `TableQuery`；
   - `TableQuery::Access` 在空条目节点仍通过值传递 `add_syllable` 分配/拷贝 `Code` (`std::vector<int>`)；
   - 同一 `syll_id` 重复执行 `Access` + `Advance` 两次二分查找 `find_node`，`push_back(accessor)` 未移动构造。

---

## 二、0.1.6 版本完整变更明细

本版本同时完成了 **`librime 1.18.0` 核心算法优化** 与 **本仓 Rust / C / TSF / Broker / GPUI 全链路降噪及超时一致性治理**。

### 2.1 `librime 1.18.0` 核心优化补丁（2 份独立补丁，可随时回退）

1. **[0001-table-query-zero-alloc-dfs.patch](../patches/librime-1.18.0/0001-table-query-zero-alloc-dfs.patch)**（`src/rime/dict/table.cc`，100% 比特级等价）
   - 在 `TableQuery::Access` 中对空 `entries` / 空 `lv4_index_` 节点提前返回，彻底消除无效 `Code` 堆分配；
   - 将 `Table::Query` 的 `std::queue<pair<size_t, TableQuery>>` BFS 改写为复用单一预留容量 `Code` 的 3 层原地回溯 DFS；
   - 同一 `syll_id` 合并 `Access` 与 `Advance` 的节点查找，仅执行一次 `find_node`，并用 `emplace_back` 原地构造 `TableAccessor`。
2. **[0002-syllabifier-per-vertex-dominance.patch](../patches/librime-1.18.0/0002-syllabifier-per-vertex-dominance.patch)**（`src/rime/algo/syllabifier.cc`，仅 10 行核心逻辑）
   - 对长输入（`farthest > 8`）启用逐顶点支配剪枝：对于边 `(i -> end)`，取 `edge_limit = max(vertices[end], kFuzzySpelling)`，若 `vertices[i] > edge_limit` 或边类型 `> edge_limit` 则剪枝；
   - 对短输入（`farthest <= 8`）严格保留原始全局 `last_type` 逻辑，确保 `nh`、`zg`、`zgc`、`bjdx`、`beijdx`、`bjdaxue`、`gaq`（更安全/广安区）等短词简拼 100% 保持原候选排序。
3. **可复现构建与一键回退**：
   - 新增 [scripts/build-librime.ps1](../scripts/build-librime.ps1)：SHA-256 锁定官方 `librime 1.18.0` 源码、Windows MSVC x64 `rime-deps`、`Boost 1.92.0` 头文件与官方同款 `spdlog`（`79524ddd`），以 `ENABLE_LOGGING=ON` 完整编译 `rime.dll`、`rime.lib`、`rime_deployer.exe`、`rime_dict_manager.exe`（产物落盘至 `.cache/rime-patched/dist/`），支持 `-PatchSet AB | B | None`；
   - 更新 [scripts/build.ps1](../scripts/build.ps1)：默认打包优化版 `rime.dll` 与 `rime_dict_manager.exe`，传 `-OfficialRime` 可一键切回官方预编译库。

### 2.2 本仓 Rust / C / TSF / Broker / GPUI 变更明细

| 模块文件 | 具体变更 | 解决的问题 |
| --- | --- | --- |
| [crates/core/src/ipc.rs](../crates/core/src/ipc.rs) | 统一导出 `timeout_ms` 与 `broker_timeout`（`Focus`: 500ms/600ms，`Reload`: 5000ms，常规请求: 80ms/100ms）；`encode` 预分配 128B 缓冲 | 解决冷建 Rime 会话（62～128ms）击穿原 `80ms` 超时导致的误判服务宕机与 3 秒重试阻塞；减少 JSON 编码扩容 |
| [crates/core/src/peer.rs](../crates/core/src/peer.rs) | 缓存期望服务端路径的 UTF-16 小写数组，ASCII 路径执行零堆分配大小写无关比对 | 保留完整服务端进程身份校验的同时，消除每次 IPC 的 `String` 分配与大小写转换 |
| [crates/core/src/lib.rs](../crates/core/src/lib.rs) | 为 `Anchor` 派生 `PartialEq, Eq` | 支持 GPUI 候选窗精确比对锚点是否变化 |
| [crates/engine/src/adapter.c](../crates/engine/src/adapter.c) | `sy_snapshot` 第 0 页直接复用 `RimeContext.menu`（含 `page_size=9` 时借助 `!is_last_page` 传递 `more` 信号），仅翻页回退迭代器 | 消除第 0 页重复执行 `candidate_list_from_index` 的二次读取 |
| [crates/engine/src/lib.rs](../crates/engine/src/lib.rs) | 1. 接入 `kind=3` `more` 标志；2. 同页 `Up`/`Down` 与第 0 页 `Prev` 零 Rime 查询；3. 新增 `raw_len()` 与借用 `Cow` 避免冗余 `String` 分配；4. 模糊音 `exact_rank` 改为基于 `exact_raw` 的增量 `sy_key`/退格同步，并在 `raw` 清空或 `finish()` 时同步清空 `exact`；5. 补充单元测试覆盖 `page_size=5/8/9`、同页导航、翻页与模糊音增量同步 | 消除同页方向键引擎重算；避免模糊音每键清空重算整段拼音；防止提交后 `exact` 会话残留旧状态 |
| [apps/src/broker.rs](../apps/src/broker.rs) | 1. 管道线程按 `ipc::broker_timeout(&r.action)` 匹配等待预算；2. 每 30 秒触发周期维护（不再依赖空闲 1 秒超时）；3. `Reload` 后若无活跃会话自动预热 1 个会话；4. `Action::Input` 产生空候选时直接下发 `Display::Hide` | 保障 `Focus`/`Reload` 预算一致；防止持续输入时长期不回收失活会话与不刷盘 `modes.json`；省去一次同步 `Action::Hide` IPC |
| [platforms/tsf/src/lib.rs](../platforms/tsf/src/lib.rs) | 新增 `had_session` 状态位，`reset()` 在 `had_session` 为真时发送清理 `Action::Blur`（即使此前因超时将 `connected` 置 `false`） | 修复客户端 IPC 超时后漏发 `Blur` 导致的 Broker 孤儿会话和候选窗滞留 |
| [platforms/tsf/src/edit.rs](../platforms/tsf/src/edit.rs) | 1. `commit` 为空且 `(preedit, caret)` 未变时跳过 `self.write()`；2. 仅提取 UTF-16 写缓冲，消除 `Frame::clone()` 拷贝候选列表且杜绝 `RefCell` 重入风险；3. 移除空候选后的冗余同步 `Action::Hide` 调用 | 同页选词/翻页不再重复重写宿主文本与触发多余 `OnLayoutChange`；减少按键路径 IPC 与堆拷贝 |
| [apps/src/bin/suyan-server.rs](../apps/src/bin/suyan-server.rs) & [apps/src/native.rs](../apps/src/native.rs) | 缓存候选宽度 `layout_line`（仅候选文本或字号变化时重新测量）；几何位置未变时跳过 `SetWindowPos`；消除每次更新的双重 `cx.notify()`/`w.refresh()`；`native::place` 返回实际显示状态避免前景窗口切换导致 `v.visible` 失步 | 同页方向键高亮移动实现零文字测量、零 `SetWindowPos`、单次重绘 |

---

## 三、实测性能对比与验收数据

所有引擎基准均在独立隔离 `SUYAN_HOME`、关闭学习与模糊音（`page = 8`）条件下运行，直接对最终打包产物 `build/verify.exe` + `build/rime.dll`（`ENABLE_LOGGING=ON`，`3,211,264` 字节，小于官方 `4,098,560` 字节）实测：

### 3.1 引擎核心延迟对比

| 测试集 | 指标 | `0.1.5` 官方基线 | `0.1.6`（仅 Patch B） | **`0.1.6` 最终打包版（Patch A+B）** | 相对官方提速 |
| --- | --- | ---: | ---: | ---: | ---: |
| **120 条整句** (`3,496` 键) | P50 | `0.337 ms` | `0.236 ms` | **`0.190 ms`** | **1.77×** |
| | P95 | `5.609 ms` | `2.054 ms` | **`0.495 ms`** | **11.33×** |
| | P99 | `9.925 ms` | `3.158 ms` | **`0.696 ms`** | **14.26×** |
| | Max | `16.527 ms` | `6.091 ms` | **`1.990 ms`** | **8.31×** |
| **85 条开发词** (`856` 键) | P50 | `0.058 ms` | `0.051 ms` | **`0.048 ms`** | **1.21×** |
| | P95 | `1.834 ms` | `0.765 ms` | **`0.559 ms`** | **3.28×** |
| | P99 | `4.139 ms` | `1.307 ms` | **`1.142 ms`** | **3.62×** |
| | Max | `7.798 ms` | `1.950 ms` | **`1.573 ms`** | **4.96×** |
| **184 条混输词** (`1,720` 键) | P50 | `0.280 ms` | `0.159 ms` | **`0.168 ms`** | **1.67×** |
| | P95 | `3.503 ms` | `1.267 ms` | **`1.213 ms`** | **2.89×** |
| | P99 | `5.938 ms` | `2.010 ms` | **`1.887 ms`** | **3.15×** |
| | Max | `12.454 ms` | `4.014 ms` | **`4.145 ms`** | **3.00×** |
| **180 字母压测** (`180` 键) | 总耗时 | `2,335.60 ms` | `1,003.34 ms` | **`285.25 ms`** | **8.19×** |
| | 第 179 键 `+z` | `57.57 ms`（峰值 `104 ms`） | `22.95 ms` | **`2.96 ms`** | **19.4×（峰值 ~35×）** |
| | 第 180 键 `+zh` | `53.32 ms`（峰值 `104 ms`） | `24.70 ms` | **`2.99 ms`** | **17.8×（峰值 ~35×）** |
| **超 80 ms 超时次数** | 压力集 | 存在超预算 | **0** | **0（距 80 ms 具 26× 余量）** | — |

### 3.2 正确性与兼容性验收

| 验收项目 | 结果 |
| --- | --- |
| 120 条整句首选完全匹配 | **`100/120`**（未命中清单与 `0.1.5` 官方版 100% 逐条一致） |
| 85 条开发词首选与提交 | **`85/85`** |
| 184 条中英混输词 | **`177/184`** 首选、**`184/184`** 前 8 位可见并正确提交（与 `0.1.5` 一致） |
| 模糊音掩码 `0..7` + top-3 选词提交 | 与未改动 `0.1.5` 对比 **0 差异**；短简拼（`nh`/`zg`/`zgc`/`bjdx`/`beijdx`/`bjdaxue`/`gaq`）**0 差异** |
| 全仓单元测试 (`cargo test --locked`) | 全部通过（覆盖 IPC 超时预算、第 0 页菜单复用 `page_size=5/8/9`、同页导航、翻页与模糊音增量同步） |
| 双架构构建 | x64 全工作区与 x86 (`i686-pc-windows-msvc`) TSF DLL 均零错误编译通过 |
| ABI 兼容核验 | 自编及官方原版 `rime_dict_manager.exe`、`rime_deployer.exe` 均可直接加载新版 `rime.dll` |
| 隔离端到端冒烟 (`suyan-server` + `probe`) | 1,008 次 IPC 请求全部断言通过（中位 `649 µs`，无失败） |

---

## 四、0.1.6 构建产物校验值与边界说明

| 产物 | SHA-256 |
| --- | --- |
| `dist/Plume-IME-Setup.exe` (`33,685,234` B) | `BD07E939DA4AC5345C58435B20875F8EE730DB5C5788CE66A34E5DAF9574EBC7` |
| `build/rime.dll` (`3,211,264` B) | `EEB1E28127AB2CAB7032E33B427D7EC2EAD8DFE1E1FB11FFD258D35CC4B00073` |
| `build/suyan-server.exe` | `6CEF9FEC0C6A5C4144D04F79587F691F43065E2DB09CC90CEA6F281FE844AF72` |
| `build/suyan_tsf.dll` (x64) | `1355E57AF3C0517AF5897DB5CA647B310F708094AA85AD7E2CFB6FFE93CEBD43` |
| `build/suyan_tsf32.dll` (x86) | `897A41397B6A353E4E50B2AF4613AD6F3957A2FFAA8B41BF4A872343A405C88F` |

**本轮未覆盖项（留待后续实机交互复测）**：
- 本次构建与验收全程在隔离目录完成，未覆盖本机已安装版本，也未在 JetBrains IDE / Windows Terminal / 微信等桌面宿主中进行实机逐项交互复测。
- 如需在任意时刻回退至未打补丁的官方 `librime 1.18.0`，只需执行 `.\scripts\build.ps1 -OfficialRime`。
