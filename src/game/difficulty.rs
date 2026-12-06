/// Supported difficulty presets, sized with mobile portrait ergonomics in mind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

impl Difficulty {
    pub const ALL: [Self; 3] = [Self::Easy, Self::Medium, Self::Hard];

    /// Number of columns on the grid.
    pub const fn cols(self) -> usize {
        match self {
            Self::Easy => 9,
            Self::Medium => 16,
            Self::Hard => 16,
        }
    }

    /// Number of rows on the grid (Hard uses 16x30 vertical layout for portrait phones).
    pub const fn rows(self) -> usize {
        match self {
            Self::Easy => 9,
            Self::Medium => 16,
            Self::Hard => 30,
        }
    }

    /// Total mines placed for this difficulty.
    pub const fn mines(self) -> usize {
        match self {
            Self::Easy => 10,
            Self::Medium => 40,
            Self::Hard => 99,
        }
    }

    /// Short display label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Easy => "Easy",
            Self::Medium => "Medium",
            Self::Hard => "Hard",
        }
    }

    /// Grid dimensions badge.
    pub const fn short_dims(self) -> &'static str {
        match self {
            Self::Easy => "9x9",
            Self::Medium => "16x16",
            Self::Hard => "16x30",
        }
    }
}
