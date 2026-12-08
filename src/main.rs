use eframe::egui;
mod ship;
use ship::Ship;
mod board;
use board::{Board, CellState};

struct BattleshipApp {
    player_board: Board
}

impl Default for BattleshipApp {
    fn default() -> Self {
        Self {
            player_board: Board::new(),
        }
    }
}

fn draw_board(ui: &mut egui::Ui, board: &Board) {
    let board_size = egui::vec2(400.0, 400.0);
    let (response, painter) = 
        ui.allocate_painter(board_size, egui::Sense::hover());

    let rect = response.rect;
    let cell_size = rect.width() / 10.0;

    for row in 0..10 {
        for col in 0..10 {
            let x = rect.min.x + (col as f32 * cell_size);
            let y = rect.min.y + (row as f32 * cell_size);
            let cell_rect = egui::Rect::from_min_size(
                egui::pos2(x, y),
                egui::vec2(cell_size, cell_size),
            );

            let colour = match board.get_cell(row, col) {
                CellState::Empty => egui::Color32::BLUE,
                CellState::Ship => egui::Color32::GRAY,
                CellState::Hit => egui::Color32::RED,
                CellState::Miss => egui::Color32::WHITE
            };

            painter.rect_filled(cell_rect, 0.0, colour);
            painter.rect_stroke(
                cell_rect,
                0.0,
                egui::Stroke::new(1.0, egui::Color32::from_rgb(50, 100, 150)),
                egui::StrokeKind::Inside,
            );
        }
    }
}

impl eframe::App for BattleshipApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            draw_board(ui, &self.player_board);
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Battleship",
        options,
        Box::new(|_cc| Ok(Box::new(BattleshipApp::default()))),
    )
}