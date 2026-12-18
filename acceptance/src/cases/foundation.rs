use super::*;

pub fn redirect_history(b: &mut Browser, s: &Site) -> Check {
    b.visit(&s.url("/redirect"), "Online");
    let state = b.state();
    require!(
        state["address"] == s.url("/ok") && state["back"] == true && s.hits("/redirect") == 1,
        "redirect left wrong history or address: {state}"
    );
    b.action("back");
    require!(
        b.wait_title("New tab", 4000) && b.state()["forward"] == true,
        "back did not restore home"
    );
    b.action("forward");
    require!(
        b.wait_title("Online", 4000) && b.state()["address"] == s.url("/ok"),
        "forward lost destination"
    );
    Ok(())
}

fn block(b: &mut Browser, s: &Site) {
    s.hold(true);
    b.open(&s.url("/hold"));
    assert!(until(3000, || s.hits("/hold") > 0
        && b.state()["load"] == "loading"));
}

pub fn cancel_and_recover(b: &mut Browser, s: &Site) -> Check {
    block(b, s);
    require!(b.state()["busy"] == true, "missing stop control");
    b.action("refresh");
    require!(
        until(3000, || b.state()["load"] == "stopped"),
        "stop failed"
    );
    s.hold(false);
    b.visit(&s.url("/ok"), "Online");
    let state = b.state();
    require!(
        state["busy"] == false && state["notice"] == false,
        "stale load UI {state}"
    );
    Ok(())
}

pub fn background_completion(b: &mut Browser, s: &Site) -> Check {
    block(b, s);
    b.action("new");
    assert!(b.wait_title("New tab", 4000));
    s.hold(false);
    pause(300);
    let active = b.state();
    require!(
        active["address"] == "" && active["tabs"] == 2 && active["busy"] == false,
        "background navigation leaked {active}"
    );
    b.action("previous");
    require!(
        b.wait_title("Online", 4000) && b.state()["address"] == s.url("/hold"),
        "background state lost"
    );
    Ok(())
}

pub fn connection_interruption(b: &mut Browser, s: &Site) -> Check {
    block(b, s);
    s.offline(true);
    s.hold(false);
    require!(
        until(5000, || b.state()["load"] == "failed") && b.state()["notice"] == true,
        "connection loss did not produce a visible error"
    );
    s.offline(false);
    b.visit(&s.url("/ok"), "Online");
    require!(b.state()["notice"] == false, "error survived recovery");
    Ok(())
}

pub fn invalid_address(b: &mut Browser, s: &Site) -> Check {
    b.visit(&s.url("/ok"), "Online");
    for input in [
        "bad address",
        "javascript:void(0)",
        "file://remote/share",
        "https://user@example.org/",
    ] {
        b.open(input);
        let state = b.state();
        require!(
            state["notice"] == true && state["uri"] == s.url("/ok"),
            "invalid input changed the page: {state}"
        );
        b.action("stop");
        require!(
            b.state()["address"] == s.url("/ok"),
            "Escape did not restore the URL"
        );
    }
    Ok(())
}

pub fn renderer_recovery(b: &mut Browser, s: &Site) -> Check {
    b.visit(&s.url("/ok"), "Online");
    b.call(json!({"op":"crash"}));
    require!(
        until(5000, || b.state()["load"] == "failed") && b.state()["notice"] == true,
        "renderer termination not reported"
    );
    b.action("reload");
    require!(
        b.wait_title("Online", 5000) && b.state()["notice"] == false,
        "renderer failed to recover"
    );
    Ok(())
}

pub fn tab_resources(b: &mut Browser, s: &Site) -> Check {
    b.visit(&s.url("/ok"), "Online");
    let before = b.call(json!({"op":"memory"})).as_u64().unwrap();
    for _ in 0..12 {
        b.action("new");
        require!(b.wait_title("New tab", 5000), "tab failed to load");
        b.action("close");
        require!(
            b.state()["tabs"] == 1 && b.state()["title"] == "Online",
            "tab leaked or lost focus"
        );
    }
    pause(200);
    let after = b.call(json!({"op":"memory"})).as_u64().unwrap();
    require!(
        before > 0 && after > 0 && after < before + 96 * 1024,
        "shell RSS grew from {before} to {after} KiB"
    );
    Ok(())
}

pub fn local_latency(b: &mut Browser, s: &Site) -> Check {
    let start = Instant::now();
    for i in 0..6 {
        let path = format!("/ok?visit={i}");
        b.open(&s.url(&path));
        require!(
            until(3000, || s.hits(&path) > 0
                && b.state()["load"] == "finished"
                && b.state()["address"] == s.url(&path)),
            "local load stalled"
        );
    }
    require!(
        start.elapsed().as_secs() < 10,
        "six requests took {:?}",
        start.elapsed()
    );
    Ok(())
}

pub fn profile_isolation(b: &mut Browser, s: &Site) -> Check {
    b.visit(&s.url("/ok"), "Online");
    assert_eq!(
        b.js("(localStorage.setItem('fixture','one'), localStorage.fixture)"),
        "one"
    );
    let other = Site::new();
    b.visit(&other.url("/article"), "Rendered sample");
    require!(
        b.js("localStorage.getItem('fixture')").is_null(),
        "storage leaked between loopback origins"
    );
    b.visit(&s.url("/ok"), "Online");
    require!(
        b.js("localStorage.getItem('fixture')") == "one",
        "original origin lost its data"
    );
    Ok(())
}

pub fn wrapper_lifecycle(b: &mut Browser, s: &Site) -> Check {
    let start = b.state();
    require!(
        start["tabs"] == 1 && start["busy"] == false && start["back"] == false,
        "unexpected initial state {start}"
    );
    b.visit(&s.url("/ok"), "Online");
    b.action("new");
    require!(
        b.wait_title("New tab", 4000) && b.state()["tabs"] == 2,
        "new tab did not become active"
    );
    b.action("next");
    require!(b.state()["title"] == "Online", "tab cycling lost content");
    b.action("close");
    require!(
        b.state()["tabs"] == 1 && b.state()["address"] == "",
        "close left incorrect selection"
    );
    Ok(())
}

pub fn page_interaction(b: &mut Browser, s: &Site) -> Check {
    b.visit(&s.url("/article"), "Rendered sample");
    require!(b.js("document.images[0].naturalWidth===80 && document.querySelector('article').offsetHeight===73 && document.querySelector('#stamp').textContent.length>0")==true,"missing CSS, image or script");
    b.action("home");
    require!(b.wait_title("New tab", 4000), "start page unreachable");
    Ok(())
}
