# Guia visual do apple2-rust: "Painel Frontal"

Issue #122. Este guia e o arquivo [`tokens.toml`](tokens.toml) são a referência única de cores,
tipografia, espaços e estados. O módulo `theme` aplica os tokens; nenhuma tela escolhe cor ou
medida por conta própria. As telas de referência estão em [`telas/`](telas/) e as instruções por
tela em [`implementacao.md`](implementacao.md).

## 1. Conceito

A tela do Apple II é a protagonista. A interface em volta dela é o **painel frontal de um
equipamento de 1977 a 1983**, e não um aplicativo de escritório:

- **Teclas castanho-escuras com legenda clara**, como as do teclado do Apple II. São os botões da
  barra, iguais nos dois temas. Cada tecla traz o ícone, o atalho (`F1` a `F12`) e, nas de drive
  e impressora, uma lâmpada.
- **Três lâmpadas, três cores**: verde do fósforo P1, âmbar do monitor monocromático e vermelho
  do LED "IN USE" do Disk II. São as únicas cores de destaque. Verde é foco, seleção e ação
  principal; âmbar é aviso; vermelho é erro, gravação e ação destrutiva. Não há azul, roxo nem
  degradê.
- **Serigrafia**: rótulos de seção em maiúsculas pequenas, monoespaçadas e espaçadas, como o
  texto impresso em placas e painéis. Todo valor que vem da máquina (trilha, setor, MHz,
  endereço, nome de arquivo) aparece em monoespaçada.
- **Dois materiais**: tema escuro em grafite quente (a frente preta do Disk II e do monitor) e
  tema claro no bege do gabinete de ABS. Os neutros são quentes; nada de cinza azulado.
- **Geometria reta**: cantos pouco arredondados, chanfros de 45 graus nos ícones, sem sombras
  difusas nem vidro fosco. O que separa as áreas é uma linha de 1 pt.

O que fica de fora, de propósito: a maçã, o arco-íris de seis listras e a tipografia da marca
Apple; qualquer imitação de marca; efeito de tubo, linhas de varredura ou brilho aplicados à
interface (isso pertence só à imagem emulada). Em volta da tela do Apple II o fundo é sempre
preto puro, nos dois temas.

## 2. Paleta

Valores em [`tokens.toml`](tokens.toml), seções `[fixed]`, `[dark]` e `[light]`.

| Papel | Escuro (padrão) | Claro | Uso |
|---|---|---|---|
| `rail` | #1B1917 | #D8CFBB | barra de teclas e barra de estado |
| `window` | #24211D | #EEE8DA | janelas, diálogos, painéis |
| `field` | #2F2B26 | #FBF8F1 | campos, combos, grupos, linhas alternadas |
| `hover` | #3A352F | #E3DBC9 | item sob o ponteiro |
| `border` | #4D463D | #B3A891 | divisórias (decorativas) |
| `border_strong` | #857B6C | #857A64 | contorno de controle |
| `text` | #EDE6D8 | #27221C | texto |
| `text_muted` | #B9B0A1 | #5A5145 | rótulos secundários, dicas |
| `text_disabled` | #7D7568 | #8A8071 | desabilitado |
| `accent` / `on_accent` | #5FD98A / #0E1A12 | #165C33 / #FFFFFF | foco, seleção, botão principal |
| `accent_soft` | #24402F | #CFE3D0 | fundo de item selecionado |
| `warn` / `warn_soft` | #F2B544 / #40331A | #774900 / #F3E2B8 | aviso |
| `error` / `error_soft` | #FF6B5E / #47231F | #A3211A / #F4D5CF | erro, destrutivo |

Fixas nos dois temas: `screen_surround` #000000; teclas `key` #3A2E27 (hover #4A3B32, pressionada
#2A211C, filete #7A6959, legenda #F4EEE2, legenda secundária #C9BBA9); lâmpadas verde #5FD98A,
âmbar #F2B544, vermelha #FF6B5E, apagada #6E655A sobre engaste #15120F.

Regras:

1. No máximo uma ação com fundo `accent` por janela (o botão principal).
2. Cor nunca é o único sinal: todo estado tem também forma, ícone ou texto (ver LEDs em
   `assets/ui/README.md`; erro traz ícone e a palavra; seleção traz a barra lateral de 3 pt).
3. `border` é decorativa (não precisa de 3:1). Todo controle interativo é contornado com
   `border_strong`.
4. Papel e tinta da impressora virtual e a imagem do Apple II não são tema e não mudam.

### Contraste medido (WCAG 2.1)

Calculado pela fórmula de luminância relativa do WCAG sobre os valores do `tokens.toml`. Mínimos:
4,5:1 para texto (AA), 3:1 para contornos de controle e sinais gráficos (1.4.11). Texto
desabilitado é isento, mas fica acima de 3:1.

dark
  text       on win     #EDE6D8 #24211D 12.91
  text       on rail    #EDE6D8 #1B1917 14.12
  text       on field   #EDE6D8 #2F2B26 11.32
  text       on hover   #EDE6D8 #3A352F  9.77
  text2      on win     #B9B0A1 #24211D  7.47
  text2      on rail    #B9B0A1 #1B1917  8.17
  text2      on field   #B9B0A1 #2F2B26  6.55
  dis        on win     #7D7568 #24211D  3.52
  accent     on win     #5FD98A #24211D  8.99
  accent     on rail    #5FD98A #1B1917  9.83
  accent     on field   #5FD98A #2F2B26  7.88
  on_accent  on accent  #0E1A12 #5FD98A 10.02
  amber      on win     #F2B544 #24211D  8.75
  amber      on rail    #F2B544 #1B1917  9.57
  red        on win     #FF6B5E #24211D  5.74
  red        on rail    #FF6B5E #1B1917  6.27
  red        on field   #FF6B5E #2F2B26  5.03
  bstrong    on win     #857B6C #24211D  3.85
  bstrong    on field   #857B6C #2F2B26  3.38
  border     on win     #4D463D #24211D  1.72
  legend     on key     #F4EEE2 #3A2E27 11.36
  legend     on keyhov  #F4EEE2 #4A3B32  9.26
  legend2    on key     #C9BBA9 #3A2E27  6.98
  key        on rail    #3A2E27 #1B1917  1.34
  accent     on key     #5FD98A #3A2E27  7.36
  amber      on key     #F2B544 #3A2E27  7.17
light
  text       on win     #27221C #EEE8DA 12.91
  text       on rail    #27221C #D8CFBB 10.18
  text       on field   #27221C #FBF8F1 14.87
  text       on hover   #27221C #E3DBC9 11.44
  text2      on win     #5A5145 #EEE8DA  6.37
  text2      on rail    #5A5145 #D8CFBB  5.03
  text2      on field   #5A5145 #FBF8F1  7.34
  dis        on win     #93897A #EEE8DA  2.82
  accent     on win     #1B6E3C #EEE8DA  5.14
  accent     on rail    #1B6E3C #D8CFBB  4.06
  accent     on field   #1B6E3C #FBF8F1  5.92
  on_accent  on accent  #FFFFFF #1B6E3C  6.28
  amber      on win     #8A5700 #EEE8DA  4.99
  amber      on rail    #8A5700 #D8CFBB  3.94
  red        on win     #B3261E #EEE8DA  5.35
  red        on rail    #B3261E #D8CFBB  4.22
  red        on field   #B3261E #FBF8F1  6.16
  bstrong    on win     #857A64 #EEE8DA  3.46
  bstrong    on field   #857A64 #FBF8F1  3.99
  border     on win     #B3A891 #EEE8DA  1.93
  legend     on key     #F4EEE2 #3A2E27 11.36
  legend     on keyhov  #F4EEE2 #4A3B32  9.26
  legend2    on key     #C9BBA9 #3A2E27  6.98
  key        on rail    #3A2E27 #D8CFBB  8.48
  accent     on key     #1B6E3C #3A2E27  2.09
  amber      on key     #8A5700 #3A2E27  2.15

**dark**

| Primeiro plano | Fundo | Razão | Mínimo | |
|---|---|---|---|---|
| `text` #EDE6D8 | `window` #24211D | 12.91 | 4.5 | ok |
| `text` #EDE6D8 | `rail` #1B1917 | 14.12 | 4.5 | ok |
| `text` #EDE6D8 | `field` #2F2B26 | 11.32 | 4.5 | ok |
| `text` #EDE6D8 | `hover` #3A352F | 9.77 | 4.5 | ok |
| `text` #EDE6D8 | `accent_soft` #24402F | 9.14 | 4.5 | ok |
| `text_muted` #B9B0A1 | `window` #24211D | 7.47 | 4.5 | ok |
| `text_muted` #B9B0A1 | `rail` #1B1917 | 8.17 | 4.5 | ok |
| `text_muted` #B9B0A1 | `field` #2F2B26 | 6.55 | 4.5 | ok |
| `text_disabled` #7D7568 | `window` #24211D | 3.52 | — | ok |
| `accent` #5FD98A | `window` #24211D | 8.99 | 4.5 | ok |
| `accent` #5FD98A | `rail` #1B1917 | 9.83 | 4.5 | ok |
| `accent` #5FD98A | `field` #2F2B26 | 7.88 | 4.5 | ok |
| `on_accent` #0E1A12 | `accent` #5FD98A | 10.02 | 4.5 | ok |
| `warn` #F2B544 | `window` #24211D | 8.75 | 4.5 | ok |
| `warn` #F2B544 | `rail` #1B1917 | 9.57 | 4.5 | ok |
| `text` #EDE6D8 | `warn_soft` #40331A | 9.91 | 4.5 | ok |
| `error` #FF6B5E | `window` #24211D | 5.74 | 4.5 | ok |
| `error` #FF6B5E | `rail` #1B1917 | 6.27 | 4.5 | ok |
| `error` #FF6B5E | `field` #2F2B26 | 5.03 | 4.5 | ok |
| `text` #EDE6D8 | `error_soft` #47231F | 11.07 | 4.5 | ok |
| `on_error` #1F0907 | `error` #FF6B5E | 6.83 | 4.5 | ok |
| `border_strong` #857B6C | `window` #24211D | 3.85 | 3 | ok |
| `border_strong` #857B6C | `field` #2F2B26 | 3.38 | 3 | ok |
| `accent` #5FD98A | `hover` #3A352F | 6.81 | 3 | ok |

**light**

| Primeiro plano | Fundo | Razão | Mínimo | |
|---|---|---|---|---|
| `text` #27221C | `window` #EEE8DA | 12.91 | 4.5 | ok |
| `text` #27221C | `rail` #D8CFBB | 10.18 | 4.5 | ok |
| `text` #27221C | `field` #FBF8F1 | 14.87 | 4.5 | ok |
| `text` #27221C | `hover` #E3DBC9 | 11.44 | 4.5 | ok |
| `text` #27221C | `accent_soft` #CFE3D0 | 11.68 | 4.5 | ok |
| `text_muted` #5A5145 | `window` #EEE8DA | 6.37 | 4.5 | ok |
| `text_muted` #5A5145 | `rail` #D8CFBB | 5.03 | 4.5 | ok |
| `text_muted` #5A5145 | `field` #FBF8F1 | 7.34 | 4.5 | ok |
| `text_disabled` #8A8071 | `window` #EEE8DA | 3.18 | — | ok |
| `accent` #165C33 | `window` #EEE8DA | 6.58 | 4.5 | ok |
| `accent` #165C33 | `rail` #D8CFBB | 5.19 | 4.5 | ok |
| `accent` #165C33 | `field` #FBF8F1 | 7.58 | 4.5 | ok |
| `on_accent` #FFFFFF | `accent` #165C33 | 8.04 | 4.5 | ok |
| `warn` #774900 | `window` #EEE8DA | 6.28 | 4.5 | ok |
| `warn` #774900 | `rail` #D8CFBB | 4.95 | 4.5 | ok |
| `text` #27221C | `warn_soft` #F3E2B8 | 12.30 | 4.5 | ok |
| `error` #A3211A | `window` #EEE8DA | 6.16 | 4.5 | ok |
| `error` #A3211A | `rail` #D8CFBB | 4.86 | 4.5 | ok |
| `error` #A3211A | `field` #FBF8F1 | 7.10 | 4.5 | ok |
| `text` #27221C | `error_soft` #F4D5CF | 11.46 | 4.5 | ok |
| `on_error` #FFFFFF | `error` #A3211A | 7.53 | 4.5 | ok |
| `border_strong` #857A64 | `window` #EEE8DA | 3.46 | 3 | ok |
| `border_strong` #857A64 | `field` #FBF8F1 | 3.99 | 3 | ok |
| `accent` #165C33 | `hover` #E3DBC9 | 5.83 | 3 | ok |

**fixas**

| Primeiro plano | Fundo | Razão | Mínimo | |
|---|---|---|---|---|
| `key_legend` #F4EEE2 | `key` #3A2E27 | 11.36 | 4.5 | ok |
| `key_legend` #F4EEE2 | `key_hover` #4A3B32 | 9.26 | 4.5 | ok |
| `key_legend_dim` #C9BBA9 | `key` #3A2E27 | 6.98 | 4.5 | ok |
| `key_legend_dim` #C9BBA9 | `key_hover` #4A3B32 | 5.69 | 4.5 | ok |
| `lamp_green` #5FD98A | `key` #3A2E27 | 7.36 | 3 | ok |
| `lamp_amber` #F2B544 | `key` #3A2E27 | 7.17 | 3 | ok |
| `lamp_red` #FF6B5E | `key` #3A2E27 | 4.70 | 3 | ok |
| `lamp_green` #5FD98A | `lamp_bezel` #15120F | 10.47 | 3 | ok |
| `lamp_amber` #F2B544 | `lamp_bezel` #15120F | 10.19 | 3 | ok |
| `lamp_red` #FF6B5E | `lamp_bezel` #15120F | 6.68 | 3 | ok |
| `lamp_off` #6E655A | `lamp_bezel` #15120F | 3.26 | 3 | ok |
| `key_edge` #7A6959 | `key` #3A2E27 | 2.50 | — | ok |

A tecla (`key`) sobre a barra escura tem só 1,34:1 de fundo contra fundo; por isso toda tecla leva
o filete `key_edge` (3,3:1 sobre a barra escura, 3,4:1 sobre a clara) e é identificada pela
legenda (11,4:1).

## 3. Tipografia

Só as duas fontes que o egui 0.31 já embute; o executável não ganha nenhum arquivo.

| Família | Arquivo | Peso do arquivo | Licença | Uso |
|---|---|---|---|---|
| `ui` | Ubuntu-Light.ttf | 361 676 bytes (já embutida) | Ubuntu Font Licence 1.0 | texto, controles, títulos |
| `mono` | Hack-Regular.ttf | 309 408 bytes (já embutida) | MIT + Bitstream Vera | rótulos de seção, dados da máquina, atalhos |

| Estilo | Família | Tamanho | Uso |
|---|---|---|---|
| `title` | ui | 18 | título de janela e de diálogo |
| `heading` | ui | 15 | título de página e de painel |
| `body` | ui | 14 | texto e controles (`TextStyle::Body` e `Button`) |
| `small` | ui | 12 | dicas, notas, rodapé (`TextStyle::Small`) |
| `label` | mono | 11, MAIÚSCULAS, espaçamento 1,0 pt, cor `text_muted` | rótulo de seção ("VIDEO", "SLOTS") |
| `data` | mono | 13 | trilha, setor, MHz, caminhos, endereços (`TextStyle::Monospace`) |
| `key` | mono | 10 | "F1" na tecla |

Não há negrito: as duas fontes têm um peso só. A hierarquia vem de tamanho, cor (`text` contra
`text_muted`) e do rótulo em maiúsculas. Onde o código usa `strong()`, passa a usar `heading` ou
`label`. O corpo sobe de 12,5 pt (padrão do egui) para 14 pt porque a Ubuntu Light é fina; em
14 pt ela mantém o contraste percebido nos dois temas. Altura de linha: 1,35 vezes o tamanho.
Textos da interface continuam em inglês, com maiúscula só na primeira palavra ("Save state",
não "Save State"), exceto nomes próprios e os rótulos `label`.

## 4. Espaço, raios e bordas

Escala de 4 pt: 4, 8, 12, 16, 24, 32. Margem interna de janela 16; de grupo 12; entre controles
8; entre grupos 16; botões com 12 x 6 de respiro. Rótulo de campo fica à esquerda, alinhado à
direita numa coluna de largura fixa por página (nada de rótulos que mudam a posição do
controle); a nota de um campo vai embaixo dele, em `small` + `text_muted`.

Raios: tecla 5; controle 4; janela 8; selo 3; barra, barra de estado e tela 0. Bordas: 1 pt.
Sombras: só nas janelas flutuantes, deslocamento (0, 4), desfoque 12, cor `shadow`. Grupos
(`ui.group`) deixam de ter moldura fechada: são um rótulo `label` seguido de uma linha de 1 pt
`border` e do conteúdo.

## 5. Estados

| Estado | Tecla da barra | Botão / combo / campo | Item de lista ou página |
|---|---|---|---|
| normal | fundo `key`, filete `key_edge`, legenda `key_legend` | fundo `field`, contorno `border_strong`, texto `text` | texto `text_muted`, sem fundo |
| hover | fundo `key_hover` | fundo `hover` | fundo `hover`, texto `text` |
| foco (teclado) | anel de 2 pt `accent` afastado 2 pt | o mesmo anel | o mesmo anel |
| pressionado | fundo `key_pressed`, conteúdo desce 1 pt | fundo `pressed` | fundo `pressed` |
| ativo / selecionado | filete inferior de 3 pt em `lamp_green` (Debug ligado, tela cheia, pausa em âmbar) | checkbox e rádio preenchidos em `accent` com marca `on_accent` | fundo `accent_soft`, barra de 3 pt `accent` à esquerda, texto `text` |
| desabilitado | legenda `key_disabled_legend` | texto `text_disabled`, contorno `border`, fundo `window`; sempre com tooltip dizendo o porquê | texto `text_disabled` |
| erro | não se aplica | contorno `error` de 1 pt e, embaixo, ícone + mensagem em `error` | não se aplica |

Botão principal: fundo `accent`, texto `on_accent`; hover clareia 8%, pressionado escurece 8%.
Botão destrutivo (Delete, Eject em confirmação): contorno e texto `error`; só fica preenchido
(`error` + `on_error`) quando é o botão principal de uma confirmação destrutiva.
O anel de foco só aparece com navegação por teclado, nunca por clique.

Mensagens: faixa com fundo `*_soft`, barra de 3 pt à esquerda na cor do tipo, ícone de 16 pt e
texto `text`. Tipos: informação (barra `border_strong`), aviso (`warn`), erro (`error`), sucesso
(`accent`).

## 6. Tamanhos em 100% e 200%

Tudo é medido em pontos; em 200% (`pixels_per_point = 2`) cada ponto vale 2 px e os ícones são
rasterizados de novo no tamanho exato em pixels, nunca ampliados.

| Elemento | Pontos | 100% (px) | 200% (px) |
|---|---|---|---|
| Barra de teclas (largura) | 64 | 64 | 128 |
| Tecla | 52 x 44 | 52 x 44 | 104 x 88 |
| Tecla compacta (altura / ícone) | 26 / 20 | 26 / 20 | 52 / 40 |
| Ícone da tecla | 24 | 24 | 48 |
| Lâmpada na tecla | 10 | 10 | 20 |
| Barra de estado (altura) | 26 | 26 | 52 |
| Ícones da barra de estado, de página e de ação | 16 | 16 | 32 |
| Botão, campo, combo (altura) | 28 | 28 | 56 |
| Checkbox e rádio | 16 | 16 | 32 |
| Ícone de diálogo | 24 | 24 | 48 |
| Diálogo pequeno / de carta (largura) | 400 / 480 | 400 / 480 | 800 / 960 |
| Configuração | 760 x 540 | 760 x 540 | 1520 x 1080 |
| Menor alvo clicável | 24 | 24 | 48 |

Janela de 1280x720 em 100%: a barra de 64 pt deixa 1216 x 694 para a tela, que em escala livre
ocupa 1012 x 694 (1,81x) e em escala inteira 560 x 384 (1x).
Com 1280x720 em 200% a área útil é de 640 x 360 pt: as teclas passam à altura compacta de
26 pt com ícone de 20, somem as legendas `F-n` (ficam no tooltip) e os espaços caem para 2 e 4;
as 11 teclas ocupam 324 pt e cabem nos 334 disponíveis. Se ainda faltar, a barra rola. Janelas
limitam-se a `área - 16 pt` e rolam o corpo, mantendo título e rodapé fixos.

## 7. Movimento

Pouco e curto. Hover e seleção: 80 ms. Abrir janela ou diálogo: 120 ms, só opacidade (sem
escala nem deslize). Lâmpadas acendem na hora e ficam acesas por pelo menos 150 ms para não
cintilar. Nada pisca sozinho além do cursor de texto e do aviso de pausa na tela emulada.
Com `reduce_motion` tudo é instantâneo.

## 8. Padrão de diálogo

```
+--------------------------------------------------+
|  [ícone 24]  Title                          [x]  |   título: `title`, altura 48
|--------------------------------------------------|   linha `border`
|                                                  |
|  Body text in `body`. One idea per paragraph.    |   corpo: margem 16, rola se preciso
|  Detail or consequence in `text_muted`.          |
|                                                  |
|--------------------------------------------------|
|  [Tertiary]                 [Cancel]  [ Primary ]|   rodapé: altura 56, margem 16
+--------------------------------------------------+
```

- **Título**: diz o assunto ("Restart needed", "Drive 1"), nunca repete o nome do programa nem
  o texto do botão. O `x` só existe quando fechar equivale a Cancel.
- **Ícone**: só em aviso (triângulo, `warn`), erro (octógono, `error`) e confirmação destrutiva.
  Janelas de trabalho (Configuração, opções de carta) não têm ícone de tipo.
- **Corpo**: primeiro o que vai acontecer, depois a consequência. Listas (motivos do reinício)
  em `data`. Sem texto centralizado.
- **Rodapé**: botões à direita. O **principal fica na ponta direita**, é o único preenchido e
  responde a Enter; Cancel fica à esquerda dele e responde a Esc. Ação terciária (Reset,
  Apply) à esquerda da janela. O rótulo do principal é o verbo da ação ("Restart", "Eject",
  "Delete job"), e não "OK" ou "Yes", salvo na Configuração (OK / Cancel / Apply mantidos).
- **Confirmação destrutiva**: principal em `error`; o foco inicial fica em Cancel.
- **Modalidade**: avisos, erros e confirmações são modais (`egui::Modal`, véu `scrim`).
  Configuração, Ajuda e menu de drive não são modais.
- **Largura**: 400 (mensagens), 480 (opções de carta), 760 (Configuração). Altura pelo
  conteúdo, até `área - 16`.

## 9. Ícones

Grade de 24, traço de 2, uma cor só (branco, tingido pelo tema na hora de desenhar), com
preenchimentos a 30% de opacidade como segundo tom. Regras completas e lista em
[`assets/ui/README.md`](../../assets/ui/README.md).
