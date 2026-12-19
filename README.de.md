<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <b>Deutsch</b> ·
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
  <b>Ein schneller Dateimanager für Windows, der Ihre Dateien unter Ihrer Kontrolle behält.</b><br>
  Tabs, Doppelfenster, Archive, die sich wie Ordner öffnen, eine Vorschau auf <kbd>Space</kbd>,<br>
  und Werkzeuge, um zu säubern, zu schreddern und zu schützen, was Sie nicht mehr zurücklassen wollen.
</p>

<p align="center">
  <a href="https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe"><b>Für Windows herunterladen</b></a> ·
  <a href="https://github.com/ledokter/bunker/releases">Alle Versionen</a> ·
  <a href="PRIVACY.md">Datenschutz</a>
</p>

BUNKER ist ein Fork von [rustyfiles](https://github.com/gelenmedya/rustyfiles) von Özer Güzel
([gelenmedya](https://github.com/gelenmedya)), einem Dateimanager, der von Grund auf in Rust
geschrieben ist und nie auf die Platte wartet. BUNKER behält das alles und ergänzt die Werkzeuge,
die wir früher in einem Dutzend getrennter Programme gesucht haben. Siehe
[Danksagung](#danksagung).

## Was es kann

- **Navigation.** Tabs, die man als eigenes Fenster herausziehen kann, gespeicherte Sitzungen,
  Doppelfenster, die Ansichten Details, Raster, Liste und Spalten, Gruppierung, ein Vorschaubereich,
  Farbetiketten, die Ablage, Netzwerkfreigaben, FTP und SFTP.
- **Dateien.** Rückgängig und Wiederherstellen, Stapelumbenennung, Ordnergrößen auf Abruf,
  Speicherplatzbelegung als Treemap, zwei Ordner vergleichen, das komplette Kontextmenü des
  Datei-Explorers, Drag-and-Drop mit jeder anderen Anwendung.
- **Archive.** ZIP, 7z, RAR, tar und ISO öffnen sich wie Ordner; ZIP, 7z und tar lassen sich von
  innen bearbeiten.
- **Suche.** Ein Namensindex Ihrer Laufwerke und die Schnellsuche (<kbd>Alt</kbd>+<kbd>Space</kbd>)
  für Anwendungen, Dateien, Lesezeichen und Windows-Einstellungen.
- **Vorschau (DirectLook).** Wählen Sie eine Datei und drücken Sie <kbd>Space</kbd>: Bilder, Video
  und Ton, Text und Code, PDF, der Inhalt von Archiven. Vollbild (<kbd>F11</kbd>), Zoom bis 800 %,
  Drehung und ein Ausrichtungsraster für Bilder sowie eine Hilfetabelle aller Tastenkürzel
  (<kbd>F1</kbd>).
- **Windows.** Auf Wunsch der Standard-Dateimanager, einschließlich <kbd>Win</kbd>+<kbd>E</kbd> und
  der Öffnen- und Speichern-Dialoge anderer Anwendungen. Experimentell: ein Dock an der Stelle der
  Taskleiste und ein eigener Desktop.
- **49 Sprachen**, der Systemsprache folgend.

## Was BUNKER hinzufügt

**Dateien und Ordner schreddern.** <kbd>Shift</kbd>+Rechtsklick › *Shred permanently…* (oder
schalten Sie Einstellungen › Kontextmenü › „Immer alle Befehle im Kontextmenü“ ein; im klassischen
Windows-Menü steht der Befehl nicht). Jedes Byte wird einmal mit Zufallsdaten von einem Ende zum
anderen überschrieben (NIST SP 800-88 „Clear“), versteckte Datenströme eingeschlossen; komprimierte
Dateien werden vorher entpackt, damit ihre echte Größe überschrieben wird; der Name wird durch drei
Umbenennungen ausgelöscht, bevor die Datei entfernt wird; Verknüpfungen werden niemals verfolgt.
Bestätigt wird alles immer mit einem Klick.

**Verschlüsseln, verstecken, VeraCrypt: das Menü *Schützen*.** Rechtsklick › *Schützen*:

- *Mit Passwort verschlüsseln (OpenPGP)…* schreibt `name.gpg` neben die Datei, genau so, wie GnuPG es
  schreibt (AES-256, mit dessen Integritätsprüfung): GnuPG, Gpg4wins Kleopatra und jedes PGP-Programm
  öffnen sie, und *Entschlüsseln (OpenPGP)…* öffnet dafür deren, `.asc` eingeschlossen. Pures Rust,
  nichts zu installieren; in beide Richtungen gegen GnuPG 2.4 geprüft.
- *In einem Bild verstecken…* (Bild und Datei auswählen) versteckt die Datei in einer PNG-Kopie des
  Bildes. Stärker als die üblichen „LSB“-Werkzeuge: die Datei wird zuerst verschlüsselt (Argon2id,
  ChaCha20-Poly1305), mit nichts Erkennbarem darin, ihre Bits werden in einer aus dem Passwort
  abgeleiteten Reihenfolge verstreut, jeder Pixelwert verschiebt sich zufällig um +1 oder −1 (LSB
  matching, was die Chi-Quadrat- und RS-Tests nicht sehen), und höchstens einer von vier Werten
  trägt ein Bit. *Versteckte Datei suchen…* holt sie zurück; ein falsches Passwort und ein Bild, in
  dem nichts steckt, geben dieselbe Antwort. Bild als Datei verschicken: Messenger und soziale
  Netzwerke komprimieren Bilder neu und zerstören, was sie verstecken.
- *Mit VeraCrypt einbinden…* auf einem `.hc`-Container (eine beliebige Datei aus dem
  <kbd>Shift</kbd>-Menü), *Aushängen (VeraCrypt)* auf dessen Laufwerk, *Neuer
  VeraCrypt-Container…*. VeraCrypt macht die Verschlüsselung und fragt das Passwort in seinem
  eigenen Fenster ab, damit es nie auf einer Befehlszeile erscheint. Es muss installiert sein
  (`winget install IDRIX.VeraCrypt`).

**Freien Speicherplatz löschen, solange der PC nichts tut.** Eine geplante Aufgabe von Windows, nur
bei Netzbetrieb: TRIM auf SSDs, eine Überschreibung des freien Platzes auf Festplatten nur, wenn
Platz freigeworden ist, und immer 10 GB frei gelassen. Die Füll-Dateien löscht Windows auch dann,
wenn die Aufgabe gestoppt wird.

**Ein eigener Zufallsgenerator,** gebaut wie der von Bitcoin Core: SHA-512 und ChaCha20, gespeist
aus mehreren Quellen (das System, RDSEED / RDRAND, die Uhren, der Zustand des Programms), bei jedem
Wurf mit neuem Schlüssel versehen und beim Start geprüft.

**Metadatenreiniger.** Für JPEG, PNG und WebP: entfernt EXIF, GPS, XMP, IPTC, Kommentare und die
eingebetteten Miniaturbilder, behält Ausrichtung und Farbprofil. Aus dem EXIF-Bereich der Vorschau
oder Rechtsklick › *Erase metadata…* bei einer Auswahl.

**Alle Daten an einer Stelle.** Aufnahme-, Digitalisierungs- und Änderungsdaten (EXIF), die
GPS-Zeit, XMP- und Photoshop-Daten sowie die eigenen Erstellt / Geändert / Zugegriffen-Zeiten der
Datei: alle um Stunden und Minuten verschieben oder das Aufnahmedatum auf alle anderen kopieren.
Geschrieben werden nur die Daten, die Sie ändern.

**Archive, schneller als 7-Zip und das tar von Windows.** Die Kompression ist bei jedem gemessenen
Format (ZIP, 7z, tar.gz, tar.zst) 1,8- bis 6-mal schneller als beide, und die 7z-Dateien sind nicht
größer als die von 7-Zip; ein ZIP mit großen Dateien entpackt sich viermal schneller. Bei Tausenden
kleiner Dateien prüft der Virenschutz von Windows jede geschriebene Datei und gibt allen Programmen
das Tempo vor: BUNKER übergibt die Arbeit dann an das tar von Windows, das der Virenschutz leichter
prüft, und schlägt ein Dev Drive vor, auf dem es noch schneller geht. BUNKER fügt nie eine Ausnahme im
Virenschutz hinzu. Pause und Abbrechen greifen sofort.

**Rund zwanzig Formate** öffnen sich wie Ordner oder lassen sich entpacken: neben ZIP, 7z, RAR, tar und
ISO auch gz, bz2, xz, zst, lz4, lzma, lzip und .Z, allein oder um ein tar; cpio, ar und .deb, .rpm, xar
und .pkg von macOS, .cab, .lzh.

**Archivbomben werden gemeldet.** Ein Archiv, das sich zu weit mehr als seiner Größe entpacken würde,
etwa ein paar Kilobyte, die zu Terabytes an Nullen werden, wird in der Vorschau und vor dem Entpacken
gemeldet. BUNKER fragt, ob es weitergehen soll; es verweigert nie stillschweigend.

**Jedes Disk-Image einbinden.** Rechtsklick › *Einbinden* bei ISO, IMG, VHD und VHDX, und auch bei
CD-Images, die Windows nicht öffnet (BIN/CUE, MDF/MDS, NRG, CDI, CCD): BUNKER wandelt sie in ein ISO um
und bindet es ein, und das neue Laufwerk öffnet sich in einem Tab.

**Namen per Regex suchen, und in Dateien.** Im Suchfeld findet `re:^IMG_\d{8}` Namen per regulärem
Ausdruck, `content:Rechnung` die Dateien, die einen Text enthalten (UTF-8 oder UTF-16, ohne
Groß-/Kleinschreibung), `content:re:MwSt\s+\d+` wendet einen Ausdruck auf den Inhalt an, und
`hex:"4D 5A 90"` sucht Bytes, auch in Programmen. Alles lässt sich mit `ext:pdf` kombinieren; Dateien
jeder Größe werden stückweise gelesen, und die Suche hält sofort an. Rechtsklick › *Regex pattern from
the name…* bildet Ausdrücke aus einem Dateinamen, vom genauen Namen bis zu seiner allgemeinen Form,
probiert sie an den Namen eines Ordners aus, der in einem kleinen Explorer gewählt wird, und kopiert
sie oder sucht damit.

**Agenten können BUNKER steuern.** `bunker --mcp` ist ein MCP-Server für KI-Agenten und jeden
MCP-Client; `bunker call <Werkzeug>` führt ein Werkzeug aus einem Skript aus. Die Werkzeuge lesen nur:
Laufwerke und Ordner, Dateidetails, Hashes, Suche und das Anzeigen einer Datei in BUNKER.
Standardmäßig aus: Einstellungen › Erweitert › *Agents BUNKER steuern lassen*, mit einem Schalter pro
Laufwerk; jede Anfrage wird protokolliert.

**JDownloader** installiert, aktualisiert und mit gelisteten Updates – alles von Einstellungen ›
Add-ons aus.

**Weniger Zeug, das es nicht braucht.** Ferry, HyperDownload und die macOS-Version von rustyfiles
sind nicht Teil von BUNKER, und BUNKER aktualisiert sich nur über die Versionen dieses Repositories.

## Installation

**Windows 11** (Windows 10 ist ungetestet).
[bunker-win-Setup.exe herunterladen](https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe)
und öffnen. Meldet Windows „Windows hat Ihren PC geschützt“, klicken Sie auf
**Weitere Informationen** und danach auf **Trotzdem ausführen**: das Installationsprogramm hat
keine Code-Signatur. BUNKER öffnet sich von selbst und steht in Ihrem Startmenü. Kein
Administrator-Passwort; Updates installieren sich still im Hintergrund.

Ein portables Zip und ein ARM64-Installationsprogramm (`bunker-win-arm64-Setup.exe`) stehen auf der
Seite [Releases](https://github.com/ledokter/bunker/releases).

Kommen Sie von rustyfiles? Beim ersten Start kopiert BUNKER Ihre rustyfiles-Einstellungen
(`%APPDATA%\rustyfiles` nach `%APPDATA%\bunker`) und lässt den alten Ordner unberührt; danach
können Sie rustyfiles in den Windows-Einstellungen › Apps deinstallieren.

<details>
<summary><b>Standard-Dateimanager, Deinstallation, Öffnen-/Speichern-Dialoge</b></summary>

**Ordner und <kbd>Win</kbd>+<kbd>E</kbd> in BUNKER:** aktivieren Sie Einstellungen › Erweitert › Als
Standard-Dateimanager festlegen. Sie können das jederzeit wieder ausschalten.

**Deinstallation** wie bei jeder anderen Anwendung, aus den Windows-Einstellungen › Apps. Alles, was
BUNKER geändert hatte, geht an den Datei-Explorer zurück. Ihre Einstellungen bleiben in
`%APPDATA%\bunker`, bis Sie diesen Ordner löschen.

**Die Öffnen-/Speichern-Dialoge anderer Anwendungen schlagen fehl oder stürzen ab,** nachdem die
Dateien von BUNKER ohne Deinstallation entfernt wurden (ein Virenscanner, ein fehlgeschlagenes
Update)? BUNKER noch einmal zu starten löst es. Startet es nicht mehr, gibt dieser
PowerShell-Befehl allen Anwendungen den eigenen Dialog von Windows zurück:

```powershell
Remove-Item -Recurse "HKCU:\Software\Classes\CLSID\{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}", "HKCU:\Software\Classes\CLSID\{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}"
```

</details>

<details>
<summary><b>Aus dem Quellcode bauen</b></summary>

Sie brauchen [Rust](https://rustup.rs) 1.95 oder neuer und die Visual Studio Build Tools mit der
Arbeitslast „Desktopentwicklung mit C++“.

```powershell
git clone https://github.com/ledokter/bunker
cd bunker
.\scripts\install.ps1            # builds, then installs for your user
.\scripts\install.ps1 -Default   # also makes it the default file manager
.\scripts\install.ps1 -Uninstall
```

`cargo run --release -p rf-app --bin bunker` startet ihn ohne Installation.

</details>

## Unter der Haube

| Teil | Was es tut |
|---|---|
| `crates/rf-app` | die Oberfläche, von der GPU gezeichnet mit [GPUI](https://gpui.rs); zwei Programme: `bunker` und `directlook` (die Vorschau, ein eigener Prozess) |
| `crates/rf-win` | alles, was mit Windows spricht: Kopieren, der Papierkorb, Miniaturbilder, der Index, OCR, FTP / SFTP, das Schreddern (`shred.rs`), der Zufallsgenerator (`rng.rs`), die Metadaten (`metadata.rs`), Disk-Images (`diskimage.rs`) |
| `crates/rf-core` | was nicht von Windows abhängt: Formate, Sortierung, Etiketten, Umbenennungsregeln, Verlauf |
| `crates/rf-archive` | Archive: [rarchive](https://github.com/gelenmedya/rarchive) liest sie; die parallele Engine von BUNKER schreibt ZIP, 7z und tar und liest die zusätzlichen Formate |
| `crates/rf-shellguard` | setzt die Taskleiste von Windows zurück, falls das Dock stoppt |
| `crates/rf-dialog` | die Öffnen- / Speichern-Dialoge anderer Anwendungen |

Die Einstellungen liegen in `%APPDATA%\bunker` (`BUNKER_CONFIG_DIR` legt sie woanders ab). Keine
Telemetrie: die Verbindungen, die BUNKER aufbauen kann, listet die
[Datenschutzerklärung](PRIVACY.md).

## Danksagung

BUNKER gibt es dank **[rustyfiles](https://github.com/gelenmedya/rustyfiles)** von **Özer Güzel
([gelenmedya](https://github.com/gelenmedya))**: der Dateimanager, seine Geschwindigkeit, die
Archiv-Engine, DirectLook, das Dock und fast alles, was Sie sehen, kommen von dort. Danke, dass Sie
es geschrieben und unter der MIT-Lizenz geteilt haben. Wenn Ihnen gefällt, was rustyfiles tut,
unterstützen Sie seinen Autor auf [GitHub Sponsors](https://github.com/sponsors/gelenmedya) oder
[Buy Me a Coffee](https://buymeacoffee.com/ozerguzel).

rustyfiles selbst dankt [Files](https://github.com/files-community/Files), dessen Funktionen und
Einstellungen es geformt haben; [GPUI](https://gpui.rs) und dem Team von
[Zed](https://github.com/zed-industries/zed), mit gpui-kit von
[Longbridge](https://github.com/longbridge/gpui-kit); Quick Look von macOS und
[QuickLook](https://github.com/QL-Win/QuickLook) von Paddy Xu für die Idee hinter DirectLook; und
dem UnRAR-Quellcode von Alexander Roshal. Gebaut mit
[windows-rs](https://github.com/microsoft/windows-rs), [Velopack](https://velopack.io), den
Symbolen von [Lucide](https://lucide.dev) und [Tabler](https://tabler.io/icons) und vielen
weiteren Crates.

## Lizenz

MIT, siehe [LICENSE](LICENSE): © Özer Güzel (gelenmedya) für rustyfiles, © ledokter für die
Änderungen an BUNKER. Der GPUI-Fork behält die Apache-2.0-Lizenz von Zed in seinem eigenen
Repository.
