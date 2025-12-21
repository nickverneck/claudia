mod actors;
mod models;
mod routes;
mod storage;

use actix_cors::Cors;
use actix_web::{web, App, HttpResponse, HttpServer};
use models::state::AppState;
use storage::Storage;
use std::{path::PathBuf, sync::Arc};
use awc::Client;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt::init();

    let state_dir = std::env::var("STATE_DIR").unwrap_or_else(|_| ".".into());
    let storage = Arc::new(Storage::new(PathBuf::from(state_dir)));

    let projects_map = storage
        .load_projects()
        .unwrap_or_default()
        .into_iter()
        .map(|p| (p.id, p))
        .collect();
    let sessions_map = storage
        .load_sessions()
        .unwrap_or_default()
        .into_iter()
        .map(|s| (s.id, s))
        .collect();

    let app_state = AppState {
        projects: Arc::new(parking_lot::Mutex::new(projects_map)),
        sessions: Arc::new(parking_lot::Mutex::new(sessions_map)),
        storage: storage,
    };

    let data = web::Data::new(app_state.clone());

    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "3201".into())
        .parse()
        .unwrap_or(3201);

    tracing::info!("Starting server on 0.0.0.0:{}", port);

    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header();

        App::new()
            .wrap(cors)
            .app_data(data.clone())
            .route(
                "/projects",
                web::get().to(routes::projects::list_projects),
            )
            .route(
                "/projects",
                web::post().to(routes::projects::create_project),
            )
            .route(
                "/sessions",
                web::post().to(routes::sessions::start_session),
            )
            .route(
                "/ws/{id}",
                web::get().to(routes::sessions::ws_session_handler),
            )
            .service(preview_proxy)
    })
    .bind(("0.0.0.0", port))?
    .run()
    .await
}

#[actix_web::get("/preview/{project_id}/{tail:.*}")]
async fn preview_proxy(
    req: actix_web::HttpRequest,
    path: web::Path<(uuid::Uuid, String)>,
    state: web::Data<AppState>,
    body: web::Payload,
) -> actix_web::Result<HttpResponse> {
    let (project_id, tail) = path.into_inner();
    
    // find project port
    let port = {
        let guard = state.projects.lock();
        guard
            .get(&project_id)
            .and_then(|p| p.preview_port)
            .unwrap_or(3200) // fallback default
    };
    
    let default_port_env = std::env::var("DEFAULT_PREVIEW_PORT").unwrap_or("3200".into());
    let target_port = if port == 0 { default_port_env } else { port.to_string() };
    
    let target_url = format!("http://localhost:{}/{}", target_port, tail);
    let query = req.query_string();
    let full_url = if query.is_empty() {
        target_url
    } else {
        format!("{}?{}", target_url, query)
    };

    let client = Client::default();
    let forwarded_req = client
        .request_from(full_url, req.head())
        .no_decompress();

    // Stream the body
    let res = forwarded_req.send_stream(body).await.map_err(|e| {
        actix_web::error::ErrorBadGateway(format!("Proxy error: {}", e))
    })?;

    let mut client_resp = HttpResponse::build(res.status());
    for (header_name, header_value) in res.headers().iter() {
        client_resp.insert_header((header_name.clone(), header_value.clone()));
    }

    Ok(client_resp.streaming(res))
}
