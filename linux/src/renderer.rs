use browser_core::{Command, Event};
use std::rc::Rc;
use webkit6::{LoadEvent, NetworkError, WebView, prelude::WebViewExt};

pub fn run(view: &WebView, command: Command) {
    match command {
        Command::Navigate(uri) => view.load_uri(&uri),
        Command::Back => view.go_back(),
        Command::Forward => view.go_forward(),
        Command::Reload => view.reload(),
        Command::Stop => view.stop_loading(),
    }
}

fn history(view: &WebView) -> Event {
    Event::History {
        back: view.can_go_back(),
        forward: view.can_go_forward(),
    }
}

pub fn observe(view: &WebView, callback: impl Fn(Event) + 'static) {
    let send = Rc::new(callback);
    let notify = send.clone();
    view.connect_load_changed(move |view, state| {
        match state {
            LoadEvent::Started => notify(Event::Started),
            LoadEvent::Finished => notify(Event::Finished),
            _ => (),
        }
        notify(history(view));
    });
    let notify = send.clone();
    view.connect_uri_notify(move |view| {
        if let Some(uri) = view.uri() {
            notify(Event::Location(uri.into()));
        }
        notify(history(view));
    });
    let notify = send.clone();
    view.connect_title_notify(move |view| {
        notify(Event::Title(view.title().unwrap_or_default().into()));
    });
    let notify = send.clone();
    view.connect_estimated_load_progress_notify(move |view| {
        notify(Event::Progress(
            (view.estimated_load_progress() * 100.0) as u8,
        ));
    });
    let notify = send.clone();
    view.connect_load_failed(move |_, _, _, error| {
        if error.matches(NetworkError::Cancelled) {
            notify(Event::Stopped);
        } else {
            notify(Event::Failed(format!(
                "Could not load this page. {}",
                error.message()
            )));
        }
        true
    });
    view.connect_web_process_terminated(move |_, _| {
        send(Event::Failed(
            "The web process stopped. Reload to try again.".into(),
        ));
    });
}
