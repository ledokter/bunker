<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <b>Español</b> ·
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
  <b>Un gestor de archivos rápido para Windows que mantiene sus archivos bajo su control.</b><br>
  Pestañas, doble panel, archivos comprimidos que se abren como carpetas, una vista previa con
  <kbd>Space</kbd>,<br>
  y las herramientas para limpiar, destruir y proteger lo que ya no quiere dejar atrás.
</p>

<p align="center">
  <a href="https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe"><b>Descargar para Windows</b></a> ·
  <a href="https://github.com/ledokter/bunker/releases">Todas las versiones</a> ·
  <a href="PRIVACY.md">Privacidad</a>
</p>

BUNKER es un fork de [rustyfiles](https://github.com/gelenmedya/rustyfiles) de Özer Güzel
([gelenmedya](https://github.com/gelenmedya)), un gestor de archivos escrito desde cero en Rust que
nunca espera al disco. BUNKER conserva todo ello y añade las herramientas que antes íbamos a buscar
en una docena de programas separados. Véase [Créditos](#créditos).

## Qué hace

- **Navegación.** Pestañas que se pueden arrastrar hasta una ventana propia, sesiones guardadas,
  doble panel, vistas Detalles, cuadrícula, lista y columnas, agrupación, un panel de vista previa,
  etiquetas de color, el Estante, recursos compartidos en red, FTP y SFTP.
- **Archivos.** Deshacer y rehacer, renombrado por lotes, tamaños de carpetas a petición, uso del
  disco en un treemap, comparación de dos carpetas, el menú contextual completo del Explorador de
  archivos, arrastrar y soltar con cualquier otra aplicación.
- **Archivos comprimidos.** ZIP, 7z, RAR, tar e ISO se abren como carpetas; ZIP, 7z y tar se pueden
  editar desde dentro.
- **Búsqueda.** Un índice de los nombres de sus unidades y la búsqueda rápida
  (<kbd>Alt</kbd>+<kbd>Space</kbd>) para aplicaciones, archivos, marcadores y la configuración de
  Windows.
- **Vista previa (DirectLook).** Seleccione un archivo y pulse <kbd>Space</kbd>: imágenes, vídeo y
  sonido, texto y código, PDF, el contenido de los comprimidos. Pantalla completa (<kbd>F11</kbd>),
  zoom de hasta 800 %, rotación y una cuadrícula de alineación para imágenes, y una tabla de ayuda
  con todos los atajos (<kbd>F1</kbd>).
- **Windows.** Opcionalmente, gestor de archivos predeterminado, incluidos <kbd>Win</kbd>+<kbd>E</kbd>
  y los cuadros Abrir y Guardar de otras aplicaciones. Experimental: un Dock en lugar de la barra de
  tareas y un escritorio propio.
- **49 idiomas**, siguiendo el del sistema.

## Qué añade BUNKER

**Destruir archivos y carpetas.** <kbd>Shift</kbd>+clic derecho › *Shred permanently…* (o active
Configuración › Menú contextual › «Siempre todos los comandos en el menú contextual»; la orden no
está en el menú clásico de Windows). Cada byte se sobrescribe una vez con datos aleatorios de
principio a fin (NIST SP 800-88 «Clear»), incluidos los flujos ocultos; los archivos comprimidos se
descomprimen primero, para que su tamaño real quede sobrescrito; el nombre se borra con tres cambios
de nombre antes de eliminar el archivo; los enlaces nunca se siguen. Confirmado siempre con un clic.

**Cifrar, ocultar, VeraCrypt: el menú *Proteger*.** Clic derecho › *Proteger*:

- *Cifrar con una contraseña (OpenPGP)…* escribe `name.gpg` junto al archivo, exactamente como
  lo escribe GnuPG (AES-256, con su comprobación de integridad): GnuPG, la Kleopatra de Gpg4win
  y cualquier programa PGP lo abren, y *Descifrar (OpenPGP)…* abre los archivos de ellos, incluidos
  los `.asc`. Rust puro, nada que instalar; comprobado en ambos sentidos contra GnuPG 2.4.
- *Ocultar en una imagen…* (selecciona una imagen y un archivo) oculta el archivo dentro de una
  copia PNG de la imagen. Más fuerte que las herramientas "LSB" habituales: el archivo se cifra
  primero (Argon2id, ChaCha20-Poly1305) sin nada reconocible dentro, sus bits se dispersan en un
  orden derivado de la contraseña, cada valor de píxel cambia en +1 o −1 al azar (ajuste de LSB,
  que las pruebas chi-cuadrado y RS no detectan) y como mucho uno de cada cuatro valores lleva
  un bit. *Buscar un archivo oculto…* lo recupera; una contraseña errónea y una imagen sin nada
  dentro dan la misma respuesta. Envía la imagen como archivo: las aplicaciones de mensajería
  y las redes sociales recomprimen las imágenes y destruyen lo que ocultan.
- *Montar con VeraCrypt…* sobre un contenedor `.hc` (cualquier archivo del menú de <kbd>Shift</kbd>),
  *Desmontar (VeraCrypt)* sobre su unidad, *Nuevo contenedor VeraCrypt…*. VeraCrypt hace el
  cifrado y pide la contraseña en su propia ventana, así que nunca aparece en una línea de
  comandos. Hay que instalarlo (`winget install IDRIX.VeraCrypt`).

**Borrar el espacio libre mientras el PC está en reposo.** Una tarea programada de Windows, solo con
corriente de la red: TRIM en las SSD, una sobrescritura del espacio libre en los discos duros solo
cuando se ha liberado espacio, y 10 GB siempre dejados libres. Los archivos de relleno los borra
Windows aunque la tarea se detenga.

**Su propio generador de aleatorios,** construido como el de Bitcoin Core: SHA-512 y ChaCha20
alimentados por varias fuentes (el sistema, RDSEED / RDRAND, los relojes, el estado del programa),
con la clave renovada en cada tirada y comprobado al arrancar.

**Limpiador de metadatos.** Para JPEG, PNG y WebP: elimina EXIF, GPS, XMP, IPTC, comentarios y la
miniatura incrustada, conserva la orientación y el perfil de color. Desde el panel EXIF de la vista
previa, o clic derecho › *Erase metadata…* sobre una selección.

**Todas las fechas en un solo lugar.** Fechas de toma, digitalización y modificación (EXIF), la hora
GPS, fechas XMP y Photoshop, y las horas propias de creación / modificación / acceso del archivo:
desplácelas todas por horas y minutos, o copie la fecha de toma a todas las demás. Solo se escriben
las fechas que usted cambia.

**Archivos comprimidos más rápidos que 7-Zip y el tar de Windows.** La compresión es de 1,8 a 6 veces
más rápida que ambos en cada formato medido (ZIP, 7z, tar.gz, tar.zst), y sus 7z no pesan más que los
de 7-Zip; un ZIP de archivos grandes se extrae cuatro veces más rápido. Con miles de archivos
pequeños, el antivirus de Windows analiza cada archivo escrito e impone su ritmo a todos los
programas: BUNKER pasa entonces el trabajo al tar de Windows, que el antivirus analiza con más
ligereza, y le propone una Dev Drive, donde va aún más rápido. BUNKER nunca añade una exclusión al
antivirus. Pausa y Cancelar actúan al instante.

**Una veintena de formatos** se abren como carpetas o se extraen: además de ZIP, 7z, RAR, tar e ISO,
también gz, bz2, xz, zst, lz4, lzma, lzip y .Z, solos o alrededor de un tar; cpio, ar y .deb, .rpm, xar
y .pkg de macOS, .cab, .lzh.

**Las bombas de archivo se señalan.** Un archivo comprimido que se descomprimiría en mucho más de lo
que pesa, como unos pocos kilobytes que se convierten en terabytes de ceros, se señala en la vista
previa y antes de extraerlo. BUNKER pregunta si continuar; nunca se niega en silencio.

**Montar cualquier imagen de disco.** Clic derecho › *Montar* en ISO, IMG, VHD y VHDX, y también en las
imágenes de CD que Windows no abre (BIN/CUE, MDF/MDS, NRG, CDI, CCD): BUNKER las convierte en ISO y la
monta, y la nueva unidad se abre en una pestaña.

**Buscar nombres con regex, y dentro de los archivos.** En la búsqueda, `re:^IMG_\d{8}` encuentra
nombres con una expresión regular, `content:factura` los archivos que contienen un texto (UTF-8 o
UTF-16, sin distinguir mayúsculas), `content:re:IVA\s+\d+` aplica una expresión al contenido, y
`hex:"4D 5A 90"` busca bytes, incluso en programas. Se combinan con `ext:pdf`; los archivos de
cualquier tamaño se leen por partes y la búsqueda se detiene al instante. Clic derecho › *Regex
pattern from the name…* crea expresiones a partir de un nombre de archivo, del nombre exacto a su
forma general, las prueba con los nombres de una carpeta elegida en un pequeño explorador, y las
copia o busca con ellas.

**Los agentes pueden controlar BUNKER.** `bunker --mcp` es un servidor MCP para agentes de IA y
cualquier cliente MCP; `bunker call <herramienta>` ejecuta una herramienta desde un script. Las
herramientas solo leen: unidades y carpetas, detalles de archivos, hashes, búsqueda y mostrar un
archivo en BUNKER. Desactivado por defecto: Configuración › Avanzado › *Permitir que los agentes
controlen BUNKER*, con un interruptor por unidad; cada petición queda registrada.

**JDownloader** se instala y se actualiza desde Configuración › Complementos, y sus actualizaciones
se listan allí.

**Menos cosas innecesarias.** Ferry, HyperDownload y la versión de macOS de rustyfiles no forman
parte de BUNKER, y BUNKER se actualiza solo desde las versiones de este repositorio.

## Instalación

**Windows 11** (Windows 10 sin probar).
[Descargue bunker-win-Setup.exe](https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe)
y ábralo. Si Windows dice «Windows protegió su PC», pulse **Más información** y después
**Ejecutar de todas formas**: el instalador no tiene firma de código. BUNKER se abre por sí solo y
está en su menú Inicio. Sin contraseña de administrador; las actualizaciones se instalan
discretamente en segundo plano.

Un zip portable y un instalador ARM64 (`bunker-win-arm64-Setup.exe`) están en la página
[Versiones](https://github.com/ledokter/bunker/releases).

¿Viene de rustyfiles? En el primer arranque, BUNKER copia su configuración de rustyfiles
(`%APPDATA%\rustyfiles` a `%APPDATA%\bunker`) y deja la carpeta antigua intacta; después puede
desinstalar rustyfiles en Configuración de Windows › Aplicaciones.

<details>
<summary><b>Gestor de archivos predeterminado, desinstalación, cuadros Abrir/Guardar</b></summary>

**Carpetas y <kbd>Win</kbd>+<kbd>E</kbd> en BUNKER:** active Configuración › Avanzado › Establecer
como administrador de archivos predeterminado. Puede desactivarlo en cualquier momento.

**Desinstalación** como la de cualquier aplicación, desde Configuración de Windows › Aplicaciones.
Todo lo que BUNKER cambió vuelve al Explorador de archivos. Su configuración se queda en
`%APPDATA%\bunker` hasta que borre esa carpeta.

**¿Los cuadros Abrir/Guardar de otras aplicaciones fallan o se bloquean** después de que los
archivos de BUNKER se eliminaron sin desinstalación (un antivirus, una actualización estropeada)?
Volver a abrir BUNKER lo resuelve. Si ya no arranca, este comando de PowerShell devuelve a todas las
aplicaciones el cuadro propio de Windows:

```powershell
Remove-Item -Recurse "HKCU:\Software\Classes\CLSID\{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}", "HKCU:\Software\Classes\CLSID\{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}"
```

</details>

<details>
<summary><b>Compilar desde el código fuente</b></summary>

Se necesita [Rust](https://rustup.rs) 1.95 o más reciente y las Visual Studio Build Tools con la
carga de trabajo «Desarrollo para escritorio con C++».

```powershell
git clone https://github.com/ledokter/bunker
cd bunker
.\scripts\install.ps1            # builds, then installs for your user
.\scripts\install.ps1 -Default   # also makes it the default file manager
.\scripts\install.ps1 -Uninstall
```

`cargo run --release -p rf-app --bin bunker` lo arranca sin instalarlo.

</details>

## Bajo el capó

| Parte | Qué hace |
|---|---|
| `crates/rf-app` | la interfaz, dibujada en la GPU con [GPUI](https://gpui.rs); dos programas: `bunker` y `directlook` (la vista previa, un proceso aparte) |
| `crates/rf-win` | todo lo que habla con Windows: la copia, la Papelera de reciclaje, las miniaturas, el índice, OCR, FTP / SFTP, la destrucción de archivos (`shred.rs`), el generador aleatorio (`rng.rs`), los metadatos (`metadata.rs`), imágenes de disco (`diskimage.rs`) |
| `crates/rf-core` | lo que no depende de Windows: formatos, ordenación, etiquetas, reglas de renombrado, historial |
| `crates/rf-archive` | los archivos comprimidos: [rarchive](https://github.com/gelenmedya/rarchive) los lee; el motor paralelo de BUNKER escribe ZIP, 7z y tar y lee los formatos adicionales |
| `crates/rf-shellguard` | devuelve la barra de tareas de Windows si el Dock se detiene |
| `crates/rf-dialog` | los cuadros Abrir / Guardar de otras aplicaciones |

La configuración vive en `%APPDATA%\bunker` (`BUNKER_CONFIG_DIR` la lleva a otro sitio). No hay
telemetría: las conexiones que BUNKER puede hacer están listadas en la
[política de privacidad](PRIVACY.md).

## Créditos

BUNKER existe gracias a **[rustyfiles](https://github.com/gelenmedya/rustyfiles)**, de **Özer Güzel
([gelenmedya](https://github.com/gelenmedya))**: el gestor de archivos, su velocidad, el motor de
comprimidos, DirectLook, el Dock y casi todo lo que usted ve viene de allí. Gracias por escribirlo
y por compartirlo con la licencia MIT. Si le gusta lo que hace rustyfiles, apoye a su autor en
[GitHub Sponsors](https://github.com/sponsors/gelenmedya) o en
[Buy Me a Coffee](https://buymeacoffee.com/ozerguzel).

rustyfiles, por su parte, agradece a [Files](https://github.com/files-community/Files), cuyas
funciones y ajustes lo moldearon; a [GPUI](https://gpui.rs) y al equipo de
[Zed](https://github.com/zed-industries/zed), con el gpui-kit de
[Longbridge](https://github.com/longbridge/gpui-kit); al Quick Look de macOS y a
[QuickLook](https://github.com/QL-Win/QuickLook), de Paddy Xu, por la idea detrás de DirectLook; y
al código fuente de UnRAR de Alexander Roshal. Construido con
[windows-rs](https://github.com/microsoft/windows-rs), [Velopack](https://velopack.io), los iconos
de [Lucide](https://lucide.dev) y [Tabler](https://tabler.io/icons), y muchas otras crates.

## Licencia

MIT, véase [LICENSE](LICENSE): © Özer Güzel (gelenmedya) por rustyfiles, © ledokter por los cambios
de BUNKER. El fork de GPUI mantiene la licencia Apache-2.0 de Zed en su propio repositorio.
