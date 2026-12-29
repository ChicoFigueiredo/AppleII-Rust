# Ícones da interface

**Origem:** desenho próprio do apple2-rust (issue #122, tema "Painel Frontal"; ver
`docs/ui/guia-visual.md`). Não derivam mais dos bitmaps do AppleWin e não usam a maçã, o
arco-íris de seis listras nem outra marca. **Licença:** GPL-2.0-or-later, como o restante do
projeto.

Fonte da verdade: `assets/ui/toolbar/*.svg` (embutidos com `include_bytes!` em
`crates/apple2-rust/src/icons.rs`; rasterizados com `resvg` por tamanho de pixel e cacheados) e
`assets/ui/app-icon.svg` (ícone do programa).

## Sistema de desenho

- **Grade:** `viewBox="0 0 24 24"`, área viva de 2 a 22 (margem de 2), formas em coordenadas
  inteiras ou em meios.
- **Traço:** 2 de espessura (1,5 em detalhes internos), pontas retas (`butt`), junções em
  esquadro (`miter`), cantos chanfrados a 45 graus em vez de curvas.
- **Cor:** tudo em **branco puro `#FFFFFF`**, uma cor só. Quem dá a cor é o código, com
  `egui::Image::tint(cor do tema)`: `key_legend` nas teclas, `text` ou `text_muted` em janelas,
  `accent`, `warn` e `error` nos estados. O segundo tom é o mesmo branco a 30% de opacidade.
  **Sem `tint`, os ícones só aparecem sobre fundo escuro** (as teclas da barra são escuras nos
  dois temas; páginas e ações precisam do `tint` no tema claro).
- **Exceções com cor própria (não tingir, `tint` = branco):** os quatro LEDs, que trazem o
  próprio engaste escuro e por isso valem sobre qualquer fundo, e o ícone do programa.
- **Limitações (o teste `icons` confere):** SVG simples, sem `<style>`, classes, `<text>`,
  imagens, `<use>` nem referências externas; letras e números são caminhos; menos de 8 KiB.
- **Tamanhos:** desenhados para 16, 24, 32, 48 e 64 px. Usos: 24 pt na tecla, 16 pt na barra
  de estado, nas páginas e nas ações, 24 pt nos diálogos, 10 a 12 pt nos LEDs.

## Barra de teclas

| Arquivo | Uso |
|---|---|
| `machines.svg` | Máquinas salvas (sem atalho): dois computadores sobrepostos |
| `help.svg` | F1 (Ajuda) |
| `run.svg` | F2 (Reiniciar): símbolo de liga em octógono, para Apple ][/][+/J-Plus/IIe |
| `run-pravets.svg` | F2 nos Pravets 82/8M/8A (o mesmo símbolo com um "П") |
| `run-tk3000.svg` | F2 no TK3000 //e (com "TK") |
| `run-base64a.svg` | F2 no Base64A (com "64") |
| `drive1.svg`, `drive2.svg` | F3/F4: disquete de 5,25" com o número |
| `drive-swap.svg` | F5 (trocar drives) |
| `fullscreen.svg` | F6 (tela cheia) |
| `debug.svg` | F7 (depurador) |
| `setup.svg` | F8 (configuração): bloco de chaves DIP |
| `printer.svg` | Central de Impressoras |
| `save-state.svg` | F11 (salvar estado): chip com seta para baixo |
| `load-state.svg` | F12 (carregar estado): chip com seta para cima |

## LEDs e Caps Lock

O estado nunca depende só da cor: cada LED tem uma forma diferente.

| Arquivo | Estado | Forma | Cor |
|---|---|---|---|
| `led-off.svg` | parado | anel vazado | cinza #6E655A |
| `led-read.svg` | leitura / atividade | disco cheio | verde #5FD98A |
| `led-write.svg` | gravação | quadrado cheio | vermelho #FF6B5E |
| `led-protected.svg` | leitura de disco protegido | disco com barra (sinal de "proibido") | âmbar #F2B544 |

| Arquivo | Uso |
|---|---|
| `caps-off.svg` | Caps Lock desligado: tecla vazada com seta em contorno (tingir com `text_disabled`) |
| `caps-on.svg` | ligado: tecla cheia com a seta recortada (tingir com `accent`) |
| `caps-on-lat.svg` | ligado, alfabeto latino ("L" recortado; ainda não usado, como no AppleWin) |
| `caps-on-p8.svg` | ligado nos Pravets ("C" recortado) |

## Páginas da configuração (16 pt)

| Arquivo | Página |
|---|---|
| `page-configuration.svg` | Configuration (monitor) |
| `page-input.svg` | Input (joystick) |
| `page-sound.svg` | Sound (alto-falante) |
| `page-slots.svg` | Slots (carta com conector de borda) |
| `page-advanced.svg` | Advanced (chip) |

## Central de Impressoras (16 pt)

| Arquivo | Ação |
|---|---|
| `print-save-pdf.svg` | Salvar PDF |
| `print-save-raw.svg` | Salvar RAW (folha com "01") |
| `print-finish.svg` | Concluir trabalho |
| `print-cancel.svg` | Cancelar trabalho |
| `print-reprint.svg` | Reimprimir |
| `print-delete.svg` | Apagar trabalho |
| `nav-first.svg`, `nav-prev.svg`, `nav-next.svg`, `nav-last.svg` | páginas da prévia |
| `zoom-in.svg`, `zoom-out.svg`, `fit-width.svg` | zoom da prévia |

## Diálogos e ações comuns

| Arquivo | Uso |
|---|---|
| `dlg-warning.svg` | aviso (triângulo; `warn`) |
| `dlg-error.svg` | erro (octógono com X; `error`) |
| `dlg-info.svg` | informação (quadrado com "i") |
| `dlg-question.svg` | confirmação (quadrado com "?") |
| `eject.svg` | ejetar disco, desplugar HDD |
| `lock.svg` | disco protegido contra gravação |
| `folder.svg` | Browse... |

## Ícone do programa

`assets/ui/app-icon.svg` (viewBox 64): frente bege do gabinete, tela escura com o prompt `]` e o
cursor em verde fósforo, três teclas castanhas e a lâmpada de ligado. Dele saem
`packaging/icons/apple2-rust-{16,24,32,48,64,128,256,512}.png`, `apple2-rust.ico` e
`apple2-rust.icns` (o ícone de documento `disk.*` não foi redesenhado).

## Teste

`cargo test -p apple2-rust --test icons` valida e renderiza os ícones de `Icon::ALL` em
24/48/128 px; com `ICONS_OUT=<dir>` salva PNGs e uma folha de contato. Os arquivos novos
(`save-state`, `load-state`, `page-*`, `print-*`, `nav-*`, `zoom-*`, `fit-width`, `dlg-*`,
`eject`, `lock`, `folder`) entram no teste quando forem acrescentados a `Icon`.
