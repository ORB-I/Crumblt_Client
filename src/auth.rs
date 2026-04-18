use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct AuthManager {
    token: String,
    user_info: Option<UserInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInfo {
    #[serde(default)]
    pub id: String,
    pub username: String,
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
}

impl AuthManager {
    pub fn new(token: String) -> Self {
        Self {
            token,
            user_info: None,
        }
    }

    pub fn get_token(&self) -> &str {
        &self.token
    }

    pub fn get_auth_header(&self) -> String {
        format!("Bearer {}", self.token)
    }

    pub fn set_user_info(&mut self, info: UserInfo) {
        self.user_info = Some(info);
    }

    pub fn get_user_info(&self) -> Option<&UserInfo> {
        self.user_info.as_ref()
    }

    pub fn is_authenticated(&self) -> bool {
        !self.token.is_empty()
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthResponse {
    pub success: bool,
    pub user: Option<UserInfo>,
    pub error: Option<String>,
}
