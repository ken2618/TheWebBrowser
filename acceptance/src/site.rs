use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::thread::{self, JoinHandle};
use std::time::Duration;

#[derive(Default)]
struct Network {
    paths: Mutex<Vec<String>>,
    offline: AtomicBool,
    stop: AtomicBool,
    held: AtomicBool,
}

pub struct Site {
    pub base: String,
    network: Arc<Network>,
    worker: Option<JoinHandle<()>>,
}

impl Site {
    pub fn new() -> Self {
        let socket = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let base = format!("http://{}", socket.local_addr().unwrap());
        let network = Arc::new(Network::default());
        let state = network.clone();
        socket.set_nonblocking(true).unwrap();
        let worker = thread::spawn(move || {
            let mut handlers = Vec::new();
            while !state.stop.load(Ordering::SeqCst) {
                match socket.accept() {
                    Ok((stream, _)) => {
                        let shared = state.clone();
                        handlers.push(thread::spawn(move || serve(stream, shared)));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(4))
                    }
                    Err(e) => panic!("accept failed: {e}"),
                }
            }
            for task in handlers {
                task.join().unwrap();
            }
        });
        Self {
            base,
            network,
            worker: Some(worker),
        }
    }
    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }
    pub fn offline(&self, value: bool) {
        self.network.offline.store(value, Ordering::SeqCst);
    }
    pub fn hold(&self, value: bool) {
        self.network.held.store(value, Ordering::SeqCst);
    }
    pub fn hits(&self, path: &str) -> usize {
        self.network
            .paths
            .lock()
            .unwrap()
            .iter()
            .filter(|p| p.as_str() == path)
            .count()
    }
    pub fn total(&self) -> usize {
        self.network.paths.lock().unwrap().len()
    }
}

impl Drop for Site {
    fn drop(&mut self) {
        self.network.stop.store(true, Ordering::SeqCst);
        if self.worker.take().unwrap().join().is_err() && !thread::panicking() {
            panic!("fixture server stopped unexpectedly");
        }
    }
}

fn serve(mut stream: TcpStream, state: Arc<Network>) {
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let mut reader = BufReader::new(&stream);
    let mut request = String::new();
    if reader.read_line(&mut request).is_err() {
        return;
    }
    let Some(path) = request.split_whitespace().nth(1) else {
        return;
    };
    for line in reader.lines().take(64) {
        if !matches!(line,Ok(s) if !s.is_empty()) {
            break;
        }
    }
    state.paths.lock().unwrap().push(path.into());
    let resource = path.split('?').next().unwrap();
    if matches!(resource, "/hold" | "/hold.js") {
        while state.held.load(Ordering::SeqCst) && !state.stop.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(5));
        }
    }
    if state.offline.load(Ordering::SeqCst) {
        return;
    }
    let (status, mime, body) = match resource {
        "/redirect" => ("302 Found\r\nLocation: /ok", "text/plain", ""),
        "/ok" | "/hold" => (
            "200 OK",
            "text/html",
            "<title>Online</title><button id='ok'>Ready</button>",
        ),
        "/waiting" => (
            "200 OK",
            "text/html",
            "<title>Pending</title><script src='/hold.js'></script>",
        ),
        "/hold.js" => ("200 OK", "text/javascript", "document.title='Released'"),
        "/light" => (
            "200 OK",
            "text/html",
            include_str!("../fixtures/light.html"),
        ),
        "/frame" => (
            "200 OK",
            "text/html",
            "<body style='background:white'>Frame</body>",
        ),
        "/ads" => ("200 OK", "text/html", include_str!("../fixtures/ads.html")),
        "/ads/banner.js" => ("200 OK", "text/javascript", "window.adRan=true"),
        "/editorial.js" => ("200 OK", "text/javascript", "window.articleRan=true"),
        "/targets" => (
            "200 OK",
            "text/html",
            include_str!("../fixtures/targets.html"),
        ),
        "/article" | "/private" | "/expires" => (
            "200 OK",
            "text/html",
            include_str!("../fixtures/snapshot.html"),
        ),
        "/article.css" => ("200 OK", "text/css", "article{height:73px}"),
        "/color.svg" => (
            "200 OK",
            "image/svg+xml",
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="80"><rect width="80" height="80" fill="#ed4837"/></svg>"##,
        ),
        "/error" => (
            "503 Service Unavailable",
            "text/html",
            "<title>Unavailable</title>Maintenance",
        ),
        _ => ("404 Not Found", "text/plain", "missing"),
    };
    let cache = match resource {
        "/private" => "private, no-store",
        "/expires" => "max-age=1, must-revalidate",
        "/article" | "/color.svg" | "/article.css" => "public, max-age=3600",
        _ => "no-store",
    };
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {mime}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: {cache}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
}

#[test]
fn server_records_interruptions_and_recovery() {
    use std::io::Read;
    let server = Site::new();
    let get = || {
        let mut stream = TcpStream::connect(server.base.strip_prefix("http://").unwrap()).unwrap();
        stream.write_all(b"GET /ok HTTP/1.0\r\n\r\n").unwrap();
        let mut body = String::new();
        stream.read_to_string(&mut body).unwrap();
        body
    };
    assert!(get().contains("Online"));
    server.offline(true);
    assert!(get().is_empty());
    server.offline(false);
    assert!(get().contains("Online"));
    assert_eq!(server.hits("/ok"), 3);
}
