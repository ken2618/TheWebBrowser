mod chrome;
mod pages;
mod renderer;
mod shell;

use browser_core::{HOME, address};
use gtk::{gio, glib, prelude::*};

fn main() -> glib::ExitCode {
    let mut urls = Vec::new();
    for argument in std::env::args().skip(1) {
        let path = std::path::Path::new(&argument);
        let input = if path.is_file() {
            path.canonicalize()
                .ok()
                .and_then(|p| p.into_os_string().into_string().ok())
                .unwrap_or(argument)
        } else {
            argument
        };
        match address(&input) {
            Ok(uri) => urls.push(uri),
            Err(error) => {
                eprintln!("{error}");
                return glib::ExitCode::FAILURE;
            }
        }
    }
    if urls.is_empty() {
        urls.push(HOME.to_owned());
    }
    let app = gtk::Application::builder()
        .application_id("org.thewebbrowser.Browser")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_activate(move |app| {
        let (window, browser) = shell::Shell::build(app);
        for uri in &urls {
            browser.open(Some(uri), None);
        }
        window.present();
        if urls.last().is_some_and(|url| url == HOME) {
            browser.focus_address();
        }
    });
    app.run_with_args::<&str>(&[])
}
