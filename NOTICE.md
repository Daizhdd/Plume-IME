# lyshen拼音 · 本地测试版本

输入引擎使用 Rime Developers 的 [librime 1.18.0](https://github.com/rime/librime/tree/1.18.0)，许可见 librime-license.txt。预编译包包含的插件版本见上游发行说明。

简体中文和英文词库来自 [雾凇拼音](https://github.com/iDvel/rime-ice/tree/31ab2d1b4d0b12e94ec7346d9994998c4b02ff25)，采用 GPL-3.0。lyshen拼音使用独立的精简方案，添加开发术语，保留上游词表来源说明，构建步骤见 scripts/data.ps1。GPL 文本附于 rime-ice.txt。

补充词表由 [万象拼音](https://github.com/amzxyz/rime-wanxiang/tree/2aa44ec6d0ef75615df8aa90c00853cf731aaff0/dicts) 的 jichu、mixed 词表筛选生成，作者 amzxyz 和万象拼音贡献者，使用 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)，许可见 wanxiang-license.txt。另选取 [Rime 袖珍简化字拼音](https://github.com/rime/rime-pinyin-simp/tree/0c6861ef7420ee780270ca6d993d18d4101049d0) 的部分词条，原始词典源自 Android Pinyin IME，许可和署名见 pinyin-simp-license.txt、pinyin-simp-authors.txt。构建前可运行 `python scripts/dictionaries.py` 重新生成补充词表。脚本校验来源、筛选词条、去重、移除声调、调整英文大小写和权重，结果保存在 extra.dict.yaml 和 dev_mixed.dict.yaml 中。

启用整句模型的版本使用 amzxyz 发布的[万象拼音语法模型](https://github.com/amzxyz/rime-wanxiang-data/releases/tag/LTS)简体版 wanxiang-lts-zh-hans.gram，使用 CC BY 4.0，许可见 wanxiang-license.txt。模型文件未经修改，参数见 resources/wanxiang.inc。微软拼音个人词表只从本机单独转换，安装包不含任何个人条目。格式参考[深蓝词库转换的格式讨论](https://github.com/studyzy/imewlconverter/issues/58)。

桌面界面基于 [GPUI](https://github.com/zed-industries/zed/tree/344bcda06a42124147911e689684d48a8853ef6b/crates/gpui)，Windows 接口使用 [windows-rs](https://github.com/microsoft/windows-rs)。依赖版本见 Cargo.lock。
