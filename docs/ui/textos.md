# Textos da interface (issue #125)

495 textos, cada um com um método em `crates/apple2-rust/src/lang.rs` (os dois idiomas lado a lado).
Levantados na `main` de antes do redesenho (08edc50): na fase 2, conferir contra as telas novas.

- `{nome}` é um valor preenchido em tempo de execução; `\n` é quebra de linha e `\t` é tabulação.
- Não se traduzem: nomes de Cartas e de modelos, chips, opções da linha de comando, chaves de
  configuração, mensagens de log e nomes de arquivo gerados pelo AppleWin.

Uso numa tela:

```rust
let t = lang::current();
if ui.button(t.save_pdf()).clicked() { /* ... */ }
ui.label(t.page_of(page + 1, count));
```

Cuidados para a fase 2:

- O título de `egui::Window`, `ComboBox::from_label` e `CollapsingHeader` também é o id do
  elemento: dar um `id`/`id_salt` fixo, senão trocar o idioma perde posição e estado.
- O título da janela da Central é definido na criação: chamar `set_title` quando o idioma mudar.
- `lang::apply(settings.misc.language)` ao abrir e a cada Apply/ApplyLive.
- `Page::title()` também serve a `APPLE2_RUST_OPEN_DIALOG`: comparar com o nome em inglês.
- Testes atuais que comparam textos em inglês ou português precisam de um idioma explícito.
- Mensagens já guardadas como `String` (barra de estado, Central) ficam no idioma anterior.


## comum (várias telas)

| chave | arquivo | texto atual (en) | tradução (pt-BR) |
|---|---|---|---|
| `ok` | comum | OK | OK |
| `cancel` | comum | Cancel | Cancelar |
| `apply` | comum | Apply | Aplicar |
| `yes` | comum | Yes | Sim |
| `no` | comum | No | Não |
| `none` | comum | (none) | (nenhum) |
| `empty_paren` | comum | (empty) | (vazio) |
| `empty` | comum | Empty | Vazio |
| `browse` | comum | Browse... | Procurar... |
| `clear` | comum | Clear | Limpar |
| `could_not_save_settings` | comum | Could not save settings: {e} | Não foi possível salvar as configurações: {e} |

## ui.rs

| chave | arquivo | texto atual (en) | tradução (pt-BR) |
|---|---|---|---|
| `caps_lock` | ui.rs | Caps Lock | Caps Lock |
| `run_paused` | ui.rs | Run (paused) | Executar (pausado) |
| `printer_activity` | ui.rs | Printer activity | Atividade da impressora |
| `reboot_title` | ui.rs | Reboot | Reiniciar |
| `reboot_question` | ui.rs | Are you sure you want to reboot?\n(All data will be lost!)\n\nYou can skip this dialog by unchecking "Confirm reboot" in the Configuration dialog. | Reiniciar mesmo?\n(Todos os dados serão perdidos!)\n\nPara não ver este aviso, desmarque "Confirmar reinício" na Configuração. |
| `benchmarks_title` | ui.rs | Benchmarks | Medição de desempenho |
| `benchmark_running` | ui.rs | Running the benchmark (about 7 seconds)... | Medindo o desempenho (cerca de 7 segundos)... |

## toolbar.rs

| chave | arquivo | texto atual (en) | tradução (pt-BR) |
|---|---|---|---|
| `tool_help` | toolbar.rs | Help | Ajuda |
| `tool_run` | toolbar.rs | Run | Executar |
| `tool_drive1` | toolbar.rs | Drive 1 | Drive 1 |
| `tool_drive2` | toolbar.rs | Drive 2 | Drive 2 |
| `tool_swap` | toolbar.rs | Swap | Trocar |
| `tool_fullscreen` | toolbar.rs | Full | Tela cheia |
| `tool_debug` | toolbar.rs | Debug | Depurar |
| `tool_settings` | toolbar.rs | Config | Config |
| `tool_printer` | toolbar.rs | Printer | Impressora |
| `drive_absent` | toolbar.rs | Drive {n}: - | Drive {n}: - |
| `paused` | toolbar.rs | PAUSED | PAUSADO |
| `debugger` | toolbar.rs | DEBUGGER | DEPURADOR |
| `max_speed` | toolbar.rs | MAX SPEED | VELOCIDADE MÁXIMA |
| `audio_underruns` | toolbar.rs | audio underruns: {n} | falhas de áudio: {n} |

## overlay.rs

| chave | arquivo | texto atual (en) | tradução (pt-BR) |
|---|---|---|---|
| `release_mouse` | overlay.rs | Ctrl+click to release the mouse | Ctrl+clique solta o mouse |
| `capture_mouse` | overlay.rs | Click to capture the mouse | Clique para capturar o mouse |

## disk_ui.rs

| chave | arquivo | texto atual (en) | tradução (pt-BR) |
|---|---|---|---|
| `new_disk_blank` | disk_ui.rs | Blank data disk | Disco de dados vazio |
| `new_disk_dos33` | disk_ui.rs | DOS 3.3 system disk | Disco de sistema DOS 3.3 |
| `new_disk_prodos` | disk_ui.rs | ProDOS disk | Disco ProDOS |
| `size_floppy` | disk_ui.rs | 140K floppy | Disquete de 140K |
| `size_800k` | disk_ui.rs | 800K (3.5") | 800K (3,5") |
| `size_hd5` | disk_ui.rs | 5MB hard disk | Disco rígido de 5 MB |
| `size_hd32` | disk_ui.rs | 32MB hard disk | Disco rígido de 32 MB |
| `drive_title` | disk_ui.rs | Drive {n} | Drive {n} |
| `disk_named` | disk_ui.rs | Disk: {name} | Disco: {name} |
| `disk_empty` | disk_ui.rs | Disk: (empty) | Disco: (vazio) |
| `insert_disk` | disk_ui.rs | Insert disk image... | Inserir imagem de disco... |
| `insert_disk_ro` | disk_ui.rs | Insert disk image (read only)... | Inserir imagem (somente leitura)... |
| `insert_disk_ro_hint` | disk_ui.rs | Open as Read Only: the disk is mounted write-protected | Abrir como somente leitura: o disco entra protegido contra gravação |
| `eject` | disk_ui.rs | Eject | Ejetar |
| `write_protected` | disk_ui.rs | Write protected | Protegido contra gravação |
| `swap_drives` | disk_ui.rs | Swap drives | Trocar os drives |
| `insert_recent` | disk_ui.rs | Insert recent | Inserir recente |
| `create_disk_button` | disk_ui.rs | Create new disk... | Criar disco novo... |
| `create_disk_title` | disk_ui.rs | Create new disk | Criar disco novo |
| `create_and_insert` | disk_ui.rs | Create and insert | Criar e inserir |
| `new_disk_image` | disk_ui.rs | New disk image | Nova imagem de disco |
| `cannot_create` | disk_ui.rs | Cannot create {path}: {e} | Não foi possível criar {path}: {e} |
| `hard_disks` | disk_ui.rs | Hard disks (slot {slot}) | Discos rígidos (slot {slot}) |
| `hdd_named` | disk_ui.rs | HDD {n}: {name} | HD {n}: {name} |
| `select` | disk_ui.rs | Select... | Escolher... |
| `hard_disk_image` | disk_ui.rs | Hard disk image | Imagem de disco rígido |
| `hard_disk_images` | disk_ui.rs | Hard disk images | Imagens de disco rígido |
| `unplug` | disk_ui.rs | Unplug | Desconectar |

## app.rs

| chave | arquivo | texto atual (en) | tradução (pt-BR) |
|---|---|---|---|
| `select_disk` | app.rs | Select disk image for drive {n} | Escolha a imagem de disco do drive {n} |
| `select_disk_ro` | app.rs | Select disk image for drive {n} (read only) | Escolha a imagem de disco do drive {n} (somente leitura) |
| `disk_images` | app.rs | Disk images | Imagens de disco |
| `screenshot_saved` | app.rs | Screenshot: {path} | Captura de tela: {path} |
| `screenshot_failed` | app.rs | Screenshot failed: {e} | Falha na captura de tela: {e} |
| `benchmark_failed` | app.rs | Benchmark failed: {e} | Falha na medição: {e} |

## app.rs

| chave | arquivo | texto atual (pt-BR) | tradução (en) |
|---|---|---|---|
| `archive_unavailable` | app.rs | Arquivo de impressões indisponível ({e}); usando {path} | Print archive unavailable ({e}); using {path} |
| `virtual_printer_unavailable` | app.rs | Impressora virtual indisponível: {e} | Virtual printer unavailable: {e} |
| `save_pdf_title` | app.rs | Salvar PDF | Save PDF |
| `save_raw_title` | app.rs | Salvar bytes brutos | Save raw bytes |
| `default_print_name` | app.rs | impressao | print |

## state_io.rs

| chave | arquivo | texto atual (en) | tradução (pt-BR) |
|---|---|---|---|
| `select_state_save` | state_io.rs | Select Save State file | Escolha o arquivo do estado salvo |
| `select_state_load` | state_io.rs | Select Save State file to load | Escolha o estado salvo para carregar |
| `state_files` | state_io.rs | Save State files (*.aws.yaml) | Estados salvos (*.aws.yaml) |
| `all_files` | state_io.rs | All Files | Todos os arquivos |
| `state_v1_unsupported` | state_io.rs | Save-state v1 no longer supported. Please load using AppleWin 1.27, and re-save as a v2 state file. | Estado salvo v1 não é mais aceito. Abra no AppleWin 1.27 e salve de novo como v2. |
| `state_media_not_found` | state_io.rs | {file}: not found | {file}: não encontrado |
| `state_card_unavailable` | state_io.rs | slot {slot}: '{name}' not available with the current settings | slot {slot}: '{name}' não disponível com a configuração atual |

## settings/mod.rs

| chave | arquivo | texto atual (en) | tradução (pt-BR) |
|---|---|---|---|
| `page_configuration` | settings/mod.rs | Configuration | Configuração |
| `page_input` | settings/mod.rs | Input | Entrada |
| `page_sound` | settings/mod.rs | Sound | Som |
| `page_slots` | settings/mod.rs | Slots | Slots |
| `page_advanced` | settings/mod.rs | Advanced | Avançado |
| `settings_title` | settings/mod.rs | Configuration | Configuração |
| `restart_intro` | settings/mod.rs | The emulator needs to restart as the hardware configuration has changed: | O emulador precisa reiniciar porque o hardware mudou: |
| `restart_outro` | settings/mod.rs | Restarting the emulator will reset the state of the emulated machine, causing you to lose any unsaved work.\n\nAre you sure you want to do this? | Reiniciar apaga o estado da máquina emulada, e o que não foi salvo se perde.\n\nContinuar? |
| `reset_all_title` | settings/mod.rs | Reset Configuration | Restaurar a configuração |
| `reset_all_text` | settings/mod.rs | Resetting configuration to the default values whilst the machine is being emulated could result in loss of unsaved work, or corruption of floppy or hard disk images.\n\nAre you sure you want to do this? | Restaurar os padrões com a máquina ligada pode perder trabalho não salvo ou corromper imagens de disco.\n\nContinuar? |
| `reset_slots_text` | settings/mod.rs | Reset the cards of all slots to the defaults for this model? | Voltar as Cartas de todos os slots ao padrão deste modelo? |

## settings/pages.rs

| chave | arquivo | texto atual (en) | tradução (pt-BR) |
|---|---|---|---|
| `video_mono_custom` | settings/pages.rs | Monochrome (Custom) | Monocromático (personalizado) |
| `video_color_idealized` | settings/pages.rs | Color (Composite Idealized) | Colorido (composto idealizado) |
| `video_color_rgb` | settings/pages.rs | Color (RGB Card/Monitor) | Colorido (Carta RGB/monitor) |
| `video_color_monitor` | settings/pages.rs | Color (Composite Monitor) | Colorido (monitor composto) |
| `video_color_tv` | settings/pages.rs | Color TV | TV colorida |
| `video_mono_tv` | settings/pages.rs | B&W TV | TV preto e branco |
| `video_mono_amber` | settings/pages.rs | Monochrome (Amber) | Monocromático (âmbar) |
| `video_mono_green` | settings/pages.rs | Monochrome (Green) | Monocromático (verde) |
| `video_mono_white` | settings/pages.rs | Monochrome (White) | Monocromático (branco) |
| `model_label` | settings/pages.rs | Model: | Modelo: |
| `confirm_reboot` | settings/pages.rs | Confirm reboot | Confirmar reinício |
| `master_volume` | settings/pages.rs | Master Volume | Volume geral |
| `video_group` | settings/pages.rs | Video | Vídeo |
| `video_mode` | settings/pages.rs | Mode: | Modo: |
| `monochrome_color` | settings/pages.rs | Monochrome Color... | Cor do monocromático... |
| `scan_lines` | settings/pages.rs | 50% Scan lines | Linhas de varredura a 50% |
| `vertical_blend` | settings/pages.rs | Vertical blend | Mistura vertical |
| `video_50hz` | settings/pages.rs | 50Hz video | Vídeo a 50 Hz |
| `fullscreen_status` | settings/pages.rs | Full-Screen: Show drive/keyboard status | Tela cheia: mostrar estado dos drives e do teclado |
| `show_disk_status` | settings/pages.rs | Show Disk II status in the toolbar | Mostrar o estado do Disk II na barra |
| `window_group` | settings/pages.rs | Window and full screen | Janela e tela cheia |
| `window_scale` | settings/pages.rs | Window scale | Escala da janela |
| `integer_scaling` | settings/pages.rs | Integer scaling | Escala em números inteiros |
| `start_fullscreen` | settings/pages.rs | Start in full-screen mode | Iniciar em tela cheia |
| `fullscreen_best` | settings/pages.rs | Full-screen: best resolution | Tela cheia: melhor resolução |
| `multi_monitor` | settings/pages.rs | Full-screen across all monitors | Tela cheia em todos os monitores |
| `alt_enter` | settings/pages.rs | Alt+Enter toggles full-screen | Alt+Enter alterna a tela cheia |
| `speed_group` | settings/pages.rs | Emulation Speed Control | Velocidade da emulação |
| `enhanced_disk` | settings/pages.rs | Enhanced floppy disk access speed (all drives) | Acesso acelerado ao disquete (todos os drives) |
| `scroll_lock_toggle` | settings/pages.rs | Scroll Lock acts as toggle for full-speed CPU | Scroll Lock liga e desliga a velocidade máxima |
| `speed_authentic` | settings/pages.rs | Use Authentic Machine Speed | Usar a velocidade original |
| `speed_custom` | settings/pages.rs | Select Custom Speed (in MHz) | Escolher a velocidade (em MHz) |
| `speed_scale_fastest` | settings/pages.rs | ...   Fastest | ...   Máxima |
| `reset_all` | settings/pages.rs | Reset all to Default | Restaurar tudo ao padrão |
| `joystick_group` | settings/pages.rs | Joystick Control | Joystick |
| `joystick1` | settings/pages.rs | Joystick 1: | Joystick 1: |
| `joystick2` | settings/pages.rs | Joystick 2: | Joystick 2: |
| `x_trim` | settings/pages.rs | X-trim: | Ajuste X: |
| `y_trim` | settings/pages.rs | Y-trim: | Ajuste Y: |
| `cursor_keys` | settings/pages.rs | Allow cursor keys to be read from keyboard | Deixar as setas também no teclado |
| `swap_buttons` | settings/pages.rs | Swap 0/1 | Trocar os botões 0 e 1 |
| `autofire` | settings/pages.rs | Auto-fire (all 3 buttons) | Tiro automático (os 3 botões) |
| `auto_centering` | settings/pages.rs | Keyboard auto-centering | Centralização automática no teclado |
| `shift_key_mod` | settings/pages.rs | SHIFT key mod | Modificação da tecla SHIFT |
| `alt_keys` | settings/pages.rs | Alt keys are joystick buttons 0 and 1 | As teclas Alt são os botões 0 e 1 do joystick |
| `keyboard_group` | settings/pages.rs | Keyboard | Teclado |
| `caps_at_start` | settings/pages.rs | Caps Lock on at start | Caps Lock ligado ao iniciar |
| `altgr_chars` | settings/pages.rs | AltGr sends characters | AltGr envia caracteres |
| `clone_keyboard` | settings/pages.rs | Pravets / TK3000 keyboard: | Teclado Pravets / TK3000: |
| `automatic` | settings/pages.rs | Automatic | Automático |
| `latin` | settings/pages.rs | Latin | Latino |
| `cyrillic` | settings/pages.rs | Cyrillic | Cirílico |
| `paste_clipboard` | settings/pages.rs | Paste From Clipboard | Colar da área de transferência |
| `paste_shortcut` | settings/pages.rs | (Shift+Insert during emulation) | (Shift+Insert durante a emulação) |
| `speaker_volume` | settings/pages.rs | Speaker / master volume | Alto-falante / volume geral |
| `disable_sound` | settings/pages.rs | Disable all sound | Desligar todo o som |
| `disable_mockingboard` | settings/pages.rs | Disable Mockingboard, Phasor, MegaAudio and SD Music output | Desligar o som de Mockingboard, Phasor, MegaAudio e SD Music |
| `enable_speech` | settings/pages.rs | Enable speech (SSI263 / SC-01) output | Ligar a voz (SSI263 / SC-01) |
| `sound_cards_note` | settings/pages.rs | Sound cards are chosen on the Slots page (Mockingboard C, Phasor, SAM). Their chips are set with the "..." button. | As Cartas de som são escolhidas na página Slots (Mockingboard C, Phasor, SAM). Os chips são definidos no botão "...". |
| `slot_n` | settings/pages.rs | Slot {slot}: | Slot {slot}: |
| `slot_aux` | settings/pages.rs | Slot Aux: | Slot AUX: |
| `reset_default` | settings/pages.rs | Reset to Default | Restaurar padrão |
| `slots_note` | settings/pages.rs | Changing cards, the model, the CPU or the video refresh rate restarts the emulator when applied. | Mudar Cartas, modelo, CPU ou frequência de vídeo reinicia o emulador ao aplicar. |
| `save_state_group` | settings/pages.rs | Save State | Estado salvo |
| `filename` | settings/pages.rs | Filename: | Arquivo: |
| `save_state_file` | settings/pages.rs | Save state file | Arquivo do estado salvo |
| `save_states_filter` | settings/pages.rs | Save states | Estados salvos |
| `save_on_exit` | settings/pages.rs | Save state on exit | Salvar o estado ao sair |
| `save_state` | settings/pages.rs | Save State | Salvar estado |
| `f11_hint` | settings/pages.rs | (F11 during emulation) | (F11 durante a emulação) |
| `load_state` | settings/pages.rs | Load State | Carregar estado |
| `f12_hint` | settings/pages.rs | (F12 during emulation) | (F12 durante a emulação) |
| `ciderpress_path` | settings/pages.rs | CiderPress path: | Caminho do CiderPress: |
| `clone_label` | settings/pages.rs | Clone: | Clone: |
| `freeze_f8` | settings/pages.rs | The Freeze's non-autostart F8 rom (Apple ][ or ][+ only) | ROM F8 sem autostart do The Freeze (só Apple ][ e ][+) |
| `game_io` | settings/pages.rs | Game I/O Connector: | Porta de jogos: |
| `no_slot_clock` | settings/pages.rs | No-Slot clock | Relógio No-Slot |
| `benchmark_button` | settings/pages.rs | Benchmark Emulator | Medir desempenho |
| `benchmark_hint` | settings/pages.rs | Measures video FPS and CPU speed for about 7 seconds on a machine of its own | Mede quadros por segundo e velocidade da CPU por cerca de 7 segundos, em uma máquina à parte |
| `import_applewin` | settings/pages.rs | Import AppleWin settings... | Importar do AppleWin... |
| `import_applewin_hint` | settings/pages.rs | Reads an AppleWin .reg export or .ini file into this form; press OK to apply | Lê um .reg ou .ini do AppleWin para este formulário; OK aplica |
| `import_dialog_title` | settings/pages.rs | Import AppleWin settings | Importar configurações do AppleWin |
| `applewin_settings_filter` | settings/pages.rs | AppleWin settings | Configurações do AppleWin |
| `imported` | settings/pages.rs | Imported {path} - press OK or Apply to use it | {path} importado - OK ou Aplicar para usar |
| `cannot_import` | settings/pages.rs | Cannot import: {e} | Não foi possível importar: {e} |
| `custom_roms` | settings/pages.rs | Custom ROMs | ROMs personalizadas |
| `rom_images` | settings/pages.rs | ROM images | Imagens de ROM |
| `system_rom` | settings/pages.rs | System ROM | ROM de sistema |
| `system_rom_sizes` | settings/pages.rs | System ROM (16K or 12K): | ROM de sistema (16K ou 12K): |
| `system_rom_model` | settings/pages.rs | System ROM for this model | ROM de sistema deste modelo |
| `system_rom_model_size` | settings/pages.rs | System ROM for this model ({kb}K): | ROM de sistema deste modelo ({kb}K): |
| `f8_rom` | settings/pages.rs | F8 ROM | ROM F8 |
| `f8_rom_label` | settings/pages.rs | F8 ROM (2K): | ROM F8 (2K): |
| `video_rom` | settings/pages.rs | Video ROM | ROM de vídeo |
| `video_rom_label` | settings/pages.rs | Video ROM: | ROM de vídeo: |
| `boot_sector` | settings/pages.rs | Boot sector | Setor de boot |
| `boot_sector_label` | settings/pages.rs | Boot sector: | Setor de boot: |
| `memory_pattern` | settings/pages.rs | Memory power-on pattern: | Padrão da memória ao ligar: |
| `rom_restart_note` | settings/pages.rs | ROM and pattern changes restart the emulator when applied. | Mudar ROM ou padrão reinicia o emulador ao aplicar. |
| `new_disk_images` | settings/pages.rs | New disk images | Novas imagens de disco |
| `prodos_files_note` | settings/pages.rs | Files copied onto new ProDOS disks: | Arquivos copiados para discos ProDOS novos: |
| `dongle_empty` | settings/pages.rs | Empty | Vazio |

## settings/model.rs

| chave | arquivo | texto atual (en) | tradução (pt-BR) |
|---|---|---|---|
| `model_clone` | settings/model.rs | Clone | Clone |
| `unknown_module` | settings/model.rs | Unknown module | Módulo desconhecido |
| `joy_disabled` | settings/model.rs | Disabled | Desligado |
| `joy_pc1` | settings/model.rs | PC Joystick #1 | Joystick do PC nº 1 |
| `joy_pc2` | settings/model.rs | PC Joystick #2 | Joystick do PC nº 2 |
| `joy_cursors` | settings/model.rs | Keyboard (cursors) | Teclado (setas) |
| `joy_numpad` | settings/model.rs | Keyboard (numpad) | Teclado (numérico) |
| `mouse` | settings/model.rs | Mouse | Mouse |
| `joy_pc1_stick2` | settings/model.rs | PC Joystick #1 Thumbstick 2 | Joystick do PC nº 1, alavanca 2 |
| `fastest` | settings/model.rs | Fastest | Máxima |
| `ssc_tcp_warning` | settings/model.rs | Warning: TCP mode listens on ALL network interfaces, port 1977 by default, with no authentication. Anyone who can reach this machine can connect to the emulated serial port. | Atenção: o modo TCP escuta em TODAS as interfaces de rede, na porta 1977 por padrão, sem autenticação. Quem alcançar este computador pode conectar na porta serial emulada. |
| `reason_model` | settings/model.rs | Emulated computer has changed | O computador emulado mudou |
| `reason_cpu` | settings/model.rs | Emulated main CPU has changed | A CPU principal mudou |
| `reason_refresh` | settings/model.rs | Video refresh rate has changed | A frequência de vídeo mudou |
| `reason_slot_card` | settings/model.rs | Slot {slot}: {old} -> {new} | Slot {slot}: {old} -> {new} |
| `reason_slot_config` | settings/model.rs | Slot {slot}: {card} configuration has changed | Slot {slot}: a configuração de {card} mudou |
| `reason_aux_card` | settings/model.rs | Slot Aux: {old} -> {new} | Slot AUX: {old} -> {new} |
| `reason_ramworks` | settings/model.rs | RamWorks III memory size changed | O tamanho da memória da RamWorks III mudou |
| `reason_f8` | settings/model.rs | F8 ROM changed (The Freeze's F8 Rom) | A ROM F8 mudou (The Freeze) |
| `reason_clock` | settings/model.rs | No-Slot clock has changed | O relógio No-Slot mudou |
| `reason_custom_rom` | settings/model.rs | Custom ROM has changed | A ROM personalizada mudou |
| `expected_reg_ini` | settings/model.rs | {path}: expected a .reg or .ini file | {path}: era esperado um arquivo .reg ou .ini |
| `no_iic` | settings/model.rs | The Apple //c has no ROM here and cannot be emulated | Não há ROM do Apple //c, e ele não pode ser emulado |
| `slot0_not_allowed` | settings/model.rs | Slot 0: {card} is not allowed on this model | Slot 0: {card} não é aceita neste modelo |
| `slot_not_allowed` | settings/model.rs | Slot {slot}: {card} is not allowed here | Slot {slot}: {card} não é aceita aqui |
| `only_one_slot` | settings/model.rs | {card} can be plugged in only one slot | {card} só pode ocupar um slot |
| `ssc_port_range` | settings/model.rs | Slot {slot}: SSC TCP port must be 1-65535 | Slot {slot}: a porta TCP da SSC vai de 1 a 65535 |
| `ramworks_range` | settings/model.rs | RamWorks III size must be 1-256 banks | A RamWorks III aceita de 1 a 256 bancos |
| `saturn_range` | settings/model.rs | Slot {slot}: Saturn size must be 1-8 banks | Slot {slot}: a Saturn aceita de 1 a 8 bancos |
| `printer_idle_min` | settings/model.rs | Slot {slot}: printer idle time must be at least 1 second | Slot {slot}: o tempo de inatividade da impressora é de no mínimo 1 segundo |
| `both_uthernet` | settings/model.rs | Uthernet and Uthernet II cannot both be plugged in | Uthernet e Uthernet II não podem ficar juntas |
| `aux_not_allowed` | settings/model.rs | Aux slot: card not allowed | Slot AUX: Carta não aceita |
| `freeze_only_ii` | settings/model.rs | The Freeze's F8 ROM is only for the Apple ][ and ][+ | A ROM F8 do The Freeze é só para Apple ][ e ][+ |
| `joy1_mouse_conflict` | settings/model.rs | Joystick 1 cannot use the mouse while a Mouse Interface card is plugged in | O Joystick 1 não pode usar o mouse com a Mouse Interface instalada |
| `joy2_mouse_conflict` | settings/model.rs | Joystick 2 cannot use the mouse while a Mouse Interface card is plugged in | O Joystick 2 não pode usar o mouse com a Mouse Interface instalada |
| `both_keyboard` | settings/model.rs | Both joysticks cannot use the keyboard | Os dois joysticks não podem usar o teclado |
| `speed_range` | settings/model.rs | Speed out of range | Velocidade fora da faixa |
| `scale_range` | settings/model.rs | Window scale must be 1-8 | A escala da janela vai de 1 a 8 |
| `drive_image_missing` | settings/model.rs | Slot {slot} drive {drive}: image file not found | Slot {slot}, drive {drive}: imagem não encontrada |
| `hdd_image_missing` | settings/model.rs | Slot {slot} HDD {unit}: image file not found | Slot {slot}, HD {unit}: imagem não encontrada |
| `file_not_found` | settings/model.rs | {name}: file not found | {name}: arquivo não encontrado |

## settings/options.rs

| chave | arquivo | texto atual (en) | tradução (pt-BR) |
|---|---|---|---|
| `hdc_default` | settings/options.rs | Default | Padrão |
| `hdc_block2` | settings/options.rs | Block mode (2 devices) | Modo bloco (2 unidades) |
| `hdc_block4` | settings/options.rs | Block mode (4 devices) | Modo bloco (4 unidades) |
| `cfg_paper_greenbar` | settings/options.rs | Green-bar continuous form 9.5" x 11" | Formulário zebrado verde 9,5" x 11" |
| `cfg_paper_bluebar` | settings/options.rs | Blue-bar continuous form 9.5" x 11" | Formulário zebrado azul 9,5" x 11" |
| `cfg_paper_plain` | settings/options.rs | Plain continuous 9.5" x 11" | Formulário contínuo liso 9,5" x 11" |
| `cfg_paper_a4` | settings/options.rs | A4 sheet | Folha A4 |
| `cfg_paper_letter` | settings/options.rs | Letter sheet | Folha Carta |
| `dest_virtual_file` | settings/options.rs | Virtual printer + file | Impressora virtual + arquivo |
| `dest_file` | settings/options.rs | File only | Só arquivo |
| `dest_virtual` | settings/options.rs | Virtual printer only | Só impressora virtual |
| `ethernet_settings` | settings/options.rs | Ethernet Settings | Configuração de rede |
| `card_options` | settings/options.rs | Card options | Opções da Carta |
| `floppy_drives` | settings/options.rs | Floppy Disk Drives | Drives de disquete |
| `swap` | settings/options.rs | Swap | Trocar |
| `floppy_n` | settings/options.rs | Floppy {n}: | Disquete {n}: |
| `disk_image` | settings/options.rs | Disk image | Imagem de disco |
| `write_protect` | settings/options.rs | Write protect | Proteger contra gravação |
| `drive_connected` | settings/options.rs | Drive connected | Drive conectado |
| `sector13` | settings/options.rs | 13-sector Firmware | Firmware de 13 setores |
| `hard_disk_drives` | settings/options.rs | Hard Disk Drives | Discos rígidos |
| `swap_1_2` | settings/options.rs | Swap 1 and 2 | Trocar 1 e 2 |
| `hdd_n` | settings/options.rs | HDD {n}: | HD {n}: |
| `firmware_type` | settings/options.rs | Firmware type: | Tipo de firmware: |
| `serial_port_radio` | settings/options.rs | Serial port | Porta serial |
| `tcp_server` | settings/options.rs | TCP server | Servidor TCP |
| `tcp_port` | settings/options.rs | TCP port: | Porta TCP: |
| `serial_port_label` | settings/options.rs | Serial Port: | Porta serial: |
| `or_type_name` | settings/options.rs | or type a name: | ou digite um nome: |
| `support_dcd` | settings/options.rs | Support DCD (modem control lines) | Suportar DCD (linhas de controle do modem) |
| `dump_filename` | settings/options.rs | Printer dump filename: | Arquivo de impressão: |
| `dump_file_title` | settings/options.rs | Printer dump file | Arquivo de impressão |
| `virtual_printer_group` | settings/options.rs | Virtual printer | Impressora virtual |
| `send_output` | settings/options.rs | Send output to: | Enviar a saída para: |
| `transport_label` | settings/options.rs | Transport: | Transporte: |
| `transport_auto_hint` | settings/options.rs | Text sent through the card's firmware (PR#1, PRINT, LIST) loses bit 7; programs writing the port directly (graphics) send all 8 bits | O texto que passa pelo firmware da Carta (PR#1, PRINT, LIST) perde o bit 7; programas que escrevem direto na porta (gráficos) enviam os 8 bits |
| `eight_bits` | settings/options.rs | 8 bits | 8 bits |
| `seven_bits` | settings/options.rs | 7 bits (AppleWin) | 7 bits (AppleWin) |
| `auto_open_printer` | settings/options.rs | Open the printer window at the first byte printed | Abrir a janela da impressora no primeiro byte impresso |
| `file_always_7bit` | settings/options.rs | The file above (Printer.txt) always receives 7-bit, filtered text. | O arquivo acima (Printer.txt) sempre recebe texto de 7 bits, filtrado. |
| `printer_group` | settings/options.rs | Printer | Impressora |
| `printer_profile` | settings/options.rs | Printer profile: | Perfil de impressora: |
| `model_jx80_cfg` | settings/options.rs | Epson JX-80 (colour) | Epson JX-80 (colorida) |
| `next_job_note` | settings/options.rs | Profile, paper and ribbon changes apply from the next print job. | Perfil, papel e fita valem a partir do próximo Trabalho de impressão. |
| `paper` | settings/options.rs | Paper | Papel |
| `ribbon_colon` | settings/options.rs | Ribbon: | Fita: |
| `ribbon_new_cfg` | settings/options.rs | New | Nova |
| `ribbon_worn_cfg` | settings/options.rs | Worn | Usada |
| `ribbon_colour` | settings/options.rs | Ribbon colour: | Cor da fita: |
| `ink_black` | settings/options.rs | Black | Preto |
| `ink_blue` | settings/options.rs | Blue | Azul |
| `ink_purple` | settings/options.rs | Purple | Roxo |
| `jx80_ink_note_cfg` | settings/options.rs | The JX-80 takes its colours from the program (ESC r); the ribbon colour does not apply. | Na JX-80 as cores vêm do programa (ESC r); a cor da fita não se aplica. |
| `character_table` | settings/options.rs | Character table | Tabela de caracteres |
| `table_italic` | settings/options.rs | Italic | Itálico |
| `international_set` | settings/options.rs | International set (ESC R): | Conjunto internacional (ESC R): |
| `table_note` | settings/options.rs | The program can change the table (ESC t, ESC R); ESC @ restores the printer's own. | O programa pode trocar a tabela (ESC t, ESC R); ESC @ volta à da impressora. |
| `advanced_group` | settings/options.rs | Advanced | Avançado |
| `dump_to_printer` | settings/options.rs | Dump to printer (use with caution) | Enviar à impressora real (cuidado) |
| `encoding_conversion` | settings/options.rs | Encoding conversion for clones | Converter a codificação dos clones |
| `filter_unprintable` | settings/options.rs | Filter unprintable characters | Filtrar caracteres não imprimíveis |
| `append_file` | settings/options.rs | Append to print file | Acrescentar ao arquivo de impressão |
| `txt_idle` | settings/options.rs | Printer.txt: close the file after idle (seconds): | Printer.txt: fechar o arquivo após ficar parado (segundos): |
| `virtual_idle` | settings/options.rs | Virtual printer: finish the job after idle (seconds): | Impressora virtual: concluir o Trabalho após ficar parada (segundos): |
| `mouse_ui_group` | settings/options.rs | UI | Interface |
| `show_crosshair` | settings/options.rs | Show crosshairs in window's frame | Mostrar mira na moldura da janela |
| `restrict_mouse` | settings/options.rs | Restrict mouse to Apple window | Prender o mouse na janela do Apple |
| `ram_size_kb` | settings/options.rs | RAM Size (KB) | Tamanho da RAM (KB) |
| `ram_size` | settings/options.rs | RAM Size | Tamanho da RAM |
| `no_options` | settings/options.rs | This card has no options. | Esta Carta não tem opções. |
| `unknown_card_module` | settings/options.rs | Unknown card module '{id}'. | Módulo de Carta desconhecido: '{id}'. |
| `rom_original` | settings/options.rs | ROM {name} (empty = embedded, original): | ROM {name} (vazio = embutida, original): |
| `rom_not_original` | settings/options.rs | ROM {name} (empty = embedded, not the original): | ROM {name} (vazio = embutida, não é a original): |
| `files_filter` | settings/options.rs | Files | Arquivos |
| `speech_group` | settings/options.rs | Speech | Voz |
| `ssi_main` | settings/options.rs | SSI263  $Cs40 (main): | SSI263  $Cs40 (principal): |
| `ssi_unused` | settings/options.rs | SSI263  $Cs20 (unused): | SSI263  $Cs20 (sem uso): |
| `sound_chips` | settings/options.rs | Sound chips | Chips de som |
| `ay_socket` | settings/options.rs | AY socket {n}: | Soquete AY {n}: |
| `interface` | settings/options.rs | Interface | Interface |
| `virtual_dns` | settings/options.rs | Virtual DNS | DNS virtual |
| `pcap_note` | settings/options.rs | The Uthernet cards send raw Ethernet frames through Npcap (Windows) or libpcap (Linux, macOS). Install it and run with enough privileges to capture, otherwise the card has no network. | As Cartas Uthernet enviam quadros Ethernet crus pelo Npcap (Windows) ou libpcap (Linux, macOS). Instale e rode com permissão de captura; sem isso a Carta fica sem rede. |

## emu.rs

| chave | arquivo | texto atual (en) | tradução (pt-BR) |
|---|---|---|---|
| `settings_applied` | emu.rs | Settings applied | Configurações aplicadas |
| `cannot_apply` | emu.rs | Cannot apply settings: {e} | Não foi possível aplicar as configurações: {e} |
| `state_saved` | emu.rs | State saved: {path} | Estado salvo: {path} |
| `state_saved_warnings` | emu.rs | State saved: {path} ({warnings}) | Estado salvo: {path} ({warnings}) |
| `save_state_failed` | emu.rs | Save state failed: {e} | Falha ao salvar o estado: {e} |
| `state_loaded` | emu.rs | State loaded: {path} | Estado carregado: {path} |
| `state_loaded_warnings` | emu.rs | State loaded: {path} ({warnings}) | Estado carregado: {path} ({warnings}) |
| `load_state_failed` | emu.rs | Load state failed: {e} | Falha ao carregar o estado: {e} |
| `screen_copied` | emu.rs | Text screen copied to the clipboard | Tela de texto copiada |
| `drive_inserted` | emu.rs | Drive {n}: {path} | Drive {n}: {path} |
| `no_hdd_controller` | emu.rs | Slot {slot} has no hard disk controller | O slot {slot} não tem controladora de disco rígido |
| `hdd_unplugged` | emu.rs | HDD {n}: unplugged | HD {n}: desconectado |
| `hdd_inserted` | emu.rs | HDD {n}: {path} | HD {n}: {path} |
| `video_changed` | emu.rs | Video: {mode} | Vídeo: {mode} |
| `machine_rebooted` | emu.rs | Machine rebooted | Máquina reiniciada |

## factory.rs

| chave | arquivo | texto atual (en) | tradução (pt-BR) |
|---|---|---|---|
| `warn_serial_feature` | factory.rs | SSC: serial port '{port}' needs the `serialport` feature; using loopback | SSC: a porta serial '{port}' exige o recurso `serialport`; usando loopback |
| `warn_pcap_feature` | factory.rs | Uthernet: interface '{interface}' needs the `pcap` feature; no network attached | Uthernet: a interface '{interface}' exige o recurso `pcap`; sem rede |
| `warn_drive` | factory.rs | slot {slot} drive {drive}: {path}: {e} | slot {slot}, drive {drive}: {path}: {e} |
| `warn_hdd` | factory.rs | slot {slot} hard disk {unit}: {path}: {e} | slot {slot}, disco rígido {unit}: {path}: {e} |
| `warn_unknown_module` | factory.rs | slot {slot}: unknown card module '{id}', slot left empty | slot {slot}: Módulo de Carta desconhecido '{id}', slot vazio |
| `warn_slot` | factory.rs | slot {slot}: {e} | slot {slot}: {e} |
| `warn_yaml` | factory.rs | Error with yaml file: {path}\n{e} | Erro no arquivo yaml: {path}\n{e} |
| `warn_kept_one` | factory.rs | {card} can be plugged in only one slot: kept in slot {first}, slots {slots} left empty (as AppleWin) | {card} só pode ocupar um slot: fica no slot {first}; slots {slots} vazios (como no AppleWin) |
| `warn_several` | factory.rs | {card} is in several slots ({slots}); AppleWin's slot dialog would refuse this | {card} está em vários slots ({slots}); o AppleWin não deixaria |
| `warn_uthernets` | factory.rs | Uthernet (slot {a}) and Uthernet II (slot {b}) together: AppleWin's slot dialog would refuse this | Uthernet (slot {a}) e Uthernet II (slot {b}) juntas: o AppleWin não deixaria |
| `warn_slot0` | factory.rs | Slot 0: {card} is not valid in slot 0 of this model and was ignored | Slot 0: {card} não vale no slot 0 deste modelo e foi ignorada |
| `warn_only_slot0` | factory.rs | Slot {slot}: {card} only works in slot 0 and was ignored | Slot {slot}: {card} só funciona no slot 0 e foi ignorada |
| `warn_not_accepted` | factory.rs | slot {slot}: card not accepted | slot {slot}: Carta não aceita |

## benchmark.rs

| chave | arquivo | texto atual (en) | tradução (pt-BR) |
|---|---|---|---|
| `benchmark_report` | benchmark.rs | AppleII-Rust {version}\n\nCPU: {cpu}\n\nPure Video FPS:\t{hires} hires, {text} text\nPure CPU MHz:\t{video_mhz}{tag} (video update)\nPure CPU MHz:\t{full_mhz}{tag} (full-speed)\n\nEXPECTED AVERAGE VIDEO GAME\nPERFORMANCE: {fps} FPS | AppleII-Rust {version}\n\nCPU: {cpu}\n\nQPS só de vídeo:\t{hires} hires, {text} texto\nMHz só de CPU:\t{video_mhz}{tag} (atualizando o vídeo)\nMHz só de CPU:\t{full_mhz}{tag} (velocidade máxima)\n\nDESEMPENHO MÉDIO ESPERADO\nEM JOGOS: {fps} QPS |
| `benchmark_cpu_problem` | benchmark.rs | The emulator has detected a problem while running the CPU benchmark (the program counter left the benchmark code). | O emulador detectou um problema na medição da CPU (o contador de programa saiu do código de teste). |

## help.rs

| chave | arquivo | texto atual (pt-BR) | tradução (en) |
|---|---|---|---|
| `help_title` | help.rs | Ajuda - Manual do AppleII-Rust | Help - AppleII-Rust Manual |
| `search_manual` | help.rs | Buscar no manual... | Search the manual... |
| `search_results` | help.rs | {n} resultado(s) | {n} result(s) |
| `manual_untranslated` | help.rs | (novo) | The manual is not translated yet: it is shown in Portuguese. / O manual ainda não foi traduzido: aparece em português. |

## printer_window.rs

| chave | arquivo | texto atual (pt-BR) | tradução (en) |
|---|---|---|---|
| `center_title` | printer_window.rs | Central de Impressoras — apple2-rust | Printer Center — apple2-rust |
| `tab_preview` | printer_window.rs | Visualização | Preview |
| `tab_archive` | printer_window.rs | Arquivo de impressões | Print archive |
| `first_page` | printer_window.rs | Primeira página (Home) | First page (Home) |
| `prev_page` | printer_window.rs | Página anterior (Page Up) | Previous page (Page Up) |
| `page_of` | printer_window.rs | Página {page} de {count} | Page {page} of {count} |
| `next_page` | printer_window.rs | Próxima página (Page Down) | Next page (Page Down) |
| `last_page` | printer_window.rs | Última página (End) | Last page (End) |
| `zoom_out` | printer_window.rs | Reduzir (Ctrl+-) | Zoom out (Ctrl+-) |
| `zoom_in` | printer_window.rs | Ampliar (Ctrl++) | Zoom in (Ctrl++) |
| `fit_width` | printer_window.rs | Ajustar à largura | Fit width |
| `reading_archive` | printer_window.rs | lendo do Arquivo… | reading from the archive… |
| `diagnostics` | printer_window.rs | Diagnósticos ({n}) | Diagnostics ({n}) |
| `no_pages` | printer_window.rs | Nenhuma página para mostrar. | No pages to show. |

## printer_panels.rs

| chave | arquivo | texto atual (pt-BR) | tradução (en) |
|---|---|---|---|
| `paper_greenbar` | printer_panels.rs | Formulário zebrado verde | Green-bar continuous form |
| `paper_bluebar` | printer_panels.rs | Formulário zebrado azul | Blue-bar continuous form |
| `paper_plain` | printer_panels.rs | Contínuo liso | Plain continuous form |
| `paper_a4` | printer_panels.rs | A4 | A4 |
| `paper_letter` | printer_panels.rs | Carta | Letter |
| `ink_ignored` | printer_panels.rs | Na Epson JX-80 as cores vêm do programa (ESC r); a cor da fita não se aplica. | On the Epson JX-80 the colours come from the program (ESC r); the ribbon colour does not apply. |
| `ribbon_new` | printer_panels.rs | Nova | New |
| `ribbon_worn` | printer_panels.rs | Usada | Worn |
| `country_usa` | printer_panels.rs | EUA | USA |
| `country_france` | printer_panels.rs | França | France |
| `country_germany` | printer_panels.rs | Alemanha | Germany |
| `country_uk` | printer_panels.rs | Reino Unido | United Kingdom |
| `country_denmark1` | printer_panels.rs | Dinamarca I | Denmark I |
| `country_sweden` | printer_panels.rs | Suécia | Sweden |
| `country_italy` | printer_panels.rs | Itália | Italy |
| `country_spain1` | printer_panels.rs | Espanha I | Spain I |
| `country_japan` | printer_panels.rs | Japão | Japan |
| `country_norway` | printer_panels.rs | Noruega | Norway |
| `country_denmark2` | printer_panels.rs | Dinamarca II | Denmark II |
| `country_spain2` | printer_panels.rs | Espanha II | Spain II |
| `country_latin_america` | printer_panels.rs | América Latina | Latin America |
| `printer_status` | printer_panels.rs | Impressora {status} | Printer {status} |
| `apple_slot` | printer_panels.rs | Apple II: {machine}, slot {slot} | Apple II: {machine}, slot {slot} |
| `no_printer_card` | printer_panels.rs | Sem Carta Generic Printer enviando à impressora virtual | No Generic Printer card is sending to the virtual printer |
| `profile_named` | printer_panels.rs | Perfil: {name} | Profile: {name} |
| `job_transport` | printer_panels.rs | Transporte do Trabalho: {transport} | Job transport: {transport} |
| `printer_colon` | printer_panels.rs | Impressora: | Printer: |
| `paper_colon` | printer_panels.rs | Papel: | Paper: |
| `colour_colon` | printer_panels.rs | Cor: | Colour: |
| `table_colon` | printer_panels.rs | Tabela: | Table: |
| `country_colon` | printer_panels.rs | País: | Country: |
| `insert_printer_card` | printer_panels.rs | Insira uma Carta Generic Printer (impressora virtual) num slot. | Put a Generic Printer card (virtual printer) in a slot. |
| `setup_note` | printer_panels.rs | Impressora, papel, fita, cor e tabela valem para o próximo Trabalho; o Trabalho em andamento continua com os que tinha ao começar. | Printer, paper, ribbon, colour and table apply to the next job; the running job keeps those it started with. |
| `no_job_to_save` | printer_panels.rs | Não há Trabalho para salvar. | There is no job to save. |
| `wait_reading` | printer_panels.rs | Aguarde: o Trabalho está sendo lido do Arquivo. | Wait: the job is being read from the archive. |
| `job_has_no_pages` | printer_panels.rs | O Trabalho ainda não tem páginas. | The job has no pages yet. |
| `save_pdf` | printer_panels.rs | Salvar PDF… | Save PDF… |
| `save_raw` | printer_panels.rs | Salvar RAW… | Save RAW… |
| `no_active_job` | printer_panels.rs | Não há Trabalho em andamento. | There is no job in progress. |
| `finish_job` | printer_panels.rs | Concluir Trabalho | Finish job |
| `cancel_job` | printer_panels.rs | Cancelar Trabalho | Cancel job |
| `jobs_heading` | printer_panels.rs | Trabalhos | Jobs |
| `no_jobs` | printer_panels.rs | Nenhum Trabalho de impressão. | No print jobs. |
| `job_line` | printer_panels.rs | {title} — {state} | {title} — {state} |
| `archive_id` | printer_panels.rs | Id no Arquivo: {id} | Archive id: {id} |
| `ink_colour` | printer_panels.rs | colorida | colour |
| `job_options` | printer_panels.rs | {model}, {paper}, fita {ribbon}, {ink}, {table}/{country} | {model}, {paper}, {ribbon} ribbon, {ink}, {table}/{country} |
| `archive_heading` | printer_panels.rs | Arquivo de impressões | Print archive |
| `archive_count` | printer_panels.rs | {n} Trabalho(s); nada é apagado sem o seu pedido | {n} job(s); nothing is deleted unless you ask |
| `col_title` | printer_panels.rs | Título | Title |
| `col_date` | printer_panels.rs | Data | Date |
| `col_machine` | printer_panels.rs | Máquina | Machine |
| `col_transport` | printer_panels.rs | Transporte | Transport |
| `col_pages` | printer_panels.rs | Páginas | Pages |
| `col_state` | printer_panels.rs | Estado | State |
| `col_versions` | printer_panels.rs | Versões | Versions |
| `machine_slot` | printer_panels.rs | {machine} (slot {slot}) | {machine} (slot {slot}) |
| `damaged` | printer_panels.rs | danificado | damaged |
| `select_job` | printer_panels.rs | Selecione um Trabalho na lista. | Select a job in the list. |
| `damaged_job` | printer_panels.rs | Trabalho danificado: {why} | Damaged job: {why} |
| `title_label` | printer_panels.rs | Título: | Title: |
| `title_hint` | printer_panels.rs | Primeira linha impressa e data; edite à vontade. O id do Trabalho fica ao lado. | First printed line and date; edit freely. The job id is shown beside it. |
| `save_title` | printer_panels.rs | Salvar título | Save title |
| `title_unchanged` | printer_panels.rs | O título não foi alterado. | The title has not changed. |
| `note_label` | printer_panels.rs | Nota: | Note: |
| `save_note` | printer_panels.rs | Salvar nota | Save note |
| `note_unchanged` | printer_panels.rs | A nota não foi alterada. | The note has not changed. |
| `versions_heading` | printer_panels.rs | Versões | Versions |
| `no_versions` | printer_panels.rs | Sem versões registradas ainda. | No versions recorded yet. |
| `version_line` | printer_panels.rs | v{id} — {options} — {pages} página(s) — {created} | v{id} — {options} — {pages} page(s) — {created} |
| `in_preview` | printer_panels.rs | (na prévia) | (in preview) |
| `view` | printer_panels.rs | Ver | View |
| `export_pdf` | printer_panels.rs | Exportar PDF… | Export PDF… |
| `job_not_closed` | printer_panels.rs | O Trabalho em andamento ainda não tem versão fechada. | The job in progress has no closed version yet. |
| `version_has_no_pages` | printer_panels.rs | Esta versão não tem páginas. | This version has no pages. |
| `raw_saved_entry` | printer_panels.rs | Bytes brutos salvos: {path} | Raw bytes saved: {path} |
| `pdf_saved_entry` | printer_panels.rs | PDF salvo (versão {version}): {path} | PDF saved (version {version}): {path} |
| `reprint_heading` | printer_panels.rs | Reimprimir com outra impressora, papel, fita, cor, tabela ou país (gera uma nova versão) | Reprint with another printer, paper, ribbon, colour, table or country (creates a new version) |
| `ribbon_named` | printer_panels.rs | Fita {ribbon} | Ribbon {ribbon} |
| `table_named` | printer_panels.rs | Tabela {table} | Table {table} |
| `country_named` | printer_panels.rs | País {country} | Country {country} |
| `reprint` | printer_panels.rs | Reimprimir | Reprint |
| `reprint_blocked` | printer_panels.rs | O Trabalho em andamento só pode ser reimpresso depois de concluído. | The job in progress can only be reprinted after it finishes. |
| `reprint_note` | printer_panels.rs | Tabela e país são as chaves da impressora para esta versão (o programa ainda pode trocá-los por comandos); reimprimir não altera os bytes gravados. | Table and country are the printer's switches for this version (the program can still change them by commands); reprinting does not change the recorded bytes. |
| `delete_job` | printer_panels.rs | Apagar Trabalho… | Delete job… |
| `delete_blocked` | printer_panels.rs | O Trabalho em andamento não pode ser apagado; use Cancelar Trabalho. | The job in progress cannot be deleted; use Cancel job. |
| `cancel_job_question` | printer_panels.rs | Cancelar o Trabalho em andamento? Ele é fechado na impressora e marcado como cancelado; o que já foi impresso continua no Arquivo (nada é apagado). | Cancel the job in progress? It is closed on the printer and marked as cancelled; what was already printed stays in the archive (nothing is deleted). |
| `delete_job_title` | printer_panels.rs | Apagar Trabalho | Delete job |
| `delete_job_question` | printer_panels.rs | Apagar "{title}" do Arquivo de impressões? Isto não pode ser desfeito. | Delete "{title}" from the print archive? This cannot be undone. |
| `delete` | printer_panels.rs | Apagar | Delete |
| `back` | printer_panels.rs | Voltar | Back |
| `save_pdf_window` | printer_panels.rs | Salvar PDF | Save PDF |
| `pages_colon` | printer_panels.rs | Páginas: | Pages: |
| `all_pages` | printer_panels.rs | todas ({n}) | all ({n}) |
| `page_range` | printer_panels.rs | intervalo | range |
| `range_from` | printer_panels.rs | de | from |
| `range_to` | printer_panels.rs | até | to |
| `include_cover` | printer_panels.rs | Incluir folha de rosto (capa) | Include cover sheet |
| `title_note_kept` | printer_panels.rs | Título e nota também ficam no Arquivo de impressões. | Title and note are also kept in the print archive. |
| `choose_file` | printer_panels.rs | Escolher arquivo… | Choose file… |

## printer_model.rs

| chave | arquivo | texto atual (pt-BR) | tradução (en) |
|---|---|---|---|
| `status_offline` | printer_model.rs | desligada | off |
| `status_online` | printer_model.rs | online | online |
| `status_receiving` | printer_model.rs | recebendo | receiving |
| `status_waiting` | printer_model.rs | aguardando | waiting |
| `status_finished` | printer_model.rs | concluído | finished |
| `status_error` | printer_model.rs | erro | error |
| `job_receiving` | printer_model.rs | recebendo | receiving |
| `job_finished` | printer_model.rs | concluído | finished |
| `job_cancelled` | printer_model.rs | cancelado | cancelled |
| `job_failed` | printer_model.rs | com erro | with error |

## printer_hub.rs

| chave | arquivo | texto atual (pt-BR) | tradução (en) |
|---|---|---|---|
| `invalid_job_id` | printer_hub.rs | identificador de trabalho inválido: {id} | invalid job identifier: {id} |
| `queue_full` | printer_hub.rs | A fila de impressão encheu: {dropped} byte(s) do Apple II não foram guardados (o Trabalho em andamento fica incompleto) | The print queue filled up: {dropped} byte(s) from the Apple II were not kept (the job in progress is incomplete) |
| `cannot_read_job` | printer_hub.rs | Não foi possível ler o Trabalho {job}: {e} | Could not read job {job}: {e} |
| `pdf_saved` | printer_hub.rs | PDF salvo em {path} ({pages} página(s)) | PDF saved to {path} ({pages} page(s)) |
| `pdf_failed` | printer_hub.rs | Falha ao salvar o PDF: {e} | Could not save the PDF: {e} |
| `raw_saved` | printer_hub.rs | Bytes brutos salvos em {path} ({n} bytes) | Raw bytes saved to {path} ({n} bytes) |
| `raw_failed` | printer_hub.rs | Falha ao salvar os bytes brutos: {e} | Could not save the raw bytes: {e} |
| `storage_error` | printer_hub.rs | Armazenamento: {e} | Storage: {e} |
| `reprint_done` | printer_hub.rs | Reimpressão pronta: versão {version} do Trabalho {job} | Reprint ready: version {version} of job {job} |
| `interrupted_job` | printer_hub.rs | Trabalho interrompido | job interrupted |
| `damaged_title` | printer_hub.rs | {id} (danificado) | {id} (damaged) |
| `version_label` | printer_hub.rs | {title} (versão {version}) | {title} (version {version}) |
| `job_cancelled_notice` | printer_hub.rs | Trabalho cancelado: fechado na impressora e marcado como cancelado; os bytes continuam no Arquivo de impressões. | Job cancelled: closed on the printer and marked as cancelled; the bytes stay in the print archive. |
| `pdf_damaged` | printer_hub.rs | Falha ao salvar o PDF: o Trabalho está danificado ({why}) | Could not save the PDF: the job is damaged ({why}) |
| `raw_invalid_id` | printer_hub.rs | Falha ao salvar os bytes brutos: identificador de trabalho inválido: {job} | Could not save the raw bytes: invalid job identifier: {job} |
| `raw_damaged` | printer_hub.rs | Falha ao salvar os bytes brutos: o Trabalho está danificado ({why}) | Could not save the raw bytes: the job is damaged ({why}) |
| `raw_too_big` | printer_hub.rs | {path}: {size} bytes passam do limite de {mib} MiB para cópia | {path}: {size} bytes exceed the {mib} MiB copy limit |
| `transport_auto` | printer_hub.rs | Automático | Automatic |
| `date_format` | printer_hub.rs | %d/%m/%Y %H:%M | %Y-%m-%d %H:%M |

## configuração (novo seletor)

| chave | arquivo | texto atual (en) | tradução (pt-BR) |
|---|---|---|---|
| `language_label` | configuração | (novo) | Language: / Idioma: |
| `language_system` | configuração | (novo) | Follow the system / Seguir o sistema |

## Textos fora desta base (ainda sem chave)

Aparecem para o usuário, mas vêm de outros crates ou exigem mudar tipos:

| origem | o que é |
|---|---|
| apple2-cardkit (`themill.rs`) | opções declaradas pelo Módulo de Carta: "Memory map", "Original", "OS-9 board", "empty socket" |
| apple2-printer (`spool.rs`) | avisos na Central e o título automático "Impressão sem texto — data" (gravado no Arquivo) |
| apple2-printer (`pdf.rs`) | folha de rosto e metadados do PDF, em português |
| apple2-config (`roms.rs`, `store.rs`) | avisos de ROM e da migração das configurações |
| apple2-config (`cmdline.rs`), `main.rs` | saída da linha de comando |
| apple2-video | descrição do Tipo de vídeo na barra de estado e no título |
| apple2-debugger | console do depurador (comandos do AppleWin, em inglês) |
| apple2-storage, apple2-savestate | textos de erro anexados a avisos (`{e}`) |
| apple2-rust-web | frontend web |

## Manual (CA-04, depois)

`docs/manual`: 18 arquivos `.md`, cerca de 19.600 palavras (117 KB), mais `impressora.html`
(19 KB). Os maiores: diferenças para o AppleWin (2.700 palavras), configuração (2.400) e
Cartas por slot (1.800).
