# Desenhos da placa-mãe e das Cartas

**Origem:** desenho próprio do apple2-rust (issue #130), feito de medidas e não de fotos ou de
desenhos de terceiros. Não usam a maçã, o arco-íris nem outra marca gráfica; nomes de chip e de
modelo aparecem como texto técnico. **Licença:** GPL-2.0-or-later, como o restante do projeto.

Aparecem na tela **Máquinas** (`crates/apple2-rust/src/machines_dialog/board.rs`): a placa-mãe do
Modelo com as Cartas encaixadas e, ao lado, a Carta do slot escolhido em tamanho maior.

## De onde vêm

Os SVG desta pasta são **gerados** por [`tools/placas/desenhar.py`](../../../tools/placas/desenhar.py)
(Python 3, sem dependências). Para mudar um desenho, mude o script e rode:

```sh
python3 tools/placas/desenhar.py
```

O programa embute os arquivos com `include_str!` (`crates/apple2-rust/src/boards.rs`), monta a
placa-mãe com as Cartas, rasteriza com `resvg` no tamanho exato em pixels e guarda a textura. Uma
textura por combinação de Cartas, tema e escala; nada é rasterizado a cada quadro.

## Sistema de desenho

- **Unidade:** um centésimo de polegada. A placa do ][ / ][ Plus tem 875 x 1440 (8,75 x 14,4
  pol.) e a do //e 970 x 1182 (9,7 x 11,82 pol.). Pinos a cada 10, slots a cada 80 (][) ou 78
  (//e). O fundo do computador fica em cima e o teclado embaixo.
- **Vista:** a placa-mãe é vista de cima. Uma Carta sozinha é vista de frente, com os
  componentes para cá, o pente embaixo e o fundo do computador à direita. Encaixada, a mesma
  Carta aparece em pé, vista de cima e um pouco da direita (para onde os componentes olham): o
  comprimento desce pela tela e a altura vai para a esquerda, reduzida a 24% (`LEAN`). Assim ela
  ocupa a faixa entre o seu conector e o do slot vizinho, que continua à vista.
- **Letras:** um alfabeto de traço único, numa grade de 4 x 6, desenhado no próprio script. Não
  há `<text>` nem fonte embutida. Na Carta encaixada as letras somem (não seriam lidas).
- **Limites (o teste `boards` confere):** SVG simples, sem `<style>`, classes, `<text>`, imagens,
  `<use>` nem referências externas; até 24 KiB por arquivo; só as cores da tabela abaixo.
- **Grupos:** `art` (o desenho), `text` (as letras), `tab` (o pente, só nas Cartas) e, na placa
  do //e, `cpu-6502` e `cpu-65c02` (o programa mostra o do Modelo). Nas Cartas, `data-tab` e
  `data-base` dizem onde fica o meio do pente e onde o corpo termina: é por ali que a Carta
  encaixa no conector.

## Cores

As quatro primeiras mudam com o tema (o programa troca o texto do SVG); as outras são fixas, como
as teclas e as lâmpadas. Valores em `docs/ui/tokens.toml`, seção `[boards]`.

| Papel | Escuro | Claro | Token |
|---|---|---|---|
| placa-mãe | #24402F | #CFE3D0 | `accent_soft` |
| Carta | #39764F | #98BBA1 | `accent_soft` com 35% (escuro) ou 30% (claro) de `accent` |
| serigrafia e trilhas | #EDE6D8 | #27221C | `text` |
| contorno da placa-mãe | #857B6C | #857A64 | `border_strong` |
| chip | #15120F | | `lamp_bezel` |
| borda de chip, soquete vazio | #7A6959, #3A2E27 | | `key_edge`, `key` |
| legenda de chip | #F4EEE2 | | `key_legend` |
| pinos, metal | #C9BBA9, #6E655A | | `key_legend_dim`, `lamp_off` |
| contatos dourados | #F2B544 | | `lamp_amber` |
| chaves DIP, LED vermelho | #FF6B5E | | `lamp_red` |
| LED verde | #5FD98A | | `lamp_green` |

## Arquivos

| Arquivo | Desenho |
|---|---|
| `motherboard-ii.svg` | Apple ][ e ][ Plus (e Pravets 82, 8M, Base 64A): slots 0 a 7, 6502 deitado em H6-H9, as seis ROMs na fileira F, 48K de RAM no quadro branco, soquete do teclado, GAME I/O, cassete, vídeo, fonte; grade de A a K e de 1 a 14 |
| `motherboard-iie.svg` | Apple //e (e Pravets 8A, TK3000 //e): slots 1 a 7, conector auxiliar entre o 3 e o 4, CPU, MMU, IOU, ROMs CD e EF, ROM de vídeo, 64K de RAM na frente, teclado (AY-3600) e teclado numérico, DB-9 de jogos, cassete, vídeo, fonte |
| `card-empty.svg` | o conector vazio, ampliado |
| `card-onboard.svg` | o que já vem na placa-mãe (a Language Card do //e) |
| `card-generic.svg` | Carta sem desenho próprio |
| `card-<id>.svg` | uma por Carta do catálogo, pelo `id` do Módulo de Carta: `diskii`, `hdc`, `parallel`, `mouse`, `languagecard`, `saturn`, `ssc`, `fourplay`, `snesmax`, `mockingboard`, `phasor`, `sam`, `uthernet`, `uthernet2`, `vidhd`, `z80`, `std80`, `ext80`, `rw3`, `clock`, `echo`, `megaaudio`, `sdmusic`, `breakpointcard`, `themill`, `applicard`, `ad8088` |

As Cartas com processador próprio trazem o chip com o nome: `Z80` (SoftCard), `Z80B`
(Appli-Card), `8088` (AD8088) e `6809` (The Mill).

## Carta nova

Uma Carta registrada em `apple2-cardkit` sem `card-<id>.svg` aparece com `card-generic.svg` (o
teste `every_card_of_the_catalogue_has_a_drawing` garante que toda Carta acha um desenho, e
avisa quando uma do catálogo cai no genérico). Para dar um desenho a ela: escreva `card_<id>` em
`desenhar.py`, inclua em `CARDS`, rode o script e acrescente o nome à lista `arts!` de
`boards.rs`. O texto do que a Carta faz vai em `lang.rs` (`about_<id>`) e em
`machines_dialog/board.rs` (`about`).

## Fidelidade

A disposição segue as placas reais (ver `docs/ui/implementacao.md`, seção 1.1, para as fontes),
mas é um esquema: a lógica TTL aparece como chips sem nome, as posições são aproximadas ao
décimo de polegada e os componentes passivos quase todos ficam de fora. As Cartas de terceiros
mostram os chips principais e os conectores que as identificam, não a disposição exata de cada
fabricante.

## Teste

`cargo test -p apple2-rust --test boards` valida todos os arquivos (subconjunto de SVG, cores,
tamanho) e os rasteriza; com `BOARDS_OUT=<dir>` grava as pranchas `placa-mae.png` e `placas.png`
nos dois temas.
