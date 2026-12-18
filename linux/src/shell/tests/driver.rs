use super::{screen::Screen, *};
use serde_json::{Value, json};
use std::io;
use std::sync::mpsc;

struct Driver {
    shell: Rc<Shell>,
    window: ApplicationWindow,
    screen: Screen,
}

impl Driver {
    fn handle(&self, op: &Value) -> Value {
        let shell = &self.shell;
        let view = shell
            .ui
            .pages
            .visible_child()
            .unwrap()
            .downcast::<WebView>()
            .unwrap();
        match op["op"].as_str().unwrap() {
            "open" => {
                shell.ui.entry.set_text(op["url"].as_str().unwrap());
                shell.ui.entry.emit_activate();
            }
            "action" => self
                .window
                .lookup_action(op["name"].as_str().unwrap())
                .unwrap()
                .activate(None),
            "state" => {
                let model = shell.model.borrow();
                let tab = model.active().unwrap();
                let load = match tab.load() {
                    Load::Idle => "idle",
                    Load::Loading(_) => "loading",
                    Load::Finished => "finished",
                    Load::Failed(_) => "failed",
                    Load::Stopped => "stopped",
                };
                return json!({"title":tab.title(), "uri":tab.location(), "address":shell.ui.entry.text().as_str(),
                    "tabs":model.tabs().len(), "load":load, "notice":shell.ui.message.is_visible(),
                    "back":shell.ui.back.is_sensitive(),"forward":shell.ui.forward.is_sensitive(),
                    "busy":shell.ui.reload.icon_name().as_deref()==Some("process-stop-symbolic")});
            }
            "js" => {
                let code = format!("JSON.stringify(({}))", op["code"].as_str().unwrap());
                return serde_json::from_str(&script(&view, &code)).unwrap();
            }
            "pixels" | "pointer" => return self.screen.sample(&view, &self.window, op),
            "green" => return json!(self.screen.green(&view, &self.window)),
            "crash" => view.terminate_web_process(),
            "memory" => {
                let status = std::fs::read_to_string("/proc/self/status").unwrap();
                let rss = status
                    .lines()
                    .find(|line| line.starts_with("VmRSS:"))
                    .unwrap();
                return json!(
                    rss.split_whitespace()
                        .nth(1)
                        .unwrap()
                        .parse::<u64>()
                        .unwrap()
                );
            }
            _ => panic!("unknown command"),
        }
        Value::Null
    }
}

pub(super) fn serve() {
    gtk::init().unwrap();
    let app = gtk::Application::builder()
        .application_id("org.thewebbrowser.Acceptance")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(None::<&gio::Cancellable>).unwrap();
    let (window, shell) = Shell::build(&app);
    shell.open(Some(HOME), None);
    window.present();
    loaded(&shell, "New tab");
    let driver = Driver {
        window,
        shell,
        screen: Screen::new(),
    };
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in io::stdin().lock().lines() {
            if tx.send(line.unwrap()).is_err() {
                break;
            }
        }
    });
    let context = glib::MainContext::default();
    println!("\nTWB:{}", json!({"ready":"linux"}));
    loop {
        for _ in 0..32 {
            if !context.iteration(false) {
                break;
            }
        }
        match rx.recv_timeout(Duration::from_millis(2)) {
            Ok(line) => {
                let op: Value = serde_json::from_str(&line).unwrap();
                if op["op"] == "quit" {
                    break;
                }
                println!("TWB:{}", driver.handle(&op));
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => (),
        }
    }
    driver.window.close();
    drop(driver);
    let deadline = Instant::now() + Duration::from_millis(150);
    while Instant::now() < deadline {
        context.iteration(false);
        std::thread::sleep(Duration::from_millis(1));
    }
}
