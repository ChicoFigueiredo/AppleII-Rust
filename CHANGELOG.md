# Changelog

## Não lançado

Nada por enquanto.

## v0.3.0-alpha.2 — 2026-12-30 (pré-lançamento)

Correções da revisão do código, mais as Máquinas salvas, os dois idiomas e o MS-DOS. Pacote só para Linux x86_64, montado e testado fora da CI. A interface foi conferida em janela no Linux; no Windows 11 (VM), antes das correções desta lista; no macOS, ainda não.

### Adicionado
- **Voltar no tempo no depurador**: `REWIND [n]` e `STEPBACK [n]` voltam `n` instruções, e `REPLAY` anda para a frente até a mais nova já gravada. O histórico existe só enquanto o depurador (F7) está em uso, com até 64 MB, e a máquina rodando livre não paga nada por ele. Na repetição, impressora, serial e rede não repetem o que já fizeram. O AppleWin não tem esses comandos.
- **Mira do mouse** ("Show crosshairs in window's frame" / mira na borda da janela) na Carta de mouse: a opção agora desenha a mira. Vem desligada, como no AppleWin.
- **Máquinas salvas** (#126): a primeira tecla da barra, **Machines** / **Máquinas**, abre a lista de configurações com nome (Modelo, memória, Cartas com opções e ROMs, discos). Dá para criar, renomear, duplicar, apagar, colocar e tirar Cartas, escolher os discos e trocar de máquina. A configuração que já existia vira "My Apple II" / "Meu Apple II", e vêm seis prontas. Cada uma é um arquivo TOML na pasta `machines/`, ao lado do `settings.toml`.
- **Desenho da placa-mãe na tela Máquinas** (#130): a placa do Modelo (a do ][ / ][ Plus ou a do //e, com o slot auxiliar) aparece vista de cima, com cada Carta encaixada no seu slot. Clicar no slot ou na Carta mostra o nome, o desenho maior e o que ela faz, e dali se coloca, troca ou tira a Carta e se escolhem os discos. Cada Carta do catálogo tem desenho próprio. A lista de slots continua na aba **List** / **Lista**, e é o que aparece quando falta espaço.
- **Português e inglês** (#125): menus, Configuração, avisos, erros, dicas, discos e Central de Impressoras nos dois idiomas. Em **Configuration** > **Interface** (ou **Configuração**) há a opção **Language** / **Idioma**: seguir o sistema (padrão), Português ou English. Vale na hora, sem reiniciar o Apple II, e é gravada com **OK** ou **Apply** (chave `language` de `[misc]`). Na barra em português, as teclas de estado são **Salvar** e **Carregar**. A folha de rosto do PDF sai no idioma escolhido; o que o Apple II imprimiu não muda. Nomes de Cartas e de modelos, opções da linha de comando, chaves de configuração e logs não são traduzidos.
- **Disco base de MS-DOS 2.0 e impressora no DOS** (#137): `assets/msdos/msdos-base.hdv.gz` dá a partida direto em `C>` só com material MIT e um carregador próprio; `PRN`, `LPT1`, Ctrl-P e a INT 17h imprimem na impressora virtual com 8 bits (PC437), e o `PRINT` imprime em segundo plano ([docs/cartas/ad8088.md](docs/cartas/ad8088.md#disco-base)).
- **MS-DOS 2.0 na AD8088**: o port "Reboot Camp '83" (terceiros, montado localmente) sobe até `C>` e roda programas; como obter e abrir em [docs/cartas/ad8088.md](docs/cartas/ad8088.md).
- **Disco base do MS-DOS no programa** (#138): na tela Máquinas, a máquina com a AD8088 e o disco rígido 1 vazio oferece **Colocar o disco do MS-DOS** / **Insert the MS-DOS disk**. O programa trabalha numa cópia em `msdos/MS-DOS.hdv` na pasta de dados, criada ao gravar a máquina e nunca sobrescrita.
- **Manual em inglês** (#134): a Ajuda (F1) abre no idioma da interface, com os mesmos 18 capítulos em [docs/manual/en](docs/manual/en/00-index.md), e o manual ilustrado da impressora também tem versão em inglês. O português foi revisto contra o código.
- **`instalar.sh`**: compila e instala o programa no Linux, sem `sudo`, com ícone no menu e na área de trabalho; atualiza (`--atualizar`), instala um pacote pronto (`--pacote`) e desinstala (`--remover`).
- README em inglês ([README.en.md](README.en.md)), e o README reescrito.

### Mudado
- O que vem da linha de comando sobre o hardware (Cartas, discos, Modelo, 50/60 Hz) deixa de ser gravado no `settings.toml`: vale só para aquela execução.

### Corrigido
- **O mouse nunca era capturado na janela**: o clique sobre a tela do Apple II se perdia na interface, e por isso a Carta de mouse e o joystick pelo mouse não funcionavam. A roda do mouse no depurador tinha o mesmo defeito.
- Carta de mouse: com "Restrict mouse to Apple window" desligada, o ponteiro sai pela borda da janela e volta, como no AppleWin; ligada, ele fica preso até Ctrl+clique. A opção era gravada e não fazia nada.
- **Criar disco novo** com 800 KB, 5 MB ou 32 MB criava o arquivo e depois o mandava ao drive de disquete, que o recusava. Agora ele vai para o disco rígido 1 ou 2, e o botão diz para onde. Sem Carta de disco rígido, a janela avisa antes de criar.
- **Com um breakpoint armado, não dava para usar o Apple II**: ao sair do depurador (F7 ou `G`), a tela e o teclado continuavam no depurador. Agora voltam para o Apple II até o breakpoint parar a máquina, como no AppleWin.
- Breakpoints de memória do depurador não viam os acessos do disco rígido por DMA. Agora param, com a mensagem "HDD DMA to/from memory".
- Gravar numa imagem WOZ2 danificada (tabela de trilhas incompleta) derrubava o programa. Agora a imagem fica como estava. O teste que deforma imagens já provocava a falha, mas não a acusava.
- `--help` não listava as opções próprias deste programa (`--headless-frames`, `--dump-screen`, `--type` e outras) e dizia que `-conf` só aceitava INI.
- `install.sh` do pacote Linux não sobrescreve mais, ao atualizar, um disco de exemplo em que o usuário gravou.
- Em compilação de depuração, o contador de ciclos estourava perto do limite de 64 bits (`extreme_counters_survive`); agora dá a volta, como na compilação de release (#124). Essa compilação passou a usar otimização leve, porque sem ela o emulador mal chegava a 1 MHz.
- `-sN <carta>` apagava as opções salvas quando o slot já tinha aquela Carta (impressora, memória da AD8088, discos do Disk II) (#127).

## v0.3.0-alpha.1 — 2026-12-29 (marco de desenvolvimento)

Marco da `main` com a interface redesenhada e as Cartas de processador próprio. Só a tag: sem pacotes publicados. Testado no Linux x86_64; a interface nova ainda não foi testada em janela no Windows nem no macOS.

### Adicionado
- **Botões Save state e Load state** na barra (mesmas ações de F11 e F12) e arquivos **`.star`** (#123): ao salvar, o nome sugerido é `Save-State-AppleRust-yyyymmdd-hhmmss.star`, na hora local; o conteúdo é o mesmo YAML de antes e `.aws.yaml` continua abrindo e podendo ser salvo. Um `.star` nunca vira o arquivo de "Save State On Exit". Um aviso na tela confirma o nome do arquivo ou mostra a causa do erro.
- **Módulos de Carta** (ADR 0009, [docs/arquitetura-cartas.md](docs/arquitetura-cartas.md), #116): um registro único descreve cada Carta para as telas, a linha de comando, o TOML e o save-state. Cartas novas aceitam `-sN <nome>`, `-sN-opt chave=valor` e ROM trocável por arquivo do usuário (`rom-<nome>`), com volta à embutida se o arquivo for inválido.
- **CPU autônoma**: o núcleo passa a suportar Cartas com processador próprio que trabalha junto com o 6502.
- **PCPI Appli-Card** (#119): Z80 autônomo de 6 MHz com 64 KB próprios (`-s5 applicard`, ROM trocável por `rom-boot`). O AppleWin não a tem.
- **Carta ALF AD8088** (`-sN ad8088`, [docs/cartas/ad8088.md](docs/cartas/ad8088.md)): coprocessador 8088 que roda o CP/M-86 e os programas da ALF, inclusive o `FTL`, que leva a matemática do Applesoft para a Carta. A PROM é própria, **não é a original**, com os comandos do manual (inteiros, ponto flutuante de 5 bytes, rotinas do usuário e blocos de memória), e pode ser trocada por um arquivo do usuário (`rom-prom`).
- `-sN z80` e `-sN softcard` na linha de comando.
- **Impressora virtual Epson LX-310** (ADR 0008; guia em [docs/printer/README.md](docs/printer/README.md)): a Generic Printer do slot 1 entrega os bytes a uma impressora de 9 agulhas emulada (ESC/P, Draft e NLQ, gráficos de bit-image, tabelas PC437/PC850/PC860/BRASCII/ABICOMP). A **Central de Impressoras** abre sozinha no primeiro byte, mostra as Páginas ao vivo em papel contínuo zebrado (ou A4/Carta), com Fita nova ou usada, e **Salvar PDF** grava pontos vetoriais com camada de texto invisível e metadados. Cada Trabalho de impressão fica no **Arquivo de impressões** permanente (`apple2-rust/impressoes`), com os bytes brutos e reimpressão em versões; nada é apagado sozinho.
- **Perfil Epson JX-80 (colorida)** na impressora virtual (#111): o The New Print Shop configurado como "Epson JX 80 (C)" sai em cores na prévia e no PDF, com mistura subtrativa das tintas (`ESC r` 0 a 6). O Perfil se escolhe nas opções da Carta, na Central e na reimpressão, e fica gravado em cada Trabalho; a LX-310 segue como padrão, com o mesmo PDF de antes.
- **Transporte Automático** (padrão) na impressora virtual: o que passa pelo firmware da Carta (`PR#1`, `PRINT`, `LIST`) perde o bit 7 e o que um programa escreve direto na porta chega com 8 bits (necessário para gráficos ESC K/L), com opções fixas de 8 e de 7 bits; o `Printer.txt` continua como no AppleWin (7 bits, filtrado). Destino configurável: virtual, arquivo ou ambos (padrão).
- Testes de aceite sem interface gráfica (`crates/apple2-hostio/tests/printer_aceite_*.rs`) e roteiro com AppleWorks, Print Shop e dBase II ([docs/printer/aceite.md](docs/printer/aceite.md)). Capítulo "Impressora virtual" no manual (F1).
- Manual ilustrado da impressora em HTML ([docs/manual/impressora.html](docs/manual/impressora.html)): LX-310, JX-80, papéis, PDF e um cartão do Print Shop passo a passo.

### Corrigido
- CP/M na Z80 SoftCard: a colagem de texto perdia teclas (no dBase II, `USE A` virava `UEA`; no CalcStar, `123456` virava `13456`). Os programas conferem o teclado enquanto trabalham e descartam o que encontram. Depois que o Z80 rodou, cada tecla colada só é entregue quando o programa volta a esperar por uma (ou após 5 s emulados); Applesoft e DOS não mudam (#109).
- A linha de comando recusava a Z80 SoftCard: `-sN z80` (ou `softcard`) agora funciona nos slots 1 a 7 (#114).
- Em 80 colunas, `--dump-text` e o comando do depurador que salva a tela de texto perdiam metade das letras, por lerem só a memória principal (#115).
- **Windows:** com o disco cheio no meio de uma impressão, o pedaço final gravado pela metade não era desfeito no Arquivo de impressões, e o Trabalho aparecia como danificado na abertura seguinte. Achado na primeira execução da suíte completa no Windows 11 (#112).
- O título automático do Trabalho de impressão usava a hora UTC (3 horas à frente em Brasília). Agora usa a hora local; o manifesto do Arquivo continua em UTC, e os títulos já gravados não mudam.
- Trocar modelo, papel, fita, cor, tabela ou país da impressora virtual nas opções da Carta pedia para reiniciar o Apple II. Agora vale na hora, a partir do próximo Trabalho; destino, Transporte e prazos continuam pedindo reinício (#111).
- Um cartão do Print Shop podia sair fatiado em vários Trabalhos, porque a impressora virtual fechava o Trabalho com o mesmo tempo ocioso do `Printer.txt`, cerca de 7 s (#110). Ela agora tem prazo próprio, de 120 segundos emulados (`virtual_idle_limit`, nas opções da Carta). Dois documentos impressos com menos de 120 s emulados entre si caem no mesmo Trabalho; **Concluir trabalho** fecha na hora. O `Printer.txt` continua fechando depois de 10, como no AppleWin.
- Com a janela aberta, o renderizador de vídeo contornava `Machine::run_frame` e nenhuma Carta recebia `update`: a Super Serial Card, as Uthernet e o limite de inatividade da impressora (que fecha o Trabalho) ficavam parados. A atualização das Cartas passa a ocorrer uma vez por quadro, também no passo a passo do depurador (commit c205910).

### Alterado
- **Interface redesenhada** (tema "Painel Frontal", #122): ícones novos em SVG, barra de teclas com ícone, atalho e nome, barra de estado em segmentos, Configuração com as páginas na lateral, e diálogos, menu do drive, Ajuda e Central de Impressoras no mesmo desenho. Tema escuro (padrão), claro ou o do sistema, em Configuration > Interface. A imagem do Apple II não mudou. Guia em [docs/ui/guia-visual.md](docs/ui/guia-visual.md). O aviso de reinício ganhou "Save state first...": salva o estado e só reinicia se o arquivo foi gravado.
- O programa passa a se chamar **apple2-rust** (ADR 0007): executável `apple2-rust`, crates `apple2-rust`, `apple2-rust-dap` e `apple2-rust-web`, pacotes `apple2-rust-<versão>-<plataforma>.*`, SBOM `apple2-rust-<versão>.cdx.json` e diretório de configuração `apple2-rust`. Não há alias `applewin`. O AppleWin segue como origem e oráculo, e a linha de comando, a importação de Registro/INI e o formato `.aws.yaml` continuam compatíveis.
- `cargo run` na raiz do repositório abre o emulador.
- Migração automática da configuração: na primeira execução, o `settings.toml` (e `recent_disks.txt`) do diretório antigo `applewin-rs` é copiado para o novo, com aviso na linha de status. O diretório antigo não é apagado.

## v0.1.0 — 2026-10-20

Primeira versão: reescrita em Rust do [AppleWin](https://github.com/AppleWin/AppleWin), com paridade de funcionalidades em Windows, Linux e macOS. As diferenças conhecidas estão em [docs/manual/12-diferencas-em-relacao-ao-applewin.md](docs/manual/12-diferencas-em-relacao-ao-applewin.md).

### Emulação
- CPU 6502 (incluindo os opcodes não documentados do AppleWin) e 65C02, com tempo por ciclo; passa nos testes de Klaus Dormann e nos testes do próprio AppleWin.
- Todos os modelos do AppleWin: II, II+, J-Plus, IIe, IIe Enhanced, Pravets 82/8M/8A, TK3000 //e e Base64A (IIc apenas como esqueleto, igual ao AppleWin).
- Memória //e completa: Language Card, Saturn 128K, 80 colunas, Extended 80 colunas e RamWorks III; floating bus e contador de vídeo NTSC/PAL.
- Vídeo: todos os modos (texto 40/80, LORES, DLORES, HIRES, DHIRES, misto), os 9 tipos de vídeo do AppleWin, cartas RGB e Super Hi-Res da VidHD.
- Disco: Disk II (DSK, DO, PO, NIB, WOZ1/2, 2MG, zip/gz) com gravação, disco rígido e SmartPort.
- Som: alto-falante, Mockingboard C, Phasor, MegaAudio, SD Music, SSI263, SC-01 e SAM.
- Cartas: mouse, Z80 SoftCard, relógios (No-Slot Clock, ThunderClock Plus), Super Serial Card, impressora, Uthernet I e II, 4Play, SNES MAX, VidHD, Breakpoint card e dongles de proteção.

### Aplicativo
- Janela com barra de ferramentas e atalhos do AppleWin (F1–F12), tela de configuração completa, menus de drive e criação de discos.
- Ícones SVG redesenhados a partir dos bitmaps do AppleWin.
- Depurador do AppleWin (F7): disassembler, assembler, símbolos, breakpoints e comandos.
- Save-states no formato `.aws.yaml` do AppleWin (F11/F12).
- Linha de comando compatível com a do AppleWin; configuração em TOML, com importação do registro/INI do AppleWin.
- Joysticks em todos os modos do AppleWin, teclado por layout do sistema, colagem de texto.
- Manual em português no próprio programa (F1).

### Distribuição
- Pacotes para Windows x64, Linux x64 e macOS universal, com os discos do DOS 3.3 e do ProDOS.
