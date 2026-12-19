<p align="center">
  <b>English</b> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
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
- **49 languages**, following the system's.

## What BUNKER adds

**Shred files and folders.** <kbd>Shift</kbd>+right-click › *Shred permanently…* (or turn on
Settings › Context menu › "Always show every command in the right-click menu"; it is not in the
classic Windows menu). Every byte is overwritten once with random
data from end to end (NIST SP 800-88 "Clear"), hidden streams included; compressed files are
decompressed first so their real size is overwritten; the name is wiped by three renames before the
file is removed; links are never followed. Always confirmed by a click.

**Encrypt, hide, VeraCrypt: the *Protect* menu.** Right-click › *Protect*:

- *Encrypt with a password (OpenPGP)…* writes `name.gpg` beside the file, exactly as GnuPG writes it
  (AES-256, with its integrity check): GnuPG, Gpg4win's Kleopatra and every PGP program open it, and
  *Decrypt (OpenPGP)…* opens theirs, `.asc` included. Pure Rust, nothing to install; checked both
  ways against GnuPG 2.4.
- *Hide in a picture…* (select a picture and a file) hides the file inside a PNG copy of the picture.
  Stronger than the usual "LSB" tools: the file is encrypted first (Argon2id, ChaCha20-Poly1305) with
  nothing recognisable in it, its bits are scattered in an order drawn from the password, each pixel
  value moves by +1 or −1 at random (LSB matching, which the chi-square and RS tests do not see), and
  at most one value in four carries a bit. *Find a hidden file…* brings it back; a wrong password
  and a picture with nothing inside give the same answer. Send the picture as a file: messengers and
  social networks recompress pictures and destroy what they hide.
- *Mount with VeraCrypt…* on a `.hc` container (any file from <kbd>Shift</kbd>'s menu), *Dismount* on
  its drive, *New VeraCrypt container…*. VeraCrypt does the encryption and asks for the password in
  its own window, so it never appears on a command line. It must be installed
  (`winget install IDRIX.VeraCrypt`).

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

**Archives, faster than 7-Zip and Windows' tar.** Compression runs 1.8 to 6 times faster than both
on every format measured (ZIP, 7z, tar.gz, tar.zst), and its 7z files are no larger than 7-Zip's; a
ZIP of large files extracts four times faster. With thousands of small files, Windows' antivirus
checks every file written and sets the pace for every program: BUNKER then hands the work to
Windows' own tar, which the antivirus checks more lightly, and suggests a Dev Drive, where it goes
faster still. BUNKER never adds an antivirus exclusion. Pause and Cancel take effect at once.

**About twenty formats** open like folders or extract: besides ZIP, 7z, RAR, tar and ISO, also gz,
bz2, xz, zst, lz4, lzma, lzip and .Z, alone or around a tar; cpio, ar and .deb, .rpm, xar and macOS
.pkg, .cab, .lzh.

**Archive bombs are flagged.** An archive that would unpack into far more than it weighs, such as a
few kilobytes that turn into terabytes of zeros, is flagged in the preview and before extraction.
BUNKER asks whether to go on; it never refuses silently.

**Mount any disk image.** Right-click › *Mount* on ISO, IMG, VHD and VHDX, and also on the CD images
Windows cannot open (BIN/CUE, MDF/MDS, NRG, CDI, CCD): BUNKER turns them into an ISO and mounts it,
and the new drive opens in a tab.

**Search names with a regex, and inside files.** In the search box, `re:^IMG_\d{8}` matches names
with a regular expression, `content:invoice` finds the files that hold a text (UTF-8 or UTF-16, case
ignored), `content:re:VAT\s+\d+` applies an expression to their contents, and `hex:"4D 5A 90"` looks
for bytes, even in programs. They combine with `ext:pdf`; files of any size are read in pieces, and
the search stops at once. Right-click › *Regex pattern from the name…* makes expressions from a file
name, from the exact name to its general shape, tries them on the names of a folder chosen in a small
explorer, and copies them or searches with them.

**Agents can drive BUNKER.** `bunker --mcp` is an MCP server for AI agents and any MCP client;
`bunker call <tool>` runs one tool from a script. The tools only read: drives and folders, file
details, hashes, search, and showing a file in BUNKER. Off by default: Settings › Advanced › *Let
agents drive BUNKER*, with a switch per drive; every request is logged.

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
| `crates/rf-win` | everything that talks to Windows: copying, the Recycle Bin, thumbnails, the index, OCR, FTP / SFTP, shredding (`shred.rs`), the random generator (`rng.rs`), metadata (`metadata.rs`), disk images (`diskimage.rs`) |
| `crates/rf-core` | what does not depend on Windows: formats, sorting, tags, rename rules, history |
| `crates/rf-archive` | archives: [rarchive](https://github.com/gelenmedya/rarchive) reads them; BUNKER's parallel engine writes ZIP, 7z and tar and reads the extra formats |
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
