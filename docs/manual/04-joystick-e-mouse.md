# Joystick e mouse

O Apple II lê dois joysticks (paddles analógicos) e até três botões pela porta de jogos. O programa oferece várias fontes para cada joystick. A escolha é feita na configuração (aba de entrada) ou nas configurações salvas.

## Fontes de joystick

| Fonte | Joystick 0 | Joystick 1 | Como funciona |
|---|---|---|---|
| Desligado | sim | sim | Nenhum joystick conectado |
| Joystick do PC nº 1 / nº 2 | sim (nº 1, primeiro controle) | sim (nº 2, segundo controle) | Gamepad detectado pelo sistema |
| Joystick do PC nº 1, alavanca 2 | não | sim | Joystick 1 usa o analógico direito do primeiro controle |
| Teclado (setas) | sim | sim | As setas movem o joystick |
| Teclado (numérico) | sim | sim | Teclado numérico |
| Mouse | sim | sim | O mouse sobre a tela move o joystick |

Na tela, o joystick 0 aparece como "Joystick 1:" e o joystick 1 como "Joystick 2:". Os dois joysticks não podem usar o teclado ao mesmo tempo, nem os dois o mouse. Com uma Carta de mouse inserida, a fonte Mouse não é oferecida. Se o joystick 0 estiver em "Joystick do PC nº 1" e nenhum controle for detectado, ele usa o teclado numérico.

### Controles (gamepad)

Os dois primeiros controles detectados são usados. O analógico esquerdo move o joystick (com zona morta de 12%); a cruz direcional também. Os botões "sul" e "oeste" fazem o botão 0, e "leste" e "norte" fazem o botão 1. O programa usa a biblioteca `gilrs`, que funciona em Windows, Linux e macOS.

### Teclado (numérico)

As teclas 1 a 9 do teclado numérico são as oito direções e o centro (5), como no desenho do próprio teclado numérico (7, 8 e 9 em cima). `0` ou `Insert` é o botão 0; `.`, `,` ou `Delete` é o botão 1 (essas teclas não valem como botões se o joystick 1 estiver no teclado). Ao soltar as teclas, o joystick volta ao centro.

### Teclado (setas)

As quatro setas movem o joystick. Os botões são as teclas Alt: Alt esquerdo (Open Apple) é o botão 0 e Alt direito (Solid Apple) é o botão 1.

### Mouse como joystick

A posição do mouse dentro da imagem do Apple vira a posição do joystick (a tela inteira corresponde a 0 a 255 nos dois eixos). Um clique sobre a tela do Apple prende o ponteiro na janela e o esconde; **Ctrl+clique** ou **Shift+clique** o solta. Os botões esquerdo e direito são os botões 0 e 1. Com o joystick 1 ligado em outra fonte, só o esquerdo vale; se o mouse for o joystick 1, o botão esquerdo é o botão 1. Quando existe uma Carta de mouse (AppleMouse), o mouse passa a controlá-la e a emulação de joystick por mouse deixa de ser usada.

## Botões e a porta de jogos

- O botão 0 é também Open Apple e o botão 1 é também Closed Apple, como nas máquinas reais.
- No Apple ][ e ][+ sem joystick configurado, os botões 0 e 1 são lidos como pressionados, igual ao AppleWin. Com o joystick 1 desligado e a opção "Modificação da tecla SHIFT" marcada, PB2 lê o estado da tecla Shift (a "modificação da tecla Shift" do ][).
- Os paddles são lidos por temporização: cada leitura de $C070 reinicia os contadores e o programa mede quantos Ciclos levam para o bit mudar. Isso é feito com os mesmos tempos do AppleWin.
- Dongles de proteção contra cópia na porta de jogos (veja "Cartas por slot") podem fixar botões em um valor; use um dongle somente com o programa a que se destina.

## Mouse do Apple (AppleMouse)

Com a Carta de mouse inserida (normalmente no slot 4):

- Clique sobre a tela do Apple para **capturar** o mouse: o cursor do computador fica escondido, e os movimentos relativos vão para a Carta.
- Quando o programa do Apple ligou o mouse e você empurra o ponteiro dele além de um limite, a captura termina sozinha e o ponteiro do computador aparece logo fora daquele lado da tela. Ao voltar para a tela, o mouse é capturado de novo, sem clique, e o ponteiro do Apple vai para o ponto de entrada. Se o sistema não deixar o programa mover o ponteiro, ele aparece onde estava: saia da tela e volte.
- **Ctrl+clique** ou **Shift+clique** libera o mouse, e ele só volta com outro clique; o mesmo acontece quando a janela perde o foco.
- Os botões do mouse do computador são os botões da Carta.

As opções da Carta (**Configuração** > **Slots** > **Opções...**):

- **Mostrar mira na moldura da janela** (`show_crosshair`, desligada de fábrica): com o mouse capturado, quatro marcas em volta da tela mostram a coluna e a linha do ponteiro do Apple. Onde não há moldura, a marca fica por dentro da borda da tela.
- **Prender o mouse na janela do Apple** (`restrict_to_window`, desligada de fábrica): o ponteiro não sai pelos lados; só **Ctrl+clique** ou **Shift+clique** (ou a perda do foco) o libera.

As duas opções do AppleWin ("Mouse crosshair" e "Mouse restrict to window") de um `.ini` ou `.reg` importado vão para a Carta de mouse.

## 4Play e SNES MAX

Veja "Cartas por slot". Essas Cartas leem os controles do computador pela mesma camada de gamepad descrita acima: o controle 1 e o controle 2 do computador são os controles 1 e 2 da SNES MAX e as portas 1 e 2 da 4Play, qualquer que seja o dispositivo escolhido para os joysticks 0 e 1 do Apple. Na SNES MAX os botões seguem o mapa padrão do AppleWin (Sony DS4/DualSense): X/Sul = B, Quadrado/Oeste = Y, Círculo/Leste = A, Triângulo/Norte = X, gatilhos superiores = L e R, Select e Start; as direções vêm do analógico esquerdo e da cruz. Na 4Play os gatilhos são os botões Sul e Leste, e as portas 3 e 4 são o teclado: **E/S/D/F** (cima, esquerda, baixo, direita) com **Z/X** na porta 3, e **I/J/K/L** com **N/M** na porta 4. Essas teclas continuam digitando no Apple.
