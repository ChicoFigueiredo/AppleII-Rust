# Arquitetura de Cartas

Cada Carta é um **Módulo de Carta** (ADR 0009), descrito uma vez em `crates/apple2-cardkit`. Configuração (TOML), linha de comando, telas, fábrica e save-state leem essa descrição.

## Como criar um Módulo

1. Escreva a Carta (`apple2_core::Card`) em `apple2-cards` (ou num crate do qual o `apple2-cardkit` dependa). `Card::name` é o nome gravado no save-state; `Card::save`/`load` levam **todo** o estado, inclusive opções que mudam o hardware.
2. Declare um `static MODULE: Module` em `apple2-cardkit` e acrescente a linha ao fim de `MODULES` (`registry.rs`). Nada mais.

```rust
use apple2_cardkit::{BuildCtx, Module, OptionDesc, OptionKind, RomDesc, Slots, Unique};
use apple2_core::{Card, CardCtx, Model};

static ROM: [u8; 256] = [0xEA; 256];

struct Hello {
    rom: Vec<u8>,
}

impl Card for Hello {
    fn name(&self) -> &'static str {
        "Hello Card"
    }
    fn slot_rom_read(&mut self, offset: u8, _ctx: &mut CardCtx) -> u8 {
        self.rom[usize::from(offset)]
    }
}

fn build(ctx: &BuildCtx) -> Result<Box<dyn Card>, String> {
    let mut rom = ctx.rom("boot").to_vec();
    rom[0] = ctx.int("first") as u8;
    Ok(Box::new(Hello { rom }))
}

static MODULE: Module = Module {
    id: "hello",                      // estável: TOML e save-state
    label: "Hello card",              // telas
    card_names: &["Hello Card"],      // Card::name
    cli_names: &["hello"],            // -s4 hello
    slots: Slots::PERIPHERAL,
    unique: Unique::No,
    listed: true,                     // aparece na lista de Slots
    options: &[OptionDesc {
        key: "first",
        label: "First byte",
        kind: OptionKind::Int { min: 0, max: 255, default: 96 },
    }],
    roms: &[RomDesc {
        key: "boot",                  // trocável pela opção rom-boot
        name: "hello.rom",
        sizes: &[256],
        bytes: &ROM,
        original: false,
    }],
    version: 1,                       // do formato de Card::save
    build: Some(build),
};

let mut warnings = Vec::new();
let card = MODULE.create(
    4,
    Model::Apple2eEnhanced,
    &Default::default(),
    &Default::default(),
    &mut warnings,
);
assert_eq!(card.unwrap().name(), "Hello Card");
```

O usuário usa assim:

```text
apple2-rust -s4 hello -s4-opt first=12 -s4-opt rom-boot=/caminho/minha.rom
```

```toml
[slots.4]
card = "Module"
id = "hello"

[slots.4.options]
first = 12
rom-boot = "/caminho/minha.rom"
```

- **ROMs.** O frontend lê o arquivo (`apple2_config::modules::module_roms`); tamanho errado ou arquivo ausente volta à embutida, com aviso. O núcleo não abre arquivos.
- **IRQ.** Use `IrqSource::of_slot(slot)`, e solte a linha em `Card::reset`.
- **Save-state.** Os bytes vão no bloco de extensão, que também registra `Id` e `Version`. Um Módulo desconhecido ou de versão mais nova é recusado. O AppleWin não carrega essas Cartas.

## CPU autônoma

A Carta devolve `true` em `has_autonomous_cpu` e recebe `run_autonomous(cycles, &mut AppleBus)` depois de cada instrução do 6502 (ou da CPU alternativa), com os Ciclos decorridos. Durante a chamada ela está **fora do Slot**: tem `&mut self` (CPU, RAM e portas juntas, sem `Rc<RefCell>`) e o barramento do Apple II ao mesmo tempo.

```rust
use apple2_core::{AppleBus, Card, CpuClock};
use apple2_cpu::Bus;

struct Coprocessor {
    clock: CpuClock, // CpuClock::new(6_000_000)
    pc: u16,
}

impl Card for Coprocessor {
    fn name(&self) -> &'static str {
        "Coprocessor"
    }
    fn has_autonomous_cpu(&self) -> bool {
        true
    }
    fn run_autonomous(&mut self, cycles: u32, apple: &mut AppleBus<'_>) {
        let pc = &mut self.pc;
        let hz = apple.apple_hz();
        self.clock.run(cycles, hz, || {
            let byte = apple.read(*pc); // uma "instrução"
            apple.write(0x0400, byte);
            *pc = pc.wrapping_add(1);
            4 // ciclos da CPU da Carta
        });
    }
}
```

- `CpuClock` guarda o resto e o excesso em inteiros: salve `credit()` em `Card::save`.
- As leituras e escritas seguem a Paginação corrente e não avançam o relógio da Máquina.
- A Carta em execução não se enxerga no barramento: se a CPU dela acessa os próprios `$C0n0`/`$Cn00`, decodifique com `AppleBus::is_own_io` antes de repassar.
- Para parar o 6502 (como a SoftCard), use a CPU alternativa (`take_alt_cpu`).
