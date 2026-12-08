#[derive(Clone, Copy, PartialEq)]
pub enum CellState {
    Empty,
    Ship,
    Hit,
    Miss,
}

pub struct Board {
    cells: [[CellState; 10]; 10],
}

impl Board {
    pub fn new() -> Self {
        Self {
            cells: [[CellState::Empty; 10]; 10],
        }
    }
    
    pub fn get_cell(&self, row: usize, col: usize) -> CellState {
        self.cells[row][col]
    }
}