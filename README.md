<p align="center">
  <b>English</b> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a>
</p>

<p align="center">
  <img alt="BUNKER" src="crates/rf-app/assets/bunker.png" width="160">
</p>

<h1 align="center">BUNKER</h1>

<p align="center">
  <b>A fast file manager for Windows that keeps your files under your control.</b><br>
  Tabs, dual panes, archives that open like folders, a preview on <kbd>Space</kbd>,<br>
  and the tools to clean, shred and protect what you no longer want to leave behind.
</p>

<p align="center">
  <a href="https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe"><b>Download for Windows</b></a> ·
  <a href="https://github.com/ledokter/bunker/releases">All releases</a> ·
  <a href="PRIVACY.md">Privacy</a>
</p>

BUNKER is a fork of [rustyfiles](https://github.com/gelenmedya/rustyfiles) by Özer Güzel
([gelenmedya](https://github.com/gelenmedya)), a file manager written from scratch in Rust that never
waits on the disk. BUNKER keeps all of it and adds the tools we used to look for in a dozen separate
programs. See [Credits](#credits).

## What it does

- **Browsing.** Tabs you can drag out into a window, saved sessions, dual pane, Details, grid, list
  and column views, grouping, a preview pane, colour tags, the Shelf, network shares, FTP and SFTP.
- **Files.** Undo and redo, bulk rename, folder sizes on demand, disk usage with a treemap, compare
  two folders, the full Explorer context menu, drag and drop with every other app.
- **Archives.** ZIP, 7z, RAR, tar and ISO open like folders; ZIP, 7z and tar can be edited inside.
- **Search.** A name index of your drives, and quick search (<kbd>Alt</kbd>+<kbd>Space</kbd>) for
  apps, files, bookmarks and Windows' settings.
- **Preview (DirectLook).** Select a file and press <kbd>Space</kbd>: images, video and audio,
  text and code, PDF, the contents of archives. Full screen (<kbd>F11</kbd>), zoom up to 800 %,
  rotation and an alignment grid for pictures, and a help table of every shortcut (<kbd>F1</kbd>).
- **Windows.** Optionally the default file manager, including <kbd>Win</kbd>+<kbd>E</kbd> and other
  apps' Open and Save dialogs. Experimental: a Dock in place of the taskbar, and a desktop of its own.
- **48 languages**, following the system's.

## What BUNKER adds

**Shred files and folders.** <kbd>Shift</kbd>+right-click › *Shred permanently…* (or turn on
Settings › Context menu › "Always show every command in the right-click menu"; it is not in the
classic Windows menu). Every byte is overwritten once with random
data from end to end (NIST SP 800-88 "Clear"), hidden streams included; compressed files are
decompressed first so their real size is overwritten; the name is wiped by three renames before the
file is removed; links are never followed. Always confirmed by a click.

**Wipe free space while the PC is idle.** A Windows scheduled task, on mains power only: TRIM on
SSDs, an overwrite of the free space on hard disks only when space was freed, and 10 GB always left
free. The fill files are deleted by Windows even if the task is stopped.

**Its own random generator,** built like Bitcoin Core's: SHA-512 and ChaCha20 fed by several sources
(the system, RDSEED / RDRAND, clocks, the program's state), re-keyed on every draw and checked at
start-up.

**Metadata cleaner.** For JPEG, PNG and WebP: removes EXIF, GPS, XMP, IPTC, comments and the
embedded thumbnail, keeps the orientation and the colour profile. From the EXIF panel of the preview,
or right-click › *Erase metadata…* on a selection.

**Every date in one place.** Shot, digitized and modified dates (EXIF), the GPS time, XMP and
Photoshop dates, and the file's own created / modified / accessed times: shift them all by hours and
minutes, or copy the shooting date to every other one. Only the dates you change are written.

**JDownloader** installed, updated and its updates listed from Settings › Add-ons.

**Fewer things it does not need.** Ferry, HyperDownload and the macOS build of rustyfiles are not
part of BUNKER, and BUNKER updates only from this repository's releases.

## Install

**Windows 11** (Windows 10 is untested).
[Download bunker-win-Setup.exe](https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe)
and open it. If Windows says "Windows protected your PC", click **More info**, then **Run anyway**:
the installer is not code-signed. BUNKER opens by itself and is in your Start menu. No administrator
password; updates install quietly in the background.

A portable zip and an ARM64 installer (`bunker-win-arm64-Setup.exe`) are on the
[Releases](https://github.com/ledokter/bunker/releases) page.

Coming from rustyfiles? The first start of BUNKER copies your rustyfiles settings
(`%APPDATA%\rustyfiles` to `%APPDATA%\bunker`) and leaves the old folder untouched; you can then
uninstall rustyfiles from Windows Settings › Apps.

<details>
<summary><b>Default file manager, uninstalling, Open/Save dialogs</b></summary>

**Folders and <kbd>Win</kbd>+<kbd>E</kbd> in BUNKER:** turn on Settings › Advanced › Set as
default file manager. You can turn it off any time.

**Uninstall** like any app, from Windows Settings › Apps. Everything BUNKER changed goes back to
File Explorer. Your settings stay in `%APPDATA%\bunker` until you delete that folder.

**Open/Save dialogs in other apps fail or crash** after BUNKER's files were removed without an
uninstall (a virus scanner, a broken update)? Starting BUNKER again fixes it. If it no longer
starts, this PowerShell command gives every app Windows' own dialog back:

```powershell
Remove-Item -Recurse "HKCU:\Software\Classes\CLSID\{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}", "HKCU:\Software\Classes\CLSID\{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}"
```

</details>

<details>
<summary><b>Build from source</b></summary>

You need [Rust](https://rustup.rs) 1.95 or newer and the Visual Studio Build Tools with the
"Desktop development with C++" workload.

```powershell
git clone https://github.com/ledokter/bunker
cd bunker
.\scripts\install.ps1            # builds, then installs for your user
.\scripts\install.ps1 -Default   # also makes it the default file manager
.\scripts\install.ps1 -Uninstall
```

`cargo run --release -p rf-app --bin bunker` starts it without installing.

</details>

## Under the hood

| Part | What it does |
|---|---|
| `crates/rf-app` | the interface, drawn on the GPU with [GPUI](https://gpui.rs); two programs: `bunker` and `directlook` (the preview, a process of its own) |
| `crates/rf-win` | everything that talks to Windows: copying, the Recycle Bin, thumbnails, the index, OCR, FTP / SFTP, shredding (`shred.rs`), the random generator (`rng.rs`), metadata (`metadata.rs`) |
| `crates/rf-core` | what does not depend on Windows: formats, sorting, tags, rename rules, history |
| `crates/rf-archive` | archives, read by [rarchive](https://github.com/gelenmedya/rarchive) |
| `crates/rf-shellguard` | puts Windows' taskbar back if the Dock stops |
| `crates/rf-dialog` | other apps' Open / Save dialogs |

Settings live in `%APPDATA%\bunker` (`BUNKER_CONFIG_DIR` points them elsewhere). There is no
telemetry: the connections BUNKER can make are listed in the [privacy policy](PRIVACY.md).

## Credits

BUNKER exists because of **[rustyfiles](https://github.com/gelenmedya/rustyfiles)** by
**Özer Güzel ([gelenmedya](https://github.com/gelenmedya))**: the file manager, its speed, the
archive engine, DirectLook, the Dock and almost everything you see come from there. Thank you for
writing it and for sharing it under the MIT license. If you like what rustyfiles does, support its
author on [GitHub Sponsors](https://github.com/sponsors/gelenmedya) or
[Buy Me a Coffee](https://buymeacoffee.com/ozerguzel).

rustyfiles itself thanks [Files](https://github.com/files-community/Files), whose features and
settings shaped it; [GPUI](https://gpui.rs) and the [Zed](https://github.com/zed-industries/zed)
team, with [Longbridge](https://github.com/longbridge/gpui-kit)'s gpui-kit; macOS Quick Look and
[QuickLook](https://github.com/QL-Win/QuickLook) by Paddy Xu for the idea behind DirectLook; and the
UnRAR source by Alexander Roshal. Built with [windows-rs](https://github.com/microsoft/windows-rs),
[Velopack](https://velopack.io), [Lucide](https://lucide.dev) and [Tabler](https://tabler.io/icons)
icons, and many more crates.

## License

MIT, see [LICENSE](LICENSE): © Özer Güzel (gelenmedya) for rustyfiles, © ledokter for the BUNKER
changes. The GPUI fork keeps Zed's Apache-2.0 license in its own repository.
