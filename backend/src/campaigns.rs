use actix_web::{web, HttpResponse, Responder};
use serde_json::json;
use std::env;
use uuid::Uuid;
use lettre::{Message, SmtpTransport, Transport};

use crate::models::{Campaign, Target};

#[derive(serde::Deserialize)]
pub struct CreateCampaignReq {
    pub name: String,
    pub description: Option<String>,
    pub difficulty: Option<String>,
    pub template_html: String,
    pub targets: Vec<String>,
}

pub async fn get_campaigns(pool: web::Data<crate::AppState>) -> impl Responder {
    let campaigns = sqlx::query_as::<_, Campaign>("SELECT id, name, description, difficulty, status, template_html FROM campaigns")
        .fetch_all(&pool.db).await.unwrap_or_default();
    
    HttpResponse::Ok().json(campaigns)
}

pub async fn create_campaign(
    pool: web::Data<crate::AppState>,
    req: web::Json<CreateCampaignReq>,
) -> impl Responder {
    let campaign_id = Uuid::new_v4();
    
    let insert_result = sqlx::query(
        "INSERT INTO campaigns (id, name, description, difficulty, template_html, status) VALUES ($1, $2, $3, $4, $5, 'draft')"
    )
    .bind(campaign_id)
    .bind(&req.name)
    .bind(&req.description)
    .bind(&req.difficulty)
    .bind(&req.template_html)
    .execute(&pool.db).await;

    if insert_result.is_err() {
        return HttpResponse::InternalServerError().json(json!({"error": "Failed to save campaign"}));
    }

    for email in &req.targets {
        let token = Uuid::new_v4().to_string();
        let _ = sqlx::query(
            "INSERT INTO targets (campaign_id, email, tracking_token) VALUES ($1, $2, $3)"
        )
        .bind(campaign_id)
        .bind(email)
        .bind(token)
        .execute(&pool.db).await;
    }

    HttpResponse::Ok().json(json!({"message": "Campaign created", "id": campaign_id}))
}

pub async fn launch_campaign(
    pool: web::Data<crate::AppState>,
    path: web::Path<Uuid>,
) -> impl Responder {
    let campaign_id = path.into_inner();

    let campaign_result = sqlx::query_as::<_, Campaign>(
        "SELECT id, name, description, difficulty, status, template_html FROM campaigns WHERE id = $1"
    )
    .bind(campaign_id)
    .fetch_one(&pool.db).await;

    let campaign = match campaign_result {
        Ok(c) => c,
        Err(_) => return HttpResponse::NotFound().json(json!({"error": "Campaign not found"})),
    };

    let targets = sqlx::query_as::<_, Target>(
        "SELECT id, campaign_id, email, status, tracking_token FROM targets WHERE campaign_id = $1"
    )
    .bind(campaign_id)
    .fetch_all(&pool.db).await.unwrap_or_default();

    let smtp_host = env::var("SMTP_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let mailer = SmtpTransport::builder_dangerous(smtp_host)
        .port(1025)
        .build();

    let tracking_url_base = env::var("PUBLIC_URL").unwrap_or_else(|_| "http://localhost:80".to_string());

    for target in targets {
        let pixel = format!("<img src='{}/api/track/logo.png?token={}' width='1' height='1' />", tracking_url_base, target.tracking_token);
        let mut html = campaign.template_html.clone().unwrap_or_default();
        
        if html.contains("</body>") {
            html = html.replace("</body>", &format!("{}</body>", pixel));
        } else {
            html.push_str(&pixel);
        }

        let link = format!("{}/api/track/click?token={}", tracking_url_base, target.tracking_token);
        html = html.replace("{{TRACKING_LINK}}", &link);

        let email_res = format!("Security Testing <security@pwnjob.local>").parse();
        if let Ok(from_addr) = email_res {
            if let Ok(to_addr) = target.email.parse() {
                let email = Message::builder()
                    .from(from_addr)
                    .to(to_addr)
                    .subject(&campaign.name)
                    .header(lettre::message::header::ContentType::TEXT_HTML)
                    .body(html)
                    .unwrap();

                match mailer.send(&email) {
                    Ok(_) => {
                        let _ = sqlx::query("UPDATE targets SET status = 'sent' WHERE id = $1")
                            .bind(target.id)
                            .execute(&pool.db).await;
                    },
                    Err(e) => {
                        eprintln!("Failed to send email to {}: {}", target.email, e);
                    }
                }
            }
        }
    }

    let _ = sqlx::query("UPDATE campaigns SET status = 'active' WHERE id = $1")
        .bind(campaign_id)
        .execute(&pool.db).await;

    HttpResponse::Ok().json(json!({"message": "Campaign launched"}))
}
