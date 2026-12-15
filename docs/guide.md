# 使用指南 · User guide

[中文首页](../README.md) · [English home](../README.en.md)

## 识别输入模式 · Mode indicators

![浅色和深色背景下的 S、中、A 图标 / Light and dark mode icons](icons-0.1.2.png)

浅蓝羽毛图标表示 轻羽输入法（Plume IME），**中** 和 **A** 分别表示中文和英文。单独按下再松开 Shift 切换模式。写代码时可在编辑器切到英文，在聊天窗口保留中文。按应用记忆的粒度是应用，同一应用的多个窗口可能共享状态。

The sky-blue feather icon identifies Plume IME (轻羽输入法). **中** means Chinese and **A** means English. Tap Shift alone to switch. Mode memory is per application, so two windows of the same app may share a mode.

## 设置与词库管理 · Settings and dictionaries

在「模糊音」中先打开总开关，再选择容易混淆的读音组。总开关关闭时无法调整分组。关闭总开关会保留组合，再次打开总开关可恢复。候选外观支持每页 5～9 个候选、14～22 px 和三种颜色模式。

输入 `:` 后，短码和拼音不区分大小写，Enter 保留原文。「记住常用 Emoji」独立于本地词频学习。关闭后不再使用或新增历史，「清空记录」仅移除本机的 Emoji 排序记录，重新打开面板生效。

Emoji lookup is case-insensitive; Enter keeps the text as typed. Recent Emoji history is independent of word learning. Turn it off to pause ranking and recording, or clear only Emoji history and reopen the panel.

在「自定义短语」中每行输入一条，例如 `dz 我的常用地址`。简码和内容用空格或 Tab 分隔，# 开头的行是注释，不计入条数。

在「词库管理」中拖入或选择 UTF-8 编码的 TXT、TSV 文件，每个文件最多 16 MB。每行写一个词，或用 Tab 分隔词条和指定拼音，例如 `重庆	chong qing`。纯文本按单字生成拼音，多音字建议标明读音。空行和以 # 开头的注释不计入统计。文件内重复或无效的词条会跳过。

新词库按来源保存到用户目录的 `imports` 文件夹。输入完整拼音时，导入的候选排在自定义短语之后。删除一个来源不会修改原文件、其他来源或原有学习记录。「导出合并词库」只导出各来源去重后的词条和拼音。「导出学习记录」使用 Rime 用户词库格式，重新导入时只读取词条与读音，不还原词频。

## 试打 · Practice

打开开始菜单里的 轻羽输入法试打，逐行操作。随后在目标应用重复，便于区分词库问题和宿主兼容性问题。

Try these steps in the Start menu practice app, then repeat in the target editor to distinguish candidate issues from host integration problems.

| 输入 / Input | 检查 / Check |
| --- | --- |
| `openspec` + Space | OpenSpec |
| `mcpfuwuqi` + Space | MCP服务器 |
| `gitcommit` + Enter | gitcommit |
| `nihao` + Esc | 取消且不提交 / Cancel without inserting text |
| Num Lock 开启 / on | 无候选时小键盘输入数字，有候选时按编号选择 / Type digits when idle, select numbered candidates while composing |

## 迁移与备份 · Migration and backup

可选操作。先[完成构建](../CONTRIBUTING.md)，在本人 Windows 账户下使用 Python 3.11 或更新版本。从仓库根目录运行第一行预检，确认后再运行第二行写入。

Optional. [Build first](../CONTRIBUTING.md) and use Python 3.11 or later under your own Windows account. From the repository root, run the first command to preview and verify. Run the second only when ready to write.

```powershell
python scripts/import_microsoft.py --check
python scripts/import_microsoft.py --check --apply
```

脚本读取微软拼音自学习词表，校验读音和实际选词。只迁移词和读音，遇到不支持的格式或内容不同的目标文件会停止。不会导入输入历史、系统主词库或原有排序。

The converter checks pronunciations and candidate selection. It copies personal words and readings only. It stops on unsupported formats or conflicting destination contents. It skips typing history, system dictionaries and ranking data.

| 相对路径 / Path under `%LOCALAPPDATA%\SuyanIME` | 内容 / Contents |
| --- | --- |
| `settings.toml` | 输入偏好 / Preferences |
| `phrases.tsv` | 自定义短语 / Custom phrases |
| `rime\lyshen_personal.txt` | 单独备份的迁移词表 / Imported table, back up separately |

在设置中另行导出 Rime 学习词库。要停用导入表，切回微软拼音，将文件重命名为 `lyshen_personal.txt.off`，重新登录 Windows。恢复原文件名并重新登录即可启用。

Export learned Rime entries separately in Settings. To disable the imported table, switch to Microsoft Pinyin, rename the table to `lyshen_personal.txt.off` and sign out and back in. Restore its original name and sign in again to enable it.

## 排查与卸载 · Troubleshooting and removal

- **找不到输入法**。确认已安装简体中文语言，安装程序完成注册后重新打开目标应用，再检查 Win + 空格列表。
- **只有某个应用异常**。在记事本复测，记录应用版本、位数、输入模式与按键。按[反馈指南](../SECURITY.md)去掉私人内容。
- **卸载**。先备份，再切到其他输入法，打开 Windows 设置 → 应用 → 已安装的应用，找到 轻羽输入法并卸载。

If the IME is missing, check that Simplified Chinese is installed, reopen the app after installation and check Win + Space. For app-specific failures, compare with Notepad and report the version, architecture, mode and synthetic keystrokes. To remove the IME, back up your data, switch to another input method and uninstall 轻羽输入法 under Windows Settings → Apps → Installed apps.
