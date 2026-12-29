# Módulos de Carta e CPUs autônomas

Acrescentar uma Carta exigia mexer em `CardType`, `SlotCardSpec`, na fábrica, nas telas, na linha de comando e no save-state, e o único encaixe para um processador de Carta (`AltCpu`) só sabia tomar o lugar do 6502. Com três Cartas novas que o AppleWin não tem (PCPI Appli-Card, Stellation The Mill 6809 e ALF AD8088), o dono decidiu em 28/12/2026 que cada Carta seja um Módulo de Carta, compilado dentro do executável e registrado em um só lugar.

## Decisões

- **Módulo interno, não arquivo externo.** Bibliotecas dinâmicas ou WASM permitiriam Cartas de terceiros, mas exigiriam uma interface binária estável e custariam desempenho no caminho de barramento.
- **Um registro alimenta tudo.** O Módulo declara identificador, rótulo, nomes na linha de comando, Slots, unicidade, opções, ROMs e a construção. As telas, a linha de comando, o TOML e o save-state leem o registro. O formato TOML das Cartas existentes não muda.
- **Dois tipos de CPU de Carta.** A CPU alternativa substitui o 6502 (SoftCard). A CPU autônoma anda junto: depois de cada instrução do 6502, a Máquina lhe dá os mesmos Ciclos, com acesso ao barramento do Apple II. Ela é determinística (ADR 0001), e uma Máquina sem CPU autônoma não paga por ela.
- **A SoftCard e as demais Cartas do AppleWin continuam idênticas a ele.** As três novas são extensões, e o AppleWin não abre save-states que as usem.
- **ROMs.** A da Appli-Card é embutida (ADR 0002), por decisão do dono. Nenhuma cópia da ROM da AD8088 foi encontrada: escrevemos uma própria, declarada como não original. Qualquer ROM de Módulo pode ser trocada por um arquivo do usuário, a qualquer momento, pela configuração.
- **Aceite.** Cada Carta só é dada como pronta quando roda na janela o software da época: CP/M na Appli-Card, OS-9 e FLEX na The Mill, CP/M-86 na AD8088. Os discos ficam fora do Git.
- **Versão.** As Cartas novas saem na 0.3.0. A 0.2.0-rc.1 recebe só as correções do CP/M.
