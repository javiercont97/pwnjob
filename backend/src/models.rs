use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct Campaign {
    pub id: uuid::Uuid,
    pub name: String,
    pub description: Option<String>,
    pub difficulty: Option<String>,
    pub status: Option<String>,
    pub template_html: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct Target {
    pub id: uuid::Uuid,
    pub campaign_id: uuid::Uuid,
    pub email: String,
    pub status: Option<String>,
    pub tracking_token: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct GenerateAiRequest {
    pub topic: String,
    pub difficulty: String, 
}

#[derive(Serialize, Deserialize, Debug)]
pub struct AiMessage {
    pub role: String,
    pub content: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct AiChoice {
    pub message: AiMessage,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct AiCompletionResponse {
    pub choices: Vec<AiChoice>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ChatMessageReq {
    pub role: String,
    pub content: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ChatRequest {
    pub messages: Vec<ChatMessageReq>,
}
