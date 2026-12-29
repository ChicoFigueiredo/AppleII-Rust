# Carta Stellation Two The Mill (6809)

Resumo para emular a placa no Apple II. Fontes, todas em `target/conformance-cache/cpu-cards/mill/`:

- **MP** = `Mill_Card_Manual.pdf` (17 págs., digitalizado; lido por OCR e pela imagem).
- **OS9** = `mill-os9.pdf` (19 págs., digitalizado e girado 90°; lido por OCR após girar).
- **MAME** = `a2themill.cpp` (BSD-3-Clause, R. Belmont).
- **ASM09** = `asm09.pdf` (20 págs., digitalizado; só as págs. 1–2 foram lidas).

"p." = número da página do PDF, não o número impresso. Quando o OCR ficou duvidoso, está marcado.

## 1. Registrador de controle ($C0nX)

`n` = slot + 8. Slot 3 usa `$C0B0`–`$C0BF` (MP p. 3; ASM09 p. 1: `$C080 + slot×16`).

Ler qualquer um dos 16 endereços devolve o mesmo byte de status (MAME `read_c0nx`).

Escrever: o **bit 7 do dado** decide. Para ligar, use `$80`; para desligar, `$00` (MP p. 3, tabela).

| Offset | Bit 7 = 1 | Bit 7 = 0 | Bit de status |
|---|---|---|---|
| `X=0` | Puxa IRQ ao 6502 (MAME `lower_slot_irq`) | Solta IRQ ao 6502 | bit 0 |
| `X=1` | Só marca o status (MAME: "release reset") | Chama `reset()` do 6809 e limpa o bit | bit 1 |
| `X=2` | Reseta, libera HALT, habilita o 6809 | Segura HALT, desabilita | bit 2 (1 = parado) |
| `X=3` | Solta NMI | Puxa NMI ao 6809 | bit 3 (1 = solto) |
| `X=4` | Solta FIRQ | Puxa FIRQ ao 6809 | bit 4 (1 = solto) |
| `X=5` | Solta IRQ | Puxa IRQ ao 6809 | bit 5 (1 = solto) |
| `X=6` | Habilita soquete de ROM | Desabilita | bit 6 |
| `X=7` | Mapeamento normal (A15 sem inversão) | Inverte A15 (XOR `$8000`) | bit 7 |
| `X=8`, `9`, `B`–`F` | Sem efeito; MAME imprime aviso | igual | — |
| `X=A` | Grava o byte inteiro no status (MAME) | igual | todos |

MP p. 3 descreve o `X=0` como "IRQ to 6502 (low to interrupt)" e o `X=1` como HALT ("low to stop"). O MAME não segue exatamente isso (ver D3 e D4).

## 2. Como ligar, parar e reiniciar o 6809

- **Parar**: escrever `$00` em `X=2` segura HALT (MAME; MP p. 3 "HALT request").
- **Iniciar**: escrever `$80` em `X=2` faz o reset e libera o 6809. O exemplo do manual (MP p. 7, OCR) desliga a ROM (`X=6`), põe as linhas IRQ/FIRQ/NMI em "soltas" e só então libera o 6809. Confirmar a ordem na página 7.
- **Reiniciar**: a mesma sequência de `X=2` com bit 7 = 1.
- No MAME, ao ligar a placa, HALT e RESET ficam ativos e o status vira `$C0` ("OS9 loader relies on this"). O manual diz que, no reset, bits 6 e 7 ficam em zero (MP p. 4). Ver D2.

## 3. Interrupções nos dois sentidos

**6502 → 6809**: escrever em `X=2` (reset/halt), `X=3` (NMI), `X=4` (FIRQ) ou `X=5` (IRQ). Bit 7 = 0 puxa a linha; bit 7 = 1 solta.

**6809 → 6502**: a IRQ do 6502 é controlada pelo `X=0` (MP p. 3; MAME bit 0 do status). O manual não diz, no texto, como o 6809 acessa o registrador (ver lacunas).

Escrever em `X=A` muda só o byte de status no MAME; não mexe nas linhas.

## 4. Os dois processadores: quem para e quem continua

- **O 6502 continua enquanto o 6809 roda.** O 6809 usa os ciclos "mortos" (sem VMA) do 6502 (MP p. 5).
- **Tempo**: o 6502 precisa de acesso a cada 20 µs. Os ciclos mortos são de 1 µs, cerca de um a cada 5 µs. Com isso o 6502 roda a cerca de 20% da velocidade normal (MP p. 5).
- **Instruções sem VMA** podem fazer o 6502 perder o estado. O manual manda intercalar `TFR A,A` (MP p. 5).
- **Velocidade do 6809**: MP p. 2 diz "o dobro da velocidade normal do Apple". O MAME usa 1 MHz (`A2BUS_1M_CLOCK`, "as per print ads"). Ver D5.
- **Caixas de correio** (MP p. 5–9): dois bytes de uma posição cada (teclado e vídeo). Zero = vazio. No 6502 são `$7EFE` (teclado) e `$7EFF` (vídeo); no 6809, `$FEFE` e `$FEFF` (MP p. 8–9). O MP p. 9 avisa que o bit 15 dos endereços do 6809 é o oposto do Apple nesse exemplo.

## 5. Mapas de memória

**Mapa 1 — original, bit 7 = 1 (MP p. 4, Figura 1)**: endereços do 6809 iguais aos do Apple.

**Mapa 2 — bits 6 e 7 = 1 (MP p. 4, Figura 2)**: a ROM aparece só para o 6809, em `$F000`–`$FFFF` (2732) ou `$F800`–`$FFFF` (2716) (MP p. 3).

Com bit 7 = 0, os vetores de reset do 6809 caem na RAM do Apple, em `$7FF0`–`$7FFF` (MP p. 3).

**Mapa OS-9 (MAME, DIP "OS-9"; `dma_r`/`dma_w`)** — 6809 → 6502:

| 6809 | 6502 |
|---|---|
| `$0000`–`$7FFF` | `$1000`–`$8FFF` |
| `$8000`–`$AFFF` | `$D000`–`$FFFF` |
| `$B000`–`$BFFF` | `$C000`–`$CFFF` |
| `$C000`–`$CFFF` | `$0000`–`$0FFF` |
| `$D000`–`$FFFF` | `$9000`–`$BFFF` |

Confere com o comentário do cabeçalho do `a2themill.cpp`. O manual da placa não traz esse mapa; a placa OS-9 (OS9 p. 3–4) só descreve a troca de chips e a chave, sem tabela de endereços.

## 6. Soquete de ROM

- Compatível com 2716 ou 2732, chip U11 (MP p. 10; OCR duvidoso).
- Só o 6809 lê; o 6502 não (MP p. 3).
- Ativado pelo bit 6 do controle (MP p. 3).
- Entalhe do chip virado para o topo da placa (MP p. 10).
- O MAME não tem ROM dentro; avisa que, sem ROM, o 6809 não roda (`printf` em `X=6`).

## 7. Slot recomendado

- O manual não indica slot recomendado.
- O disco ProDOS "Stellation The Mill Disk.po" pede slot 2 (cabeçalho de `a2themill.cpp`; o disco não foi aberto).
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

**Discos da pasta** (só listados, não abertos): `MILLGOOD.DSK`, `MILL.do`, `Stellation The Mill Disk.po`, `Stellation The Mill OS9.po`, `Stellation The Mill Excel Flex 9.po`. Não conferi qual é o disco de sistema do OS-9 nem se algum deles é cópia do sistema do passo 4.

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

- `Stellation The Mill Disk.po` (ProDOS): slot 2; digitar `-DEMO1` e Enter (cabeçalho do MAME; disco não aberto).
- OS-9: programa `DEMO` do VIDEX, em BASIC/09 (OS9 p. 11).
- Exemplo de teclado e vídeo em 6809 (MP p. 5–9).
- Montador ASM09 em BASIC (ASM09 p. 1): carrega `ASM09.BIN` no endereço 8192 e usa 4 bytes da página zero como caixa de correio (`$FA` e `$FC`). O OCR lê `SLOT=4` como padrão.

## Divergências entre o manual e o MAME

- **D1 — bits 6 e 7 do status.** MP p. 3 lista bit 7 = BA e bit 6 = BS (só leitura). A mesma página, logo abaixo, diz que bit 6 = ROM e bit 7 = mapeamento. O MAME segue o texto.
- **D2 — status no reset.** MP p. 4: bits 6 e 7 zerados. MAME: `m_status = 0xC0`.
- **D3 — sentido da IRQ ao 6502.** MP p. 3: "low to interrupt". MAME: escrever bit 7 = 1 em `X=0` puxa a linha e marca o bit 0. Confirmar pelo circuito.
- **D4 — `X=1`.** MP p. 3: bit 1 = HALT. MAME: `X=1` com bit 7 = 0 só chama `reset()` e não mexe em HALT.
- **D5 — velocidade.** MP p. 2: "o dobro da velocidade" do Apple. MAME: 1 MHz.
- **D6 — ROM.** MP p. 3 dá `$F000`/`$F800`. MAME não mapeia a ROM.
- **D7 — mapa OS-9.** O manual do OS-9 não traz tabela de endereços. O único mapa disponível é o do MAME (comentário e código).

## Lacunas

- Mapa de endereços exato da placa OS-9, confirmado por fonte primária (só o MAME tem a tabela).
- Clock real do 6809 (manual diz "dobro"; MAME diz 1 MHz).
- Como o 6809 acessa o registrador `$C0nX` (o manual não detalha).
- Esquemas e pinos (MP p. 12–15) estão ilegíveis no OCR; não foram usados.
- Ordem exata do exemplo de reset (MP p. 7, OCR com erros).
- Slot recomendado pelo fabricante: não há.
- A lista de comandos do OS-9 veio de OCR de texto corrido; alguns nomes podem estar errados.
- `asm09.pdf` foi lido só nas págs. 1–2; o restante não foi resumido.
- Os discos `.po` e `.DSK` e o `Mill-6809.zip` não foram abertos.
