# Primeiros passos

## Iniciando

Execute o programa `apple2-rust` (veja o README para compilar ou instalar). Abre-se uma janela com a tela do Apple (560x384 pixels, escalável), uma barra de botões à esquerda e uma linha de status embaixo. A Máquina inicial é um Apple //e Enhanced com Disk II no slot 6, a menos que a sua configuração salva diga outra coisa.

No Linux, `./instalar.sh`, na raiz do repositório, compila e instala o programa com ícone no menu e na área de trabalho.

Para começar já ligado e com um disco:

```
apple2-rust -d1 meu-disco.dsk -power-on
```

## Início rápido

O AppleWin roda programas a partir de **imagens de disco**: arquivos que guardam o conteúdo inteiro de um disquete.

1. Clique no botão **Drive 1** da barra (ou pressione **F3**) e escolha uma imagem.
2. Clique em **Executar** (ou pressione **F2**) para ligar a Máquina e dar boot.

Depois do boot você usa o Apple como o equipamento real. Sem disco no drive 1 o motor do drive fica ligado e a Máquina espera. Para cair no BASIC, simule Ctrl+Reset com **Ctrl+F2** ou **Ctrl+Pause**.

Também é possível arrastar uma imagem de disco (ou um arquivo de save-state) para a janela. Uma imagem entra no drive 1 e a Máquina reinicia; um save-state é carregado. Se a imagem for solta sobre o botão **Drive 1**, a Máquina não reinicia; sobre o botão **Drive 2**, ela entra no drive 2 e a Máquina reinicia.

## A barra de botões

Os botões da esquerda correspondem às teclas F1 a F8, F11 e F12, como no AppleWin.

| Tecla | Botão | Ação |
|---|---|---|
| (sem atalho) | Máquinas | Abre as máquinas salvas (veja "Máquinas salvas") |
| F1 | Ajuda | Abre este manual |
| F2 | Executar | Liga ou reinicia (power-cycle). Ctrl+F2 faz Ctrl+Reset |
| F3 | Drive 1 | Escolhe a imagem do drive 1. Ctrl+F3 ou botão direito: menu do drive |
| F4 | Drive 2 | Escolhe a imagem do drive 2. Ctrl+F4 ou botão direito: menu do drive |
| F5 | Trocar | Troca os discos dos drives 1 e 2 |
| F6 | Tela cheia | Alterna janela e tela cheia. Ctrl+F6 alterna 1x e 2x |
| F7 | Depurar | Entra no depurador (ou sai dele) |
| F8 | Config | Abre a janela de configuração |
| F11 | Salvar | Salva o estado da Máquina num arquivo |
| F12 | Carregar | Carrega um estado salvo |

Cada botão mostra o ícone, o atalho e o nome; numa janela baixa fica só o ícone, e o nome aparece ao parar o mouse em cima. No canto do botão de drive há um LED: anel vazio (motor desligado), disco verde (lendo), disco âmbar com barra (lendo um disco protegido) ou quadrado vermelho (gravando). O filete embaixo do botão indica o que está ligado: Ajuda, depurador, configuração ou tela Máquinas aberta (verde) e pausa (âmbar). O menu do drive oferece "Inserir imagem de disco...", "Inserir imagem (somente leitura)...", "Ejetar", "Protegido contra gravação", "Trocar os drives", os discos recentes e a criação de um disco novo.

A linha de status mostra o Caps Lock, a velocidade em MHz, o modo de vídeo, o estado (pausa, depurador, velocidade máxima) e o estado dos drives (trilha e atividade). O título da janela mostra o Modelo, o modo de vídeo e o estado. Na tela cheia a barra e a linha de status ficam ocultas.

## Salvando seu trabalho

**F11** salva o estado completo da Máquina e **F12** o restaura. Veja "Save-states". As escritas em disco vão para o arquivo da imagem; a trilha modificada é gravada ao ejetar o disco, ao salvar um estado e ao sair.

Cuidado: fechar o programa (ou remover o controlador) enquanto um disco rígido está sendo gravado pode corromper a imagem, como no equipamento real.
