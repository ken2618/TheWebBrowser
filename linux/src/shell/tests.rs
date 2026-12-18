mod driver;
mod screen;
use super::*;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

fn wait_for(description: &str, mut ready: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(12);
    let context = glib::MainContext::default();
    while !ready() {
        assert!(
            Instant::now() < deadline,
            "Timed out waiting for {description}"
        );
        context.iteration(false);
        std::thread::sleep(Duration::from_millis(3));
    }
}

fn script(view: &WebView, js: &str) -> String {
    glib::MainContext::default()
        .block_on(view.evaluate_javascript_future(js, None, None))
        .expect("JavaScript evaluation failed")
        .to_str()
        .into()
}

fn loaded(shell: &Shell, title: &str) {
    wait_for(title, || {
        shell
            .model
            .borrow()
            .active()
            .is_some_and(|tab| tab.title() == title && tab.load() == &Load::Finished)
    });
}

fn server() -> String {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let uri = format!("http://{}/", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        let (mut connection, _) = listener.accept().unwrap();
        let mut request = BufReader::new(&connection);
        let mut line = String::new();
        while request.read_line(&mut line).unwrap() != 0 && line != "\r\n" {
            line.clear();
        }
        let html = "<title>Loopback</title><script>document.title+=' OK'</script>";
        write!(connection, "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{html}", html.len()).unwrap();
    });
    uri
}

#[test]
#[ignore = "requires a graphical Linux session with WebKitGTK"]
fn native_browser() {
    if std::env::var("TWB_DRIVER").as_deref() == Ok("isolated-xvfb") {
        return driver::serve();
    }
    gtk::init().unwrap();
    let app = gtk::Application::builder()
        .application_id("org.thewebbrowser.Test")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(None::<&gio::Cancellable>).unwrap();
    validate_fixture(&app);
    let (window, shell) = Shell::build(&app);
    let view = shell.open(Some(HOME), None);
    window.present();
    loaded(&shell, "New tab");
    assert_eq!(
        script(&view, "document.querySelectorAll('nav a').length"),
        "4"
    );
    shell.ui.fixtures.emit_clicked();
    loaded(&shell, "Layout tests");
    assert_eq!(shell.ui.entry.text(), FIXTURES);
    assert!(shell.ui.back.is_sensitive());
    script(&view, "document.querySelector('header a').click()");
    loaded(&shell, "Offline sample");
    assert_eq!(
        script(
            &view,
            "document.images[0].naturalWidth > 0 && document.querySelector('#rendered').textContent.startsWith('Rendered at')"
        ),
        "true"
    );
    assert_eq!(
        script(
            &view,
            "document.querySelector('#add').click(); document.querySelector('#count').value"
        ),
        "1 sighting"
    );
    shell.ui.back.emit_clicked();
    loaded(&shell, "Layout tests");
    assert!(shell.ui.forward.is_sensitive());
    shell.ui.forward.emit_clicked();
    loaded(&shell, "Offline sample");
    shell.ui.add.emit_clicked();
    loaded(&shell, "New tab");
    assert_eq!(shell.model.borrow().tabs().len(), 2);
    assert_eq!(shell.ui.entry.text(), "");
    assert!(!shell.ui.back.is_sensitive());
    let stalled = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let pending = format!("http://{}/", stalled.local_addr().unwrap());
    shell.ui.entry.set_text(&pending);
    shell.ui.entry.emit_activate();
    wait_for("in-progress navigation", || {
        shell.model.borrow().active().unwrap().loading()
    });
    shell.ui.reload.emit_clicked();
    wait_for("cancellation", || {
        shell.model.borrow().active().unwrap().load() == &Load::Stopped
    });
    drop(stalled);
    let url = server();
    shell.ui.entry.set_text(&url);
    shell.ui.entry.emit_activate();
    loaded(&shell, "Loopback OK");
    assert_eq!(shell.ui.entry.text(), url);
    shell.cycle(-1);
    assert!(shell.ui.entry.text().ends_with("offline.html"));
    shell.cycle(1);
    window.lookup_action("close").unwrap().activate(None);
    assert_eq!(shell.model.borrow().tabs().len(), 1);
    assert_eq!(
        script(&view, "document.querySelector('#count').value"),
        "1 sighting"
    );
    shell.ui.reload.emit_clicked();
    wait_for("reload", || !view.is_loading());
    loaded(&shell, "Offline sample");
    assert_eq!(
        script(&view, "document.querySelector('#count').value"),
        "0 sightings"
    );
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures/index.html");
    shell.ui.entry.set_text(path);
    shell.ui.entry.emit_activate();
    loaded(&shell, "Layout tests");
    assert!(shell.ui.entry.text().starts_with("file:///"));
    shell.ui.entry.set_text("browser://fixtures/missing");
    shell.ui.entry.emit_activate();
    wait_for("a visible failure", || shell.ui.message.is_visible());
    assert!(matches!(
        shell.model.borrow().active().unwrap().load(),
        Load::Failed(_)
    ));
    shell.ui.home.emit_clicked();
    loaded(&shell, "New tab");
    assert!(!shell.ui.message.is_visible());
    window.lookup_action("close").unwrap().activate(None);
    assert!(shell.model.borrow().active().is_none());
}

fn validate_fixture(app: &gtk::Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .default_width(960)
        .default_height(760)
        .build();
    let view = WebView::builder()
        .network_session(&NetworkSession::new_ephemeral())
        .build();
    window.set_child(Some(&view));
    window.present();
    let file = gio::File::for_path(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../fixtures/index.html"
    ));
    view.load_uri(&file.uri());
    wait_for("unmodified WebKit fixture", || {
        !view.is_loading() && view.title().as_deref() == Some("Layout tests")
    });
    assert_eq!(
        script(&view, "document.querySelector('.ad-slot').offsetHeight"),
        "88"
    );
    wait_for("unprotected layout shift", || {
        script(&view, "Number(document.body.dataset.shift)>0") == "true"
    });
    assert_eq!(
        script(
            &view,
            "const t=document.querySelector('#target');const start=t.getBoundingClientRect().x;t.dispatchEvent(new Event('pointerenter'));t.getBoundingClientRect().x>start"
        ),
        "true"
    );
    window.close();
}
