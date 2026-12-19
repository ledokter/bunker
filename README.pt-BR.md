<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <b>Português (Brasil)</b> ·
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
  <b>Um gerenciador de arquivos rápido para Windows que mantém seus arquivos sob o seu controle.</b><br>
  Guias, painéis duplos, arquivos compactados que abrem como pastas, uma pré-visualização com
  <kbd>Space</kbd>,<br>
  e as ferramentas para limpar, destruir e proteger o que você não quer deixar para trás.
</p>

<p align="center">
  <a href="https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe"><b>Baixar para o Windows</b></a> ·
  <a href="https://github.com/ledokter/bunker/releases">Todos os lançamentos</a> ·
  <a href="PRIVACY.md">Privacidade</a>
</p>

BUNKER é um fork do [rustyfiles](https://github.com/gelenmedya/rustyfiles) feito por Özer Güzel
([gelenmedya](https://github.com/gelenmedya)), um gerenciador de arquivos escrito do zero em Rust
que nunca espera o disco. O BUNKER mantém tudo isso e acrescenta as ferramentas que costumávamos
procurar em uma dúzia de programas separados. Veja [Créditos](#créditos).

## O que ele faz

- **Navegação.** Guias que dá para arrastar até virarem uma janela, sessões salvas, painel duplo,
  modos de exibição Detalhes, grade, lista e colunas, agrupamento, painel de pré-visualização,
  etiquetas de cor, a Prateleira, compartilhamentos de rede, FTP e SFTP.
- **Arquivos.** Desfazer e refazer, renomeação em lote, tamanhos de pastas sob demanda, uso do disco
  em um treemap, comparação de duas pastas, o menu de contexto completo do Explorador de Arquivos,
  arrastar e soltar com qualquer outro aplicativo.
- **Arquivos compactados.** ZIP, 7z, RAR, tar e ISO abrem como pastas; ZIP, 7z e tar podem ser
  editados por dentro.
- **Busca.** Um índice de nomes das suas unidades e a busca rápida
  (<kbd>Alt</kbd>+<kbd>Space</kbd>) para aplicativos, arquivos, favoritos e configurações do Windows.
- **Pré-visualização (DirectLook).** Selecione um arquivo e pressione <kbd>Space</kbd>: imagens,
  vídeo e áudio, texto e código, PDF, o conteúdo dos compactados. Tela inteira (<kbd>F11</kbd>),
  zoom de até 800%, rotação e uma grade de alinhamento para imagens, e uma tabela de ajuda com todos
  os atalhos (<kbd>F1</kbd>).
- **Windows.** Se quiser, o gerenciador de arquivos padrão, incluindo <kbd>Win</kbd>+<kbd>E</kbd> e
  as caixas Abrir e Salvar de outros aplicativos. Experimental: um Dock no lugar da barra de tarefas
  e uma área de trabalho própria.
- **49 idiomas**, seguindo o do sistema.

## O que o BUNKER adiciona

**Destruir arquivos e pastas.** <kbd>Shift</kbd>+clique com o botão direito › *Shred permanently…*
(ou ative Configurações › Menu de contexto › “Sempre todos os comandos no menu de contexto”;
não fica no menu clássico do Windows). Cada byte é sobrescrito uma vez com dados aleatórios, de
ponta a ponta (NIST SP 800-88 “Clear”), incluindo fluxos ocultos; os arquivos compactados são
descompactados primeiro, para que o tamanho real seja sobrescrito; o nome é apagado com três
renomeações antes de remover o arquivo; os links nunca são seguidos. Sempre confirmado com um clique.

**Criptografar, ocultar, VeraCrypt: o menu *Proteger*.** Clique com o botão direito › *Proteger*:

- *Criptografar com senha (OpenPGP)…* grava `name.gpg` ao lado do arquivo, exatamente como o GnuPG
  grava (AES-256, com a verificação de integridade dele): o GnuPG, o Kleopatra do Gpg4win e todo
  programa PGP abrem esse arquivo, e *Descriptografar (OpenPGP)…* abre os deles, `.asc` incluído.
  Rust puro, nada para instalar; verificado nos dois sentidos contra o GnuPG 2.4.

- *Ocultar em uma imagem…* (selecione uma imagem e um arquivo) esconde o arquivo dentro de uma cópia
  PNG da imagem. Mais forte do que as ferramentas "LSB" comuns: o arquivo é criptografado primeiro
  (Argon2id, ChaCha20-Poly1305) sem nada reconhecível dentro, seus bits são espalhados em uma ordem
  tirada da senha, cada valor de pixel se desloca em +1 ou −1 ao acaso (LSB matching, que os testes
  do qui-quadrado e RS não veem), e no máximo um valor em cada quatro carrega um bit.
  *Localizar um arquivo oculto…* o traz de volta; uma senha errada e uma imagem sem nada dentro
  dão a mesma resposta. Envie a imagem como arquivo: mensageiros e redes sociais recomprimem imagens
  e destroem o que elas escondem.

- *Montar com VeraCrypt…* em um contêiner `.hc` (qualquer arquivo no menu do <kbd>Shift</kbd>),
  *Desmontar (VeraCrypt)* na unidade dele, *Novo contêiner VeraCrypt…*. VeraCrypt faz a criptografia
  e pede a senha em uma janela própria, então ela nunca aparece em uma linha de comando. É preciso
  instalá-lo (`winget install IDRIX.VeraCrypt`).

**Apagar o espaço livre enquanto o PC está ocioso.** Uma tarefa agendada do Windows, apenas na rede
elétrica: TRIM nos SSDs, uma sobrescrita do espaço livre nos discos rígidos somente quando se
liberou espaço, e 10 GB sempre deixados livres. Os arquivos de preenchimento são excluídos pelo
Windows mesmo que a tarefa seja interrompida.

**Seu próprio gerador de aleatórios,** construído como o do Bitcoin Core: SHA-512 e ChaCha20
alimentados por várias fontes (o sistema, RDSEED / RDRAND, relógios, o estado do programa), com
chave renovada a cada retirada e verificado na inicialização.

**Limpador de metadados.** Para JPEG, PNG e WebP: remove EXIF, GPS, XMP, IPTC, comentários e a
miniatura embutida, mantém a orientação e o perfil de cor. No painel EXIF da pré-visualização, ou
clique com o botão direito › *Erase metadata…* numa seleção.

**Todas as datas em um só lugar.** Datas de captura, digitalização e modificação (EXIF), a hora GPS,
datas XMP e Photoshop, e as horas próprias de criação / modificação / acesso do arquivo: desloque-as
todas em horas e minutos, ou copie a data de captura para todas as outras. Só as datas que você
muda são gravadas.

**Arquivos compactados mais rápidos que o 7-Zip e o tar do Windows.** A compactação é de 1,8 a 6 vezes
mais rápida que os dois em cada formato medido (ZIP, 7z, tar.gz, tar.zst), e os 7z não ficam maiores
que os do 7-Zip; um ZIP de arquivos grandes é extraído quatro vezes mais rápido. Com milhares de
arquivos pequenos, o antivírus do Windows verifica cada arquivo gravado e dita o ritmo de todos os
programas: o BUNKER passa então o trabalho ao tar do Windows, que o antivírus verifica de forma mais
leve, e sugere um Dev Drive, onde fica mais rápido ainda. O BUNKER nunca adiciona exclusões ao
antivírus. Pausar e Cancelar agem na hora.

**Cerca de vinte formatos** abrem como pastas ou podem ser extraídos: além de ZIP, 7z, RAR, tar e ISO,
também gz, bz2, xz, zst, lz4, lzma, lzip e .Z, sozinhos ou em volta de um tar; cpio, ar e .deb, .rpm,
xar e .pkg do macOS, .cab, .lzh.

**Bombas de arquivo são sinalizadas.** Um arquivo compactado que se expandiria para muito mais do que
pesa, como alguns kilobytes que viram terabytes de zeros, é sinalizado na pré-visualização e antes da
extração. O BUNKER pergunta se deve continuar; nunca recusa em silêncio.

**Montar qualquer imagem de disco.** Clique direito › *Montar* em ISO, IMG, VHD e VHDX, e também nas
imagens de CD que o Windows não abre (BIN/CUE, MDF/MDS, NRG, CDI, CCD): o BUNKER as converte em ISO e
a monta, e a nova unidade abre em uma aba.

**Buscar nomes com regex, e dentro dos arquivos.** Na busca, `re:^IMG_\d{8}` encontra nomes com uma
expressão regular, `content:fatura` os arquivos que contêm um texto (UTF-8 ou UTF-16, sem diferenciar
maiúsculas), `content:re:ICMS\s+\d+` aplica uma expressão ao conteúdo, e `hex:"4D 5A 90"` procura
bytes, até em programas. Combinam com `ext:pdf`; arquivos de qualquer tamanho são lidos em partes, e a
busca para na hora. Clique direito › *Regex pattern from the name…* cria expressões a partir de um nome
de arquivo, do nome exato à sua forma geral, testa-as nos nomes de uma pasta escolhida num pequeno
explorador, e as copia ou busca com elas.

**Agentes podem controlar o BUNKER.** `bunker --mcp` é um servidor MCP para agentes de IA e qualquer
cliente MCP; `bunker call <ferramenta>` executa uma ferramenta a partir de um script. As ferramentas só
leem: unidades e pastas, detalhes de arquivos, hashes, busca e mostrar um arquivo no BUNKER. Desativado
por padrão: Configurações › Avançado › *Deixe os agentes controlarem o BUNKER*, com uma chave por
unidade; cada pedido fica registrado.

**JDownloader** instalado, atualizado e com as atualizações listadas em Configurações › Complementos.

**Menos coisas desnecessárias.** Ferry, HyperDownload e a versão macOS do rustyfiles não fazem parte
do BUNKER, e o BUNKER só se atualiza pelas versões publicadas neste repositório.

## Instalação

**Windows 11** (Windows 10 sem testes).
[Baixe o bunker-win-Setup.exe](https://github.com/ledokter/bunker/releases/latest/download/bunker-win-Setup.exe)
e abra-o. Se o Windows disser “O Windows protegeu o computador”, clique em **Mais informações** e
depois em **Executar mesmo assim**: o instalador não tem assinatura de código. O BUNKER abre sozinho
e está no seu menu Iniciar. Sem senha de administrador; as atualizações são instaladas silenciosamente
em segundo plano.

Um zip portátil e um instalador ARM64 (`bunker-win-arm64-Setup.exe`) estão na página
[Lançamentos](https://github.com/ledokter/bunker/releases).

Vem do rustyfiles? Na primeira abertura, o BUNKER copia as suas configurações do rustyfiles
(`%APPDATA%\rustyfiles` para `%APPDATA%\bunker`) e deixa a pasta antiga intacta; depois você pode
desinstalar o rustyfiles em Configurações do Windows › Aplicativos.

<details>
<summary><b>Gerenciador de arquivos padrão, desinstalação, caixas Abrir/Salvar</b></summary>

**Pastas e <kbd>Win</kbd>+<kbd>E</kbd> no BUNKER:** ative Configurações › Avançado › Definir como
gerenciador de arquivos padrão. Você pode desativar a qualquer momento.

**Desinstalação** como a de qualquer aplicativo, em Configurações do Windows › Aplicativos. Tudo o
que o BUNKER mudou volta para o Explorador de Arquivos. Suas configurações ficam em
`%APPDATA%\bunker` até você excluir essa pasta.

**As caixas Abrir/Salvar de outros aplicativos falham ou travam** depois que os arquivos do BUNKER
foram removidos sem desinstalação (um antivírus, uma atualização estropeada)? Abrir o BUNKER de novo
resolve. Se ele não abre mais, este comando do PowerShell devolve a cada aplicativo a caixa própria
do Windows:

```powershell
Remove-Item -Recurse "HKCU:\Software\Classes\CLSID\{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}", "HKCU:\Software\Classes\CLSID\{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}"
```

</details>

<details>
<summary><b>Compilar a partir do código-fonte</b></summary>

É preciso o [Rust](https://rustup.rs) 1.95 ou mais recente e as Visual Studio Build Tools com a
carga de trabalho “Desenvolvimento para desktop com C++”.

```powershell
git clone https://github.com/ledokter/bunker
cd bunker
.\scripts\install.ps1            # builds, then installs for your user
.\scripts\install.ps1 -Default   # also makes it the default file manager
.\scripts\install.ps1 -Uninstall
```

`cargo run --release -p rf-app --bin bunker` o abre sem instalar.

</details>

## Sob o capô

| Parte | O que faz |
|---|---|
| `crates/rf-app` | a interface, desenhada na GPU com [GPUI](https://gpui.rs); dois programas: `bunker` e `directlook` (a pré-visualização, um processo próprio) |
| `crates/rf-win` | tudo o que conversa com o Windows: a cópia, a Lixeira, miniaturas, o índice, OCR, FTP / SFTP, a destruição (`shred.rs`), o gerador aleatório (`rng.rs`), os metadados (`metadata.rs`), imagens de disco (`diskimage.rs`) |
| `crates/rf-core` | o que não depende do Windows: formatos, ordenação, etiquetas, regras de renomeação, histórico |
| `crates/rf-archive` | os arquivos compactados: [rarchive](https://github.com/gelenmedya/rarchive) os lê; o motor paralelo do BUNKER grava ZIP, 7z e tar e lê os formatos extras |
| `crates/rf-shellguard` | recoloca a barra de tarefas do Windows se o Dock parar |
| `crates/rf-dialog` | as caixas Abrir / Salvar de outros aplicativos |

As configurações ficam em `%APPDATA%\bunker` (`BUNKER_CONFIG_DIR` as coloca em outro lugar). Não há
telemetria: as conexões que o BUNKER pode fazer estão listadas na
[política de privacidade](PRIVACY.md).

## Créditos

O BUNKER existe graças ao **[rustyfiles](https://github.com/gelenmedya/rustyfiles)**, de **Özer Güzel
([gelenmedya](https://github.com/gelenmedya))**: o gerenciador de arquivos, sua velocidade, o motor
de arquivos compactados, o DirectLook, o Dock e quase tudo o que você vê vêm de lá. Obrigado por
escrevê-lo e compartilhá-lo sob a licença MIT. Se você gosta do que o rustyfiles faz, apoie o autor
dele no [GitHub Sponsors](https://github.com/sponsors/gelenmedya) ou no
[Buy Me a Coffee](https://buymeacoffee.com/ozerguzel).

O rustyfiles, por sua vez, agradece ao [Files](https://github.com/files-community/Files), cuja
funcionalidade e configurações o moldaram; ao [GPUI](https://gpui.rs) e à equipe do
[Zed](https://github.com/zed-industries/zed), com o gpui-kit da
[Longbridge](https://github.com/longbridge/gpui-kit); ao Quick Look do macOS e ao
[QuickLook](https://github.com/QL-Win/QuickLook), de Paddy Xu, pela ideia por trás do DirectLook; e
ao código-fonte do UnRAR, de Alexander Roshal. Construído com
[windows-rs](https://github.com/microsoft/windows-rs), [Velopack](https://velopack.io), os ícones
de [Lucide](https://lucide.dev) e [Tabler](https://tabler.io/icons), e muitas outras crates.

## Licença

MIT, veja [LICENSE](LICENSE): © Özer Güzel (gelenmedya) pelo rustyfiles, © ledokter pelas mudanças
do BUNKER. O fork do GPUI mantém a licença Apache-2.0 do Zed no seu próprio repositório.
