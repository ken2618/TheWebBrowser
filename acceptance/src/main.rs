mod cases;
mod driver;
mod report;
mod site;

use cases::CASES;
use driver::{Adapter, Browser, NATIVE, linux_binary};
use serde_json::json;
use site::Site;
use std::{
    env, fs,
    path::Path,
    process::{Command, ExitCode},
    time::Instant,
};

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    let dir = Path::new("target/acceptance");
    let revision = report::revision();
    if args == ["--verify"] {
        return if report::verify(dir, &revision) {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    let mut through = 1;
    let mut strict = false;
    let mut external = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--strict" => strict = true,
            "--through" => {
                through = iter
                    .next()
                    .expect("phase required")
                    .parse::<u8>()
                    .expect("numeric phase")
            }
            "--adapter" => {
                let name = iter.next().expect("platform required");
                assert!(
                    name != "linux" && report::PLATFORMS.contains(&name.as_str()),
                    "unknown adapter"
                );
                external = Some(Adapter {
                    platform: name.clone(),
                    binary: iter.next().expect("driver required").into(),
                });
            }
            _ => {
                panic!("expected --through N, --strict, --verify or --adapter PLATFORM EXECUTABLE")
            }
        }
    }
    assert!((1..=8).contains(&through));
    if strict {
        through = 8;
    }
    let platform = external
        .as_ref()
        .map_or("linux", |a| a.platform.as_str())
        .to_owned();
    fs::create_dir_all(dir).unwrap();
    let file = dir.join(format!("{platform}.json"));
    fs::write(&file, b"{}").unwrap();
    if platform == "linux" && env::var_os("TWB_XVFB_RUN").is_none() {
        let result = Command::new("xvfb-run")
            .args([
                "-a",
                "-s",
                "-screen 0 1280x960x24",
                "dbus-run-session",
                "--",
            ])
            .arg(env::current_exe().unwrap())
            .args(args)
            .env("TWB_XVFB_RUN", "1")
            .env("GDK_BACKEND", "x11")
            .env("GSK_RENDERER", "cairo")
            .env("WEBKIT_DISABLE_DMABUF_RENDERER", "1")
            .env("GTK_A11Y", "none")
            .status()
            .expect("install Xvfb and dbus-run-session");
        return if result.success() {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    let mut prerequisites = Command::new("cargo");
    prerequisites.args(["test", "--locked"]);
    if external.is_some() {
        prerequisites.args(["-p", "browser-core", "-p", "browser-acceptance"]);
    } else {
        prerequisites.arg("--workspace");
    }
    assert!(
        prerequisites.status().unwrap().success(),
        "prerequisite regressions"
    );
    let adapter = external.unwrap_or_else(|| {
        let binary = linux_binary();
        let native = Command::new(&binary)
            .args(["--ignored", "--exact", NATIVE])
            .env_remove("TWB_DRIVER")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&native.stdout);
        assert!(
            native.status.success() && stdout.contains("1 passed;"),
            "smoke test failed or missing: {stdout} {}",
            String::from_utf8_lossy(&native.stderr)
        );
        Adapter {
            platform: platform.clone(),
            binary,
        }
    });
    let mut rows = Vec::new();
    let mut failures = 0;
    let mut pending = 0;
    for case in CASES {
        let start = Instant::now();
        let result = std::panic::catch_unwind(|| {
            let site = Site::new();
            let mut browser = Browser::start(&adapter);
            let check = (case.check)(&mut browser, &site);
            browser.stop();
            check
        });
        let mut row = report::outcome(case, through, result);
        row["ms"] = json!(start.elapsed().as_millis());
        let status = row["status"].as_str().unwrap();
        match status {
            "pass" => (),
            "pending" => pending += 1,
            _ => failures += 1,
        }
        println!(
            "P{} {:7} {}  {}",
            case.phase,
            status,
            case.name,
            row["detail"].as_str().unwrap()
        );
        rows.push(row);
    }
    let passed = rows.len() - pending - failures;
    println!("{platform}: {passed} passed, {pending} pending, {failures} failed or errored");
    let report = json!({"platform":platform,"revision":revision,"through":through,"prerequisites":"pass","cases":rows});
    fs::write(file, serde_json::to_vec_pretty(&report).unwrap()).unwrap();
    let complete = report::verify(dir, &revision);
    println!(
        "Full acceptance: {}",
        if complete { "PASS" } else { "INCOMPLETE" }
    );
    if failures > 0 || (strict && !complete) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
