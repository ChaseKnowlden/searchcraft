use std::fmt::Write;

use axum::response::Html;

use crate::search::Document;

pub fn home(query: &str, error: Option<&str>) -> Html<String> {
    let form = search_form(query, error);
    page(
        "Searchcraft — Search the collection",
        &format!(
            r#"<main class="home" id="main">
            <div class="home-copy">
                <h1>Follow your<br><em>curiosity.</em></h1>
                <p class="intro">Search a small collection of websites and guides.</p>
                {form}
                <nav class="examples" aria-label="Example searches">
                    <span>Try</span>
                    <a href="/search?q=rust">Rust</a>
                    <a href="/search?q=accessibility">Accessibility</a>
                    <a href="/search?q=space">Space</a>
                    <a href="/search?q=Qu%C3%A9bec">Québec</a>
                </nav>
            </div>
            <div class="art" aria-hidden="true"><span></span><span></span><span></span></div>
        </main>"#
        ),
    )
}

pub fn results(query: &str, documents: &[Document<'_>]) -> Html<String> {
    let form = search_form(query, None);
    let mut content = format!(
        r#"<main class="inner" id="main">
        <h1>Search results</h1>{form}
        <p class="result-summary">{} for <strong>{}</strong></p>"#,
        match documents.len() {
            0 => "No results".to_owned(),
            1 => "1 result".to_owned(),
            count => format!("{count} results"),
        },
        escape(query),
    );

    if documents.is_empty() {
        content
            .push_str("<p>Try a shorter query or a different term. The collection is small.</p>");
    } else {
        content.push_str(r#"<ol class="results">"#);
        for document in documents {
            write!(
                content,
                r#"<li><h2><a href="{}">{}</a></h2><p>{}</p><p class="source">{}</p></li>"#,
                escape(document.url),
                escape(document.title),
                escape(document.summary),
                escape(document.url),
            )
            .expect("writing to a String is infallible");
        }
        content.push_str("</ol>");
    }

    content.push_str("</main>");
    page("Search results — Searchcraft", &content)
}

pub fn help() -> Html<String> {
    page(
        "Help — Searchcraft",
        r#"<main class="inner" id="main">
        <h1>Search help</h1>
        <p>Enter one or more words. Results include every word in the title or summary.</p>
        <p>Use double quotes to keep words together, as in <a href="/search?q=%22space+exploration%22">"space exploration"</a>. You can mix quoted phrases with other words. Close each phrase with a second double quote.</p>
        <p>Copy the results URL to share your search. Use your browser's Back and Forward buttons to revisit earlier searches.</p>
        <p>If your search returns no results, try fewer words or browse the example searches on the homepage.</p>
        <p>This collection updates when a new version of Searchcraft is deployed.</p>
    </main>"#,
    )
}

pub fn about() -> Html<String> {
    page(
        "About — Searchcraft",
        r#"<main class="inner" id="main">
        <h1>About Searchcraft</h1>
        <p>Searchcraft searches a curated collection of links with summaries written for this project.</p>
        <p>Search requires no account. You can copy a results URL to share a query.</p>
    </main>"#,
    )
}

fn search_form(query: &str, error: Option<&str>) -> String {
    let (invalid, message) = match error {
        Some(error) => (
            r#" aria-invalid="true" aria-describedby="query-error" autofocus"#,
            format!(r#"<p id="query-error" class="error">{}</p>"#, escape(error)),
        ),
        None => ("", String::new()),
    };

    format!(
        r#"<form role="search" action="/search" method="get">
        <label class="visually-hidden" for="query">Search the collection</label>
        <div class="search-field">
          <div class="search-box">
            <input id="query" type="search" name="q" value="{}" placeholder="What are you looking for?" autocomplete="off" required{invalid}>
            <button class="clear" type="button" aria-label="Clear search" hidden>×</button>
            <button class="submit" type="submit">Search</button>
          </div>
          <ul id="suggestions" class="suggestions" role="listbox" aria-label="Search suggestions" hidden></ul>
        </div>
        {message}
    </form>"#,
        escape(query)
    )
}

fn page(title: &str, content: &str) -> Html<String> {
    Html(format!(
        r##"<!doctype html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <meta name="description" content="Search a small collection of websites and guides with Searchcraft.">
    <title>{title}</title>
    <link rel="stylesheet" href="/assets/site.css">
    <script defer src="/assets/search.js"></script>
</head>
<body>
    <a class="skip" href="#main">Skip to content</a>
    <header class="site-header"><a class="wordmark" href="/"><span aria-hidden="true"></span>Searchcraft</a>
        <nav aria-label="Site"><a href="/about">About</a><a href="/help">Help</a></nav>
    </header>
    {content}
    <footer>Searchcraft <span>·</span> Curated web search</footer>
</body>
</html>"##
    ))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
