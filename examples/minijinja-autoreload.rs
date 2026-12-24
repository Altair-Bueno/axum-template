//! Simple usage of using `axum_template` with the `minijinja` crate,
//! reloading templates when they change on disk
//!
//! Run the example using
//!
//! ```sh
//! cargo run --example=minijinja-autoreload --features=minijinja
//! ```
use axum::{
    extract::{FromRef, Path},
    response::IntoResponse,
    routing::get,
    serve, Router,
};
use axum_template::{engine::Engine, RenderHtml};
use minijinja::{path_loader, Environment};
use serde::Serialize;
use std::net::Ipv4Addr;
use std::path::PathBuf;
use tokio::net::TcpListener;

// Type alias for our engine. For this example, we are using Mini Jinja
type AppEngine = Engine<Environment<'static>>;

#[derive(Debug, Serialize)]
pub struct Person {
    name: String,
}

async fn get_name(engine: AppEngine, Path(name): Path<String>) -> impl IntoResponse {
    let person = Person { name };

    RenderHtml("hello.html", engine, person)
}

// Define your application shared state
#[derive(Clone, FromRef)]
struct AppState {
    engine: AppEngine,
}

#[tokio::main]
async fn main() {
    let template_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join("templates")
        .join("minijinja");
    // Templates loaded with `path_loader` are reloaded when they change on disk.
    // Use `Environment::set_auto_reload` to turn it off
    let mut jinja = Environment::new();
    jinja.set_loader(path_loader(&template_path));

    let app = Router::new()
        .route("/{name}", get(get_name))
        // Create the application state
        .with_state(AppState {
            engine: Engine::from(jinja),
        });

    println!("See example: http://127.0.0.1:8080/example");

    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 8080))
        .await
        .unwrap();
    serve(listener, app.into_make_service()).await.unwrap();
}
