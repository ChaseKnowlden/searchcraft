mod pages;
mod search;

use std::{env, error::Error, io, net::SocketAddr};

use axum::{
    Json, Router,
    extract::RawQuery,
    http::{StatusCode, header},
    response::{IntoResponse, Redirect, Response},
    routing::get,
};

fn app() -> Router {
    Router::new()
        .route("/", get(|| async { pages::home("", None) }))
        .route("/search", get(search))
        .route("/suggest", get(suggest))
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

fn query_parameter(raw_query: &str) -> std::borrow::Cow<'_, str> {
    form_urlencoded::parse(raw_query.as_bytes())
        .find_map(|(key, value)| (key == "q").then_some(value))
        .unwrap_or_default()
}

async fn suggest(RawQuery(raw_query): RawQuery) -> impl IntoResponse {
    let query = query_parameter(raw_query.as_deref().unwrap_or_default());
    (
        [(header::CACHE_CONTROL, "no-store")],
        Json(search::suggest(&query)),
    )
}

async fn search(RawQuery(raw_query): RawQuery) -> Response {
    let raw_query = raw_query.as_deref().unwrap_or_default();
    let query = query_parameter(raw_query);
    let query = query.trim();
    if query.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            pages::home("", Some("Enter a search term.")),
        )
            .into_response();
    }

    if query.chars().count() > 200 {
        return (
            StatusCode::BAD_REQUEST,
            pages::home("", Some("Use 200 characters or fewer.")),
        )
            .into_response();
    }

    let canonical = form_urlencoded::Serializer::new(String::new())
        .append_pair("q", query)
        .finish();
    if raw_query != canonical {
        return Redirect::to(&format!("/search?{canonical}")).into_response();
    }

    match search::find(query) {
        Ok(documents) => pages::results(query, &documents).into_response(),
        Err(message) => {
            (StatusCode::BAD_REQUEST, pages::home(query, Some(message))).into_response()
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;

    #[tokio::test]
    async fn canonical_url_round_trips_quotes_unicode_and_plus() {
        let response = search(RawQuery(Some(
            "ignored=1&q=%20%22Qu%C3%A9bec%20city%22%20%2B%20guide%20&q=rust".into(),
        )))
        .await;
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        let location = response.headers()[header::LOCATION].to_str().unwrap();
        assert_eq!(location, "/search?q=%22Qu%C3%A9bec+city%22+%2B+guide");

        let response = search(RawQuery(Some(location.split_once('?').unwrap().1.into()))).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
        let html = std::str::from_utf8(&body).unwrap();
        assert!(html.contains("value=\"&quot;Québec city&quot; + guide\""));
        assert!(html.contains("https://www.quebec-cite.com/en"));
    }

    #[tokio::test]
    async fn query_limit_counts_unicode_scalar_values_after_trimming() {
        for (length, expected) in [(200, StatusCode::OK), (201, StatusCode::BAD_REQUEST)] {
            let query = "é".repeat(length);
            let encoded = form_urlencoded::Serializer::new(String::new())
                .append_pair("q", &query)
                .finish();
            assert_eq!(search(RawQuery(Some(encoded))).await.status(), expected);
        }
    }
}
