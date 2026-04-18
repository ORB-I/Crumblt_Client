use egui::{Align2, Color32};
use egui_wgpu::ScreenDescriptor;
use egui_winit::State;
use std::time::Instant;
use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton, WindowEvent};

use crate::game::rendering::Renderer;

pub struct UIManager {
    egui_ctx: egui::Context,
    fps_counter: FpsCounter,
    show_menu: bool,
    show_chat: bool,
    chat_input: String,
    messages: Vec<ChatMessage>,
    last_cursor_pos: PhysicalPosition<f64>,
}

struct FpsCounter {
    frame_count: u32,
    last_update: Instant,
    current_fps: f32,
}

impl FpsCounter {
    fn new() -> Self {
        Self {
            frame_count: 0,
            last_update: Instant::now(),
            current_fps: 0.0,
        }
    }

    fn update(&mut self) -> f32 {
        self.frame_count += 1;
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_update);

        if elapsed.as_secs_f32() >= 0.5 {
            self.current_fps = self.frame_count as f32 / elapsed.as_secs_f32();
            self.frame_count = 0;
            self.last_update = now;
        }

        self.current_fps
    }
}

#[derive(Clone)]
struct ChatMessage {
    username: String,
    content: String,
    timestamp: chrono::DateTime<chrono::Local>,
}

impl UIManager {
    pub fn new() -> Self {
        Self {
            egui_ctx: egui::Context::default(),
            fps_counter: FpsCounter::new(),
            show_menu: false,
            show_chat: false,
            chat_input: String::new(),
            messages: Vec::new(),
            last_cursor_pos: PhysicalPosition::new(0.0, 0.0),
        }
    }

    pub fn handle_window_event(&mut self, _event: &WindowEvent) {
        // Simplified for now
    }

    pub fn handle_keyboard(
        &mut self,
        event: &winit::event::KeyEvent,
        _game_state: &mut crate::game::GameState,
    ) {
        if event.state == ElementState::Pressed {
            match &event.logical_key {
                winit::keyboard::Key::Named(winit::keyboard::NamedKey::Escape) => {
                    self.show_menu = !self.show_menu;
                }
                winit::keyboard::Key::Named(winit::keyboard::NamedKey::Enter) => {
                    if self.show_chat && !self.chat_input.is_empty() {
                        self.messages.push(ChatMessage {
                            username: "You".to_string(),
                            content: self.chat_input.clone(),
                            timestamp: chrono::Local::now(),
                        });
                        self.chat_input.clear();
                    } else {
                        self.show_chat = true;
                    }
                }
                winit::keyboard::Key::Character(ch) => {
                    if self.show_chat {
                        self.chat_input.push_str(ch);
                    }
                }
                _ => {}
            }
        }
    }

    pub fn handle_mouse(&mut self, _button: MouseButton, _state: ElementState) {
        // Handle mouse input for UI
    }

    pub fn handle_cursor_move(&mut self, position: PhysicalPosition<f64>) {
        self.last_cursor_pos = position;
    }

    pub fn get_fps(&mut self) -> f32 {
        self.fps_counter.update()
    }

    pub fn render_overlay(
        &mut self,
        _renderer: &mut Renderer,
        fps: f32,
        player_count: u32,
        connection_status: &str,
        username: &str,
    ) {
        // Use egui context directly without winit integration for now
        self.egui_ctx.run(Default::default(), |ctx| {
            // FPS Counter (top-left)
            egui::Window::new("Stats")
                .anchor(Align2::LEFT_TOP, [10.0, 10.0])
                .title_bar(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label(format!("FPS: {:.1}", fps));
                    ui.label(format!("Players: {}", player_count));
                    ui.label(format!("Status: {}", connection_status));
                    ui.label(format!("User: {}", username));
                });

            // Chat hint
            if !self.show_chat {
                egui::Window::new("ChatHint")
                    .anchor(Align2::LEFT_BOTTOM, [10.0, -10.0])
                    .title_bar(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.label("Press Enter to chat");
                    });
            }

            // Escape menu
            if self.show_menu {
                egui::Window::new("Menu")
                    .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.heading("Game Menu");
                            ui.separator();

                            if ui.button("Resume").clicked() {
                                self.show_menu = false;
                            }

                            if ui.button("Settings").clicked() {
                                // Open settings
                            }

                            if ui.button("Leave Game").clicked() {
                                std::process::exit(0);
                            }
                        });
                    });
            }
        });
    }
}
