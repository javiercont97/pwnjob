use actix_web::{web, HttpResponse, Responder};
use reqwest::Client;
use serde_json::json;
use std::env;
use crate::models::{GenerateAiRequest, AiCompletionResponse};

pub async fn generate_template(req: web::Json<GenerateAiRequest>) -> impl Responder {
    let api_url = env::var("AI_API_URL").unwrap_or_else(|_| "http://host.docker.internal:1234/v1".to_string());
    
    // NIST Context: Difficulty drives the cues in the prompt.
    let system_prompt = match req.difficulty.as_str() {
        "high" => "You are an expert red-teamer. Create a highly sophisticated phishing email template about the given topic. Use strong urgency, authoritative tone, and spoofed internal processes to make it very difficult to detect. Focus on business context to bypass scrutiny. Give me a raw HTML output directly representing the email body with NO markdown blockwrappers (```html). Use inline CSS.",
        "moderate" => "You are a red-teamer. Create a moderate difficulty phishing email about the topic. Include some subtle red flags like slightly off-brand language but keep it plausible. Output raw HTML body with NO markdown blockwrappers.",
        _ => "You are an amateur attacker. Create an easy to spot phishing email with obvious spelling errors, generic greetings, and bizarre formatting. Output raw HTML body with NO markdown blockwrappers."
    };

    let client = Client::new();
    let res = client.post(format!("{}/chat/completions", api_url))
        .json(&json!({
            "model": "local-model",
            "messages": [
                {"role": "system", "content": system_prompt},
                {"role": "user", "content": format!("Topic: {}", req.topic)}
            ],
            "temperature": 0.7
        }))
        .send()
        .await;

    match res {
        Ok(response) => {
            if let Ok(json) = response.json::<AiCompletionResponse>().await {
                if let Some(choice) = json.choices.first() {
                    let html = choice.message.content.trim().replace("```html", "").replace("```", "");
                    return HttpResponse::Ok().json(json!({ "html": html }));
                }
            }
            HttpResponse::InternalServerError().json(json!({ "error": "Failed to parse AI response" }))
        },
        Err(e) => {
            HttpResponse::InternalServerError().json(json!({ "error": format!("API Connection Error: {}", e) }))
        }
    }
}

pub async fn chat_template(req: web::Json<crate::models::ChatRequest>) -> impl Responder {
    let api_url = env::var("AI_API_URL").unwrap_or_else(|_| "http://host.docker.internal:1234/v1".to_string());
    
    let system_prompt = "You are a red-team phishing campaign designer. You converse with the user to iteratively create an email template. On EVERY turn where you provide a template, output the HTML inside a ```html block. Additionally, output a JSON block ```json { \"difficulty\": \"Low|Moderate|High\", \"reasoning\": \"string\" } ``` evaluating the template using the NIST Phish Scale. Outside these blocks, you may talk to the user normally.";
    
    let mut messages = vec![json!({"role": "system", "content": system_prompt})];
    for msg in &req.messages {
        messages.push(json!({"role": &msg.role, "content": &msg.content}));
    }

    let client = Client::new();
    let res = client.post(format!("{}/chat/completions", api_url))
        .json(&json!({
            "model": "local-model",
            "messages": messages,
            "temperature": 0.7
        }))
        .send()
        .await;

    match res {
        Ok(response) => {
            if let Ok(json) = response.json::<AiCompletionResponse>().await {
                if let Some(choice) = json.choices.first() {
                    return HttpResponse::Ok().json(json!({ "content": choice.message.content }));
                }
            }
            HttpResponse::InternalServerError().json(json!({ "error": "Failed to parse AI response" }))
        },
        Err(e) => {
            HttpResponse::InternalServerError().json(json!({ "error": format!("API Connection Error: {}", e) }))
        }
    }
}
