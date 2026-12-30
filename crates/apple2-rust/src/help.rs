//! In-app help (AppleWin opens its CHM on F1): the user manual from `docs/manual/*.md` and its
//! English version from `docs/manual/en/*.md`, embedded with `include_str!`, rendered with egui.
//!
//! The Markdown understood is a small subset, enough for the manual: `#` headings, paragraphs,
//! `-`/`*` and `1.` lists, fenced code blocks, pipe tables and
//! the inline spans `**bold**`, `` `code` `` and `[text](url)` (the link target is dropped).
//! [`parse`], [`toc`] and [`search`] are pure and unit-tested; [`HelpViewer`] is the egui part.

use crate::lang::{self, Lang};
use crate::theme::widgets::{caption, field, hint, keycap, list_item, title_bar};
use crate::theme::{font, palette, radius, size, space};
use egui::text::{LayoutJob, TextFormat};
use egui::{Align, Color32, Context, RichText, ScrollArea, TextStyle, Ui};

/// The Portuguese manual, in reading order. The first line of every file is its `#` title.
pub const MANUAL: &[&str] = &[
    include_str!("../../../docs/manual/00-indice.md"),
    include_str!("../../../docs/manual/01-introducao.md"),
    include_str!("../../../docs/manual/02-primeiros-passos.md"),
    include_str!("../../../docs/manual/03-teclado-e-atalhos.md"),
    include_str!("../../../docs/manual/04-joystick-e-mouse.md"),
    include_str!("../../../docs/manual/05-imagens-de-disco.md"),
    include_str!("../../../docs/manual/06-cartas-por-slot.md"),
    include_str!("../../../docs/manual/07-configuracao.md"),
    include_str!("../../../docs/manual/08-linha-de-comando.md"),
    include_str!("../../../docs/manual/09-save-states.md"),
    include_str!("../../../docs/manual/10-depurador.md"),
    include_str!("../../../docs/manual/11-solucao-de-problemas.md"),
    include_str!("../../../docs/manual/12-diferencas-em-relacao-ao-applewin.md"),
    include_str!("../../../docs/manual/13-creditos-e-licenca.md"),
    include_str!("../../../docs/manual/14-laboratorio.md"),
    include_str!("../../../docs/manual/15-depuracao-dap-vscode.md"),
    include_str!("../../../docs/manual/16-depuracao-temporal.md"),
    include_str!("../../../docs/manual/17-impressora-virtual.md"),
];

/// The English manual: the same chapters as [`MANUAL`], in the same order and with the same blocks,
/// so that a change of language keeps the page.
pub const MANUAL_EN: &[&str] = &[
    include_str!("../../../docs/manual/en/00-index.md"),
    include_str!("../../../docs/manual/en/01-introduction.md"),
    include_str!("../../../docs/manual/en/02-getting-started.md"),
    include_str!("../../../docs/manual/en/03-keyboard-and-shortcuts.md"),
    include_str!("../../../docs/manual/en/04-joystick-and-mouse.md"),
    include_str!("../../../docs/manual/en/05-disk-images.md"),
    include_str!("../../../docs/manual/en/06-cards-by-slot.md"),
    include_str!("../../../docs/manual/en/07-configuration.md"),
    include_str!("../../../docs/manual/en/08-command-line.md"),
    include_str!("../../../docs/manual/en/09-save-states.md"),
    include_str!("../../../docs/manual/en/10-debugger.md"),
    include_str!("../../../docs/manual/en/11-troubleshooting.md"),
    include_str!("../../../docs/manual/en/12-differences-from-applewin.md"),
    include_str!("../../../docs/manual/en/13-credits-and-license.md"),
    include_str!("../../../docs/manual/en/14-lab.md"),
    include_str!("../../../docs/manual/en/15-dap-debugging-vscode.md"),
    include_str!("../../../docs/manual/en/16-time-travel-debugging.md"),
    include_str!("../../../docs/manual/en/17-virtual-printer.md"),
];

/// A block of the Markdown subset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Heading {
        level: u8,
        text: String,
    },
    Paragraph(String),
    List {
        ordered: bool,
        items: Vec<String>,
    },
    /// Fenced code, verbatim.
    Code(String),
    /// Rows of cells, in Markdown; the first row is the header.
    Table(Vec<Vec<String>>),
}

/// One parsed page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Doc {
    pub title: String,
    pub blocks: Vec<Block>,
}

/// An inline run of text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub bold: bool,
    pub code: bool,
}

/// Parses `**bold**`, `` `code` `` and `[text](url)` (shown as `text`).
pub fn parse_inline(s: &str) -> Vec<Span> {
    let chars: Vec<char> = s.chars().collect();
    let mut spans: Vec<Span> = Vec::new();
    let mut cur = String::new();
    let mut i = 0;
    let flush = |cur: &mut String, spans: &mut Vec<Span>| {
        if !cur.is_empty() {
            spans.push(Span {
                text: std::mem::take(cur),
                bold: false,
                code: false,
            });
        }
    };
    while i < chars.len() {
        let c = chars[i];
        if c == '`' {
            if let Some(end) = (i + 1..chars.len()).find(|&j| chars[j] == '`') {
                flush(&mut cur, &mut spans);
                spans.push(Span {
                    text: chars[i + 1..end].iter().collect(),
                    bold: false,
                    code: true,
                });
                i = end + 1;
                continue;
            }
        } else if c == '*' && chars.get(i + 1) == Some(&'*') {
            if let Some(end) = (i + 2..chars.len().saturating_sub(1))
                .find(|&j| chars[j] == '*' && chars[j + 1] == '*')
            {
                flush(&mut cur, &mut spans);
                spans.push(Span {
                    text: chars[i + 2..end].iter().collect(),
                    bold: true,
                    code: false,
                });
                i = end + 2;
                continue;
            }
        } else if c == '[' {
            if let Some(close) = (i + 1..chars.len()).find(|&j| chars[j] == ']') {
                if chars.get(close + 1) == Some(&'(') {
                    if let Some(paren) = (close + 2..chars.len()).find(|&j| chars[j] == ')') {
                        cur.extend(&chars[i + 1..close]);
                        i = paren + 1;
                        continue;
                    }
                }
            }
        }
        cur.push(c);
        i += 1;
    }
    flush(&mut cur, &mut spans);
    spans
}

/// The text of an inline string without its markers.
pub fn plain(s: &str) -> String {
    parse_inline(s).into_iter().map(|sp| sp.text).collect()
}

fn heading_level(line: &str) -> Option<(u8, &str)> {
    let hashes = line.chars().take_while(|&c| c == '#').count();
    if (1..=6).contains(&hashes) && line[hashes..].starts_with(' ') {
        Some((hashes as u8, line[hashes..].trim()))
    } else {
        None
    }
}

/// `- item`, `* item` or `12. item`: (ordered, indent, text).
fn list_marker(line: &str) -> Option<(bool, usize, &str)> {
    let indent = line.len() - line.trim_start().len();
    let t = line.trim_start();
    if let Some(rest) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
        return Some((false, indent, rest.trim()));
    }
    let digits = t.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 && t[digits..].starts_with(". ") {
        return Some((true, indent, t[digits + 2..].trim()));
    }
    None
}

fn split_row(line: &str) -> Vec<String> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    t.split('|').map(|c| c.trim().to_string()).collect()
}

fn is_rule_row(cells: &[String]) -> bool {
    !cells.is_empty()
        && cells
            .iter()
            .all(|c| !c.is_empty() && c.chars().all(|ch| matches!(ch, '-' | ':' | ' ')))
}

/// Parses a Markdown page. The title is the first level-1 heading (or `"?"`).
pub fn parse(md: &str) -> Doc {
    let mut blocks: Vec<Block> = Vec::new();
    let mut para: Vec<String> = Vec::new();
    let mut items: Vec<String> = Vec::new();
    let mut list_ordered = false;
    let mut table: Vec<String> = Vec::new();
    let mut code: Option<Vec<String>> = None;

    fn end_para(para: &mut Vec<String>, blocks: &mut Vec<Block>) {
        if !para.is_empty() {
            blocks.push(Block::Paragraph(para.join(" ")));
            para.clear();
        }
    }
    fn end_list(items: &mut Vec<String>, ordered: bool, blocks: &mut Vec<Block>) {
        if !items.is_empty() {
            blocks.push(Block::List {
                ordered,
                items: std::mem::take(items),
            });
        }
    }
    fn end_table(table: &mut Vec<String>, blocks: &mut Vec<Block>) {
        if !table.is_empty() {
            let rows = table.iter().map(|r| split_row(r));
            blocks.push(Block::Table(rows.filter(|r| !is_rule_row(r)).collect()));
            table.clear();
        }
    }

    for raw in md.lines() {
        let line = raw.trim_end();
        if let Some(buf) = code.as_mut() {
            if line.trim_start().starts_with("```") {
                blocks.push(Block::Code(buf.join("\n")));
                code = None;
            } else {
                buf.push(line.to_string());
            }
            continue;
        }
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            end_para(&mut para, &mut blocks);
            end_list(&mut items, list_ordered, &mut blocks);
            end_table(&mut table, &mut blocks);
            code = Some(Vec::new());
            continue;
        }
        if trimmed.is_empty() {
            end_para(&mut para, &mut blocks);
            end_list(&mut items, list_ordered, &mut blocks);
            end_table(&mut table, &mut blocks);
            continue;
        }
        if let Some((level, text)) = heading_level(line) {
            end_para(&mut para, &mut blocks);
            end_list(&mut items, list_ordered, &mut blocks);
            end_table(&mut table, &mut blocks);
            blocks.push(Block::Heading {
                level,
                text: plain(text),
            });
            continue;
        }
        if trimmed.starts_with('|') {
            end_para(&mut para, &mut blocks);
            end_list(&mut items, list_ordered, &mut blocks);
            table.push(line.to_string());
            continue;
        }
        if let Some((ordered, indent, text)) = list_marker(line) {
            end_para(&mut para, &mut blocks);
            end_table(&mut table, &mut blocks);
            if !items.is_empty() && ordered != list_ordered && indent == 0 {
                end_list(&mut items, list_ordered, &mut blocks);
            }
            list_ordered = ordered;
            let prefix = if indent >= 2 { "  " } else { "" };
            items.push(format!("{prefix}{text}"));
            continue;
        }
        if !items.is_empty() && raw.starts_with(' ') {
            // continuation of the previous list item
            if let Some(last) = items.last_mut() {
                last.push(' ');
                last.push_str(trimmed);
            }
            continue;
        }
        end_list(&mut items, list_ordered, &mut blocks);
        end_table(&mut table, &mut blocks);
        para.push(trimmed.to_string());
    }
    if let Some(buf) = code {
        blocks.push(Block::Code(buf.join("\n"))); // unterminated fence
    }
    end_para(&mut para, &mut blocks);
    end_list(&mut items, list_ordered, &mut blocks);
    end_table(&mut table, &mut blocks);

    let title = blocks
        .iter()
        .find_map(|b| match b {
            Block::Heading { level: 1, text } => Some(text.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "?".to_string());
    Doc { title, blocks }
}

/// Table of contents of a page: (block index, level, text) of every heading.
pub fn toc(doc: &Doc) -> Vec<(usize, u8, &str)> {
    doc.blocks
        .iter()
        .enumerate()
        .filter_map(|(i, b)| match b {
            Block::Heading { level, text } => Some((i, *level, text.as_str())),
            _ => None,
        })
        .collect()
}

/// Lower-case, accent-free, one output char per input char.
pub fn fold(s: &str) -> String {
    s.chars()
        .map(|c| {
            let c = c.to_lowercase().next().unwrap_or(c);
            match c {
                'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
                'é' | 'è' | 'ê' | 'ë' => 'e',
                'í' | 'ì' | 'î' | 'ï' => 'i',
                'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
                'ú' | 'ù' | 'û' | 'ü' => 'u',
                'ç' => 'c',
                other => other,
            }
        })
        .collect()
}

fn block_text(b: &Block) -> String {
    match b {
        Block::Heading { text, .. } => text.clone(),
        Block::Paragraph(t) => plain(t),
        Block::List { items, .. } => items
            .iter()
            .map(|i| plain(i))
            .collect::<Vec<_>>()
            .join("\n"),
        Block::Code(t) => t.clone(),
        Block::Table(rows) => rows
            .iter()
            .map(|r| r.iter().map(|c| plain(c)).collect::<Vec<_>>().join("  "))
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/// A search result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub page: usize,
    pub block: usize,
    pub snippet: String,
}

/// Case- and accent-insensitive search. Every word of `query` must occur in the same block.
pub fn search(docs: &[Doc], query: &str, limit: usize) -> Vec<Hit> {
    let words: Vec<String> = fold(query).split_whitespace().map(str::to_string).collect();
    let mut hits = Vec::new();
    if words.is_empty() {
        return hits;
    }
    for (page, doc) in docs.iter().enumerate() {
        for (block, b) in doc.blocks.iter().enumerate() {
            let text = block_text(b);
            let folded = fold(&text);
            if !words.iter().all(|w| folded.contains(w.as_str())) {
                continue;
            }
            // Folding keeps the char count, so a char index in `folded` is valid in `text`.
            let byte = folded.find(words[0].as_str()).unwrap_or(0);
            let at = folded[..byte].chars().count();
            let chars: Vec<char> = text.chars().collect();
            let start = at.saturating_sub(30);
            let end = (at + 60).min(chars.len());
            let mut snippet: String = chars[start..end]
                .iter()
                .map(|&c| if c == '\n' { ' ' } else { c })
                .collect();
            if start > 0 {
                snippet.insert(0, '…');
            }
            if end < chars.len() {
                snippet.push('…');
            }
            hits.push(Hit {
                page,
                block,
                snippet,
            });
            if hits.len() >= limit {
                return hits;
            }
        }
    }
    hits
}

/// The egui help window.
pub struct HelpViewer {
    pub open: bool,
    docs_en: Vec<Doc>,
    docs_pt: Vec<Doc>,
    page: usize,
    query: String,
    scroll_to: Option<usize>,
}

impl Default for HelpViewer {
    fn default() -> Self {
        HelpViewer::new()
    }
}

impl HelpViewer {
    pub fn new() -> Self {
        HelpViewer {
            open: false,
            docs_en: MANUAL_EN.iter().map(|m| parse(m)).collect(),
            docs_pt: MANUAL.iter().map(|m| parse(m)).collect(),
            page: 0,
            query: String::new(),
            scroll_to: None,
        }
    }

    /// F1: opens the manual, or closes it when it is already open.
    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    /// The manual in the current language.
    pub fn docs(&self) -> &[Doc] {
        match lang::current() {
            Lang::En => &self.docs_en,
            Lang::Pt => &self.docs_pt,
        }
    }

    fn go(&mut self, page: usize, block: Option<usize>) {
        self.page = page.min(self.docs().len().saturating_sub(1));
        self.scroll_to = block;
    }

    /// Not modal: the machine keeps running and keeps the keyboard while the manual is read.
    pub fn draw(&mut self, ctx: &Context) {
        if !self.open {
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !ctx.wants_keyboard_input() {
            self.open = false;
            return;
        }
        let mut open = true;
        let room = ctx.available_rect().shrink(space::LG).size();
        let t = lang::current();
        egui::Window::new(t.tool_help())
            .id(egui::Id::new("help"))
            .title_bar(false)
            .frame(egui::Frame::window(&ctx.style()).inner_margin(0.0))
            .default_size(size::HELP.min(room))
            .min_size(egui::vec2(480.0, 240.0).min(room))
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.available_rect().center())
            .show(ctx, |ui| {
                let rail = palette(ui.visuals()).rail;
                // the panels do not count as contents, and the window follows its contents
                ui.set_min_size(ui.available_size());
                let gap = std::mem::take(&mut ui.spacing_mut().item_spacing.y);
                open = !title_bar(ui, None, t.tool_help(), t.manual_title().into());
                ui.spacing_mut().item_spacing.y = gap;
                egui::SidePanel::left("help_index")
                    .resizable(false)
                    .exact_width(INDEX_WIDTH)
                    .frame(egui::Frame::new().fill(rail))
                    .show_inside(ui, |ui| self.index(ui));
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().inner_margin(egui::Margin {
                        left: space::XL as i8,
                        right: space::SM as i8,
                        top: space::MD as i8,
                        bottom: space::SM as i8,
                    }))
                    .show_inside(ui, |ui| self.content(ui));
            });
        self.open = open;
    }

    fn index(&mut self, ui: &mut Ui) {
        egui::Frame::new().inner_margin(space::MD).show(ui, |ui| {
            ui.add(
                field(egui::TextEdit::singleline(&mut self.query))
                    .hint_text(lang::current().search_manual())
                    .desired_width(f32::INFINITY),
            );
        });
        let mut jump: Option<(usize, usize)> = None;
        ScrollArea::vertical()
            .id_salt("help_toc")
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                if self.query.trim().is_empty() {
                    for (p, doc) in self.docs().iter().enumerate() {
                        if list_item(ui, p == self.page, None, &doc.title, "").clicked() {
                            jump = Some((p, 0));
                        }
                        if p != self.page {
                            continue;
                        }
                        for (block, level, text) in toc(doc).into_iter().filter(|t| t.1 >= 2) {
                            if sub_item(ui, level, text).clicked() {
                                jump = Some((p, block));
                            }
                        }
                    }
                    return;
                }
                let hits = search(self.docs(), &self.query, 60);
                ui.horizontal(|ui| {
                    ui.add_space(space::MD);
                    hint(ui, lang::current().search_results(hits.len()));
                });
                ui.add_space(space::XS);
                for h in hits {
                    let title = &self.docs()[h.page].title;
                    if list_item(ui, false, None, title, &h.snippet)
                        .on_hover_text(&h.snippet)
                        .clicked()
                    {
                        jump = Some((h.page, h.block));
                    }
                }
            });
        if let Some((page, block)) = jump {
            self.go(page, Some(block));
        }
    }

    fn content(&mut self, ui: &mut Ui) {
        let target = self.scroll_to.take();
        let Some(doc) = self.docs().get(self.page) else {
            return;
        };
        ScrollArea::vertical()
            .id_salt(("help_body", self.page))
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.set_width(ui.available_width() - space::LG);
                ui.spacing_mut().item_spacing.y = space::SM;
                for (i, block) in doc.blocks.iter().enumerate() {
                    let resp = draw_block(ui, i, block);
                    if target == Some(i) {
                        resp.scroll_to_me(Some(Align::TOP));
                    }
                }
            });
    }
}

const INDEX_WIDTH: f32 = 230.0;

/// A chapter section under the open page of the index.
fn sub_item(ui: &mut Ui, level: u8, text: &str) -> egui::Response {
    let indent = space::MD + f32::from(level - 1) * space::MD;
    ui.horizontal(|ui| {
        ui.spacing_mut().interact_size.y = 22.0;
        ui.add_space(indent);
        let label = RichText::new(text)
            .small()
            .color(palette(ui.visuals()).text_muted);
        ui.add(egui::Button::new(label).frame(false).truncate())
    })
    .inner
}

fn draw_block(ui: &mut Ui, index: usize, block: &Block) -> egui::Response {
    match block {
        Block::Heading { level, text } => {
            let size = match level {
                1 => 26.0,
                2 => font::TITLE,
                _ => font::HEADING,
            };
            if *level > 1 {
                ui.add_space(space::SM);
            }
            ui.label(RichText::new(text).size(size))
        }
        Block::Paragraph(t) => {
            let job = layout(ui, t);
            ui.label(job)
        }
        Block::List { ordered, items } => {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = space::XS;
                for (n, item) in items.iter().enumerate() {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().interact_size.y = 0.0;
                        ui.add_space(space::SM);
                        ui.label(match ordered {
                            true => format!("{}.", n + 1),
                            false => "•".to_string(),
                        });
                        let job = layout(ui, item.trim_start());
                        ui.add(egui::Label::new(job).wrap());
                    });
                }
            })
            .response
        }
        Block::Code(t) => mono_block(ui, index, t),
        Block::Table(rows) => table(ui, index, rows),
    }
}

fn table(ui: &mut Ui, index: usize, rows: &[Vec<String>]) -> egui::Response {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(1).max(1);
    let width = ui.available_width() - space::LG * columns as f32;
    // Only the first column (keys, options, names) is short.
    let first = (width * 0.34).min(260.0);
    let rest = (width - first) / (columns - 1).max(1) as f32;
    ScrollArea::horizontal()
        .id_salt(("help_table", index))
        .auto_shrink([false, true])
        .show(ui, |ui| {
            egui::Grid::new(("help_grid", index))
                .striped(true)
                .spacing([space::LG, space::SM])
                .show(ui, |ui| {
                    for (n, row) in rows.iter().enumerate() {
                        for (c, cell) in row.iter().enumerate() {
                            let width = if c == 0 { first } else { rest };
                            ui.vertical(|ui| {
                                ui.set_width(width.max(80.0));
                                if n == 0 {
                                    caption(ui, &plain(cell));
                                } else if c == 0 && keys(cell).is_some() {
                                    draw_keys(ui, &keys(cell).unwrap_or_default());
                                } else {
                                    let job = layout(ui, cell);
                                    ui.label(job);
                                }
                            });
                        }
                        ui.end_row();
                    }
                })
        })
        .inner
        .response
}

/// `F1`, `Ctrl+F3` / `Ctrl+F4`...: keys and what separates them, if the cell is nothing else.
fn keys(cell: &str) -> Option<Vec<(String, bool)>> {
    const NAMES: [&str; 15] = [
        "Ctrl",
        "Shift",
        "Alt",
        "Enter",
        "Esc",
        "Tab",
        "Insert",
        "Delete",
        "Home",
        "End",
        "Pause",
        "Backspace",
        "Break",
        "Space",
        "Espaço",
    ];
    let is_key = |k: &str| {
        let f = k.strip_prefix('F').and_then(|n| n.parse::<u8>().ok());
        f.is_some_and(|n| (1..=12).contains(&n)) || NAMES.contains(&k) || k.chars().count() == 1
    };
    let text = plain(cell);
    let mut out = Vec::new();
    for (i, combo) in text.split(" / ").enumerate() {
        if i > 0 {
            out.push(("/".to_string(), false));
        }
        for (j, k) in combo.split('+').enumerate() {
            if !is_key(k) {
                return None;
            }
            if j > 0 {
                out.push(("+".to_string(), false));
            }
            out.push((k.to_string(), true));
        }
    }
    Some(out)
}

fn draw_keys(ui: &mut Ui, keys: &[(String, bool)]) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        for (text, key) in keys {
            if *key {
                keycap(ui, text);
            } else {
                ui.label(text);
            }
        }
    });
}

/// Text that must keep its columns; wide ones scroll sideways on their own.
fn mono_block(ui: &mut Ui, index: usize, text: &str) -> egui::Response {
    egui::Frame::new()
        .fill(palette(ui.visuals()).field)
        .corner_radius(radius::CONTROL)
        .inner_margin(space::SM)
        .show(ui, |ui| {
            ScrollArea::horizontal()
                .id_salt(("help_mono", index))
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.add(egui::Label::new(RichText::new(text).monospace()).extend());
                });
        })
        .response
}

fn layout(ui: &Ui, text: &str) -> LayoutJob {
    let body = TextStyle::Body.resolve(ui.style());
    let mono = TextStyle::Monospace.resolve(ui.style());
    let p = palette(ui.visuals());
    let mut job = LayoutJob::default();
    for s in parse_inline(text) {
        // The interface has no bold face: emphasis is a colour.
        let (font_id, color, background) = if s.code {
            (mono.clone(), p.text, p.field)
        } else if s.bold {
            (body.clone(), p.accent, Color32::TRANSPARENT)
        } else {
            (body.clone(), p.text, Color32::TRANSPARENT)
        };
        let format = TextFormat {
            font_id,
            color,
            background,
            ..Default::default()
        };
        job.append(&s.text, 0.0, format);
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings_and_paragraphs() {
        let d = parse("# Título\n\nprimeira linha\nsegunda linha\n\n## Seção\ntexto");
        assert_eq!(d.title, "Título");
        assert_eq!(
            d.blocks,
            vec![
                Block::Heading {
                    level: 1,
                    text: "Título".into()
                },
                Block::Paragraph("primeira linha segunda linha".into()),
                Block::Heading {
                    level: 2,
                    text: "Seção".into()
                },
                Block::Paragraph("texto".into()),
            ]
        );
    }

    #[test]
    fn hash_without_space_is_not_a_heading() {
        let d = parse("#nao\n\n####### sete");
        assert!(d.blocks.iter().all(|b| matches!(b, Block::Paragraph(_))));
    }

    #[test]
    fn lists_ordered_and_bullets() {
        let d = parse("- um\n- dois\n  continua\n\n1. a\n2. b");
        assert_eq!(
            d.blocks,
            vec![
                Block::List {
                    ordered: false,
                    items: vec!["um".into(), "dois continua".into()]
                },
                Block::List {
                    ordered: true,
                    items: vec!["a".into(), "b".into()]
                },
            ]
        );
    }

    #[test]
    fn nested_bullet_is_indented_item() {
        let d = parse("- pai\n  - filho");
        assert_eq!(
            d.blocks,
            vec![Block::List {
                ordered: false,
                items: vec!["pai".into(), "  filho".into()]
            }]
        );
    }

    #[test]
    fn code_fence_is_verbatim() {
        let d = parse("```\n# nao e titulo\n- nem lista\n```\ndepois");
        assert_eq!(
            d.blocks[0],
            Block::Code("# nao e titulo\n- nem lista".into())
        );
        assert_eq!(d.blocks[1], Block::Paragraph("depois".into()));
    }

    #[test]
    fn unterminated_fence_keeps_content() {
        let d = parse("```\nabc");
        assert_eq!(d.blocks, vec![Block::Code("abc".into())]);
    }

    #[test]
    fn tables_keep_their_cells_without_the_rule() {
        let d = parse("| Tecla | Ação |\n|---|---|\n| F1 | `Ajuda` |\n| Ctrl+F2 | **Reset** |");
        let rows = [
            ["Tecla", "Ação"],
            ["F1", "`Ajuda`"],
            ["Ctrl+F2", "**Reset**"],
        ];
        let rows = rows.map(|r| r.map(String::from).to_vec()).to_vec();
        assert_eq!(d.blocks, vec![Block::Table(rows)]);
        assert_eq!(
            block_text(&d.blocks[0]),
            "Tecla  Ação\nF1  Ajuda\nCtrl+F2  Reset"
        );
    }

    #[test]
    fn only_cells_made_of_keys_are_drawn_as_keys() {
        let texts = |c| keys(c).map(|k| k.into_iter().map(|(t, _)| t).collect::<String>());
        assert_eq!(
            texts("`Ctrl+F3` / `Ctrl+F4`").as_deref(),
            Some("Ctrl+F3/Ctrl+F4")
        );
        assert_eq!(texts("F1").as_deref(), Some("F1"));
        assert_eq!(texts("`--slot`"), None);
        assert_eq!(texts("Disk II"), None);
    }

    #[test]
    fn table_ends_at_blank_line() {
        let d = parse("| a |\n|---|\n| b |\n\ntexto");
        assert_eq!(d.blocks.len(), 2);
        assert!(matches!(d.blocks[0], Block::Table(_)));
        assert_eq!(d.blocks[1], Block::Paragraph("texto".into()));
    }

    #[test]
    fn inline_spans() {
        let s = parse_inline("use **F7** ou `G` no [manual](http://x)");
        assert_eq!(
            s,
            vec![
                Span {
                    text: "use ".into(),
                    bold: false,
                    code: false
                },
                Span {
                    text: "F7".into(),
                    bold: true,
                    code: false
                },
                Span {
                    text: " ou ".into(),
                    bold: false,
                    code: false
                },
                Span {
                    text: "G".into(),
                    bold: false,
                    code: true
                },
                Span {
                    text: " no manual".into(),
                    bold: false,
                    code: false
                },
            ]
        );
    }

    #[test]
    fn unbalanced_markers_stay_literal() {
        assert_eq!(plain("a ** b ` c [d"), "a ** b ` c [d");
        assert_eq!(plain("2 * 3 * 4"), "2 * 3 * 4");
    }

    #[test]
    fn toc_lists_headings_with_block_index() {
        let d = parse("# A\ntexto\n\n## B\n\n### C");
        assert_eq!(toc(&d), vec![(0, 1, "A"), (2, 2, "B"), (3, 3, "C")]);
    }

    #[test]
    fn search_ignores_case_and_accents() {
        let docs = vec![
            parse("# Doc\n\nO Depurador entra com F7."),
            parse("# Outro\n\nnada aqui"),
        ];
        let hits = search(&docs, "DÉPURADOR", 10);
        assert_eq!(hits.len(), 1);
        assert_eq!((hits[0].page, hits[0].block), (0, 1));
        assert!(hits[0].snippet.contains("Depurador"));
    }

    #[test]
    fn search_requires_all_words_in_one_block() {
        let docs = vec![parse("# D\n\nalfa beta\n\nalfa\n\nbeta")];
        let hits = search(&docs, "alfa beta", 10);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].block, 1);
    }

    #[test]
    fn search_empty_query_and_limit() {
        let docs = vec![parse("# D\n\nx\n\nx\n\nx")];
        assert!(search(&docs, "   ", 10).is_empty());
        assert_eq!(search(&docs, "x", 2).len(), 2);
    }

    #[test]
    fn embedded_manual_parses_and_is_searchable() {
        let docs: Vec<Doc> = MANUAL.iter().map(|m| parse(m)).collect();
        assert_eq!(docs.len(), 18);
        for d in &docs {
            assert_ne!(d.title, "?", "every page starts with a # title");
            assert!(d.blocks.len() > 2);
        }
        let hits = search(&docs, "scroll lock", 50);
        assert!(hits
            .iter()
            .any(|h| docs[h.page].title == "Teclado e atalhos"));
        let cmd = search(&docs, "headless-frames", 5);
        assert!(!cmd.is_empty());

        let docs: Vec<Doc> = MANUAL_EN.iter().map(|m| parse(m)).collect();
        assert!(docs.iter().all(|d| d.title != "?"));
        assert!(search(&docs, "scroll lock", 50)
            .iter()
            .any(|h| docs[h.page].title == "Keyboard and shortcuts"));
        assert!(!search(&docs, "headless-frames", 5).is_empty());
    }

    /// The page and the place in it survive a change of language only if both manuals match.
    #[test]
    fn both_manuals_have_the_same_shape() {
        fn shape(b: &Block) -> String {
            match b {
                Block::Heading { level, .. } => format!("h{level}"),
                Block::Paragraph(_) => "p".into(),
                Block::List { ordered, items } => format!("list {ordered} {}", items.len()),
                Block::Code(_) => "code".into(),
                Block::Table(rows) => format!("table {}x{}", rows.len(), rows[0].len()),
            }
        }
        assert_eq!(MANUAL.len(), MANUAL_EN.len());
        for (pt, en) in MANUAL.iter().zip(MANUAL_EN) {
            let (pt, en) = (parse(pt), parse(en));
            let shapes = |d: &Doc| d.blocks.iter().map(shape).collect::<Vec<_>>();
            assert_eq!(shapes(&pt), shapes(&en), "{} / {}", pt.title, en.title);
        }
    }

    #[test]
    fn viewer_toggles_and_jumps() {
        let mut v = HelpViewer::new();
        assert!(!v.open);
        v.toggle();
        assert!(v.open);
        v.go(3, Some(2));
        assert_eq!((v.page, v.scroll_to), (3, Some(2)));
        v.go(999, None);
        assert_eq!(v.page, v.docs().len() - 1);
        v.toggle();
        assert!(!v.open);
    }
}
