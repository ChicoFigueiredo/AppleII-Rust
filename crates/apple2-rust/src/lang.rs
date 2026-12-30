//! Interface texts in Portuguese and English (issue #125). Every text is one method of [`Lang`]
//! with both languages side by side: leaving a translation out does not compile. Screens call
//! `lang::current()` each frame, so a change of language shows at once, without restarting.
//!
//! The inventory, with the file each text comes from, is in `docs/ui/textos.md`.
//! Not translated: card names, model names, command-line options, configuration keys and logs.

use apple2_config::settings::Language;
use std::cell::Cell;
use std::fmt::Display;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

/// The language the interface is drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Pt,
}

impl Lang {
    /// Portuguese for a tag starting with "pt" (`pt_BR.UTF-8`, `pt-PT`), English otherwise.
    pub fn from_tag(tag: &str) -> Lang {
        let start = tag.trim().get(..2);
        if start.is_some_and(|s| s.eq_ignore_ascii_case("pt")) {
            Lang::Pt
        } else {
            Lang::En
        }
    }

    /// The language of the "Language" preference, given the system's one.
    pub fn resolve(pref: Language, system: Lang) -> Lang {
        match pref {
            Language::System => system,
            Language::Portuguese => Lang::Pt,
            Language::English => Lang::En,
        }
    }

    /// Entry of the "Language" selector. The language names are written in their own language.
    pub fn language_name(self, pref: Language) -> &'static str {
        match pref {
            Language::System => self.language_system(),
            Language::Portuguese => "Português",
            Language::English => "English",
        }
    }
}

static PORTUGUESE: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// (system's language, language in use) of a thread cut off from the process-wide one.
    static ISOLATED: Cell<Option<(Lang, Lang)>> = const { Cell::new(None) };
}

/// For tests, which run side by side in one process: from now on this thread has a language of
/// its own, in English or Portuguese, and takes `system` as the language of the system.
#[doc(hidden)]
pub fn isolate_thread(system: Lang) {
    ISOLATED.with(|i| i.set(Some((system, system))));
}

/// The language in use (English until [`apply`] runs).
pub fn current() -> Lang {
    if let Some((_, lang)) = ISOLATED.with(Cell::get) {
        return lang;
    }
    if PORTUGUESE.load(Ordering::Relaxed) {
        Lang::Pt
    } else {
        Lang::En
    }
}

/// Puts the preference of the settings in force: call at start and whenever it changes.
pub fn apply(pref: Language) {
    let lang = Lang::resolve(pref, system());
    match ISOLATED.with(Cell::get) {
        Some((system, _)) => ISOLATED.with(|i| i.set(Some((system, lang)))),
        None => PORTUGUESE.store(lang == Lang::Pt, Ordering::Relaxed),
    }
}

/// The system's language, asked once per run.
pub fn system() -> Lang {
    if let Some((system, _)) = ISOLATED.with(Cell::get) {
        return system;
    }
    static SYSTEM: OnceLock<Lang> = OnceLock::new();
    *SYSTEM.get_or_init(|| {
        let tag = os_tag().or_else(|| env_tag(|k| std::env::var(k).ok()));
        tag.map_or(Lang::En, |t| Lang::from_tag(&t))
    })
}

/// The message language of a POSIX environment: `LC_ALL`, `LC_MESSAGES`, `LANG`, and the GNU
/// `LANGUAGE` list, which wins unless the locale is "C".
fn env_tag(var: impl Fn(&str) -> Option<String>) -> Option<String> {
    let get = |k: &str| var(k).filter(|v| !v.is_empty());
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter().find_map(get);
    let c_locale = locale
        .as_deref()
        .is_some_and(|l| l == "C" || l == "POSIX" || l.starts_with("C."));
    if !c_locale {
        let list = get("LANGUAGE");
        if let Some(first) = list
            .as_deref()
            .and_then(|l| l.split(':').find(|s| !s.is_empty()))
        {
            return Some(first.to_string());
        }
    }
    locale
}

/// The display language where it is not in the environment: Windows (registry, read with
/// `reg.exe`) and macOS (`defaults`). No FFI: the crate forbids `unsafe`.
fn os_tag() -> Option<String> {
    match std::env::consts::OS {
        "windows" => [
            (r"HKCU\Control Panel\Desktop", "PreferredUILanguages"),
            (
                r"HKCU\Control Panel\Desktop\MuiCached",
                "MachinePreferredUILanguages",
            ),
            (r"HKCU\Control Panel\International", "LocaleName"),
        ]
        .into_iter()
        .find_map(|(key, value)| reg_tag(&output_of("reg", &["query", key, "/v", value])?)),
        "macos" => apple_tag(&output_of("defaults", &["read", "-g", "AppleLanguages"])?),
        _ => None,
    }
}

fn output_of(program: &str, args: &[&str]) -> Option<String> {
    let mut command = std::process::Command::new(program);
    command.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: the windowed program must not flash a console.
        command.creation_flags(0x0800_0000);
    }
    let out = command.output().ok().filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// `    PreferredUILanguages    REG_MULTI_SZ    pt-BR\0en-US` -> `pt-BR\0en-US` (the first
/// language leads, and only the start of the tag matters).
fn reg_tag(output: &str) -> Option<String> {
    let mut words = output.split_whitespace();
    words.find(|w| w.starts_with("REG_"))?;
    words.next().map(str::to_string)
}

/// First entry of the `( "pt-BR", "en-US" )` list printed by `defaults`.
fn apple_tag(output: &str) -> Option<String> {
    output
        .split(['(', ')', ',', '"', '\n', ' '])
        .find(|s| !s.is_empty())
        .map(str::to_string)
}

/// Declares the texts: `name => "English", "Português";` gives `Lang::name() -> &str`, and
/// `name(arg: Type) => "..{arg}..", "..{arg}..";` gives `Lang::name(arg) -> String`.
macro_rules! texts {
    ($($name:ident $(($($arg:ident: $ty:ty),+))? => $en:literal, $pt:literal;)*) => {
        impl Lang {
            $(texts!(@method $name [$($($arg: $ty),+)?] $en, $pt);)*
        }

        /// (name, English, Portuguese) of every text, for the tests.
        #[cfg(test)]
        const ALL: &[(&str, &str, &str)] = &[$((stringify!($name), $en, $pt)),*];
    };
    (@method $name:ident [] $en:literal, $pt:literal) => {
        pub fn $name(self) -> &'static str {
            match self {
                Lang::En => $en,
                Lang::Pt => $pt,
            }
        }
    };
    (@method $name:ident [$($arg:ident: $ty:ty),+] $en:literal, $pt:literal) => {
        #[allow(clippy::too_many_arguments)]
        pub fn $name(self, $($arg: $ty),+) -> String {
            match self {
                Lang::En => format!($en),
                Lang::Pt => format!($pt),
            }
        }
    };
}

texts! {
    // ---- comum (várias telas)
    ok =>
        "OK",
        "OK";
    cancel =>
        "Cancel",
        "Cancelar";
    apply =>
        "Apply",
        "Aplicar";
    none =>
        "(none)",
        "(nenhum)";
    empty_paren =>
        "(empty)",
        "(vazio)";
    empty =>
        "Empty",
        "Vazio";
    browse =>
        "Browse...",
        "Procurar...";
    clear =>
        "Clear",
        "Limpar";
    could_not_save_settings(e: &dyn Display) =>
        "Could not save settings: {e}",
        "Não foi possível salvar as configurações: {e}";

    // ---- ui.rs
    caps_lock =>
        "Caps Lock",
        "Caps Lock";
    run_paused =>
        "Run (paused)",
        "Executar (pausado)";
    reboot_title =>
        "Reboot",
        "Reiniciar";
    reboot_question =>
        "Are you sure you want to reboot?\n(All data will be lost!)",
        "Reiniciar mesmo?\n(Todos os dados serão perdidos!)";
    benchmarks_title =>
        "Benchmarks",
        "Medição de desempenho";
    benchmark_running =>
        "Running the benchmark (about 7 seconds)...",
        "Medindo o desempenho (cerca de 7 segundos)...";

    // ---- toolbar.rs
    tool_machines =>
        "Machines",
        "Máquinas";
    tool_help =>
        "Help",
        "Ajuda";
    tool_run =>
        "Run",
        "Executar";
    tool_drive1 =>
        "Drive 1",
        "Drive 1";
    tool_drive2 =>
        "Drive 2",
        "Drive 2";
    tool_swap =>
        "Swap",
        "Trocar";
    tool_fullscreen =>
        "Full",
        "Tela cheia";
    tool_debug =>
        "Debug",
        "Depurar";
    tool_settings =>
        "Config",
        "Config";
    tool_printer =>
        "Printer",
        "Impressora";
    drive_absent(n: usize) =>
        "Drive {n}: -",
        "Drive {n}: -";
    paused =>
        "PAUSED",
        "PAUSADO";
    debugger =>
        "DEBUGGER",
        "DEPURADOR";
    max_speed =>
        "MAX SPEED",
        "VELOCIDADE MÁXIMA";
    audio_underruns(n: u64) =>
        "audio underruns: {n}",
        "falhas de áudio: {n}";

    // ---- overlay.rs
    release_mouse =>
        "Ctrl+click to release the mouse",
        "Ctrl+clique solta o mouse";
    capture_mouse =>
        "Click to capture the mouse",
        "Clique para capturar o mouse";

    // ---- disk_ui.rs
    new_disk_blank =>
        "Blank data disk",
        "Disco de dados vazio";
    new_disk_dos33 =>
        "DOS 3.3 system disk",
        "Disco de sistema DOS 3.3";
    new_disk_prodos =>
        "ProDOS disk",
        "Disco ProDOS";
    size_floppy =>
        "140K floppy",
        "Disquete de 140K";
    size_800k =>
        "800K (3.5\")",
        "800K (3,5\")";
    size_hd5 =>
        "5MB hard disk",
        "Disco rígido de 5 MB";
    size_hd32 =>
        "32MB hard disk",
        "Disco rígido de 32 MB";
    drive_title(n: usize) =>
        "Drive {n}",
        "Drive {n}";
    insert_disk =>
        "Insert disk image...",
        "Inserir imagem de disco...";
    insert_disk_ro =>
        "Insert disk image (read only)...",
        "Inserir imagem (somente leitura)...";
    insert_disk_ro_hint =>
        "Open as Read Only: the disk is mounted write-protected",
        "Abrir como somente leitura: o disco entra protegido contra gravação";
    eject =>
        "Eject",
        "Ejetar";
    write_protected =>
        "Write protected",
        "Protegido contra gravação";
    swap_drives =>
        "Swap drives",
        "Trocar os drives";
    insert_recent =>
        "Insert recent",
        "Inserir recente";
    create_disk_button =>
        "Create new disk...",
        "Criar disco novo...";
    create_disk_title =>
        "Create new disk",
        "Criar disco novo";
    create_and_insert =>
        "Create and insert",
        "Criar e inserir";
    create =>
        "Create",
        "Criar";
    create_on_hard_disk(n: usize) =>
        "Create on hard disk {n}",
        "Criar no disco rígido {n}";
    new_disk_needs_controller =>
        "For this size, first put a hard disk controller in a slot.",
        "Para este tamanho, coloque antes uma controladora de disco rígido num slot.";
    new_disk_units_full =>
        "All hard disk units are in use: unplug one first.",
        "Todas as unidades de disco rígido estão ocupadas: desconecte uma antes.";
    new_disk_image =>
        "New disk image",
        "Nova imagem de disco";
    cannot_create(path: &dyn Display, e: &dyn Display) =>
        "Cannot create {path}: {e}",
        "Não foi possível criar {path}: {e}";
    hard_disks(slot: usize) =>
        "Hard disks (slot {slot})",
        "Discos rígidos (slot {slot})";
    hdd_named(n: usize, name: &str) =>
        "HDD {n}: {name}",
        "HD {n}: {name}";
    select =>
        "Select...",
        "Escolher...";
    hard_disk_image =>
        "Hard disk image",
        "Imagem de disco rígido";
    hard_disk_images =>
        "Hard disk images",
        "Imagens de disco rígido";
    unplug =>
        "Unplug",
        "Desconectar";

    // ---- app.rs
    select_disk(n: usize) =>
        "Select disk image for drive {n}",
        "Escolha a imagem de disco do drive {n}";
    select_disk_ro(n: usize) =>
        "Select disk image for drive {n} (read only)",
        "Escolha a imagem de disco do drive {n} (somente leitura)";
    disk_images =>
        "Disk images",
        "Imagens de disco";
    screenshot_saved(path: &dyn Display) =>
        "Screenshot: {path}",
        "Captura de tela: {path}";
    screenshot_failed(e: &dyn Display) =>
        "Screenshot failed: {e}",
        "Falha na captura de tela: {e}";
    benchmark_failed(e: &dyn Display) =>
        "Benchmark failed: {e}",
        "Falha na medição: {e}";

    // ---- app.rs
    archive_unavailable(e: &dyn Display, path: &dyn Display) =>
        "Print archive unavailable ({e}); using {path}",
        "Arquivo de impressões indisponível ({e}); usando {path}";
    virtual_printer_unavailable(e: &dyn Display) =>
        "Virtual printer unavailable: {e}",
        "Impressora virtual indisponível: {e}";
    save_pdf_title =>
        "Save PDF",
        "Salvar PDF";
    save_raw_title =>
        "Save raw bytes",
        "Salvar bytes brutos";
    default_print_name =>
        "print",
        "impressao";

    // ---- state_io.rs
    select_state_save =>
        "Select Save State file",
        "Escolha o arquivo do estado salvo";
    select_state_load =>
        "Select Save State file to load",
        "Escolha o estado salvo para carregar";
    all_files =>
        "All Files",
        "Todos os arquivos";
    state_v1_unsupported =>
        "Save-state v1 no longer supported. Please load using AppleWin 1.27, and re-save as a v2 state file.",
        "Estado salvo v1 não é mais aceito. Abra no AppleWin 1.27 e salve de novo como v2.";
    state_media_not_found(file: &str) =>
        "{file}: not found",
        "{file}: não encontrado";
    state_card_unavailable(slot: u8, name: &str) =>
        "slot {slot}: '{name}' not available with the current settings",
        "slot {slot}: '{name}' não disponível com a configuração atual";

    // ---- settings/mod.rs
    page_configuration =>
        "Configuration",
        "Configuração";
    page_input =>
        "Input",
        "Entrada";
    page_sound =>
        "Sound",
        "Som";
    page_slots =>
        "Slots",
        "Slots";
    page_advanced =>
        "Advanced",
        "Avançado";
    settings_title =>
        "Configuration",
        "Configuração";
    restart_intro =>
        "The emulator needs to restart as the hardware configuration has changed:",
        "O emulador precisa reiniciar porque o hardware mudou:";
    restart_outro =>
        "Restarting the emulator will reset the state of the emulated machine, causing you to lose any unsaved work.",
        "Reiniciar apaga o estado da máquina emulada, e o que não foi salvo se perde.";
    reset_all_title =>
        "Reset configuration?",
        "Restaurar a configuração?";
    reset_all_text =>
        "Resetting configuration to the default values whilst the machine is being emulated could result in loss of unsaved work, or corruption of floppy or hard disk images.",
        "Restaurar os padrões com a máquina ligada pode perder trabalho não salvo ou corromper imagens de disco.";
    reset_slots_text =>
        "Reset the cards of all slots to the defaults for this model?",
        "Voltar as Cartas de todos os slots ao padrão deste modelo?";

    // ---- settings/pages.rs
    video_mono_custom =>
        "Monochrome (Custom)",
        "Monocromático (personalizado)";
    video_color_idealized =>
        "Color (Composite Idealized)",
        "Colorido (composto idealizado)";
    video_color_rgb =>
        "Color (RGB Card/Monitor)",
        "Colorido (Carta RGB/monitor)";
    video_color_monitor =>
        "Color (Composite Monitor)",
        "Colorido (monitor composto)";
    video_color_tv =>
        "Color TV",
        "TV colorida";
    video_mono_tv =>
        "B&W TV",
        "TV preto e branco";
    video_mono_amber =>
        "Monochrome (Amber)",
        "Monocromático (âmbar)";
    video_mono_green =>
        "Monochrome (Green)",
        "Monocromático (verde)";
    video_mono_white =>
        "Monochrome (White)",
        "Monocromático (branco)";
    model_label =>
        "Model:",
        "Modelo:";
    confirm_reboot =>
        "Confirm reboot",
        "Confirmar reinício";
    master_volume =>
        "Master volume",
        "Volume geral";
    video_group =>
        "Video",
        "Vídeo";
    video_mode =>
        "Mode:",
        "Modo:";
    monochrome_color =>
        "Monochrome color...",
        "Cor do monocromático...";
    scan_lines =>
        "50% scan lines",
        "Linhas de varredura a 50%";
    vertical_blend =>
        "Vertical blend",
        "Mistura vertical";
    video_50hz =>
        "50Hz video",
        "Vídeo a 50 Hz";
    fullscreen_status =>
        "Full-screen: show drive/keyboard status",
        "Tela cheia: mostrar estado dos drives e do teclado";
    show_disk_status =>
        "Show Disk II status in the toolbar",
        "Mostrar o estado do Disk II na barra";
    window_group =>
        "Window and full screen",
        "Janela e tela cheia";
    window_scale =>
        "Window scale",
        "Escala da janela";
    integer_scaling =>
        "Integer scaling",
        "Escala em números inteiros";
    start_fullscreen =>
        "Start in full-screen mode",
        "Iniciar em tela cheia";
    fullscreen_best =>
        "Full-screen: best resolution",
        "Tela cheia: melhor resolução";
    multi_monitor =>
        "Full-screen across all monitors",
        "Tela cheia em todos os monitores";
    alt_enter =>
        "Alt+Enter toggles full-screen",
        "Alt+Enter alterna a tela cheia";
    speed_group =>
        "Emulation Speed Control",
        "Velocidade da emulação";
    enhanced_disk =>
        "Enhanced floppy disk access speed (all drives)",
        "Acesso acelerado ao disquete (todos os drives)";
    scroll_lock_toggle =>
        "Scroll Lock acts as toggle for full-speed CPU",
        "Scroll Lock liga e desliga a velocidade máxima";
    speed_authentic =>
        "Use authentic machine speed",
        "Usar a velocidade original";
    speed_custom =>
        "Select custom speed (in MHz)",
        "Escolher a velocidade (em MHz)";
    reset_all =>
        "Reset all to default",
        "Restaurar tudo ao padrão";
    joystick_group =>
        "Joystick Control",
        "Joystick";
    joystick1 =>
        "Joystick 1:",
        "Joystick 1:";
    joystick2 =>
        "Joystick 2:",
        "Joystick 2:";
    x_trim =>
        "X-trim:",
        "Ajuste X:";
    y_trim =>
        "Y-trim:",
        "Ajuste Y:";
    cursor_keys =>
        "Allow cursor keys to be read from keyboard",
        "Deixar as setas também no teclado";
    swap_buttons =>
        "Swap 0/1",
        "Trocar os botões 0 e 1";
    autofire =>
        "Auto-fire (all 3 buttons)",
        "Tiro automático (os 3 botões)";
    auto_centering =>
        "Keyboard auto-centering",
        "Centralização automática no teclado";
    shift_key_mod =>
        "SHIFT key mod",
        "Modificação da tecla SHIFT";
    alt_keys =>
        "Alt keys are joystick buttons 0 and 1",
        "As teclas Alt são os botões 0 e 1 do joystick";
    keyboard_group =>
        "Keyboard",
        "Teclado";
    caps_at_start =>
        "Caps Lock on at start",
        "Caps Lock ligado ao iniciar";
    altgr_chars =>
        "AltGr sends characters",
        "AltGr envia caracteres";
    clone_keyboard =>
        "Pravets / TK3000 keyboard:",
        "Teclado Pravets / TK3000:";
    automatic =>
        "Automatic",
        "Automático";
    latin =>
        "Latin",
        "Latino";
    cyrillic =>
        "Cyrillic",
        "Cirílico";
    paste_clipboard =>
        "Paste from clipboard",
        "Colar da área de transferência";
    paste_shortcut =>
        "(Shift+Insert during emulation)",
        "(Shift+Insert durante a emulação)";
    speaker_volume =>
        "Speaker / master volume",
        "Alto-falante / volume geral";
    disable_sound =>
        "Disable all sound",
        "Desligar todo o som";
    disable_mockingboard =>
        "Disable Mockingboard, Phasor, MegaAudio and SD Music output",
        "Desligar o som de Mockingboard, Phasor, MegaAudio e SD Music";
    enable_speech =>
        "Enable speech (SSI263 / SC-01) output",
        "Ligar a voz (SSI263 / SC-01)";
    sound_cards_note =>
        "Sound cards are chosen on the Slots page (Mockingboard C, Phasor, SAM). Their chips are set with the \"Options...\" button.",
        "As Cartas de som são escolhidas na página Slots (Mockingboard C, Phasor, SAM). Os chips são definidos no botão \"Opções...\".";
    slot_n(slot: usize) =>
        "SLOT {slot}",
        "SLOT {slot}";
    slot_aux =>
        "SLOT AUX",
        "SLOT AUX";
    reset_default =>
        "Reset to default",
        "Restaurar padrão";
    slots_note =>
        "Changing cards, the model, the CPU or the video refresh rate restarts the emulator when applied.",
        "Mudar Cartas, modelo, CPU ou frequência de vídeo reinicia o emulador ao aplicar.";
    save_state_group =>
        "Save State",
        "Estado salvo";
    filename =>
        "Filename:",
        "Arquivo:";
    save_state_file =>
        "Save state file",
        "Arquivo do estado salvo";
    save_states_filter =>
        "Save states",
        "Estados salvos";
    save_on_exit =>
        "Save state on exit",
        "Salvar o estado ao sair";
    save_state =>
        "Save state",
        "Salvar estado";
    f11_hint =>
        "(F11 during emulation)",
        "(F11 durante a emulação)";
    load_state =>
        "Load state",
        "Carregar estado";
    f12_hint =>
        "(F12 during emulation)",
        "(F12 durante a emulação)";
    ciderpress_path =>
        "CiderPress path:",
        "Caminho do CiderPress:";
    clone_label =>
        "Clone:",
        "Clone:";
    freeze_f8 =>
        "The Freeze's non-autostart F8 rom (Apple ][ or ][+ only)",
        "ROM F8 sem autostart do The Freeze (só Apple ][ e ][+)";
    game_io =>
        "Game I/O connector:",
        "Porta de jogos:";
    no_slot_clock =>
        "No-Slot clock",
        "Relógio No-Slot";
    benchmark_button =>
        "Benchmark emulator",
        "Medir desempenho";
    benchmark_hint =>
        "Measures video FPS and CPU speed for about 7 seconds on a machine of its own",
        "Mede quadros por segundo e velocidade da CPU por cerca de 7 segundos, em uma máquina à parte";
    import_applewin =>
        "Import AppleWin settings...",
        "Importar do AppleWin...";
    import_applewin_hint =>
        "Reads an AppleWin .reg export or .ini file into this form; press OK to apply",
        "Lê um .reg ou .ini do AppleWin para este formulário; OK aplica";
    import_dialog_title =>
        "Import AppleWin settings",
        "Importar configurações do AppleWin";
    applewin_settings_filter =>
        "AppleWin settings",
        "Configurações do AppleWin";
    imported(path: &dyn Display) =>
        "Imported {path} - press OK or Apply to use it",
        "{path} importado - OK ou Aplicar para usar";
    cannot_import(e: &dyn Display) =>
        "Cannot import: {e}",
        "Não foi possível importar: {e}";
    custom_roms =>
        "Custom ROMs",
        "ROMs personalizadas";
    rom_images =>
        "ROM images",
        "Imagens de ROM";
    system_rom =>
        "System ROM",
        "ROM de sistema";
    system_rom_sizes =>
        "System ROM (16K or 12K):",
        "ROM de sistema (16K ou 12K):";
    system_rom_model =>
        "System ROM for this model",
        "ROM de sistema deste modelo";
    system_rom_model_size(kb: usize) =>
        "System ROM for this model ({kb}K):",
        "ROM de sistema deste modelo ({kb}K):";
    f8_rom =>
        "F8 ROM",
        "ROM F8";
    f8_rom_label =>
        "F8 ROM (2K):",
        "ROM F8 (2K):";
    video_rom =>
        "Video ROM",
        "ROM de vídeo";
    video_rom_label =>
        "Video ROM:",
        "ROM de vídeo:";
    boot_sector =>
        "Boot sector",
        "Setor de boot";
    boot_sector_label =>
        "Boot sector:",
        "Setor de boot:";
    memory_pattern =>
        "Memory power-on pattern:",
        "Padrão da memória ao ligar:";
    rom_restart_note =>
        "ROM and pattern changes restart the emulator when applied.",
        "Mudar ROM ou padrão reinicia o emulador ao aplicar.";
    new_disk_images =>
        "New disk images",
        "Novas imagens de disco";
    prodos_files_note =>
        "Files copied onto new ProDOS disks:",
        "Arquivos copiados para discos ProDOS novos:";
    dongle_empty =>
        "Empty",
        "Vazio";

    // ---- settings/model.rs
    model_clone =>
        "Clone",
        "Clone";
    unknown_module =>
        "Unknown module",
        "Módulo desconhecido";
    joy_disabled =>
        "Disabled",
        "Desligado";
    joy_pc1 =>
        "PC Joystick #1",
        "Joystick do PC nº 1";
    joy_pc2 =>
        "PC Joystick #2",
        "Joystick do PC nº 2";
    joy_cursors =>
        "Keyboard (cursors)",
        "Teclado (setas)";
    joy_numpad =>
        "Keyboard (numpad)",
        "Teclado (numérico)";
    mouse =>
        "Mouse",
        "Mouse";
    joy_pc1_stick2 =>
        "PC Joystick #1 Thumbstick 2",
        "Joystick do PC nº 1, alavanca 2";
    fastest =>
        "Fastest",
        "Máxima";
    ssc_tcp_warning =>
        "Warning: TCP mode listens on ALL network interfaces, port 1977 by default, with no authentication. Anyone who can reach this machine can connect to the emulated serial port.",
        "Atenção: o modo TCP escuta em TODAS as interfaces de rede, na porta 1977 por padrão, sem autenticação. Quem alcançar este computador pode conectar na porta serial emulada.";
    reason_model =>
        "Emulated computer has changed",
        "O computador emulado mudou";
    reason_cpu =>
        "Emulated main CPU has changed",
        "A CPU principal mudou";
    reason_refresh =>
        "Video refresh rate has changed",
        "A frequência de vídeo mudou";
    reason_slot_card(slot: usize, old: &str, new: &str) =>
        "Slot {slot}: {old} -> {new}",
        "Slot {slot}: {old} -> {new}";
    reason_slot_config(slot: usize, card: &str) =>
        "Slot {slot}: {card} configuration has changed",
        "Slot {slot}: a configuração de {card} mudou";
    reason_aux_card(old: &str, new: &str) =>
        "Slot Aux: {old} -> {new}",
        "Slot AUX: {old} -> {new}";
    reason_ramworks =>
        "RamWorks III memory size changed",
        "O tamanho da memória da RamWorks III mudou";
    reason_f8 =>
        "F8 ROM changed (The Freeze's F8 Rom)",
        "A ROM F8 mudou (The Freeze)";
    reason_clock =>
        "No-Slot clock has changed",
        "O relógio No-Slot mudou";
    reason_custom_rom =>
        "Custom ROM has changed",
        "A ROM personalizada mudou";
    expected_reg_ini(path: &dyn Display) =>
        "{path}: expected a .reg or .ini file",
        "{path}: era esperado um arquivo .reg ou .ini";
    no_iic =>
        "The Apple //c has no ROM here and cannot be emulated",
        "Não há ROM do Apple //c, e ele não pode ser emulado";
    slot0_not_allowed(card: &str) =>
        "Slot 0: {card} is not allowed on this model",
        "Slot 0: {card} não é aceita neste modelo";
    slot_not_allowed(slot: usize, card: &str) =>
        "Slot {slot}: {card} is not allowed here",
        "Slot {slot}: {card} não é aceita aqui";
    only_one_slot(card: &str) =>
        "{card} can be plugged in only one slot",
        "{card} só pode ocupar um slot";
    ssc_port_range(slot: usize) =>
        "Slot {slot}: SSC TCP port must be 1-65535",
        "Slot {slot}: a porta TCP da SSC vai de 1 a 65535";
    ramworks_range =>
        "RamWorks III size must be 1-256 banks",
        "A RamWorks III aceita de 1 a 256 bancos";
    saturn_range(slot: usize) =>
        "Slot {slot}: Saturn size must be 1-8 banks",
        "Slot {slot}: a Saturn aceita de 1 a 8 bancos";
    printer_idle_min(slot: usize) =>
        "Slot {slot}: printer idle time must be at least 1 second",
        "Slot {slot}: o tempo de inatividade da impressora é de no mínimo 1 segundo";
    both_uthernet =>
        "Uthernet and Uthernet II cannot both be plugged in",
        "Uthernet e Uthernet II não podem ficar juntas";
    aux_not_allowed =>
        "Aux slot: card not allowed",
        "Slot AUX: Carta não aceita";
    freeze_only_ii =>
        "The Freeze's F8 ROM is only for the Apple ][ and ][+",
        "A ROM F8 do The Freeze é só para Apple ][ e ][+";
    joy1_mouse_conflict =>
        "Joystick 1 cannot use the mouse while a Mouse Interface card is plugged in",
        "O Joystick 1 não pode usar o mouse com a Mouse Interface instalada";
    joy2_mouse_conflict =>
        "Joystick 2 cannot use the mouse while a Mouse Interface card is plugged in",
        "O Joystick 2 não pode usar o mouse com a Mouse Interface instalada";
    both_keyboard =>
        "Both joysticks cannot use the keyboard",
        "Os dois joysticks não podem usar o teclado";
    speed_range =>
        "Speed out of range",
        "Velocidade fora da faixa";
    scale_range =>
        "Window scale must be 1-8",
        "A escala da janela vai de 1 a 8";
    drive_image_missing(slot: usize, drive: usize) =>
        "Slot {slot} drive {drive}: image file not found",
        "Slot {slot}, drive {drive}: imagem não encontrada";
    hdd_image_missing(slot: usize, unit: usize) =>
        "Slot {slot} HDD {unit}: image file not found",
        "Slot {slot}, HD {unit}: imagem não encontrada";
    file_not_found(name: &str) =>
        "{name}: file not found",
        "{name}: arquivo não encontrado";

    // ---- settings/options.rs
    hdc_default =>
        "Default",
        "Padrão";
    hdc_block2 =>
        "Block mode (2 devices)",
        "Modo bloco (2 unidades)";
    hdc_block4 =>
        "Block mode (4 devices)",
        "Modo bloco (4 unidades)";
    cfg_paper_greenbar =>
        "Green-bar continuous form 9.5\" x 11\"",
        "Formulário zebrado verde 9,5\" x 11\"";
    cfg_paper_bluebar =>
        "Blue-bar continuous form 9.5\" x 11\"",
        "Formulário zebrado azul 9,5\" x 11\"";
    cfg_paper_plain =>
        "Plain continuous 9.5\" x 11\"",
        "Formulário contínuo liso 9,5\" x 11\"";
    cfg_paper_a4 =>
        "A4 sheet",
        "Folha A4";
    cfg_paper_letter =>
        "Letter sheet",
        "Folha Carta";
    dest_virtual_file =>
        "Virtual printer + file",
        "Impressora virtual + arquivo";
    dest_file =>
        "File only",
        "Só arquivo";
    dest_virtual =>
        "Virtual printer only",
        "Só impressora virtual";
    ethernet_settings =>
        "Ethernet Settings",
        "Configuração de rede";
    card_options =>
        "Card options",
        "Opções da Carta";
    floppy_drives =>
        "Floppy Disk Drives",
        "Drives de disquete";
    swap =>
        "Swap",
        "Trocar";
    floppy_n(n: usize) =>
        "Floppy {n}:",
        "Disquete {n}:";
    disk_image =>
        "Disk image",
        "Imagem de disco";
    write_protect =>
        "Write protect",
        "Proteger contra gravação";
    drive_connected =>
        "Drive connected",
        "Drive conectado";
    sector13 =>
        "13-sector Firmware",
        "Firmware de 13 setores";
    hard_disk_drives =>
        "Hard Disk Drives",
        "Discos rígidos";
    swap_1_2 =>
        "Swap 1 and 2",
        "Trocar 1 e 2";
    hdd_n(n: usize) =>
        "HDD {n}:",
        "HD {n}:";
    firmware_type =>
        "Firmware type:",
        "Tipo de firmware:";
    serial_port_radio =>
        "Serial port",
        "Porta serial";
    tcp_server =>
        "TCP server",
        "Servidor TCP";
    tcp_port =>
        "TCP port:",
        "Porta TCP:";
    serial_port_label =>
        "Serial Port:",
        "Porta serial:";
    or_type_name =>
        "or type a name:",
        "ou digite um nome:";
    support_dcd =>
        "Support DCD (modem control lines)",
        "Suportar DCD (linhas de controle do modem)";
    dump_filename =>
        "Printer dump filename:",
        "Arquivo de impressão:";
    dump_file_title =>
        "Printer dump file",
        "Arquivo de impressão";
    virtual_printer_group =>
        "Virtual printer",
        "Impressora virtual";
    send_output =>
        "Send output to:",
        "Enviar a saída para:";
    transport_label =>
        "Transport:",
        "Transporte:";
    transport_auto_hint =>
        "Text sent through the card's firmware (PR#1, PRINT, LIST) loses bit 7; programs writing the port directly (graphics) send all 8 bits",
        "O texto que passa pelo firmware da Carta (PR#1, PRINT, LIST) perde o bit 7; programas que escrevem direto na porta (gráficos) enviam os 8 bits";
    eight_bits =>
        "8 bits",
        "8 bits";
    seven_bits =>
        "7 bits (AppleWin)",
        "7 bits (AppleWin)";
    auto_open_printer =>
        "Open the printer window at the first byte printed",
        "Abrir a janela da impressora no primeiro byte impresso";
    file_always_7bit =>
        "The file above (Printer.txt) always receives 7-bit, filtered text.",
        "O arquivo acima (Printer.txt) sempre recebe texto de 7 bits, filtrado.";
    printer_group =>
        "Printer",
        "Impressora";
    printer_profile =>
        "Printer profile:",
        "Perfil de impressora:";
    model_jx80_cfg =>
        "Epson JX-80 (color)",
        "Epson JX-80 (colorida)";
    next_job_note =>
        "Profile, paper and ribbon changes apply from the next print job.",
        "Perfil, papel e fita valem a partir do próximo Trabalho de impressão.";
    paper =>
        "Paper",
        "Papel";
    ribbon_colon =>
        "Ribbon:",
        "Fita:";
    ribbon_new_cfg =>
        "New",
        "Nova";
    ribbon_worn_cfg =>
        "Worn",
        "Usada";
    ribbon_colour =>
        "Ribbon color:",
        "Cor da fita:";
    ink_black =>
        "Black",
        "Preto";
    ink_blue =>
        "Blue",
        "Azul";
    ink_purple =>
        "Purple",
        "Roxo";
    jx80_ink_note_cfg =>
        "The JX-80 takes its colors from the program (ESC r); the ribbon color does not apply.",
        "Na JX-80 as cores vêm do programa (ESC r); a cor da fita não se aplica.";
    character_table =>
        "Character table",
        "Tabela de caracteres";
    table_italic =>
        "Italic",
        "Itálico";
    international_set =>
        "International set (ESC R):",
        "Conjunto internacional (ESC R):";
    table_note =>
        "The program can change the table (ESC t, ESC R); ESC @ restores the printer's own.",
        "O programa pode trocar a tabela (ESC t, ESC R); ESC @ volta à da impressora.";
    advanced_group =>
        "Advanced",
        "Avançado";
    dump_to_printer =>
        "Dump to printer (use with caution)",
        "Enviar à impressora real (cuidado)";
    encoding_conversion =>
        "Encoding conversion for clones",
        "Converter a codificação dos clones";
    filter_unprintable =>
        "Filter unprintable characters",
        "Filtrar caracteres não imprimíveis";
    append_file =>
        "Append to print file",
        "Acrescentar ao arquivo de impressão";
    txt_idle =>
        "Printer.txt: close the file after idle (seconds):",
        "Printer.txt: fechar o arquivo após ficar parado (segundos):";
    virtual_idle =>
        "Virtual printer: finish the job after idle (seconds):",
        "Impressora virtual: concluir o Trabalho após ficar parada (segundos):";
    mouse_ui_group =>
        "UI",
        "Interface";
    show_crosshair =>
        "Show crosshairs in window's frame",
        "Mostrar mira na moldura da janela";
    restrict_mouse =>
        "Restrict mouse to Apple window",
        "Prender o mouse na janela do Apple";
    ram_size_kb =>
        "RAM Size (KB)",
        "Tamanho da RAM (KB)";
    ram_size =>
        "RAM Size",
        "Tamanho da RAM";
    no_options =>
        "This card has no options.",
        "Esta Carta não tem opções.";
    unknown_card_module(id: &str) =>
        "Unknown card module '{id}'.",
        "Módulo de Carta desconhecido: '{id}'.";
    files_filter =>
        "Files",
        "Arquivos";
    speech_group =>
        "Speech",
        "Voz";
    ssi_main =>
        "SSI263  $Cs40 (main):",
        "SSI263  $Cs40 (principal):";
    ssi_unused =>
        "SSI263  $Cs20 (unused):",
        "SSI263  $Cs20 (sem uso):";
    sound_chips =>
        "Sound chips",
        "Chips de som";
    ay_socket(n: usize) =>
        "AY socket {n}:",
        "Soquete AY {n}:";
    interface =>
        "Interface",
        "Interface";
    virtual_dns =>
        "Virtual DNS",
        "DNS virtual";
    pcap_note =>
        "The Uthernet cards send raw Ethernet frames through Npcap (Windows) or libpcap (Linux, macOS). Install it and run with enough privileges to capture, otherwise the card has no network.",
        "As Cartas Uthernet enviam quadros Ethernet crus pelo Npcap (Windows) ou libpcap (Linux, macOS). Instale e rode com permissão de captura; sem isso a Carta fica sem rede.";

    // ---- emu.rs
    settings_applied =>
        "Settings applied",
        "Configurações aplicadas";
    cannot_apply(e: &dyn Display) =>
        "Cannot apply settings: {e}",
        "Não foi possível aplicar as configurações: {e}";
    state_saved(path: &dyn Display) =>
        "State saved: {path}",
        "Estado salvo: {path}";
    state_saved_warnings(path: &dyn Display, warnings: &str) =>
        "State saved: {path} ({warnings})",
        "Estado salvo: {path} ({warnings})";
    save_state_failed(e: &dyn Display) =>
        "Save state failed: {e}",
        "Falha ao salvar o estado: {e}";
    state_loaded(path: &dyn Display) =>
        "State loaded: {path}",
        "Estado carregado: {path}";
    state_loaded_warnings(path: &dyn Display, warnings: &str) =>
        "State loaded: {path} ({warnings})",
        "Estado carregado: {path} ({warnings})";
    load_state_failed(e: &dyn Display) =>
        "Load state failed: {e}",
        "Falha ao carregar o estado: {e}";
    screen_copied =>
        "Text screen copied to the clipboard",
        "Tela de texto copiada";
    drive_inserted(n: usize, path: &dyn Display) =>
        "Drive {n}: {path}",
        "Drive {n}: {path}";
    no_hdd_controller(slot: u8) =>
        "Slot {slot} has no hard disk controller",
        "O slot {slot} não tem controladora de disco rígido";
    hdd_unplugged(n: usize) =>
        "HDD {n}: unplugged",
        "HD {n}: desconectado";
    hdd_inserted(n: usize, path: &dyn Display) =>
        "HDD {n}: {path}",
        "HD {n}: {path}";
    video_changed(mode: &str) =>
        "Video: {mode}",
        "Vídeo: {mode}";
    machine_rebooted =>
        "Machine rebooted",
        "Máquina reiniciada";

    // ---- factory.rs
    warn_serial_feature(port: &str) =>
        "SSC: serial port '{port}' needs the `serialport` feature; using loopback",
        "SSC: a porta serial '{port}' exige o recurso `serialport`; usando loopback";
    warn_pcap_feature(interface: &str) =>
        "Uthernet: interface '{interface}' needs the `pcap` feature; no network attached",
        "Uthernet: a interface '{interface}' exige o recurso `pcap`; sem rede";
    warn_drive(slot: u8, drive: usize, path: &dyn Display, e: &str) =>
        "slot {slot} drive {drive}: {path}: {e}",
        "slot {slot}, drive {drive}: {path}: {e}";
    warn_hdd(slot: u8, unit: usize, path: &dyn Display, e: &str) =>
        "slot {slot} hard disk {unit}: {path}: {e}",
        "slot {slot}, disco rígido {unit}: {path}: {e}";
    warn_unknown_module(slot: u8, id: &str) =>
        "slot {slot}: unknown card module '{id}', slot left empty",
        "slot {slot}: Módulo de Carta desconhecido '{id}', slot vazio";
    warn_slot(slot: u8, e: &dyn Display) =>
        "slot {slot}: {e}",
        "slot {slot}: {e}";
    warn_yaml(path: &dyn Display, e: &dyn Display) =>
        "Error with yaml file: {path}\n{e}",
        "Erro no arquivo yaml: {path}\n{e}";
    warn_kept_one(card: &str, first: usize, slots: &str) =>
        "{card} can be plugged in only one slot: kept in slot {first}, slots {slots} left empty (as AppleWin)",
        "{card} só pode ocupar um slot: fica no slot {first}; slots {slots} vazios (como no AppleWin)";
    warn_several(card: &str, slots: &str) =>
        "{card} is in several slots ({slots}); AppleWin's slot dialog would refuse this",
        "{card} está em vários slots ({slots}); o AppleWin não deixaria";
    warn_uthernets(a: &str, b: &str) =>
        "Uthernet (slot {a}) and Uthernet II (slot {b}) together: AppleWin's slot dialog would refuse this",
        "Uthernet (slot {a}) e Uthernet II (slot {b}) juntas: o AppleWin não deixaria";
    warn_slot0(card: &str) =>
        "Slot 0: {card} is not valid in slot 0 of this model and was ignored",
        "Slot 0: {card} não vale no slot 0 deste modelo e foi ignorada";
    warn_only_slot0(slot: &str, card: &str) =>
        "Slot {slot}: {card} only works in slot 0 and was ignored",
        "Slot {slot}: {card} só funciona no slot 0 e foi ignorada";
    warn_not_accepted(slot: u8) =>
        "slot {slot}: card not accepted",
        "slot {slot}: Carta não aceita";

    // ---- benchmark.rs
    benchmark_report(version: &str, cpu: &str, hires: u32, text: u32, video_mhz: &str, tag: &str, full_mhz: &str, fps: u32) =>
        "AppleII-Rust {version}\n\nCPU: {cpu}\n\nPure Video FPS:\t{hires} hires, {text} text\nPure CPU MHz:\t{video_mhz}{tag} (video update)\nPure CPU MHz:\t{full_mhz}{tag} (full-speed)\n\nEXPECTED AVERAGE VIDEO GAME\nPERFORMANCE: {fps} FPS",
        "AppleII-Rust {version}\n\nCPU: {cpu}\n\nQPS só de vídeo:\t{hires} hires, {text} texto\nMHz só de CPU:\t{video_mhz}{tag} (atualizando o vídeo)\nMHz só de CPU:\t{full_mhz}{tag} (velocidade máxima)\n\nDESEMPENHO MÉDIO ESPERADO\nEM JOGOS: {fps} QPS";
    benchmark_cpu_problem =>
        "The emulator has detected a problem while running the CPU benchmark (the program counter left the benchmark code).",
        "O emulador detectou um problema na medição da CPU (o contador de programa saiu do código de teste).";

    // ---- help.rs
    manual_title =>
        "AppleII-Rust manual",
        "Manual do AppleII-Rust";
    search_manual =>
        "Search the manual...",
        "Buscar no manual...";
    search_results(n: usize) =>
        "{n} result(s)",
        "{n} resultado(s)";

    // ---- printer_window.rs
    center_title =>
        "Printer Center — apple2-rust",
        "Central de Impressoras — apple2-rust";
    tab_preview =>
        "Preview",
        "Visualização";
    tab_archive =>
        "Print archive",
        "Arquivo de impressões";
    first_page =>
        "First page (Home)",
        "Primeira página (Home)";
    prev_page =>
        "Previous page (Page Up)",
        "Página anterior (Page Up)";
    page_of(page: usize, count: usize) =>
        "Page {page} of {count}",
        "Página {page} de {count}";
    next_page =>
        "Next page (Page Down)",
        "Próxima página (Page Down)";
    last_page =>
        "Last page (End)",
        "Última página (End)";
    zoom_out =>
        "Zoom out (Ctrl+-)",
        "Reduzir (Ctrl+-)";
    zoom_in =>
        "Zoom in (Ctrl++)",
        "Ampliar (Ctrl++)";
    fit_width =>
        "Fit width",
        "Ajustar à largura";
    reading_archive =>
        "reading from the archive…",
        "lendo do Arquivo…";
    diagnostics(n: usize) =>
        "Diagnostics ({n})",
        "Diagnósticos ({n})";
    no_pages =>
        "No pages to show.",
        "Nenhuma página para mostrar.";

    // ---- printer_panels.rs
    paper_greenbar =>
        "Green-bar continuous form",
        "Formulário zebrado verde";
    paper_bluebar =>
        "Blue-bar continuous form",
        "Formulário zebrado azul";
    paper_plain =>
        "Plain continuous form",
        "Contínuo liso";
    paper_a4 =>
        "A4",
        "A4";
    paper_letter =>
        "Letter",
        "Carta";
    ink_ignored =>
        "On the Epson JX-80 the colors come from the program (ESC r); the ribbon color does not apply.",
        "Na Epson JX-80 as cores vêm do programa (ESC r); a cor da fita não se aplica.";
    ribbon_new =>
        "New",
        "Nova";
    ribbon_worn =>
        "Worn",
        "Usada";
    country_usa =>
        "USA",
        "EUA";
    country_france =>
        "France",
        "França";
    country_germany =>
        "Germany",
        "Alemanha";
    country_uk =>
        "United Kingdom",
        "Reino Unido";
    country_denmark1 =>
        "Denmark I",
        "Dinamarca I";
    country_sweden =>
        "Sweden",
        "Suécia";
    country_italy =>
        "Italy",
        "Itália";
    country_spain1 =>
        "Spain I",
        "Espanha I";
    country_japan =>
        "Japan",
        "Japão";
    country_norway =>
        "Norway",
        "Noruega";
    country_denmark2 =>
        "Denmark II",
        "Dinamarca II";
    country_spain2 =>
        "Spain II",
        "Espanha II";
    country_latin_america =>
        "Latin America",
        "América Latina";
    printer_status(status: &str) =>
        "Printer {status}",
        "Impressora {status}";
    no_printer_card =>
        "No Generic Printer card is sending to the virtual printer",
        "Sem Carta Generic Printer enviando à impressora virtual";
    printer_colon =>
        "Printer:",
        "Impressora:";
    paper_colon =>
        "Paper:",
        "Papel:";
    colour_colon =>
        "Color:",
        "Cor:";
    table_colon =>
        "Table:",
        "Tabela:";
    country_colon =>
        "Country:",
        "País:";
    insert_printer_card =>
        "Put a Generic Printer card (virtual printer) in a slot.",
        "Insira uma Carta Generic Printer (impressora virtual) num slot.";
    setup_note =>
        "Printer, paper, ribbon, color and table apply to the next job; the running job keeps those it started with.",
        "Impressora, papel, fita, cor e tabela valem para o próximo Trabalho; o Trabalho em andamento continua com os que tinha ao começar.";
    no_job_to_save =>
        "There is no job to save.",
        "Não há Trabalho para salvar.";
    wait_reading =>
        "Wait: the job is being read from the archive.",
        "Aguarde: o Trabalho está sendo lido do Arquivo.";
    job_has_no_pages =>
        "The job has no pages yet.",
        "O Trabalho ainda não tem páginas.";
    save_pdf =>
        "Save PDF…",
        "Salvar PDF…";
    save_raw =>
        "Save RAW…",
        "Salvar RAW…";
    no_active_job =>
        "There is no job in progress.",
        "Não há Trabalho em andamento.";
    finish_job =>
        "Finish job",
        "Concluir Trabalho";
    cancel_job =>
        "Cancel job",
        "Cancelar Trabalho";
    jobs_heading =>
        "Jobs",
        "Trabalhos";
    no_jobs =>
        "No print jobs.",
        "Nenhum Trabalho de impressão.";
    archive_id(id: &str) =>
        "Archive id: {id}",
        "Id no Arquivo: {id}";
    ink_colour =>
        "color",
        "colorida";
    job_options(model: &str, paper: &str, ribbon: &str, ink: &str, table: &str, country: &str) =>
        "{model}, {paper}, {ribbon} ribbon, {ink}, {table}/{country}",
        "{model}, {paper}, fita {ribbon}, {ink}, {table}/{country}";
    archive_heading =>
        "Print archive",
        "Arquivo de impressões";
    archive_count(n: usize) =>
        "{n} job(s); nothing is deleted unless you ask",
        "{n} Trabalho(s); nada é apagado sem o seu pedido";
    col_title =>
        "Title",
        "Título";
    col_date =>
        "Date",
        "Data";
    col_machine =>
        "Machine",
        "Máquina";
    col_transport =>
        "Transport",
        "Transporte";
    col_pages =>
        "Pages",
        "Páginas";
    col_state =>
        "State",
        "Estado";
    col_versions =>
        "Versions",
        "Versões";
    machine_slot(machine: &str, slot: u8) =>
        "{machine} (slot {slot})",
        "{machine} (slot {slot})";
    damaged =>
        "damaged",
        "danificado";
    select_job =>
        "Select a job in the list.",
        "Selecione um Trabalho na lista.";
    damaged_job(why: &str) =>
        "Damaged job: {why}",
        "Trabalho danificado: {why}";
    title_label =>
        "Title:",
        "Título:";
    title_hint =>
        "First printed line and date; edit freely. The job id is shown beside it.",
        "Primeira linha impressa e data; edite à vontade. O id do Trabalho fica ao lado.";
    save_title =>
        "Save title",
        "Salvar título";
    title_unchanged =>
        "The title has not changed.",
        "O título não foi alterado.";
    note_label =>
        "Note:",
        "Nota:";
    save_note =>
        "Save note",
        "Salvar nota";
    note_unchanged =>
        "The note has not changed.",
        "A nota não foi alterada.";
    versions_heading =>
        "Versions",
        "Versões";
    no_versions =>
        "No versions recorded yet.",
        "Sem versões registradas ainda.";
    version_line(id: u32, options: &str, pages: u32, created: &str) =>
        "v{id} — {options} — {pages} page(s) — {created}",
        "v{id} — {options} — {pages} página(s) — {created}";
    in_preview =>
        "(in preview)",
        "(na prévia)";
    view =>
        "View",
        "Ver";
    export_pdf =>
        "Export PDF…",
        "Exportar PDF…";
    job_not_closed =>
        "The job in progress has no closed version yet.",
        "O Trabalho em andamento ainda não tem versão fechada.";
    version_has_no_pages =>
        "This version has no pages.",
        "Esta versão não tem páginas.";
    raw_saved_entry(path: &str) =>
        "Raw bytes saved: {path}",
        "Bytes brutos salvos: {path}";
    pdf_saved_entry(version: u32, path: &str) =>
        "PDF saved (version {version}): {path}",
        "PDF salvo (versão {version}): {path}";
    reprint_heading =>
        "Reprint with another printer, paper, ribbon, color, table or country (creates a new version)",
        "Reimprimir com outra impressora, papel, fita, cor, tabela ou país (gera uma nova versão)";
    ribbon_named(ribbon: &str) =>
        "Ribbon {ribbon}",
        "Fita {ribbon}";
    table_named(table: &str) =>
        "Table {table}",
        "Tabela {table}";
    country_named(country: &str) =>
        "Country {country}",
        "País {country}";
    reprint =>
        "Reprint",
        "Reimprimir";
    reprint_blocked =>
        "The job in progress can only be reprinted after it finishes.",
        "O Trabalho em andamento só pode ser reimpresso depois de concluído.";
    reprint_note =>
        "Table and country are the printer's switches for this version (the program can still change them by commands); reprinting does not change the recorded bytes.",
        "Tabela e país são as chaves da impressora para esta versão (o programa ainda pode trocá-los por comandos); reimprimir não altera os bytes gravados.";
    delete_job =>
        "Delete job…",
        "Apagar Trabalho…";
    delete_blocked =>
        "The job in progress cannot be deleted; use Cancel job.",
        "O Trabalho em andamento não pode ser apagado; use Cancelar Trabalho.";
    cancel_job_question =>
        "Cancel the job in progress? It is closed on the printer and marked as cancelled; what was already printed stays in the archive (nothing is deleted).",
        "Cancelar o Trabalho em andamento? Ele é fechado na impressora e marcado como cancelado; o que já foi impresso continua no Arquivo (nada é apagado).";
    delete_job_question(title: &str) =>
        "Delete \"{title}\" from the print archive? This cannot be undone.",
        "Apagar \"{title}\" do Arquivo de impressões? Isto não pode ser desfeito.";
    delete =>
        "Delete",
        "Apagar";
    back =>
        "Back",
        "Voltar";
    save_pdf_window =>
        "Save PDF",
        "Salvar PDF";
    pages_colon =>
        "Pages:",
        "Páginas:";
    all_pages(n: usize) =>
        "all ({n})",
        "todas ({n})";
    page_range =>
        "range",
        "intervalo";
    range_from =>
        "from",
        "de";
    range_to =>
        "to",
        "até";
    include_cover =>
        "Include cover sheet",
        "Incluir folha de rosto (capa)";
    title_note_kept =>
        "Title and note are also kept in the print archive.",
        "Título e nota também ficam no Arquivo de impressões.";
    choose_file =>
        "Choose file…",
        "Escolher arquivo…";

    // ---- printer_model.rs
    status_offline =>
        "off",
        "desligada";
    status_online =>
        "online",
        "online";
    status_receiving =>
        "receiving",
        "recebendo";
    status_waiting =>
        "waiting",
        "aguardando";
    status_finished =>
        "finished",
        "concluído";
    status_error =>
        "error",
        "erro";
    job_receiving =>
        "receiving",
        "recebendo";
    job_finished =>
        "finished",
        "concluído";
    job_cancelled =>
        "cancelled",
        "cancelado";
    job_failed =>
        "with error",
        "com erro";

    // ---- printer_hub.rs
    invalid_job_id(id: &str) =>
        "invalid job identifier: {id}",
        "identificador de trabalho inválido: {id}";
    queue_full(dropped: u64) =>
        "The print queue filled up: {dropped} byte(s) from the Apple II were not kept (the job in progress is incomplete)",
        "A fila de impressão encheu: {dropped} byte(s) do Apple II não foram guardados (o Trabalho em andamento fica incompleto)";
    cannot_read_job(job: &str, e: &dyn Display) =>
        "Could not read job {job}: {e}",
        "Não foi possível ler o Trabalho {job}: {e}";
    pdf_saved(path: &dyn Display, pages: usize) =>
        "PDF saved to {path} ({pages} page(s))",
        "PDF salvo em {path} ({pages} página(s))";
    pdf_failed(e: &dyn Display) =>
        "Could not save the PDF: {e}",
        "Falha ao salvar o PDF: {e}";
    raw_saved(path: &dyn Display, n: u64) =>
        "Raw bytes saved to {path} ({n} bytes)",
        "Bytes brutos salvos em {path} ({n} bytes)";
    raw_failed(e: &dyn Display) =>
        "Could not save the raw bytes: {e}",
        "Falha ao salvar os bytes brutos: {e}";
    storage_error(e: &str) =>
        "Storage: {e}",
        "Armazenamento: {e}";
    reprint_done(version: u32, job: &str) =>
        "Reprint ready: version {version} of job {job}",
        "Reimpressão pronta: versão {version} do Trabalho {job}";
    interrupted_job =>
        "job interrupted",
        "Trabalho interrompido";
    damaged_title(id: &str) =>
        "{id} (damaged)",
        "{id} (danificado)";
    version_label(title: &str, version: u32) =>
        "{title} (version {version})",
        "{title} (versão {version})";
    job_cancelled_notice =>
        "Job cancelled: closed on the printer and marked as cancelled; the bytes stay in the print archive.",
        "Trabalho cancelado: fechado na impressora e marcado como cancelado; os bytes continuam no Arquivo de impressões.";
    pdf_damaged(why: &str) =>
        "Could not save the PDF: the job is damaged ({why})",
        "Falha ao salvar o PDF: o Trabalho está danificado ({why})";
    raw_invalid_id(job: &str) =>
        "Could not save the raw bytes: invalid job identifier: {job}",
        "Falha ao salvar os bytes brutos: identificador de trabalho inválido: {job}";
    raw_damaged(why: &str) =>
        "Could not save the raw bytes: the job is damaged ({why})",
        "Falha ao salvar os bytes brutos: o Trabalho está danificado ({why})";
    raw_too_big(path: &dyn Display, size: u64, mib: u64) =>
        "{path}: {size} bytes exceed the {mib} MiB copy limit",
        "{path}: {size} bytes passam do limite de {mib} MiB para cópia";
    transport_auto =>
        "Automatic",
        "Automático";
    date_format =>
        "%Y-%m-%d %H:%M",
        "%d/%m/%Y %H:%M";

    // ---- barra, janela principal e avisos (redesenho)
    no_disk_controller =>
        "no disk controller available",
        "nenhuma controladora de disco disponível";
    no_disk_card =>
        "no Disk II card in this slot",
        "não há placa Disk II neste slot";
    no_machines_dir =>
        "no machines directory",
        "não há pasta de máquinas";
    tool_save =>
        "Save state",
        "Salvar";
    tool_load =>
        "Load state",
        "Carregar";
    tip_save =>
        "Save state",
        "Salvar estado";
    tip_load =>
        "Load state",
        "Carregar estado";
    drive_no_image =>
        "empty",
        "vazio";
    reboot_window_title =>
        "Reboot the Apple II?",
        "Reiniciar o Apple II?";
    reboot_hint =>
        "You can skip this dialog by unchecking \"Confirm reboot\" in the Configuration dialog.",
        "Para não ver este aviso, desmarque \"Confirmar reinício\" na Configuração.";
    state_file_title =>
        "State file",
        "Arquivo de estado";
    close_hint =>
        "Close (Esc)",
        "Fechar (Esc)";
    show_all =>
        "Show all",
        "Mostrar todos";
    no_frame =>
        "no frame to save",
        "não há quadro para gravar";
    replace_file_title =>
        "Replace file?",
        "Substituir o arquivo?";
    replace_file_question(path: &dyn Display) =>
        "{path} already exists. Replace it?",
        "{path} já existe. Substituir?";
    save_cancelled_exists(path: &dyn Display) =>
        "Save state cancelled: {path} already exists",
        "Salvamento cancelado: {path} já existe";
    state_filter_star =>
        "AppleII-Rust state (*.star)",
        "Estado do AppleII-Rust (*.star)";
    state_filter_applewin =>
        "AppleWin state (*.aws.yaml)",
        "Estado do AppleWin (*.aws.yaml)";
    state_filter_load =>
        "Save State files (*.star, *.aws.yaml)",
        "Estados salvos (*.star, *.aws.yaml)";
    file_incomplete(path: &dyn Display) =>
        "{path}: the file is incomplete",
        "{path}: o arquivo está incompleto";

    // ---- configuração (redesenho)
    ok_button =>
        "OK",
        "OK";
    options_button =>
        "Options...",
        "Opções...";
    no_options_short =>
        "This card has no options.",
        "Esta Carta não tem opções.";
    changed_badge =>
        "Changed",
        "Alterada";
    changes_restart(n: usize) =>
        "{n} change(s) restart the machine when applied",
        "{n} mudança(s) reiniciam a máquina ao aplicar";
    only_mono_custom =>
        "Only for Monochrome (Custom).",
        "Só no Monocromático (personalizado).";
    only_custom_speed =>
        "Only at a custom speed.",
        "Só com a velocidade escolhida.";
    only_cursor_joystick =>
        "Only when a joystick uses the cursor keys.",
        "Só quando um joystick usa as setas.";
    only_keyboard_joystick =>
        "Only when a joystick uses the keyboard.",
        "Só quando um joystick usa o teclado.";
    only_clones =>
        "Only for clone models.",
        "Só nos modelos clones.";
    only_ii_plus =>
        "Apple ][ and ][+ only.",
        "Só no Apple ][ e ][+.";
    interface_group =>
        "Interface",
        "Interface";
    theme_label =>
        "Theme:",
        "Tema:";
    theme_dark =>
        "Dark",
        "Escuro";
    theme_light =>
        "Light",
        "Claro";
    theme_system =>
        "Follow system",
        "Seguir o sistema";
    clipboard_group =>
        "Clipboard",
        "Área de transferência";
    output_group =>
        "Output",
        "Saída";
    machine_group =>
        "Machine",
        "Máquina";
    tools_group =>
        "Tools",
        "Ferramentas";
    files_group =>
        "Files",
        "Arquivos";
    reset_slots_title =>
        "Reset slots?",
        "Restaurar os slots?";
    reset_button =>
        "Reset",
        "Restaurar";
    sure_question =>
        "Are you sure you want to do this?",
        "Continuar?";
    change_restarts =>
        "Changing this card restarts the machine when the configuration is applied.",
        "Mudar esta Carta reinicia a máquina ao aplicar a configuração.";
    rom_problem(e: &str) =>
        "ROM problem: {e}",
        "Problema na ROM: {e}";
    custom_rom_name =>
        "Custom ROM",
        "ROM personalizada";
    custom_f8_rom_name =>
        "Custom F8 ROM",
        "ROM F8 personalizada";
    roms_group =>
        "ROMs",
        "ROMs";
    rom_wrong_size(n: u64) =>
        "{n} bytes: wrong size",
        "{n} bytes: tamanho errado";
    rom_embedded_state =>
        "Embedded",
        "Embutida";
    rom_custom_badge =>
        "Custom",
        "Personalizada";
    rom_original_word =>
        "original",
        "original";
    rom_not_original_word =>
        "not the original",
        "não é a original";
    rom_size_line(size: u64, origin: &str) =>
        "{size} bytes, {origin}",
        "{size} bytes, {origin}";
    rom_or =>
        "or",
        "ou";
    rom_no_rom =>
        "no ROM in this socket",
        "soquete sem ROM";
    rom_embedded_word =>
        "embedded",
        "embutida";
    rom_takes(sizes: &str, without: &str) =>
        "Takes {sizes} bytes. Empty = {without}.",
        "Aceita {sizes} bytes. Vazio = {without}.";
    mill_memory_map =>
        "Memory map",
        "Mapa de memória";
    mill_original =>
        "Original",
        "Original";
    mill_os9 =>
        "OS-9 board",
        "Placa do OS-9";
    ad8088_memory =>
        "Memory",
        "Memória";
    ad8088_2k =>
        "2K on board",
        "2K na Carta";
    ad8088_8k =>
        "8K on board",
        "8K na Carta";
    empty_socket =>
        "empty socket",
        "soquete vazio";
    card_disk2 =>
        "Disk II interface",
        "Interface do Disk II";
    card_hdc =>
        "Hard Disk Controller",
        "Controladora de disco rígido";
    card_printer =>
        "Printer Card",
        "Carta de impressora";
    card_mouse =>
        "Mouse Card",
        "Carta de mouse";

    // ---- central de impressoras (redesenho)
    profile_caption =>
        "Profile",
        "Perfil";
    job_transport_caption =>
        "Job transport",
        "Transporte do Trabalho";
    status_slot(machine: &str, slot: u8) =>
        "{machine}, slot {slot}",
        "{machine}, slot {slot}";
    cancel_job_title =>
        "Cancel the job?",
        "Cancelar o Trabalho?";
    delete_job_ask_title =>
        "Delete job?",
        "Apagar Trabalho?";
    pdf_default_title =>
        "Apple II printout",
        "Impressão do Apple II";
    cover_date =>
        "Date",
        "Data";
    cover_machine =>
        "Machine",
        "Máquina";
    cover_printer =>
        "Printer",
        "Impressora";
    cover_author =>
        "Author",
        "Autor";
    cover_note =>
        "Note",
        "Nota";
    cover_generated_by =>
        "Generated by",
        "Gerado por";

    // ---- máquinas salvas (machines_dialog.rs)
    machines_title =>
        "Machines",
        "Máquinas";
    my_apple =>
        "My Apple II",
        "Meu Apple II";
    builtin_apple2e =>
        "Standard Apple //e",
        "Apple //e padrão";
    builtin_ramworks =>
        "Apple //e with RamWorks III (1 MB)",
        "Apple //e com RamWorks III (1 MB)";
    builtin_softcard =>
        "CP/M on the SoftCard",
        "CP/M na SoftCard";
    builtin_applicard =>
        "CP/M on the Appli-Card",
        "CP/M na Appli-Card";
    builtin_ad8088 =>
        "AD8088: CP/M-86 and MS-DOS",
        "AD8088: CP/M-86 e MS-DOS";
    builtin_mill =>
        "The Mill (6809)",
        "The Mill (6809)";
    hint_softcard =>
        "Insert a SoftCard CP/M disk in drive 1.",
        "Insira um disco CP/M da SoftCard no drive 1.";
    hint_applicard =>
        "Insert an Appli-Card (StarCard) CP/M disk in drive 1.",
        "Insira um disco CP/M da Appli-Card (StarCard) no drive 1.";
    hint_ad8088 =>
        "Insert a hard disk image with CP/M-86 or MS-DOS as hard disk 1. An MS-DOS disk comes with the program.",
        "Insira como disco rígido 1 uma imagem com CP/M-86 ou MS-DOS. Um disco do MS-DOS acompanha o programa.";
    msdos_insert =>
        "Insert the MS-DOS disk",
        "Colocar o disco do MS-DOS";
    msdos_needs_controller =>
        "To use it, first put the hard disk controller in slot 7.",
        "Para usá-lo, coloque antes a controladora de disco rígido no slot 7.";
    msdos_inserted =>
        "The MS-DOS disk is hard disk 1. Save, or use this machine, to keep it.",
        "O disco do MS-DOS é o disco rígido 1. Salve, ou use esta máquina, para gravar.";
    msdos_failed(path: &dyn Display, e: &dyn Display) =>
        "Cannot make the MS-DOS disk {path}: {e}",
        "Não foi possível criar o disco do MS-DOS {path}: {e}";
    hint_mill =>
        "Insert an OS-9 disk for The Mill in drive 1. For the demonstration disk, set the card's memory map to Original (F8).",
        "Insira no drive 1 um disco do OS-9 para a The Mill. Para o disco de demonstração, mude o mapa de memória da Carta para Original (F8).";
    use_machine =>
        "Use this machine",
        "Usar esta máquina";
    save =>
        "Save",
        "Salvar";
    machine_new =>
        "New",
        "Nova";
    machine_duplicate =>
        "Duplicate",
        "Duplicar";
    machine_rename =>
        "Rename",
        "Renomear";
    machine_delete =>
        "Delete",
        "Apagar";
    machines_restore =>
        "Restore built-in machines",
        "Restaurar as prontas";
    current_cannot_be_deleted =>
        "The machine in use cannot be deleted.",
        "A máquina em uso não pode ser apagada.";
    machine_in_use =>
        "In use",
        "Em uso";
    machine_changed =>
        "Changed",
        "Alterada";
    machine_damaged =>
        "Damaged file",
        "Arquivo danificado";
    machine_damaged_detail =>
        "This file cannot be read. It was left as it is.",
        "Não foi possível ler este arquivo. Ele foi deixado como está.";
    machine_name_label =>
        "Name:",
        "Nome:";
    new_machine_title =>
        "New machine",
        "Nova máquina";
    duplicate_machine_title =>
        "Duplicate machine",
        "Duplicar máquina";
    rename_machine_title =>
        "Rename machine",
        "Renomear máquina";
    copy_of(name: &str) =>
        "{name} (copy)",
        "{name} (cópia)";
    delete_machine_title =>
        "Delete machine?",
        "Apagar a máquina?";
    delete_machine_question(name: &str) =>
        "Delete \"{name}\"? Disk images are not touched.",
        "Apagar \"{name}\"? As imagens de disco não são tocadas.";
    name_empty =>
        "Type a name.",
        "Digite um nome.";
    name_too_long =>
        "The name is too long.",
        "O nome é longo demais.";
    name_bad =>
        "The name has characters that cannot be used.",
        "O nome tem caracteres que não podem ser usados.";
    name_taken =>
        "There is already a machine with this name.",
        "Já há uma máquina com esse nome.";
    machine_error(e: &dyn Display) =>
        "Machines: {e}",
        "Máquinas: {e}";
    switch_title =>
        "Restart needed",
        "É preciso reiniciar";
    switch_question(name: &str) =>
        "The Apple II restarts to use \"{name}\". Unsaved work is lost.",
        "O Apple II reinicia para usar \"{name}\". O que não foi salvo se perde.";
    save_machine_question =>
        "The Apple II restarts because the machine in use has changed. Unsaved work is lost.",
        "O Apple II reinicia porque a máquina em uso mudou. O que não foi salvo se perde.";
    save_state_first =>
        "Save state first...",
        "Salvar o estado antes...";
    restart =>
        "Restart",
        "Reiniciar";
    machine_model_label =>
        "Model:",
        "Modelo:";
    aux_label =>
        "Aux memory:",
        "Memória aux.:";
    no_aux_slot =>
        "This model has no auxiliary slot.",
        "Este modelo não tem slot auxiliar.";
    slots_section =>
        "Slots",
        "Slots";
    built_in =>
        "built in",
        "embutida";
    remove_card =>
        "Remove",
        "Tirar";
    add_card =>
        "Add",
        "Colocar";
    cards_out(n: usize) =>
        "Cards not installed (add to slot {n})",
        "Cartas não colocadas (colocar no slot {n})";
    cards_again =>
        "Already installed",
        "Já colocadas";
    unfit_aux_only =>
        "goes in the auxiliary slot (aux memory, above)",
        "vai no slot auxiliar (memória aux., acima)";
    unfit_no_aux =>
        "this model has no auxiliary slot",
        "este modelo não tem slot auxiliar";
    unfit_slot0_only =>
        "goes only in slot 0",
        "só vai no slot 0";
    unfit_not_slot0 =>
        "does not fit slot 0",
        "não cabe no slot 0";
    unfit_built_in =>
        "built into this model",
        "já vem embutida neste modelo";
    unfit_already(n: usize) =>
        "already in slot {n}",
        "já está no slot {n}";
    unfit_conflict(card: &str, n: usize) =>
        "conflicts with the {card} in slot {n}",
        "conflita com a {card} do slot {n}";
    drive_label(n: usize) =>
        "Drive {n}",
        "Drive {n}";
    hard_disk_label(n: usize) =>
        "Hard disk {n}",
        "Disco rígido {n}";
    choose_disk =>
        "Choose...",
        "Escolher...";
    eject_disk =>
        "Eject",
        "Ejetar";
    disk_missing =>
        "File not found. Choose it again or eject.",
        "Arquivo não encontrado. Escolha de novo ou ejete.";
    select_disk_title =>
        "Select disk image",
        "Escolha a imagem de disco";
    card_options_elsewhere =>
        "Card options are in the Configuration (F8).",
        "As opções de cada Carta ficam na Configuração (F8).";

    // ---- máquinas: o desenho da placa-mãe (machines_dialog/board.rs)
    view_board =>
        "Motherboard",
        "Placa-mãe";
    view_list =>
        "List",
        "Lista";
    slot_name(n: usize) =>
        "Slot {n}",
        "Slot {n}";
    aux_slot =>
        "Auxiliary slot",
        "Slot auxiliar";
    aux_badge =>
        "AUX",
        "AUX";
    board_of(model: &str) =>
        "Motherboard of the {model}, seen from above; the keyboard is at the bottom",
        "Placa-mãe do {model}, vista de cima; o teclado fica embaixo";
    put_a_card =>
        "Add a card",
        "Colocar uma Carta";
    swap_for =>
        "Swap for",
        "Trocar por";
    cards_unfit =>
        "Do not fit here",
        "Não cabem aqui";
    about_empty =>
        "Nothing in this slot. Pick a card below.",
        "Nada neste slot. Escolha uma Carta abaixo.";
    about_fixed =>
        "It comes with this model and cannot be removed.",
        "Vem com este modelo e não pode ser tirada.";
    about_unknown =>
        "A card added by a module, with no description yet.",
        "Carta de um módulo, ainda sem descrição.";
    about_diskii =>
        "Controls two 5.25-inch floppy drives. Its usual slot is 6.",
        "Controla dois drives de disquete de 5,25 polegadas. O slot habitual é o 6.";
    about_hdc =>
        "Hard disk controller for ProDOS volumes. Its usual slot is 7.",
        "Controladora de disco rígido para volumes ProDOS. O slot habitual é o 7.";
    about_parallel =>
        "Parallel printer interface: what the Apple II prints goes to the Printer Center. Its usual slot is 1.",
        "Interface paralela de impressora: o que o Apple II imprime vai para a Central de Impressoras. O slot habitual é o 1.";
    about_mouse =>
        "Interface of the Apple mouse, with a 6821 and a 68705 microcontroller of its own.",
        "Interface do mouse da Apple, com um 6821 e um microcontrolador 68705 próprios.";
    about_languagecard =>
        "16K of RAM in place of the ROMs: takes the ][ and the ][ Plus to 64K. It goes in slot 0.",
        "16K de RAM no lugar das ROMs: leva o ][ e o ][ Plus a 64K. Vai no slot 0.";
    about_saturn =>
        "Eight banks of 16K that work as a Language Card: 128K more.",
        "Oito bancos de 16K que funcionam como Language Card: 128K a mais.";
    about_ssc =>
        "Serial port with a 6551: modem, serial printer or, in this program, a TCP connection. Its usual slot is 2.",
        "Porta serial com um 6551: modem, impressora serial ou, neste programa, uma conexão TCP. O slot habitual é o 2.";
    about_fourplay =>
        "Four digital joystick ports, for games of up to four players.",
        "Quatro portas de joystick digital, para jogos de até quatro pessoas.";
    about_snesmax =>
        "Two ports for SNES controllers.",
        "Duas portas para controles de SNES.";
    about_mockingboard =>
        "Music in six voices and sound effects: two AY-3-8913, each driven by a 6522. Its usual slot is 4.",
        "Música em seis vozes e efeitos sonoros: dois AY-3-8913, cada um comandado por um 6522. O slot habitual é o 4.";
    about_phasor =>
        "Twelve voices from four AY-3-8913. It also runs what was written for the Mockingboard.",
        "Doze vozes com quatro AY-3-8913. Também roda o que foi feito para a Mockingboard.";
    about_sam =>
        "Software Automatic Mouth: an 8-bit converter that gives the Apple II a voice.",
        "Software Automatic Mouth: um conversor de 8 bits que dá voz ao Apple II.";
    about_uthernet =>
        "Ethernet with the CS8900A chip, for network programs.",
        "Ethernet com o chip CS8900A, para programas de rede.";
    about_uthernet2 =>
        "Ethernet with the W5100 chip, which has TCP/IP built in.",
        "Ethernet com o chip W5100, que já traz o TCP/IP.";
    about_vidhd =>
        "Shows the Super Hi-Res modes of the IIgs on the Apple II.",
        "Mostra no Apple II os modos Super Hi-Res do IIgs.";
    about_z80 =>
        "A Z80 processor beside the 6502: runs CP/M-80.",
        "Um processador Z80 ao lado do 6502: roda o CP/M-80.";
    about_std80 =>
        "Text in 80 columns, with 1K for the other half of the screen.",
        "Texto em 80 colunas, com 1K para a outra metade da tela.";
    about_ext80 =>
        "Text in 80 columns and 64K more: 128K in all, with double hi-res graphics.",
        "Texto em 80 colunas e mais 64K: 128K ao todo, com gráficos de alta resolução dupla.";
    about_rw3 =>
        "80 columns and auxiliary memory in banks of 64K, from 64K to 16 MB.",
        "80 colunas e memória auxiliar em bancos de 64K, de 64K a 16 MB.";
    about_onboard =>
        "The 16K the //e has on the motherboard, in place of the Language Card.",
        "Os 16K que o //e traz na placa-mãe, no lugar da Language Card.";
    about_clock =>
        "Clock and calendar with a battery.",
        "Relógio e calendário com bateria.";
    about_echo =>
        "Speech synthesiser with the TMS5220 chip.",
        "Sintetizador de voz com o chip TMS5220.";
    about_megaaudio =>
        "A sound card of today, compatible with the Mockingboard.",
        "Carta de som dos dias de hoje, compatível com a Mockingboard.";
    about_sdmusic =>
        "A sound card of today that plays from an SD card, compatible with the Mockingboard.",
        "Carta de som dos dias de hoje que toca a partir de um cartão SD, compatível com a Mockingboard.";
    about_breakpointcard =>
        "A card for testing the debugger's breakpoints.",
        "Carta de teste dos pontos de parada do depurador.";
    about_themill =>
        "A 6809 processor beside the 6502: runs OS-9.",
        "Um processador 6809 ao lado do 6502: roda o OS-9.";
    about_applicard =>
        "A Z80 with 64K of its own: runs CP/M-80 and uses the Apple II as terminal and disk.",
        "Um Z80 com 64K próprios: roda o CP/M-80 e usa o Apple II como terminal e disco.";
    about_ad8088 =>
        "An 8088 processor that shares the memory of the Apple II: runs CP/M-86 and MS-DOS.",
        "Um processador 8088 que divide a memória do Apple II: roda o CP/M-86 e o MS-DOS.";

    // ---- configuração (novo seletor)
    language_label =>
        "Language:",
        "Idioma:";
    language_system =>
        "Follow the system",
        "Seguir o sistema";
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env<'a>(vars: &'a [(&str, &str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |k| {
            vars.iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| v.to_string())
        }
    }

    #[test]
    fn portuguese_only_for_pt_tags() {
        for tag in ["pt", "pt_BR.UTF-8", "pt-PT", "PT_br"] {
            assert_eq!(Lang::from_tag(tag), Lang::Pt, "{tag}");
        }
        for tag in ["en_US.UTF-8", "es_ES", "C", "POSIX", "", "p", "é"] {
            assert_eq!(Lang::from_tag(tag), Lang::En, "{tag}");
        }
    }

    #[test]
    fn environment_follows_the_posix_and_gnu_precedence() {
        let lang = |v: &[(&str, &str)]| env_tag(env(v)).map(|t| Lang::from_tag(&t));
        assert_eq!(lang(&[]), None);
        assert_eq!(lang(&[("LANG", "pt_BR.UTF-8")]), Some(Lang::Pt));
        assert_eq!(
            lang(&[("LANG", "pt_BR.UTF-8"), ("LC_MESSAGES", "en_US.UTF-8")]),
            Some(Lang::En)
        );
        assert_eq!(
            lang(&[("LC_ALL", "pt_BR.UTF-8"), ("LC_MESSAGES", "en_US")]),
            Some(Lang::Pt)
        );
        assert_eq!(lang(&[("LC_ALL", ""), ("LANG", "pt_PT")]), Some(Lang::Pt));
        assert_eq!(
            lang(&[("LANG", "en_US.UTF-8"), ("LANGUAGE", "pt_BR:pt:en")]),
            Some(Lang::Pt)
        );
        assert_eq!(
            lang(&[("LC_ALL", "C"), ("LANGUAGE", "pt_BR")]),
            Some(Lang::En)
        );
        assert_eq!(lang(&[("LANGUAGE", "pt")]), Some(Lang::Pt));
    }

    #[test]
    fn windows_and_macos_outputs_are_parsed() {
        let reg = "\r\nHKEY_CURRENT_USER\\Control Panel\\Desktop\r\n    \
                   PreferredUILanguages    REG_MULTI_SZ    pt-BR\\0en-US\r\n\r\n";
        assert_eq!(Lang::from_tag(&reg_tag(reg).unwrap()), Lang::Pt);
        assert_eq!(reg_tag("ERROR: not found"), None);
        let apple = "(\n    \"pt-BR\",\n    \"en-US\"\n)\n";
        assert_eq!(apple_tag(apple).as_deref(), Some("pt-BR"));
        assert_eq!(apple_tag("(\n)\n"), None);
    }

    #[test]
    fn preference_overrides_the_system() {
        for system in [Lang::En, Lang::Pt] {
            assert_eq!(Lang::resolve(Language::System, system), system);
            assert_eq!(Lang::resolve(Language::Portuguese, system), Lang::Pt);
            assert_eq!(Lang::resolve(Language::English, system), Lang::En);
        }
    }

    #[test]
    fn a_new_preference_is_in_force_at_once() {
        isolate_thread(Lang::Pt);
        apply(Language::System);
        assert_eq!(current().cancel(), "Cancelar");
        apply(Language::Portuguese);
        assert_eq!(current().cancel(), "Cancelar");
        apply(Language::English);
        assert_eq!(current().cancel(), "Cancel");
    }

    /// Placeholders of a format string, sorted.
    fn values(s: &str) -> Vec<&str> {
        let mut v: Vec<&str> = s
            .split('{')
            .skip(1)
            .filter_map(|p| p.split_once('}').map(|(name, _)| name))
            .collect();
        v.sort_unstable();
        v
    }

    #[test]
    fn every_text_exists_in_both_languages_with_the_same_values() {
        assert!(!ALL.is_empty());
        for (name, en, pt) in ALL {
            assert!(!en.trim().is_empty() && !pt.trim().is_empty(), "{name}");
            assert_eq!(values(en), values(pt), "{name}");
        }
    }

    #[test]
    fn texts_with_values_work_in_both_languages() {
        assert_eq!(Lang::En.page_of(2, 5), "Page 2 of 5");
        assert_eq!(Lang::Pt.page_of(2, 5), "Página 2 de 5");
        let path = std::path::Path::new("a.pdf").display();
        assert_eq!(
            Lang::En.pdf_saved(&path, 3),
            "PDF saved to a.pdf (3 page(s))"
        );
        assert_eq!(
            Lang::Pt.pdf_saved(&path, 3),
            "PDF salvo em a.pdf (3 página(s))"
        );
        assert_eq!(
            Lang::En.delete_job_question("X"),
            "Delete \"X\" from the print archive? This cannot be undone."
        );
        assert_eq!(
            Lang::Pt.slot_not_allowed(3, "Mouse Card"),
            "Slot 3: Mouse Card não é aceita aqui"
        );
        assert_eq!(Lang::Pt.language_name(Language::System), "Seguir o sistema");
        assert_eq!(Lang::En.language_name(Language::Portuguese), "Português");
    }
}
