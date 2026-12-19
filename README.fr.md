<p align="center">
  <a href="README.md">English</a> ·
  <b>Français</b> ·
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
  <b>Un gestionnaire de fichiers rapide pour Windows, qui vous laisse maître de vos fichiers.</b><br>
  Onglets, deux panneaux, archives qui s'ouvrent comme des dossiers, aperçu sur <kbd>Espace</kbd>,<br>
  et les outils pour nettoyer, détruire et protéger ce que vous ne voulez pas laisser derrière vous.
</p>

<p align="center">
  <a href="https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe"><b>Télécharger pour Windows</b></a> ·
  <a href="https://github.com/ledokter/bunker/releases">Toutes les versions</a> ·
  <a href="PRIVACY.md">Confidentialité</a>
</p>

BUNKER est un fork de [rustyfiles](https://github.com/gelenmedya/rustyfiles) d'Özer Güzel
([gelenmedya](https://github.com/gelenmedya)), un gestionnaire de fichiers écrit de zéro en Rust qui
n'attend jamais le disque. BUNKER en garde tout et ajoute les outils qu'on allait chercher dans une
dizaine de programmes séparés. Voir [Remerciements](#remerciements).

## Ce qu'il fait

- **Navigation.** Onglets qu'on peut détacher en fenêtre, sessions enregistrées, deux panneaux,
  affichages Détails, grille, liste et colonnes, regroupement, volet d'aperçu, étiquettes de couleur,
  l'Étagère, partages réseau, FTP et SFTP.
- **Fichiers.** Annuler et rétablir, renommage en lot, taille des dossiers à la demande, occupation du
  disque en carte proportionnelle, comparaison de deux dossiers, le menu contextuel complet de
  l'Explorateur, glisser-déposer avec toutes les autres applications.
- **Archives.** ZIP, 7z, RAR, tar et ISO s'ouvrent comme des dossiers ; ZIP, 7z et tar se modifient
  de l'intérieur.
- **Recherche.** Un index des noms de vos disques, et la recherche rapide
  (<kbd>Alt</kbd>+<kbd>Espace</kbd>) des applications, fichiers, favoris et réglages de Windows.
- **Aperçu (DirectLook).** Sélectionnez un fichier et appuyez sur <kbd>Espace</kbd> : images, vidéo
  et son, texte et code, PDF, contenu des archives. Plein écran (<kbd>F11</kbd>), zoom jusqu'à 800 %,
  rotation et grille de calage pour les images, et un tableau de tous les raccourcis (<kbd>F1</kbd>).
- **Windows.** En option, gestionnaire de fichiers par défaut, y compris <kbd>Win</kbd>+<kbd>E</kbd>
  et les boîtes Ouvrir et Enregistrer des autres applications. Expérimental : un Dock à la place de
  la barre des tâches, et un Bureau à lui.
- **49 langues**, celle du système par défaut.

## Ce que BUNKER ajoute

**Détruire fichiers et dossiers.** <kbd>Maj</kbd>+clic droit › *Détruire définitivement…* (ou activez
Paramètres › Menu contextuel › « Toujours toutes les commandes dans le menu contextuel » ; la commande
n'est pas dans le menu classique de Windows). Chaque octet est écrasé une fois par des données
aléatoires, de bout en bout (NIST SP 800-88 « Clear »), flux cachés compris ; les fichiers compressés
sont d'abord décompressés pour que leur vraie taille soit écrasée ; le nom est effacé par trois
renommages avant la suppression ; les liens ne sont jamais suivis. Toujours confirmé par un clic.

**Chiffrer, cacher, VeraCrypt : le menu *Protéger*.** Clic droit › *Protéger* :

- *Chiffrer avec un mot de passe (OpenPGP)…* écrit `nom.gpg` à côté du fichier, exactement comme
  GnuPG l'écrit (AES-256, avec contrôle d'intégrité) : GnuPG, Kleopatra (Gpg4win) et tout logiciel PGP
  l'ouvrent, et *Déchiffrer (OpenPGP)…* ouvre les leurs, `.asc` compris. En Rust pur, rien à
  installer ; vérifié dans les deux sens avec GnuPG 2.4.
- *Cacher dans une image…* (sélectionnez une image et un fichier) cache le fichier dans une copie PNG
  de l'image. Plus solide que les outils « LSB » habituels : le fichier est d'abord chiffré (Argon2id,
  ChaCha20-Poly1305) sans rien de reconnaissable, ses bits sont dispersés dans un ordre tiré du mot de
  passe, chaque valeur de pixel bouge de +1 ou −1 au hasard (LSB matching, invisible aux tests du
  khi-deux et RS), et au plus une valeur sur quatre porte un bit. *Chercher un fichier caché…* le
  récupère ; un mauvais mot de passe et une image vide donnent la même réponse. Envoyez l'image comme
  fichier : messageries et réseaux sociaux recompressent les images et détruisent ce qu'elles cachent.
- *Monter avec VeraCrypt…* sur un conteneur `.hc` (tout fichier depuis le menu de <kbd>Maj</kbd>),
  *Démonter* sur son lecteur, *Nouveau conteneur VeraCrypt…*. VeraCrypt fait le chiffrement et demande
  le mot de passe dans sa propre fenêtre : il n'apparaît jamais dans une ligne de commande. Il doit
  être installé (`winget install IDRIX.VeraCrypt`).

**Effacer l'espace libre pendant que le PC ne sert pas.** Une tâche planifiée de Windows, sur secteur
seulement : TRIM sur les SSD, écrasement de l'espace libre sur les disques durs seulement si de la
place a été libérée, et 10 Go toujours laissés libres. Les fichiers de remplissage sont supprimés par
Windows même si la tâche est arrêtée.

**Son propre générateur de hasard,** construit comme celui de Bitcoin Core : SHA-512 et ChaCha20
nourris par plusieurs sources (le système, RDSEED / RDRAND, les horloges, l'état du programme), clé
renouvelée à chaque tirage et contrôle au démarrage.

**Nettoyeur de métadonnées.** Pour JPEG, PNG et WebP : retire EXIF, GPS, XMP, IPTC, commentaires et
miniature intégrée, garde l'orientation et le profil de couleur. Depuis le panneau EXIF de l'aperçu,
ou clic droit › *Effacer les métadonnées…* sur une sélection.

**Toutes les dates au même endroit.** Dates de prise de vue, de numérisation et de modification
(EXIF), heure GPS, dates XMP et Photoshop, et les dates de création, modification et accès du
fichier : décalez-les toutes de quelques heures et minutes, ou copiez la date de prise de vue vers
toutes les autres. Seules les dates modifiées sont écrites.

**Des archives plus rapides que 7-Zip et le tar de Windows.** La compression va de 1,8 à 6 fois plus
vite que les deux sur chaque format mesuré (ZIP, 7z, tar.gz, tar.zst), et ses 7z ne sont pas plus gros
que ceux de 7-Zip ; un ZIP de gros fichiers s'extrait quatre fois plus vite. Avec des milliers de petits
fichiers, l'antivirus de Windows analyse chaque fichier écrit et impose son rythme à tous les
programmes : BUNKER confie alors le travail au tar de Windows, que l'antivirus analyse plus légèrement,
et vous propose un Dev Drive, où tout va plus vite encore. BUNKER n'ajoute jamais d'exclusion à
l'antivirus. Pause et Annuler agissent aussitôt.

**Une vingtaine de formats** s'ouvrent comme des dossiers ou s'extraient : en plus de ZIP, 7z, RAR, tar
et ISO, aussi gz, bz2, xz, zst, lz4, lzma, lzip et .Z, seuls ou autour d'un tar ; cpio, ar et .deb,
.rpm, xar et .pkg de macOS, .cab, .lzh.

**Les bombes d'archive sont signalées.** Une archive qui se décompresserait en bien plus que son poids,
comme quelques kilo-octets qui deviennent des téraoctets de zéros, est signalée dans l'aperçu et avant
l'extraction. BUNKER vous demande s'il faut continuer ; il ne refuse jamais en silence.

**Monter toutes les images disque.** Clic droit › *Monter* sur ISO, IMG, VHD et VHDX, et aussi sur les
images de CD que Windows n'ouvre pas (BIN/CUE, MDF/MDS, NRG, CDI, CCD) : BUNKER les convertit en ISO et
la monte, et le nouveau lecteur s'ouvre dans un onglet.

**Chercher les noms par regex, et dans les fichiers.** Dans la recherche, `re:^IMG_\d{8}` trouve les
noms par expression régulière, `content:facture` les fichiers qui contiennent un texte (UTF-8 ou
UTF-16, sans tenir compte de la casse), `content:re:TVA\s+\d+` applique une expression au contenu, et
`hex:"4D 5A 90"` cherche des octets, même dans les programmes. Ils se combinent avec `ext:pdf` ; les
fichiers sont lus par morceaux, quelle que soit leur taille, et la recherche s'arrête aussitôt.
Clic droit › *Motif regex à partir du nom…* tire des expressions d'un nom de fichier, du nom exact à
sa forme générale, les essaie sur les noms d'un dossier choisi dans un petit explorateur, puis les
copie ou lance la recherche.

**Les agents peuvent piloter BUNKER.** `bunker --mcp` est un serveur MCP pour les agents d'IA et tout
client MCP ; `bunker call <outil>` lance un outil depuis un script. Les outils ne font que lire :
lecteurs et dossiers, détails d'un fichier, empreintes, recherche, et affichage d'un fichier dans
BUNKER. Désactivé par défaut : Paramètres › Avancé › *Laisser les agents piloter BUNKER*, avec un
interrupteur par lecteur ; chaque requête est journalisée.

**JDownloader** installé, mis à jour et ses mises à jour listées depuis Paramètres › Modules complémentaires.

**Moins de choses inutiles.** Ferry, HyperDownload et la version macOS de rustyfiles ne font pas
partie de BUNKER, et BUNKER ne se met à jour que depuis les versions publiées sur ce dépôt.

## Installation

**Windows 11** (Windows 10 non testé).
[Téléchargez bunker-win-Setup.exe](https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe)
et ouvrez-le. Si Windows affiche « Windows a protégé votre ordinateur », cliquez sur
**Informations complémentaires**, puis **Exécuter quand même** : l'installateur n'est pas signé.
BUNKER s'ouvre tout seul et se trouve dans le menu Démarrer. Pas de mot de passe administrateur ; les
mises à jour s'installent discrètement en arrière-plan.

Un zip portable et un installateur ARM64 (`bunker-win-arm64-Setup.exe`) sont sur la page
[Versions](https://github.com/ledokter/bunker/releases).

Vous venez de rustyfiles ? Au premier démarrage, BUNKER copie vos réglages de rustyfiles
(`%APPDATA%\rustyfiles` vers `%APPDATA%\bunker`) sans toucher à l'ancien dossier ; vous pouvez ensuite
désinstaller rustyfiles depuis Paramètres Windows › Applications.

<details>
<summary><b>Gestionnaire par défaut, désinstallation, boîtes Ouvrir/Enregistrer</b></summary>

**Dossiers et <kbd>Win</kbd>+<kbd>E</kbd> dans BUNKER :** activez Paramètres › Avancé › Définir comme
gestionnaire de fichiers par défaut. Vous pouvez le désactiver à tout moment.

**Désinstallation** comme pour toute application, depuis Paramètres Windows › Applications. Tout ce
que BUNKER avait changé revient à l'Explorateur de fichiers. Vos réglages restent dans
`%APPDATA%\bunker` jusqu'à ce que vous supprimiez ce dossier.

**Les boîtes Ouvrir/Enregistrer d'autres applications échouent ou plantent** après que les fichiers de
BUNKER ont été supprimés sans désinstallation (antivirus, mise à jour ratée) ? Relancer BUNKER règle
le problème. S'il ne démarre plus, cette commande PowerShell rend à toutes les applications la boîte
de Windows :

```powershell
Remove-Item -Recurse "HKCU:\Software\Classes\CLSID\{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}", "HKCU:\Software\Classes\CLSID\{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}"
```

</details>

<details>
<summary><b>Compiler depuis les sources</b></summary>

Il faut [Rust](https://rustup.rs) 1.95 ou plus récent et les Build Tools de Visual Studio avec la
charge de travail « Développement Desktop en C++ ».

```powershell
git clone https://github.com/ledokter/bunker
cd bunker
.\scripts\install.ps1            # compile, puis installe pour votre compte
.\scripts\install.ps1 -Default   # en fait aussi le gestionnaire de fichiers par défaut
.\scripts\install.ps1 -Uninstall
```

`cargo run --release -p rf-app --bin bunker` le lance sans l'installer.

</details>

## Sous le capot

| Partie | Rôle |
|---|---|
| `crates/rf-app` | l'interface, dessinée par la carte graphique avec [GPUI](https://gpui.rs) ; deux programmes : `bunker` et `directlook` (l'aperçu, un processus à part) |
| `crates/rf-win` | tout ce qui parle à Windows : copie, Corbeille, miniatures, index, OCR, FTP / SFTP, destruction (`shred.rs`), générateur de hasard (`rng.rs`), métadonnées (`metadata.rs`), images disque (`diskimage.rs`) |
| `crates/rf-core` | ce qui ne dépend pas de Windows : formats, tri, étiquettes, règles de renommage, historique |
| `crates/rf-archive` | les archives : [rarchive](https://github.com/gelenmedya/rarchive) les lit ; le moteur parallèle de BUNKER écrit ZIP, 7z et tar et lit les formats en plus |
| `crates/rf-shellguard` | remet la barre des tâches de Windows si le Dock s'arrête |
| `crates/rf-dialog` | les boîtes Ouvrir / Enregistrer des autres applications |

Les réglages sont dans `%APPDATA%\bunker` (`BUNKER_CONFIG_DIR` les place ailleurs). Aucune
télémétrie : les connexions que BUNKER peut établir sont listées dans la
[politique de confidentialité](PRIVACY.md) (en anglais).

## Remerciements

BUNKER existe grâce à **[rustyfiles](https://github.com/gelenmedya/rustyfiles)** d'**Özer Güzel
([gelenmedya](https://github.com/gelenmedya))** : le gestionnaire de fichiers, sa vitesse, le moteur
d'archives, DirectLook, le Dock et presque tout ce que vous voyez viennent de là. Merci de l'avoir
écrit et partagé sous licence MIT. Si vous aimez ce que fait rustyfiles, soutenez son auteur sur
[GitHub Sponsors](https://github.com/sponsors/gelenmedya) ou
[Buy Me a Coffee](https://buymeacoffee.com/ozerguzel).

rustyfiles remercie lui-même [Files](https://github.com/files-community/Files), dont les fonctions et
les réglages l'ont inspiré ; [GPUI](https://gpui.rs) et l'équipe de
[Zed](https://github.com/zed-industries/zed), avec gpui-kit de
[Longbridge](https://github.com/longbridge/gpui-kit) ; Quick Look de macOS et
[QuickLook](https://github.com/QL-Win/QuickLook) de Paddy Xu pour l'idée de DirectLook ; et le code
source d'UnRAR d'Alexander Roshal. Construit avec [windows-rs](https://github.com/microsoft/windows-rs),
[Velopack](https://velopack.io), les icônes [Lucide](https://lucide.dev) et
[Tabler](https://tabler.io/icons), et bien d'autres crates.

## Licence

MIT, voir [LICENSE](LICENSE) : © Özer Güzel (gelenmedya) pour rustyfiles, © ledokter pour les
changements de BUNKER. Le fork de GPUI garde la licence Apache-2.0 de Zed dans son propre dépôt.
