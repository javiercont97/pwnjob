use actix_web::{web, HttpResponse, Responder};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct TrackQuery {
    pub token: String,
}

pub async fn track_open(
    pool: web::Data<crate::AppState>,
    query: web::Query<TrackQuery>,
) -> impl Responder {
    if let Ok(target) = sqlx::query_as::<_, crate::models::Target>("SELECT id, campaign_id, email, status, tracking_token FROM targets WHERE tracking_token = $1")
        .bind(&query.token)
        .fetch_one(&pool.db).await 
    {
        let _ = sqlx::query("INSERT INTO events (target_id, event_type) VALUES ($1, 'open')")
            .bind(target.id)
            .execute(&pool.db).await;
    }
    
    // Transparent 1x1 GIF
    let pixel: [u8; 43] = [0x47,0x49,0x46,0x38,0x39,0x61,0x01,0x00,0x01,0x00,0x80,0x00,0x00,0xff,0xff,0xff,0x00,0x00,0x00,0x21,0xf9,0x04,0x01,0x00,0x00,0x00,0x00,0x2c,0x00,0x00,0x00,0x00,0x01,0x00,0x01,0x00,0x00,0x02,0x02,0x44,0x01,0x00,0x3b];
    
    HttpResponse::Ok().content_type("image/gif").body(pixel.to_vec())
}

pub async fn track_click(
    pool: web::Data<crate::AppState>,
    query: web::Query<TrackQuery>,
) -> impl Responder {
    if let Ok(target) = sqlx::query_as::<_, crate::models::Target>("SELECT id, campaign_id, email, status, tracking_token FROM targets WHERE tracking_token = $1")
        .bind(&query.token)
        .fetch_one(&pool.db).await 
    {
        let _ = sqlx::query("INSERT INTO events (target_id, event_type) VALUES ($1, 'click')")
            .bind(target.id)
            .execute(&pool.db).await;
    }
    
    HttpResponse::Found().insert_header(("Location", "/landing")).finish()
}
