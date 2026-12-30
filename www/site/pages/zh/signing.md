# 代码签名政策

文件目前还没有签名：SignPath Foundation 接受本项目后，本政策立即生效。

免费代码签名由 [SignPath.io](https://about.signpath.io/) 提供，证书由 [SignPath Foundation](https://signpath.org/) 提供。

## 哪些文件会签名

* 在项目发布页面上发布的 Windows 程序 `radiopyra.exe` 和 Windows 安装程序 `RadioPyra-<版本>-setup.exe`。
* 只有由项目的 GitHub Actions 工作流（`.github/workflows/release.yml`）使用本仓库的公开源代码构建的文件，才会提交签名。FFmpeg 在同一工作流中从源代码构建，并包含在 `radiopyra.exe` 中。安装程序内的卸载程序也会签名。

## 团队和职责

* 提交者和审查者：[Jakub Górny 及贡献者](https://github.com/external-user-84/radiopyra/graphs/contributors)。
* 批准者（在 SignPath 中批准每个签名请求）：Jakub Górny（[external-user-84](https://github.com/external-user-84)）。

所有团队成员在 GitHub 和 SignPath 上都使用多重身份验证。

## 隐私政策

除非用户或者安装、运行本程序的人明确要求，否则本程序不会向其他联网系统传输任何信息。具体来说，RadioPyra：

* 连接用户选择播放的电台；
* 从 `radiopyra.com` 下载电台数据库并检查程序更新，该网站没有响应时改用 GitHub（两项都可以在选项中关闭）；只有在用户点击“立即更新”后，才会从 GitHub Releases 下载并安装程序更新；
* 在 MusicBrainz 和 Cover Art Archive 查找正在播放的歌曲的封面（会发送电台播出的歌名），用于封面视图和系统的媒体面板；可以在选项中关闭；
* 用户打开电台详细信息时，从电台数据库中的地址下载台标（与封面使用同一个选项）；
* 不发送遥测数据、统计数据、安装标识符或收听数据，也不向 Radio-Browser 报告任何内容。

每次请求中发送的 User-Agent 只包含程序名称、版本和项目地址。
