use gtk::{gio, glib};
use webkit6::WebContext;

fn resource(uri: &str) -> Option<(&'static [u8], &'static str)> {
    let path = uri.split(['?', '#']).next()?;
    Some(match path {
        browser_core::HOME => (include_bytes!("../assets/start.html"), "text/html"),
        "browser://start/landscape.svg" => {
            (include_bytes!("../assets/landscape.svg"), "image/svg+xml")
        }
        browser_core::FIXTURES | "browser://fixtures/index.html" => {
            (include_bytes!("../../fixtures/index.html"), "text/html")
        }
        "browser://fixtures/style.css" => (include_bytes!("../../fixtures/style.css"), "text/css"),
        "browser://fixtures/scenarios.js" => (
            include_bytes!("../../fixtures/scenarios.js"),
            "text/javascript",
        ),
        "browser://fixtures/offline.html" => {
            (include_bytes!("../../fixtures/offline.html"), "text/html")
        }
        "browser://fixtures/sunrise.svg" => (
            include_bytes!("../../fixtures/sunrise.svg"),
            "image/svg+xml",
        ),
        _ => return None,
    })
}

pub fn context() -> WebContext {
    let context = WebContext::new();
    context.register_uri_scheme("browser", |request| {
        if let Some((bytes, mime)) = request.uri().as_deref().and_then(resource) {
            let stream = gio::MemoryInputStream::from_bytes(&glib::Bytes::from_static(bytes));
            request.finish(&stream, bytes.len() as i64, Some(mime));
        } else {
            request.finish_error(&mut glib::Error::new(
                gio::IOErrorEnum::NotFound,
                "Unknown built-in page",
            ));
        }
    });
    context
}
