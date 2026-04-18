use crate::game::GameState;
use mlua::{Function, Lua, Table, Value};
use parking_lot::RwLock;
use std::sync::Arc;

pub fn execute_scripts(game_state: Arc<RwLock<GameState>>) {
    println!("Starting script engine...");

    // Initialize Lua
    let lua = Lua::new();

    // Set up game API
    if let Err(e) = setup_lua_api(&lua, game_state.clone()) {
        eprintln!("Failed to setup Lua API: {}", e);
        return;
    }

    // Execute loaded scripts
    let scripts = game_state.read().scripts.clone();
    for script in scripts {
        println!("Executing script: {}", script.name);

        match lua.load(&script.source).exec() {
            Ok(_) => println!("Script executed successfully"),
            Err(e) => eprintln!("Script error: {}", e),
        }
    }
}

// Remove the old start_script_loop function

fn setup_lua_api(lua: &Lua, game_state: Arc<RwLock<GameState>>) -> anyhow::Result<()> {
    let globals = lua.globals();

    // Create game service
    let game_table = lua.create_table()?;

    // GetService function
    let get_service = lua.create_function(move |lua, service_name: String| {
        match service_name.as_str() {
            "Workspace" => {
                let workspace = lua.create_table()?;

                // Add workspace methods
                let state = game_state.clone();
                let find_part = lua.create_function(move |lua, name: String| {
                    let state = state.read();
                    for part in state.get_render_data().parts {
                        if part.name == name {
                            let part_table = lua.create_table()?;
                            part_table.set("Name", part.name.clone())?;
                            part_table.set(
                                "Position",
                                vec![
                                    part.transform.position.x,
                                    part.transform.position.y,
                                    part.transform.position.z,
                                ],
                            )?;
                            return Ok(part_table);
                        }
                    }
                    // Return empty table instead of nil
                    lua.create_table()
                })?;

                workspace.set("FindFirstChild", find_part)?;
                Ok(workspace)
            }
            _ => lua.create_table(),
        }
    })?;

    game_table.set("GetService", get_service)?;
    globals.set("game", game_table)?;

    // Create Vector3 constructor
    let vector3_new = lua.create_function(|_, (x, y, z): (f32, f32, f32)| Ok(vec![x, y, z]))?;

    let vector3 = lua.create_table()?;
    vector3.set("new", vector3_new)?;
    globals.set("Vector3", vector3)?;

    Ok(())
}
