mod models;
mod ai;
mod campaigns;
mod track;

use actix_web::{get, web, App, HttpResponse, HttpServer, Responder};
use sqlx::{postgres::PgPoolOptions, Pool, Postgres};
use dotenvy::dotenv;
use std::env;

pub struct AppState {
    pub db: Pool<Postgres>,
}

#[get("/api/health")]
async fn health_check() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({ "status": "ok" }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    
    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await
        .expect("Failed to connect to Postgres.");

    println!("Starting server on 0.0.0.0:8080");

    HttpServer::new(move || {
        let cors = actix_cors::Cors::permissive();
        App::new()
            .wrap(cors)
            .app_data(web::Data::new(AppState { db: pool.clone() }))
            .service(health_check)
            .route("/api/campaigns", web::get().to(campaigns::get_campaigns))
            .route("/api/campaigns/generate", web::post().to(ai::generate_template))
            .route("/api/campaigns/chat", web::post().to(ai::chat_template))
            .route("/api/campaigns", web::post().to(campaigns::create_campaign))
            .route("/api/campaigns/{id}/launch", web::post().to(campaigns::launch_campaign))
            .route("/api/track/logo.png", web::get().to(track::track_open))
            .route("/api/track/click", web::get().to(track::track_click))
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
