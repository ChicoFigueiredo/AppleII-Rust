# Depurador

O depurador é um porte do depurador do AppleWin (`Debugger/*.cpp`): console de comandos, avaliador de expressões, disassembler, mini-assembler, tabelas de símbolos, breakpoints, observações (watches) e janelas de memória. O núcleo é independente de interface (`apple2-debugger`); o frontend desenha a tela como uma grade de texto de 80x48 caracteres no lugar da tela do Apple.

## Entrando e saindo

- **F7** (botão Depurar) entra no depurador e **F7** de novo sai. Se houver breakpoints, o programa sai em modo de "passo a passo" (`stepping`): a tela, o teclado e o mouse voltam para o Apple II, a tecla **Depurar** continua acesa, e o depurador reaparece quando um breakpoint para a máquina.
- Dentro do depurador, o teclado vai para o console. A emulação fica parada.
- **Ctrl+F11** executa uma instrução.
- Outras formas de sair, que continuam em modo passo a passo:

| Comando | Velocidade | Vídeo | Som |
|---|---|---|---|
| `G` | normal (mais rápido só com o disco ativo) | preciso | preciso |
| `GG` | sempre máxima | periódico | mudo |

- Para voltar ao depurador estando em passo a passo, use F7.
- O comando `VERSION` mostra as versões do emulador e do depurador; inclua-as ao relatar um erro.

## Teclas do console

| Tecla | Efeito |
|---|---|
| Caracteres | Digitam no console |
| Enter | Executa o comando; com a linha vazia, alterna o console em tela cheia (como Ctrl+~) |
| Backspace, Delete | Apagam o último caractere |
| Esc | Limpa a linha de entrada |
| Seta para cima e para baixo, roda do mouse | Com a linha vazia, movem o cursor do disassembler (com Shift, de um em um byte) |
| Seta para a direita | Vai ao alvo da instrução; com Shift ou Alt, volta ao PC; com Ctrl, põe o PC no cursor |
| Seta para a esquerda | Vai ao endereço de retorno da pilha |
| Ctrl+seta para baixo | Com a linha vazia, executa até o cursor |
| Tab | Com a linha vazia, leva o cursor ao PC; Ctrl+Tab troca de janela |
| Espaço, Ctrl+Espaço, Shift+Espaço | Com a linha vazia: um passo, passo por cima da sub-rotina, sair da sub-rotina |
| Page Up, Page Down | Com a linha vazia, avançam uma página no disassembler; com texto na linha, rolam o console |
| Home, End | Com a linha vazia, vão a $0000 e a $8000 |
| Ctrl+0 a Ctrl+9 | Vai ao bookmark; com Shift, grava o bookmark no cursor |

Com o console em tela cheia, as setas para cima e para baixo, Page Up, Page Down, Home e End rolam a saída. Não há como repetir um comando anterior pelo teclado. Os comandos `T`, `P`, `RTS`, `.`, `=`, `RET` e outros fazem o mesmo que os atalhos.

## Disposição da tela

A grade tem 80 colunas por 48 linhas. À esquerda fica o código desmontado (ou uma janela de dados); na primeira coluna de informações, os registradores, a pilha, os alvos, os ponteiros da página zero e os soft switches; na segunda, os breakpoints, as observações (watches), o scanner de vídeo e dois dumps de memória; embaixo, o console. Os comandos `WIN`, `CODE` (código), `DATA` (dados) e `CONSOLE` (console em tela cheia) escolhem o que aparece; `CODE2` e `DATA2` dividem a janela. `CODE1`, `DATA1`, `SOURCE1` e `SOURCE2` são aceitos, mas não mudam nada.

**Soft switches.** Uma coluna resume o vídeo e a MMU. Os cinco primeiros mostram `$C050` (GR/TEXT), `$C052` (FULL/MIX), `$C054` (PAGE 1/2), `$C056` (LO/HIRES) e `$C05E` (DHGR/HGR), em vídeo inverso para o ativo. Os seguintes mostram `$C000` (80STORE), `$C002-$C005` (leitura e escrita de memória principal ou AUX), `$C00C` (80COL), `$C00E` (ALTCHARSET) e a página zero e a pilha principais ou AUX. Os últimos mostram a Language Card: o banco (2 ou 1; com `r`NN, o banco RamWorks ativo) e se a leitura (LCR) e a escrita (LCW) vão para a RAM ou a ROM.

## Expressões e números

Os valores são hexadecimais. O avaliador aceita registradores (`A`, `X`, `Y`, `PC`, `S`, `P`), símbolos, `$` (não lê o que vem depois como registrador), `#` (valor literal), `( )` para a palavra guardada num endereço, `@` para o resultado de uma busca (`@1` é o primeiro) e os operadores `+ - * // % & | ^ !` (`//` divide, `!` inverte os bits), sempre avaliados da esquerda para a direita, sem precedência. Faixas usam `,` (endereço e tamanho) e `:` (início e fim). O comando `CALC` mostra o resultado de uma expressão.

## Execução

| Comando | Efeito |
|---|---|
| `G [endereço] [skip,len]`, `GG` | Continua a execução até PC = endereço. Se o PC sair da faixa informada, volta ao depurador |
| `T` | Executa uma instrução (entra em sub-rotinas) |
| `P` | Executa uma instrução passando por cima de sub-rotinas |
| `RTS` | Executa até o retorno da sub-rotina atual |
| `TL` | Como `T` |
| `TF [arquivo]` | Começa a gravar o rastreamento em arquivo (`Trace.txt`); repita para parar |
| `R registrador valor` | Altera um registrador |
| `JSR endereço` | Chama uma sub-rotina |
| `NOP` | Troca a instrução atual por NOP |
| `IN $C0xx`, `OUT $C0xx valor` | Lê e escreve portas de I/O |
| `KEY` | Envia uma tecla ao Apple |
| `CYCLES abs\|rel\|part`, `RCC` | Modo do contador de ciclos e zerar a contagem parcial |
| `LBR`, `PROFILE`, `BENCHMARK` | Último desvio, perfil e benchmark |
| `DISK` | Consulta e controla os drives do Disk II (`INFO`, `SLOT`, `EJECT`, `PROTECT`) |

Exemplo: `R PC FA62` põe o contador de programa em $FA62; `G C600 D000,3000` roda em passo a passo até PC = $C600 ou até o PC sair da faixa $D000-$FFFF.

## Voltar no tempo

Enquanto o depurador está em uso, o programa grava o que a Máquina faz e você pode voltar. Os comandos são **extensões do AppleII-Rust** (o AppleWin não os tem): `STEPBACK [n]` e `REWIND [n]` voltam `n` instruções (1 se omitido) e `REPLAY` reexecuta até o ponto mais novo. Por exemplo, `BPMW 400`, `G` e, quando parar, `REWIND 100` (256 instruções: os números são hexadecimais). O alcance é "desde que você abriu o depurador". Detalhes e limites no [capítulo 16](16-depuracao-temporal.md).

## Disassembler e mini-assembler

`U endereço` desmonta. `A [endereço]` entra no mini-assembler; as linhas seguintes são instruções. `Z` e `X` marcam bytes como dados ou código (`B` lista os intervalos de dados). `DB`, `DW`, `ASC`, `DF` e `DA` definem dados (bytes, palavras, texto, números de ponto flutuante do Applesoft, endereços). O assembler conhece o conjunto 65C02 quando a CPU é um 65C02.

## Breakpoints

Os breakpoints podem ser desativados e reativados sem perder a definição.

| Comando | Efeito |
|---|---|
| `BPX endereço[,len]` (ou `BP`) | Para quando o PC está na faixa |
| `BPR registrador [op] valor` | Para quando um registrador satisfaz a comparação |
| `BPA endereço[,len]` | Breakpoint "inteligente": em `$C0xx`, de I/O; fora dali, de PC e de memória |
| `BPM endereço[,len]` | Para em qualquer acesso (leitura ou escrita) à memória, da CPU ou do DMA do disco rígido |
| `BPMR`, `BPMW` | Apenas leituras, apenas escritas |
| `BPIO $C0xx` | Acesso a um endereço de I/O |
| `BPV linha[,len]` | Posição vertical do scanner de vídeo (desativa-se ao acertar) |
| `BPD #`, `BPE #`, `BPC #` | Desativa, ativa, remove (`BPC *` remove todos) |
| `BPL` | Lista |
| `BPSAVE`, `BPCHANGE` | Salva e altera (`BPEDIT` é aceito, sem efeito) |
| `BRK [0\|1\|2\|3\|all] [on\|off]` | Para em BRK ou opcodes inválidos |
| `BRKOP opcode` | Para num opcode |
| `BRKINT [on\|off]` | Para logo depois de uma interrupção |

No DMA do disco rígido, a leitura de um bloco grava na memória (`BPM` e `BPMW`) e a gravação de um bloco lê da memória (`BPM` e `BPMR`). Só os breakpoints com `=` (um endereço ou uma faixa) valem. A parada vem depois da instrução que disparou a transferência, com uma linha por trecho atingido, dividido por página de 256 bytes (até três por bloco): `HDD DMA to memory $2000-20FF` ou `HDD DMA from memory ...`. Se o trecho atingido for o último, o disco não fica ocupado depois da transferência, como no AppleWin. Uma transferência que caia em I/O (ou, na leitura, em ROM) para sempre que o depurador está acompanhando a execução, mesmo sem breakpoint naquele endereço: `HDD DMA to I/O memory or ROM at $C000` ou `HDD DMA from I/O memory at $C000`.

Operadores de comparação: `=` (igual), `!` (diferente), `<`, `>`, `<=` e `>=`. Registradores: `A`, `X`, `Y`, `PC`, `S` e `P`.

Endereços aceitam prefixos separados por `/` (a ordem não importa e as letras podem ser maiúsculas ou minúsculas): `s<n>` para o slot de uma Saturn, um número para o banco RamWorks (00 é o principal) ou o banco de 16K da Saturn, `l1` ou `l2` para o banco de 4K da Language Card e `rom` para a ROM.

```
BPX < FA62
BPR A ! 0
BPV A0
BRK ALL ON
BPM E000,2000
BP 00/L1/D000
BP ROM/FF58
BPMW 01/D000,1000
BPM S3/7/L1/D800
```

## Memória

| Comando | Efeito |
|---|---|
| `MD1`, `MD2` (ou `D`) | Dump hexadecimal nas áreas de memória 1 e 2 |
| `MA1`, `MA2` | Texto ASCII |
| `MT1`, `MT2` | Texto Apple |
| `MEB endereço valor...` | Escreve bytes |
| `MEW endereço valor...` | Escreve palavras |
| `M destino origem,tamanho` | Move memória |
| `MC destino origem,tamanho` | Compara duas regiões |
| `F endereço,tamanho valor` | Preenche memória |
| `S`, `SH` | Procura texto ou valores hexadecimais; `@` mostra os resultados |
| `BLOAD`, `BSAVE` | Carrega e grava uma região em arquivo |
| `ME` | Editor de memória: não implementado, como no AppleWin |
| `TSAVE` | Grava o texto da tela do Apple em arquivo |

Os arquivos são lidos e gravados no diretório do depurador (`PWD` mostra, `CD` muda).

## Observações e página zero

`WA` adiciona uma observação (watch), `WC` remove, `WD` e `WE` desativam e ativam, `WL` lista, `WSAVE` salva. `ZPA`, `ZPC`, `ZPD`, `ZPE`, `ZPL`, `ZPSAVE` e `ZP0` a `ZP7` fazem o mesmo para ponteiros de página zero.

## Símbolos

Um símbolo é um nome ligado a um endereço. O depurador lê tabelas de símbolos em arquivos de texto, uma linha por símbolo no formato `ENDEREÇO NOME` ou, como no assembler ACME, `NOME = $ENDEREÇO`, com `;` para comentários. São nove tabelas independentes, cada uma ativável à parte:

| Tabela | Arquivo |
|---|---|
| MAIN | `APPLE2E.SYM` |
| BASIC | `A2_BASIC.SYM` |
| ASM | `A2_ASM.SYM` |
| User1, User2 | `A2_USER1.SYM`, `A2_USER2.SYM` |
| Src1, Src2 | `A2_SRC1.SYM`, `A2_SRC2.SYM` |
| DOS33 | `A2_DOS33.SYM2` |
| PRODOS | `A2_PRODOS.SYM` |

As tabelas MAIN, BASIC e DOS33 vêm embutidas no programa. Na partida só são carregadas MAIN, BASIC, DOS33 e User1.

| Comando | Efeito |
|---|---|
| `SYM` | Quantidade de símbolos nas tabelas |
| `SYM símbolo` ou `SYM endereço` | Procura nas tabelas |
| `SYM nome = endereço` | Define ou altera um símbolo da tabela do usuário |
| `SYMMAIN`, `SYMBASIC`, `SYMASM`, `SYMUSER`, `SYMUSER2`, `SYMSRC`, `SYMSRC2`, `SYMDOS33`, `SYMPRODOS` | Procura numa tabela; `LOAD` recarrega, `SAVE` grava e `CLEAR` esvazia |
| `SYMINFO`, `SYMLIST` | Resumo e procura em várias tabelas |

## Bookmarks

`BMA` adiciona ou atualiza um bookmark (endereço marcado), `BMC` remove, `BML` lista, `BMG` leva o cursor a um bookmark, `BMSAVE` salva.

## Janelas de vídeo

`TEXT`, `TEXT1`, `TEXT2`, `TEXT80`, `TEXT81`, `TEXT82`, `GR`, `GR1`, `GR2`, `DGR`, `DGR1`, `DGR2`, `HGR`, `HGR0` a `HGR8`, `DHGR`, `DHGR1`, `DHGR2` e `SHR` mostram a memória como cada modo de vídeo (a barra invertida `\` mostra a saída do Apple até pressionar uma tecla). `VIDEOINFO` configura a informação do scanner de vídeo.

## Cores e configuração

`COLOR`, `MONO`, `BW`, `HCOLOR`, `FONT`, `DISASM`, `NTSC`, `SAVE` e `LOAD` mostram, alteram, salvam e carregam as cores e as opções de exibição do depurador. `ECHO`, `PRINT`, `PRINTF`, `LOG`, `RUN arquivo` (executa um script de comandos), `STARTUP` (recarrega os símbolos da partida) e `SOURCE` (lê uma listagem de assembly) completam o conjunto; `SYNC` é aceito, sem efeito, e `FONT` não se aplica. Na partida, o depurador executa o `DebuggerAutoRun.txt` do seu diretório; a opção de linha de comando `-debugger-auto-run arquivo` executa outro script no lugar dele.

## Ajuda interna

`?` lista todos os comandos. `HELP comando`, ou simplesmente digitar o comando sem argumentos, mostra o modo de uso. Os nomes e a ajuda de cada comando vêm da tabela do AppleWin (`Debugger_Commands.cpp`).
