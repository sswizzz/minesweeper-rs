/// Difficulty presets (`Hard` adapts: `16x30` portrait on Android, `30x16` landscape on Desktop) + Custom grids.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
    Custom {
        cols: usize,
        rows: usize,
        mines: usize,
    },
}

impl Difficulty {
    pub const PRESETS: [Self; 3] = [Self::Easy, Self::Medium, Self::Hard];

    /// Constructs a validated custom grid (`cols: 9..=40`, `rows: 9..=24`, safe 3x3 guaranteed).
    #[cfg_attr(target_os = "android", allow(dead_code))]
    pub fn custom(cols: usize, rows: usize, mines: usize) -> Self {
        let cols = cols.clamp(9, 40);
        let rows = rows.clamp(9, 24);
        let max_mines = (cols * rows).saturating_sub(9).max(1);
        let mines = mines.clamp(1, max_mines);
        Self::Custom { cols, rows, mines }
    }

    /// Number of columns on the grid.
    pub const fn cols(self) -> usize {
        match self {
            Self::Easy => 9,
            Self::Medium => 16,
            Self::Hard => {
                if cfg!(target_os = "android") {
                    16
                } else {
                    30
                }
            }
            Self::Custom { cols, .. } => cols,
        }
    }

    /// Number of rows on the grid.
    pub const fn rows(self) -> usize {
        match self {
            Self::Easy => 9,
            Self::Medium => 16,
            Self::Hard => {
                if cfg!(target_os = "android") {
                    30
                } else {
                    16
                }
            }
            Self::Custom { rows, .. } => rows,
        }
    }

    /// Total mines placed for this difficulty.
    pub const fn mines(self) -> usize {
        match self {
            Self::Easy => 10,
            Self::Medium => 40,
            Self::Hard => 99,
            Self::Custom { mines, .. } => mines,
        }
    }

    /// Returns true if this is a user-defined custom board.
    #[cfg_attr(target_os = "android", allow(dead_code))]
    pub const fn is_custom(self) -> bool {
        matches!(self, Self::Custom { .. })
    }
}
