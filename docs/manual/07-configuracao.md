# Configuração, vídeo, som e velocidade

A janela de configuração abre com **F8** (botão Config). A janela tem as páginas Configuração, Entrada, Som, Slots e Avançado, na lista à esquerda (**Ctrl+Tab** passa à próxima), e os botões **OK**, **Cancelar** e **Aplicar**, como no AppleWin. Mudanças que não mexem no hardware (vídeo, joystick, velocidade, volume, nomes de arquivo) valem na hora. Mudar Modelo, CPU, 50/60 Hz, cartas, ROMs, ROM F8 sem autostart do The Freeze ou Relógio No-Slot abre a pergunta "O emulador precisa reiniciar porque o hardware mudou", que lista o que mudou, e reinicia a Máquina (power-cycle) se você confirmar. A página Slots marca com **Alterada** as cartas trocadas e ainda não aplicadas, e os botões **Opções...** abrem as opções de cada carta (SSC serial ou TCP, impressora, Disk II, discos rígidos, Mockingboard/Phasor, Uthernet, mouse, Saturn, RamWorks). No modo TCP da SSC a janela avisa que a porta escuta em todas as interfaces (porta 1977 por padrão). As configurações ficam num arquivo TOML no diretório de configuração do sistema:

| Sistema | Local |
|---|---|
| Linux | `~/.config/apple2-rust/settings.toml` |
| macOS | `~/Library/Application Support/org.AppleII-Rust.apple2-rust/settings.toml` |
| Windows | `%APPDATA%\AppleII-Rust\apple2-rust\config\settings.toml` |

**Migração do diretório antigo.** Até a versão `0.2.0-rc.1` o diretório se chamava `applewin-rs` (mesmo caminho, trocando o último nome). Na primeira execução, se o diretório novo não tem `settings.toml` e o antigo tem, o programa copia `settings.toml` e `recent_disks.txt` para o novo e mostra um aviso na linha de status. O diretório antigo nunca é apagado nem alterado, e, se os dois existirem, vale o novo. Com `-conf arquivo` a migração não roda.

Chaves desconhecidas são ignoradas e chaves ausentes assumem os valores padrão do AppleWin. O arquivo pode ser editado à mão. As opções de linha de comando prevalecem sobre o arquivo. As de hardware valem só para aquela execução; as outras podem ficar gravadas se o programa salvar a configuração (veja "Linha de comando").

O módulo `apple2-config` também sabe importar uma configuração existente do AppleWin, seja um arquivo `.reg` exportado do Registro do Windows, seja o arquivo INI do porte Linux (`-conf`). Veja "Diferenças em relação ao AppleWin" para o que a interface expõe hoje.

As seções a seguir seguem as páginas da configuração do AppleWin (Configuration, Input, Sound, Disk, Advanced e Slots) e dizem a que chaves de configuração e opções de linha de comando cada uma corresponde. A janela cobre quase todas essas opções; as restantes valem pelo arquivo TOML e pela linha de comando.

## Máquinas salvas

A primeira tecla da barra, **Máquinas**, guarda várias montagens do Apple II, cada uma com um nome. Uma **máquina salva** tem o Modelo, a memória, as Cartas com suas opções e ROMs, e os discos. Vídeo, som, joystick, teclado, depurador e interface são comuns a todas.

Na primeira execução, a configuração que você já tinha vira **Meu Apple II** e é a máquina em uso. Junto vêm seis prontas:

| Máquina | Montagem | O que inserir |
|---|---|---|
| Apple //e padrão | //e Enhanced padrão | nada |
| Apple //e com RamWorks III (1 MB) | RamWorks III de 1 MB no slot auxiliar | nada |
| CP/M na SoftCard | SoftCard no slot 4 e RamWorks | disco CP/M da SoftCard no drive 1 |
| CP/M na Appli-Card | Appli-Card no slot 5 e RamWorks | disco CP/M da Appli-Card no drive 1 |
| AD8088: CP/M-86 e MS-DOS | AD8088 no slot 5 e disco rígido no slot 7 | imagem de disco rígido com CP/M-86 ou MS-DOS (um [disco base do MS-DOS](05-imagens-de-disco.md#disco-base-do-ms-dos) acompanha o programa) |
| The Mill (6809) | ][+, The Mill no slot 2 | disco do OS-9 no drive 1 (para o de demonstração, mude o mapa de memória da Carta para Original) |

Os discos de terceiros não acompanham o programa. Uma máquina sem disco abre assim mesmo. Na máquina com a AD8088 e o disco rígido 1 vazio, a tela oferece **Colocar o disco do MS-DOS**.

Na janela, a lista fica à esquerda, com a luz acesa na máquina em uso. **Nova** cria um //e padrão, **Duplicar** copia a escolhida, **Renomear** muda o nome e **Apagar** apaga (a máquina em uso não pode ser apagada; as imagens de disco nunca são apagadas). **Restaurar as prontas** recria as prontas que você apagou.

À direita fica a máquina escolhida, de dois jeitos, que se trocam nas abas **Placa-mãe** e **Lista**:

- **Placa-mãe** mostra o desenho da placa-mãe do Modelo, vista de cima, com o teclado embaixo: a do ][ e do ][ Plus tem os slots 0 a 7; a do //e tem os slots 1 a 7 e o auxiliar (**AUX**). Slot vazio mostra o conector; slot ocupado mostra a Carta encaixada. Clique no slot, na Carta ou no número do slot para escolher: ao lado aparecem o nome, o desenho maior da Carta, o que ela faz, **Tirar**, os discos e as Cartas que podem ir ali. Clicar em uma delas coloca a Carta (ou troca a que estava). As que não cabem naquele slot ficam em **Não cabem aqui**, com o motivo. Cada máquina abre com a Carta principal dela escolhida (a que tem processador próprio, ou a RamWorks). Pelo teclado, Tab chega aos números dos slots e Enter escolhe.
- **Lista** mostra o Modelo, a memória auxiliar e os oito slots em linhas. Escolha o slot e use **Colocar** na lista de baixo; uma Carta que não pode ir ali aparece desabilitada, com o motivo. **Tirar** tira. Tudo aqui funciona só com o teclado.

As duas mexem na mesma máquina. Em janela pequena, ou com a interface em 200% numa tela de 1280x720, só a lista aparece. Cada unidade de disco tem **Escolher...** e o botão de ejetar; um arquivo que sumiu é avisado ali. As opções de cada Carta continuam na Configuração (F8), que sempre mexe na máquina em uso.

**Usar esta máquina** reinicia o Apple II com a máquina escolhida. Antes, a janela pergunta, e **Salvar o estado antes...** permite salvar o estado. **Salvar** grava as mudanças sem trocar de máquina. **Cancelar** descarta as mudanças ainda não salvas (criar, renomear, duplicar e apagar valem na hora).

Ao abrir, o programa volta à última máquina, com os mesmos discos. Opções de linha de comando valem só para aquela execução e não entram na máquina salva. Os arquivos ficam na pasta `machines/`, ao lado do `settings.toml`, um TOML por máquina (com `-conf arquivo.toml`, ao lado desse arquivo). O `settings.toml` guarda qual é a máquina em uso, na chave `current_machine`. Um arquivo danificado aparece na lista com o erro e não é apagado nem regravado.

## Configuração geral

**Modelo.** O Modelo emulado:

- Apple ][: 48K sem autostart, Integer BASIC, sem minúsculas nem 80 colunas, CPU 6502.
- Apple ][+: 64K com autostart, Applesoft.
- Apple ][ J-Plus: versão japonesa do ][+.
- Apple //e (original): 128K, minúsculas e 80 colunas, 6502.
- Apple //e (Enhanced): 128K, 65C02.
- Clones: Pravets 82, Pravets 8M, Pravets 8A, Base64A e TK3000 //e. No Pravets 8A, F10 funciona como Caps Lock (e o Caps Lock do PC alterna cirílico e latino); no TK3000 o Scroll Lock é a tecla "mode" (acentos); no Base64A a tecla Delete é o "F2" (pressione e solte F2 e depois uma tecla para digitar uma palavra-chave do BASIC).

No ][ e no ][+ a modificação da tecla Shift fica ligada por padrão (só com o joystick 2 desativado).

**Confirmar reinício.** Mostra uma pergunta ao pressionar F2 (opção `confirm_reboot`).

**Volume geral.** Volume do alto-falante e das cartas de som (0 é o mais alto, 59 é mudo, a mesma escala do AppleWin). A janela mostra o controle de forma que arrastar para a direita aumenta o volume.

**Padrão de vídeo (60 Hz / 50 Hz).** NTSC de 60 Hz (padrão) ou PAL de 50 Hz (`-50hz`, `-60hz`).

**Velocidade.** **Usar a velocidade original** ou **Escolher a velocidade (em MHz)**, com um controle de 5 a 40 em décimos: 10 é 1,0x (a velocidade autêntica), valores menores desaceleram, maiores aceleram, e 40 é "Máxima" (sem limite). A opção `-clock-multiplier N` define um multiplicador exato (por exemplo 4 para 4,08 MHz).

**Janela.** Escala da janela (1 a 4) e escala inteira.

**Desabilitar som.** Desliga todo o áudio (`-m`).

O **Tema** (seção Interface) escolhe as cores do programa: `Escuro` (padrão), `Claro` ou `Seguir o sistema`. A mudança aparece na hora e fica gravada com **OK** ou **Aplicar**, na chave `theme` de `[ui]`. A tela do Apple não muda.

O **Language** / **Idioma** (mesma seção) escolhe o idioma do programa: `Follow the system` / `Seguir o sistema` (padrão), `Português` ou `English`. A mudança aparece na hora, sem reiniciar o Apple II, e fica gravada com **OK** ou **Aplicar**, na chave `language` de `[misc]`. **Cancelar** volta ao idioma anterior. Seguindo o sistema, um sistema em português mostra o programa em português; qualquer outro, em inglês. As mensagens que já estavam na tela continuam no idioma em que apareceram. A Ajuda (F1) acompanha o idioma: o manual existe em português e em inglês.

Não se traduzem: nomes de Cartas e de modelos, opções da linha de comando, chaves de configuração e logs.

## Vídeo

O tipo de monitor emulado (também percorrido por F9):

| Modo | O que simula |
|---|---|
| Monocromático (personalizado) | Monitor monocromático na cor escolhida |
| Colorido (composto idealizado) | Monitor composto idealizado: texto nítido, 16 cores sem borrão. Único modo com mistura vertical |
| Colorido (Carta RGB/monitor) | Placa RGB padrão: texto nítido, 16 cores, double hi-res em pixels de 140x192 |
| Colorido (monitor composto) | Monitor NTSC (ou PAL): texto nítido com artefatos de cor |
| TV colorida | TV NTSC: texto e gráficos borrados com "ringing" (padrão) |
| TV preto e branco | TV NTSC preto e branco |
| Monocromático (âmbar) / (verde) / (branco) | Monocromático nas cores clássicas |

Opções:

- **Linhas de varredura a 50%** (Ctrl+Shift+F9): desenha só as linhas alternadas, para um visual mais próximo do monitor.
- **Mistura vertical** (`-video-style=vertical-blend`): no modo Colorido (composto idealizado) mistura verticalmente a tela hi-res.
- **Placa RGB**: `-rgb-card-type apple|sl7|eve|feline` escolhe a placa (Apple Extended 80-Column/AppleColor, Video-7 SL7, Le Chat Mauve Eve ou Feline). `-rgb-card-foreground` e `-rgb-card-background` fixam as cores do modo de texto de primeiro e segundo plano (0 a 15). `-rgb-card-invert-bit7` inverte o bit 7 do double hi-res (necessário em Dragon Wars). `-mac-lc-card-dlgr` ativa o double lo-res da placa Mac LC.
- **Tela cheia**: `-f` ou `-full-screen`, `-no-full-screen`, `-fs-width=N`, `-fs-height=N` ou `-fs-height=best`.
- **Mostrar LEDs dos discos** e, em tela cheia, o estado dos drives e do Caps Lock.
- **Alt+Enter**: `-alt-enter=toggle-full-screen` (padrão) ou `-alt-enter=open-apple-enter`.

Veja "Solução de problemas" para problemas de compatibilidade com a placa RGB.

## Som

O programa emula o alto-falante do Apple II, a Mockingboard, a Phasor e a SAM. A saída usa a biblioteca `cpal` (WASAPI, ALSA/PulseAudio/PipeWire e CoreAudio). Se nenhum dispositivo de áudio puder ser aberto, o programa continua sem som e escreve um aviso no terminal.

- **Volume do alto-falante**: o volume geral. `-spkr-inc N` e `-spkr-max N` ajustam o filtro do alto-falante (`speaker_error_inc` e `speaker_error_max`).
- **Cartas de som**: escolhidas na aba de slots. `-no-mb` desativa a Mockingboard e a família. `-m` desliga todo o som.
- **Fala**: `-speech` habilita a fala (o SSI263 reproduz fonemas em taxa fixa).
- **Gravação em WAV**: `-wav-speaker arquivo` e `-wav-mockingboard arquivo` gravam o som do alto-falante e das cartas.
- Em velocidade máxima o áudio fica mudo.

## Entrada

- **Joystick 0 e 1**: veja "Joystick e mouse".
- **Ajuste X e Ajuste Y**: soma um valor à posição central (127) do joystick de teclado.
- **Deixar as setas também no teclado**: com as setas como joystick, define se elas também chegam ao Apple (o cursor para cima é Ctrl+K e para baixo é Ctrl+J). Se chegam, alguns jogos (como Lode Runner) não funcionam; se não chegam, a edição de linha do Applesoft com as setas não funciona.
- **Trocar os botões 0 e 1** (`-swap-buttons`).
- **Tiro automático**: inverte o estado do botão a cada leitura.
- **Centralização automática no teclado**, para o joystick de teclado.
- **Modificação da tecla SHIFT**: PB2 lê a tecla Shift (só ][ e ][+ com o joystick 2 desativado). Dongles que usam PB2 têm prioridade.
- **Alt como botões**: `-left-alt-control-buttons`, `-right-alt-control-buttons` e `-no-hook-alt`.
- **Colar da área de transferência**: Shift+Insert ou Ctrl+Shift+V.
- **Scroll Lock** como alternância de velocidade máxima ou só enquanto pressionado (`scroll_lock_toggle`).
- **Caps Lock**: `-capslock=off` inicia com o Caps Lock do Apple desligado.

## Discos

- **Acesso acelerado ao disquete (todos os drives)** (marcado por padrão): com ele, a emulação corre sem limite enquanto o motor do Disk II está ligado. Alguns programas só funcionam com ele desmarcado.
- Pastas de imagens de disco e de disco rígido (`disk_dir`, `hdv_dir`).
- **CiderPress**: caminho do programa para o menu do drive do AppleWin (não usado aqui).
- Opções de novos discos ProDOS: quais arquivos são copiados (`BITSY.BOOT`, `BITSY.BYE`, `BASIC.SYSTEM`, `PRODOS`).
- `-no-disk2-stepper-defer`: executa de imediato o movimento do braço do drive, em vez de adiá-lo como o AppleWin.
- `-s7-empty-on-exit`: esvazia o slot 7 ao sair.

## Avançado

- **Nome do arquivo de save-state** e **salvar o estado ao sair**. Veja "Save-states".
- **Clone**: o tipo de clone: Pravets 82, 8M, 8A, TK3000 //e, Base64A. Para o Pravets 8A e o TK3000 há também o layout do teclado (`Auto`, `Latino`, `Cirílico`).
- **ROM F8 sem autostart do The Freeze** (somente ][ e ][+): substitui a ROM de 2K em $F800 por uma versão hacker, sem autostart.
- **ROMs alternativas**: `-rom arquivo` (ROM completa), `-f8rom arquivo` (apenas $F800) e `-videorom arquivo` (ROM de vídeo). Estas ROMs ainda não entram no save-state (como no AppleWin). A seção "Usar ROMs próprias" explica o conjunto completo, inclusive a tabela `[roms]` do `settings.toml`.
- **Padrão de memória ao ligar**: `-memclear 0` a `7`.
- **Setor de boot**: `-bootsector arquivo`.
- **Porta de jogos**: o dongle de proteção (nenhum, SpeedStar, CodeWriter, Robocom 500/1000/1500 ou Hayden).
- **Relógio No-Slot**: ligado por padrão (`-no-nsc` remove).
- **Medir desempenho**: botão da página Avançado, como no AppleWin. Mede por cerca de 7 segundos, numa Máquina própria (a sessão em andamento não é tocada), os quadros por segundo de vídeo em texto e em hires, a velocidade pura da CPU com e sem atualização de vídeo e os quadros por segundo "realistas", e mostra o resultado numa janela. O comando `BENCHMARK` do depurador continua existindo.
- **Importar do AppleWin...**: botão da página Avançado. Lê um `.reg` exportado do registro do Windows ou um `.ini` do AppleWin para dentro do formulário; **OK** ou **Aplicar** aplicam (com o aviso de reinício se o hardware mudou).
- **Reiniciar tudo**: o botão **Restaurar tudo ao padrão**, na página Configuração, pede confirmação e põe os padrões no formulário; **OK** ou **Aplicar** aplicam. Apagar o arquivo `settings.toml` também volta aos padrões.

## Usar ROMs próprias

O programa traz ROMs embutidas e funciona sem nenhum arquivo extra. Se você tem a sua própria ROM (uma revisão diferente, uma ROM modificada ou um clone), pode usá-la no lugar da embutida. O programa não distribui nem baixa ROMs: você fornece o arquivo.

Há três maneiras, da mais forte para a mais fraca. Quando mais de uma vale para a mesma ROM, vence a primeira:

1. A linha de comando: `-rom`, `-f8rom` e `-videorom` (veja "Linha de comando").
2. As chaves `custom_rom`, `custom_f8_rom` e `video_rom` da seção `[machine]` do `settings.toml`, que são o que a aba Avançado e a linha de comando preenchem.
3. A seção opcional `[roms]` do `settings.toml`, com uma ROM de sistema por Modelo.

Exemplo de `settings.toml`:

```
[roms]
apple2e_enhanced = "/home/eu/roms/minha-iie.rom"
apple2_plus = "/home/eu/roms/minha-iiplus.rom"
f8 = "/home/eu/roms/f8.rom"
video = "/home/eu/roms/video.rom"
```

Se a seção `[roms]` não existe, tudo continua como antes.

### Chaves de `[roms]` e tamanhos aceitos

| Chave | ROM | Tamanho |
|---|---|---|
| `apple2` | Sistema do Apple ][ | 12288 bytes (12K) |
| `apple2_plus` | Sistema do Apple ][+ | 12288 bytes (12K) |
| `apple2_jplus` | Sistema do ][ J-Plus | 12288 bytes (12K) |
| `apple2e` | Sistema do Apple //e | 16384 bytes (16K) |
| `apple2e_enhanced` | Sistema do //e Enhanced | 16384 bytes (16K) |
| `pravets82` | Sistema do Pravets 82 | 12288 bytes (12K) |
| `pravets8m` | Sistema do Pravets 8M | 12288 bytes (12K) |
| `pravets8a` | Sistema do Pravets 8A | 16384 bytes (16K) |
| `tk3000e` | Sistema do TK3000 //e | 16384 bytes (16K) |
| `base64a` | Sistema do Base64A | 49152 bytes (48K) |
| `f8` | 2K em $F800 a $FFFF (como `-f8rom`) | 2048 bytes (2K) ou mais; usa os primeiros 2K |
| `video` | Gerador de caracteres (como `-videorom`) | 2K, 4K, 8K ou 16K |

Só a ROM do Modelo escolhido é lida; as demais chaves ficam guardadas. Uma ROM de 16K para o //e contém os 4K internos de $C000 seguidos dos 12K de $D000; uma de 12K cobre apenas $D000 a $FFFF. O `-rom` da linha de comando vale para qualquer Modelo, como no AppleWin, e vence a tabela `[roms]`. O AppleWin não permite trocar as ROMs das cartas de slot (Disk II, SSC, impressora, disco rígido, mouse), então este programa também não.

### Validação

Ao iniciar, o programa confere cada ROM do usuário. Se o arquivo não existe, não é um arquivo comum, não pode ser lido ou tem um tamanho que a regra aceita, a Máquina **inicia mesmo assim com a ROM embutida**, como faz o AppleWin ("Failed to read custom rom"). O motivo aparece como mensagem na janela e no log, por exemplo:

```
custom system ROM /home/eu/roms/minha-iie.rom: 100 bytes, expected at least 12288 (12K); using the embedded ROM
```

O relatório de ROMs (veja abaixo) marca essa ROM como `embedded ... (fallback: motivo)`.

Os tamanhos seguem as rotinas de leitura do AppleWin, que são tolerantes:

- `custom_rom` (no `settings.toml`): um arquivo de exatamente 16K vale como 4K de $C000 mais 12K de $D000; qualquer outro arquivo fornece os primeiros 12K e só falha se tiver menos de 12K. Um arquivo de 20K, por exemplo, é aceito e só os primeiros 12K são usados. Na linha de comando a regra é mais estrita, como no AppleWin: `-rom` exige exatamente 12K ou 16K, `-f8rom` exatamente 2K, e um erro encerra o programa antes da janela (veja "Linha de comando").
- `-f8rom` (e a chave `f8`): lê os primeiros 2K; falha se o arquivo tiver menos.
- `-videorom` (e a chave `video`): exatamente 2K, 4K, 8K ou 16K (com 16K vale a metade de cima, 8K).
- Chaves de Modelo de `[roms]`: tamanho exato da tabela acima. Isso é uma extensão deste programa; o AppleWin não tem essa tabela.

Na janela de configuração a regra é mais rígida, porque é validação na entrada: um arquivo que cairia na ROM embutida aparece como problema e bloqueia OK/Aplicar.

### Escolher o arquivo na janela de configuração

Na aba Avançado, em "ROMs personalizadas", cada ROM tem um campo de texto, o botão Procurar... para escolher o arquivo e o botão Limpar para voltar à ROM embutida. A linha "ROM de sistema deste modelo" edita a chave `[roms]` do Modelo selecionado; "ROM de sistema" edita o `-rom` geral. Trocar uma ROM reinicia a Máquina.

### Saber quais ROMs estão em uso

Na inicialização o programa escreve no log (saída de erro) uma linha por ROM, com a origem (embutida ou arquivo), o tamanho e o SHA-256:

```
rom: system ROM: file /home/eu/roms/minha-iie.rom, 16384 bytes, sha256=...
rom: video ROM: embedded Apple2e_Enhanced_Video.rom, 4096 bytes, sha256=...
```

O mesmo relatório (ROM de sistema, F8, vídeo e firmware das cartas de slot) está disponível para o manifesto de conformidade. Sem nenhum override, os SHA-256 são os das ROMs embutidas.

## Velocidade máxima

Veja "Teclado e atalhos". Em resumo: Scroll Lock alterna a velocidade máxima; o acesso a disco acelera sozinho com o acesso acelerado ao disquete; o comando `GG` do depurador executa em velocidade máxima. Nesse modo o som é silenciado, o vídeo é atualizado uma vez por Quadro do relógio real e um núcleo do processador fica em 100%.
