use super::*;
use serde_json::Value;

const TITLE: &str = "Rendered sample";
const FINGERPRINT: &str = "[document.querySelector('#stamp')?.textContent,document.querySelector('article')?.textContent,document.querySelector('article')?.offsetHeight,document.images[0]?.naturalWidth]";

fn save(b: &mut Browser, s: &Site, path: &str) -> Value {
    b.visit(&s.url(path), TITLE);
    let snapshot = b.js(FINGERPRINT);
    assert!(snapshot[0].as_str().unwrap().len() > 8 && snapshot[2] == 73 && snapshot[3] == 80);
    pause(200);
    b.action("home");
    assert!(b.wait_title("New tab", 5000));
    snapshot
}

fn reopen(b: &mut Browser, s: &Site, path: &str, expected: &Value) -> Check {
    let before = s.total();
    let start = Instant::now();
    b.open(&s.url(path));
    let completed = until(1500, || {
        let state = b.state();
        state["load"] == "failed" || (state["title"] == TITLE && state["load"] == "finished")
    });
    let state = b.state();
    require!(
        completed && state["title"] == TITLE && state["load"] == "finished",
        "no rendered copy available ({})",
        state["load"]
    );
    let actual = b.js(FINGERPRINT);
    require!(
        actual == *expected,
        "rendered fingerprint changed: {expected} -> {actual}"
    );
    require!(
        start.elapsed().as_millis() <= 1500,
        "snapshot took {:?}",
        start.elapsed()
    );
    pause(100);
    require!(
        s.total() == before,
        "reopening made {} request(s)",
        s.total() - before
    );
    Ok(())
}

pub fn offline_render(b: &mut Browser, s: &Site) -> Check {
    let saved = save(b, s, "/article");
    s.offline(true);
    reopen(b, s, "/article", &saved)
}

pub fn offline_restart(b: &mut Browser, s: &Site) -> Check {
    let saved = save(b, s, "/article");
    s.offline(true);
    b.restart();
    reopen(b, s, "/article", &saved)
}

pub fn query_isolation(b: &mut Browser, s: &Site) -> Check {
    let first = save(b, s, "/article?id=1");
    let second = save(b, s, "/article?id=2");
    assert_ne!(first[1], second[1]);
    s.offline(true);
    reopen(b, s, "/article?id=1", &first)?;
    b.action("home");
    assert!(b.wait_title("New tab", 4000));
    reopen(b, s, "/article?id=2", &second)
}

pub fn warm_reopen(b: &mut Browser, s: &Site) -> Check {
    let saved = save(b, s, "/article");
    reopen(b, s, "/article", &saved)
}

pub fn no_store_privacy(b: &mut Browser, s: &Site) -> Check {
    save(b, s, "/private");
    s.offline(true);
    b.restart();
    b.open(&s.url("/private"));
    require!(
        until(4000, || b.state()["load"] == "failed") && b.state()["notice"] == true,
        "private no-store content available after restart or no error"
    );
    Ok(())
}

pub fn expired_refresh(b: &mut Browser, s: &Site) -> Check {
    let saved = save(b, s, "/expires");
    pause(1300);
    b.visit(&s.url("/expires"), TITLE);
    require!(
        s.hits("/expires") >= 2 && b.js(FINGERPRINT)[0] != saved[0],
        "expired entry did not revalidate"
    );
    Ok(())
}
