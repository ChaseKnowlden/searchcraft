mod pages;
mod search;

use std::{env, error::Error, io, net::SocketAddr};

use axum::{
    Router,
    extract::Query,
    http::{StatusCode, header},
    response::Html,
    routing::get,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct SearchParams {
    #[serde(default)]
    q: String,
}

fn app() -> Router {
    Router::new()
        .route("/", get(|| async { pages::home("", None) }))
        .route("/search", get(search))
        .route("/help", get(|| async { pages::help() }))
        .route("/about", get(|| async { pages::about() }))
        .route(
            "/assets/site.css",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
                    include_str!("../assets/site.css"),
                )
            }),
        )
        .route(
            "/assets/search.js",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
                    include_str!("../assets/search.js"),
                )
            }),
        )
}

async fn search(Query(params): Query<SearchParams>) -> (StatusCode, Html<String>) {
    let query = params.q.trim();
    if query.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            pages::home("", Some("Enter a search term.")),
        );
    }

    if query.chars().count() > 200 {
        return (
            StatusCode::BAD_REQUEST,
            pages::home("", Some("Use 200 characters or fewer.")),
        );
    }

    (StatusCode::OK, pages::results(query, &search::find(query)))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let address: SocketAddr = match env::var("SEARCHCRAFT_ADDR") {
        Ok(value) => value.parse().map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "SEARCHCRAFT_ADDR must be a numeric IP address and port, such as 127.0.0.1:3000",
            )
        })?,
        Err(env::VarError::NotPresent) => SocketAddr::from(([127, 0, 0, 1], 3000)),
        Err(error) => return Err(error.into()),
    };

    let listener = tokio::net::TcpListener::bind(address).await?;
    println!(
        "Searchcraft is listening at http://{}",
        listener.local_addr()?
    );
    axum::serve(listener, app()).await?;
    Ok(())
}
