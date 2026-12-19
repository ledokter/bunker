<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <b>日本語</b> ·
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
  <b>ファイルをあなたの管理下に保つ、Windows 用の高速なファイル マネージャー。</b><br>
  タブ、2 ペイン、フォルダーのように開くアーカイブ、<kbd>Space</kbd> でのプレビュー、<br>
  そしてもう残しておきたくないものを掃除し、シュレッドし、保護するための道具。
</p>

<p align="center">
  <a href="https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe"><b>Windows 向けダウンロード</b></a> ·
  <a href="https://github.com/ledokter/bunker/releases">すべてのリリース</a> ·
  <a href="PRIVACY.md">プライバシー</a>
</p>

BUNKER は、Özer Güzel さん（[gelenmedya](https://github.com/gelenmedya)）の [rustyfiles](https://github.com/gelenmedya/rustyfiles) のフォークです。ゼロから Rust で書かれた、ディスクを決して待たないファイル マネージャーです。BUNKER はそのすべてを残し、これまで十数個の別々のプログラムで探していた道具を加えます。[クレジット](#クレジット)をご覧ください。

## できること

- **閲覧。** ウィンドウとして引き出せるタブ、保存されたセッション、2 ペイン、詳細・グリッド・リスト・列の表示、グループ化、プレビュー ペイン、色タグ、シェルフ、ネットワーク共有、FTP と SFTP。
- **ファイル。** 元に戻す/やり直し、一括リネーム、必要なときのフォルダー サイズ、ツリーマップでのディスク使用量、2 フォルダーの比較、エクスプローラーの完全なコンテキスト メニュー、あらゆる他アプリへのドラッグ アンド ドロップ。
- **アーカイブ。** ZIP、7z、RAR、tar、ISO はフォルダーのように開き、ZIP、7z、tar は内側から編集できます。
- **検索。** ドライブの名前インデックスと、クイック検索（<kbd>Alt</kbd>+<kbd>Space</kbd>）。アプリ、ファイル、ブックマーク、Windows の設定が対象です。
- **プレビュー (DirectLook)。** ファイルを選んで <kbd>Space</kbd> を押すと:画像、動画と音声、テキストとコード、PDF、アーカイブの中身。全画面（<kbd>F11</kbd>）、最大 800% の拡大、回転と画像用の整列グリッド、そして全ショートカットのヘルプ表（<kbd>F1</kbd>）。
- **Windows。** 好みで既定のファイル マネージャーに。<kbd>Win</kbd>+<kbd>E</kbd> や他アプリの「開く」「保存」ダイアログも。実験的な機能:タスクバーの代わりの Dock と、専用のデスクトップ。
- **49 言語**、システムの言語に合わせます。

## BUNKER の追加機能

**ファイルとフォルダーのシュレッド。** <kbd>Shift</kbd>+右クリック › *Shred permanently…*（または設定 › コンテキスト メニュー › 「右クリック メニューに常にすべてのコマンドを表示」をオンにします。クラシックな Windows メニューにはこのコマンドはありません）。すべてのバイトが、隠しストリームも含めて、端から端までランダム データで 1 回上書きされます（NIST SP 800-88 の「Clear」）。圧縮されたファイルは、その本来のサイズが上書きされるよう、先に展開されます。名前は、ファイルを取り除く前に 3 回のリネームで消去されます。リンクをたどることは、決してありません。必ずクリックによる確認が入ります。

**暗号化、隠蔽、VeraCrypt: *保護*メニュー。** 右クリック › *保護*:

- *パスワードで暗号化(OpenPGP)…* は `name.gpg` をファイルのそばに書き出します。GnuPGが書くのと
  まったく同じ形式です（AES-256、その完全性チェック付き）。GnuPG、Gpg4winのKleopatraをはじめ
  あらゆるPGPプログラムがこれを開け、*復号(OpenPGP)…* は相手のもの（`.asc` を含む）も開けます。
  純粋なRust製でインストールは不要。GnuPG 2.4と双方向に検証済みです。
- *画像に隠す…*（画像とファイルを選択）は、ファイルを画像のPNGコピーの中に隠します。定番の
  「LSB」ツールより強固です。ファイルは（Argon2id、ChaCha20-Poly1305）でまず暗号化され、
  識別できるものは何も含まれず、そのビットはパスワードから導いた順序で散らされます。各ピクセル値は
  ランダムに+1か−1だけ動き（LSBマッチングで、カイ二乗検定とRS検定では見えません）、ビットを運ぶのは
  最大でも4つに1つの値だけです。*隠されたファイルを検索…* で取り出せます。間違ったパスワードでも、
  中身のない画像でも、答えは同じです。画像はファイルとして送ってください。メッセンジャーや
  SNSは画像を再圧縮して、隠れていたものを壊してしまいます。
- `.hc` コンテナ（<kbd>Shift</kbd>のメニューにある任意のファイル）に *VeraCryptでマウント…*、
  そのドライブに *マウント解除(VeraCrypt)*、*新規VeraCryptコンテナ…*。実際の暗号化はVeraCryptが
  行い、パスワードは専用のウィンドウで尋ねるので、コマンドラインに現れることはありません。
  インストールが必要です（`winget install IDRIX.VeraCrypt`）。

**PC が暇な間に空き領域をワイプ。** Windows のスケジュール済みタスク。AC 電源のときだけ:SSD では TRIM、HDD では空きができたときにだけ空き領域を上書き、そして常に 10 GB を空けておきます。フィル用ファイルは、タスクが止まっていても Windows が削除します。

**独自の乱数生成器。** Bitcoin Core と同じ発想で作られたもの:SHA-512 と ChaCha20 が複数のソース（システム、RDSEED / RDRAND、クロック、プログラムの状態）から入力を受け、取り出しのたびに鍵を作り直し、起動時に検査します。

**メタデータ クリーナー。** JPEG、PNG、WebP 向け:EXIF、GPS、XMP、IPTC、コメント、埋め込みサムネイルを取り除き、向きとカラー プロファイルは保持します。プレビューの EXIF パネルから、または選択物の上での右クリック › *Erase metadata…* から。

**日付を一か所に。** 撮影・スキャン・更新の日付（EXIF）、GPS の時刻、XMP と Photoshop の日付、そしてファイル自身の作成 / 更新 / アクセス時刻:すべてを時間と分でずらすか、撮影日をほかのすべてにコピーします。書き込まれるのは、あなたが変えた日付だけです。

**7-Zip や Windows の tar より速いアーカイブ。** 測定したすべての形式（ZIP、7z、tar.gz、tar.zst）で、圧縮は両者より 1.8〜6 倍速く、7z ファイルのサイズも 7-Zip 以下です。大きなファイルの ZIP は 4 倍速く展開できます。小さなファイルが何千もある場合は、Windows のウイルス対策が書き込まれるファイルを一つずつ検査し、どのプログラムでもそれが速度の上限になります。そのとき BUNKER は、検査が軽い Windows 標準の tar に処理を任せ、さらに速い Dev Drive の利用を提案します。ウイルス対策に除外を追加することは決してありません。一時停止とキャンセルはすぐに効きます。

**約 20 の形式**をフォルダーのように開いたり展開したりできます。ZIP、7z、RAR、tar、ISO に加えて、gz、bz2、xz、zst、lz4、lzma、lzip、.Z（単体でも tar と組み合わせても）、cpio、ar と .deb、.rpm、xar と macOS の .pkg、.cab、.lzh。

**アーカイブ爆弾を警告。** 数キロバイトが何テラバイトものゼロに膨らむような、サイズに比べて極端に大きく展開されるアーカイブは、プレビューと展開前に警告されます。続けるかどうかは BUNKER が尋ねます。黙って拒否することはありません。

**あらゆるディスクイメージをマウント。** ISO、IMG、VHD、VHDX、さらに Windows が開けない CD イメージ（BIN/CUE、MDF/MDS、NRG、CDI、CCD）を右クリック › *マウント*。BUNKER が ISO に変換してマウントし、新しいドライブがタブで開きます。

**正規表現で名前を、ファイルの中身も検索。** 検索ボックスで `re:^IMG_\d{8}` は正規表現で名前を、`content:請求書` はテキストを含むファイルを（UTF-8 または UTF-16、大文字小文字を区別しない）探し、`content:re:税\s*\d+` は中身に正規表現を適用し、`hex:"4D 5A 90"` はプログラムの中でもバイト列を探します。`ext:pdf` と組み合わせられ、どんなサイズのファイルも少しずつ読み、検索はすぐに止められます。右クリック › *Regex pattern from the name…* はファイル名から、正確な名前から一般的な形まで正規表現を作り、小さなエクスプローラーで選んだフォルダーの名前で試して、コピーまたは検索します。

**エージェントが BUNKER を操作できます。** `bunker --mcp` は AI エージェントやあらゆる MCP クライアント向けの MCP サーバーで、`bunker call <ツール>` はスクリプトからツールを 1 つ実行します。ツールは読み取りのみです：ドライブとフォルダー、ファイルの詳細、ハッシュ、検索、BUNKER でのファイル表示。既定ではオフ：設定 › 高度な設定 › *エージェントに BUNKER を操作させる*。ドライブごとにスイッチがあり、すべての要求が記録されます。

**JDownloader** のインストール、更新、そして更新の一覧は、設定 › アドオンから。

**余分なものは減らしています。** Ferry、HyperDownload、rustyfiles の macOS ビルドは BUNKER には含まれません。また、BUNKER の更新はこのリポジトリのリリースからのみ受け取ります。

## インストール

**Windows 11**（Windows 10 は未検証）。[bunker-win-Setup.exe のダウンロード](https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe)をした上で開きます。Windows が「Windows によって PC が保護されました」と言ったら **詳細情報** を押し、それから **実行** を押します:インストーラーにはコード署名がありません。BUNKER は自分で開き、スタート メニューに入ります。管理者のパスワードは不要。更新はバックグラウンドで静かに入ります。

ポータブル zip と ARM64 インストーラー（`bunker-win-arm64-Setup.exe`）は、[リリース](https://github.com/ledokter/bunker/releases)ページにあります。

rustyfiles から来ましたか？初回起動時に BUNKER は rustyfiles の設定をコピーし（`%APPDATA%\rustyfiles` から `%APPDATA%\bunker` へ）、古いフォルダーはそのままにします。その後、rustyfiles は Windows の設定 › アプリからアンインストールできます。

<details>
<summary><b>既定のファイル マネージャー、アンインストール、開く/保存ダイアログ</b></summary>

**フォルダーと <kbd>Win</kbd>+<kbd>E</kbd> を BUNKER で:**設定 › 高度な設定 › 「既定のファイル マネージャーに設定」をオンにします。いつでもオフにできます。

**アンインストール** ほかのアプリと同じく、Windows の設定 › アプリから。BUNKER が変えたものは、すべてエクスプローラーに戻ります。設定は `%APPDATA%\bunker` に、このフォルダーを削除するまで残ります。

**他のアプリの「開く」「保存」ダイアログが失敗したり落ちたりする** —— これは、BUNKER のファイルがアンインストールせずに削除された（ウイルス対策ソフト、失敗した更新）後ではないですか？BUNKER をもう一度起動すれば直ります。起動しなくなった場合、この PowerShell コマンドが、すべてのアプリに Windows 純正のダイアログを返します:

```powershell
Remove-Item -Recurse "HKCU:\Software\Classes\CLSID\{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}", "HKCU:\Software\Classes\CLSID\{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}"
```

</details>

<details>
<summary><b>ソースからビルド</b></summary>

[Rust](https://rustup.rs) 1.95 以降と、「C++ によるデスクトップ開発」のワークロード入り Visual Studio Build Tools が必要です。

```powershell
git clone https://github.com/ledokter/bunker
cd bunker
.\scripts\install.ps1            # builds, then installs for your user
.\scripts\install.ps1 -Default   # also makes it the default file manager
.\scripts\install.ps1 -Uninstall
```

`cargo run --release -p rf-app --bin bunker` は、インストールせずに起動します。

</details>

## 内部の仕組み

| 部品 | 役割 |
|---|---|
| `crates/rf-app` | インターフェイス。GPU の上で [GPUI](https://gpui.rs) が描画します。2 つのプログラム:`bunker` と `directlook`（プレビュー、独立したプロセス） |
| `crates/rf-win` | Windows と話すすべてのこと:コピー、ごみ箱、サムネイル、インデックス、OCR、FTP / SFTP、シュレッド（`shred.rs`）、乱数生成器（`rng.rs`）、メタデータ（`metadata.rs`）、ディスクイメージ（`diskimage.rs`） |
| `crates/rf-core` | Windows に依存しない部分:形式、並べ替え、タグ、リネームの規則、履歴 |
| `crates/rf-archive` | アーカイブ。[rarchive](https://github.com/gelenmedya/rarchive) が読み込み、BUNKER の並列エンジンが ZIP、7z、tar を書き込み、追加形式を読み込みます |
| `crates/rf-shellguard` | Dock が止まったら、Windows のタスクバーを元に戻します |
| `crates/rf-dialog` | 他のアプリの「開く / 保存」ダイアログ |

設定は `%APPDATA%\bunker` にあります（`BUNKER_CONFIG_DIR` で別の場所へ移せます）。テレメトリーはありません:BUNKER が張り得る接続は、[プライバシー ポリシー](PRIVACY.md)に一覧があります。

## クレジット

BUNKER があるのは、**Özer Güzel さん（[gelenmedya](https://github.com/gelenmedya)）**の **[rustyfiles](https://github.com/gelenmedya/rustyfiles)** のおかげです:ファイル マネージャー、その速さ、アーカイブ エンジン、DirectLook、Dock、そして見えるものほとんどすべてはそこから来ています。MIT ライセンスで書いて共有してくださったことに感謝します。rustyfiles の仕事が気に入ったら、[GitHub Sponsors](https://github.com/sponsors/gelenmedya) や [Buy Me a Coffee](https://buymeacoffee.com/ozerguzel) で作者を支援できます。

rustyfiles 自身も、機能と設定の手本となった [Files](https://github.com/files-community/Files)、[GPUI](https://gpui.rs) と [Zed](https://github.com/zed-industries/zed) のチーム（[Longbridge](https://github.com/longbridge/gpui-kit) の gpui-kit）、DirectLook の着想源となった macOS の Quick Look と Paddy Xu さんの [QuickLook](https://github.com/QL-Win/QuickLook)、そして Alexander Roshal さんの UnRAR ソースに感謝しています。作成に使ったのは [windows-rs](https://github.com/microsoft/windows-rs)、[Velopack](https://velopack.io)、[Lucide](https://lucide.dev) と [Tabler](https://tabler.io/icons) のアイコン、ほかにも多数のクレートです。

## ライセンス

MIT。[LICENSE](LICENSE) をご覧ください:rustyfiles は © Özer Güzel (gelenmedya)、BUNKER への変更は © ledokter。GPUI のフォークは Zed の Apache-2.0 ライセンスを自身のリポジトリ内で保っています。
