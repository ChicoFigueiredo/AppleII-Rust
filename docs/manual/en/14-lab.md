# Educational lab

The lab is a command-line tool, `apple2-lab`, for learning 6502 and 65C02 Assembly without needing any Apple ROM. It does three things:

- **explains** an instruction: what it does, how many bytes it takes, how many cycles it uses and what changes in the registers;
- **traces** a program, showing the state before and after each instruction, in a Markdown or CSV table;
- **grades exercises**: you write the solution in Assembly and the lab says whether it passes the tests.

Everything runs on a "bare" machine: only RAM and the vectors that the exercise defines. There is no Apple ROM, no screen and no keyboard. So the examples can be shared freely. The tool prints its messages in Portuguese. The output shown in this chapter is what the program really prints.

## Installation

The lab is built along with the project:

```
cargo build --release -p apple2-lab
```

The executable is `target/release/apple2-lab`. In the examples below, `apple2-lab` means that file.

## Before you start: three ideas

- **Registers** are the CPU's "variables": `A` (accumulator), `X`, `Y` (indexes), `SP` (stack pointer), `PC` (address of the next instruction) and `P` (the flags).
- **Flags** are bits that say something about the last result: `N` (negative), `V` (overflow), `D` (decimal mode), `I` (interrupts off), `Z` (zero result) and `C` (carry). The lab shows the flags as `NV-BDIZC`, with the letter when set and a dot when clear. Example: `..-...Z.` means that only the Z flag is set.
- **Numbers** in Apple II Assembly: `$1F` is hexadecimal (31 in decimal); without the `$` it is decimal. `#` before the number means "the value itself" (immediate mode): `LDA #5` loads the number 5, while `LDA $05` loads the byte at address $05.

## Explaining an instruction (`explain`)

Pass the bytes of the instruction in hex:

```
apple2-lab explain "A9 05"
```

Output:

```
$0800: A9 05     LDA #$05
  Mnemônico: LDA
  Modo de endereçamento: Imediato
  Tamanho: 2 byte(s); opcode $A9
  Ciclos: 2
  Flags afetadas: N, Z
  O que faz: Carrega o valor imediato $05 no acumulador (A).
  Efeito com os registradores dados:
    - A: $00 -> $05 (5 em decimal)
    - PC: $0800 -> $0802 (próxima instrução)
```

You can also give the code in Assembly with `--asm` (use `\n` to separate lines) or read it from a binary file with `--arquivo program.bin --org 0800`.

### Changing the registers

The `--a`, `--x`, `--y`, `--sp` and `--p` options give the initial value of the registers, and `--mem ADDRESS=BYTES` puts bytes in memory (the address is always in hex). This matters because the cost and the effect of an instruction depend on them. Look at page crossing:

```
apple2-lab explain "BD F0 03" --x 0x10
```

`LDA $03F0,X` normally takes 4 cycles. With X = $10 the effective address is $0400, which is in another 256-byte page, and the 6502 uses one more cycle to fix the address. The lab shows `Ciclos: 5 (base 4, mais um extra: ... page crossing)`.

Branches (`BNE`, `BEQ` and so on) cost 2 cycles if not taken, 3 if taken and 4 if taken to another page. Change `--p` to test both paths.

### Several instructions and the CPU variant

- `-n 5` explains 5 instructions in a row (branches follow the real flow).
- `--cpu 65c02` swaps the 6502 for the 65C02 of the Apple //e Enhanced: instructions such as `BRA`, `PHX` and `STZ` appear.

The cycles come from actually running the instruction on the emulator core, over a copy of memory. So the lab never disagrees with the emulator.

## Tracing a program (`trace`)

Create a file `soma.asm`:

```
        ORG $0800
        LDA #5
        CLC
        ADC #7
        STA $0300
        BRK
```

and run:

```
apple2-lab trace soma.asm
```

Output (Markdown):

```
| # | Endereço | Bytes | Instrução | Ciclos | A | X | Y | SP | P (NV-BDIZC) | Memória |
|--:|---|---|---|--:|---|---|---|---|---|---|
| 1 | $0800 | A9 05 | `LDA #$05` | 2 | **00 -> 05** | 00 | 00 | FF | ..-..... |  |
| 2 | $0802 | 18 | `CLC` | 2 | 05 | 00 | 00 | FF | ..-..... |  |
| 3 | $0803 | 69 07 | `ADC #$07` | 2 | **05 -> 0C** | 00 | 00 | FF | ..-..... |  |
| 4 | $0805 | 8D 00 03 | `STA $0300` | 4 | 0C | 00 | 00 | FF | ..-..... | $0300: $00->$0C |

4 instrução(ões), 10 ciclos. Em negrito: o que mudou (`antes -> depois`).
```

What **changed** appears in bold, in the `before -> after` format. The last column shows the memory writes.

Options:

| Option | Effect |
|---|---|
| `-n N` | Maximum number of instructions (default 50). The trace stops before a `BRK` and on a one-instruction loop. |
| `--formato csv`, `md`, `ambos` | Output format (default `md`; `ambos` means both). |
| `--saida name` | Writes `name.csv` and/or `name.md` instead of printing on the screen. |
| `--hex "A9 05 ..."` | Uses bytes instead of an `.asm` file. |
| `--org ADDR`, `--cpu`, `--a`, `--x`, `--y`, `--sp`, `--p` | As in `explain`. |

The CSV has one line per instruction, with the registers before and after in hex (`pc_antes`, `a_antes`... `p_depois`), the list of what changed and the memory writes. Open it in LibreOffice, Excel or an online spreadsheet to filter and make charts.

## Writing Assembly in the lab

The assembler is the debugger's mini-assembler, with a few helpers for multi-line files:

```
        ORG $0800        ; where the code will be assembled
VALOR   = $0300          ; constant
INICIO: LDA VALOR        ; label with ":" ...
LOOP    DEX              ; ... or without, in column 0
        BNE LOOP         ; labels can be used before they are defined
        .BYTE $01,$02    ; loose bytes
        .WORD INICIO     ; 16-bit word (low byte first)
```

- Comments start with `;`.
- Labels go in column 0. Instructions need at least one space before them.
- Numbers without `$` are decimal.
- For the accumulator, write `ROL A` or just `ROL`.
- End the program with `BRK` or with a one-instruction loop (`FIM JMP FIM`). The lab takes both as "done".
- The usable RAM goes from $0000 to $BFFF. Avoid $C000-$CFFF (Apple II I/O).

## Exercises (`check`)

An exercise is a TOML file with the statement and the test cases. To grade a solution:

```
apple2-lab check crates/apple2-lab/exercicios/01-somar.toml my-solution.asm
```

Output of a correct solution:

```
Exercício: Somar dois números
  [OK] 5 + 7 (4 instruções, 14 ciclos; parou em BRK)
  [OK] 200 + 100 passa de 255 (carry ligado) (4 instruções, 14 ciclos; parou em BRK)
  [OK] zero mais zero (4 instruções, 14 ciclos; parou em BRK)
Resultado: APROVADO (11 byte(s) de código)
```

And of a wrong solution:

```
  [FALHOU] 5 + 7 (...)
      - memória $0302: esperado $0C, obtido $FE
```

The command exits with code 0 when the solution passes and 1 when it fails, so it works in scripts and in continuous integration.

### Included exercises

They are in `crates/apple2-lab/exercicios/`. Each `.toml` has a reference solution `.asm` with the same name. The statements are in Portuguese. **Try to solve them before looking at the solution.**

| File | Subject |
|---|---|
| `01-somar` | Add two bytes with `CLC` and `ADC`; the carry. |
| `02-laco-contador` | Loop with a counter in X: sum from 1 to N. |
| `03-copia-bloco` | Copy N bytes with indexed mode (`LDA addr,X` / `STA addr,X`). |
| `04-subrotina` | `JSR` and `RTS`: call a ready-made routine and keep the stack balanced. |
| `05-decimal` | Decimal mode (BCD): `SED`, `ADC`, `CLD`. |
| `06-maior-de-dois` | Comparison and branch (`CMP`, `BCS`), with a limit of 40 cycles. |

### Writing your own exercise

```toml
titulo = "Double a number"
enunciado = "Read the byte at $0300, double it and store it at $0301. End with BRK."
dica = "ASL shifts the bits left: it multiplies by 2."
cpu = "6502"          # or "65c02"
org = 0x0800          # where the solution is assembled; RESET points here
max_instrucoes = 1000 # protects against endless loops
# max_ciclos = 40     # optional: performance challenge
# fim = 0x08FF        # optional: stop when the PC gets here (instead of BRK)

# Ready-made code loaded before the solution (optional): "assembly" or "hex"
# [programa_inicial]
# endereco = 0x0900
# assembly = "ROTINA RTS"

[[caso]]                          # one or more test cases
nome = "21 doubles to 42"
[[caso.entrada.memoria]]          # state before running
endereco = 0x0300
bytes = "15"
# [caso.entrada.registradores]    # a, x, y, sp, pc (the missing ones are not touched)
# [caso.entrada.flags]            # n, v, d, i, z, c
[[caso.esperado.memoria]]         # success condition afterwards
endereco = 0x0301
bytes = "2A"
# [caso.esperado.registradores]   # a, x, y, sp, pc
# [caso.esperado.flags]           # c = true, z = false, ...
```

Everything that `esperado` does not mention is ignored. Use several cases so that the solution cannot "memorize" the answer, including edge values (zero, 255, carry).

## Limits

- Only the CPU and the RAM are simulated: there is no video, keyboard, disk or sound.
- Programs that read or write at $C000-$CFFF and above $D000 make no sense on the bare machine.
- The undocumented instructions of the NMOS 6502 are explained, but only with a generic sentence saying that the instruction is undocumented.
- Interrupts (IRQ and NMI) only happen through `BRK`; the exercise's IRQ and NMI vectors point to `org` by default.
