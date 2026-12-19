<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.ja.md">日本語</a> ·
  <b>简体中文</b> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

<p align="center">
  <img alt="BUNKER" src="docs/readme/bunker-banner.png" width="640">
</p>

<p align="center">
  <a href="https://github.com/ledokter/bunker/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/ledokter/bunker?style=for-the-badge&label=release&color=F3C752&labelColor=191818"></a>
  <a href="https://github.com/ledokter/bunker/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/ledokter/bunker/total?style=for-the-badge&label=downloads&color=F3C752&labelColor=191818"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-2EA043?style=for-the-badge&labelColor=191818"></a>
  <a href="https://github.com/ledokter/bunker/actions/workflows/release.yml"><img alt="Build" src="https://img.shields.io/github/actions/workflow/status/ledokter/bunker/release.yml?style=for-the-badge&label=build&labelColor=191818"></a>
</p>

<p align="center">
  <img alt="Windows 11" src="https://img.shields.io/badge/Windows-11-0078D4?style=for-the-badge&logo=windows11&logoColor=white&labelColor=191818">
  <img alt="100% Rust" src="https://img.shields.io/badge/100%25-Rust-CE422B?style=for-the-badge&logo=rust&logoColor=white&labelColor=191818">
  <img alt="49 languages" src="https://img.shields.io/badge/languages-49-8957E5?style=for-the-badge&labelColor=191818">
</p>

<p align="center">
  <a href="PRIVACY.md"><img alt="Telemetry: none" src="https://img.shields.io/badge/telemetry-none-F3C752?style=for-the-badge&labelColor=191818"></a>
  <img alt="Shred: NIST SP 800-88" src="https://img.shields.io/badge/shred-NIST%20SP%20800--88-F3C752?style=for-the-badge&labelColor=191818">
  <img alt="OpenPGP: GnuPG compatible" src="https://img.shields.io/badge/OpenPGP-GnuPG%20compatible-F3C752?style=for-the-badge&labelColor=191818">
  <img alt="Steganography: Argon2id + ChaCha20-Poly1305" src="https://img.shields.io/badge/stego-Argon2id%20%2B%20ChaCha20--Poly1305-F3C752?style=for-the-badge&labelColor=191818">
  <img alt="VeraCrypt" src="https://img.shields.io/badge/VeraCrypt-integrated-F3C752?style=for-the-badge&labelColor=191818">
</p>

<p align="center">
  <b>一款快速的 Windows 文件管理器，让您的文件始终在您的掌控之下。</b><br>
  标签页、双栏、像文件夹一样打开的压缩包、按下 <kbd>Space</kbd> 的预览，<br>
  还有清理、粉碎、保护您不想留在身后的东西的工具。
</p>

<p align="center">
  <a href="https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe"><b>下载 Windows 版</b></a> ·
  <a href="https://github.com/ledokter/bunker/releases">所有版本</a> ·
  <a href="PRIVACY.md">隐私</a>
</p>

BUNKER 是 [rustyfiles](https://github.com/gelenmedya/rustyfiles) 的一个 fork，后者由 Özer Güzel（[gelenmedya](https://github.com/gelenmedya)）用 Rust 从零写成，是一款从不等待磁盘的文件管理器。BUNKER 保留了它的全部，并加入我们过去常要在十几个其他程序里寻找的工具。参见[鸣谢](#鸣谢)。

## 功能

- **浏览。** 能拖出成窗口的标签页、已保存的会话、双栏、详细信息、网格、列表和列视图、分组、预览窗格、颜色标记、中转站、网络共享、FTP 和 SFTP。
- **文件。** 撤销和重做、批量重命名、随叫随到的文件夹大小、用矩形树图看磁盘占用、比较两个文件夹、完整的资源管理器上下文菜单、与所有其他程序的拖放。
- **压缩包。** ZIP、7z、RAR、tar 和 ISO 像文件夹一样打开；ZIP、7z 和 tar 可以在内部编辑。
- **搜索。** 各驱动器的名称索引，以及快速搜索（<kbd>Alt</kbd>+<kbd>Space</kbd>），找应用、文件、书签和 Windows 设置。
- **预览（DirectLook）。** 选中文件按下 <kbd>Space</kbd>：图片、视频和音频、文本和代码、PDF、压缩包内容。全屏（<kbd>F11</kbd>）、高达 800% 的缩放、旋转和图片对齐网格，还有列出全部快捷键的说明表（<kbd>F1</kbd>）。
- **Windows。** 可选择作为默认文件管理器，包括 <kbd>Win</kbd>+<kbd>E</kbd> 和其他程序的打开、保存对话框。实验性：取代任务栏的 Dock，和一层自己的桌面。
- **49 种语言**，跟随系统。

## BUNKER 新增的功能

**粉碎文件和文件夹。** <kbd>Shift</kbd>+右键 › *Shred permanently…*（或在 设置 › 上下文菜单 › “右键菜单中始终显示所有命令” 中开启；经典 Windows 菜单里没有这个命令）。每个字节都会用随机数据从头到尾覆盖一次（NIST SP 800-88“Clear”），隐藏数据流也不例外；压缩文件会先解压，好让真实大小也被覆盖；文件名在删除前用三次重命名抹掉；从不跟随链接。始终以点击确认。

- *用密码加密（OpenPGP）…* 会在文件旁边生成 `name.gpg`，与 GnuPG 写出的完全一样
  （AES-256，带其完整性校验）：GnuPG、Gpg4win 的 Kleopatra 以及所有 PGP 程序都能打开它，而
  *解密（OpenPGP）…* 也能打开它们加密的文件，`.asc` 包括在内。纯 Rust，无需安装任何东西；
  已与 GnuPG 2.4 做过双向互测。
- *藏入图片…*（选择一张图片和一个文件）会把文件藏进这张图片的一个 PNG 副本里。
  比常见的“LSB”工具更强：文件会先被加密（Argon2id、ChaCha20-Poly1305），里面没有
  任何可辨认的内容；它的比特按一个由密码得出的顺序散布；每个像素值随机移动 +1 或 −1
  （LSB matching，卡方检验和 RS 检验都看不出来）；且每四个值中至多有一个承载比特。
  *查找隐藏的文件…* 把它找回来；密码打错和图片里空无一物，给出的结果相同。请把图片
  当作文件发送：即时通讯软件和社交网络会重新压缩图片，毁掉其中隐藏的东西。
- 对 `.hc` 容器（<kbd>Shift</kbd> 菜单里的任意文件）点 *用 VeraCrypt 装载…*，在其驱动器上点
  *卸载（VeraCrypt）*，另外还有 *新建 VeraCrypt 容器…*。加密由 VeraCrypt 完成，密码在它自己的
  窗口里询问，因此从不出现在命令行上。必须先安装（`winget install IDRIX.VeraCrypt`）。

**电脑空闲时擦除空闲空间。** 一条 Windows 计划任务，只在使用市电时：SSD 上做 TRIM；机械硬盘上只有释放过空间时才覆盖空闲空间；始终保留 10 GB 空闲。就算任务被中止，Windows 也会删除填充文件。

**自己的随机数生成器，** 构造如 Bitcoin Core：SHA-512 和 ChaCha20 由多个来源供种（系统、RDSEED / RDRAND、时钟、程序自身状态），每次取用都重新设定密钥，启动时自检。

**元数据清理。** 针对 JPEG、PNG 和 WebP：移除 EXIF、GPS、XMP、IPTC、注释和内嵌缩略图，保留方向和颜色配置文件。从预览的 EXIF 面板，或对选中内容 右键 › *Erase metadata…*。

**所有日期一处理。** 拍摄、数字化和修改日期（EXIF）、GPS 时间、XMP 和 Photoshop 日期，以及文件自身的创建 / 修改 / 访问时间：把它们全部按小时和分钟平移，或把拍摄日期复制到其余每个日期。只有您改动的日期才会写入。

**比 7-Zip 和 Windows 自带的 tar 更快的压缩包处理。** 在测试的每种格式（ZIP、7z、tar.gz、tar.zst）上，压缩速度都是两者的 1.8 到 6 倍，生成的 7z 也不比 7-Zip 的大；大文件的 ZIP 解压快四倍。遇到成千上万个小文件时，Windows 的杀毒软件会检查每个写入的文件，所有程序都受它限速：这时 BUNKER 会把工作交给 Windows 自带的 tar（杀毒检查更轻），并建议使用更快的 Dev Drive。BUNKER 从不添加杀毒排除项。暂停和取消立即生效。

**约二十种格式**可以像文件夹一样打开或解压：除 ZIP、7z、RAR、tar 和 ISO 外，还有 gz、bz2、xz、zst、lz4、lzma、lzip 和 .Z（单独或包着 tar），cpio、ar 和 .deb、.rpm、xar 和 macOS 的 .pkg、.cab、.lzh。

**提示压缩包炸弹。** 解压后远大于自身体积的压缩包（例如几 KB 变成几 TB 的零），会在预览中和解压前被标出。BUNKER 会询问是否继续，从不默默拒绝。

**装载任意磁盘映像。** 在 ISO、IMG、VHD、VHDX 以及 Windows 打不开的 CD 映像（BIN/CUE、MDF/MDS、NRG、CDI、CCD）上右键 › *装载*：BUNKER 将其转换为 ISO 并装载，新驱动器在标签页中打开。

**用正则表达式搜索文件名，也搜索文件内容。** 在搜索框中，`re:^IMG_\d{8}` 用正则表达式匹配文件名，`content:发票` 查找包含某段文字的文件（UTF-8 或 UTF-16，不区分大小写），`content:re:税额\s*\d+` 对内容应用正则表达式，`hex:"4D 5A 90"` 查找字节，程序文件也行。它们可与 `ext:pdf` 组合；任何大小的文件都分块读取，搜索可随时停止。右键 › *Regex pattern from the name…* 从文件名生成正则表达式，从精确名称到一般形式，在小型浏览器中选定的文件夹的文件名上试用，然后复制或直接搜索。

**智能体可以操控 BUNKER。** `bunker --mcp` 是面向 AI 智能体和任何 MCP 客户端的 MCP 服务器；`bunker call <工具>` 在脚本中运行单个工具。这些工具只读：驱动器和文件夹、文件详情、哈希、搜索，以及在 BUNKER 中显示文件。默认关闭：设置 › 高级选项 › *让智能体操控 BUNKER*，每个驱动器单独开关；每个请求都会记录。

**JDownloader** 的安装、更新和更新列表，在 设置 › 加载项。

**去掉了用不上的东西。** Ferry、HyperDownload 和 rustyfiles 的 macOS 版不是 BUNKER 的一部分；BUNKER 只从本仓库的版本发布更新。

## 安装

**Windows 11**（Windows 10 未测试）。[下载 bunker-win-Setup.exe](https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe) 并打开它。如果 Windows 提示“Windows 已保护你的电脑”，请点 **更多信息**，再点 **仍要运行**：安装程序没有代码签名。BUNKER 会自己打开，并进入您的开始菜单。不需要管理员密码；更新会在后台悄悄安装。

便携 zip 和 ARM64 安装程序（`bunker-win-arm64-Setup.exe`）在[版本](https://github.com/ledokter/bunker/releases)页面上。

从 rustyfiles 过来吗？BUNKER 第一次启动会复制您的 rustyfiles 设置（从 `%APPDATA%\rustyfiles` 到 `%APPDATA%\bunker`），旧文件夹保持原样；之后您可以在 Windows 设置 › 应用 里卸载 rustyfiles。

<details>
<summary><b>默认文件管理器、卸载、打开/保存对话框</b></summary>

**文件夹和 <kbd>Win</kbd>+<kbd>E</kbd> 用 BUNKER：** 在 设置 › 高级选项 › “设为默认文件管理器” 中打开。随时可以关掉。

**卸载** 和其他应用一样，在 Windows 设置 › 应用。BUNKER 改过的东西都会交还资源管理器。您的设置留在 `%APPDATA%\bunker`，直到您删除这个文件夹。

**其他程序的打开/保存对话框失灵或崩溃** —— 是不是在 BUNKER 的文件没经卸载就被删掉之后（杀毒软件、失败的更新）？重新打开 BUNKER 就能修复。如果它再也启动不了，这条 PowerShell 命令会把 Windows 自己的对话框还给每个程序：

```powershell
Remove-Item -Recurse "HKCU:\Software\Classes\CLSID\{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}", "HKCU:\Software\Classes\CLSID\{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}"
```

</details>

<details>
<summary><b>从源码构建</b></summary>

需要 [Rust](https://rustup.rs) 1.95 或更新版本，以及装有“使用 C++ 的桌面开发”工作负载的 Visual Studio Build Tools。

```powershell
git clone https://github.com/ledokter/bunker
cd bunker
.\scripts\install.ps1            # builds, then installs for your user
.\scripts\install.ps1 -Default   # also makes it the default file manager
.\scripts\install.ps1 -Uninstall
```

`cargo run --release -p rf-app --bin bunker` 不安装直接运行。

</details>

## 内部实现

| 部分 | 作用 |
|---|---|
| `crates/rf-app` | 界面，由 GPU 通过 [GPUI](https://gpui.rs) 绘制；两个程序：`bunker` 和 `directlook`（预览，独立进程） |
| `crates/rf-win` | 与 Windows 打交道的一切：复制、回收站、缩略图、索引、OCR、FTP / SFTP、粉碎（`shred.rs`）、随机数生成器（`rng.rs`）、元数据（`metadata.rs`）、磁盘映像（`diskimage.rs`） |
| `crates/rf-core` | 不依赖 Windows 的部分：格式、排序、标签、重命名规则、历史记录 |
| `crates/rf-archive` | 压缩包，由 [rarchive](https://github.com/gelenmedya/rarchive) 读取；BUNKER 的并行引擎写入 ZIP、7z 和 tar，并读取新增格式 |
| `crates/rf-shellguard` | Dock 停止时把 Windows 任务栏恢复回来 |
| `crates/rf-dialog` | 其他程序的打开 / 保存对话框 |

设置保存在 `%APPDATA%\bunker`（`BUNKER_CONFIG_DIR` 可把它们指到别处）。没有遥测：BUNKER 可能建立的连接都列在[隐私政策](PRIVACY.md)里。

## 鸣谢

BUNKER 得以存在，靠的是 **Özer Güzel（[gelenmedya](https://github.com/gelenmedya)）** 的 **[rustyfiles](https://github.com/gelenmedya/rustyfiles)**：文件管理器、它的速度、压缩包引擎、DirectLook、Dock，以及您看到的几乎一切，都来自那里。感谢写出它并以 MIT 许可证分享。如果您喜欢 rustyfiles 做的事，请在 [GitHub Sponsors](https://github.com/sponsors/gelenmedya) 或 [Buy Me a Coffee](https://buymeacoffee.com/ozerguzel) 上支持它的作者。

rustyfiles 自己也要感谢 [Files](https://github.com/files-community/Files)，它的功能和设置塑造了 rustyfiles；[GPUI](https://gpui.rs) 和 [Zed](https://github.com/zed-industries/zed) 团队，连同 [Longbridge](https://github.com/longbridge/gpui-kit) 的 gpui-kit；给了 DirectLook 灵感的 macOS Quick Look 与 Paddy Xu 的 [QuickLook](https://github.com/QL-Win/QuickLook)；以及 Alexander Roshal 的 UnRAR 源代码。构建用了 [windows-rs](https://github.com/microsoft/windows-rs)、[Velopack](https://velopack.io)、[Lucide](https://lucide.dev) 与 [Tabler](https://tabler.io/icons) 图标，还有许多其他 crate。

## 许可证

MIT，见 [LICENSE](LICENSE)：© Özer Güzel (gelenmedya) 的 rustyfiles，© ledokter 的 BUNKER 改动。GPUI 的 fork 在其自己的仓库中保留 Zed 的 Apache-2.0 许可证。
