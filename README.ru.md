<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <b>Русский</b> ·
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
  <b>Быстрый файловый менеджер для Windows, который держит ваши файлы под вашим контролем.</b><br>
  Вкладки, две панели, архивы, которые открываются как папки, предпросмотр по <kbd>Space</kbd>,<br>
  и инструменты, чтобы чистить, уничтожать и защищать то, что вам больше не нужно оставлять после себя.
</p>

<p align="center">
  <a href="https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe"><b>Скачать для Windows</b></a> ·
  <a href="https://github.com/ledokter/bunker/releases">Все выпуски</a> ·
  <a href="PRIVACY.md">Конфиденциальность</a>
</p>

BUNKER — это форк [rustyfiles](https://github.com/gelenmedya/rustyfiles) за авторством Özer Güzel
([gelenmedya](https://github.com/gelenmedya)), файлового менеджера, написанного с нуля на Rust и
никогда не ждущего диск. BUNKER сохраняет всё это и добавляет инструменты, которые раньше
приходилось искать в дюжине отдельных программ. См. [Благодарности](#благодарности).

## Что он умеет

- **Обзор.** Вкладки, которые можно оттащить в отдельное окно, сохранённые сеансы, две панели,
  режимы «Подробно», таблица, список и столбцы, группировка, панель предпросмотра, цветные метки,
  Полка, сетевые ресурсы, FTP и SFTP.
- **Файлы.** Отмена и повтор, массовое переименование, размеры папок по запросу, занятое место в
  виде карты-дерева, сравнение двух папок, полное контекстное меню Проводника, перетаскивание
  с любой другой программой.
- **Архивы.** ZIP, 7z, RAR, tar и ISO открываются как папки; внутри ZIP, 7z и tar можно править.
- **Поиск.** Индекс имён ваших дисков и быстрый поиск (<kbd>Alt</kbd>+<kbd>Space</kbd>) программ,
  файлов, закладок и параметров Windows.
- **Предпросмотр (DirectLook).** Выберите файл и нажмите <kbd>Space</kbd>: картинки, видео и звук,
  текст и код, PDF, содержимое архивов. На весь экран (<kbd>F11</kbd>), увеличение до 800 %,
  поворот и выравнивающая сетка для картинок, а также справочная таблица всех горячих клавиш
  (<kbd>F1</kbd>).
- **Windows.** По желанию — файловый менеджер по умолчанию, включая <kbd>Win</kbd>+<kbd>E</kbd> и
  окна Открыть и Сохранить других программ. Экспериментально: Dock вместо панели задач и собственный
  рабочий стол.
- **49 языков**, в зависимости от языка системы.

## Что BUNKER добавляет

**Уничтожение файлов и папок.** <kbd>Shift</kbd>+щелчок правой кнопкой › *Shred permanently…*
(или включите Настройки › Контекстное меню › «Всегда все команды в контекстном меню»; в классическом
меню Windows этой команды нет). Каждый байт один раз перезаписывается случайными данными от начала
до конца (NIST SP 800-88 «Clear»), включая скрытые потоки; сжатые файлы сначала распаковываются,
чтобы их настоящий размер тоже был перезаписан; имя затирается тремя переименованиями, прежде чем
файл будет удалён; переход по ссылкам никогда не выполняется. Всегда подтверждается щелчком.

**Шифруйте, прячьте, VeraCrypt: меню *Защитить*.** Щёлкните правой кнопкой мыши › *Защитить*:

- *Зашифровать с паролем (OpenPGP)…* записывает `name.gpg` рядом с файлом — в точности как это делает
  GnuPG (AES-256 со своей проверкой целостности): его откроют GnuPG, Kleopatra из Gpg4win и любая
  PGP-программа, а *Расшифровать (OpenPGP)…* открывает и их файлы, включая `.asc`. Чистый Rust, ничего
  устанавливать не нужно; совместимость с GnuPG 2.4 проверена в обе стороны.
- *Скрыть в изображении…* (выберите изображение и файл) прячет файл внутри PNG-копии изображения.
  Сильнее привычных «LSB»-инструментов: файл сначала шифруется (Argon2id, ChaCha20-Poly1305)
  так, что в нём не остаётся ничего узнаваемого, его биты рассыпаются в порядке, выводимом из пароля,
  каждое значение пикселя случайно сдвигается на +1 или −1 (LSB matching, которого не видят
  тесты хи-квадрат и RS), и не более одного значения из четырёх несёт бит. *Найти скрытый файл…*
  вернёт его; неверный пароль и изображение, в котором ничего нет, дают одинаковый ответ. Отправляйте
  изображение как файл: мессенджеры и соцсети пережимают изображения и уничтожают то, что в них спрятано.
- *Подключить через VeraCrypt…* — на контейнере `.hc` (любой файл из меню <kbd>Shift</kbd>),
  *Отключить (VeraCrypt)* — на его диске, *Новый контейнер VeraCrypt…*. VeraCrypt выполняет
  шифрование и запрашивает пароль в собственном окне, поэтому он никогда не появляется в командной
  строке. Программу нужно установить
  (`winget install IDRIX.VeraCrypt`).

**Очистка свободного места, пока ПК простаивает.** Плановая задача Windows, только при питании от
сети: TRIM на SSD, перезапись свободного места на жёстких дисках только когда оно освободилось,
и 10 ГБ всегда оставляются свободными. Файлы-заполнители Windows удаляет даже если задачу остановили.

**Свой генератор случайных чисел,** устроенный как у Bitcoin Core: SHA-512 и ChaCha20, которые
питаются от нескольких источников (система, RDSEED / RDRAND, часы, состояние программы), ключ
обновляется при каждом извлечении и есть проверка при старте.

**Очиститель метаданных.** Для JPEG, PNG и WebP: убирает EXIF, GPS, XMP, IPTC, комментарии и
встроенную миниатюру, сохраняет ориентацию и цветовой профиль. Из панели EXIF предпросмотра или
щелчком правой кнопки › *Erase metadata…* по выделению.

**Все даты в одном месте.** Даты съёмки, оцифровки и изменения (EXIF), время GPS, даты XMP и
Photoshop, а также собственные времена файла — создания / изменения / доступа: сдвигайте все сразу
на часы и минуты или копируйте дату съёмки во все остальные. Записываются только те даты, которые
вы меняете.

**Архивы быстрее, чем в 7-Zip и tar из Windows.** Сжатие в 1,8–6 раз быстрее обоих во всех измеренных
форматах (ZIP, 7z, tar.gz, tar.zst), а архивы 7z получаются не больше, чем у 7-Zip; ZIP с большими
файлами распаковывается в четыре раза быстрее. Когда мелких файлов тысячи, антивирус Windows проверяет
каждый записанный файл и задаёт темп любой программе: тогда BUNKER передаёт работу tar из Windows,
который антивирус проверяет легче, и предлагает Dev Drive, где всё идёт ещё быстрее. BUNKER никогда
не добавляет исключений в антивирус. Пауза и Отмена срабатывают сразу.

**Около двадцати форматов** открываются как папки или распаковываются: кроме ZIP, 7z, RAR, tar и ISO,
ещё gz, bz2, xz, zst, lz4, lzma, lzip и .Z, сами по себе или поверх tar; cpio, ar и .deb, .rpm, xar и
.pkg из macOS, .cab, .lzh.

**Архивные бомбы распознаются.** Архив, который распаковался бы во много раз больше своего размера
(например, несколько килобайт, превращающихся в терабайты нулей), отмечается в предпросмотре и перед
распаковкой. BUNKER спрашивает, продолжать ли; молча он никогда не отказывает.

**Подключение любых образов дисков.** Правый клик › *Подключить* для ISO, IMG, VHD и VHDX, а также для
образов CD, которые Windows не открывает (BIN/CUE, MDF/MDS, NRG, CDI, CCD): BUNKER превращает их в
ISO и подключает, а новый диск открывается во вкладке.

**Поиск имён по регулярным выражениям и внутри файлов.** В строке поиска `re:^IMG_\d{8}` находит имена
по регулярному выражению, `content:счёт` — файлы, содержащие текст (UTF-8 или UTF-16, без учёта
регистра), `content:re:НДС\s+\d+` применяет выражение к содержимому, а `hex:"4D 5A 90"` ищет байты,
даже в программах. Всё сочетается с `ext:pdf`; файлы любого размера читаются по частям, и поиск
останавливается сразу. Правый щелчок › *Regex pattern from the name…* составляет выражения из имени
файла, от точного имени до его общей формы, проверяет их на именах папки, выбранной в маленьком
проводнике, и копирует их или ищет по ним.

**Агенты могут управлять BUNKER.** `bunker --mcp` — MCP-сервер для ИИ-агентов и любого MCP-клиента;
`bunker call <инструмент>` запускает инструмент из скрипта. Инструменты только читают: диски и папки,
сведения о файлах, хеши, поиск и показ файла в BUNKER. По умолчанию выключено: Настройки ›
Расширенные › *Пусть агенты управляют BUNKER*, с переключателем для каждого диска; каждый запрос
записывается в журнал.

**JDownloader** — установка, обновление и список его обновлений из Настройки › Дополнения.

**Меньше лишнего.** Ferry, HyperDownload и сборка rustyfiles для macOS в BUNKER не входят, а BUNKER
обновляется только из выпусков этого репозитория.

## Установка

**Windows 11** (Windows 10 не проверена).
[Скачайте bunker-win-Setup.exe](https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe)
и откройте его. Если Windows сообщает «Windows защитила ваш компьютер», нажмите **Подробнее**,
затем **Выполнить в любом случае**: у установщика нет кодовой подписи. BUNKER откроется сам и будет
в вашем меню «Пуск». Пароль администратора не нужен; обновления тихо ставятся в фоне.

Портативная zip-сборка и установщик ARM64 (`bunker-win-arm64-Setup.exe`) лежат на странице
[Выпуски](https://github.com/ledokter/bunker/releases).

Приходите из rustyfiles? При первом запуске BUNKER копирует ваши настройки rustyfiles
(`%APPDATA%\rustyfiles` в `%APPDATA%\bunker`) и не трогает старую папку; потом rustyfiles можно
удалить в Параметры Windows › Приложения.

<details>
<summary><b>Файловый менеджер по умолчанию, удаление, окна Открыть/Сохранить</b></summary>

**Папки и <kbd>Win</kbd>+<kbd>E</kbd> в BUNKER:** включите Настройки › Расширенные › Сделать
диспетчером файлов по умолчанию. Отключить можно в любой момент.

**Удаление** как у любой программы, через Параметры Windows › Приложения. Всё, что менял BUNKER,
возвращается Проводнику. Ваши настройки остаются в `%APPDATA%\bunker`, пока вы не удалите эту папку.

**Окна Открыть/Сохранить в других программах дают сбой или падают** после того, как файлы BUNKER
удалили без деинсталляции (антивирус, неудачное обновление)? Запуск BUNKER снова это исправляет.
Если он больше не запускается, эта команда PowerShell возвращает каждой программе собственное окно
Windows:

```powershell
Remove-Item -Recurse "HKCU:\Software\Classes\CLSID\{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}", "HKCU:\Software\Classes\CLSID\{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}"
```

</details>

<details>
<summary><b>Сборка из исходного кода</b></summary>

Нужны [Rust](https://rustup.rs) 1.95 или новее и Visual Studio Build Tools с рабочей нагрузкой
«Разработка классических приложений на C++».

```powershell
git clone https://github.com/ledokter/bunker
cd bunker
.\scripts\install.ps1            # builds, then installs for your user
.\scripts\install.ps1 -Default   # also makes it the default file manager
.\scripts\install.ps1 -Uninstall
```

`cargo run --release -p rf-app --bin bunker` запускает его без установки.

</details>

## Под капотом

| Часть | Что делает |
|---|---|
| `crates/rf-app` | интерфейс, рисуемый на GPU с помощью [GPUI](https://gpui.rs); две программы: `bunker` и `directlook` (предпросмотр, отдельный процесс) |
| `crates/rf-win` | всё, что разговаривает с Windows: копирование, Корзина, миниатюры, индекс, OCR, FTP / SFTP, уничтожение (`shred.rs`), генератор случайных чисел (`rng.rs`), метаданные (`metadata.rs`), образы дисков (`diskimage.rs`) |
| `crates/rf-core` | то, что не зависит от Windows: форматы, сортировка, метки, правила переименования, история |
| `crates/rf-archive` | архивы: читает [rarchive](https://github.com/gelenmedya/rarchive); параллельный движок BUNKER пишет ZIP, 7z и tar и читает дополнительные форматы |
| `crates/rf-shellguard` | возвращает панель задач Windows, если Dock остановился |
| `crates/rf-dialog` | окна Открыть / Сохранить других программ |

Настройки лежат в `%APPDATA%\bunker` (`BUNKER_CONFIG_DIR` переносит их в другое место). Телеметрии
нет: соединения, которые может устанавливать BUNKER, перечислены в
[политике конфиденциальности](PRIVACY.md).

## Благодарности

BUNKER существует благодаря **[rustyfiles](https://github.com/gelenmedya/rustyfiles)** за
авторством **Özer Güzel ([gelenmedya](https://github.com/gelenmedya))**: файловый менеджер, его
скорость, движок архивов, DirectLook, Dock и почти всё, что вы видите, — оттуда. Спасибо, что
написали его и поделились им по лицензии MIT. Если вам нравится то, что делает rustyfiles,
поддержите его автора на [GitHub Sponsors](https://github.com/sponsors/gelenmedya) или
[Buy Me a Coffee](https://buymeacoffee.com/ozerguzel).

Сам rustyfiles благодарит [Files](https://github.com/files-community/Files), чьи функции и настройки
его сформировали; [GPUI](https://gpui.rs) и команду [Zed](https://github.com/zed-industries/zed),
вместе с gpui-kit от [Longbridge](https://github.com/longbridge/gpui-kit); Quick Look из macOS и
[QuickLook](https://github.com/QL-Win/QuickLook) Paddy Xu — за идею, лежащую в основе DirectLook;
и исходный код UnRAR за авторством Alexander Roshal. Собрано с
[windows-rs](https://github.com/microsoft/windows-rs), [Velopack](https://velopack.io), значками
[Lucide](https://lucide.dev) и [Tabler](https://tabler.io/icons) и многими другими крейтами.

## Лицензия

MIT, см. [LICENSE](LICENSE): © Özer Güzel (gelenmedya) за rustyfiles, © ledokter за изменения
BUNKER. Форк GPUI сохраняет собственную лицензию Apache-2.0 от Zed в своём репозитории.
