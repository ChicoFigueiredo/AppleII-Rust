# Impressora virtual

O AppleII-Rust imprime como uma **Epson LX-310** de 9 agulhas (padrão) ou como uma **Epson JX-80**, colorida. O que o Apple II imprime vira Páginas na **Central de Impressoras**, pode ser salvo em **PDF** e fica guardado no **Arquivo de impressões**. O passo a passo ilustrado, com um cartão do Print Shop em preto e em cores, está em `docs/manual/impressora.html` (abra no navegador). O guia completo está em `docs/printer/README.md`.

## Ligar a impressora

1. Pressione **F8** e abra a página **Slots**.
2. No **slot 1**, escolha **Printer**.
3. Confirme com **OK**. A Máquina reinicia.

Nas opções da Carta (botão **Opções...**), o destino padrão é **Impressora virtual + arquivo**: a impressora virtual e o arquivo `Printer.txt` do AppleWin recebem a mesma impressão.

## Imprimir

No BASIC:

```
PR#1
LIST
PR#0
```

Os programas (AppleWorks, Print Shop, dBase II no CP/M) escolhem a impressora e o slot 1 nos próprios menus. Escolha uma impressora **Epson** (FX/MX) com interface **paralela Apple** no slot 1.

No **MS-DOS** da Carta AD8088, com o disco base que acompanha o programa, `PRN` e `LPT1` imprimem (`COPY CARTA.TXT PRN`, `DIR > PRN`, Ctrl-P para ecoar a tela e desligar o eco) e os programas podem usar a INT 17h. A impressão vai para a primeira Carta de impressora paralela, procurada do slot 1 ao 7. Os bytes chegam com 8 bits; se os acentos ou as molduras saírem trocados, escolha na impressora virtual o conjunto de caracteres do PC (página de código 437). Sem uma Carta de impressora paralela, o DOS pergunta `Abort, Retry, Ignore?`. A SSC não serve para o DOS. Como montar essa máquina: [Carta AD8088](../cartas/ad8088.md#disco-base). Na imagem original do port "Reboot Camp '83", o `PRN` não imprime.

O comando `PRINT ARQ.TXT` do DOS imprime em segundo plano. Na primeira vez ele pergunta `Name of list device [PRN]:`; o Enter serve. `PRINT` sozinho mostra a fila e `PRINT /T` cancela tudo. Como o Apple II não tem relógio de interrupção, a fila só anda com o DOS esperando o teclado ou, mais devagar, enquanto um comando escreve na tela.

## Imprimir em cores

1. No emulador, escolha a impressora **Epson JX-80 (colorida)** na lista **Impressora** da Central, ou **Perfil de impressora: Epson JX-80 (colorida)** nas opções da Carta. Vale para o próximo Trabalho.
2. No programa, escolha uma impressora colorida compatível; no **The New Print Shop** é **Epson JX 80 (C)** no menu Setup, com a interface paralela no slot 1.

A prévia e o PDF saem em cores, com as tintas sobrepostas misturadas (amarelo sobre ciano dá verde). Um Trabalho já capturado na LX-310 pode ser reimpresso como JX-80; só fica colorido se o programa tiver enviado os comandos de cor.

## Quando um Trabalho termina

O Trabalho fecha depois de **120 segundos emulados** sem impressão (mude nas opções da Carta), no reset, ao carregar um estado, ao retirar a Carta ou em **Concluir Trabalho**. Dois documentos impressos com menos de 120 s emulados entre si caem no mesmo Trabalho; **Concluir Trabalho** fecha na hora, sem esperar. Esse prazo não vale para o `Printer.txt`, que fecha depois de 10, como no AppleWin.

## Central de Impressoras

- Abre sozinha no primeiro byte impresso, sem tirar o foco do Apple II. A opção pode ser desligada nas opções da Carta, e o botão **Impressora** da barra de ferramentas abre (ou traz para a frente) a janela.
- Mostra o papel sendo preenchido, com zoom e navegação entre Páginas, o estado da impressora e os botões **Salvar PDF…**, **Salvar RAW…**, **Concluir Trabalho** e **Cancelar Trabalho**. Concluir fecha o Trabalho na Carta (o próximo byte abre outro); Cancelar faz o mesmo e marca o Trabalho como cancelado, sem apagar os bytes. A lista mostra o título (primeira linha impressa e data), não o código interno. A aba **Arquivo de impressões** lista os Trabalhos guardados.
- Fechar a janela não perde nada.
- Sequências que a impressora não entende aparecem como diagnósticos, nunca em silêncio.

## Transporte dos bytes

- **Automático** (padrão): o que passa pelo firmware da Carta (`PR#1`, `PRINT`, `LIST`) perde o bit 7, e o que um programa escreve direto na porta da Carta chega inteiro. Serve para BASIC e para os gráficos do Print Shop.
- **8 bits**: sempre o byte inteiro. Estraga o texto do BASIC (o BASIC liga o bit 7 de tudo).
- **7 bits (AppleWin)**: sempre sem o bit 7. Use se um driver direto mandar texto com o bit 7 ligado e sair com símbolos.

O `Printer.txt` é sempre de 7 bits.

## Impressora, Papel, Fita e PDF

- **Papel**: formulário contínuo zebrado verde (padrão) ou azul, contínuo liso, A4 ou Carta. Impressora, Papel, Fita, Cor, Tabela e País valem para o próximo Trabalho; a Tabela e o País são o que a impressora usa ao ligar e ao receber ESC @.
- **Fita**: nova (padrão) ou usada; muda só o visual. A **Cor da fita** só existe na LX-310.
- **Salvar PDF**: pontos vetoriais mais texto invisível para busca e cópia, com metadados; folha de rosto opcional.

## Arquivo de impressões

Cada impressão fica guardada na pasta de dados (`apple2-rust/impressoes`) com os bytes originais, título e nota. **Nada é apagado sozinho.** Reimprimir (aba Arquivo de impressões) com outra Impressora, Papel, Fita, Cor, Tabela ou País cria uma nova versão sem mexer no original.

## O que é aproximação

A fonte matricial é desenho próprio e pode diferir da Epson real; o tamanho do ponto e o visual do papel são estimados. Posições, passos, margens e os comandos marcados como suportados seguem o manual da LX-310. Os Perfis são LX-310 e JX-80; os tons das fitas coloridas são aproximados e a JX-80 difere da LX-310 só na cor.
