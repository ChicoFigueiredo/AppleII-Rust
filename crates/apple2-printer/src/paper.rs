//! Papel and Fita (GLOSSARY): size, printable area and look. Only the PDF/preview look depends on
//! the decoration; the dot positions depend only on size and margins (R01).

use crate::font::CharTable;
use crate::units;
use serde::{Deserialize, Serialize};

/// Paper presets. Default: continuous green-bar form (ADR 0008 decision of the owner).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaperKind {
    /// 9.5" x 11" fanfold with tractor holes, perforation and green bars (80 columns).
    #[default]
    GreenBar,
    /// Same form with blue bars.
    BlueBar,
    /// Plain continuous 9.5" x 11" without bars.
    PlainContinuous,
    A4,
    Letter,
}

/// Look of the ink (Fita). Never changes dot positions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ribbon {
    /// Crisp, uniform round dots.
    #[default]
    New,
    /// Irregular intensity, deterministic per job (seeded from the job's raw-bytes hash).
    Worn,
}

/// Ribbon colour of a monochrome profile (colour profiles take the colour from the program).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum InkColor {
    #[default]
    Black,
    Blue,
    Purple,
}

/// Perfil de impressora (GLOSSARY): which printer is emulated. Both profiles share the 9-pin
/// ESC/P layout; only the JX-80 obeys the colour command (ESC r).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrinterModel {
    #[default]
    Lx310,
    Jx80,
}

impl PrinterModel {
    /// Name stored in the Arquivo and in the PDF properties.
    pub fn name(self) -> &'static str {
        match self {
            PrinterModel::Lx310 => "Epson LX-310",
            PrinterModel::Jx80 => "Epson JX-80",
        }
    }

    /// True when the profile prints in colour (the ribbon colour of the options is then ignored).
    pub fn is_colour(self) -> bool {
        self == PrinterModel::Jx80
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Paper {
    pub kind: PaperKind,
    /// Size in units.
    pub width: u32,
    pub height: u32,
}

impl Paper {
    pub fn preset(kind: PaperKind) -> Paper {
        let (width, height) = match kind {
            PaperKind::GreenBar | PaperKind::BlueBar | PaperKind::PlainContinuous => {
                (units::steps(19, 2), units::steps(11, 1))
            }
            PaperKind::A4 => (units::from_mm(210.0), units::from_mm(297.0)),
            PaperKind::Letter => (units::steps(17, 2), units::steps(11, 1)),
        };
        Paper {
            kind,
            width,
            height,
        }
    }

    pub fn is_continuous(&self) -> bool {
        matches!(
            self.kind,
            PaperKind::GreenBar | PaperKind::BlueBar | PaperKind::PlainContinuous
        )
    }
}

impl Default for Paper {
    fn default() -> Self {
        Paper::preset(PaperKind::default())
    }
}

/// Everything about how a job is rendered that the user chooses (frozen when the job starts).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderOptions {
    pub paper: Paper,
    pub ribbon: Ribbon,
    pub ink: InkColor,
    /// Character table in slot 1 after power-on and after ESC @ (the printer's DIP switches).
    /// Manifests written before this field existed read as the default (PC437).
    #[serde(default)]
    pub table: CharTable,
    /// International set (ESC R, 0..=12) after power-on and after ESC @.
    #[serde(default)]
    pub country: u8,
    /// Manifests written before this field existed are LX-310 jobs.
    #[serde(default)]
    pub model: PrinterModel,
}
