# Textos da interface (issue #125)

676 textos, cada um com um método em `crates/apple2-rust/src/lang.rs` (os dois idiomas lado a lado).
A tabela é por arquivo que usa o texto.

- `{nome}` é um valor preenchido em tempo de execução; `\n` é quebra de linha e `\t` é tabulação.
- Não se traduzem: nomes de Cartas e de modelos, chips, opções da linha de comando, chaves de
  configuração, mensagens de log e nomes de arquivo gerados pelo AppleWin.

Uso numa tela:

```rust
let t = lang::current();
if ui.button(t.save_pdf()).clicked() { /* ... */ }
ui.label(t.page_of(page + 1, count));
```

Cuidados:

- Título traduzido não serve de id: usar `Dialog::id`, `id` ou `id_salt` fixo.
- O título da janela da Central e o da janela principal são reescritos quando o idioma muda.
- `Page::name()` (em inglês) serve a `APPLE2_RUST_OPEN_DIALOG`; `Page::title()` é o traduzido.
- Teste que troca o idioma usa `lang::isolate_thread`, para não mudar o dos outros.
- Mensagens já guardadas como `String` (barra de estado, Central) ficam no idioma anterior.
- `tests/lang_texts.rs` reprova texto escrito fora do `lang.rs`; as exceções estão nele.


## comum (várias telas)

| chave | arquivo | inglês | português |
|---|---|---|---|
| `ok` | comum | OK | OK |
| `cancel` | comum | Cancel | Cancelar |
| `apply` | comum | Apply | Aplicar |
| `none` | comum | (none) | (nenhum) |
| `empty_paren` | comum | (empty) | (vazio) |
| `empty` | comum | Empty | Vazio |
| `clear` | comum | Clear | Limpar |
| `caps_lock` | comum | Caps Lock | Caps Lock |
| `paused` | comum | PAUSED | PAUSADO |
| `debugger` | comum | DEBUGGER | DEPURADOR |
| `select` | comum | Select... | Escolher... |
| `confirm_reboot` | comum | Confirm reboot | Confirmar reinício |
| `master_volume` | comum | Master volume | Volume geral |
| `vertical_blend` | comum | Vertical blend | Mistura vertical |
| `autofire` | comum | Auto-fire (all 3 buttons) | Tiro automático (os 3 botões) |
| `mouse` | comum | Mouse | Mouse |
| `swap` | comum | Swap | Trocar |
| `write_protect` | comum | Write protect | Proteger contra gravação |
| `support_dcd` | comum | Support DCD (modem control lines) | Suportar DCD (linhas de controle do modem) |
| `paper` | comum | Paper | Papel |
| `view` | comum | View | Ver |
| `delete` | comum | Delete | Apagar |
| `ok_button` | comum | OK | OK |
| `save` | comum | Save | Salvar |
| `machine_error` | comum | Machines: {e} | Máquinas: {e} |
| `restart` | comum | Restart | Reiniciar |

## ui.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `run_paused` | ui.rs | Run (paused) | Executar (pausado) |
| `reboot_title` | ui.rs | Reboot | Reiniciar |
| `reboot_question` | ui.rs | Are you sure you want to reboot?\n(All data will be lost!) | Reiniciar mesmo?\n(Todos os dados serão perdidos!) |
| `benchmarks_title` | ui.rs | Benchmarks | Medição de desempenho |
| `benchmark_running` | ui.rs | Running the benchmark (about 7 seconds)... | Medindo o desempenho (cerca de 7 segundos)... |
| `audio_underruns` | ui.rs | audio underruns: {n} | falhas de áudio: {n} |
| `drive_no_image` | ui.rs | empty | vazio |
| `reboot_window_title` | ui.rs | Reboot the Apple II? | Reiniciar o Apple II? |
| `reboot_hint` | ui.rs | You can skip this dialog by unchecking "Confirm reboot" in the Configuration dialog. | Para não ver este aviso, desmarque "Confirmar reinício" na Configuração. |
| `state_file_title` | ui.rs | State file | Arquivo de estado |

## toolbar.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `tool_machines` | toolbar.rs | Machines | Máquinas |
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
| `max_speed` | toolbar.rs | MAX SPEED | VELOCIDADE MÁXIMA |
| `drive_title` | toolbar.rs | Drive {n} | Drive {n} |
| `tool_save` | toolbar.rs | Save state | Salvar |
| `tool_load` | toolbar.rs | Load state | Carregar |
| `tip_save` | toolbar.rs | Save state | Salvar estado |
| `tip_load` | toolbar.rs | Load state | Carregar estado |

## overlay.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `release_mouse` | overlay.rs | Ctrl+click to release the mouse | Ctrl+clique solta o mouse |
| `capture_mouse` | overlay.rs | Click to capture the mouse | Clique para capturar o mouse |

## disk_ui.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `new_disk_blank` | disk_ui.rs | Blank data disk | Disco de dados vazio |
| `new_disk_dos33` | disk_ui.rs | DOS 3.3 system disk | Disco de sistema DOS 3.3 |
| `new_disk_prodos` | disk_ui.rs | ProDOS disk | Disco ProDOS |
| `size_floppy` | disk_ui.rs | 140K floppy | Disquete de 140K |
| `size_800k` | disk_ui.rs | 800K (3.5") | 800K (3,5") |
| `size_hd5` | disk_ui.rs | 5MB hard disk | Disco rígido de 5 MB |
| `size_hd32` | disk_ui.rs | 32MB hard disk | Disco rígido de 32 MB |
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
| `create` | disk_ui.rs | Create | Criar |
| `create_on_hard_disk` | disk_ui.rs | Create on hard disk {n} | Criar no disco rígido {n} |
| `new_disk_needs_controller` | disk_ui.rs | For this size, first put a hard disk controller in a slot. | Para este tamanho, coloque antes uma controladora de disco rígido num slot. |
| `new_disk_units_full` | disk_ui.rs | All hard disk units are in use: unplug one first. | Todas as unidades de disco rígido estão ocupadas: desconecte uma antes. |
| `new_disk_image` | disk_ui.rs | New disk image | Nova imagem de disco |
| `cannot_create` | disk_ui.rs | Cannot create {path}: {e} | Não foi possível criar {path}: {e} |
| `hard_disks` | disk_ui.rs | Hard disks (slot {slot}) | Discos rígidos (slot {slot}) |
| `hdd_named` | disk_ui.rs | HDD {n}: {name} | HD {n}: {name} |
| `hard_disk_image` | disk_ui.rs | Hard disk image | Imagem de disco rígido |
| `hard_disk_images` | disk_ui.rs | Hard disk images | Imagens de disco rígido |
| `unplug` | disk_ui.rs | Unplug | Desconectar |
| `show_all` | disk_ui.rs | Show all | Mostrar todos |

## app.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `could_not_save_settings` | app.rs | Could not save settings: {e} | Não foi possível salvar as configurações: {e} |
| `select_disk` | app.rs | Select disk image for drive {n} | Escolha a imagem de disco do drive {n} |
| `select_disk_ro` | app.rs | Select disk image for drive {n} (read only) | Escolha a imagem de disco do drive {n} (somente leitura) |
| `disk_images` | app.rs | Disk images | Imagens de disco |
| `screenshot_saved` | app.rs | Screenshot: {path} | Captura de tela: {path} |
| `screenshot_failed` | app.rs | Screenshot failed: {e} | Falha na captura de tela: {e} |
| `benchmark_failed` | app.rs | Benchmark failed: {e} | Falha na medição: {e} |
| `archive_unavailable` | app.rs | Print archive unavailable ({e}); using {path} | Arquivo de impressões indisponível ({e}); usando {path} |
| `virtual_printer_unavailable` | app.rs | Virtual printer unavailable: {e} | Impressora virtual indisponível: {e} |
| `save_pdf_title` | app.rs | Save PDF | Salvar PDF |
| `save_raw_title` | app.rs | Save raw bytes | Salvar bytes brutos |
| `default_print_name` | app.rs | print | impressao |
| `window_scale` | app.rs | Window scale | Escala da janela |
| `scroll_lock_toggle` | app.rs | Scroll Lock acts as toggle for full-speed CPU | Scroll Lock liga e desliga a velocidade máxima |
| `save_raw` | app.rs | Save RAW… | Salvar RAW… |
| `export_pdf` | app.rs | Export PDF… | Exportar PDF… |

## state_io.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `select_state_save` | state_io.rs | Select Save State file | Escolha o arquivo do estado salvo |
| `select_state_load` | state_io.rs | Select Save State file to load | Escolha o estado salvo para carregar |
| `all_files` | state_io.rs | All Files | Todos os arquivos |
| `state_v1_unsupported` | state_io.rs | Save-state v1 no longer supported. Please load using AppleWin 1.27, and re-save as a v2 state file. | Estado salvo v1 não é mais aceito. Abra no AppleWin 1.27 e salve de novo como v2. |
| `state_media_not_found` | state_io.rs | {file}: not found | {file}: não encontrado |
| `state_card_unavailable` | state_io.rs | slot {slot}: '{name}' not available with the current settings | slot {slot}: '{name}' não disponível com a configuração atual |
| `filename` | state_io.rs | Filename: | Arquivo: |
| `replace_file_title` | state_io.rs | Replace file? | Substituir o arquivo? |
| `replace_file_question` | state_io.rs | {path} already exists. Replace it? | {path} já existe. Substituir? |
| `save_cancelled_exists` | state_io.rs | Save state cancelled: {path} already exists | Salvamento cancelado: {path} já existe |
| `state_filter_star` | state_io.rs | AppleII-Rust state (*.star) | Estado do AppleII-Rust (*.star) |
| `state_filter_applewin` | state_io.rs | AppleWin state (*.aws.yaml) | Estado do AppleWin (*.aws.yaml) |
| `state_filter_load` | state_io.rs | Save State files (*.star, *.aws.yaml) | Estados salvos (*.star, *.aws.yaml) |
| `file_incomplete` | state_io.rs | {path}: the file is incomplete | {path}: o arquivo está incompleto |

## screenshot.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `no_frame` | screenshot.rs | no frame to save | não há quadro para gravar |

## settings/mod.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `page_configuration` | settings/mod.rs | Configuration | Configuração |
| `page_input` | settings/mod.rs | Input | Entrada |
| `page_sound` | settings/mod.rs | Sound | Som |
| `page_slots` | settings/mod.rs | Slots | Slots |
| `page_advanced` | settings/mod.rs | Advanced | Avançado |
| `settings_title` | settings/mod.rs | Configuration | Configuração |
| `restart_intro` | settings/mod.rs | The emulator needs to restart as the hardware configuration has changed: | O emulador precisa reiniciar porque o hardware mudou: |
| `restart_outro` | settings/mod.rs | Restarting the emulator will reset the state of the emulated machine, causing you to lose any unsaved work. | Reiniciar apaga o estado da máquina emulada, e o que não foi salvo se perde. |
| `reset_all_title` | settings/mod.rs | Reset configuration? | Restaurar a configuração? |
| `reset_all_text` | settings/mod.rs | Resetting configuration to the default values whilst the machine is being emulated could result in loss of unsaved work, or corruption of floppy or hard disk images. | Restaurar os padrões com a máquina ligada pode perder trabalho não salvo ou corromper imagens de disco. |
| `reset_slots_text` | settings/mod.rs | Reset the cards of all slots to the defaults for this model? | Voltar as Cartas de todos os slots ao padrão deste modelo? |
| `reset_slots_title` | settings/mod.rs | Reset slots? | Restaurar os slots? |
| `reset_button` | settings/mod.rs | Reset | Restaurar |
| `sure_question` | settings/mod.rs | Are you sure you want to do this? | Continuar? |
| `switch_title` | settings/mod.rs | Restart needed | É preciso reiniciar |
| `save_state_first` | settings/mod.rs | Save state first... | Salvar o estado antes... |

## settings/pages.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `browse` | settings/pages.rs | Browse... | Procurar... |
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
| `video_group` | settings/pages.rs | Video | Vídeo |
| `video_mode` | settings/pages.rs | Mode: | Modo: |
| `monochrome_color` | settings/pages.rs | Monochrome color... | Cor do monocromático... |
| `scan_lines` | settings/pages.rs | 50% scan lines | Linhas de varredura a 50% |
| `video_50hz` | settings/pages.rs | 50Hz video | Vídeo a 50 Hz |
| `fullscreen_status` | settings/pages.rs | Full-screen: show drive/keyboard status | Tela cheia: mostrar estado dos drives e do teclado |
| `show_disk_status` | settings/pages.rs | Show Disk II status in the toolbar | Mostrar o estado do Disk II na barra |
| `window_group` | settings/pages.rs | Window and full screen | Janela e tela cheia |
| `integer_scaling` | settings/pages.rs | Integer scaling | Escala em números inteiros |
| `start_fullscreen` | settings/pages.rs | Start in full-screen mode | Iniciar em tela cheia |
| `fullscreen_best` | settings/pages.rs | Full-screen: best resolution | Tela cheia: melhor resolução |
| `multi_monitor` | settings/pages.rs | Full-screen across all monitors | Tela cheia em todos os monitores |
| `alt_enter` | settings/pages.rs | Alt+Enter toggles full-screen | Alt+Enter alterna a tela cheia |
| `speed_group` | settings/pages.rs | Emulation Speed Control | Velocidade da emulação |
| `enhanced_disk` | settings/pages.rs | Enhanced floppy disk access speed (all drives) | Acesso acelerado ao disquete (todos os drives) |
| `speed_authentic` | settings/pages.rs | Use authentic machine speed | Usar a velocidade original |
| `speed_custom` | settings/pages.rs | Select custom speed (in MHz) | Escolher a velocidade (em MHz) |
| `reset_all` | settings/pages.rs | Reset all to default | Restaurar tudo ao padrão |
| `joystick_group` | settings/pages.rs | Joystick Control | Joystick |
| `joystick1` | settings/pages.rs | Joystick 1: | Joystick 1: |
| `joystick2` | settings/pages.rs | Joystick 2: | Joystick 2: |
| `x_trim` | settings/pages.rs | X-trim: | Ajuste X: |
| `y_trim` | settings/pages.rs | Y-trim: | Ajuste Y: |
| `cursor_keys` | settings/pages.rs | Allow cursor keys to be read from keyboard | Deixar as setas também no teclado |
| `swap_buttons` | settings/pages.rs | Swap 0/1 | Trocar os botões 0 e 1 |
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
| `paste_clipboard` | settings/pages.rs | Paste from clipboard | Colar da área de transferência |
| `paste_shortcut` | settings/pages.rs | (Shift+Insert during emulation) | (Shift+Insert durante a emulação) |
| `speaker_volume` | settings/pages.rs | Speaker / master volume | Alto-falante / volume geral |
| `disable_sound` | settings/pages.rs | Disable all sound | Desligar todo o som |
| `disable_mockingboard` | settings/pages.rs | Disable Mockingboard, Phasor, MegaAudio and SD Music output | Desligar o som de Mockingboard, Phasor, MegaAudio e SD Music |
| `enable_speech` | settings/pages.rs | Enable speech (SSI263 / SC-01) output | Ligar a voz (SSI263 / SC-01) |
| `sound_cards_note` | settings/pages.rs | Sound cards are chosen on the Slots page (Mockingboard C, Phasor, SAM). Their chips are set with the "Options..." button. | As Cartas de som são escolhidas na página Slots (Mockingboard C, Phasor, SAM). Os chips são definidos no botão "Opções...". |
| `slot_n` | settings/pages.rs | SLOT {slot} | SLOT {slot} |
| `slot_aux` | settings/pages.rs | SLOT AUX | SLOT AUX |
| `reset_default` | settings/pages.rs | Reset to default | Restaurar padrão |
| `slots_note` | settings/pages.rs | Changing cards, the model, the CPU or the video refresh rate restarts the emulator when applied. | Mudar Cartas, modelo, CPU ou frequência de vídeo reinicia o emulador ao aplicar. |
| `save_state_group` | settings/pages.rs | Save State | Estado salvo |
| `save_state_file` | settings/pages.rs | Save state file | Arquivo do estado salvo |
| `save_states_filter` | settings/pages.rs | Save states | Estados salvos |
| `save_on_exit` | settings/pages.rs | Save state on exit | Salvar o estado ao sair |
| `save_state` | settings/pages.rs | Save state | Salvar estado |
| `f11_hint` | settings/pages.rs | (F11 during emulation) | (F11 durante a emulação) |
| `load_state` | settings/pages.rs | Load state | Carregar estado |
| `f12_hint` | settings/pages.rs | (F12 during emulation) | (F12 durante a emulação) |
| `ciderpress_path` | settings/pages.rs | CiderPress path: | Caminho do CiderPress: |
| `clone_label` | settings/pages.rs | Clone: | Clone: |
| `freeze_f8` | settings/pages.rs | The Freeze's non-autostart F8 rom (Apple ][ or ][+ only) | ROM F8 sem autostart do The Freeze (só Apple ][ e ][+) |
| `game_io` | settings/pages.rs | Game I/O connector: | Porta de jogos: |
| `no_slot_clock` | settings/pages.rs | No-Slot clock | Relógio No-Slot |
| `benchmark_button` | settings/pages.rs | Benchmark emulator | Medir desempenho |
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
| `fastest` | settings/pages.rs | Fastest | Máxima |
| `options_button` | settings/pages.rs | Options... | Opções... |
| `no_options_short` | settings/pages.rs | This card has no options. | Esta Carta não tem opções. |
| `changed_badge` | settings/pages.rs | Changed | Alterada |
| `changes_restart` | settings/pages.rs | {n} change(s) restart the machine when applied | {n} mudança(s) reiniciam a máquina ao aplicar |
| `only_mono_custom` | settings/pages.rs | Only for Monochrome (Custom). | Só no Monocromático (personalizado). |
| `only_custom_speed` | settings/pages.rs | Only at a custom speed. | Só com a velocidade escolhida. |
| `only_cursor_joystick` | settings/pages.rs | Only when a joystick uses the cursor keys. | Só quando um joystick usa as setas. |
| `only_keyboard_joystick` | settings/pages.rs | Only when a joystick uses the keyboard. | Só quando um joystick usa o teclado. |
| `only_clones` | settings/pages.rs | Only for clone models. | Só nos modelos clones. |
| `only_ii_plus` | settings/pages.rs | Apple ][ and ][+ only. | Só no Apple ][ e ][+. |
| `interface_group` | settings/pages.rs | Interface | Interface |
| `theme_label` | settings/pages.rs | Theme: | Tema: |
| `theme_dark` | settings/pages.rs | Dark | Escuro |
| `theme_light` | settings/pages.rs | Light | Claro |
| `theme_system` | settings/pages.rs | Follow system | Seguir o sistema |
| `clipboard_group` | settings/pages.rs | Clipboard | Área de transferência |
| `output_group` | settings/pages.rs | Output | Saída |
| `machine_group` | settings/pages.rs | Machine | Máquina |
| `tools_group` | settings/pages.rs | Tools | Ferramentas |
| `files_group` | settings/pages.rs | Files | Arquivos |
| `language_label` | settings/pages.rs | Language: | Idioma: |

## settings/model.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `model_clone` | settings/model.rs | Clone | Clone |
| `unknown_module` | settings/model.rs | Unknown module | Módulo desconhecido |
| `joy_disabled` | settings/model.rs | Disabled | Desligado |
| `joy_pc1` | settings/model.rs | PC Joystick #1 | Joystick do PC nº 1 |
| `joy_pc2` | settings/model.rs | PC Joystick #2 | Joystick do PC nº 2 |
| `joy_cursors` | settings/model.rs | Keyboard (cursors) | Teclado (setas) |
| `joy_numpad` | settings/model.rs | Keyboard (numpad) | Teclado (numérico) |
| `joy_pc1_stick2` | settings/model.rs | PC Joystick #1 Thumbstick 2 | Joystick do PC nº 1, alavanca 2 |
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
| `hdc_default` | settings/model.rs | Default | Padrão |
| `hdc_block2` | settings/model.rs | Block mode (2 devices) | Modo bloco (2 unidades) |
| `hdc_block4` | settings/model.rs | Block mode (4 devices) | Modo bloco (4 unidades) |
| `tcp_port` | settings/model.rs | TCP port: | Porta TCP: |
| `rom_problem` | settings/model.rs | ROM problem: {e} | Problema na ROM: {e} |
| `custom_rom_name` | settings/model.rs | Custom ROM | ROM personalizada |
| `custom_f8_rom_name` | settings/model.rs | Custom F8 ROM | ROM F8 personalizada |

## settings/options.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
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
| `floppy_n` | settings/options.rs | Floppy {n}: | Disquete {n}: |
| `disk_image` | settings/options.rs | Disk image | Imagem de disco |
| `drive_connected` | settings/options.rs | Drive connected | Drive conectado |
| `sector13` | settings/options.rs | 13-sector Firmware | Firmware de 13 setores |
| `hard_disk_drives` | settings/options.rs | Hard Disk Drives | Discos rígidos |
| `swap_1_2` | settings/options.rs | Swap 1 and 2 | Trocar 1 e 2 |
| `hdd_n` | settings/options.rs | HDD {n}: | HD {n}: |
| `firmware_type` | settings/options.rs | Firmware type: | Tipo de firmware: |
| `serial_port_radio` | settings/options.rs | Serial port | Porta serial |
| `tcp_server` | settings/options.rs | TCP server | Servidor TCP |
| `serial_port_label` | settings/options.rs | Serial Port: | Porta serial: |
| `or_type_name` | settings/options.rs | or type a name: | ou digite um nome: |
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
| `model_jx80_cfg` | settings/options.rs | Epson JX-80 (color) | Epson JX-80 (colorida) |
| `next_job_note` | settings/options.rs | Profile, paper and ribbon changes apply from the next print job. | Perfil, papel e fita valem a partir do próximo Trabalho de impressão. |
| `ribbon_colon` | settings/options.rs | Ribbon: | Fita: |
| `ribbon_new_cfg` | settings/options.rs | New | Nova |
| `ribbon_worn_cfg` | settings/options.rs | Worn | Usada |
| `ribbon_colour` | settings/options.rs | Ribbon color: | Cor da fita: |
| `ink_black` | settings/options.rs | Black | Preto |
| `ink_blue` | settings/options.rs | Blue | Azul |
| `ink_purple` | settings/options.rs | Purple | Roxo |
| `jx80_ink_note_cfg` | settings/options.rs | The JX-80 takes its colors from the program (ESC r); the ribbon color does not apply. | Na JX-80 as cores vêm do programa (ESC r); a cor da fita não se aplica. |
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
| `files_filter` | settings/options.rs | Files | Arquivos |
| `speech_group` | settings/options.rs | Speech | Voz |
| `ssi_main` | settings/options.rs | SSI263  $Cs40 (main): | SSI263  $Cs40 (principal): |
| `ssi_unused` | settings/options.rs | SSI263  $Cs20 (unused): | SSI263  $Cs20 (sem uso): |
| `sound_chips` | settings/options.rs | Sound chips | Chips de som |
| `ay_socket` | settings/options.rs | AY socket {n}: | Soquete AY {n}: |
| `interface` | settings/options.rs | Interface | Interface |
| `virtual_dns` | settings/options.rs | Virtual DNS | DNS virtual |
| `pcap_note` | settings/options.rs | The Uthernet cards send raw Ethernet frames through Npcap (Windows) or libpcap (Linux, macOS). Install it and run with enough privileges to capture, otherwise the card has no network. | As Cartas Uthernet enviam quadros Ethernet crus pelo Npcap (Windows) ou libpcap (Linux, macOS). Instale e rode com permissão de captura; sem isso a Carta fica sem rede. |
| `change_restarts` | settings/options.rs | Changing this card restarts the machine when the configuration is applied. | Mudar esta Carta reinicia a máquina ao aplicar a configuração. |
| `roms_group` | settings/options.rs | ROMs | ROMs |
| `rom_wrong_size` | settings/options.rs | {n} bytes: wrong size | {n} bytes: tamanho errado |
| `rom_embedded_state` | settings/options.rs | Embedded | Embutida |
| `rom_custom_badge` | settings/options.rs | Custom | Personalizada |
| `rom_original_word` | settings/options.rs | original | original |
| `rom_not_original_word` | settings/options.rs | not the original | não é a original |
| `rom_size_line` | settings/options.rs | {size} bytes, {origin} | {size} bytes, {origin} |
| `rom_or` | settings/options.rs | or | ou |
| `rom_no_rom` | settings/options.rs | no ROM in this socket | soquete sem ROM |
| `rom_embedded_word` | settings/options.rs | embedded | embutida |
| `rom_takes` | settings/options.rs | Takes {sizes} bytes. Empty = {without}. | Aceita {sizes} bytes. Vazio = {without}. |
| `mill_memory_map` | settings/options.rs | Memory map | Mapa de memória |
| `mill_original` | settings/options.rs | Original | Original |
| `mill_os9` | settings/options.rs | OS-9 board | Placa do OS-9 |
| `ad8088_memory` | settings/options.rs | Memory | Memória |
| `ad8088_2k` | settings/options.rs | 2K on board | 2K na Carta |
| `ad8088_8k` | settings/options.rs | 8K on board | 8K na Carta |
| `empty_socket` | settings/options.rs | empty socket | soquete vazio |
| `card_disk2` | settings/options.rs | Disk II interface | Interface do Disk II |
| `card_hdc` | settings/options.rs | Hard Disk Controller | Controladora de disco rígido |
| `card_printer` | settings/options.rs | Printer Card | Carta de impressora |
| `card_mouse` | settings/options.rs | Mouse Card | Carta de mouse |

## theme/widgets.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `close_hint` | theme/widgets.rs | Close (Esc) | Fechar (Esc) |

## emu.rs

| chave | arquivo | inglês | português |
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

| chave | arquivo | inglês | português |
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

## backend.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `no_disk_controller` | backend.rs | no disk controller available | nenhuma controladora de disco disponível |
| `no_disk_card` | backend.rs | no Disk II card in this slot | não há placa Disk II neste slot |
| `eject_disk` | backend.rs | Eject | Ejetar |

## machines.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `no_machines_dir` | machines.rs | no machines directory | não há pasta de máquinas |
| `my_apple` | machines.rs | My Apple II | Meu Apple II |
| `builtin_apple2e` | machines.rs | Standard Apple //e | Apple //e padrão |
| `builtin_ramworks` | machines.rs | Apple //e with RamWorks III (1 MB) | Apple //e com RamWorks III (1 MB) |
| `builtin_softcard` | machines.rs | CP/M on the SoftCard | CP/M na SoftCard |
| `builtin_applicard` | machines.rs | CP/M on the Appli-Card | CP/M na Appli-Card |
| `builtin_ad8088` | machines.rs | AD8088: CP/M-86 and MS-DOS | AD8088: CP/M-86 e MS-DOS |
| `builtin_mill` | machines.rs | The Mill (6809) | The Mill (6809) |
| `hint_softcard` | machines.rs | Insert a SoftCard CP/M disk in drive 1. | Insira um disco CP/M da SoftCard no drive 1. |
| `hint_applicard` | machines.rs | Insert an Appli-Card (StarCard) CP/M disk in drive 1. | Insira um disco CP/M da Appli-Card (StarCard) no drive 1. |
| `hint_ad8088` | machines.rs | Insert a hard disk image with CP/M-86 or MS-DOS as hard disk 1. An MS-DOS disk comes with the program. | Insira como disco rígido 1 uma imagem com CP/M-86 ou MS-DOS. Um disco do MS-DOS acompanha o programa. |
| `msdos_insert` | machines_dialog.rs | Insert the MS-DOS disk | Colocar o disco do MS-DOS |
| `msdos_needs_controller` | machines_dialog.rs | To use it, first put the hard disk controller in slot 7. | Para usá-lo, coloque antes a controladora de disco rígido no slot 7. |
| `msdos_inserted` | machines_dialog.rs | The MS-DOS disk is hard disk 1. Save, or use this machine, to keep it. | O disco do MS-DOS é o disco rígido 1. Salve, ou use esta máquina, para gravar. |
| `msdos_failed` | machines_dialog.rs | Cannot make the MS-DOS disk {path}: {e} | Não foi possível criar o disco do MS-DOS {path}: {e} |
| `hint_mill` | machines.rs | Insert an OS-9 disk for The Mill in drive 1. For the demonstration disk, set the card's memory map to Original (F8). | Insira no drive 1 um disco do OS-9 para a The Mill. Para o disco de demonstração, mude o mapa de memória da Carta para Original (F8). |

## benchmark.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `benchmark_report` | benchmark.rs | AppleII-Rust {version}\n\nCPU: {cpu}\n\nPure Video FPS:\t{hires} hires, {text} text\nPure CPU MHz:\t{video_mhz}{tag} (video update)\nPure CPU MHz:\t{full_mhz}{tag} (full-speed)\n\nEXPECTED AVERAGE VIDEO GAME\nPERFORMANCE: {fps} FPS | AppleII-Rust {version}\n\nCPU: {cpu}\n\nQPS só de vídeo:\t{hires} hires, {text} texto\nMHz só de CPU:\t{video_mhz}{tag} (atualizando o vídeo)\nMHz só de CPU:\t{full_mhz}{tag} (velocidade máxima)\n\nDESEMPENHO MÉDIO ESPERADO\nEM JOGOS: {fps} QPS |
| `benchmark_cpu_problem` | benchmark.rs | The emulator has detected a problem while running the CPU benchmark (the program counter left the benchmark code). | O emulador detectou um problema na medição da CPU (o contador de programa saiu do código de teste). |

## help.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `manual_title` | help.rs | AppleII-Rust manual | Manual do AppleII-Rust |
| `search_manual` | help.rs | Search the manual... | Buscar no manual... |
| `search_results` | help.rs | {n} result(s) | {n} resultado(s) |

## printer_window.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `center_title` | printer_window.rs | Printer Center — apple2-rust | Central de Impressoras — apple2-rust |
| `tab_preview` | printer_window.rs | Preview | Visualização |
| `tab_archive` | printer_window.rs | Print archive | Arquivo de impressões |
| `first_page` | printer_window.rs | First page (Home) | Primeira página (Home) |
| `prev_page` | printer_window.rs | Previous page (Page Up) | Página anterior (Page Up) |
| `page_of` | printer_window.rs | Page {page} of {count} | Página {page} de {count} |
| `next_page` | printer_window.rs | Next page (Page Down) | Próxima página (Page Down) |
| `last_page` | printer_window.rs | Last page (End) | Última página (End) |
| `zoom_out` | printer_window.rs | Zoom out (Ctrl+-) | Reduzir (Ctrl+-) |
| `zoom_in` | printer_window.rs | Zoom in (Ctrl++) | Ampliar (Ctrl++) |
| `fit_width` | printer_window.rs | Fit width | Ajustar à largura |
| `reading_archive` | printer_window.rs | reading from the archive… | lendo do Arquivo… |
| `diagnostics` | printer_window.rs | Diagnostics ({n}) | Diagnósticos ({n}) |
| `no_pages` | printer_window.rs | No pages to show. | Nenhuma página para mostrar. |

## printer_panels.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `paper_greenbar` | printer_panels.rs | Green-bar continuous form | Formulário zebrado verde |
| `paper_bluebar` | printer_panels.rs | Blue-bar continuous form | Formulário zebrado azul |
| `paper_plain` | printer_panels.rs | Plain continuous form | Contínuo liso |
| `paper_a4` | printer_panels.rs | A4 | A4 |
| `paper_letter` | printer_panels.rs | Letter | Carta |
| `ink_ignored` | printer_panels.rs | On the Epson JX-80 the colors come from the program (ESC r); the ribbon color does not apply. | Na Epson JX-80 as cores vêm do programa (ESC r); a cor da fita não se aplica. |
| `ribbon_new` | printer_panels.rs | New | Nova |
| `ribbon_worn` | printer_panels.rs | Worn | Usada |
| `country_usa` | printer_panels.rs | USA | EUA |
| `country_france` | printer_panels.rs | France | França |
| `country_germany` | printer_panels.rs | Germany | Alemanha |
| `country_uk` | printer_panels.rs | United Kingdom | Reino Unido |
| `country_denmark1` | printer_panels.rs | Denmark I | Dinamarca I |
| `country_sweden` | printer_panels.rs | Sweden | Suécia |
| `country_italy` | printer_panels.rs | Italy | Itália |
| `country_spain1` | printer_panels.rs | Spain I | Espanha I |
| `country_japan` | printer_panels.rs | Japan | Japão |
| `country_norway` | printer_panels.rs | Norway | Noruega |
| `country_denmark2` | printer_panels.rs | Denmark II | Dinamarca II |
| `country_spain2` | printer_panels.rs | Spain II | Espanha II |
| `country_latin_america` | printer_panels.rs | Latin America | América Latina |
| `printer_status` | printer_panels.rs | Printer {status} | Impressora {status} |
| `no_printer_card` | printer_panels.rs | No Generic Printer card is sending to the virtual printer | Sem Carta Generic Printer enviando à impressora virtual |
| `printer_colon` | printer_panels.rs | Printer: | Impressora: |
| `paper_colon` | printer_panels.rs | Paper: | Papel: |
| `colour_colon` | printer_panels.rs | Color: | Cor: |
| `table_colon` | printer_panels.rs | Table: | Tabela: |
| `country_colon` | printer_panels.rs | Country: | País: |
| `insert_printer_card` | printer_panels.rs | Put a Generic Printer card (virtual printer) in a slot. | Insira uma Carta Generic Printer (impressora virtual) num slot. |
| `setup_note` | printer_panels.rs | Printer, paper, ribbon, color and table apply to the next job; the running job keeps those it started with. | Impressora, papel, fita, cor e tabela valem para o próximo Trabalho; o Trabalho em andamento continua com os que tinha ao começar. |
| `no_job_to_save` | printer_panels.rs | There is no job to save. | Não há Trabalho para salvar. |
| `wait_reading` | printer_panels.rs | Wait: the job is being read from the archive. | Aguarde: o Trabalho está sendo lido do Arquivo. |
| `job_has_no_pages` | printer_panels.rs | The job has no pages yet. | O Trabalho ainda não tem páginas. |
| `save_pdf` | printer_panels.rs | Save PDF… | Salvar PDF… |
| `no_active_job` | printer_panels.rs | There is no job in progress. | Não há Trabalho em andamento. |
| `finish_job` | printer_panels.rs | Finish job | Concluir Trabalho |
| `cancel_job` | printer_panels.rs | Cancel job | Cancelar Trabalho |
| `jobs_heading` | printer_panels.rs | Jobs | Trabalhos |
| `no_jobs` | printer_panels.rs | No print jobs. | Nenhum Trabalho de impressão. |
| `archive_id` | printer_panels.rs | Archive id: {id} | Id no Arquivo: {id} |
| `ink_colour` | printer_panels.rs | color | colorida |
| `job_options` | printer_panels.rs | {model}, {paper}, {ribbon} ribbon, {ink}, {table}/{country} | {model}, {paper}, fita {ribbon}, {ink}, {table}/{country} |
| `archive_heading` | printer_panels.rs | Print archive | Arquivo de impressões |
| `archive_count` | printer_panels.rs | {n} job(s); nothing is deleted unless you ask | {n} Trabalho(s); nada é apagado sem o seu pedido |
| `col_title` | printer_panels.rs | Title | Título |
| `col_date` | printer_panels.rs | Date | Data |
| `col_machine` | printer_panels.rs | Machine | Máquina |
| `col_transport` | printer_panels.rs | Transport | Transporte |
| `col_pages` | printer_panels.rs | Pages | Páginas |
| `col_state` | printer_panels.rs | State | Estado |
| `col_versions` | printer_panels.rs | Versions | Versões |
| `machine_slot` | printer_panels.rs | {machine} (slot {slot}) | {machine} (slot {slot}) |
| `damaged` | printer_panels.rs | damaged | danificado |
| `select_job` | printer_panels.rs | Select a job in the list. | Selecione um Trabalho na lista. |
| `damaged_job` | printer_panels.rs | Damaged job: {why} | Trabalho danificado: {why} |
| `title_label` | printer_panels.rs | Title: | Título: |
| `title_hint` | printer_panels.rs | First printed line and date; edit freely. The job id is shown beside it. | Primeira linha impressa e data; edite à vontade. O id do Trabalho fica ao lado. |
| `save_title` | printer_panels.rs | Save title | Salvar título |
| `title_unchanged` | printer_panels.rs | The title has not changed. | O título não foi alterado. |
| `note_label` | printer_panels.rs | Note: | Nota: |
| `save_note` | printer_panels.rs | Save note | Salvar nota |
| `note_unchanged` | printer_panels.rs | The note has not changed. | A nota não foi alterada. |
| `versions_heading` | printer_panels.rs | Versions | Versões |
| `no_versions` | printer_panels.rs | No versions recorded yet. | Sem versões registradas ainda. |
| `version_line` | printer_panels.rs | v{id} — {options} — {pages} page(s) — {created} | v{id} — {options} — {pages} página(s) — {created} |
| `in_preview` | printer_panels.rs | (in preview) | (na prévia) |
| `job_not_closed` | printer_panels.rs | The job in progress has no closed version yet. | O Trabalho em andamento ainda não tem versão fechada. |
| `version_has_no_pages` | printer_panels.rs | This version has no pages. | Esta versão não tem páginas. |
| `raw_saved_entry` | printer_panels.rs | Raw bytes saved: {path} | Bytes brutos salvos: {path} |
| `pdf_saved_entry` | printer_panels.rs | PDF saved (version {version}): {path} | PDF salvo (versão {version}): {path} |
| `reprint_heading` | printer_panels.rs | Reprint with another printer, paper, ribbon, color, table or country (creates a new version) | Reimprimir com outra impressora, papel, fita, cor, tabela ou país (gera uma nova versão) |
| `ribbon_named` | printer_panels.rs | Ribbon {ribbon} | Fita {ribbon} |
| `table_named` | printer_panels.rs | Table {table} | Tabela {table} |
| `country_named` | printer_panels.rs | Country {country} | País {country} |
| `reprint` | printer_panels.rs | Reprint | Reimprimir |
| `reprint_blocked` | printer_panels.rs | The job in progress can only be reprinted after it finishes. | O Trabalho em andamento só pode ser reimpresso depois de concluído. |
| `reprint_note` | printer_panels.rs | Table and country are the printer's switches for this version (the program can still change them by commands); reprinting does not change the recorded bytes. | Tabela e país são as chaves da impressora para esta versão (o programa ainda pode trocá-los por comandos); reimprimir não altera os bytes gravados. |
| `delete_job` | printer_panels.rs | Delete job… | Apagar Trabalho… |
| `delete_blocked` | printer_panels.rs | The job in progress cannot be deleted; use Cancel job. | O Trabalho em andamento não pode ser apagado; use Cancelar Trabalho. |
| `cancel_job_question` | printer_panels.rs | Cancel the job in progress? It is closed on the printer and marked as cancelled; what was already printed stays in the archive (nothing is deleted). | Cancelar o Trabalho em andamento? Ele é fechado na impressora e marcado como cancelado; o que já foi impresso continua no Arquivo (nada é apagado). |
| `delete_job_question` | printer_panels.rs | Delete "{title}" from the print archive? This cannot be undone. | Apagar "{title}" do Arquivo de impressões? Isto não pode ser desfeito. |
| `back` | printer_panels.rs | Back | Voltar |
| `save_pdf_window` | printer_panels.rs | Save PDF | Salvar PDF |
| `pages_colon` | printer_panels.rs | Pages: | Páginas: |
| `all_pages` | printer_panels.rs | all ({n}) | todas ({n}) |
| `page_range` | printer_panels.rs | range | intervalo |
| `range_from` | printer_panels.rs | from | de |
| `range_to` | printer_panels.rs | to | até |
| `include_cover` | printer_panels.rs | Include cover sheet | Incluir folha de rosto (capa) |
| `title_note_kept` | printer_panels.rs | Title and note are also kept in the print archive. | Título e nota também ficam no Arquivo de impressões. |
| `choose_file` | printer_panels.rs | Choose file… | Escolher arquivo… |
| `profile_caption` | printer_panels.rs | Profile | Perfil |
| `job_transport_caption` | printer_panels.rs | Job transport | Transporte do Trabalho |
| `status_slot` | printer_panels.rs | {machine}, slot {slot} | {machine}, slot {slot} |
| `cancel_job_title` | printer_panels.rs | Cancel the job? | Cancelar o Trabalho? |
| `delete_job_ask_title` | printer_panels.rs | Delete job? | Apagar Trabalho? |

## printer_model.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `status_offline` | printer_model.rs | off | desligada |
| `status_online` | printer_model.rs | online | online |
| `status_receiving` | printer_model.rs | receiving | recebendo |
| `status_waiting` | printer_model.rs | waiting | aguardando |
| `status_finished` | printer_model.rs | finished | concluído |
| `status_error` | printer_model.rs | error | erro |
| `job_receiving` | printer_model.rs | receiving | recebendo |
| `job_finished` | printer_model.rs | finished | concluído |
| `job_cancelled` | printer_model.rs | cancelled | cancelado |
| `job_failed` | printer_model.rs | with error | com erro |

## printer_hub.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `invalid_job_id` | printer_hub.rs | invalid job identifier: {id} | identificador de trabalho inválido: {id} |
| `queue_full` | printer_hub.rs | The print queue filled up: {dropped} byte(s) from the Apple II were not kept (the job in progress is incomplete) | A fila de impressão encheu: {dropped} byte(s) do Apple II não foram guardados (o Trabalho em andamento fica incompleto) |
| `cannot_read_job` | printer_hub.rs | Could not read job {job}: {e} | Não foi possível ler o Trabalho {job}: {e} |
| `pdf_saved` | printer_hub.rs | PDF saved to {path} ({pages} page(s)) | PDF salvo em {path} ({pages} página(s)) |
| `pdf_failed` | printer_hub.rs | Could not save the PDF: {e} | Falha ao salvar o PDF: {e} |
| `raw_saved` | printer_hub.rs | Raw bytes saved to {path} ({n} bytes) | Bytes brutos salvos em {path} ({n} bytes) |
| `raw_failed` | printer_hub.rs | Could not save the raw bytes: {e} | Falha ao salvar os bytes brutos: {e} |
| `storage_error` | printer_hub.rs | Storage: {e} | Armazenamento: {e} |
| `reprint_done` | printer_hub.rs | Reprint ready: version {version} of job {job} | Reimpressão pronta: versão {version} do Trabalho {job} |
| `interrupted_job` | printer_hub.rs | job interrupted | Trabalho interrompido |
| `damaged_title` | printer_hub.rs | {id} (damaged) | {id} (danificado) |
| `version_label` | printer_hub.rs | {title} (version {version}) | {title} (versão {version}) |
| `job_cancelled_notice` | printer_hub.rs | Job cancelled: closed on the printer and marked as cancelled; the bytes stay in the print archive. | Trabalho cancelado: fechado na impressora e marcado como cancelado; os bytes continuam no Arquivo de impressões. |
| `pdf_damaged` | printer_hub.rs | Could not save the PDF: the job is damaged ({why}) | Falha ao salvar o PDF: o Trabalho está danificado ({why}) |
| `raw_invalid_id` | printer_hub.rs | Could not save the raw bytes: invalid job identifier: {job} | Falha ao salvar os bytes brutos: identificador de trabalho inválido: {job} |
| `raw_damaged` | printer_hub.rs | Could not save the raw bytes: the job is damaged ({why}) | Falha ao salvar os bytes brutos: o Trabalho está danificado ({why}) |
| `raw_too_big` | printer_hub.rs | {path}: {size} bytes exceed the {mib} MiB copy limit | {path}: {size} bytes passam do limite de {mib} MiB para cópia |
| `transport_auto` | printer_hub.rs | Automatic | Automático |
| `date_format` | printer_hub.rs | %Y-%m-%d %H:%M | %d/%m/%Y %H:%M |
| `pdf_default_title` | printer_hub.rs | Apple II printout | Impressão do Apple II |
| `cover_date` | printer_hub.rs | Date | Data |
| `cover_machine` | printer_hub.rs | Machine | Máquina |
| `cover_printer` | printer_hub.rs | Printer | Impressora |
| `cover_author` | printer_hub.rs | Author | Autor |
| `cover_note` | printer_hub.rs | Note | Nota |
| `cover_generated_by` | printer_hub.rs | Generated by | Gerado por |

## machines_dialog.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `machines_title` | machines_dialog.rs | Machines | Máquinas |
| `use_machine` | machines_dialog.rs | Use this machine | Usar esta máquina |
| `machine_new` | machines_dialog.rs | New | Nova |
| `machine_duplicate` | machines_dialog.rs | Duplicate | Duplicar |
| `machine_rename` | machines_dialog.rs | Rename | Renomear |
| `machine_delete` | machines_dialog.rs | Delete | Apagar |
| `machines_restore` | machines_dialog.rs | Restore built-in machines | Restaurar as prontas |
| `current_cannot_be_deleted` | machines_dialog.rs | The machine in use cannot be deleted. | A máquina em uso não pode ser apagada. |
| `machine_in_use` | machines_dialog.rs | In use | Em uso |
| `machine_changed` | machines_dialog.rs | Changed | Alterada |
| `machine_damaged` | machines_dialog.rs | Damaged file | Arquivo danificado |
| `machine_damaged_detail` | machines_dialog.rs | This file cannot be read. It was left as it is. | Não foi possível ler este arquivo. Ele foi deixado como está. |
| `machine_name_label` | machines_dialog.rs | Name: | Nome: |
| `new_machine_title` | machines_dialog.rs | New machine | Nova máquina |
| `duplicate_machine_title` | machines_dialog.rs | Duplicate machine | Duplicar máquina |
| `rename_machine_title` | machines_dialog.rs | Rename machine | Renomear máquina |
| `copy_of` | machines_dialog.rs | {name} (copy) | {name} (cópia) |
| `delete_machine_title` | machines_dialog.rs | Delete machine? | Apagar a máquina? |
| `delete_machine_question` | machines_dialog.rs | Delete "{name}"? Disk images are not touched. | Apagar "{name}"? As imagens de disco não são tocadas. |
| `name_empty` | machines_dialog.rs | Type a name. | Digite um nome. |
| `name_too_long` | machines_dialog.rs | The name is too long. | O nome é longo demais. |
| `name_bad` | machines_dialog.rs | The name has characters that cannot be used. | O nome tem caracteres que não podem ser usados. |
| `name_taken` | machines_dialog.rs | There is already a machine with this name. | Já há uma máquina com esse nome. |
| `switch_question` | machines_dialog.rs | The Apple II restarts to use "{name}". Unsaved work is lost. | O Apple II reinicia para usar "{name}". O que não foi salvo se perde. |
| `save_machine_question` | machines_dialog.rs | The Apple II restarts because the machine in use has changed. Unsaved work is lost. | O Apple II reinicia porque a máquina em uso mudou. O que não foi salvo se perde. |
| `machine_model_label` | machines_dialog.rs | Model: | Modelo: |
| `aux_label` | machines_dialog.rs | Aux memory: | Memória aux.: |
| `no_aux_slot` | machines_dialog.rs | This model has no auxiliary slot. | Este modelo não tem slot auxiliar. |
| `slots_section` | machines_dialog.rs | Slots | Slots |
| `built_in` | machines_dialog.rs | built in | embutida |
| `remove_card` | machines_dialog.rs | Remove | Tirar |
| `add_card` | machines_dialog.rs | Add | Colocar |
| `cards_out` | machines_dialog.rs | Cards not installed (add to slot {n}) | Cartas não colocadas (colocar no slot {n}) |
| `cards_again` | machines_dialog.rs | Already installed | Já colocadas |
| `unfit_aux_only` | machines_dialog.rs | goes in the auxiliary slot (aux memory, above) | vai no slot auxiliar (memória aux., acima) |
| `unfit_no_aux` | machines_dialog.rs | this model has no auxiliary slot | este modelo não tem slot auxiliar |
| `unfit_slot0_only` | machines_dialog.rs | goes only in slot 0 | só vai no slot 0 |
| `unfit_not_slot0` | machines_dialog.rs | does not fit slot 0 | não cabe no slot 0 |
| `unfit_built_in` | machines_dialog.rs | built into this model | já vem embutida neste modelo |
| `unfit_already` | machines_dialog.rs | already in slot {n} | já está no slot {n} |
| `unfit_conflict` | machines_dialog.rs | conflicts with the {card} in slot {n} | conflita com a {card} do slot {n} |
| `drive_label` | machines_dialog.rs | Drive {n} | Drive {n} |
| `hard_disk_label` | machines_dialog.rs | Hard disk {n} | Disco rígido {n} |
| `choose_disk` | machines_dialog.rs | Choose... | Escolher... |
| `disk_missing` | machines_dialog.rs | File not found. Choose it again or eject. | Arquivo não encontrado. Escolha de novo ou ejete. |
| `select_disk_title` | machines_dialog.rs | Select disk image | Escolha a imagem de disco |
| `card_options_elsewhere` | machines_dialog.rs | Card options are in the Configuration (F8). | As opções de cada Carta ficam na Configuração (F8). |

## machines_dialog/board.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `view_board` | machines_dialog/board.rs | Motherboard | Placa-mãe |
| `view_list` | machines_dialog/board.rs | List | Lista |
| `slot_name` | machines_dialog/board.rs | Slot {n} | Slot {n} |
| `aux_slot` | machines_dialog/board.rs | Auxiliary slot | Slot auxiliar |
| `aux_badge` | machines_dialog/board.rs | AUX | AUX |
| `board_of` | machines_dialog/board.rs | Motherboard of the {model}, seen from above; the keyboard is at the bottom | Placa-mãe do {model}, vista de cima; o teclado fica embaixo |
| `put_a_card` | machines_dialog/board.rs | Add a card | Colocar uma Carta |
| `swap_for` | machines_dialog/board.rs | Swap for | Trocar por |
| `cards_unfit` | machines_dialog/board.rs | Do not fit here | Não cabem aqui |
| `about_empty` | machines_dialog/board.rs | Nothing in this slot. Pick a card below. | Nada neste slot. Escolha uma Carta abaixo. |
| `about_fixed` | machines_dialog/board.rs | It comes with this model and cannot be removed. | Vem com este modelo e não pode ser tirada. |
| `about_unknown` | machines_dialog/board.rs | A card added by a module, with no description yet. | Carta de um módulo, ainda sem descrição. |
| `about_diskii` | machines_dialog/board.rs | Controls two 5.25-inch floppy drives. Its usual slot is 6. | Controla dois drives de disquete de 5,25 polegadas. O slot habitual é o 6. |
| `about_hdc` | machines_dialog/board.rs | Hard disk controller for ProDOS volumes. Its usual slot is 7. | Controladora de disco rígido para volumes ProDOS. O slot habitual é o 7. |
| `about_parallel` | machines_dialog/board.rs | Parallel printer interface: what the Apple II prints goes to the Printer Center. Its usual slot is 1. | Interface paralela de impressora: o que o Apple II imprime vai para a Central de Impressoras. O slot habitual é o 1. |
| `about_mouse` | machines_dialog/board.rs | Interface of the Apple mouse, with a 6821 and a 68705 microcontroller of its own. | Interface do mouse da Apple, com um 6821 e um microcontrolador 68705 próprios. |
| `about_languagecard` | machines_dialog/board.rs | 16K of RAM in place of the ROMs: takes the ][ and the ][ Plus to 64K. It goes in slot 0. | 16K de RAM no lugar das ROMs: leva o ][ e o ][ Plus a 64K. Vai no slot 0. |
| `about_saturn` | machines_dialog/board.rs | Eight banks of 16K that work as a Language Card: 128K more. | Oito bancos de 16K que funcionam como Language Card: 128K a mais. |
| `about_ssc` | machines_dialog/board.rs | Serial port with a 6551: modem, serial printer or, in this program, a TCP connection. Its usual slot is 2. | Porta serial com um 6551: modem, impressora serial ou, neste programa, uma conexão TCP. O slot habitual é o 2. |
| `about_fourplay` | machines_dialog/board.rs | Four digital joystick ports, for games of up to four players. | Quatro portas de joystick digital, para jogos de até quatro pessoas. |
| `about_snesmax` | machines_dialog/board.rs | Two ports for SNES controllers. | Duas portas para controles de SNES. |
| `about_mockingboard` | machines_dialog/board.rs | Music in six voices and sound effects: two AY-3-8913, each driven by a 6522. Its usual slot is 4. | Música em seis vozes e efeitos sonoros: dois AY-3-8913, cada um comandado por um 6522. O slot habitual é o 4. |
| `about_phasor` | machines_dialog/board.rs | Twelve voices from four AY-3-8913. It also runs what was written for the Mockingboard. | Doze vozes com quatro AY-3-8913. Também roda o que foi feito para a Mockingboard. |
| `about_sam` | machines_dialog/board.rs | Software Automatic Mouth: an 8-bit converter that gives the Apple II a voice. | Software Automatic Mouth: um conversor de 8 bits que dá voz ao Apple II. |
| `about_uthernet` | machines_dialog/board.rs | Ethernet with the CS8900A chip, for network programs. | Ethernet com o chip CS8900A, para programas de rede. |
| `about_uthernet2` | machines_dialog/board.rs | Ethernet with the W5100 chip, which has TCP/IP built in. | Ethernet com o chip W5100, que já traz o TCP/IP. |
| `about_vidhd` | machines_dialog/board.rs | Shows the Super Hi-Res modes of the IIgs on the Apple II. | Mostra no Apple II os modos Super Hi-Res do IIgs. |
| `about_z80` | machines_dialog/board.rs | A Z80 processor beside the 6502: runs CP/M-80. | Um processador Z80 ao lado do 6502: roda o CP/M-80. |
| `about_std80` | machines_dialog/board.rs | Text in 80 columns, with 1K for the other half of the screen. | Texto em 80 colunas, com 1K para a outra metade da tela. |
| `about_ext80` | machines_dialog/board.rs | Text in 80 columns and 64K more: 128K in all, with double hi-res graphics. | Texto em 80 colunas e mais 64K: 128K ao todo, com gráficos de alta resolução dupla. |
| `about_rw3` | machines_dialog/board.rs | 80 columns and auxiliary memory in banks of 64K, from 64K to 16 MB. | 80 colunas e memória auxiliar em bancos de 64K, de 64K a 16 MB. |
| `about_onboard` | machines_dialog/board.rs | The 16K the //e has on the motherboard, in place of the Language Card. | Os 16K que o //e traz na placa-mãe, no lugar da Language Card. |
| `about_clock` | machines_dialog/board.rs | Clock and calendar with a battery. | Relógio e calendário com bateria. |
| `about_echo` | machines_dialog/board.rs | Speech synthesiser with the TMS5220 chip. | Sintetizador de voz com o chip TMS5220. |
| `about_megaaudio` | machines_dialog/board.rs | A sound card of today, compatible with the Mockingboard. | Carta de som dos dias de hoje, compatível com a Mockingboard. |
| `about_sdmusic` | machines_dialog/board.rs | A sound card of today that plays from an SD card, compatible with the Mockingboard. | Carta de som dos dias de hoje que toca a partir de um cartão SD, compatível com a Mockingboard. |
| `about_breakpointcard` | machines_dialog/board.rs | A card for testing the debugger's breakpoints. | Carta de teste dos pontos de parada do depurador. |
| `about_themill` | machines_dialog/board.rs | A 6809 processor beside the 6502: runs OS-9. | Um processador 6809 ao lado do 6502: roda o OS-9. |
| `about_applicard` | machines_dialog/board.rs | A Z80 with 64K of its own: runs CP/M-80 and uses the Apple II as terminal and disk. | Um Z80 com 64K próprios: roda o CP/M-80 e usa o Apple II como terminal e disco. |
| `about_ad8088` | machines_dialog/board.rs | An 8088 processor that shares the memory of the Apple II: runs CP/M-86 and MS-DOS. | Um processador 8088 que divide a memória do Apple II: roda o CP/M-86 e o MS-DOS. |

## lang.rs

| chave | arquivo | inglês | português |
|---|---|---|---|
| `language_system` | lang.rs | Follow the system | Seguir o sistema |

## Textos que ficam fora da base

| origem | o que é | por quê |
|---|---|---|
| apple2-printer (`spool.rs`) | avisos na Central e o título automático "Impressão sem texto — data" | o título é gravado no Arquivo; traduzir exige mudar o crate |
| apple2-printer (diagnósticos da Página) | lista "Diagnósticos" da prévia | gerada pelo crate |
| apple2-config (`roms.rs`, `store.rs`) | detalhe dos avisos de ROM e da migração | a moldura do aviso é traduzida |
| Módulos de Carta | erros ao montar a Carta ("The Mill: the PROM must be…") | vêm do crate da Carta |
| apple2-config (`cmdline.rs`), `main.rs`, logs | linha de comando e logs | CA-05 |
| apple2-video | descrição do Tipo de vídeo na barra de estado e no título | vem do crate |
| apple2-debugger | console do depurador | comandos do AppleWin |
| apple2-storage, apple2-savestate, sistema operacional | textos de erro anexados a avisos (`{e}`) | vêm prontos |
| apple2-rust-web | frontend web | fora do #125 |

## Manual

O manual da Ajuda não passa pelo `lang.rs`: são dois conjuntos de arquivos, `docs/manual/*.md`
(português) e `docs/manual/en/*.md` (inglês), embutidos pelas listas `MANUAL` e `MANUAL_EN` de
`help.rs`. A Ajuda mostra o do idioma em uso. O `impressora.html` tem a versão `en/printer.html`.
