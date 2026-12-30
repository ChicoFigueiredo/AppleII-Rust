# Implementação do tema "Painel Frontal", tela por tela

Issue #122. Para o implementador seguir sem adivinhar. Referências: [`guia-visual.md`](guia-visual.md),
[`tokens.toml`](tokens.toml), [`telas/index.html`](telas/index.html) e os PNGs em [`telas/`](telas/)
(`<id>-dark.png` e `<id>-light.png`). Medidas em pontos do egui. Nomes entre crases são tokens
(`tokens.toml`) ou itens do código. Caminhos relativos a `crates/apple2-rust/src/`.

Regra geral: nenhuma função, opção ou atalho some. Mudam aparência, disposição e, onde
indicado em **Proposta de texto**, um rótulo (cada proposta pode ser recusada sem afetar o
resto). A imagem do Apple II e o papel da impressora não mudam.

## 0. Base comum (módulo `theme`)

1. **Estilo global**, aplicado uma vez e de novo quando o tema muda:
   - `Visuals`: `panel_fill = window`, `window_fill = window`, `extreme_bg_color = field`
     (fundo de `TextEdit`), `faint_bg_color = field` (linhas alternadas), `code_bg_color = field`,
     `window_stroke = 1 pt border`, `window_corner_radius = 8`, `menu_corner_radius = 4`,
     `window_shadow = { offset (0,4), blur 12, spread 0, color shadow }`, `popup_shadow` igual,
     `selection.bg_fill = accent_soft`, `selection.stroke = 2 pt accent` (é o anel de foco),
     `hyperlink_color = accent`, `warn_fg_color = warn`, `error_fg_color = error`,
     `override_text_color = None`.
   - `widgets.noninteractive`: `bg_stroke = 1 pt border` (separadores), `fg_stroke = text`.
   - `widgets.inactive`: `weak_bg_fill = field`, `bg_fill = field`, `bg_stroke = 1 pt border_strong`,
     `fg_stroke = text`, `corner_radius = 4`.
   - `widgets.hovered`: fundo `hover`, `bg_stroke = 1 pt border_strong`, `expansion = 0`.
   - `widgets.active`: fundo `pressed`, `bg_stroke = 1 pt border_strong`, `expansion = 0`.
   - `widgets.open`: como `hovered`.
   - `Spacing`: `item_spacing = (8, 8)`, `button_padding = (12, 6)`, `interact_size = (40, 28)`,
     `window_margin = 16`, `menu_margin = 4`, `icon_width = 16`, `slider_rail_height = 4`,
     `combo_height = 240`, `scroll.bar_width = 6`, `scroll.floating = true`.
   - `animation_time = 0.08`.
   - `text_styles`: Heading 18 (ui), Body 14, Button 14, Small 12, Monospace 13 (mono); e os
     nomeados `TextStyle::Name("heading")` 15, `"label"` 11 mono, `"key"` 10 mono.
2. **Auxiliares** que as telas usam (todas no `theme`):
   - `section(ui, "Video")`: rótulo `label` em maiúsculas (`to_uppercase()` e
     `extra_letter_spacing = 1.0`, cor `text_muted`) seguido de linha de 1 pt `border` até a
     margem; 16 de espaço antes, 10 depois. Substitui `group(...)` de `settings/pages.rs:36-42`.
   - `form_row(ui, "Model:", |ui| ...)`: rótulo alinhado à esquerda numa coluna de 130 pt, cor
     `text_muted`, e o controle em seguida (x = 138). Rótulo mais largo que 130 empurra o
     controle; não quebra nem corta. Substitui os `ui.horizontal` avulsos.
   - `primary_button`, `danger_button`, `icon_button(icon, texto)`.
   - `message_bar(ui, Kind::{Info,Warn,Error,Ok}, texto)`: faixa com barra de 3 pt (seção 5 do
     guia).
   - `dialog(ctx, DialogSpec { title, kind, body, primary, cancel, tertiary })`: o padrão de
     diálogo (seção 8 do guia) sobre `egui::Modal`; Enter aciona o principal (o Cancel, se a
     confirmação for destrutiva), Esc cancela.
   - `tinted_icon(icon, pontos, cor)`: `IconCache::get` + `egui::Image::tint(cor)`. LEDs usam
     `Color32::WHITE`.
3. **Tema**: novo `Settings.ui.theme` = `dark` (padrão) | `light` | `system`, com um combo
   `Theme:` na página Configuration (seção INTERFACE). Efeito imediato, sem OK (como
   `Integer scaling`), mas gravado em `settings.toml`. A Central de Impressoras tem contexto
   egui próprio (`printer_window.rs`): aplicar o mesmo estilo lá.
4. **Ícones**: acrescentar a `Icon` (e a `Icon::ALL`, `name`, `svg`) os arquivos novos listados
   em `assets/ui/README.md`. `IconCache` não muda.
5. **Foco**: o anel só aparece por teclado (comportamento padrão do egui). Toda tecla da barra
   passa a ser focável com Tab e acionável com Espaço ou Enter.

## 1. Janela principal (`ui.rs`, `toolbar.rs`, `overlay.rs`)

PNG: `janela-principal-*.png`, `janela-principal-200-*.png`.

**Barra de teclas** (`SidePanel::left("toolbar")`, `ui.rs:136`):

| | Hoje | Novo |
|---|---|---|
| Largura | 104 | `rail_width` 84; `Frame` com `fill = rail`, margem interna (6, 8), traço direito 1 pt `border` |
| Botão | `ImageButton` de 40 + rótulo e F-n ao lado | tecla de 72 x 50 pintada à mão: retângulo `key`, raio 5, contorno 1 pt `key_edge`; ícone de 24 centrado a 5 do topo, tingido `key_legend`; nome da ação embaixo, em `name` (12), cor `key_legend`; atalho `F1` em `key` (mono 10), cor `key_legend_dim`, no canto superior esquerdo |
| Rótulo ("Help", "Run"...) | texto ao lado | sempre visível embaixo do ícone, também em português ("Impressora" é o mais longo). O tooltip `Help (F1)` continua, com `Run (paused)` na pausa |
| LED do drive | imagem de 12 ao lado do F-n | imagem de 10 no canto superior direito da tecla, a 3 das bordas |
| Espaço | 6 entre todos | 4 dentro do grupo, 12 entre grupos |
| Estados | padrão do egui | hover `key_hover`; pressionada `key_pressed` e conteúdo 1 pt abaixo; sem foco de teclado (o Tab é do Apple); ativa: filete de 2 pt a 1 pt da base, de x+6 a x+66 |

Ordem e grupos: `Machines` (ver seção 1.1; sem atalho) | `Help` | `Run` | `Drive 1`, `Drive 2`, `Swap` | `Full`, `Debug`, `Config` |
**`Save state`, `Load state`** | `Printer` (só com Generic Printer, como hoje).

- **Novos botões**: `Button::SaveState` e `Button::LoadState`, com `Icon::SaveState` e
  `Icon::LoadState`, ações `Action::SaveState` e `Action::LoadState` (já existem, F11 e F12),
  legendas `F11` e `F12`, tooltips `Save state (F11)` e `Load state (F12)`. Ficam fora de
  `Button::ALL` (que continua F1 a F8) para não quebrar `buttons_follow_function_keys`; criar
  `Button::RAIL` com a ordem completa. O seletor de arquivo sugere
  `Save-State-AppleRust-yyyymmdd-hhmmss.star`.
- **Tecla ativa** (filete `lamp_green`): `Debug` com `status.debugger_active`; `Full` não se
  aplica (a barra some em tela cheia); `Config` com a janela aberta; `Help` com a Ajuda aberta.
  `Run` com `status.paused`: filete `lamp_amber`.
- **Printer**: sem atalho; LED `led-read` enquanto `printer_activity`
  estiver ativa, senão `led-off`.
- `drive_rects` continua sendo o retângulo da tecla (alvo de arrastar e soltar). Ao arrastar um
  arquivo sobre a janela, as teclas Drive 1 e Drive 2 ganham o anel `accent`.
- **Altura insuficiente**: altura necessária = 11 x 50 + 5 x 12 + 5 x 4 + 16 = 646 (10 teclas
  sem impressora: 584). Se `ui.available_height()` for menor, usar o modo compacto: tecla de
  72 x 26 (`key_compact`), ícone de 20, sem nome nem atalho, 2 entre teclas e 4 entre grupos,
  margem vertical 4 (11 x 26 + 5 x 2 + 5 x 4 + 8 = 324); se ainda faltar, envolver em
  `ScrollArea::vertical` sem barra visível.
- **Com a tecla Machines** são 12 teclas. Se os grupos a 12 não cabem, passam a 8
  (`KEY_GROUP_GAP_TIGHT`; 1280x720 continua com as teclas nomeadas). Se as compactas não cabem
  (200% em 1280x720), usam 1 entre teclas, 2 entre grupos e margem 2 (`KEY_GAP_TIGHT`).

### 1.1. Máquinas (`machines_dialog.rs`, `machines_dialog/board.rs`, `boards.rs`)

Testes de tela: `tests/machines_screens.rs`; dos desenhos: `tests/boards.rs`. Diálogo de
980 x 680, menor se a janela for menor.

- Esquerda (até 260, fundo `rail`): `list_item` com lâmpada (`led-read` na máquina em uso,
  `led-off` nas outras) e os estados `In use`, `Changed`, `Damaged file`. Embaixo, `New`,
  `Duplicate`, `Rename`, `Delete` e `Restore built-in machines`.
- Direita, em cima: o nome e, quando o lado direito tem pelo menos 620 x 480 pt, as abas
  `Motherboard` e `List` (`widgets::tab`). A escolha fica de uma abertura para a outra. Sem
  espaço (200% em 1280x720, por exemplo) não há abas: só a lista.
- **Motherboard** (padrão): coluna de até 350 com a placa-mãe do Modelo (`boards::board`,
  escala até 0,36 pt por unidade, menor se faltar altura) e, atrás dela, a fila de números dos
  slots (24 x 20); no //e, o selo `AUX` fica junto do conector auxiliar. Clicar no conector, na
  Carta ou no número escolhe o lugar; Tab chega aos números e Enter ou Espaço escolhe. À
  direita, rolando: dica do disco a inserir, Modelo, memória auxiliar e o lugar escolhido
  (`section` com `SLOT n` ou `AUXILIARY SLOT`): nome, a Carta de frente (`boards::card`), o
  texto de `board::about`, `Remove`, os discos (`Choose...`, ejetar) e as Cartas para colocar
  (`card_row`: miniatura, nome e `Add`; a linha inteira é o botão). As que não cabem vão para
  `Do not fit here`, esmaecidas, com o motivo. Ao escolher outro lugar ou colocar uma Carta,
  esse lado volta ao topo, onde a Carta aparece.
- **List**: como antes. Dica, Modelo, memória auxiliar, os oito slots (com `Remove` e, nos
  discos, `Choose...` e ejetar) e as Cartas não colocadas no slot escolhido; as que não cabem
  ficam desabilitadas com o motivo. Tudo pelo teclado.
- As duas vistas mexem no mesmo rascunho e têm o mesmo slot escolhido. O que cabe em cada
  lugar vem de `board::offers`, que só consulta `settings::model` (`all_cards`, `unfit`,
  `slot_choices`, `aux_choices`): nenhuma regra de slot mora na tela.
- Rodapé: `Use this machine` (principal), `Save`, `Cancel`. Trocar, ou salvar uma mudança da
  máquina em uso que pede reinício, abre `Restart needed` com `Save state first...`.

Desenhos: `assets/ui/boards/*.svg`, gerados por `tools/placas/desenhar.py` (ver o README da
pasta). `boards.rs` junta a placa-mãe e as Cartas num SVG só, troca as quatro cores de tema e
rasteriza com `resvg` no tamanho em pixels; a textura fica no cache do `egui::Context` (uma por
combinação de Cartas, tema e escala; o cache recomeça ao passar de 160). Estados de hover,
seleção e foco são pintados pelo egui por cima da textura, sem rasterizar de novo.

Fontes da disposição das placas (consultadas para as medidas; nada foi copiado ou decalcado):
fotos do Apple ][ Plus e do //e abertos na Wikimedia Commons (`Apple-iiplus-inside.jpg`,
`Apple IIe Inside.JPG`), a grade de A a K e de 1 a 14 impressa na placa do ][, e o tamanho da
placa do //e (246,38 x 300,35 mm) citado no fórum Applefritter a partir do desenho da
ReactiveMicro. Para as Cartas de processador, `docs/cartas/*.md`.

**Barra de estado** (`TopBottomPanel::bottom("status")`): altura exata 26, `fill = rail`, traço
superior 1 pt `border`, texto `small` (12). Segmentos separados por linha vertical de 1 pt
`border`, com 12 de respiro de cada lado, nesta ordem:

1. Caps Lock (só nos modelos com a tecla): ícone de 16 (`caps-on` tingido `accent`, `caps-off`
   tingido `text_disabled`) + `CAPS` em `label`. Tooltip `Caps Lock`.
2. `1.02 MHz` em mono 12 (hoje `status_line`: `{:.2} MHz`).
3. Modo de vídeo (`status.video`), texto normal.
4. Selo de modo, só quando houver: `PAUSED`, `DEBUGGER`, `MAX SPEED` ou a velocidade
   (`2.0x`), em `label` dentro de contorno de 1 pt, raio 3, cor `warn`.
5. Um segmento por drive: `D1` em `label`, LED de 12 (`toolbar::led_icon`), `T17 S05` em mono
   (trilha e setor com dois dígitos; `S??` quando desconhecido), nome da imagem em texto
   normal (cortado com reticências no meio se passar de 240 pt; tooltip com o nome inteiro) e,
   se protegido, o ícone `lock` de 14 no lugar de `[WP]`. Sem disco: `empty` em mono
   `text_muted`. Sem drive: `-`.
6. `audio underruns: N`, só quando N > 0, cor `warn`.
7. Mensagem (`self.message`) alinhada à direita, cor `text_muted`, cortada à esquerda se não
   couber.

`toolbar::drive_text` e `status_line` ficam para o título e os testes; a barra passa a montar
os segmentos a partir de `EmuStatus`. Manter os textos dos testes existentes.

**Tela** (`CentralPanel`): sem mudança (preto, `fit_scale`).

**Overlay** (`overlay.rs`): trocar as cores fixas pelas lâmpadas: `led_color` (linhas 115-117)
para `lamp_off`, `lamp_green`, `lamp_red`; destaque amarelo (linha 149) para `lamp_amber`. Em
tela cheia o LED passa a usar os ícones `led-*` de 12 (forma além da cor).

**Diálogo Reboot** (`reboot_window`, `ui.rs:295`): ver seção 8.
**Benchmarks**: `dialog` sem ícone; durante a medição só o texto e o `spinner`, sem botões;
relatório em `data` com botão principal `OK`.

## 2. Configuração (`settings/mod.rs`, `pages.rs`)

PNG: `config-configuration-*.png`, `config-configuration-2-*.png`, `config-input-*.png`,
`config-sound-*.png`, `config-slots-*.png`, `config-advanced-*.png`.

| | Hoje | Novo |
|---|---|---|
| Tamanho | largura padrão 520, altura pela área | 760 x 540 (`settings`), limitado a `área - 16`; mínimo 560 x 320; redimensionável |
| Páginas | fila de `selectable_value` no topo (`mod.rs:259-263`) | lista vertical à esquerda (`SidePanel` interno de 168, `fill = rail`): item de 32 de altura, ícone `page-*` de 16 + nome; selecionado: fundo `accent_soft`, barra de 3 pt `accent` à esquerda, ícone `accent`. Setas para cima e para baixo trocam de página; Ctrl+Tab também |
| Título | "Configuration" | igual, em `title`; `x` = Cancel |
| Corpo | `ScrollArea` | `ScrollArea` com margem 16; título fixo em cima, rodapé fixo embaixo |
| Rodapé | `OK`, `Cancel`, `Apply` à esquerda | altura 56: `Apply` à esquerda; à direita `Cancel` e `OK` (principal, Enter). Esc = Cancel |
| Erros | lista vermelha acima do rodapé (`mod.rs:273`) | `message_bar(Error)` acima do rodapé, uma linha por erro, e o item da página com erro ganha um ponto `error` de 6 pt à direita do nome |
| Grupos | `ui.group` com moldura | `section` (rótulo + linha) |
| Linhas | rótulo + controle soltos | `form_row` com coluna de rótulos de 130; checkboxes começam na margem esquerda (x = 0), em uma ou duas colunas |

Páginas (rótulos e ordem dos controles como hoje, salvo indicação):

- **Configuration**: `Model:` (combo 220) + `Confirm reboot` na mesma linha; `Master volume`
  (slider até a margem). Seção VIDEO: `Mode:` (combo 220) + `Monochrome color…` com o seletor de
  cor (desabilitados fora de "Monochrome (Custom)"); os 5 checkboxes em duas colunas
  (`ui.columns(2)`), o mais longo (`Full-screen: show drive/keyboard status`) em linha própria.
  Seção WINDOW AND FULL SCREEN: `Window scale` (slider 1 a 4 com o valor `2x` em mono à
  direita) e os 5 checkboxes em duas colunas. Seção EMULATION SPEED CONTROL: 2 checkboxes, 2
  rádios, slider com o valor (`1.0 MHz`, `Fastest`) em mono à direita e, embaixo, a régua
  `0.5 1.0 2.0 3.0 Fastest` em mono 11 **alinhada à escala** (posições 0, 1/7, 3/7, 5/7 e 1
  da largura do slider, que vai de 0,5 a 4,0). Seção INTERFACE (nova): `Theme:` combo
  `Dark` / `Light` / `Follow system`; `Language:` combo
  `Follow the system` / `Português` / `English`. Fim: `Reset all to default`.
- **Input**: seção JOYSTICK CONTROL (2 combos de 220; `X-trim:` e `Y-trim:` na mesma linha,
  campos de 64; 6 checkboxes em duas colunas); seção KEYBOARD; seção CLIPBOARD com
  `Paste from clipboard` e a nota `Shift+Insert during emulation`.
- **Sound**: seção OUTPUT: slider, 3 checkboxes, e a nota final vira `message_bar(Info)`.
- **Slots**: ver seção 3.
- **Advanced**: seção SAVE STATE (`Filename:` em linha própria e, embaixo, o campo ocupando a largura +
  `Browse…` + `Clear`, para caber `Save-State-AppleRust-yyyymmdd-hhmmss.star` inteiro; `Save
  state on exit`; botões `Save state` e `Load state` com os ícones e os atalhos `F11` e `F12`
  como selos de tecla); seção MACHINE (`Clone:`, `Game I/O connector:`, `No-Slot clock`, o
  checkbox do F8 da Freeze, `CiderPress path:`); seção TOOLS (`Benchmark emulator`, `Import
  AppleWin settings…` e o resultado da importação como `message_bar`); recolhíveis `Custom
  ROMs` e `New disk images` (cabeçalho no estilo `section`, com o triângulo do egui).
  O filtro do seletor de save state passa a incluir `star` na frente: `Save states`: star,
  aws.yaml, yaml, json.

Controle desabilitado sempre com `on_disabled_hover_text` dizendo o motivo (`Only for clone
models.`, `Only when a joystick uses the keyboard.`, `Apple ][ and ][+ only.`).

**Proposta de texto**: maiúscula só na primeira palavra (`Master volume`, `Reset all to
default`, `Paste from clipboard`, `Save state`, `Benchmark emulator`, `50% scan lines`).

## 3. Slots e opções de um Módulo de Carta (`pages.rs:388-453`, `options.rs`)

PNG: `config-slots-*.png`, `config-modulo-de-carta-*.png`.

**Página Slots**: cabeçalho `SLOTS` em `label`; à direita, quando o rascunho difere do
aplicado, `N change(s) restart the machine when applied` com o ícone `dlg-warning` de 14, cor
`warn`. Depois 9 linhas de 28 com 6 de espaço:

| Coluna | Largura | Conteúdo |
|---|---|---|
| Slot | 72 | `SLOT 0` a `SLOT 7`, `SLOT AUX` em mono 13, `text_muted` (cor `warn` se a linha mudou) |
| Carta | 280 | o combo de hoje (mesmos itens e regras) |
| Opções | automática | botão `Options…` com o ícone `setup`; desabilitado com tooltip `This card has no options.` |
| Estado | resto | selo `CHANGED` (contorno `warn`) quando difere do aplicado |

Fim: `Reset to default` e a nota de reinício em `small`.

**Proposta de texto**: o botão `...` passa a `Options…` (mesma função).

**Diálogo de carta** (todas as cartas, `options.rs:100`): `dialog` de 480, modal sobre a
Configuração (véu `scrim`), título = nome da carta seguido de `SLOT n` em mono `text_muted`
(hoje o título não diz o slot). Rodapé `Cancel` / `OK` (principal). Conteúdo em `form_row`
com coluna de 130 e `section` no lugar dos `group`. Se a carta estiver em `restart_reasons`,
`message_bar(Warn)` no fim: `Changing this card restarts the machine when the configuration is
applied.`

**Formulário declarativo de Módulo** (`options.rs:423-485`): Bool = checkbox; Int = rótulo +
`DragValue` de 64; Choice = rótulo + combo de 220; Path = linha de caminho. Depois, se houver
ROM, a seção `ROMS` com uma **linha de ROM** por soquete, em três linhas:

1. nome do soquete (`Empty socket`, sem a frase entre parênteses), o selo `EMBEDDED` (contorno
   `border_strong`) ou `CUSTOM` (contorno `warn`) e, à direita, `4096 bytes (2732) · not the
   original` em mono 12 `text_muted`, vindo de `std::fs::metadata` e da tabela de tamanhos do
   Módulo;
2. campo de caminho em mono ocupando a largura (placeholder `(none)`) + `Browse…` (ícone
   `folder`) + `Clear` (só com caminho);
3. nota `small`: `Accepts 2K (2716) or 4K (2732) images. Clear returns to the card as shipped`
   + `: no ROM in this socket.` ou `: the embedded ROM.`, conforme o Módulo declarar.

Arquivo ausente ou de tamanho errado: contorno `error` no campo e a mensagem em `error` no
lugar da nota, já ao escolher (hoje só aparece ao aplicar).

O mesmo componente de linha de ROM serve a `Custom ROMs` da página Advanced
(`pages.rs:85-118`).

## 4. Ajuda (`help.rs`)

PNG: `ajuda-*.png`.

- Janela 860 x 560 como hoje; título `Ajuda` em `title` com `Manual do AppleII-Rust` em
  `body` + `text_muted` ao lado (hoje `Ajuda - Manual do AppleII-Rust`). Esc e F1 fecham.
- Coluna esquerda de 230 com `fill = rail`: busca (campo de 28, hint `Buscar no manual...`,
  Ctrl+F foca) e o sumário. Capítulo: linha de 26, `text_muted`; o atual com fundo
  `accent_soft` e barra `accent`; seções do capítulo atual em `small`, recuo 28, a visível em
  `accent`. Resultados de busca: capítulo em `label`, trecho em `small`, termo em `accent`.
- Conteúdo: margem (24, 16); H1 26, H2 18, H3 15 (hoje 26 / 20 / 16); parágrafo `body`; código
  e blocos em `data` sobre `field`.
- **Tabelas** (`help.rs:581`, hoje texto monoespaçado): `egui::Grid` listrada com cabeçalho em
  `label` e linha de 1 pt embaixo. Nas tabelas de atalhos, cada tecla vira um selo de tecla
  (fundo `key`, contorno `key_edge`, texto `key_legend` em mono 12, raio 3, respiro (5, 0)),
  separando por `+` e ` / `.
- Acrescentar ao capítulo 03 as teclas `Save state` e `Load state` da barra e a extensão
  `.star` (capítulo 09).

## 5. Discos (`disk_ui.rs`)

PNG: `discos-*.png`.

- Mesma `egui::Window`, mas **ancorada à tecla**: canto superior esquerdo em
  (`rail_width` + 8, topo da tecla do drive), largura 400, sem redimensionar. Esc fecha.
- Cabeçalho (fundo `field`, respiro (12, 10)): LED de 12 do drive, nome da imagem em mono (ou
  `empty` em `text_muted`), `lock` se protegido, e `T17 S05` à direita. Substitui a linha
  `Disk: {nome}`.
- Itens como linhas de menu de 28 (ícone de 16 `text_muted` + texto + atalho em mono 11 à
  direita), hover com fundo `hover`, na ordem de hoje: `Insert disk image…` (`folder`, `F3`
  ou `F4`), `Insert disk image (read only)…` (`lock`), `Eject` (`eject`), checkbox `Write
  protected`, `Swap drives` (`drive-swap`, `F5`), separador, `INSERT RECENT` em `label` com
  os nomes em mono (até 10; o submenu vira lista direta; vazio: `(none)`), separador,
  `Create new disk…` (expande no lugar como hoje, com `section`, rádios, combo e os botões
  `Cancel` / `Create and insert` (principal)).
- Erro (`Cannot create ...`): `message_bar(Error)` no pé.
- Hard disks: `HARD DISKS (SLOT 7)` em `label`; linhas `HDD n` (mono `text_muted`) + nome em
  mono + `Select…` e, com imagem, `Unplug` (`eject`) como botões de 24. Mostrar só as linhas
  com imagem e a primeira vazia; o resto atrás de `Show all` (hoje são sempre 8 linhas).

## 6. Central de Impressoras (`printer_window.rs`, `printer_panels.rs`, `printer_hub.rs`)

PNG: `central-de-impressoras-*.png`. Janela nativa própria de 960 x 720; textos em português,
como hoje (desde a #125, também em inglês). Aplicar o mesmo `theme` ao contexto egui dela. Mínimo sugerido 720 x 480.

- **Faixa de estado** (`printer_panels.rs:168-193`): altura 36, `fill = rail`. À esquerda o
  LED de 12 e `Impressora {estado}` em `heading`, detalhe em `text_muted`. À direita os pares
  `APPLE II`, `PERFIL`, `TRANSPORTE` (rótulo em `label`, valor em `body`). Estado por forma e
  cor, no lugar da bolinha colorida de `printer_panels.rs:156-165`:

  | Estado | Ícone |
  |---|---|
  | desligada | `led-off` |
  | online, concluído | `led-read` |
  | recebendo, aguardando | `led-protected` (âmbar com barra) |
  | erro | `led-write` (vermelho, quadrado) |

- **Configuração**: os 6 combos com rótulo `text_muted`, numa `Grid` de 3 pares por linha
  (rótulo + combo que ocupa a coluna); a nota embaixo em `small`.
- **Ações**: botões com ícone de 16: `Salvar PDF…` (`print-save-pdf`), `Salvar RAW…`
  (`print-save-raw`), separador vertical, `Concluir trabalho` (`print-finish`), `Cancelar
  trabalho` (`print-cancel`, estilo destrutivo de contorno). Tooltips de desabilitado como
  hoje.
- **Abas**: `Visualização` | `Arquivo de impressões`, altura 32, a ativa com barra de 3 pt
  `accent` embaixo.
- **Lista de trabalhos** (220): `TRABALHOS` em `label`; cada item em duas linhas: título
  (13, cortado) e, em `small`, LED de 10 + estado. Selecionado: `accent_soft` + barra.
- **Barra da prévia** (altura 40): botões de 24 com `nav-first`, `nav-prev`, `Página 1 de 3`,
  `nav-next`, `nav-last`, separador, `zoom-out`, campo de % em mono (56), `zoom-in`,
  `Ajustar à largura` (`fit-width`; ligado: fundo `accent_soft`, contorno `accent`). Os
  glifos Unicode de hoje saem; tooltips e atalhos iguais.
- **Fundo da prévia**: `rail`. Papel, tinta, furos, picote e a sombra de 3 px: sem mudança.
- **Arquivo de impressões**: tabela com cabeçalho em `label`, linhas alternadas `field`, a
  selecionada `accent_soft`; datas em mono. Detalhe: `form_row` com coluna de 80; `Reimprimir`
  com `print-reprint`; `Apagar trabalho…` com `print-delete`, destrutivo.
- **Mensagens** (`printer_panels.rs:761`): `message_bar` (Ok ou Error), a mais recente em
  cima, com um `x` para dispensar.
- **Diálogos**: seção 8.

## 7. Depurador (`debug_view.rs`)

PNG: `depurador-*.png`. A grade de 80 x 48 continua desenhada na área da tela, com as cores do
depurador; não é tema. A moldura só indica o modo: tecla `Debug` com o filete aceso e o selo
`DEBUGGER` na barra de estado.

## 8. Avisos, erros e confirmações

PNG: `dialogo-confirmacao-*.png`, `dialogo-aviso-*.png`, `dialogo-erro-*.png`. Todos pelo
`theme::dialog`, modais, largura 400 (440 quando há lista ou caminho).

| Diálogo | Onde | Ícone | Título | Botões (o último é o principal) |
|---|---|---|---|---|
| Reiniciar | `ui.rs:295` | `dlg-question`, `error` | `Reboot the Apple II?` | `Cancel` (foco inicial), `Reboot` (destrutivo) |
| Reinício pela configuração | `mod.rs:302-333` | `dlg-warning`, `warn` | `Restart needed` | à esquerda `Save state first…`; `Cancel`, `Restart` |
| Reset Configuration | `mod.rs` | `dlg-warning` | `Reset configuration?` | `Cancel`, `Reset` |
| Reset dos slots | `mod.rs` | `dlg-question` | `Reset slots?` | `Cancel`, `Reset` |
| Falha de save ou load state | `emu.rs:579, 591` | `dlg-error`, `error` | `Save state failed` / `Load state failed` | à esquerda `Choose another file…`; `OK` |
| Cancelar trabalho | `printer_panels.rs:653` | `dlg-question`, `error` | `Cancelar o trabalho?` | `Voltar` (foco), `Cancelar trabalho` (destrutivo) |
| Apagar trabalho | `printer_panels.rs:660` | `dlg-warning`, `error` | `Apagar trabalho?` | `Voltar` (foco), `Apagar` (destrutivo) |
| Salvar PDF | `printer_panels.rs:693` | nenhum | `Salvar PDF` | `Cancelar`, `Escolher arquivo…` |

- Corpo: os textos de hoje. A lista de motivos do reinício (`. Slot 5: Empty -> Phasor`) vai
  em `data` numa caixa `field` com barra de 3 pt `warn`, uma linha por motivo, sem o ponto
  inicial. Mensagens de erro do sistema vão em `data` numa caixa `error_soft` com barra
  `error`, com quebra de linha.
- A falha de save ou load state continua indo também para a barra de estado.
- **Proposta de texto**: `Yes` / `No` passam ao verbo (`Reboot` / `Cancel`); `Save state
  first…` é função nova e opcional (abre o salvar estado e volta ao diálogo).

## 8.1. Dois idiomas (issue #125)

- Todo texto de tela vem de `lang.rs`. `tests/lang_texts.rs` reprova um texto escrito direto no
  código; as exceções, com o motivo, estão no próprio teste.
- O título traduzido não serve de id: os diálogos usam `Dialog::id`, a rolagem da Configuração usa
  `Page::name()` (em inglês, o mesmo de `APPLE2_RUST_OPEN_DIALOG`) e os recolhíveis têm `id_salt`.
- `UiState` aplica o idioma quando a preferência muda, inclusive a que está sendo provada na
  Configuração aberta. A janela da Central e o título da janela principal são reescritos.
- Nos testes, `lang::isolate_thread` dá a cada thread o seu idioma.
- PNGs nos dois idiomas: `UI_SCREENS_OUT=<pasta> cargo test -p apple2-rust --test ui_screens`.

## 9. Conferência

| Critério da issue | Como conferir |
|---|---|
| CA-01 | nenhum `Color32::from_rgb`, `from_gray` ou tamanho de fonte fora do `theme` (exceto papel e tinta da impressora e a grade do depurador) |
| CA-02 | `cargo test -p apple2-rust --test icons` com os ícones novos em `Icon::ALL` |
| CA-03 | comparar com os PNGs de `telas/` usando `APPLE2_RUST_OPEN_DIALOG` e `APPLE2_RUST_PRINTER_DEMO=1` |
| CA-04 | conformidade 774/5/0; testes de `toolbar.rs` e `actions.rs` intactos |
| CA-05 | dentro dos diálogos, Tab percorre os controles com anel visível; fora deles vai para o Apple e não foca a barra; 1280x720 em 100% e em 200% (teclas compactas, janelas com rolagem); contraste na tabela do guia |

## 10. Diferenças aceitas e pendências

O código difere do desenho nestes pontos, aceitos na revisão da #122:

- Opções de um Módulo de Carta com caminho de arquivo: 620 de largura (no desenho, 480); o
  combo da página Slots tem 240 (no desenho, 280).
- Tooltip do drive na barra de estado: continua o texto antigo (`Drive 1: T17...`).

Pendente:

- `Choose another file…` no diálogo de falha ao salvar ou carregar estado.
- Ctrl+F na Ajuda.
- Ponto de erro ao lado da página da Configuração que tem erro.
- `x` para dispensar uma mensagem da Central de Impressoras.
- Configuração redimensionável.
- Central de Impressoras em 640x360 pt: duas mensagens deixam pouco espaço para a prévia.
- `Printer` não tem atalho: sem mouse, a Central só abre sozinha, no primeiro byte impresso.
