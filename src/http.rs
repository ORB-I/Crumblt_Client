use crate::auth::AuthManager;
use crate::auth::UserInfo;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use parking_lot::RwLock;

#[derive(Clone)]
pub struct ApiClient {
    client: Client,
    auth_manager: Arc<RwLock<AuthManager>>,
    base_url: String,
}

impl ApiClient {
    pub fn new(auth_manager: Arc<RwLock<AuthManager>>) -> Self {
        Self {
            client: Client::new(),
            auth_manager,
            base_url: "https://crumblt.com/api".to_string(),
        }
    }

    // Helper to get auth header without holding lock across await
    fn get_auth_header(&self) -> String {
        self.auth_manager.read().get_auth_header()
    }

    pub async fn get_user_info(&self) -> anyhow::Result<UserInfo> {
        let url = format!("{}/auth/me", self.base_url);
        let auth_header = self.get_auth_header();

        let response = self.client
            .get(&url)
            .header("Authorization", auth_header)
            .send()
            .await?;

        // Get the raw text first for debugging
        let text = response.text().await?;
        println!("Auth response: {}", text);

        // Parse with flexible structure
        #[derive(Deserialize)]
        struct ResponseData {
            #[serde(default)]
            success: bool,
            user: Option<UserInfo>,
            #[serde(default)]
            error: Option<String>,
        }

        let data: ResponseData = serde_json::from_str(&text)?;

        if let Some(user) = data.user {
            self.auth_manager.write().set_user_info(user.clone());
            Ok(user)
        } else if data.success {
            // Some APIs don't have a top-level user field
            // Try to parse the whole response as UserInfo
            match serde_json::from_str::<UserInfo>(&text) {
                Ok(user) => {
                    self.auth_manager.write().set_user_info(user.clone());
                    Ok(user)
                }
                Err(_) => {
                    anyhow::bail!("Failed to parse user info: {}", text);
                }
            }
        } else {
            anyhow::bail!("API error: {:?}", data.error);
        }
    }

    pub async fn load_scene(&self, game_id: &str) -> anyhow::Result<SceneData> {
        let url = format!("{}/games/load_scene.php", self.base_url);
        let auth_header = self.get_auth_header();

        let response = self.client
            .get(&url)
            .header("Authorization", auth_header)
            .query(&[("game_id", game_id)])
            .send()
            .await?;

        let data: SceneData = response.json().await?;
        Ok(data)
    }

    pub async fn load_scripts(&self, game_id: &str) -> anyhow::Result<Vec<ScriptData>> {
        let url = format!("{}/games/load_scripts.php", self.base_url);
        let auth_header = self.get_auth_header();

        let response = self.client
            .get(&url)
            .header("Authorization", auth_header)
            .query(&[("game_id", game_id)])
            .send()
            .await?;

        #[derive(Deserialize)]
        struct ResponseData {
            success: bool,
            scripts: Vec<ScriptData>,
        }

        let data: ResponseData = response.json().await?;

        if data.success {
            Ok(data.scripts)
        } else {
            anyhow::bail!("Failed to load scripts");
        }
    }

    pub async fn update_status(&self, status: &str) -> anyhow::Result<()> {
        let url = format!("{}/user/status", self.base_url);
        let auth_header = self.get_auth_header();

        #[derive(Serialize)]
        struct StatusUpdate {
            status: String,
        }

        let _response = self.client
            .post(&url)
            .header("Authorization", auth_header)
            .json(&StatusUpdate {
                status: status.to_string(),
            })
            .send()
            .await?;

        Ok(())
    }

    pub async fn send_heartbeat(&self) -> anyhow::Result<()> {
        let url = format!("{}/user/heartbeat", self.base_url);
        let auth_header = self.get_auth_header();

        let _response = self.client
            .post(&url)
            .header("Authorization", auth_header)
            .send()
            .await?;

        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct SceneData {
    #[serde(default)]
    pub success: bool,
    #[serde(default)]
    pub scene: Vec<SceneNode>,
}


#[derive(Debug, Deserialize)]
pub struct SceneNode {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub node_type: String,
    #[serde(default)]
    pub children: Vec<SceneNode>,
    #[serde(default)]
    pub pos: Option<[f32; 3]>,
    #[serde(default)]
    pub size: Option<[f32; 3]>,
    #[serde(default)]
    pub color: Option<[f32; 3]>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ScriptData {
    pub id: String,
    pub name: String,
    pub source: String,
    #[serde(rename = "type")]
    pub script_type: String,
}
