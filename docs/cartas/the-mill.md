# Carta Stellation Two The Mill (6809)

Resumo para emular a placa no Apple II. Fontes, todas em `target/conformance-cache/cpu-cards/mill/`:

- **MP** = `Mill_Card_Manual.pdf` (17 págs., digitalizado; lido por OCR e pela imagem).
- **OS9** = `mill-os9.pdf` (19 págs., digitalizado e girado 90°; lido por OCR após girar).
- **MAME** = `a2themill.cpp` (BSD-3-Clause, R. Belmont).
- **ASM09** = `asm09.pdf` (20 págs., digitalizado; só as págs. 1–2 foram lidas).

"p." = número da página do PDF, não o número impresso. Quando o OCR ficou duvidoso, está marcado.

## 1. Registrador de controle ($C0nX)

`n` = slot + 8. É um latch endereçável 74LS259 (esquema, MP p. 14): só **A0–A2** são decodificados, então `$C0n8`–`$C0nF` espelham `$C0n0`–`$C0n7`, e todos os bits nascem em **0** no reset do Apple. Só o **D7** do dado escrito conta (`$80` liga, `$00` desliga).

| X | Escrita: D7 = 1 | Escrita: D7 = 0 | Leitura do mesmo bit |
|---|---|---|---|
| 0 | **Puxa** IRQ ao 6502 | Solta (estado do reset) | o latch |
| 1 | Libera HALT | HALT do 6809 | o latch |
| 2 | Libera RESET | RESET (e HALT) do 6809 | o latch |
| 3 | Solta NMI | Puxa NMI | o latch |
| 4 | Solta FIRQ | Puxa FIRQ | o latch |
| 5 | Solta IRQ | Puxa IRQ | o latch |
| 6 | Habilita o soquete de ROM | Desabilita | pino **BS** |
| 7 | Endereços retos (A15 sem inversão) | A15 invertido | pino **BA** |

Ler qualquer um dos 16 endereços devolve o mesmo byte. HALT do 6809 é o E lógico dos bits 1 e 2, então ele só roda com os dois em 1. Parado, BA = BS = 1 (o status do reset é `$C0`); rodando, 0 e 0; em `SYNC`, BA = 1 e BS = 0.

O sentido da IRQ ao 6502 (bit 0 em 1 interrompe) está na correção à mão do MP p. 3 e no esquema: a saída passa por um XNOR 74LS266 com a outra entrada em terra.

## 2. Como ligar, parar e reiniciar o 6809

Sequência do exemplo do manual (MP p. 7): `$00` em X=1, X=2 e X=6 (para, reseta, sem ROM); `$80` em X=3, 4 e 5 (linhas soltas); `$80` em X=1 e depois X=2. O vetor de reset é buscado quando o 6809 sai do reset.

## 3. Interrupções e acesso do 6809 ao registrador

6502 e 6809 escrevem no mesmo registrador: o 6809 alcança o `$C0nX` pelo mapa de memória. O OS-9 do disco faz isso: o 6502 escreve `$00` em X=5 (IRQ ao 6809) e o 6809 escreve `$80` em `$C0A5` para soltar a linha.

## 4. Os dois processadores e o tempo

O 6809E roda com o clock do Apple (um Ciclo por Ciclo). Na placa real os buffers de endereço só são habilitados por VMA: o 6502 anda **apenas nos ciclos mortos do 6809**, a cerca de 20% da velocidade (MP p. 5). Pelo mesmo motivo os ciclos mortos em `$FFFF` não chegam ao barramento do Apple; a emulação só deixa passar o `$FFFF` que segue um `$FFFE` (busca do vetor de reset). Os demais ciclos mortos (leituras do PC) são leituras reais.

## 5. Mapas de memória

O XNOR do bit 7 fica entre o A15 do 6809 e os buffers de endereço, ou seja, antes da placa-filha do OS-9.

**Original, bit 7 = 0 (reset; MP p. 4, Figura 1)**: Apple = 6809 XOR `$8000`. O vetor de reset do 6809 (`$FFFE`) cai em `$7FFE` do Apple.

**Original, bit 7 = 1**: endereços iguais. Com o bit 6 = 1, a ROM da placa cobre `$F000`–`$FFFF` (2732) ou é vista em `$F800`–`$FFFF` (2716), só pelo 6809 (MP p. 3).

**OS-9 (placa-filha; tabela do MAME, BSD-3-Clause, R. Belmont)**, com o bit 7 = 1, que é o que o carregador do disco usa:

| 6809 | 6502 |
|---|---|
| `$0000`–`$7FFF` | `$1000`–`$8FFF` |
| `$8000`–`$AFFF` | `$D000`–`$FFFF` |
| `$B000`–`$BFFF` | `$C000`–`$CFFF` |
| `$C000`–`$CFFF` | `$0000`–`$0FFF` |
| `$D000`–`$FFFF` | `$9000`–`$BFFF` |

## 6. Soquete de ROM

- Compatível com 2716 ou 2732, chip U11 (MP p. 10; OCR duvidoso).
- Só o 6809 lê; o 6502 não (MP p. 3).
- Ativado pelo bit 6 do controle (MP p. 3).
- Entalhe do chip virado para o topo da placa (MP p. 10).
- O MAME não tem ROM dentro; avisa que, sem ROM, o 6809 não roda (`printf` em `X=6`).

## 7. Slot recomendado

- O manual não indica slot recomendado.
- O disco ProDOS "Stellation The Mill Disk.po" pede slot 2 (cabeçalho de `a2themill.cpp`; o programa fixa `SN = 2`).
- OS-9: a placa pode ir em qualquer slot **exceto o 0** (OS9 p. 3 e p. 5). A controladora de disco do DOS deve ficar no **slot 6** (OS9 p. 5, passo 5).
- O 80 colunas (VIDEX) usa slot 2 ou 3, com `TMODE TYPE=2` ou `TYPE=3` (OS9 p. 11).

## 8. Subir o OS-9: passo a passo e discos

1. Trocar chips da placa (OS9 p. 3): o chip #1 (74LS14) sai e entra um 74LS04; o chip #2 (74LS367) é retirado; a placa-filha entra no soquete do canto inferior direito, presa com fita de montagem.
2. Chave da placa-filha: puxada para você = Pascal/Assembler (DOS); empurrada para trás = modo OS-9 (OS9 p. 3). É a mesma função do DIP "OS-9" do MAME.
3. Com o Apple desligado, instalar a placa em slot ≠ 0 e a controladora de disco no slot 6 (OS9 p. 5).
4. No DOS 3.3, copiar o disco de sistema com `COPYA` para um disco novo; etiquetar "OS/9 System Disk" (OS9 p. 5, passos 1–2).
5. Ligar com o disco do sistema no drive 1. Aparece "OS/9 BOOT V1"; depois "48K" ou "64K" (OS9 p. 5, passo 7).
6. Após o STARTUP, aparece o prompt `OS9:` (SHELL) (OS9 p. 5–6).
7. Disco de dados: preparar com `FORMATII` (não o FORMAT do OS-9), a partir de disco já iniciado no DOS 3.3 com INIT (OS9 p. 7).
8. Para o 80 colunas: `TMODE TYPE=2` ou `TYPE=3` (OS9 p. 11). Para ler teclas sem eco: `TMODE -ECHO` (OS9 p. 10).

**Discos da pasta**: `Stellation The Mill OS9.po` é o disco de sistema do OS-9 e sobe direto na emulação (ver Aceite); `MILL.do` é o disco da demonstração em ordem DOS; `MILLGOOD.DSK` é o Pascal Speedup Kit; `Stellation The Mill Excel Flex 9.po` é de outra placa.

## 9. Comandos básicos do OS-9 (OS9 p. 7–10, 14)

| Comando | Para que serve |
|---|---|
| `CHX /D0/CMDS` | Muda o diretório de programas (drive 0 = "D1" do DOS; OCR duvidoso) |
| `CHD /D0` | Muda o diretório de dados |
| `DIR`, `DIR E` | Lista o diretório (`E` = execução) |
| `LIST arquivo` | Mostra texto na tela (não usar em binário) |
| `LOAD nome` / `UNLINK nome` | Carrega um módulo na memória / tira |
| `MDIR E` | Mostra os módulos residentes |
| `PROCS`, `SETPR`, `SHOWTIME` | Processos, prioridade, relógio |
| `SETIME`, `DATE T` | Ajusta e mostra data e hora |
| `TMODE` | Muda teclas e modo da tela |
| `PRINTERR` | Mostra o texto do erro em vez do número |
| `LIST x >/P` | Envia à impressora (`/P`) |
| `DIR >/P&` | Imprime em segundo plano |
| `KILL n` | Para um processo |
| `RESET` (tecla) | Volta ao monitor do 6502 |

## 10. Programas de demonstração

- `Stellation The Mill Disk.po` (ProDOS): slot 2; digitar `-DEMO1` e Enter.
- OS-9: programa `DEMO` do VIDEX, em BASIC/09 (OS9 p. 11).
- Exemplo de teclado e vídeo em 6809 (MP p. 5–9).
- Montador ASM09 em BASIC (ASM09 p. 1): carrega `ASM09.BIN` no endereço 8192 e usa 4 bytes da página zero como caixa de correio (`$FA` e `$FC`). O OCR lê `SLOT=4` como padrão.

## Diferenças conhecidas da emulação

- **Velocidade do 6502.** Os dois processadores rodam em velocidade plena; na placa real o 6502 cai para cerca de 20% enquanto o 6809 roda (MP p. 5). Aceito nesta entrega (#120). Nenhum programa testado dependeu disso.
- **Perda de estado do 6502** por sequências do 6809 sem ciclos mortos (MP p. 5) não é emulada.
- **Instante dos acessos.** O 6809 roda depois de cada instrução do 6502; os acessos de uma fatia veem o mesmo Ciclo da Máquina.
- **ROM.** O soquete vem vazio (lê `$FF`); nenhuma ROM da placa é conhecida.

## Divergências do MAME (vale o manual e o esquema)

- O MAME inverte o sentido da IRQ ao 6502.
- O MAME trata `$C0nA` como escrita do status inteiro; no hardware é o bit 2. Esse atalho serviria ao disco "Excel Flex 9", que é de outra placa.
- O MAME começa com endereços retos; no reset o A15 é invertido.
- O MAME não mapeia a ROM.

## Aceite (sem janela, `crates/apple2-rust/tests/themill_aceite.rs`)

Apple II+ com Language Card e a Mill no slot 2.

- **DEMO1**: roda. O programa usa o vetor de IRQ do II+ (`$40FA`); no //e o vetor é outro e a demonstração não funciona.
- **OS-9** (mapa OS-9): sobe até `OS9:`; `MDIR`, `DIR`, `BUILD`, `LIST` e um programa em BASIC09 rodam.
- **Excel Flex 9**: não é desta placa. O carregador procura uma "EXCEL-9" (ESD): escreve 1 em `$C0nA` e exige 001 nos bits 0–2.
- **Pascal Speedup Kit** (`MILLGOOD.DSK`): não testado; o disco não traz `SYSTEM.APPLE` e precisa de um sistema Apple Pascal.
