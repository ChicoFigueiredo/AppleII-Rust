# Licenças do disco base de MS-DOS (`msdos-base.hdv.gz`)

A imagem é montada por [`tools/msdos/montar.py`](../../tools/msdos/LEIAME.md). Os avisos abaixo também vão dentro dela (`LICENSE.TXT`, no volume ProDOS e em C:).

| Conteúdo | Origem | Licença |
|---|---|---|
| `MSDOS.SYS`, `SYSINIT` (dentro de `IO.SYS`), `COMMAND.COM`, utilitários em `C:\DOS` (exceto o módulo OEM do `FORMAT.COM`) | MS-DOS 2.0 publicado pela Microsoft, via Reboot Camp '83 | MIT, Microsoft Corporation |
| BIOS de `IO.SYS`, módulo OEM do `FORMAT.COM`, `MSDOS.BRIDGE`, `QUIT.COM`, `HGRCUBE.COM`, `TESTGFX.COM` | Reboot Camp '83, commit `b30e388` | MIT, Seth Kushniryk |
| Alterações da impressora no port (`tools/msdos/port.patch`), `BOOT.LOADER` e bloco de boot (`tools/msdos/carregador/`) | este projeto | MIT |

Não há nada da Apple (nem `PRODOS`, nem `BASIC.SYSTEM`), nem jogos, editores ou programas de terceiros. O montador JWASM, o FreeDOS e o QEMU só servem para montar e não vão na imagem. MS-DOS e Microsoft são marcas da Microsoft; Apple e ProDOS, da Apple. O projeto não é afiliado a nenhuma delas.

## Textos

```text
Reboot Camp '83

MIT License

Copyright (c) 2026 Seth Kushniryk

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

---

MS-DOS 2.0 Source Code (dos/)

MIT License

Copyright (c) Microsoft Corporation.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

---

MIT License

Copyright (c) 2026 AppleII-Rust contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
