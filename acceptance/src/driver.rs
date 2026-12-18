use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};
use tempfile::TempDir;

pub const NATIVE: &str = "shell::tests::native_browser";

pub fn linux_binary() -> PathBuf {
    let output = Command::new("cargo")
        .args([
            "test",
            "--locked",
            "-p",
            "thewebbrowser",
            "--no-run",
            "--message-format=json",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .find_map(|line| {
            let item = serde_json::from_str::<Value>(line).ok()?;
            if item["target"]["name"] == "thewebbrowser" && item["profile"]["test"] == true {
                item["executable"].as_str().map(PathBuf::from)
            } else {
                None
            }
        })
        .expect("missing native test executable")
}

pub fn pause(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

pub fn until(ms: u64, mut check: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + Duration::from_millis(ms);
    loop {
        if check() {
            return true;
        }
        if Instant::now() >= end {
            return false;
        }
        pause(20);
    }
}

#[derive(Clone)]
pub struct Adapter {
    pub platform: String,
    pub binary: PathBuf,
}

struct Process {
    child: Child,
    output: Receiver<Value>,
}

impl Process {
    fn launch(adapter: &Adapter, dir: &Path) -> Self {
        let mut command = Command::new(&adapter.binary);
        if adapter.platform == "linux" {
            command
                .args(["--ignored", "--exact", NATIVE, "--nocapture"])
                .env("TWB_DRIVER", "isolated-xvfb")
                .env("GDK_BACKEND", "x11")
                .env("GDK_SCALE", "1")
                .env("GDK_DPI_SCALE", "1");
        }
        for (key, path) in [
            ("XDG_DATA_HOME", "data"),
            ("XDG_CACHE_HOME", "cache"),
            ("XDG_CONFIG_HOME", "config"),
        ] {
            command.env(key, dir.join(path));
        }
        let mut child = command
            .env("TWB_PROFILE", dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let out = child.stdout.take().unwrap();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if let Some(json) = line.strip_prefix("TWB:")
                    && tx
                        .send(serde_json::from_str(json).expect("malformed driver reply"))
                        .is_err()
                {
                    break;
                }
            }
        });
        let process = Self { child, output: rx };
        assert_eq!(process.read()["ready"], adapter.platform);
        process
    }

    fn read(&self) -> Value {
        self.output
            .recv_timeout(Duration::from_secs(15))
            .expect("browser disconnected or driver timed out")
    }

    fn stop(&mut self) {
        writeln!(self.child.stdin.take().unwrap(), "{}", json!({"op":"quit"})).unwrap();
        let mut status = None;
        assert!(
            until(15000, || {
                status = self.child.try_wait().unwrap();
                status.is_some()
            }),
            "shutdown timed out"
        );
        assert!(status.unwrap().success(), "driver exited abnormally");
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub struct Browser {
    process: Process,
    profile: TempDir,
    adapter: Adapter,
}

impl Browser {
    pub fn start(adapter: &Adapter) -> Self {
        let profile = tempfile::tempdir().unwrap();
        let process = Process::launch(adapter, profile.path());
        Self {
            process,
            profile,
            adapter: adapter.clone(),
        }
    }

    pub fn stop(&mut self) {
        self.process.stop();
    }

    pub fn restart(&mut self) {
        self.stop();
        self.process = Process::launch(&self.adapter, self.profile.path());
    }

    pub fn call(&mut self, op: Value) -> Value {
        writeln!(self.process.child.stdin.as_mut().unwrap(), "{op}").unwrap();
        self.process.read()
    }

    pub fn state(&mut self) -> Value {
        self.call(json!({"op":"state"}))
    }
    pub fn action(&mut self, name: &str) {
        self.call(json!({"op":"action","name":name}));
    }
    pub fn open(&mut self, url: &str) {
        self.call(json!({"op":"open","url":url}));
    }
    pub fn js(&mut self, code: &str) -> Value {
        self.call(json!({"op":"js","code":code}))
    }
    pub fn green(&mut self) -> bool {
        self.call(json!({"op":"green"})).as_bool().unwrap()
    }
    pub fn pointer(&mut self, event: &str, x: i32, y: i32) {
        self.call(json!({"op":"pointer","mouse":event,"x":x,"y":y}));
    }
    pub fn pixels(&mut self, x: i32, y: i32, w: u32, h: u32) -> Vec<[u8; 3]> {
        let result: Vec<[u8; 3]> = serde_json::from_value(
            self.call(json!({"op":"pixels","x":x,"y":y,"width":w,"height":h})),
        )
        .unwrap();
        assert_eq!(result.len(), (w * h) as usize);
        result
    }
    pub fn pixel(&mut self, x: i32, y: i32) -> [u8; 3] {
        self.pixels(x, y, 1, 1)[0]
    }
    pub fn wait_title(&mut self, title: &str, ms: u64) -> bool {
        until(ms, || {
            let s = self.state();
            s["title"] == title && s["load"] == "finished"
        })
    }
    pub fn visit(&mut self, url: &str, title: &str) {
        self.open(url);
        assert!(
            self.wait_title(title, 8000),
            "fixture {title} did not load: {}",
            self.state()
        );
    }
}
