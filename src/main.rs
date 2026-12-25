//! ## Animation format: 
//!
//! [delay: 2 bytes, big endian u16]
//!
//! [bitmap: 8 bytes]
//!
//! bit at pixel (col, row) = bitmap[row * 8 + col]

use egui::Ui;
use std::time::Duration;

mod animation;
use animation::*;

fn main() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_min_inner_size([330.0, 400.0])
            .with_inner_size([330.0, 400.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Matrix Animator",
        options,
        Box::new(|_cc| Ok(Box::new(App::default()))),
    ).unwrap();
}


#[derive(Default)]
struct App {
    current_frame: usize,
    animation: Animation,
    playing_animation: bool,
    time_until_next_frame: Option<Duration>,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.update_playback(ui);

        ui.vertical(|ui| {
            self.top_panel(ui);

            ui.horizontal(|ui| {
                ui.add_enabled_ui(!self.playing_animation, |ui| {
                    ui.label("Delay: ");

                    ui.add(
                        egui::DragValue::new(
                            &mut self.animation.frames[self.current_frame].delay
                        )
                        .range(10..=u16::MAX - 1)
                    );
                });
            });

            ui.with_layout(
                egui::Layout::centered_and_justified(egui::Direction::TopDown),
                |ui| {
                    self.draw_bitmap(ui);
                },
            );

            self.bottom_panel(ui);
        });
    }
}

impl App {
    fn update_playback(&mut self, ui: &mut Ui) {
        if !self.playing_animation {
            self.time_until_next_frame = None;
            return;
        }

        let timer = self.time_until_next_frame.get_or_insert_with(|| {
            Duration::from_millis(
                self.animation.frames[self.current_frame].delay as u64
            )
        });

        let dt = ui.input(|i| i.stable_dt);
        *timer = timer.saturating_sub(Duration::from_secs_f32(dt));

        if timer.is_zero() {
            self.current_frame =
                (self.current_frame + 1) % self.animation.frames.len();

            self.time_until_next_frame = Some(
                Duration::from_millis(
                    self.animation.frames[self.current_frame].delay as u64
                )
            );
        }

        ui.ctx().request_repaint();
    }

    fn top_panel(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(format!("Frame {}/{}", self.current_frame + 1, self.animation.frames.len()));

            ui.add_enabled_ui(!self.playing_animation, |ui| {
                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        if ui.button("Save").clicked() {
                            self.animation.save();
                        }
                        if ui.button("Load").clicked() {
                            self.animation = Animation::load().expect("Couldn't load animation");
                        }
                        if ui.button("Render GIF").clicked() {
                            self.animation.save_gif().unwrap();
                        }
                    },
                );
            });
        });
    }
    fn bottom_panel(&mut self, ui: &mut Ui) {
        ui.with_layout(
            egui::Layout::bottom_up(egui::Align::Min),
            |ui| {
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(!self.playing_animation, |ui| {
                        if ui.button("<-").clicked() {
                            if self.current_frame > 0 {self.current_frame -= 1;}
                        }

                        if ui.button("->").clicked() {
                            self.current_frame = std::cmp::min(self.current_frame + 1, self.animation.frames.len() - 1);
                        }

                        if ui.button("+").clicked() {
                            self.current_frame += 1;
                            if self.animation.frames.len() <= self.current_frame {
                                self.animation.add_frame(self.current_frame);
                            }
                        }

                        if ui.button("delete").clicked() {
                            if self.animation.frames.len() > 1 {
                                let _ = self.animation.frames.remove(self.current_frame);
                                if self.current_frame > 0 {self.current_frame -= 1;}
                            }
                            else {
                                self.animation.frames[0] = Frame::default();
                            }
                        }
                    });

                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            if ui.button(if self.playing_animation {"Stop"} else {"Play"}).clicked() {
                                self.playing_animation = !self.playing_animation;
                                self.time_until_next_frame = None;
                            }
                        },
                    );
                });
            },
        );
    }
    fn draw_bitmap(&mut self, ui: &mut Ui) {
        let square_size = 36.0;
        let gap = 2.0;
        let grid_size = square_size * 8.0 + gap * 7.0;

        ui.vertical_centered(|ui| {
            let available_height = ui.available_height();

            ui.add_space((available_height - grid_size) / 2.0);

            let (response, painter) = ui.allocate_painter(
                egui::vec2(grid_size, grid_size),
                egui::Sense::hover(),
            );

            let origin = response.rect.min;

            for row in 0..8 {
                for col in 0..8 {
                    let square = egui::Rect::from_min_size(
                        egui::pos2(
                            origin.x + col as f32 * (square_size + gap),
                            origin.y + row as f32 * (square_size + gap),
                        ),
                        egui::vec2(square_size, square_size),
                    );

                    let bit = self.animation.frames[self.current_frame]
                        .at_mut(row, col);

                    Self::draw_cell(ui, &painter, square, bit);
                }
            }
        });
    }

    fn draw_cell(
        ui: &mut Ui,
        painter: &egui::Painter,
        square: egui::Rect,
        bit: &mut bool,
    ) {

        ui.input(|input| {
            if let Some(pos) = input.pointer.hover_pos() {
                if square.contains(pos) {
                    if input.pointer.button_down(egui::PointerButton::Primary) {
                        *bit = true;
                    } else if input.pointer.button_down(egui::PointerButton::Secondary) {
                        *bit = false;
                    }
                }
            }
        });

        let color = if *bit {
            egui::Color32::LIGHT_RED
        } else {
            egui::Color32::DARK_GRAY
        };

        painter.rect_filled(square, 0.0, color);
    }
}
