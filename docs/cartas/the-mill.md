# Carta Stellation Two The Mill (6809)

Resumo para quem vai emular a placa no Apple II. Fontes:

- **Manual**: `Mill_Card_Manual.pdf` (17 páginas, sem texto; lido por OCR e pela imagem da página).
- **OS-9**: `mill-os9.pdf` (19 páginas, também digitalizado e girado 90°).
- **MAME**: `a2themill.cpp` (BSD-3-Clause, R. Belmont).
- **asm09**: `asm09.pdf`, montador 6809 (ainda não resumido; ver lacunas).

Todas as fontes estão em `target/conformance-cache/cpu-cards/mill/`. "MP p. N" = página N do manual; "OS9 p. N" = página N do PDF do OS-9.

## 1. Registrador de controle ($C0nX)

`n` é o slot + 8 (slot 3 → `$C0B0`–`$C0BF`). Ler qualquer um dos 16 endereços devolve o mesmo byte de status. (MP p. 3; MAME `read_c0nx`.)

Escrita: bit 7 do dado decide. Para "ligar" usa-se `$80`; para "desligar", `$00` (MP p. 3, tabela).

| Offset | Escrita com bit 7 = 1 | Escrita com bit 7 = 0 | Bit de status | Obs. |
|---|---|---|---|---|
| `X=0` | Levanta IRQ ao 6502 (MAME: `lower_slot_irq`) | Solta IRQ ao 6502 | bit 0 | MP: "IRQ to 6502 (low to interrupt)" |
| `X=1` | Libera HALT ("release reset" no código) | Chama `reset()` do 6809 | bit 1 | Ver divergência D4 |
| `X=2` | Reseta e libera o 6809, habilita | Segura HALT, desabilita | bit 2 (1 = parado) | MP: RESET e HALT |
| `X=3` | Solta NMI | Puxa NMI ao 6809 | bit 3 (1 = solto) | |
| `X=4` | Solta FIRQ | Puxa FIRQ ao 6809 | bit 4 (1 = solto) | |
| `X=5` | Solta IRQ | Puxa IRQ ao 6809 | bit 5 (1 = solto) | |
| `X=6` | Habilita soquete de ROM | Desabilita | bit 6 | MP p. 3: 2716/2732 em F800/F000 |
| `X=7` | Mapeamento "normal" (sem inverter A15) | Inverte A15 (XOR `$8000`) | bit 7 | MP p. 3: bit 7 = mapeamento |
| `X=8`, `9`, `B`–`F` | Sem efeito; MAME imprime aviso | igual | — | |
| `X=A` | Grava o byte inteiro no status | igual | todos | MAME: "Excel Flex 9" |

Bits 6 e 7 do status: MAME lê bit 6 = soquete ROM e bit 7 = mapeamento; o manual, na tabela (MP p. 3), chama esses bits de BA/BS (somente leitura). Ver D1.

Byte de status (MAME, leitura): bit 0 IRQ 6502 · bit 1 HALT liberado · bit 2 6809 parado · bit 3 NMI solto · bit 4 FIRQ solto · bit 5 IRQ solto · bit 6 ROM ativa · bit 7 mapeamento normal.

## 2. Como ligar, parar e reiniciar o 6809

- **Parar (HALT)**: escrever `$00` em `X=2` segura HALT. Depois do reset do barramento, o MAME também mantém HALT ativo até o primeiro reset. (MAME `reset_from_bus`, `dma_r`.)
- **Iniciar**: escrever `$80` em `X=2` (reset + libera HALT). Exemplo do manual (MP p. 7–8): o 6502 zera o byte de controle, faz reset, depois libera e sai do reset. O exemplo usa "`ROM off`", "`reset`", "`start`" nessa ordem.
- **Reiniciar**: a mesma sequência de `X=2` com bit 7 = 1 reinicia o 6809 do vetor de reset.
- O MAME, ao ligar, põe HALT e RESET ativos e status `$C0` ("OS-9 loader relies on this"). O manual diz que no reset os bits 6 e 7 ficam em zero (MP p. 4). Ver D2.

## 3. Interrupções nos dois sentidos

**6502 → 6809** (escrita no 6502 em `$C0nX`): `X=2` (reset/halt), `X=3` NMI, `X=4` FIRQ, `X=5` IRQ. Escrever bit 7 = 0 puxa a linha para o 6809; bit 7 = 1 solta.

**6809 → 6502**: a linha IRQ do 6502 é controlada pelo 6809 pelo mesmo `X=0` (no MAME, bit 0 do status). O manual (MP p. 3) diz "IRQ to 6502 (low to interrupt)". Ver D3 sobre o sentido exato.

Escrita em `X=A` também muda o estado. Usar com cuidado: pode desfazer uma interrupção pendente.

## 4. Os dois processadores: quem para e quem continua

- O 6502 continua **enquanto** o 6809 roda: o 6809 usa os ciclos "mortos" (VMA) do 6502. O manual diz que o 6502 roda a cerca de 20% da velocidade normal nesse modo (MP p. 5).
- Instruções "sem VMA" podem deixar o 6502 sem refresh. Solução do manual: intercalar `TFR A,A` (MP p. 5).
- **Velocidade**: manual diz que o 6809 roda "o dobro da velocidade normal do Apple" (MP p. 2). MAME usa 1 MHz para o 6809E (`A2BUS_1M_CLOCK`, comentário "as per print ads"). Ver D5.
- Comunicação: duas "caixas de correio" de um byte (`keyloc` em `$FEFE`, `tvloc` em `$FEFF`), com zero = vazio (MP p. 5–9).

## 5. Mapas de memória

Ler `mapa 1` como o padrão do manual e `mapa 2` como o do MAME.

**Mapa 1 — Original, bit 7 = 1 (MP p. 4, Figura 1)**: endereços do 6809 = endereços do Apple. Bit 7 = 0 inverte A15 (no MAME, XOR `$8000`).

**Mapa 2 — bits 6 e 7 = 1 (MP p. 4, Figura 2)**: o soquete ROM aparece em `$F000`–`$FFFF` (2732) ou `$F800`–`$FFFF` (2716), só para o 6809 (MP p. 3). Com bit 7 = 0, os vetores de reset do 6809 caem em `$7FF0`–`$7FFF` da RAM do Apple (MP p. 3).

**Mapa OS-9 (MAME, `m_6809Mode`; DIP "OS-9")**, de 6809 para 6502 (MAME `dma_r`/`dma_w`; comentário do cabeçalho):

| 6809 | 6502 |
|---|---|
| `$0000`–`$7FFF` | `$1000`–`$8FFF` |
| `$8000`–`$AFFF` | `$D000`–`$FFFF` |
| `$B000`–`$BFFF` | `$C000`–`$CFFF` |
| `$C000`–`$CFFF` | `$0000`–`$0FFF` |
| `$D000`–`$FFFF` | `$9000`–`$BFFF` |

Verificado contra o código do MAME: as faixas batem com o comentário. A conferência com a página do OS-9 está na seção 8.

## 6. Soquete de ROM

- Soquete compatível com 2716 ou 2732, chip U11 (MP p. 10). Só o 6809 lê, nunca o 6502 (MP p. 3).
- Ativado pelo bit 6 (MP p. 3). MAME: `printf` avisa que, como nenhuma ROM foi despejada, o 6809 não roda sem ela.
- O manual diz para inserir o chip com o entalhe virado para cima da placa (MP p. 10).

## 7. Slot recomendado

Manual e MAME não dão slot recomendado no texto que lemos. O disco ProDOS "Stellation The Mill Disk.po" pede a placa no **slot 2** (cabeçalho de `a2themill.cpp`). Esse slot é o que o software de demonstração usa. Ver lacunas.

## 8. OS-9 (MAME + PDF)

Passo a passo, discos e comandos: ver seção a seguir (preenchida depois da leitura do PDF do OS-9).

**Pendente**: lista de discos e comandos básicos vêm do `mill-os9.pdf` (OS9 p. 1–19), ainda em OCR. Ver lacunas.

## 9. Programas de demonstração

- `Stellation The Mill Disk.po` (ProDOS): inicia no slot 2; digitar `-DEMO1` e Enter (cabeçalho de `a2themill.cpp`).
- Exemplo de teclado/tela em 6809 (MP p. 5–9): duas caixas de correio (teclado e vídeo).

## Divergências entre o manual e o MAME

- **D1 — bits 6 e 7 do status.** O manual (MP p. 3) lista bit 7 = BA e bit 6 = BS, somente leitura; o texto logo abaixo diz que bit 6 = ROM e bit 7 = mapeamento. O MAME segue o texto.
- **D2 — status no reset.** Manual: bits 6 e 7 zerados (MP p. 4). MAME: `m_status = 0xC0` ("OS9 loader relies on this").
- **D3 — sentido da IRQ ao 6502.** Tabela MP p. 3: bit 0 = "IRQ to 6502 (low to interrupt)". MAME: escrever bit 7 = 1 em `X=0` chama `lower_slot_irq` (puxa a linha) e marca o bit 0. Confirmar com o circuito.
- **D4 — `X=1`.** Manual: HALT (bit 1) "low to stop". MAME: bit 7 = 0 chama `reset()` sem mexer em HALT. Comportamento estranho; confirmar.
- **D5 — velocidade.** Manual: 6809 "o dobro da velocidade" do Apple (MP p. 2). MAME: 1 MHz para o 6809E (~1,023 MHz, mesma base do 6502).
- **D6 — endereço de ROM.** Manual: `$F000` (2732) / `$F800` (2716). MAME não mapeia a ROM (só avisa).

## Lacunas (o que não foi encontrado)

- Lista exata de discos e comandos básicos do OS-9 (fica na seção 8 quando o OCR do PDF estiver pronto).
- Slot recomendado pelo fabricante (só o disco ProDOS indica slot 2).
- Tabela de versões do 6809 (6809E vs 6809 em outros slots) e o circuito completo.
- `asm09.pdf` não foi resumido aqui.
