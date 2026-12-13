<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <b>Русский</b> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a>
</p>

<p align="center">
  <img alt="BUNKER" src="crates/rf-app/assets/bunker.png" width="160">
</p>

<h1 align="center">BUNKER</h1>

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
- **48 языков**, в зависимости от языка системы.

## Что BUNKER добавляет

**Уничтожение файлов и папок.** <kbd>Shift</kbd>+щелчок правой кнопкой › *Shred permanently…*
(или включите Настройки › Контекстное меню › «Всегда все команды в контекстном меню»; в классическом
меню Windows этой команды нет). Каждый байт один раз перезаписывается случайными данными от начала
до конца (NIST SP 800-88 «Clear»), включая скрытые потоки; сжатые файлы сначала распаковываются,
чтобы их настоящий размер тоже был перезаписан; имя затирается тремя переименованиями, прежде чем
файл будет удалён; переход по ссылкам никогда не выполняется. Всегда подтверждается щелчком.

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
| `crates/rf-win` | всё, что разговаривает с Windows: копирование, Корзина, миниатюры, индекс, OCR, FTP / SFTP, уничтожение (`shred.rs`), генератор случайных чисел (`rng.rs`), метаданные (`metadata.rs`) |
| `crates/rf-core` | то, что не зависит от Windows: форматы, сортировка, метки, правила переименования, история |
| `crates/rf-archive` | архивы, читаются через [rarchive](https://github.com/gelenmedya/rarchive) |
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
