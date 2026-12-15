# 发布校验 · Release checks

```powershell
pwsh -NoProfile -File .\scripts\test-release.ps1
```

离线测试使用合成签名和临时构建文件，不会访问 GitHub、安装或注册输入法。它不能替代 Windows 真机上的签名、升级和构建验证。

The default tests exercise policy with synthetic signatures and temporary artifacts. They do not exercise Windows trust, installation, or the native compiler.

## 发布者信任 · Publisher trust

- 过渡期：`scripts/update.ps1` 中的 `$publisherPins` 为空。更新仍要求 GitHub 正式版的准确 URL 和 SHA-256，默认选择“否”，明确提示无法独立确认发布者。用户确认后仍可安装未签名包；已损坏或不受信任的签名不放行。`-CheckOnly` 仅查元数据。
- 启用：维护者先通过独立可信渠道核实自己的代码签名证书，将 **DER 叶证书文件的 SHA-256**（64 个十六进制字符，无空格）写入随安装包分发的 `$publisherPins` 数组。不要使用默认为 SHA-1 的 Thumbprint、从下载源自动学习指纹，或提交私钥。首次安装这版更新器时也须通过独立渠道确认来源。
- 打包后用对应的证书为最终的 `Plume-IME-Setup.exe` 做带时间戳的嵌入式 Authenticode 签名。发布前执行下方检查；以**签名后的文件**为准上传、记录摘要。已配置指纹时，不接受仅有 GitHub 摘要的包、其他发布者、错误产品或与目标版本不符的文件。
- 轮换：旧证书仍有效时用旧证书签发包含新旧两枚指纹的过渡版本，再切换至新证书，后续移除旧指纹。跳过过渡版本的用户须经独立渠道重新核验安装包，不能降级为无指纹验证。

```powershell
# Example version; substitute the release tag without its leading v.
pwsh -NoProfile -File .\scripts\test-release.ps1 -Installer .\dist\Plume-IME-Setup.exe -ExpectedVersion 1.2.3
```

An empty pin list is **not publisher authentication**. Bootstrap trust independently. Ship the SHA-256 digest of each trusted DER leaf certificate in the installed updater, sign the final installer, then run the strict preflight above. It refuses missing pins and never runs the installer. Rotate via a release signed by the old certificate that trusts both, then switch signers and retire the old pin.

在隔离的 Windows 上从上一版设置窗口手动检查更新，验证取消、错误签名、证书不符和版本不符时不会关闭设置或启动安装器。通过校验时再验证 UAC、安装向导和重启后的输入。

## librime 缓存 · Build cache

缓存键覆盖构建脚本（含固定依赖摘要、内嵌代码与选项）、所选补丁内容、MSVC x64、Windows SDK、CMake、Ninja 等。仅当七个构建产物也完整且摘要匹配时才复用；缓存未命中时重新解压已校验的归档文件。

On Windows, run `scripts/build-librime.ps1` twice to confirm a warm hit. Change a selected patch or remove a cached helper executable in a disposable checkout; the next run must rebuild. Use `-Force` for untracked local SDK/header changes. The local cache is not a substitute for a trusted build environment.
