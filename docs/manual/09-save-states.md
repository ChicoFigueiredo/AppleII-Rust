# Save-states

Um save-state guarda o estado completo da Máquina num arquivo, a qualquer momento. Serve para continuar uma sessão depois, ou para jogos que não têm opção de salvar.

## Como usar

- **F11**, ou o botão **Salvar** da barra, salva o estado.
- **F12**, ou o botão **Carregar**, carrega o estado. Ctrl+F12 também.
- Um arquivo de save-state arrastado para a janela, ou passado com `-load-state arquivo`, também é carregado.
- A configuração tem o nome do arquivo de estado atual (`savestate_filename`) e a opção de salvar o estado ao sair (`save_state_on_exit`).

Antes de salvar, as trilhas de disco modificadas são gravadas na imagem.

## O que é guardado

O estado inclui o Modelo, a memória principal e a AUX (80 colunas, Extended 80 colunas, RamWorks III), a Language Card do slot 0 ou do //e, a Saturn 128K, os soft switches, o teclado, o alto-falante, a porta de jogos, o escalonador de eventos e as Cartas dos slots (Disk II mesmo durante uma leitura ou escrita, disco rígido, Mockingboard e Phasor, SAM, mouse, Z80 SoftCard, impressora, SSC, No-Slot Clock, Uthernet e Uthernet II, 4Play, SNES MAX, VidHD e o dongle do conector de jogos; e também a PCPI Appli-Card, The Mill e a ALF AD8088, com a CPU e a memória de cada uma).

Ainda não entram: a ROM F8 do Freeze, a ROM F8 alternativa, a ROM alternativa e a ROM de vídeo alternativa. As ROMs das Cartas com processador próprio também não: vale a da configuração atual.

## Exemplo: guardar um programa BASIC

Digite o programa, aperte **F11** e aceite o nome sugerido. Mais tarde, mesmo depois de reiniciar o Apple II ou o emulador, aperte **F12** e escolha o arquivo: a Máquina volta ao ponto salvo, com o programa (`LIST`), as variáveis e o que estava na tela, sem precisar gravar nada em disco.

## Nome e extensão do arquivo

Ao salvar, o nome sugerido é sempre um nome novo com a data e a hora locais: `Save-State-AppleRust-yyyymmdd-hhmmss.star`. O diálogo abre na pasta do último estado salvo ou carregado.

| Nome digitado | Arquivo gravado |
|---|---|
| `nome.star` ou `nome.aws.yaml` | igual |
| `nome` (sem extensão) | `nome.star` |
| `nome.aws` ou `nome.yaml` | `nome.aws.yaml` |
| outra terminação (`nome.dsk`) | `nome.dsk.star` |

Se o programa mudar o nome digitado e o resultado já existir, ele pergunta antes de substituir.

`.star` e `.aws.yaml` têm o mesmo conteúdo; só o nome muda. Para abrir um `.star` no AppleWin, renomeie para `.aws.yaml`.

## Salvar estado ao sair

A opção **Salvar o estado ao sair** grava e reabre sozinha o **arquivo de estado atual**, que por padrão é `SaveState.aws.yaml` no diretório atual, ou o nome da imagem de disco rígido ou disquete inserida, no diretório dela.

- Um arquivo `.star` salvo ou carregado (pelo diálogo, por `-load-state` ou arrastado) **não** vira o arquivo atual: é um ponto de retomada que o programa não sobrescreve sozinho. Ao sair, o estado vai para o arquivo atual, e é ele que reabre.
- Um arquivo `.aws.yaml` escolhido no diálogo ou passado em `-load-state` passa a ser o atual, como no AppleWin.
- Para que um `.star` seja o arquivo atual, informe-o no campo **Arquivo:** das configurações (página **Avançado**). Com um disco inserido, isso só vale se o arquivo estiver na mesma pasta do disco.

## Confirmação e erros

Depois de salvar ou carregar, um aviso sobre a tela mostra o nome do arquivo (a linha de status mostra o caminho completo). Se falhar, o aviso mostra a causa; um arquivo corrompido é recusado e a sessão continua como estava. Um `.star` cortado no meio (sem a linha final `...`) também é recusado; um `.aws.yaml` truncado pode ser aceito em parte.

## Formatos

**Formato YAML do AppleWin (`.aws.yaml`).** O módulo `apple2-savestate` lê e grava o mesmo documento YAML legível do AppleWin (`File_hdr` versão 2, unidades `Apple2`, `Auxiliary Slot`, `Slots`, `Game I/O Connector` e `Miscellaneous`), com os mesmos nomes de chaves e versões de unidade. O AppleWin guarda o nome e o caminho absoluto de cada imagem de disco, o que permite mover o arquivo e redistribuí-lo.

Para o resultado ser exato, o gravador acrescenta ao documento um bloco extra, `AppleII-Rust Extension`, que o AppleWin ignora e que este programa usa para continuar do ponto exato (por exemplo a fila de eventos). Um arquivo vindo do AppleWin não tem esse bloco: é reconstruído só com o que o AppleWin guarda, tão fielmente quanto o próprio AppleWin consegue. Cartas que o AppleWin não mapeia ficam só no bloco extra, e o AppleWin carrega o arquivo sem elas, em vez de rejeitá-lo.

O formato antigo `.aws` (versão 1) não é aceito, como no AppleWin atual. Para convertê-lo, abra-o no AppleWin 1.27.13 e salve de novo.

**No programa.** As imagens de disco citadas num estado são procuradas no diretório do arquivo, no diretório atual e no diretório de discos configurado.

## Uthernet II

Depois de carregar um save-state, os sockets TCP e UDP do Uthernet II ficam fechados.
