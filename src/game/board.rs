use std::collections::VecDeque;

use rand::Rng;
use rand::seq::SliceRandom;

use super::difficulty::Difficulty;

/// Visual and logical state of a single cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellState {
    Hidden,
    Revealed,
    Flagged,
}

/// Data stored per grid tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub has_mine: bool,
    pub state: CellState,
    pub adjacent_mines: u8,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            has_mine: false,
            state: CellState::Hidden,
            adjacent_mines: 0,
        }
    }
}

/// Overall match lifecycle state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameStatus {
    Ready,
    Playing,
    Won,
    Lost { detonated: (usize, usize) },
}

/// Outcome returned after a reveal or chord action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RevealOutcome {
    NoOp,
    Revealed(usize),
    Won,
    Lost,
}

/// Pure-Rust Minesweeper board engine with safe first-click, BFS flood-fill, and chording.
#[derive(Clone, Debug)]
pub struct Board {
    difficulty: Difficulty,
    cols: usize,
    rows: usize,
    mine_count: usize,
    cells: Vec<Cell>,
    status: GameStatus,
    flags_placed: usize,
    revealed_safe: usize,
    mines_placed: bool,
    replayed: bool,
}

impl Board {
    /// Creates a fresh board with mines deferred until the first reveal.
    pub fn new(difficulty: Difficulty) -> Self {
        let cols = difficulty.cols();
        let rows = difficulty.rows();
        let mine_count = difficulty.mines();
        Self {
            difficulty,
            cols,
            rows,
            mine_count,
            cells: vec![Cell::default(); cols * rows],
            status: GameStatus::Ready,
            flags_placed: 0,
            revealed_safe: 0,
            mines_placed: false,
            replayed: false,
        }
    }

    /// Resets the board for a new game with the given difficulty.
    pub fn reset(&mut self, difficulty: Difficulty) {
        *self = Self::new(difficulty);
    }

    /// Returns `true` once mines have been laid out, meaning this exact board can be replayed.
    pub const fn can_replay(&self) -> bool {
        self.mines_placed
    }

    /// Returns `true` if this board is a replay of a previous layout (excluded from Best Times).
    #[cfg_attr(target_os = "android", allow(dead_code))]
    pub const fn is_replayed(&self) -> bool {
        self.replayed
    }

    /// Restarts the exact same mine layout from scratch (closes all cells, keeps mines & numbers).
    pub fn restart_same_board(&mut self) -> bool {
        if !self.mines_placed {
            return false;
        }
        for cell in &mut self.cells {
            cell.state = CellState::Hidden;
        }
        self.status = GameStatus::Ready;
        self.flags_placed = 0;
        self.revealed_safe = 0;
        self.replayed = true;
        true
    }

    pub const fn difficulty(&self) -> Difficulty {
        self.difficulty
    }

    pub const fn cols(&self) -> usize {
        self.cols
    }

    pub const fn rows(&self) -> usize {
        self.rows
    }

    pub const fn mine_count(&self) -> usize {
        self.mine_count
    }

    pub const fn status(&self) -> GameStatus {
        self.status
    }

    pub const fn flags_placed(&self) -> usize {
        self.flags_placed
    }

    pub const fn is_finished(&self) -> bool {
        matches!(self.status, GameStatus::Won | GameStatus::Lost { .. })
    }

    /// Remaining unflagged mines (can become negative if the user over-flags).
    pub const fn remaining_mines(&self) -> isize {
        self.mine_count as isize - self.flags_placed as isize
    }

    /// Returns a reference to the cell at `(col, row)` if within bounds.
    pub fn cell(&self, col: usize, row: usize) -> Option<&Cell> {
        self.index(col, row).map(|idx| &self.cells[idx])
    }

    /// Iterates over valid 8-connected neighbors of `(col, row)`.
    pub fn neighbors(&self, col: usize, row: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
        let min_c = col.saturating_sub(1);
        let max_c = (col + 1).min(self.cols.saturating_sub(1));
        let min_r = row.saturating_sub(1);
        let max_r = (row + 1).min(self.rows.saturating_sub(1));

        (min_r..=max_r).flat_map(move |r| {
            (min_c..=max_c).filter_map(move |c| {
                if c == col && r == row {
                    None
                } else {
                    Some((c, r))
                }
            })
        })
    }

    /// Counts currently flagged neighbors around `(col, row)`.
    pub fn count_adjacent_flags(&self, col: usize, row: usize) -> u8 {
        self.neighbors(col, row)
            .filter(|&(c, r)| {
                self.cell(c, r)
                    .is_some_and(|cell| cell.state == CellState::Flagged)
            })
            .count() as u8
    }

    /// Toggles a flag on a hidden/flagged cell while the game is active.
    pub fn toggle_flag(&mut self, col: usize, row: usize) -> bool {
        if self.is_finished() {
            return false;
        }
        let Some(idx) = self.index(col, row) else {
            return false;
        };

        match self.cells[idx].state {
            CellState::Hidden => {
                self.cells[idx].state = CellState::Flagged;
                self.flags_placed += 1;
                true
            }
            CellState::Flagged => {
                self.cells[idx].state = CellState::Hidden;
                self.flags_placed = self.flags_placed.saturating_sub(1);
                true
            }
            CellState::Revealed => false,
        }
    }

    /// Reveals `(col, row)` (or chords if already revealed) using the thread-local RNG.
    pub fn reveal(&mut self, col: usize, row: usize) -> RevealOutcome {
        let mut rng = rand::rng();
        self.reveal_with_rng(col, row, &mut rng)
    }

    /// Deterministic-friendly reveal variant accepting an explicit RNG.
    pub fn reveal_with_rng(
        &mut self,
        col: usize,
        row: usize,
        rng: &mut impl Rng,
    ) -> RevealOutcome {
        if self.is_finished() {
            return RevealOutcome::NoOp;
        }
        let Some(idx) = self.index(col, row) else {
            return RevealOutcome::NoOp;
        };

        if self.cells[idx].state == CellState::Flagged {
            return RevealOutcome::NoOp;
        }

        if self.status == GameStatus::Ready {
            if !self.mines_placed {
                self.place_mines_avoiding(col, row, rng);
                self.mines_placed = true;
            }
            self.status = GameStatus::Playing;
        }

        match self.cells[idx].state {
            CellState::Flagged => RevealOutcome::NoOp,
            CellState::Revealed => self.chord(col, row),
            CellState::Hidden => {
                if self.cells[idx].has_mine {
                    self.trigger_loss(col, row);
                    return RevealOutcome::Lost;
                }

                let newly_opened = self.flood_reveal_from(col, row);
                if self.check_win() {
                    RevealOutcome::Won
                } else {
                    RevealOutcome::Revealed(newly_opened)
                }
            }
        }
    }

    /// Chords a revealed numbered cell when surrounding flag count equals `adjacent_mines`.
    pub fn chord(&mut self, col: usize, row: usize) -> RevealOutcome {
        if self.status != GameStatus::Playing {
            return RevealOutcome::NoOp;
        }
        let Some(center) = self.cell(col, row).copied() else {
            return RevealOutcome::NoOp;
        };

        if center.state != CellState::Revealed || center.adjacent_mines == 0 {
            return RevealOutcome::NoOp;
        }

        if self.count_adjacent_flags(col, row) != center.adjacent_mines {
            return RevealOutcome::NoOp;
        }

        let neighbors: Vec<(usize, usize)> = self.neighbors(col, row).collect();
        let mut opened = 0usize;

        for (nc, nr) in neighbors {
            let Some(n_idx) = self.index(nc, nr) else {
                continue;
            };
            if self.cells[n_idx].state != CellState::Hidden {
                continue;
            }
            if self.cells[n_idx].has_mine {
                self.trigger_loss(nc, nr);
                return RevealOutcome::Lost;
            }
            opened += self.flood_reveal_from(nc, nr);
        }

        if opened == 0 {
            return RevealOutcome::NoOp;
        }

        if self.check_win() {
            RevealOutcome::Won
        } else {
            RevealOutcome::Revealed(opened)
        }
    }

    fn index(&self, col: usize, row: usize) -> Option<usize> {
        if col < self.cols && row < self.rows {
            Some(row * self.cols + col)
        } else {
            None
        }
    }

    fn place_mines_avoiding(&mut self, safe_col: usize, safe_row: usize, rng: &mut impl Rng) {
        let total = self.cols * self.rows;
        let mut candidates: Vec<usize> = Vec::with_capacity(total);

        for r in 0..self.rows {
            for c in 0..self.cols {
                if c.abs_diff(safe_col) <= 1 && r.abs_diff(safe_row) <= 1 {
                    continue;
                }
                candidates.push(r * self.cols + c);
            }
        }

        // Fallback if a custom/tiny grid has fewer non-3x3 cells than mines.
        if candidates.len() < self.mine_count {
            candidates.clear();
            let safe_idx = safe_row * self.cols + safe_col;
            for idx in 0..total {
                if idx != safe_idx {
                    candidates.push(idx);
                }
            }
        }

        candidates.shuffle(rng);
        for &idx in candidates.iter().take(self.mine_count.min(candidates.len())) {
            self.cells[idx].has_mine = true;
        }

        for r in 0..self.rows {
            for c in 0..self.cols {
                let idx = r * self.cols + c;
                if self.cells[idx].has_mine {
                    self.cells[idx].adjacent_mines = 0;
                    continue;
                }
                let count = self
                    .neighbors(c, r)
                    .filter(|&(nc, nr)| self.cells[nr * self.cols + nc].has_mine)
                    .count() as u8;
                self.cells[idx].adjacent_mines = count;
            }
        }
    }

    fn flood_reveal_from(&mut self, start_col: usize, start_row: usize) -> usize {
        let mut queue = VecDeque::new();
        let mut opened = 0usize;

        if let Some(start_idx) = self.index(start_col, start_row)
            && self.cells[start_idx].state == CellState::Hidden
            && !self.cells[start_idx].has_mine
        {
            self.cells[start_idx].state = CellState::Revealed;
            self.revealed_safe += 1;
            opened += 1;
            if self.cells[start_idx].adjacent_mines == 0 {
                queue.push_back((start_col, start_row));
            }
        }

        while let Some((c, r)) = queue.pop_front() {
            let neighbors: Vec<(usize, usize)> = self.neighbors(c, r).collect();
            for (nc, nr) in neighbors {
                let n_idx = nr * self.cols + nc;
                if self.cells[n_idx].state != CellState::Hidden || self.cells[n_idx].has_mine {
                    continue;
                }
                self.cells[n_idx].state = CellState::Revealed;
                self.revealed_safe += 1;
                opened += 1;
                if self.cells[n_idx].adjacent_mines == 0 {
                    queue.push_back((nc, nr));
                }
            }
        }

        opened
    }

    fn trigger_loss(&mut self, detonated_col: usize, detonated_row: usize) {
        self.status = GameStatus::Lost {
            detonated: (detonated_col, detonated_row),
        };
        for cell in &mut self.cells {
            if cell.has_mine && cell.state == CellState::Hidden {
                cell.state = CellState::Revealed;
            }
        }
    }

    fn check_win(&mut self) -> bool {
        let total_safe = (self.cols * self.rows).saturating_sub(self.mine_count);
        if self.revealed_safe >= total_safe {
            self.status = GameStatus::Won;
            for cell in &mut self.cells {
                if cell.has_mine && cell.state != CellState::Flagged {
                    cell.state = CellState::Flagged;
                    self.flags_placed += 1;
                }
            }
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    use super::*;

    #[test]
    fn first_click_is_always_safe_in_3x3_region() {
        let cases = [
            Difficulty::Easy,
            Difficulty::Medium,
            Difficulty::Hard,
            Difficulty::custom(20, 12, 35),
        ];
        if cfg!(target_os = "android") {
            assert_eq!(Difficulty::Hard.cols(), 16);
            assert_eq!(Difficulty::Hard.rows(), 30);
        } else {
            assert_eq!(Difficulty::Hard.cols(), 30);
            assert_eq!(Difficulty::Hard.rows(), 16);
        }

        for difficulty in cases {
            for seed in 1..=5 {
                let mut board = Board::new(difficulty);
                let mut rng = StdRng::seed_from_u64(seed);
                let tap_c = difficulty.cols() / 2;
                let tap_r = difficulty.rows() / 2;

                let outcome = board.reveal_with_rng(tap_c, tap_r, &mut rng);
                assert!(matches!(
                    outcome,
                    RevealOutcome::Revealed(_) | RevealOutcome::Won
                ));
                assert_eq!(board.status(), GameStatus::Playing);

                for dr in -1isize..=1 {
                    for dc in -1isize..=1 {
                        let c = (tap_c as isize + dc) as usize;
                        let r = (tap_r as isize + dr) as usize;
                        let cell = board.cell(c, r).expect("cell should exist");
                        assert!(!cell.has_mine, "mine found in 3x3 safe zone at ({c}, {r})");
                        assert_eq!(cell.state, CellState::Revealed);
                    }
                }

                let actual_mines = board.cells.iter().filter(|c| c.has_mine).count();
                assert_eq!(actual_mines, difficulty.mines());
            }
        }
    }

    #[test]
    fn toggle_flag_updates_remaining_mines_and_blocks_reveal() {
        let mut board = Board::new(Difficulty::Easy);
        assert_eq!(board.remaining_mines(), 10);

        assert!(board.toggle_flag(2, 3));
        assert_eq!(board.remaining_mines(), 9);
        assert_eq!(
            board.cell(2, 3).map(|c| c.state),
            Some(CellState::Flagged)
        );

        let mut rng = StdRng::seed_from_u64(99);
        assert_eq!(board.reveal_with_rng(2, 3, &mut rng), RevealOutcome::NoOp);
        assert_eq!(board.status(), GameStatus::Ready);

        assert!(board.toggle_flag(2, 3));
        assert_eq!(board.remaining_mines(), 10);
        assert_eq!(board.cell(2, 3).map(|c| c.state), Some(CellState::Hidden));
    }

    #[test]
    fn flood_fill_skips_flagged_cells() {
        let mut board = Board::new(Difficulty::Easy);
        let mut rng = StdRng::seed_from_u64(42);
        board.reveal_with_rng(4, 4, &mut rng);

        // Build a controlled 4x4 layout to verify BFS flood-fill and flag preservation.
        board.cols = 4;
        board.rows = 4;
        board.mine_count = 1;
        board.cells = vec![Cell::default(); 16];
        board.cells[15].has_mine = true; // (3, 3)
        board.status = GameStatus::Playing;
        board.flags_placed = 0;
        board.revealed_safe = 0;

        for r in 0..4 {
            for c in 0..4 {
                let idx = r * 4 + c;
                if !board.cells[idx].has_mine {
                    board.cells[idx].adjacent_mines = board
                        .neighbors(c, r)
                        .filter(|&(nc, nr)| board.cells[nr * 4 + nc].has_mine)
                        .count() as u8;
                }
            }
        }

        // Flag (0, 2) even though it's safe: flood-fill must leave it flagged.
        assert!(board.toggle_flag(0, 2));
        let outcome = board.reveal_with_rng(0, 0, &mut rng);
        assert!(matches!(outcome, RevealOutcome::Revealed(_)));
        assert_eq!(
            board.cell(0, 2).map(|c| c.state),
            Some(CellState::Flagged)
        );
        assert_eq!(
            board.cell(2, 2).map(|c| (c.state, c.adjacent_mines)),
            Some((CellState::Revealed, 1))
        );
        assert_eq!(board.cell(3, 3).map(|c| c.state), Some(CellState::Hidden));
    }

    #[test]
    fn chord_and_win_and_loss_behave_correctly() {
        // Controlled 3x3 board with one mine at (2, 2).
        let mut board = Board::new(Difficulty::Easy);
        board.cols = 3;
        board.rows = 3;
        board.mine_count = 1;
        board.cells = vec![Cell::default(); 9];
        board.cells[8].has_mine = true; // (2, 2)
        for r in 0..3 {
            for c in 0..3 {
                let idx = r * 3 + c;
                if !board.cells[idx].has_mine {
                    board.cells[idx].adjacent_mines = board
                        .neighbors(c, r)
                        .filter(|&(nc, nr)| board.cells[nr * 3 + nc].has_mine)
                        .count() as u8;
                }
            }
        }
        board.status = GameStatus::Playing;

        let mut rng = StdRng::seed_from_u64(7);
        // Reveal (1, 1) which has adjacent_mines == 1.
        assert_eq!(board.reveal_with_rng(1, 1, &mut rng), RevealOutcome::Revealed(1));
        // Chording before flagging is a no-op.
        assert_eq!(board.chord(1, 1), RevealOutcome::NoOp);

        // Flag the actual mine at (2, 2) and chord (1, 1) -> wins the game!
        assert!(board.toggle_flag(2, 2));
        assert_eq!(board.chord(1, 1), RevealOutcome::Won);
        assert_eq!(board.status(), GameStatus::Won);
        assert!(!board.toggle_flag(0, 0));

        // Now test wrong-flag chord causing loss.
        let mut lose_board = Board::new(Difficulty::Easy);
        lose_board.cols = 3;
        lose_board.rows = 3;
        lose_board.mine_count = 1;
        lose_board.cells = vec![Cell::default(); 9];
        lose_board.cells[8].has_mine = true;
        for r in 0..3 {
            for c in 0..3 {
                let idx = r * 3 + c;
                if !lose_board.cells[idx].has_mine {
                    lose_board.cells[idx].adjacent_mines = lose_board
                        .neighbors(c, r)
                        .filter(|&(nc, nr)| lose_board.cells[nr * 3 + nc].has_mine)
                        .count() as u8;
                }
            }
        }
        lose_board.status = GameStatus::Playing;
        lose_board.reveal_with_rng(1, 1, &mut rng);
        // Misflag (0, 0) instead of (2, 2).
        assert!(lose_board.toggle_flag(0, 0));
        assert_eq!(lose_board.chord(1, 1), RevealOutcome::Lost);
        assert_eq!(
            lose_board.status(),
            GameStatus::Lost { detonated: (2, 2) }
        );
        assert_eq!(
            lose_board.cell(0, 0).map(|c| c.state),
            Some(CellState::Flagged)
        );
        assert_eq!(
            lose_board.cell(2, 2).map(|c| c.state),
            Some(CellState::Revealed)
        );
    }

    #[test]
    fn win_auto_flags_remaining_mines() {
        let mut board = Board::new(Difficulty::Easy);
        board.cols = 2;
        board.rows = 2;
        board.mine_count = 1;
        board.cells = vec![Cell::default(); 4];
        board.cells[3].has_mine = true; // (1, 1)
        for r in 0..2 {
            for c in 0..2 {
                let idx = r * 2 + c;
                if !board.cells[idx].has_mine {
                    board.cells[idx].adjacent_mines = 1;
                }
            }
        }
        board.status = GameStatus::Playing;

        let mut rng = StdRng::seed_from_u64(1);
        assert_eq!(board.reveal_with_rng(0, 0, &mut rng), RevealOutcome::Revealed(1));
        assert_eq!(board.reveal_with_rng(1, 0, &mut rng), RevealOutcome::Revealed(1));
        assert_eq!(board.reveal_with_rng(0, 1, &mut rng), RevealOutcome::Won);
        assert_eq!(board.status(), GameStatus::Won);
        assert_eq!(board.cell(1, 1).map(|c| c.state), Some(CellState::Flagged));
        assert_eq!(board.remaining_mines(), 0);
    }

    #[test]
    fn restart_same_board_requires_mines_placed() {
        let mut board = Board::new(Difficulty::Easy);
        assert!(!board.can_replay());
        assert!(!board.restart_same_board());
    }

    #[test]
    fn restart_same_board_preserves_exact_mines_and_resets_state() {
        let mut board = Board::new(Difficulty::Easy);
        let mut rng = StdRng::seed_from_u64(77);
        board.reveal_with_rng(4, 4, &mut rng);
        assert!(board.can_replay());

        let original_mines: Vec<bool> = board.cells.iter().map(|c| c.has_mine).collect();
        let original_counts: Vec<u8> = board.cells.iter().map(|c| c.adjacent_mines).collect();

        // Hit a mine to finish the game.
        let (mine_c, mine_r) = (0..board.rows())
            .flat_map(|r| (0..board.cols()).map(move |c| (c, r)))
            .find(|&(c, r)| board.cell(c, r).is_some_and(|cell| cell.has_mine))
            .expect("easy board has mines");
        assert_eq!(board.reveal_with_rng(mine_c, mine_r, &mut rng), RevealOutcome::Lost);

        assert!(board.restart_same_board());
        assert_eq!(board.status(), GameStatus::Ready);
        assert!(board.is_replayed());
        assert_eq!(board.flags_placed(), 0);
        assert_eq!(board.remaining_mines(), 10);
        assert!(board.cells.iter().all(|c| c.state == CellState::Hidden));
        assert_eq!(
            board.cells.iter().map(|c| c.has_mine).collect::<Vec<_>>(),
            original_mines
        );
        assert_eq!(
            board.cells.iter().map(|c| c.adjacent_mines).collect::<Vec<_>>(),
            original_counts
        );

        // Clicking a known mine immediately detonates (no mine regeneration on replay).
        assert_eq!(
            board.reveal_with_rng(mine_c, mine_r, &mut rng),
            RevealOutcome::Lost
        );
    }
}
