#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Piece {
    Pawn = 0,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

impl TryFrom<u8> for Piece {
    type Error = ();
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        use Piece::*;
        match value {
            value if value == Pawn as u8 => Ok(Pawn),
            value if value == Knight as u8 => Ok(Knight),
            value if value == Bishop as u8 => Ok(Bishop),
            value if value == Rook as u8 => Ok(Rook),
            value if value == Queen as u8 => Ok(Queen),
            value if value == King as u8 => Ok(King),
            _ => Err(()),
        }
    }
}

impl Piece {
    fn material_value(&self) -> f32 {
        match self {
            Piece::Pawn => 1.0,
            Piece::Knight => 3.0,
            Piece::Bishop => 3.0,
            Piece::Rook => 5.0,
            Piece::Queen => 9.0,
            Piece::King => 0.0,
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Color {
    Black = 0,
    White = 1,
}

impl TryFrom<u8> for Color {
    type Error = ();
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        use Color::*;
        match value {
            value if value == Black as u8 => Ok(Black),
            value if value == White as u8 => Ok(White),
            _ => Err(()),
        }
    }
}

#[derive(Copy, Clone)]
pub struct PackedCell(u8);
impl PackedCell {
    pub fn unpack(&self) -> Option<(Piece, Color)> {
        let piece = Piece::try_from(self.0 >> 1).ok()?;
        let color = Color::try_from(self.0 & 1).ok()?;
        Some((piece, color))
    }

    fn pack(value: Option<(Piece, Color)>) -> Self {
        match value {
            Some((piece, color)) => Self((piece as u8) << 1 | color as u8),
            None => Self(255),
        }
    }

    pub fn flip_player(&mut self) {
        // CORRECTNESS: -1 and -2 are both None representations.
        self.0 ^= 1;
    }
}

#[derive(Copy, Clone)]
pub struct Board {
    cells: [PackedCell; 64],
}

impl std::ops::Index<CellPosition> for Board {
    type Output = PackedCell;
    fn index(&self, idx: CellPosition) -> &Self::Output {
        &self.cells[idx.0 as usize]
    }
}

impl std::ops::IndexMut<CellPosition> for Board {
    fn index_mut(&mut self, idx: CellPosition) -> &mut Self::Output {
        &mut self.cells[idx.0 as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub start: CellPosition,
    pub end: CellPosition,
}

impl Move {
    pub fn flip_player(&mut self) {
        self.start.flip_player();
        self.end.flip_player();
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct CellPosition(u8);
impl CellPosition {
    fn new(row: u8, col: u8) -> Self {
        Self((row & 0b111) << 3 | (col & 0b111))
    }

    fn row(&self) -> i8 {
        (self.0 >> 3) as i8
    }

    fn col(&self) -> i8 {
        (self.0 & 7) as i8
    }

    fn try_offset(&self, row_offset: i8, col_offset: i8) -> Option<Self> {
        assert!(-8 < row_offset && row_offset < 8);
        assert!(-8 < col_offset && col_offset < 8);
        let row = self.row() + row_offset;
        let col = self.col() + col_offset;
        if row < 0 || 8 <= row || col < 0 || 8 <= col {
            return None;
        }
        Some(Self((row as u8) << 3 | col as u8))
    }

    fn roll_offset(&self, row_offset: u8, col_offset: u8) -> Self {
        Self(((self.0 + row_offset * 8) & 0b111000) | ((self.0 + col_offset) & 0b000111))
    }

    pub fn flip_player(&mut self) {
        self.0 = 63 - self.0;
    }
}

#[derive(Eq, PartialEq)]
pub enum GameStatus {
    Ongoing,
    CheckMate,
    StaleMate,
}

impl Board {
    pub fn in_check(&self) -> bool {
        let mut opponent_pov = self.clone();
        opponent_pov.flip_player();
        opponent_pov.raw_moves().iter().any(|mov| opponent_pov[mov.end].unpack().is_some_and(|(piece, _)| piece == Piece::King))
    }

    pub fn game_status(&self) -> GameStatus {
        if self.moves().is_empty() {
            if self.in_check() { GameStatus::CheckMate } else { GameStatus::StaleMate }
        } else {
            GameStatus::Ongoing
        }
    }

    fn regular_position(&self) -> bool {
        [Color::White, Color::Black].iter().all(|color|
            self.cells.iter().find(|cell| cell.0 == PackedCell::pack(Some((Piece::King, *color))).0).is_some())
    }

    pub fn moves(&self) -> Vec<Move> {
        let mut moves = self.raw_moves();
        moves.retain(|mov| {
            let mut b = self.clone();
            b.apply_move(*mov);
            !b.in_check()
        });
        moves
    }

    fn raw_moves(&self) -> Vec<Move> {
        let mut moves = Vec::new();
        assert!(self.regular_position());
        for pos in 0..64 {
            let start = CellPosition(pos);
            if let Some((piece, Color::White)) = self[start].unpack() {
                let mut piece_identity = piece;
                for col_offset in 0..8 {
                    if let Some((other_piece, _)) = self[start.roll_offset(0, col_offset)].unpack()
                    {
                        piece_identity = other_piece;
                    }
                }
                match piece_identity {
                    Piece::Pawn => {
                        for col_offset in [-1, 1] {
                            let Some(end) = start.try_offset(-1, col_offset) else {
                                continue;
                            };
                            if self[end].unpack().is_some_and(|(_, c)| c == Color::Black) {
                                moves.push(Move { start, end });
                            }
                        }
                        let Some(end) = start.try_offset(-1, 0) else {
                            continue;
                        };
                        if self[end].unpack().is_none() {
                            moves.push(Move { start, end });
                        }
                    }
                    Piece::Knight => {
                        for (row_offset, col_offset) in [
                            (-2, -1),
                            (-2, 1),
                            (-1, 2),
                            (1, 2),
                            (2, 1),
                            (2, -1),
                            (1, -2),
                            (-1, -2),
                        ] {
                            let Some(end) = start.try_offset(row_offset, col_offset) else {
                                continue;
                            };
                            if self[end].unpack().is_some_and(|(_, c)| c == Color::White) {
                                continue;
                            }
                            moves.push(Move { start, end });
                        }
                    }
                    Piece::Bishop | Piece::Rook | Piece::Queen | Piece::King => {
                        let steps = if piece_identity == Piece::King { 2 } else { 8 };
                        let dirs: &[(i8, i8)] = match piece_identity {
                            Piece::Bishop => &[(-1, -1), (-1, 1), (1, -1), (1, 1)],
                            Piece::Rook => &[(0, 1), (-1, 0), (0, -1), (1, 0)],
                            Piece::King | Piece::Queen => &[(-1, -1), (-1, 1), (1, -1), (1, 1), (0, 1), (-1, 0), (0, -1), (1, 0)],
                            _ => unreachable!(),
                        };
                        for (row_offset, col_offset) in dirs {
                            'steps: for dist in 1..steps {
                                let Some(end) =
                                    start.try_offset(row_offset * dist, col_offset * dist)
                                else {
                                    break 'steps;
                                };
                                match self[end].unpack() {
                                    None => {
                                        moves.push(Move { start, end });
                                    }
                                    Some((_, Color::Black)) => {
                                        moves.push(Move { start, end });
                                        break 'steps;
                                    }
                                    Some((_, Color::White)) => {
                                        break 'steps;
                                    }
                                }
                            }
                        }
                    },
                }
            }
        }
        moves
    }

    pub fn apply_move(&mut self, mov: Move) {
        self[mov.end] = self[mov.start];
        self[mov.start] = PackedCell::pack(None);
    }

    pub fn flip_player(&mut self) {
        self.cells.reverse();
        for cell in self.cells.iter_mut() {
            cell.flip_player()
        }
    }

    pub fn material_evaluation(&mut self) -> f32 {
        let net_material = self.cells.iter().map(|cell| match cell.unpack() {
            None => 0.0,
            Some((piece, Color::White)) =>  piece.material_value(),
            Some((piece, Color::Black)) => -piece.material_value(),
        }).sum::<f32>();
        let full_material = self.cells.iter().map(|cell| match cell.unpack() {
            None => 0.0,
            Some((piece, _)) =>  piece.material_value(),
        }).sum::<f32>();
        0.5 + net_material / full_material / 2.0
    }
}

impl Default for Board {
    fn default() -> Self {
        use Color::*;
        use Piece::*;
        let pack = PackedCell::pack;
        #[allow(non_snake_case)]
        let [(p, P), (n, N), (b, B), (r, R), (q, Q), (k, K)] =
            [Pawn, Knight, Bishop, Rook, Queen, King]
                .iter()
                .map(|p| (pack(Some((*p, Black))), pack(Some((*p, White)))))
                .collect::<Vec<_>>()[..]
        else {
            panic!();
        };
        let x = pack(None);
        Self {
            #[rustfmt::skip]
            cells: [
                r, n, b, k, q, b, n, r,
                p, p, p, p, p, p, p, p,
                x, x, x, x, x, x, x, x,
                x, x, x, x, x, x, x, x,
                x, x, x, x, x, x, x, x,
                x, x, x, x, x, x, x, x,
                P, P, P, P, P, P, P, P,
                R, N, B, Q, K, B, N, R,
            ],
        }
    }
}

impl std::fmt::Display for Move {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let col = b"ABCDEFGH";
        let row = b"87654321";
        f.write_fmt(format_args!(
            "{}{}{}{}",
            col[self.start.col() as usize] as char,
            row[self.start.row() as usize] as char,
            col[self.end.col() as usize] as char,
            row[self.end.row() as usize] as char,
        ))
    }
}

impl std::fmt::Display for PackedCell {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self.unpack() {
            None => " ",
            Some((Piece::King, Color::Black)) => "♔",
            Some((Piece::Queen, Color::Black)) => "♕",
            Some((Piece::Rook, Color::Black)) => "♖",
            Some((Piece::Bishop, Color::Black)) => "♗",
            Some((Piece::Knight, Color::Black)) => "♘",
            Some((Piece::Pawn, Color::Black)) => "♙",
            Some((Piece::King, Color::White)) => "♚",
            Some((Piece::Queen, Color::White)) => "♛",
            Some((Piece::Rook, Color::White)) => "♜",
            Some((Piece::Bishop, Color::White)) => "♝",
            Some((Piece::Knight, Color::White)) => "♞",
            Some((Piece::Pawn, Color::White)) => "♟",
        })
    }
}

impl std::fmt::Display for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        for row in 0..8 {
            f.write_fmt(format_args!("{}", 8 - row))?;
            for col in 0..8 {
                let mut p = self[CellPosition::new(row, col)];
                let black_cell = (row ^ col) & 1 == 0;
                if black_cell {
                    p.flip_player();
                    f.write_str("\x1b[7m")?;
                } else {
                    f.write_str("\x1b[0m")?;
                }
                f.write_str(if col > 0 || black_cell { "▌" } else { " " })?;
                p.fmt(f)?;
            }
            f.write_str(if row & 1 == 0 { " " } else { "▐" })?;
            f.write_str("\x1b[0m\n")?;
        }
        f.write_str("  A B C D E F G H")?;
        Ok(())
    }
}
