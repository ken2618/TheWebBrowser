use super::*;

fn targets(b: &mut Browser, s: &Site, mode: &str) {
    b.visit(&s.url(&format!("/targets?{mode}")), "Pointer hazards");
    b.pointer("move", 10, 10);
    pause(120);
}

fn ready(b: &mut Browser) -> bool {
    until(3000, || b.green())
}

fn coords(b: &mut Browser, id: &str) -> (i32, i32) {
    let pair=b.js(&format!("((r)=>[Math.round(r.x+r.width/2),Math.round(r.y+r.height/2)])(document.querySelector('#{id}').getBoundingClientRect())"));
    (
        pair[0].as_i64().unwrap() as i32,
        pair[1].as_i64().unwrap() as i32,
    )
}

fn lock(b: &mut Browser, s: &Site, mode: &str) -> Check {
    targets(b, s, mode);
    until(700, || b.green());
    let (x, y) = coords(b, "target");
    match mode {
        "hover" => b.pointer("move", x, y),
        "down" => {
            b.pointer("move", x, y);
            b.pointer("down", x, y);
        }
        _ => {
            b.js("(change(),true)");
        }
    }
    let mut shifted = None;
    for _ in 0..12 {
        let current = coords(b, "target");
        if current != (x, y) {
            shifted = Some(current);
        }
        pause(20);
    }
    if mode == "down" {
        b.pointer("up", x, y);
    }
    require!(
        shifted.is_none(),
        "target moved from ({x},{y}) to {shifted:?}"
    );
    require!(
        b.js("document.querySelector('#target').offsetWidth>0") == true,
        "target disappeared"
    );
    Ok(())
}

pub fn hover_lock(b: &mut Browser, s: &Site) -> Check {
    lock(b, s, "hover")
}
pub fn insertion_lock(b: &mut Browser, s: &Site) -> Check {
    lock(b, s, "insert")
}
pub fn font_swap_lock(b: &mut Browser, s: &Site) -> Check {
    lock(b, s, "font")
}
pub fn press_lock(b: &mut Browser, s: &Site) -> Check {
    lock(b, s, "down")
}

fn click(b: &mut Browser, s: &Site, mode: &str, id: &str) -> Check {
    targets(b, s, mode);
    until(700, || b.green());
    let (x, y) = coords(b, id);
    b.pointer("move", x, y);
    pause(130);
    b.pointer("down", x, y);
    pause(50);
    b.pointer("up", x, y);
    until(800, || b.js("events.length>0") == true);
    let clicks = b.js("events");
    require!(
        clicks == json!([[id, true]]),
        "expected one trusted click on {id}, got {clicks}"
    );
    Ok(())
}

pub fn prevent_misdirection(b: &mut Browser, s: &Site) -> Check {
    click(b, s, "hover", "target")
}
pub fn prevent_overlay_click(b: &mut Browser, s: &Site) -> Check {
    click(b, s, "overlay", "target")
}
pub fn normal_input(b: &mut Browser, s: &Site) -> Check {
    click(b, s, "normal", "normal")?;
    require!(
        b.js("document.querySelector('#details').hidden") == false,
        "user-triggered expansion blocked"
    );
    Ok(())
}

pub fn stable_turns_green(b: &mut Browser, s: &Site) -> Check {
    targets(b, s, "normal");
    b.js("(window.interval=setInterval(()=>window.ticks=(window.ticks||0)+1,30),true)");
    require!(
        ready(b),
        "no green signal on a stable page with a harmless timer"
    );
    pause(160);
    require!(
        b.green() && b.js("window.ticks>1") == true,
        "signal did not stay on while a timer ran"
    );
    Ok(())
}

pub fn no_premature_green(b: &mut Browser, s: &Site) -> Check {
    s.hold(true);
    b.open(&s.url("/waiting"));
    assert!(until(4000, || s.hits("/hold.js") > 0));
    for _ in 0..14 {
        require!(
            !b.green() && b.state()["busy"] == true,
            "green or idle while script still blocked"
        );
        pause(25);
    }
    s.hold(false);
    assert!(b.wait_title("Released", 4000));
    require!(ready(b), "signal never turned green after script completed");
    Ok(())
}

pub fn revoke_and_recover(b: &mut Browser, s: &Site) -> Check {
    targets(b, s, "normal");
    require!(ready(b), "missing initial green signal");
    b.js("(window.churn=setInterval(()=>{const x=document.createElement('button');x.textContent='late';x.style.marginLeft=Math.random()*150+'px';document.querySelector('#space').replaceChildren(x)},40),true)");
    require!(
        until(900, || !b.green()),
        "green remained on throughout repeated control replacement"
    );
    b.js("(clearInterval(window.churn),true)");
    require!(ready(b), "no recovery after controls settled");
    Ok(())
}

pub fn clear_on_failure(b: &mut Browser, s: &Site) -> Check {
    b.visit(&s.url("/ok"), "Online");
    require!(ready(b), "missing initial green signal");
    s.offline(true);
    b.open(&s.url("/hold"));
    assert!(until(4000, || b.state()["load"] == "failed"));
    pause(150);
    require!(
        !b.green(),
        "failed navigation retained the prior green signal"
    );
    Ok(())
}

pub fn per_tab_indicator(b: &mut Browser, s: &Site) -> Check {
    b.visit(&s.url("/ok"), "Online");
    require!(ready(b), "missing initial green signal");
    b.action("new");
    assert!(b.wait_title("New tab", 4000));
    s.hold(true);
    b.open(&s.url("/hold"));
    assert!(until(4000, || s.hits("/hold") > 0));
    pause(100);
    require!(!b.green(), "new pending tab inherited green");
    b.action("previous");
    require!(ready(b), "returning to stable tab did not restore green");
    b.action("next");
    pause(100);
    require!(!b.green(), "green leaked back to stalled tab");
    s.hold(false);
    assert!(b.wait_title("Online", 4000));
    require!(ready(b), "released tab never turned green");
    Ok(())
}
