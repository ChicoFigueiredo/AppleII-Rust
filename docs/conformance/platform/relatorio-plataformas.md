# Relatório de plataforma (HU-0901 e HU-0902)

Data: 2026-10-20. Commit base: `516c123` (worktree do agente, sem push). Nenhuma execução de CI foi acionada; toda a evidência é local.

Legenda: **PASS** = executado e conferido; **FAIL** = executado e falhou; **BLOCKED** = não executável aqui, com a causa. Wine não é Windows nativo: veja [windows-wine.md](windows-wine.md).

## Ambientes

| SO | Arquitetura | Toolchain | Dependências | Situação |
|---|---|---|---|---|
| Linux nativo (Ubuntu 26.04.1, kernel 7.0.0-38, KDE Wayland + XWayland, NVIDIA RTX 4080 SUPER) | x86_64 | Rust 1.98.1, `x86_64-unknown-linux-gnu` | libasound2, libudev, libxkbcommon, libwayland, Vulkan (driver do host) | executado |
| Windows (via Wine 10.0, prefixo próprio) | x86_64 | Rust 1.98.1, `x86_64-pc-windows-msvc` por `cargo-xwin` 0.23.1 | CRT/SDK Microsoft no cache; Vulkan do host via winevulkan | executado (Wine) |
| Windows 11 Pro 10.0.26300 em VM (QEMU/KVM) | x86_64 | `x86_64-pc-windows-msvc` por `cargo-xwin` | CRT/SDK Microsoft; GPU, áudio e periféricos virtuais | **executado em 28/12/2026** (seção abaixo) |
| macOS Intel e Apple Silicon | x86_64, arm64 | — | — | **BLOCKED**: sem hardware e sem SDK da Apple aqui (roteiro pronto) |

As tabelas de HU-0901 e HU-0902 abaixo são de 20/10/2026. A coluna "Windows nativo" delas é anterior à execução em VM.

## Windows 11 em VM (28/12/2026, autorizada pelo dono)

Candidata `0.2.0-rc.1` refeita; comandos enviados pelo agente da VM.

| Verificação | Resultado |
|---|---|
| Suíte completa do workspace (203 binários de teste) | 1.868 passaram, 0 falharam, 15 ignorados (os casos que pedem corpora ou discos de terceiros se declaram BLOCKED lá, porque esses arquivos não foram levados à VM) |
| 5 Modelos headless, DOS 3.3 e ProDOS | PASS: 7 PNG idênticos bit a bit aos do Linux |
| Pacote `.zip` extraído em pasta com espaço e acento | PASS: SHA-256 conferido, conteúdo completo |
| `apple2-rust` com `>`, pipe e captura, em cmd e PowerShell (#107) | PASS: ajuda inteira (65 linhas), código 0, o shell espera o fim |
| Controle: `apple2-rust.exe --help > arquivo` | 0 bytes, o defeito original, esperado no programa de janela |
| Janela pelo duplo clique e pelo `.com` | pendente: a VM estava sem usuário logado. No Wine, `.exe` e `.com` abrem a janela e fecham com código 0; no Windows, um teste confere que só o `.exe` é do subsistema gráfico |

## Windows 11 em VM, interface nova (29/12/2026)

Programa compilado do commit `96fea04`, na mesma VM, com o dono conectado.

| Verificação | Resultado |
|---|---|
| Suíte completa (233 programas de teste) | 2.046 passaram, 6 falharam e 16 ignorados na primeira passada. Cinco falhas eram uma pasta temporária que faltava na VM; a outra, uma folga de tempo apertada em `spool_perf`. Repetidos só esses dois programas, com a pasta criada e a folga corrigida, passaram |
| Telas do Apple II em modo headless | 7 de 7 idênticas às do Linux |
| Janela | PASS: DOS 3.3, teclado, Máquinas com as placas, Configuração, Ajuda, tela cheia |
| Salvar e carregar estado (`.star`) pelos diálogos do Windows | PASS |
| Impressão na Central e "Salvar PDF" | PASS |
| Som | inconclusivo: o contador "falhas de áudio" foi de 2 a 27 em cerca de 5 minutos; ninguém ouviu a saída |

Não verificado: PC físico, GPU real, DPI por monitor, controles, SmartScreen e a troca de idioma (esta, verificada na passada seguinte).

### Segunda passada, com o MS-DOS (29/12/2026)

Programa compilado do conteúdo da `main` em `01a1046`, na mesma VM, com o dono conectado.

| Verificação | Resultado |
|---|---|
| Suíte completa (235 programas de teste) | 2.076 passaram, 1 falhou, 16 ignorados. A falha era do teste `machines_screens`, que montava um caminho com `/`; corrigido e repetido só esse programa, passou no Windows e no Linux |
| Troca de idioma | PASS: português para inglês e de volta, na hora, sem reiniciar; a escolha continua depois de fechar e abrir. Os nomes das máquinas prontas ficam no idioma em que foram criados |
| Botão "Colocar o disco do MS-DOS" | PASS: a cópia só é criada ao confirmar; apagada, volta quando o programa abre |
| MS-DOS na AD8088 | PASS: partida até `C>`, `DIR`, `HGRCUBE`; arquivo gravado continua no disco depois de fechar e abrir |
| Impressão pelo DOS | PASS: `DIR > PRN`, `COPY` para `LPT1`, `PRINT` em segundo plano; PDF de 2 páginas salvo pelo diálogo do Windows |
| Som | inconclusivo: o contador "falhas de áudio" marcou 1 em cerca de 3 minutos de uso e nenhuma em mais de 1 minuto parado no `C>`; ninguém ouviu a saída |

## HU-0901: funcionalidade nos três sistemas

| # | Critério | Linux | Windows (Wine) | Windows nativo | macOS |
|---|---|---|---|---|---|
| 1 | Build release | PASS | PASS (cruzado, msvc) | BLOCKED | BLOCKED |
| 2 | Headless 300 quadros, 5 modelos | PASS (rc=0) | PASS, PNG idêntico ao Linux | BLOCKED | BLOCKED |
| 3 | Boot do DOS 3.3 headless | PASS | PASS, PNG idêntico ao Linux | BLOCKED | BLOCKED |
| 4 | `--help` | PASS | PASS | BLOCKED | BLOCKED |
| 5 | Abrir GUI e fechar limpo, rc=0 | PASS (XWayland e Xvfb) | PASS | BLOCKED | BLOCKED |
| 6 | Áudio sem dispositivo | PASS | não testado | BLOCKED | BLOCKED |
| 7 | HiDPI (fator de escala 2) | PASS (`WINIT_X11_SCALE_FACTOR=2`, abre e fecha); aparência: manual | não testado | BLOCKED | BLOCKED (Retina) |
| 8 | Tela cheia (`-f`) | PASS (abre e fecha, rc=0) | não testado | BLOCKED | BLOCKED |
| 9 | Janela minimizada | BLOCKED (sem automação de minimizar sob KWin Wayland); roteiro manual | não testado | BLOCKED | BLOCKED |
| 10 | Wayland nativo: fechar sem SEGV | parcial: veja abaixo | n/a | n/a | n/a |
| 11 | Teclado regional (ABNT2, AZERTY) | BLOCKED (precisa de digitação real); roteiro manual | BLOCKED | BLOCKED | BLOCKED |
| 12 | Gamepad | BLOCKED (sem controle) | esperado indisponível: gilrs não implementado no Wine | BLOCKED | BLOCKED |
| 13 | Permissões (somente leitura, diretório de config) | roteiro manual | não testado | BLOCKED | BLOCKED (Gatekeeper) |
| 14 | Pacote da release, extrair, abrir | PASS (veja HU-0902) | BLOCKED (zip não gerado; o `.exe` foi testado solto) | BLOCKED | BLOCKED |

Detalhes do Linux (`tools/package/smoke-linux.sh`, todos PASS com rc=0): headless nos 5 modelos; GUI por XWayland; HiDPI x2; tela cheia (`-f`); áudio ausente; Xvfb.

- **Áudio ausente**: com `ALSA_CONFIG_PATH=/dev/null` o programa imprime `audio disabled: The requested device is no longer available...` e segue rodando, abre e fecha com rc=0.
- **Coredump**: `coredumpctl list --since today` lista SIGSEGV de `target/debug/applewin` às 07:36, 07:40 e 11:26 (anteriores a esta sessão) e dois processos que não são o `applewin` (fuzz_parsers, audetto-oracle). **Nenhum coredump novo do `applewin` release** durante estes testes.
- **Wayland nativo**: o fechamento por protocolo (`xdg_toplevel.close`) não é automatizável aqui sem uma ferramenta de compositor. O teste por XWayland não exercita o caminho Wayland. Fica no roteiro manual e **não** é dado como PASS.
- **Aparência em HiDPI e tela cheia**: o smoke prova abrir/fechar sem queda; tamanho e nitidez exigem olho humano.

Mudança de código Rust: **nenhuma**. Nenhum bug de plataforma foi revelado pelos testes.

## HU-0902: distribuição reproduzível

| # | Critério | Resultado |
|---|---|---|
| 1 | `release.yml`: sufixo SemVer vira `prerelease: true` | feito (workflow **não** executado) |
| 2 | Job `verify` (fmt, clippy, test em Linux/Windows/macOS) antes de publicar | feito: `build` e `publish` dependem de `verify` |
| 3 | `SHA256SUMS` anexado | feito no job `publish`; gerado e conferido localmente |
| 4 | SBOM CycloneDX anexada | feito no job `publish`; local: CycloneDX 1.5, 450 componentes |
| 5 | Licenças de terceiros no pacote | feito: `THIRD-PARTY-LICENSES.html` (cargo-about, 490 entradas) |
| 6 | YAML válido | PASS (`yaml.safe_load`): jobs `prepare, verify, build, publish` |
| 7 | Pacote Linux reproduzido localmente (`tools/package/linux.sh`) | PASS |
| 8 | Pacote extraído em diretório temporário: executa, acha discos, manual | PASS (`tools/package/test-package.sh`, 17 verificações) |
| 9 | Assinatura/notarização documentada sem garantia falsa | feito: [assinatura.md](assinatura.md) |
| 10 | Dependências opcionais (pcap, serialport) por SO | feito: README, "Dependências opcionais por sistema" |

Teste do pacote (do `.tar.gz` extraído em `mktemp -d`, executando `./applewin` de dentro):

- Conteúdo presente: `applewin`, `LICENSE`, `README.md`, `THIRD-PARTY-LICENSES.html`, `install.sh`, `.desktop`, XML MIME e ícones.
- Headless a partir do pacote: PASS. Os três discos de `disks/` (BLANK, DOS 3.3 System Master, ProDOS 2.4.3) montam e dão boot headless; DOS e ProDOS mudam a tela em relação a rodar sem disco (foram lidos).
- Manual (F1): embutido no executável por `include_str!` de `docs/manual/*.md`; não depende de arquivos externos. A abertura do painel por F1 só é verificável com janela: está no roteiro manual.
- ROMs e símbolos também são embutidos.
- O programa **não** procura `disks/` sozinho; o usuário os abre pelo diálogo ou por `-d1`. É comportamento de projeto.

Limitações:

- Os passos novos do `release.yml` (instalação de `cargo-about`/`cargo-cyclonedx` via `taiki-e/install-action`, `licenses.sh` em Windows e macOS) **nunca rodaram** em CI: só YAML válido, e os scripts no Linux. O primeiro dry run (`workflow_dispatch`) pode pedir ajustes em Windows/macOS e depende de autorização do dono.
- Pacotes Windows e macOS não foram gerados aqui.
- SBOM e licenças usam `--target all`/lista de alvos, então incluem dependências específicas de Windows e macOS.
- Pacotes **não são assinados** nem notarizados.
