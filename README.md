# AppleII-Rust

**Português** · [English](README.en.md)

Emulador de Apple II escrito em Rust, para **Linux, Windows e macOS**. É uma reescrita do [AppleWin](https://github.com/AppleWin/AppleWin), com o objetivo de ter o mesmo comportamento, e acrescenta o que ele não tem: placas com processador próprio (CP/M, OS-9 e MS-DOS), impressoras matriciais virtuais que geram PDF e máquinas salvas com nome.

| Máquinas e placas | MS-DOS na placa 8088 |
|---|---|
| ![Tela Máquinas, com o desenho da placa-mãe e da placa AD8088](docs/imagens/maquinas.png) | ![MS-DOS 2.11 no prompt C>](docs/imagens/ms-dos.png) |

**Versão atual do código: 0.3.0-alpha.1**, em desenvolvimento. A última release publicada, a v0.1.0, é bem mais antiga: para ter o que está descrito aqui, compile o código (abaixo). As novidades estão no [CHANGELOG](CHANGELOG.md).

## Instalar no Linux

```sh
git clone https://github.com/ChicoFigueiredo/AppleII-Rust.git
cd AppleII-Rust
./instalar.sh
```

O script compila o programa e o instala só para o seu usuário, em `~/.local`, sem `sudo`, com ícone no menu e na área de trabalho. Ele precisa do [Rust](https://rustup.rs) e, no Debian e no Ubuntu, destes pacotes:

```sh
sudo apt-get install pkg-config libasound2-dev libudev-dev libxkbcommon-dev libwayland-dev
```

É preciso também um driver Vulkan (Mesa ou o da placa de vídeo). Outras opções:

| Comando | O que faz |
|---|---|
| `./instalar.sh --atualizar` | traz a última versão do código, compila e instala por cima |
| `./instalar.sh --pacote ARQUIVO` | instala um pacote `apple2-rust-*-linux-x64.tar.gz` pronto, sem compilar |
| `./instalar.sh --sem-icone` | instala sem o ícone na área de trabalho |
| `./instalar.sh --remover` | desinstala; a sua configuração e os seus arquivos ficam |

## Windows e macOS

No Windows, instale o Rust com o toolchain MSVC (Visual Studio Build Tools com "Desktop development with C++"). No macOS, rode `xcode-select --install` e instale o Rust. Depois, nos dois:

```sh
cargo build --release
```

O programa fica em `target/release/apple2-rust` (`apple2-rust.exe` no Windows). No Windows há também o `apple2-rust-console.exe`, o mesmo programa para usar no terminal com `>` ou `|`.

## Usar

```sh
apple2-rust                                    # abre a última máquina usada
apple2-rust -d1 dos33.dsk -d2 dados.dsk
apple2-rust -model apple2p -s0 lc -50hz
apple2-rust --headless-frames 300 --dump-screen boot.png   # sem janela, para testes
```

A pasta [assets/disks](assets/disks) traz um disco do DOS 3.3 e um do ProDOS para começar. As teclas principais:

| Tecla | Ação |
|---|---|
| F1 | Abre o manual no programa |
| F2 | Liga ou reinicia; Ctrl+F2 = Ctrl+Reset |
| F3, F4 | Escolhe o disco do drive 1 ou 2 |
| F6 | Tela cheia |
| F7 | Depurador |
| F8 | Configuração |
| F11, F12 | Salva e carrega o estado |

O **manual completo** abre com F1, no idioma da interface, e está em [português](docs/manual/00-indice.md) e em [inglês](docs/manual/en/00-index.md). Há também um [manual ilustrado da impressora](docs/manual/impressora.html) (baixe e abra no navegador), com um cartão do Print Shop em preto e em cores.

## O que é emulado

- **Modelos:** Apple ][, ][+, ][ J-Plus, //e, //e Enhanced e os clones Pravets 82/8M/8A, Base64A e TK3000 //e. O Apple I está fora do escopo ([ADR 0005](docs/adr/0005-apple-i-fora-do-escopo-ate-decisao.md)).
- **Vídeo:** texto, 80 colunas, lo-res, hi-res e double hi-res, em TV e monitor NTSC, PAL, monocromático e placas RGB.
- **Memória:** Language Card, Saturn 128K, Extended 80 colunas e RamWorks III.
- **Discos:** Disk II (DSK, DO, PO, NIB, WOZ, 2MG, inclusive em gzip e zip) e disco rígido (ProDOS e SmartPort).
- **Placas do AppleWin:** Mockingboard, Phasor, SAM, Super Serial Card, impressora, mouse, Z80 SoftCard, relógios, Uthernet I e II, VidHD, 4Play, SNES MAX e outras.
- **Placas com processador próprio, que o AppleWin não tem:** [PCPI Appli-Card](docs/cartas/appli-card.md) (Z80, CP/M), [The Mill](docs/cartas/the-mill.md) (6809, OS-9) e [ALF AD8088](docs/cartas/ad8088.md) (8088, CP/M-86 e MS-DOS). O disco do MS-DOS vem no programa.
- **Impressoras virtuais:** Epson LX-310 e JX-80 (colorida), com prévia ao vivo, arquivo de impressões e PDF ([guia](docs/printer/README.md)).
- **Ferramentas:** depurador completo, depuração pelo VS Code, captura de tela e estados salvos no formato do AppleWin.
- **Interface** em português e inglês, com tema claro e escuro.

## O que foi testado, e o que não foi

| Sistema | Situação em 29/12/2026 |
|---|---|
| Linux x86_64 | suíte completa e uso na janela |
| Windows 11 | suíte completa e uso na janela, numa máquina virtual; falta PC físico (som, controles e placa de vídeo) |
| macOS | não testado |

"Igual ao AppleWin" aqui é medido, não presumido: o emulador é comparado com o AppleWin rodando (um fork para Linux, com o núcleo 22 commits atrás da referência de código). Dos 779 casos dessa comparação, 774 passam e 5 são limitações de som conhecidas e aceitas. Das 1.115 issues do AppleWin analisadas, 489 estão verificadas, e 147 delas por comparação direta com ele. O [parecer independente](docs/conformance/parecer-independente.md) de outubro deu nota 77 de 100 e classificou o projeto como **alpha técnica**.

Os detalhes, com as provas, estão em [docs/conformance](docs/conformance/README.md). As diferenças em relação ao AppleWin estão no [capítulo 12 do manual](docs/manual/12-diferencas-em-relacao-ao-applewin.md), e o que falta fazer, em [docs/pendencias.md](docs/pendencias.md).

## Por onde ler o código

O núcleo não conhece janela, som, arquivo nem relógio do computador: dada a mesma entrada, o resultado é sempre o mesmo ([ADR 0001](docs/adr/0001-nucleo-headless-deterministico.md)). Tudo o que fala com o computador entra por traits, nos crates de fora. Um caminho para a primeira leitura:

1. [`apple2-cpu`](crates/apple2-cpu/src/lib.rs): o 6502, ciclo a ciclo.
2. [`machine.rs`](crates/apple2-core/src/machine.rs), no `apple2-core`: a máquina. Comece por `step` e `run_frame`.
3. [`card.rs`](crates/apple2-core/src/card.rs): a trait `Card`, que toda placa implementa.
4. [`apple2-cardkit`](crates/apple2-cardkit/src/lib.rs): o registro das placas. O [guia](docs/arquitetura-cartas.md) mostra como criar uma.
5. [`emu.rs`](crates/apple2-rust/src/emu.rs) e [`app.rs`](crates/apple2-rust/src/app.rs), no `apple2-rust`: a thread de emulação e a janela.

| Crate | O que faz |
|---|---|
| `apple2-cpu`, `apple2-cpu6809`, `apple2-cpu8088` | processadores: 6502 e 65C02, 6809 e 8088 |
| `apple2-core` | a máquina: memória, slots, vídeo (estado), teclado, alto-falante |
| `apple2-roms` | ROMs embutidas |
| `apple2-video` | desenho da imagem: NTSC, PAL, RGB e monocromático |
| `apple2-storage` | imagens de disco, Disk II e disco rígido |
| `apple2-audio` | alto-falante, Mockingboard, Phasor, voz |
| `apple2-cardkit` | descrição e registro único das placas |
| `apple2-cards` | placas que não falam com o computador: mouse, Z80, relógios e outras |
| `apple2-hostio` | placas que falam com o computador: serial, impressora, rede |
| `apple2-printer` | impressoras virtuais, PDF e arquivo de impressões |
| `apple2-config` | configuração e linha de comando |
| `apple2-savestate` | estados salvos, no formato YAML do AppleWin |
| `apple2-debugger`, `apple2-dap`, `apple2-rewind` | depurador, ligação com o VS Code e volta no tempo (esta, ainda não ligada ao programa) |
| `apple2-lab` | laboratório de Assembly ([capítulo 14](docs/manual/14-laboratorio.md)) |
| `apple2-conformance`, `apple2-bench` | comparação com o AppleWin e medição de desempenho |
| `apple2-rust` | o programa: janela, barra, som, controles e telas (`winit`, `wgpu`, `egui`, `cpal`, `gilrs`) |
| `apple2-rust-web` | protótipo para o navegador |

Os termos do projeto estão no [glossário](GLOSSARY.md), e as decisões de arquitetura, em [docs/adr](docs/adr).

## Desenvolver

```sh
cargo run --release                                    # abre o emulador
cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
```

Veja o [CONTRIBUTING.md](CONTRIBUTING.md), que explica também como portar um recurso do AppleWin e como uma versão é publicada. Os pacotes são descritos em [packaging/README.md](packaging/README.md); eles **não são assinados** ([detalhes](docs/conformance/platform/assinatura.md)).

### Dependências opcionais

ROMs, símbolos e o manual vão dentro do executável. O resto depende do sistema:

| Recurso | Situação | O que precisa |
|---|---|---|
| Som | incluído | ALSA, WASAPI ou CoreAudio; sem dispositivo, o programa segue mudo |
| Controles | incluído | `libudev` no Linux; nada no Windows; no macOS não foi testado |
| Porta serial real (Super Serial Card) | incluído | no Linux, seu usuário no grupo `dialout` ou `uucp` |
| Uthernet II com TCP e UDP | incluído | nada |
| Ethernet bruta do Uthernet I | **desligado**: compile com `--features pcap` | libpcap (Linux e macOS) ou Npcap e o SDK dele (Windows), e permissão de captura |

Repositórios: [GitHub](https://github.com/ChicoFigueiredo/AppleII-Rust) · [GitLab](https://gitlab.com/chico-figueiredo/opensourcechico/AppleII-Rust)

## Licença e créditos

**GPL-2.0-or-later**, como o AppleWin, de quem esta é uma obra derivada (veja [LICENSE](LICENSE)). O disco do MS-DOS usa material sob licença MIT, descrito em [assets/msdos/LICENSES.md](assets/msdos/LICENSES.md).

O AppleII-Rust deve tudo ao trabalho da equipe do AppleWin: Tom Charlesworth, Michael Pohoreski, Nick Westgate, Linards Ticmanis, Glenn Jones, Stannev, Ken Wessen, Sheldon Simms, Oliver Schmidt e todos os colaboradores listados nos [créditos](docs/manual/13-creditos-e-licenca.md). Agradecimentos também às equipes do VICE e do FUSE, de cujos módulos o AppleWin se vale, e a Klaus Dormann pela suíte de testes de CPU.

**Marcas.** Apple, Apple II e Apple //e são marcas da Apple Inc. Pravets, TK3000 e Base64A pertencem a seus respectivos donos. Este projeto não tem vínculo com nenhum deles.
