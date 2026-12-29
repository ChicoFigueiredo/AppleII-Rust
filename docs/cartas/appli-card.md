# Carta PCPI Appli-Card (StarCard)

Resumo do que os documentos guardados em `target/conformance-cache/cpu-cards/` dizem sobre a Appli-Card, para orientar a emulação. Cada fato traz a fonte. **Documentado** é o que a fonte afirma; **deduzido** é conclusão minha a partir de fontes. Os caminhos são relativos a `cpu-cards/` (`pcpi-docs/` ou `applicard/`).

Fontes principais:
- `applicard/a2applicard.cpp` — driver do MAME (BSD-3, R. Belmont). Código de referência mais preciso.
- `applicard/STARCPM.DSK` — disco CP/M original da StarCard, com textos de manuais em arquivos CP/M. Idêntico a `pcpi-docs/STARCPM.DSK` (mesmo conteúdo).
- `pcpi-docs/aplicard.txt` — resenha de 1985 (Rick Thomas, por e-mail).
- `pcpi-docs/PCPIDRVR.ZIP` e `PCPI.DRVR-READ.ME` — fontes de drivers.
- `pcpi-docs/INDEX.TXT` — índice de arquivos de um acervo (1997).

## 1. Hardware e portas

**Documentado (a2applicard.cpp):**
- A placa tem um Z80B a 12 MHz ÷ 2 = **6 MHz**, com **64 KB de RAM própria**. Ela não usa a memória do Apple.
- Há um soquete para Z80 CTC, mas **não é populado**.
- A ROM tem **2 KB**, arquivo `applicard-v9.bin`. Seu SHA-1 é `71d633be864b6084362e85108a4e600cbe6e44fe`. Confirmei o SHA-1 do arquivo em `applicard/applicard-v9.bin`; bate com o comentário do driver.
- O mesmo driver também define a placa "Franklin ACE 80 CPU Card", com outra ROM (`ace80`). Fica fora do escopo da Carta, mas usa a mesma lógica.

**Portas do lado 6502 (Apple II, slot n = endereços $C0n0–$C0nF):**

| Endereço | Leitura | Escrita |
|---|---|---|
| `c0n0` | devolve o byte que o Z80 mandou; limpa o flag "Z80 escreveu" | (não usado) |
| `c0n1` | devolve o último byte enviado ao Z80 | envia byte ao Z80 e liga o flag "Z80 deve ler" |
| `c0n2` | bit 7 = 1 enquanto o Z80 **não leu** o byte enviado pelo 6502 | — |
| `c0n3` | bit 7 = 1 se o Z80 **mandou byte** que o 6502 ainda não leu | — |
| `c0n5` | reinicia: seleciona ROM, zera os dois bytes de dados (os flags ficam), reseta o Z80 | igual à leitura |
| `c0n6` | IRQ ao Z80 via CTC: **não implementado** no MAME (gera erro fatal) | — |
| `c0n7` | NMI direto ao Z80 | — |

(Fonte: `read_c0nx` / `write_c0nx` em `a2applicard.cpp`.)

**Portas do lado Z80 (E/S; o MAME espelha pelo byte alto):**

| Porta | Leitura | Escrita |
|---|---|---|
| `00` | devolve o byte escrito pelo Z80 | envia byte ao 6502 e liga o flag "6502 deve ler" |
| `20` | devolve o byte do 6502 e limpa o flag | — |
| `40` | status: bit 7 = byte do 6502 pendente; bit 0 = byte do Z80 pendente | — |
| `60` | — | bit 0 = 1 mapeia a ROM em 0000–7FFF; 0 desativa a ROM (vira RAM) |

(Fonte: `z80_io_r` / `z80_io_w` em `a2applicard.cpp`.)

**Deduzido:** a porta `00` do Z80 é a "saída" e a `20` é a "entrada". Em `c0n1` o 6502 escreve e a Carta marca `m_z80stat`. Isso dá o sentido dos bits de status acima.

## 2. Protocolo entre os dois processadores

**Documentado (STARCPM.DSK, textos "STAR.DOC"/"STAR2.DOC"/"STAR3.DOC" e notas):**
- O canal é um byte por vez. Os dois lados se falam pelos flags, sem memória compartilhada. Fonte: `aplicard.txt` ("the communication between the two cpu's is restricted to a single one-byte-wide I/O port and a couple of flag bits").

**Confirmado desmontando a ROM (`applicard-v9.bin`):** a ROM é um monitor que manda `0x5A` pela porta `00`, espera um comando e, sem resposta, passa ao teste de memória (salto para `$03EF`). Os comandos aceitos (tabela em `$02B0`) são, **do ponto de vista do Apple**:

| Comando | Efeito | Parâmetros (palavras com o byte baixo primeiro) |
|---|---|---|
| `0` | envia 8 bytes da ROM a partir de `$0002` (identificação) | — |
| `1` | lê a memória do Z80 | endereço, tamanho |
| `2` | escreve a memória do Z80 | endereço, tamanho, dados |
| `3` | executa no Z80 (`JP`) | endereço |
| `4` | `OUT` numa porta do Z80 | porta, valor |
| `5` | `IN` de uma porta do Z80 | porta |
| `F0` | rotina de teste em `$0306` e volta ao início | — |

As rotinas de byte usam a porta `40` como descrita acima: o envio espera o bit 0 cair, a recepção espera o bit 7 subir.

**Confirmado rodando o STARCPM:** `$FFE0`…`$FFEC` **não estão na ROM**. São uma tabela de saltos (`JP $F8xx`/`$F9xx`) na RAM do Z80, instalada no boot do CP/M, e quem as chama é o próprio Z80. A numeração `#1…#7` do texto do disco é do protocolo entre o CP/M (Z80) e o programa do 6502, que vem do disco, não da ROM.

**Documentado (aplicard.txt):** nos arquivos de disco, a transferência em bloco é mais rápida; caracteres de um byte por vez (tela de 80 colunas) são bem mais lentos.

## 3. Processo de boot

**Confirmado no emulador e no disco:** `STARCPM.DSK` **não sobe DOS 3.3**. É um disco CP/M (imagem em ordem DOS, sem VTOC): o 6502 roda o carregador da trilha 0, que instala os drivers (`LOAD DRIVERS`), alimenta o Z80 pelas portas e o CP/M chega ao `A>` já com a ROM desmapeada. O "loads the DOS, and then loads the DRIVERS" do texto do disco se refere ao sistema da própria StarCard.

**Documentado (STARCPM.DSK):**
- Há um comando de cold boot dentro do CP/M (`COLDBOOT`). Os programas `SBOOT` e `SCRASH` fazem reset com teclas específicas (reset+`R` e reset+`M`).
- Um disco de SoftCard ignora a StarCard, e vice-versa.

No MAME, o reset do cartão mapeia a ROM em 0000 e reinicia o Z80 (`reset_from_bus`).

## 4. Slots e placas esperadas

**Documentado (STARCPM.DSK):**
- A StarCard funciona com a SoftCard em outro slot. O texto cita SoftCard no slot 4 e StarCard no slot 5 como combinação que funcionou.
- Placas de RAM e impressora citadas: ramcard Saturn 128K e Digitek 128K (em slot 0, drives G: e J:); placa de impressora EPSON APL (slot 1); Apple Communications Card (slot 2, citado com SoftCard).
- Os drivers de RAM e de buffer da impressora dependem do slot; há regras de uso de `BUFFER.DVR` e `BUFFRAM.DVR` ao usar um ramcard no slot 0.

**Documentado (a2applicard.cpp):** o driver é um cartão de slot Apple II comum (`device_a2bus_card_interface`), com a família de endereços `$C0n0`.

**Confirmado no emulador:** o `STARCPM.DSK` chega ao `A>` com a Carta em qualquer um dos Slots 1, 2, 3, 4, 5 e 7 (Disk II no 6).

## 5. Memória e CP/M

**Documentado:**
- O CP/M é o **CP/M 2.2** (texto "CP/M Ver 2.2", "(C) Digital Research"). Há também o "PCPI Ver 2.0" nos utilitários. Fonte: `STARCPM.DSK`; `starcrd.txt` (CP/M 2.2 e PCPI v2.0 nos discos mestres).
- Espaço de programa (TPA) de cerca de **57 KB**. Fonte: `aplicard.txt`.
- Turbo Pascal para CP/M-80 roda na placa, segundo a resenha. Fonte: `aplicard.txt`.
- Expansões de RAM: cartões de até meio mega (o texto diz "about a half-Meg" com piggyback). Fonte: `aplicard.txt`.

**Deduzido:** com 64 KB de RAM própria e a TPA de 57 KB, sobram cerca de 7 KB para BIOS e BDOS. A RAM é sempre da Carta, não do Apple.

## 6. Drivers (.DVR) e como instalar

**Documentado (STARCPM.DSK):**
- O disco tem o arquivo `DRIVERS` (com o programa `INSTALL`). Os drivers ficam dentro de `DRIVERS` e são carregados no boot ("LOAD DRIVERS").
- Nomes citados: `SFTVIDEO.DVR` (vídeo; obrigatório em todo disco de boot), `APLFLPY.DVR` (disquete Apple, letras A: a F:), `BUFFER.DVR` (buffer de impressora), `BUFFRAM.DVR` (buffer quando o ramcard está no slot 0), `MEM16K.DVR`, `MEM32K.DVR`, `SAT128K.DVR` (drive G:), `DIG128K.DVR` (drive J:).
- Os textos dos guias são `READ ME`, `STAR.DOC`, `STAR1.DOC`, `STAR2.DOC` e `STAR3.DOC`.
- Regra citada: o driver de RAM ou de buffer da impressora deve ser o último instalado. A letra do drive pode ser trocada com DDT, alterando um byte.
- Para instalar: montar um disco com `STARCPM`, `DLDRIVER.COM`, `SFTVIDEO.DVR`, `APLFLPY.DVR`, `BUFFER.DVR`, `CONFIGSV.COM` e `INSTALL.COM`, e rodar `INSTALL`.

**Documentado (PCPIDRVR.ZIP, 6 arquivos, datados de 1985):** são **fontes em assembly**, não binários. Para montar, precisa do montador do pacote OEM da PCPI. Os arquivos são `printer-buffer-drvr.asm`, `serial-game-drvr.asm` (saída serial pela porta de jogos do Apple), `synetix-ramdisk-drvr.asm`, `sva-zx4-disk-drvr.asm`, `vista-disk-drvr.asm`, e o `PCPI.DRVR-READ.ME`.

**Documentado (pcpidvr6.lzt):** o nome do arquivo é "PCPIDVR6.LST", de 1988 (Jim Lill). É uma lista de drivers, mas está compactado e **não consegui ler**.

## 7. Impressora e 80 colunas

**Documentado:**
- O buffer de impressora usa a RAM do lado 6502 (até 80 KB com cartão 80 colunas). Fonte: `aplicard.txt`.
- O texto diz que o Z80 escreve na tela de 80 colunas só a algumas centenas de caracteres por segundo, porque o caminho é byte por byte. Fonte: `aplicard.txt`.
- O emulador de terminal do lado 6502 é "excessivamente simples", sem inserir/apagar linhas. Fonte: `aplicard.txt`.
- Problema documentado: impressora EPSON APL na slot 1 não é reconhecida no boot, porque o teste de slot de `SFTVIDEO.DVR` não a encontra. Na SoftCard a correção é fácil (`EPSON.COM`); na StarCard o autor fez um patch no `SFTVIDEO.DVR`. Fonte: `STARCPM.DSK`, "PRINTER PROBLEMS AND THE STARCARD BOOT PROCESS".
- Há uma lista de teclas de controle de tela (^B, ^A, ^F, ^L, ^V, ^Z, ^I, ^O, ^Q, ^E, ^R, ^C, ^W, ^X) no disco. **Não consegui dizer com certeza a qual driver ela pertence**, então não a trato como comportamento da placa.

## 8. Velocidades

**Documentado:**
- Z80B a 6 MHz. Fontes: `a2applicard.cpp` e `aplicard.txt` ("The 6MHZ Z80B processor is *FAST*").
- Acesso a disco é mais rápido que a tela, porque usa bloco. Fonte: `aplicard.txt`.
- O driver do MAME limita o quantum para o boot de CP/M não demorar demais. Fonte: `a2applicard.cpp` (comentário: "CP/M boot takes unbearably long without this"). Isso é detalhe de emulador, não da placa.

**Deduzido:** o 6502 do Apple II roda a cerca de 1 MHz; o gargalo é a troca de bytes, não o clock do Z80.

## 9. Diferenças para a SoftCard

**Documentado:**
- A Appli-Card tem CPU independente e RAM própria; a SoftCard usa a RAM do Apple. Fonte: `a2applicard.cpp` (cabeçalho: "Unlike the SoftCard and clones...").
- "Não é compatível com a placa da Microsoft": programas que dependem do hardware dela não rodam. Fonte: `aplicard.txt` ("it is *not* compatible with the Microsoft CPM card").
- Programas e patches feitos para a SoftCard não servem na StarCard, e o texto diz que há programas que "will work only with the STARCARD". Fontes: `STARCPM.DSK` e `aplicard.txt`.
- Disco de SoftCard e disco de StarCard não se misturam no boot. Fonte: `STARCPM.DSK`.

## 10. Programas citados

**Compatíveis ou com solução documentada:**
- **Turbo Pascal (CP/M-80):** roda bem. Fonte: `aplicard.txt`.
- **WordStar:** pacote oferecido junto à StarCard ("Starcard"); há um patch para WordStar 4.0 (`pcpi.ws4.azm`, 768 bytes, binário, não lido). Fontes: `INDEX.TXT` e `aplicard.txt`.
- **dBase II 2.4:** a tela enche de "L" por causa da velocidade da Carta. A correção é um patch em `DB.COM`: no DDT, gravar o byte `28` no endereço `012C` (a nota diz que, no texto original, é `80`, e que `80` não funcionou). Fonte: `pcpidbii.fix`.
- **Turbo Modula-2 e Time:** há suporte no arquivo `pcpitime.lbr` (não lido). Fonte: `INDEX.TXT`.
- **Programas CP/M em geral:** o texto diz que "runs just about any generic CPM program". Fonte: `aplicard.txt`.

**Com problema ou não cobertos:**
- Programas que usam o hardware da placa Microsoft não rodam. Fonte: `aplicard.txt`.
- Driver de Profile (disco rígido) citado na resenha: não se sabe se existe; se existir, pode impedir o uso do disco com ProDOS. Fonte: `aplicard.txt`.
- Drivers e patches em `.lbr`, `.ark` e `.azm` não lidos (ver seção 11).

## 11. O que não encontrei

- **CTC e portas `80`–`83`/`E0`:** a ROM as acessa no início (deteção de CTC); o emulador as ignora, como o MAME.
- **Arquivos compactados não lidos** (`strings` não serve; o conteúdo está em LBR, ARC ou "squeezed"): `pcpi.mon.lbr`, `pcpi.ram.lbr`, `pcpi.sio.lbr`, `pcpi.rtc.lbr`, `pcpi.ug.1z1…1z4` e `pcpi.ug.izf` (newsletters), `pcpigprt.lbr`, `pcpigrf2.lbr`, `pcpigrfx.lbr`, `pcpigrlr.lbr`, `pcpimmii.lbr`, `pcpiuni.lbr`, `pcpixfer.lbr`, `pcpibye1.lbr`, `pcpiclk2.lbr`, `pcpiclk3.lbr`, `pcpicolr.lbr`, `pcpifst6.ark` (velocidade), `pcpidvr6.lzt` (lista de drivers), `pcpi6502.mzp` e `pcpiz3v2.mzp` (mapas de memória), `pcpias11.azm`, `pcpibdos.mzc`, `pcpiboot.aqm`, `pcpivers.azm`, `pcpi.ws4.azm`, `pcpi.xy.bzs`.
- **Nomes dos membros LBR** (lidos com `strings`): `pcpi.ram.lbr` tem `RAM.DVR` e `FILLRAM`; `pcpi.sio.lbr` tem `PCPISIO`, `IMPSIO` e `MDMSIO`; `pcpi.rtc.lbr` tem `GET-TIME`, `MAKE1` e `MAKE2`. Os demais não mostram nomes.
- **`starcrd1.sdk` e `starcrd2.sdk`:** são imagens de disquete NuFile (ShrinkIt), não CP/M. Não abri. O `starcrd.txt` diz que contêm os discos mestres com CP/M 2.2 e PCPI v2.0.
- **Mapa de memória e saltos da ROM:** não encontrei documentação oficial de PCPI com o mapa completo; `pcpi6502.mzp` está compactado.
- **Slot recomendado pela PCPI:** nada o diz; nos testes qualquer Slot livre serve.
- **Manual da PCPI:** não está entre os arquivos. A resenha diz que o manual é "cheio de erros" e pouco detalhado.

## Pontos úteis para emular

1. Mapa de portas (seções 1 e 2) e flags de status: é o que mais falta para o protocolo. O MAME já tem isso em `a2applicard.cpp`.
2. ROM de 2 KB com SHA-1 conhecido: já existe no acervo e bate com o driver MAME.
3. Clock de 6 MHz, RAM de 64 KB própria e CP/M 2.2 com TPA de 57 KB.
4. Boot pelo próprio disco CP/M: o carregador do 6502 sobe os drivers e depois o Z80.
5. Lacunas principais: o formato do driver `.DVR` e o protocolo `#1…#7` entre o CP/M e o 6502 (não afetam o hardware).

## Programas CP/M provados no emulador (28/12/2026)

A Carta é o Módulo `applicard` (`-s5 applicard`; `rom-boot` troca a ROM).

Os discos de SoftCard têm o mesmo formato CP/M da Appli-Card: com o `STARCPM.DSK` no drive 1, `DIR B:` os lê no drive 2. A exceção de tamanho é `006_DBaseIICPM_Master.dsk` (626 KB), que dá `Rd Bios Err`.

| Programa | Grava, relê e imprime (Carta de impressora no Slot 1) |
|---|---|
| MBASIC 5.2 | sim (teste `printer_aceite_applicard`) |
| dBase II 2.3B | sim (teste `printer_aceite_applicard`); o disco vem cheio, apague arquivos antes do `CREATE` |
| WordStar 3.02B (disco `WordstarV4`) | sim, à mão |
| Turbo Pascal 2.00A | sim, à mão |
| SuperCalc 1.12 | sim, à mão |

O patch de `pcpidbii.fix` é para o dBase II 2.4; o 2.3B não precisou dele.
