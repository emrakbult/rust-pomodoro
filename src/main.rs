mod timer;

use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, RichText};
use timer::{Phase, State, Timer};

#[derive(Default)]
struct PomodoroApp {
    timer: Timer,
}

impl eframe::App for PomodoroApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        self.timer.update(now);

        if matches!(self.timer.state(), State::Running { .. }) {
            // The next whole-second boundary changes the displayed countdown.
            let fractional_second = self.timer.remaining(now).subsec_nanos();
            let next_tick = match fractional_second {
                0 => Duration::from_secs(1),
                nanos => Duration::from_nanos(u64::from(nanos)),
            };
            ctx.request_repaint_after(next_tick);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let phase = self.timer.phase();
        let state = self.timer.state();
        let remaining = self.timer.remaining(now);
        let seconds = remaining.as_secs() + u64::from(remaining.subsec_nanos() != 0);
        let elapsed = phase.duration() - remaining;
        let progress = elapsed.as_secs_f32() / phase.duration().as_secs_f32();
        let (phase_label, accent) = match phase {
            Phase::Focus => ("Focus", Color32::from_rgb(134, 225, 177)),
            Phase::Break => ("Break", Color32::from_rgb(181, 174, 250)),
        };
        let action = match state {
            State::Ready => "Start",
            State::Running { .. } => "Pause",
            State::Paused { .. } => "Resume",
        };

        egui::CentralPanel::default().show(ui, |ui| {
            let top_spacing = ((ui.available_height() - 230.0) / 2.0).max(0.0);
            ui.vertical_centered(|ui| {
                ui.add_space(top_spacing);
                ui.label(RichText::new(phase_label).size(21.0).strong().color(accent));
                ui.add_space(3.0);
                ui.label(
                    RichText::new(format!("{:02}:{:02}", seconds / 60, seconds % 60))
                        .size(76.0)
                        .monospace(),
                );
                ui.add_space(13.0);
                ui.add(
                    egui::ProgressBar::new(progress)
                        .desired_width(252.0)
                        .desired_height(5.0)
                        .fill(accent),
                );
                ui.add_space(25.0);
                ui.allocate_ui_with_layout(
                    egui::vec2(252.0, 40.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        let primary = egui::Button::new(
                            RichText::new(action).strong().color(Color32::from_gray(22)),
                        )
                        .fill(accent);

                        if ui.add_sized([144.0, 40.0], primary).clicked() {
                            self.timer.toggle(now);
                            ui.ctx().request_repaint();
                        }

                        ui.add_enabled_ui(state != State::Ready, |ui| {
                            if ui
                                .add_sized([96.0, 40.0], egui::Button::new("Reset"))
                                .clicked()
                            {
                                self.timer.reset();
                                ui.ctx().request_repaint();
                            }
                        });
                    },
                );
            });
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([430.0, 330.0])
            .with_min_inner_size([360.0, 290.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Pomodoro",
        options,
        Box::new(|cc| {
            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = Color32::from_rgb(22, 25, 30);
            visuals.override_text_color = Some(Color32::from_rgb(240, 243, 247));
            cc.egui_ctx.set_visuals(visuals);
            Ok(Box::<PomodoroApp>::default())
        }),
    )
}
