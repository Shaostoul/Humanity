//! The website, served by the relay itself from a `client/` folder beside it: for a server with no
//! nginx in front (docs/admin/SELF-HOSTING.md). `scripts/sync-web-root.sh` lays the folder out.
//!
//! The site's links name pages without their ending (`/library` is `library.html`), which nginx's
//! `try_files $uri $uri.html $uri/ /index.html` finds on the live site. [`website`] finds them the
//! same way (BUG-684). A name that is no page gets the front page.

use axum::{extract::Request, middleware, Router};
use std::path::{Path, PathBuf};
use tower_http::services::{ServeDir, ServeFile};

/// The website in `folder`.
pub fn website(folder: impl Into<PathBuf>) -> Router {
    let folder: PathBuf = folder.into();
    let files = ServeDir::new(&folder).fallback(ServeFile::new(folder.join("index.html")));
    Router::new().fallback_service(files).layer(middleware::map_request(move |request: Request| {
        let folder = folder.clone();
        async move { by_page_name(request, &folder) }
    }))
}

/// `request`, asking for the page's file when its path is a page's name. As with nginx, the page wins
/// over a folder of the same name (`/home` is home.html, not `home/`).
fn by_page_name(mut request: Request, folder: &Path) -> Request {
    let name = request.uri().path().trim_start_matches('/');
    // Only what a page's name is made of, so no path leaves the folder and nothing needs decoding.
    let plain = !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_/".contains(&b));
    if plain && folder.join(format!("{name}.html")).is_file() {
        let query = request.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
        if let Ok(page) = format!("/{name}.html{query}").parse() {
            *request.uri_mut() = page;
        }
    }
    request
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use tower::ServiceExt;

    /// What the site in `folder` answers at `path`: its status, and its words.
    async fn answer(folder: &Path, path: &str) -> (u16, String) {
        let request = Request::builder().uri(path).body(Body::empty()).unwrap();
        let answer = website(folder).oneshot(request).await.unwrap();
        let status = answer.status().as_u16();
        let body = axum::body::to_bytes(answer.into_body(), 4096).await.unwrap();
        (status, String::from_utf8_lossy(&body).into_owned())
    }

    /// A PAGE OPENS BY ITS NAME, as it does behind nginx (BUG-684).
    ///
    /// Seen red 2026-12-22 without the `map_request` layer: `/library` answered the front page.
    #[tokio::test]
    async fn a_page_opens_by_its_name() {
        let dir = std::env::temp_dir().join(format!("hos_website_{}", std::process::id()));
        let site = dir.join("client");
        for (file, words) in [
            ("index.html", "front"), ("library.html", "library"), ("home.html", "home page"), ("home/index.html", "home folder"),
            ("chat/index.html", "chat"), ("chat/read.html", "reading"), ("shared/a.js", "script"), ("../secret.html", "secret"),
        ] {
            let at = site.join(file);
            std::fs::create_dir_all(site.join(file.rsplit_once('/').map_or("", |(folder, _)| folder))).unwrap();
            std::fs::write(at, words).unwrap();
        }
        for (path, words) in [
            ("/", "front"), ("/library", "library"), ("/library?doc=accord", "library"), ("/library.html", "library"), ("/chat/read", "reading"),
            ("/home", "home page"), ("/chat/", "chat"), ("/shared/a.js", "script"), ("/no-such-page", "front"),
        ] {
            assert_eq!(answer(&site, path).await, (200, words.to_string()), "{path}");
        }
        assert_eq!(answer(&site, "/chat").await.0, 307, "a folder's own page is at its name with a slash");
        for path in ["/../secret", "/%2e%2e/secret", "//../secret", "/chat/../../secret"] {
            assert!(!answer(&site, path).await.1.contains("secret"), "{path} stays inside the folder");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
