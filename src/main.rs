mod auth;
mod http;
mod game;
mod ui;

use std::env;
use std::sync::Arc;
use winit::{
    event::{Event, WindowEvent, ElementState, MouseButton},
    event_loop::{ControlFlow, EventLoop},
    window::{Window, WindowBuilder},
};
use parking_lot::RwLock;
use tokio::runtime::Runtime;

use crate::auth::AuthManager;
use crate::http::ApiClient;
use crate::game::{GameState, GameConfig};
use crate::ui::UIManager;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();

    // Parse launch URL from command line arguments
    let launch_url = env::args()
        .nth(1)
        .expect("Expected launch URL as first argument");

    // Parse authentication from URL
    let (game_id, token) = parse_launch_url(&launch_url)?;
    println!("Launching game {}", game_id);

    // Initialize auth manager
    let auth_manager = Arc::new(RwLock::new(AuthManager::new(token)));

    // Create API client
    let api_client = ApiClient::new(auth_manager.clone());

    // Fetch user info
    let user_info = api_client.get_user_info().await?;

    println!("Logged in as: {}", user_info.username);

    // Create window
    let event_loop = EventLoop::new()?;
    let window = Arc::new(WindowBuilder::new()
        .with_title(format!("Crumblt - {}", user_info.username))
        .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 720.0))
        .build(&event_loop)?);

    // Initialize game state
    let game_state = Arc::new(RwLock::new(GameState::new(GameConfig {
        game_id: game_id.clone(),
        api_client: api_client.clone(),
    })));

    // Load game scene
    game_state.write().load_scene().await?;

    // Execute scripts immediately on main thread
    {
        let state = game_state.clone();
        game::scripting::execute_scripts(state);
    }

    // Set user status to ingame
    api_client.update_status("ingame").await?;

    // Initialize rendering
    let mut renderer = game::Renderer::new(window.clone()).await?;

    // Initialize UI
    let mut ui_manager = UIManager::new();

    // Start heartbeat task (no Lua, so it's Send)
    let heartbeat_api = api_client.clone();
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(30)).await;
            let _ = heartbeat_api.send_heartbeat().await;
        }
    });

    // Start network task (no Lua, so it's Send)
    let network_state = game_state.clone();
    tokio::spawn(async move {
        game::networking::start_network_loop(network_state).await;
    });

    // Event loop
    event_loop.run(move |event, elwt| {
        elwt.set_control_flow(ControlFlow::Poll);

        match event {
            Event::WindowEvent { event, window_id } if window_id == window.id() => {
                // Handle the event first
                match &event {
                    WindowEvent::CloseRequested => {
                        let api = api_client.clone();
                        tokio::spawn(async move {
                            let _ = api.update_status("online").await;
                        });
                        elwt.exit();
                    }
                    WindowEvent::Resized(physical_size) => {
                        renderer.resize(*physical_size);
                    }
                    WindowEvent::KeyboardInput { event, .. } => {
                        if event.state == ElementState::Pressed {
                            ui_manager.handle_keyboard(event, &mut game_state.write());
                        }
                    }
                    WindowEvent::MouseInput { state, button, .. } => {
                        ui_manager.handle_mouse(*button, *state);
                    }
                    WindowEvent::CursorMoved { position, .. } => {
                        ui_manager.handle_cursor_move(*position);
                    }
                    WindowEvent::RedrawRequested => {
                        // Update game state
                        game_state.write().update();

                        // Get current data for rendering
                        let scene_data = game_state.read().get_render_data();
                        let player_count = game_state.read().player_count;
                        let fps = ui_manager.get_fps();
                        let connection_status = game_state.read().connection_status.clone();

                        // Render
                        match renderer.render(&scene_data) {
                            Ok(_) => {}
                            Err(wgpu::SurfaceError::Lost) => renderer.resize(renderer.size),
                            Err(wgpu::SurfaceError::OutOfMemory) => elwt.exit(),
                            Err(e) => eprintln!("Render error: {:?}", e),
                        }

                        // Render UI overlay
                        ui_manager.render_overlay(
                            &mut renderer,
                            fps,
                            player_count,
                            &connection_status,
                            &user_info.username,
                        );

                        window.request_redraw();
                    }
                    _ => {}
                }

                // Now pass the event to UI manager (borrowing is fine since we used &event above)
                ui_manager.handle_window_event(&event);
            }
            Event::AboutToWait => {
                window.request_redraw();
            }
            _ => {}
        }
    })?;

    Ok(())
}

fn parse_launch_url(url: &str) -> anyhow::Result<(String, String)> {
    // Simple manual parsing since the URL might not be fully RFC-compliant
    if !url.starts_with("crumblt://play/") {
        anyhow::bail!("Invalid scheme: expected crumblt://play/");
    }

    // Remove "crumblt://play/"
    let after_play = &url["crumblt://play/".len()..];

    // Split at '?' to separate game_id and parameters
    let parts: Vec<&str> = after_play.split('?').collect();
    if parts.is_empty() {
        anyhow::bail!("Missing game_id");
    }

    let game_id = parts[0].to_string();

    // Parse query parameters for token
    let token = if parts.len() > 1 {
        let query = parts[1];
        let params: Vec<&str> = query.split('&').collect();
        let mut token = None;

        for param in params {
            if param.starts_with("token=") {
                token = Some(param["token=".len()..].to_string());
                break;
            }
        }

        token.ok_or_else(|| anyhow::anyhow!("Missing token parameter"))?
    } else {
        anyhow::bail!("Missing query parameters");
    };

    Ok((game_id, token))
}
