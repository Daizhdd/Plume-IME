# lyshen拼音 0.1.4 本机验收

2026 年 12 月 12 日从 0.1.3 升级，安装器返回 0，无需重启。Windows 当前会话选中 lyshen拼音，默认输入法仍为微软拼音。升级前后 `settings.toml` 和 `phrases.tsv` 的 SHA-256 一致，模糊音总开关保持关闭，每页 8 个候选。程序和个人数据继续使用原有的 `SuyanIME` 目录。

## 引擎和词库

本机后台实际加载 `C:\Program Files\SuyanIME\rime.dll`。该文件与项目所用 [librime 1.18.0](https://github.com/rime/librime/releases/tag/1.18.0) 的 DLL 一致。中文和英文主词库来自[雾凇拼音](https://github.com/iDvel/rime-ice/tree/31ab2d1b4d0b12e94ec7346d9994998c4b02ff25)。本次没有导入微软或搜狗的系统词库、用户词库。

- [万象拼音](https://github.com/amzxyz/rime-wanxiang/tree/2aa44ec6d0ef75615df8aa90c00853cf731aaff0/dicts) 提供 133 条中文和 184 条中英混输补充词。[袖珍简化字拼音](https://github.com/rime/rime-pinyin-simp/tree/0c6861ef7420ee780270ca6d993d18d4101049d0) 提供 4 条中文补充词。来源、变更和许可见 [NOTICE](../NOTICE.md)。
- 另添加 20 条开发和 AI 术语，调整已有词“你好”的基础词频。共新增 341 条。中文补充词使用 [extra.dict.yaml](../resources/extra.dict.yaml) 和 [dev.dict.yaml](../resources/dev.dict.yaml)。[dev_mixed.dict.yaml](../resources/dev_mixed.dict.yaml) 通过英文表做整码匹配，保留普通中文候选。
- 从项目目录运行 `python scripts/dictionaries.py` 可重新筛选补充词表，需要先取得项目依赖。常规构建直接使用已生成的 YAML。词表有变化时使用 `scripts/build.ps1` 重新编译数据。

## 候选对照

使用独立数据目录、关闭学习和模糊音。128 个输入中有 20 个首选变化，包括 19 个中英混输输入和简拼 `nh`，另外 108 个首选不变。样本含同一个词的不同大小写，不能据此估算任意输入的命中率。

| 输入 | 更新前首选 | 更新后首选 |
| --- | --- | --- |
| `nh` | 女孩 | 你好 |
| `apijiekou` | 啊皮借口 | API接口 |
| `httpqingqiu` | 合同谈判请求 | HTTP请求 |
| `githubcangku` | 个 | GitHub仓库 |
| `aidamoxing` | 挨打模型 | AI大模型 |
| `pythonjiaoben` | 跑一趟好哦那脚本 | Python脚本 |
| `aihuahua` | 爱画画 | 爱画画 |

| 逐条检查的词表 | 首选 | 前 8 位 |
| --- | --- | --- |
| 外部中文补充词 | 126 / 137 | 137 / 137 |
| 手工补充的开发和 AI 词 | 20 / 20 | 20 / 20 |
| 中英混输，编码保留大小写 | 178 / 184 | 184 / 184 |
| 中英混输，编码全小写 | 177 / 184 | 184 / 184 |

全小写时有 7 个混输词未排第一。例如 `gaibug` 首选“该不该”，第三个是“改bug”。`youbug` 的“有bug”排第七。每页少于 7 个候选时，部分词需要翻页。个人学习历史也会影响排序。

## Windows 实际上屏

32 位、64 位 RichEdit 测试宿主均使用已注册的 Windows TSF 组件，各 23 项通过。测试逐键调用输入法，再读回输入框内容。覆盖全拼、简拼、混拼、整句、中英混输、回车、取消、两组数字键和选词、标点、时间与小数、Shift 切换。四个新增用例实际读回“API接口”“HTTP请求”“GitHub仓库”“AI大模型”。本轮未在 JetBrains、终端或代码编辑器逐项复测。

首次 64 位测试的诊断日志有一次管道未找到和一次 80 毫秒等待超时。该次 23 项全部通过。此后 32 位、64 位测试共用已启动的后台，均无这两条日志。冷启动后立即输入首键的时延仍需单独验证。

系统注册的图标指向 `lyshen_tsf-0.1.4.dll`。Windows 提取的 16 和 32 像素品牌图标分别与源 ICO 像素一致。两个宿主均从语言栏取得透明底的蓝色模式图标，切换到英文再切回中文后恢复原图。0.1.3 的实际任务栏效果已由用户确认，0.1.4 此处核对的是图标资源和接口。

安装包 `dist/lyshen-Setup.exe` 的 SHA-256 为 `5CA92D4E3775D7D64B592A16242CF7B620443BFCA385B66E74B3C1D9AB8DCDF5`。
