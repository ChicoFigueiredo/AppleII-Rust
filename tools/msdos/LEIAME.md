# Disco base de MS-DOS 2.0 da AD8088

`montar.py` gera `assets/msdos/msdos-base.hdv.gz`: um volume ProDOS de 2,25 MB (68 KB comprimido) que dá a partida direto em `C>`, sem nada da Apple. Licenças em [assets/msdos/LICENSES.md](../../assets/msdos/LICENSES.md).

## Origem

- **Port:** MS-DOS 2.0 "Reboot Camp '83", de Seth Kushniryk (MIT), commit `b30e388e8c0adce8e810c99ad411e0d6e3a7b868`, descrito em <https://sethkush.com/post/2026/03/12/ms-dos-2.0-on-the-apple-iie/>. Traz o fonte do MS-DOS 2.0 publicado pela Microsoft (MIT), o BIOS e o bridge 6502.
- **[port.patch](port.patch):** o driver de `PRN`/`LPT1` e a INT 17h (`bios/io.asm`), o comando `$2B` de impressão e a procura da Carta que não escreve em impressora nem serial (`bridge/bridge.s`), a unidade D: desligada e as mensagens de saída. Também corrige o `PRINT`, que só aceitava o DOS até a versão 2.00 (`dos/source/PRINT.ASM`), e o `RECOVER`, que o `build.py` gerava como EXE embora o fonte seja de um COM (as mensagens saíam ilegíveis e o programa travava). O fonte tem CRLF; o Git guarda o patch sem converter.
- **[carregador/](carregador):** substitui `PRODOS` e `BASIC.SYSTEM`. `boot.s` é o bloco 0: a ROM da Carta de disco rígido o carrega em $0800 e ele lê a segunda parte, de blocos contíguos, para $B000. `mli.s` põe em $BF00 o que o bridge usa (OPEN, READ, WRITE, CLOSE, SET_MARK, GET_EOF, GET_TIME, QUIT) sobre o driver de bloco da Carta; os outros comandos devolvem o erro $01. Só arquivos do diretório do volume; WRITE não aumenta arquivo.

## O disco

| No volume ProDOS `/MSDOS` | O que é |
|---|---|
| `BOOT.LOADER` | segunda parte do carregador |
| `MSDOS.BRIDGE` | bridge 6502 ($0800-$1FFF, no máximo 6 KB) |
| `IO.SYS`, `MSDOS.SYS` | BIOS e núcleo do DOS |
| `MSDOS.HDD` | unidade C:, FAT12 de 2 MB |
| `LICENSE.TXT` | avisos das licenças |

C: tem `COMMAND.COM`, `AUTOEXEC.BAT` (`PATH C:\DOS`), `QUIT.COM`, `HGRCUBE.COM`, `TESTGFX.COM`, `LICENSE.TXT` e, em `\DOS`, os utilitários do MS-DOS (sem `SYS` e `DISKCOPY`, que precisam de uma segunda unidade). A unidade D: não é configurada.

## Montar

Ferramentas: `git`, `python3`, `qemu-system-i386`, `mtools`, `ca65`/`ld65` (cc65) e `nasm`. O port traz o JWASM e um disquete FreeDOS, que só servem para montar.

```text
git clone <port> target/conformance-cache/cpu-cards/msdos/src   # no commit acima
python3 tools/msdos/montar.py
```

O script clona o port numa pasta de trabalho (`--trabalho`, apagada a cada vez), aplica o patch, roda o `build.py` do port (o DOS é montado num FreeDOS dentro do QEMU, alguns minutos) e escreve ele mesmo as duas imagens, com datas fixas. `--sem-dos` reaproveita o que já foi montado, quando a mudança é só no carregador ou no conteúdo do disco.

Depois, confira:

```text
cargo test --release -p apple2-hostio --test printer_aceite_msdos --test msdos_utilitarios
```

## Limites

- Sem relógio: a data do DOS começa em 01/01/1980, até um `DATE`.
- `SEND`, `RECEIVE`, `SETUP` e `MKDISK` do port ficaram de fora; o INT 60h de acesso a arquivos ProDOS recebe erro para criar, apagar e consultar arquivos.
- Precisa de um //e com 80 colunas e da Carta de disco rígido.
