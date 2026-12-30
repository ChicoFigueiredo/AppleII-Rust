# Pendências

Estado em 29/12/2026, na `main`, depois da 0.3.0-alpha.1 (marco de desenvolvimento, sem pacotes publicados) e do que está em "Não lançado" no [CHANGELOG](../CHANGELOG.md). Os números de conformidade abaixo são os da medição descrita no [relatório final](conformance/relatorio-final.md). As diferenças em relação ao AppleWin que o usuário percebe estão em [manual/12-diferencas-em-relacao-ao-applewin.md](manual/12-diferencas-em-relacao-ao-applewin.md). A lista completa de FAIL, BLOCKED e UNVERIFIED, com a causa de cada um, está em [conformance/gaps-and-known-limitations.md](conformance/gaps-and-known-limitations.md); o panorama, em [conformance/relatorio-final.md](conformance/relatorio-final.md). Aqui ficam só as pendências técnicas.

## Defeitos conhecidos (FAIL)

Não há FAIL P0 nem P1 em issue. Restam 6 FAIL na matriz de issues e 5 no harness.

- Depurador, paridade com o AppleWin mantida por decisão do dono (ADR 0006): #713 (aspas simples e duplas), #1145 (ordem de `APPLE2E.SYM`), #1377 (4 das 9 tabelas de símbolos na partida). Adiadas: #1426 e #1431 (mini dump `M` do Language Card por banco ou slot; exige expor o LC por banco no núcleo).
- Interface: o AppleWin mostra o cursor de espera ao carregar um save-state grande (#781); o programa não.
- Limitação aceita pelo dono (ADR 0006), ainda FAIL no harness: o PCM do AY (tom, envelope, ruído), o PCM do alto-falante e o primeiro fonema do SSI263 numa das fases (5 casos, D-2, D-3, D-4 em [conformance/audit/audio-differential.md](conformance/audit/audio-differential.md)). Os eventos dos chips são idênticos aos do AppleWin.
- Divergências aprovadas pelo dono (não são defeitos; ver a seção 7 do gaps): #916, #855, #1396, tela cheia (#280, #358, #1374, #117, #932, #1448) e seis do depurador (#114, #245, #458, #466, #468, #1381).

## Não executado (BLOCKED)

- Janela com a interface nova (0.3.0-alpha.1 em diante, inclusive a tela Máquinas): conferida num Windows 11 em VM em 29/12/2026 ([relatório](conformance/platform/relatorio-plataformas.md)); falta o macOS.
- Som no Windows: na VM, o contador "falhas de áudio" foi de 2 a 27 em cerca de 5 minutos (cortes curtos, não contínuos); na segunda passada, com o MS-DOS, marcou 1 em cerca de 3 minutos. Falta saber se acontece num PC físico e ouvir o som.
- macOS: tudo. Windows: DPI por monitor, áudio, gamepad, SmartScreen e GPU real (a suíte, o console e o pacote passaram numa VM Windows 11 em 28/12/2026). Roteiros em [conformance/manual-tests/plataformas.md](conformance/manual-tests/plataformas.md).
- Hardware físico: gamepad, captura de mouse, som audível, serial real, pcap/Npcap, impressora, teclado regional. Roteiros em [conformance/manual-tests/](conformance/manual-tests/).
- `release.yml`: os passos novos (SBOM, licenças, SHA256SUMS) nunca rodaram em CI. A CI só roda por ordem do dono.
- 27 estados do corpus AppleWin-Test (imagens ausentes, rede, serial, hora real) e 132 issues upstream BLOCKED (41 abertas e 91 fechadas; 6 são P0) sem fixture ou sem Oráculo de frontend.

## Impressora virtual

- Feito: LX-310 e JX-80, Print Shop e dBase II aceitos, cartão inteiro em um Trabalho (#110), hora local no título, disco cheio no Windows (#112).
- Falta: perfis FX-80 e MX-80 (#102), ImageWriter II pela serial (#103), aceite com AppleWorks (sem disco, #104) e o T-025, com a tela cheia e a Central em dois monitores ([roteiro](conformance/manual-tests/impressora.md)).
- As histórias #83 a #101 estão implementadas e continuam abertas até o aceite final do dono.

## Verificação que falta

- Nenhuma das 1.115 issues do AppleWin está UNVERIFIED (489 PASS, 6 FAIL, 132 BLOCKED, 488 NOT_APPLICABLE). Os 849 resultados individuais são autoavaliação, sem amostra independente.
- Vídeo dos clones (Pravets, TK3000, Base64A, J-Plus), VidHD em ][ e ][+, SHR em PAL, INIT/FORMAT de disco, firmware de 13 setores, Disk II fora do slot 6.
- Janela de configuração, menus e atalhos F1 a F12 só têm testes do próprio projeto.
- Z80 comparado só com vetores de terceiros; o CP/M no sistema não foi comparado com o AppleWin.
- Uma revisão independente do conjunto (G3) ainda não existe; a nota do [relatório final](conformance/relatorio-final.md) é autoavaliação.

## 0.3.0: o que falta

- #116: Módulos de Carta. Falta o CA-05, medir o desempenho com a máquina ociosa (o cenário `cpu` oscilou de -10% a 0% com a máquina carregada). O épico #113 continua aberto.
- Idiomas (#134, continuação da #125): o manual da Ajuda já tem versão em inglês (`docs/manual/en/`). Faltam os avisos do spool da impressora e o título automático dos Trabalhos, os detalhes de erro que vêm dos outros crates, o Tipo de vídeo na barra de estado e a conferência do PDF com folha de rosto em inglês.
- Carta de mouse: "Show crosshairs in window's frame" e "Restrict mouse to Apple window" aparecem nas opções e são gravadas, mas nenhum código as usa.
- Depuração temporal (`apple2-rewind`): a biblioteca passa nos testes dela, mas o programa não a usa; `REWIND`, `STEPBACK` e `REPLAY` não funcionam no depurador (F7).
- `--help`: a linha de `-conf` só fala de INI (aceita também TOML e `.reg`) e faltam as opções próprias deste programa (`--headless-frames`, `--dump-screen`, `--type` e outras).
- "Create new disk" do menu do drive: os tamanhos de 800 KB, 5 MB e 32 MB são criados e depois enviados ao drive de disquete, que não os aceita (visto no código, não executado). O certo é ligá-los como disco rígido.

## Cartas e emulação

- The Mill: o 6502 roda em velocidade plena enquanto o 6809 roda; o Pascal Speedup Kit não foi testado ([cartas/the-mill.md](cartas/the-mill.md)).
- AD8088: a DMA não rouba ciclos do Apple II; vários programas do disco do MS-DOS não foram testados ([cartas/ad8088.md](cartas/ad8088.md)).
- MS-DOS (disco base): sem relógio (a data começa em 1980); a impressão não usa a SSC; o `PRINT` só anda pela INT 28h e, sem impressora, descarta os arquivos; `SYS` e `DISKCOPY` ficaram fora do disco (uma unidade só).
- ThunderClock Plus: emulado na biblioteca, sem tipo de carta para escolher na configuração (o AppleWin também não o oferece).
- Uthernet II: PPPoE, SPI e interrupções não existem (modos sem suporte falham fechados), como no AppleWin.
- Z80: a SoftCard não liga as linhas de interrupção, como no AppleWin.

## Desempenho

- Medida na máquina de desenvolvimento, compartilhada com outros processos ([tests/conformance/reports/performance.md](../tests/conformance/reports/performance.md)): CPU pura ~25 MHz de mediana, laço completo com renderizador de 8 a 14 MHz (Color TV NTSC ~13 MHz, PAL ~14 MHz), boot do DOS 3.3 ~13 MHz. Sem hardware nem compilação fixos; não é comparação com o AppleWin. `tests/no_alloc.rs` (núcleo e vídeo) garante zero alocações por passo e por quadro.
- `CardCtx` ainda calcula `floating_bus` de forma eager a cada chamada de carta. Otimizar só com a suíte diferencial como rede de proteção.

## Distribuição

- Pacotes sem assinatura Authenticode e sem notarização ([conformance/platform/assinatura.md](conformance/platform/assinatura.md)).
