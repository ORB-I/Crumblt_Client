use crate::game::{Part, PartType, Transform, Camera};
use crate::http::{ApiClient, SceneData, ScriptData};
use glam::Vec3;
use std::collections::HashMap;
use std::sync::Arc;

pub struct GameState {
    pub config: GameConfig,
    parts: HashMap<String, Part>,
    camera: Camera,
    pub scripts: Vec<ScriptData>,
    pub player_count: u32,
    pub connection_status: String,
    fps: f32,
}


#[derive(Clone)]
pub struct GameConfig {
    pub game_id: String,
    pub api_client: ApiClient,
}

impl GameState {
    pub fn new(config: GameConfig) -> Self {
        Self {
            config,
            parts: HashMap::new(),
            camera: Camera::new(1280.0 / 720.0),
            scripts: Vec::new(),
            player_count: 0,
            connection_status: "Connected".to_string(),
            fps: 0.0,
        }
    }

    pub async fn load_scene(&mut self) -> anyhow::Result<()> {
        println!("Loading scene for game {}", self.config.game_id);

        let scene_data = self.config.api_client.load_scene(&self.config.game_id).await?;

        if scene_data.success {
            // Parse scene nodes
            for node in scene_data.scene {
                self.parse_scene_node(&node, Transform::default());
            }

            println!("Loaded {} parts", self.parts.len());
        }

        // Fetch scripts
        self.scripts = self.config.api_client.load_scripts(&self.config.game_id).await?;
        println!("Loaded {} scripts", self.scripts.len());

        Ok(())
    }

    fn parse_scene_node(&mut self, node: &crate::http::SceneNode, parent_transform: Transform) {
        match node.node_type.as_str() {
            "Part" | "Block" | "Sphere" | "Wedge" => {
                let transform = if let Some(pos) = node.pos {
                    Transform {
                        position: Vec3::from_array(pos),
                        ..Default::default()
                    }
                } else {
                    parent_transform
                };

                let size = if let Some(size) = node.size {
                    Vec3::from_array(size)
                } else {
                    Vec3::new(4.0, 1.2, 2.0) // Default size
                };

                let color = node.color.unwrap_or([0.5, 0.5, 0.5]);

                let part_type = match node.node_type.as_str() {
                    "Sphere" => PartType::Sphere,
                    "Wedge" => PartType::Wedge,
                    _ => PartType::Block,
                };

                self.parts.insert(node.id.clone(), Part {
                    id: node.id.clone(),
                    name: node.name.clone(),
                    transform,
                    size,
                    color,
                    part_type,
                });
            }
            "Folder" | "Workspace" => {
                for child in &node.children {
                    self.parse_scene_node(child, parent_transform.clone());
                }
            }
            _ => {}
        }
    }

    pub fn update(&mut self) {
        // Update game logic here
        // This will be called each frame
    }

    pub fn get_render_data(&self) -> RenderData {
        RenderData {
            parts: self.parts.values().cloned().collect(),
            camera: self.camera.clone(),
        }
    }

    pub fn get_player_count(&self) -> u32 {
        self.player_count
    }

    pub fn get_connection_status(&self) -> &str {
        &self.connection_status
    }

    pub fn update_fps(&mut self, fps: f32) {
        self.fps = fps;
    }
}

#[derive(Clone)]
pub struct RenderData {
    pub parts: Vec<Part>,
    pub camera: Camera,
}
