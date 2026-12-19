<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <b>Türkçe</b>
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
  <b>Dosyalarınızı sizin denetiminizde tutan, Windows için hızlı bir dosya yöneticisi.</b><br>
  Sekmeler, çift panel, klasör gibi açılan arşivler, <kbd>Boşluk</kbd> tuşuyla önizleme,<br>
  ve geride bırakmak istemediklerinizi temizlemek, yok etmek ve korumak için araçlar.
</p>

<p align="center">
  <a href="https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe"><b>Windows için indir</b></a> ·
  <a href="https://github.com/ledokter/bunker/releases">Tüm sürümler</a> ·
  <a href="PRIVACY.md">Gizlilik</a>
</p>

BUNKER, Özer Güzel'in ([gelenmedya](https://github.com/gelenmedya))
[rustyfiles](https://github.com/gelenmedya/rustyfiles) projesinin bir çatalıdır: Rust ile sıfırdan
yazılmış, diski asla beklemeyen bir dosya yöneticisi. BUNKER onun tamamını korur ve eskiden düzinelerce
ayrı programda aradığımız araçları ekler. Bkz. [Teşekkürler](#teşekkürler).

## Neler yapar

- **Gezinme.** Pencereye sürüklenebilen sekmeler, kayıtlı oturumlar, çift panel; Detaylar, ızgara,
  liste ve sütun görünümleri, gruplama, önizleme paneli, renk etiketleri, Raf, ağ paylaşımları, FTP ve
  SFTP.
- **Dosyalar.** Geri al ve yinele, toplu yeniden adlandırma, istek üzerine klasör boyutları, ağaç
  haritalı disk kullanımı, iki klasörü karşılaştırma, Gezgin'in tam sağ tık menüsü, diğer tüm
  uygulamalarla sürükle bırak.
- **Arşivler.** ZIP, 7z, RAR, tar ve ISO klasör gibi açılır; ZIP, 7z ve tar
  içeriden düzenlenebilir.
- **Arama.** Sürücülerinizin ad dizini ve uygulamalar, dosyalar, yer imleri ve Windows ayarları için
  hızlı arama (<kbd>Alt</kbd>+<kbd>Boşluk</kbd>).
- **Önizleme (DirectLook).** Bir dosya seçip <kbd>Boşluk</kbd> tuşuna basın: resimler, video ve ses,
  metin ve kod, PDF, arşivlerin içeriği. Tam ekran (<kbd>F11</kbd>), %800'e kadar yakınlaştırma,
  resimler için döndürme ve hizalama ızgarası, ve tüm kısayolların yardım tablosu (<kbd>F1</kbd>).
- **Windows.** İsteğe bağlı olarak varsayılan dosya yöneticisi, <kbd>Win</kbd>+<kbd>E</kbd> ve diğer
  uygulamaların Aç ve Kaydet pencereleri dahil. Deneysel: görev çubuğu yerine bir Dock ve kendine ait
  bir masaüstü.
- **49 dil**, sistemin diline uyar.

## BUNKER'ın ekledikleri

**Arşivler, 7-Zip'ten ve Windows'un tar aracından daha hızlı.** Ölçülen her biçimde (ZIP, 7z, tar.gz,
tar.zst) sıkıştırma ikisinden de 1,8 ila 6 kat daha hızlıdır ve 7z dosyaları 7-Zip'inkilerden büyük
değildir; büyük dosyalardan oluşan bir ZIP dört kat daha hızlı açılır. Binlerce küçük dosyada
Windows'un virüs koruması yazılan her dosyayı tarar ve tüm programların hızını o belirler: BUNKER bu
durumda işi, virüs korumasının daha hafif taradığı Windows'un kendi tar aracına devreder ve daha da
hızlı olduğu bir Dev Drive önerir. BUNKER virüs korumasına asla dışlama eklemez. Duraklat ve İptal
hemen etki eder.

**Yaklaşık yirmi biçim** klasör gibi açılır ya da çıkarılır: ZIP, 7z, RAR, tar ve ISO'nun yanında gz,
bz2, xz, zst, lz4, lzma, lzip ve .Z (tek başına ya da bir tar'ın çevresinde); cpio, ar ve .deb, .rpm,
xar ve macOS'un .pkg dosyaları, .cab, .lzh.

**Arşiv bombaları bildirilir.** Ağırlığının çok üzerinde açılacak bir arşiv (örneğin terabaytlarca
sıfıra dönüşen birkaç kilobayt), önizlemede ve çıkarmadan önce bildirilir. BUNKER devam edip
etmeyeceğinizi sorar; asla sessizce reddetmez.

**Her tür disk görüntüsünü bağlayın.** ISO, IMG, VHD ve VHDX'te, ayrıca Windows'un açamadığı CD
görüntülerinde (BIN/CUE, MDF/MDS, NRG, CDI, CCD) sağ tık › *Bağla*: BUNKER bunları ISO'ya çevirip
bağlar ve yeni sürücü bir sekmede açılır.

**Adları regex ile, dosyaların içinde arama.** Arama kutusunda `re:^IMG_\d{8}` adları düzenli ifadeyle
bulur, `content:fatura` bir metni içeren dosyaları (UTF-8 veya UTF-16, büyük/küçük harf fark etmez),
`content:re:KDV\s+\d+` içeriğe bir ifade uygular, `hex:"4D 5A 90"` ise baytları, programlarda bile,
arar. Hepsi `ext:pdf` ile birleşir; her boyuttaki dosya parça parça okunur ve arama anında durur. Sağ
tık › *Regex pattern from the name…* bir dosya adından, tam addan genel biçimine kadar ifadeler
üretir, bunları küçük bir gezginde seçilen bir klasörün adlarında dener, kopyalar ya da onlarla arar.

**Ajanlar BUNKER'ı yönetebilir.** `bunker --mcp`, yapay zekâ ajanları ve her MCP istemcisi için bir
MCP sunucusudur; `bunker call <araç>` bir betikten tek bir araç çalıştırır. Araçlar yalnızca okur:
sürücüler ve klasörler, dosya ayrıntıları, özetler (hash), arama ve bir dosyayı BUNKER'da gösterme.
Varsayılan olarak kapalıdır: Ayarlar › Gelişmiş › *Ajanlar BUNKER'ı yönetebilsin*, her sürücü için
ayrı bir anahtarla; her istek kayda geçer.

**Dosyaları ve klasörleri yok edin.** <kbd>Shift</kbd>+sağ tık › *Kalıcı olarak yok et…* (ya da
Ayarlar › Sağ tık menüsü › "Sağ tık menüsünde her zaman tüm komutlar" seçeneğini açın; klasik Windows
menüsünde yoktur). Her bayt baştan sona bir kez rastgele veriyle üzerine yazılır (NIST SP 800-88
"Clear"), gizli akışlar dahil; sıkıştırılmış dosyalar önce açılır, böylece gerçek boyutlarının üzerine
yazılır; dosya silinmeden önce adı üç yeniden adlandırmayla silinir; bağlantılar asla izlenmez. Her
zaman bir tıklamayla onaylanır.

**Şifreleme, gizleme, VeraCrypt: *Koru* menüsü.** Sağ tık › *Koru*:

- *Parola ile şifrele (OpenPGP)…* dosyanın yanına `ad.gpg` yazar, tam olarak GnuPG'nin yazdığı gibi
  (AES-256, bütünlük denetimiyle): GnuPG, Gpg4win'in Kleopatra'sı ve tüm PGP programları onu açar;
  *Şifre çöz (OpenPGP)…* de onlarınkini açar, `.asc` dahil. Saf Rust, kurulacak bir şey yok; GnuPG 2.4
  ile iki yönde de denendi.
- *Resimde gizle…* (bir resim ve bir dosya seçin) dosyayı resmin PNG kopyasının içine gizler. Bilinen
  "LSB" araçlarından daha güçlüdür: dosya önce şifrelenir (Argon2id, ChaCha20-Poly1305) ve içinde
  tanınabilir hiçbir şey kalmaz, bitleri paroladan türetilen bir sırayla dağıtılır, her piksel değeri
  rastgele +1 ya da −1 değişir (ki-kare ve RS testlerinin görmediği LSB eşleme) ve en fazla dört
  değerden biri bir bit taşır. *Gizli dosya bul…* onu geri getirir; yanlış parola ile içinde hiçbir şey
  olmayan bir resim aynı yanıtı verir. Resmi dosya olarak gönderin: mesajlaşma uygulamaları ve sosyal
  ağlar resimleri yeniden sıkıştırır ve gizlediklerini bozar.
- `.hc` kapsayıcısında *VeraCrypt ile bağla…* (<kbd>Shift</kbd> menüsünden her dosyada), sürücüsünde
  *Ayır (VeraCrypt)*, *Yeni VeraCrypt kapsayıcısı…*. Şifrelemeyi VeraCrypt yapar ve parolayı kendi
  penceresinde sorar, böylece parola hiçbir komut satırında görünmez. VeraCrypt'in kurulu olması
  gerekir (`winget install IDRIX.VeraCrypt`).

**Bilgisayar boştayken boş alanı silin.** Yalnızca prize takılıyken çalışan bir Windows zamanlanmış
görevi: SSD'lerde TRIM, sabit disklerde yalnızca alan boşaltıldığında boş alanın üzerine yazma, ve her
zaman 10 GB boş bırakılır. Görev durdurulsa bile doldurma dosyalarını Windows siler.

**Kendi rastgele sayı üreteci,** Bitcoin Core'unki gibi kurulmuştur: birkaç kaynakla (sistem, RDSEED /
RDRAND, saatler, programın durumu) beslenen SHA-512 ve ChaCha20, her çekişte yeniden anahtarlanır ve
açılışta denetlenir.

**Üst veri temizleyici.** JPEG, PNG ve WebP için: EXIF, GPS, XMP, IPTC, yorumları ve gömülü küçük
resmi kaldırır, yönlendirmeyi ve renk profilini korur. Önizlemenin EXIF panelinden ya da bir seçimde
sağ tık › *Üst verileri sil…* ile.

**Tüm tarihler tek yerde.** Çekim, sayısallaştırma ve değiştirme tarihleri (EXIF), GPS saati, XMP ve
Photoshop tarihleri, ve dosyanın kendi oluşturma / değiştirme / erişim zamanları: hepsini saat ve
dakika olarak kaydırın ya da çekim tarihini diğerlerinin hepsine kopyalayın. Yalnızca değiştirdiğiniz
tarihler yazılır.

**JDownloader** Ayarlar › Eklentiler'den kurulur, güncellenir ve güncellemeleri listelenir.

**İhtiyaç duymadığı şeyler daha az.** Ferry, HyperDownload ve rustyfiles'ın macOS sürümü BUNKER'da
yoktur ve BUNKER yalnızca bu deponun sürümlerinden güncellenir.

## Kurulum

**Windows 11** (Windows 10 denenmedi).
[bunker-win-Setup.exe dosyasını indirin](https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe)
ve açın. Windows "Windows bilgisayarınızı korudu" derse **Ek bilgi**'ye, ardından **Yine de çalıştır**'a
tıklayın: yükleyici kod imzalı değildir. BUNKER kendiliğinden açılır ve Başlat menünüzde yer alır.
Yönetici parolası gerekmez; güncellemeler arka planda sessizce kurulur.

Taşınabilir bir zip ve bir ARM64 yükleyicisi (`bunker-win-arm64-Setup.exe`)
[Sürümler](https://github.com/ledokter/bunker/releases) sayfasındadır.

rustyfiles'tan mı geliyorsunuz? BUNKER'ın ilk açılışı rustyfiles ayarlarınızı kopyalar
(`%APPDATA%\rustyfiles` klasöründen `%APPDATA%\bunker` klasörüne) ve eski klasöre dokunmaz; ardından
rustyfiles'ı Windows Ayarları › Uygulamalar'dan kaldırabilirsiniz.

<details>
<summary><b>Varsayılan dosya yöneticisi, kaldırma, Aç/Kaydet pencereleri</b></summary>

**Klasörler ve <kbd>Win</kbd>+<kbd>E</kbd> BUNKER'da:** Ayarlar › Gelişmiş › Varsayılan dosya
yöneticisi olarak ayarla seçeneğini açın. İstediğiniz zaman kapatabilirsiniz.

**Kaldırma** her uygulama gibi, Windows Ayarları › Uygulamalar'dan. BUNKER'ın değiştirdiği her şey
Dosya Gezgini'ne geri döner. Ayarlarınız, o klasörü silene kadar `%APPDATA%\bunker` içinde kalır.

**Diğer uygulamalardaki Aç/Kaydet pencereleri açılmıyor ya da çöküyor mu?** Bu, BUNKER'ın dosyaları
kaldırma yapılmadan silindiğinde olur (bir virüs tarayıcısı, bozuk bir güncelleme). BUNKER'ı yeniden
başlatmak sorunu çözer. Artık açılmıyorsa, bu PowerShell komutu tüm uygulamalara Windows'un kendi
penceresini geri verir:

```powershell
Remove-Item -Recurse "HKCU:\Software\Classes\CLSID\{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}", "HKCU:\Software\Classes\CLSID\{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}"
```

</details>

<details>
<summary><b>Kaynaktan derleme</b></summary>

[Rust](https://rustup.rs) 1.95 ya da daha yenisi ve "C++ ile masaüstü geliştirme" iş yüküyle Visual
Studio Build Tools gerekir.

```powershell
git clone https://github.com/ledokter/bunker
cd bunker
.\scripts\install.ps1            # derler, ardından kullanıcınız için kurar
.\scripts\install.ps1 -Default   # ayrıca varsayılan dosya yöneticisi yapar
.\scripts\install.ps1 -Uninstall
```

`cargo run --release -p rf-app --bin bunker` kurmadan başlatır.

</details>

## Kaputun altında

| Bölüm | Ne yapar |
|---|---|
| `crates/rf-app` | GPU üzerinde [GPUI](https://gpui.rs) ile çizilen arayüz; iki program: `bunker` ve `directlook` (önizleme, ayrı bir işlem) |
| `crates/rf-win` | Windows ile konuşan her şey: kopyalama, Geri Dönüşüm Kutusu, küçük resimler, dizin, OCR, FTP / SFTP, yok etme (`shred.rs`), rastgele sayı üreteci (`rng.rs`), üst veriler (`metadata.rs`), disk görüntülerini bağlama (`diskimage.rs`) |
| `crates/rf-core` | Windows'a bağlı olmayanlar: biçimler, sıralama, etiketler, yeniden adlandırma kuralları, geçmiş |
| `crates/rf-archive` | arşivler: [rarchive](https://github.com/gelenmedya/rarchive) okur; BUNKER'ın paralel motoru ZIP, 7z ve tar yazar ve ek biçimleri okur |
| `crates/rf-shellguard` | Dock durursa Windows'un görev çubuğunu geri getirir |
| `crates/rf-dialog` | diğer uygulamaların Aç / Kaydet pencereleri |

Ayarlar `%APPDATA%\bunker` içinde durur (`BUNKER_CONFIG_DIR` onları başka bir yere yönlendirir).
Telemetri yoktur: BUNKER'ın kurabileceği bağlantılar [gizlilik politikasında](PRIVACY.md) listelenir.

## Teşekkürler

BUNKER, **Özer Güzel ([gelenmedya](https://github.com/gelenmedya))** tarafından yazılan
**[rustyfiles](https://github.com/gelenmedya/rustyfiles)** sayesinde var: dosya yöneticisi, hızı,
arşiv motoru, DirectLook, Dock ve gördüğünüz neredeyse her şey oradan gelir. Onu yazdığınız ve MIT
lisansıyla paylaştığınız için teşekkürler. rustyfiles'ın yaptıklarını beğeniyorsanız yazarını
[GitHub Sponsors](https://github.com/sponsors/gelenmedya) ya da
[Buy Me a Coffee](https://buymeacoffee.com/ozerguzel) üzerinden destekleyin.

rustyfiles da şunlara teşekkür eder: özellikleri ve ayarlarıyla ona yön veren
[Files](https://github.com/files-community/Files); [GPUI](https://gpui.rs) ve
[Zed](https://github.com/zed-industries/zed) ekibi, [Longbridge](https://github.com/longbridge/gpui-kit)'in
gpui-kit'iyle birlikte; DirectLook'un ardındaki fikir için macOS Quick Look ve Paddy Xu'nun
[QuickLook](https://github.com/QL-Win/QuickLook) projesi; ve Alexander Roshal'ın UnRAR kaynak kodu.
[windows-rs](https://github.com/microsoft/windows-rs), [Velopack](https://velopack.io),
[Lucide](https://lucide.dev) ve [Tabler](https://tabler.io/icons) simgeleri ve daha birçok crate ile
yapılmıştır.

## Lisans

MIT, bkz. [LICENSE](LICENSE): rustyfiles için © Özer Güzel (gelenmedya), BUNKER değişiklikleri için
© ledokter. GPUI çatalı kendi deposunda Zed'in Apache-2.0 lisansını korur.
