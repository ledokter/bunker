<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <b>繁體中文</b> ·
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
  <b>一款快速的 Windows 檔案管理員，讓您的檔案始終在您的掌控之下。</b><br>
  分頁、雙欄、像資料夾一樣開啟的壓縮檔、按下 <kbd>Space</kbd> 的預覽，<br>
  還有清理、粉碎、保護您不想留在身後的東西的工具。
</p>

<p align="center">
  <a href="https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe"><b>下載 Windows 版</b></a> ·
  <a href="https://github.com/ledokter/bunker/releases">所有版本</a> ·
  <a href="PRIVACY.md">隱私</a>
</p>

BUNKER 是 [rustyfiles](https://github.com/gelenmedya/rustyfiles) 的一個 fork，後者由 Özer Güzel（[gelenmedya](https://github.com/gelenmedya)）以 Rust 從零寫成，是一款從不等待磁碟的檔案管理員。BUNKER 保留了它的全部，並加入我們過去常要在十幾個其他程式裡尋找的工具。請見[致謝](#致謝)。

## 功能

- **瀏覽。** 能拖出成視窗的分頁、已儲存的工作階段、雙欄、詳細資料、格線、清單與欄檢視、分組、預覽窗格、色彩標記、置放架、網路共用、FTP 與 SFTP。
- **檔案。** 復原與重做、批次重新命名、隨叫隨到的資料夾大小、用矩形樹狀圖看磁碟用量、比較兩個資料夾、完整的檔案總管內容功能表、與所有其他程式的拖放。
- **壓縮檔。** ZIP、7z、RAR、tar 與 ISO 像資料夾一樣開啟；ZIP、7z 與 tar 可以在內部編輯。
- **搜尋。** 各磁碟機的名稱索引，以及快速搜尋（<kbd>Alt</kbd>+<kbd>Space</kbd>），找應用程式、檔案、書籤與 Windows 設定。
- **預覽（DirectLook）。** 選取檔案按 <kbd>Space</kbd>：圖片、影片與音訊、文字與程式碼、PDF、壓縮檔內容。全螢幕（<kbd>F11</kbd>）、高達 800% 的縮放、旋轉與圖片對齊格線，還有列出全部快速鍵的說明表（<kbd>F1</kbd>）。
- **Windows。** 可選擇作為預設檔案管理員，包括 <kbd>Win</kbd>+<kbd>E</kbd> 與其他程式的開啟、儲存對話方塊。實驗性：取代工作列的 Dock，與一層自己的桌面。
- **49 種語言**，跟隨系統。

## BUNKER 新增的功能

**粉碎檔案與資料夾。** <kbd>Shift</kbd>+右鍵 › *Shred permanently…*（或在 設定 › 內容功能表 › 「右鍵選單中一律顯示所有命令」中開啟；傳統 Windows 功能表裡沒有這個命令）。每個位元組都會以隨機資料從頭到尾覆寫一次（NIST SP 800-88「Clear」），隱藏資料流也不例外；壓縮檔會先解壓，好讓真實大小也被覆寫；檔名在刪除前用三次重新命名抹掉；絕不跟隨連結。一律以點擊確認。

**加密、隱藏、VeraCrypt：*保護* 選單。** 按右鍵 › *保護*：

- *以密碼加密（OpenPGP）…* 會在檔案旁邊寫出 `name.gpg`，寫法與 GnuPG 所寫的完全相同
  （AES-256，含其完整性檢查）：GnuPG、Gpg4win 的 Kleopatra 和所有 PGP 程式都能開啟它，而
  *解密（OpenPGP）…* 也能開啟它們的檔案，`.asc` 包括在內。純 Rust，無須安裝任何東西；已與
  GnuPG 2.4 做過雙向核對。
- *藏入圖片…*（選取一張圖片與一個檔案）會把檔案藏進該圖片的 PNG 複本裡。
  比常見的「LSB」工具更強：檔案先經加密（Argon2id、ChaCha20-Poly1305），內容毫無可辨識之處，
  其位元以由密碼決定的順序打散，每個像素值隨機移動 +1 或 −1（即 LSB matching，卡方與 RS 測試
  都偵測不到），且每四個值中至多一個承載一個位元。*尋找隱藏的檔案…* 可將其取回；密碼錯誤與
  圖片裡什麼都沒有，結果完全相同。請把圖片當作檔案傳送：通訊軟體與社群網路會重新壓縮圖片，
  破壞其中所藏的東西。
- 對 `.hc` 容器（<kbd>Shift</kbd> 選單中的任何檔案）使用 *以 VeraCrypt 掛接…*，在其磁碟機上使用
  *卸載（VeraCrypt）*，另有 *新增 VeraCrypt 容器…*。加密由 VeraCrypt 執行，密碼在它自己的
  視窗中詢問，因此絕不會出現在命令列上。必須先安裝
  （`winget install IDRIX.VeraCrypt`）。

**電腦閒置時抹除可用空間。** 一條 Windows 排程工作，只在使用市電時：SSD 上做 TRIM；硬碟上僅在釋放過空間時覆寫可用空間；一律保留 10 GB 空間。就算工作被中止，Windows 也會刪除填充檔。

**自己的亂數產生器，** 構造如 Bitcoin Core：SHA-512 與 ChaCha20 由多個來源供種（系統、RDSEED / RDRAND、時鐘、程式自身狀態），每次取用都重新設定金鑰，啟動時自檢。

**中繼資料清理。** 針對 JPEG、PNG 與 WebP：移除 EXIF、GPS、XMP、IPTC、註解與內嵌縮圖，保留方向與色彩設定檔。從預覽的 EXIF 面板，或對選取內容按右鍵 › *Erase metadata…*。

**所有日期一處理。** 拍攝、數位化與修改日期（EXIF）、GPS 時間、XMP 與 Photoshop 日期，以及檔案自身的建立 / 修改 / 存取時間：把它們全部按小時與分鐘平移，或把拍攝日期複製到其餘每個日期。只有您變更的日期才會寫入。

**比 7-Zip 與 Windows 內建 tar 更快的壓縮檔處理。** 在測試的每種格式（ZIP、7z、tar.gz、tar.zst）上，壓縮速度都是兩者的 1.8 到 6 倍，產生的 7z 也不比 7-Zip 的大；大檔案的 ZIP 解壓縮快四倍。遇到成千上萬個小檔案時，Windows 的防毒會檢查每個寫入的檔案，所有程式都受它限速：這時 BUNKER 會把工作交給 Windows 內建的 tar（防毒檢查較輕），並建議改用更快的 Dev Drive。BUNKER 從不新增防毒排除項目。暫停與取消立即生效。

**約二十種格式**可以像資料夾一樣開啟或解壓縮：除了 ZIP、7z、RAR、tar 和 ISO，還有 gz、bz2、xz、zst、lz4、lzma、lzip 和 .Z（單獨或包著 tar），cpio、ar 與 .deb、.rpm、xar 與 macOS 的 .pkg、.cab、.lzh。

**提醒壓縮炸彈。** 解壓縮後遠大於本身大小的壓縮檔（例如幾 KB 變成幾 TB 的零），會在預覽中和解壓縮前標示出來。BUNKER 會詢問是否繼續，從不默默拒絕。

**掛接任何磁碟映像。** 在 ISO、IMG、VHD、VHDX 以及 Windows 無法開啟的 CD 映像（BIN/CUE、MDF/MDS、NRG、CDI、CCD）上按右鍵 › *掛接*：BUNKER 會將其轉換為 ISO 並掛接，新磁碟機會在分頁中開啟。

**用正規表示式搜尋檔名，也搜尋檔案內容。** 在搜尋框中，`re:^IMG_\d{8}` 以正規表示式比對檔名，`content:發票` 尋找含有某段文字的檔案（UTF-8 或 UTF-16，不分大小寫），`content:re:稅額\s*\d+` 對內容套用正規表示式，`hex:"4D 5A 90"` 尋找位元組，程式檔也可以。它們可與 `ext:pdf` 組合；任何大小的檔案都分段讀取，搜尋可隨時停止。右鍵 › *Regex pattern from the name…* 從檔名產生正規表示式，從精確名稱到一般形式，在小型檔案總管中選定的資料夾的檔名上試用，然後複製或直接搜尋。

**代理程式可以操控 BUNKER。** `bunker --mcp` 是給 AI 代理程式與任何 MCP 用戶端的 MCP 伺服器；`bunker call <工具>` 在指令碼中執行單一工具。這些工具只會讀取：磁碟機與資料夾、檔案詳細資料、雜湊、搜尋，以及在 BUNKER 中顯示檔案。預設關閉：設定 › 進階設定 › *讓代理程式操控 BUNKER*，每個磁碟機各有開關；每個要求都會記錄。

**JDownloader** 的安裝、更新與更新清單，在 設定 › 增益集。

**去掉了用不上的東西。** Ferry、HyperDownload 與 rustyfiles 的 macOS 版不是 BUNKER 的一部分；BUNKER 只從本儲存庫的版本發佈更新。

## 安裝

**Windows 11**（Windows 10 未測試）。[下載 bunker-win-Setup.exe](https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe) 並開啟它。如果 Windows 提示「Windows 已保護您的電腦」，請點 **更多資訊**，再點 **仍要執行**：安裝程式沒有程式碼簽章。BUNKER 會自己開啟，並進入您的開始功能表。不需要系統管理員密碼；更新會在背景悄悄安裝。

可攜式 zip 與 ARM64 安裝程式（`bunker-win-arm64-Setup.exe`）在[版本](https://github.com/ledokter/bunker/releases)頁面上。

從 rustyfiles 過來嗎？BUNKER 第一次啟動會複製您的 rustyfiles 設定（從 `%APPDATA%\rustyfiles` 到 `%APPDATA%\bunker`），舊資料夾原封不動；之後您可以在 Windows 設定 › 應用程式 解除安裝 rustyfiles。

<details>
<summary><b>預設檔案管理員、解除安裝、開啟/儲存對話方塊</b></summary>

**資料夾與 <kbd>Win</kbd>+<kbd>E</kbd> 用 BUNKER：** 在 設定 › 進階設定 › 「設為預設檔案管理員」中開啟。隨時可以關閉。

**解除安裝** 和其他應用程式一樣，在 Windows 設定 › 應用程式。BUNKER 改過的東西都會交還檔案總管。您的設定留在 `%APPDATA%\bunker`，直到您刪除這個資料夾。

**其他程式的開啟/儲存對話方塊失靈或當機** —— 是不是在 BUNKER 的檔案沒經解除安裝就被刪掉之後（防毒軟體、失敗的更新）？重新開啟 BUNKER 就能修復。如果它再也啟動不了，這條 PowerShell 命令會把 Windows 自己的對話方塊還給每個程式：

```powershell
Remove-Item -Recurse "HKCU:\Software\Classes\CLSID\{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}", "HKCU:\Software\Classes\CLSID\{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}"
```

</details>

<details>
<summary><b>從原始碼建置</b></summary>

需要 [Rust](https://rustup.rs) 1.95 或更新版本，以及裝有「使用 C++ 的桌面開發」工作負載的 Visual Studio Build Tools。

```powershell
git clone https://github.com/ledokter/bunker
cd bunker
.\scripts\install.ps1            # builds, then installs for your user
.\scripts\install.ps1 -Default   # also makes it the default file manager
.\scripts\install.ps1 -Uninstall
```

`cargo run --release -p rf-app --bin bunker` 不安裝直接執行。

</details>

## 內部實作

| 部分 | 作用 |
|---|---|
| `crates/rf-app` | 介面，由 GPU 透過 [GPUI](https://gpui.rs) 繪製；兩個程式：`bunker` 與 `directlook`（預覽，獨立處理程序） |
| `crates/rf-win` | 與 Windows 打交道的一切：複製、資源回收筒、縮圖、索引、OCR、FTP / SFTP、粉碎（`shred.rs`）、亂數產生器（`rng.rs`）、中繼資料（`metadata.rs`）、磁碟映像（`diskimage.rs`） |
| `crates/rf-core` | 不依賴 Windows 的部分：格式、排序、標籤、重新命名規則、歷程記錄 |
| `crates/rf-archive` | 壓縮檔，由 [rarchive](https://github.com/gelenmedya/rarchive) 讀取；BUNKER 的平行引擎寫入 ZIP、7z 和 tar，並讀取新增格式 |
| `crates/rf-shellguard` | Dock 停止時把 Windows 工作列恢復回來 |
| `crates/rf-dialog` | 其他程式的開啟 / 儲存對話方塊 |

設定保存在 `%APPDATA%\bunker`（`BUNKER_CONFIG_DIR` 可把它們指到別處）。沒有遙測：BUNKER 可能建立的連線都列在[隱私權原則](PRIVACY.md)裡。

## 致謝

BUNKER 得以存在，靠的是 **Özer Güzel（[gelenmedya](https://github.com/gelenmedya)）** 的 **[rustyfiles](https://github.com/gelenmedya/rustyfiles)**：檔案管理員、它的速度、壓縮檔引擎、DirectLook、Dock，以及您看到的幾乎一切，都來自那裡。感謝寫出它並以 MIT 授權分享。如果您喜歡 rustyfiles 做的事，請在 [GitHub Sponsors](https://github.com/sponsors/gelenmedya) 或 [Buy Me a Coffee](https://buymeacoffee.com/ozerguzel) 上支持它的作者。

rustyfiles 自己也要感謝 [Files](https://github.com/files-community/Files)，它的功能與設定塑造了 rustyfiles；[GPUI](https://gpui.rs) 與 [Zed](https://github.com/zed-industries/zed) 團隊，連同 [Longbridge](https://github.com/longbridge/gpui-kit) 的 gpui-kit；給了 DirectLook 靈感的 macOS Quick Look 與 Paddy Xu 的 [QuickLook](https://github.com/QL-Win/QuickLook)；以及 Alexander Roshal 的 UnRAR 原始碼。建置用了 [windows-rs](https://github.com/microsoft/windows-rs)、[Velopack](https://velopack.io)、[Lucide](https://lucide.dev) 與 [Tabler](https://tabler.io/icons) 圖示，還有許多其他 crate。

## 授權條款

MIT，見 [LICENSE](LICENSE)：© Özer Güzel (gelenmedya) 的 rustyfiles，© ledokter 的 BUNKER 變更。GPUI 的 fork 在其自己的儲存庫中保留 Zed 的 Apache-2.0 授權。
