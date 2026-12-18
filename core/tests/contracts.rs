use browser_core::{Browser, Command, Event, Load, address};

#[test]
fn canonical_addresses_are_idempotent() {
    for (input, expected) in [
        ("bücher.example/Δ", "https://xn--bcher-kva.example/%CE%94"),
        (
            "HTTPS://Example.COM:443/a/../b?q=a+b#two",
            "https://example.com/b?q=a+b#two",
        ),
        (
            "example.org?return=https://other.example",
            "https://example.org/?return=https://other.example",
        ),
        ("[::1]:1234/foo%20bar", "http://[::1]:1234/foo%20bar"),
        ("127.0.0.2:443", "http://127.0.0.2:443/"),
        ("localhost.example", "https://localhost.example/"),
    ] {
        let actual = address(input).unwrap();
        assert_eq!(actual, expected);
        assert_eq!(address(&actual).unwrap(), actual);
    }
}

#[test]
fn bad_input_does_not_mutate_navigation() {
    let mut browser = Browser::default();
    let id = browser.open();
    browser.receive(id, Event::Location("https://example.org/".into()));
    for input in [
        "   ",
        "https://",
        "https://x:65536",
        "javascript:void(0)",
        "data:text/plain,test",
        "https://a\0b",
        "file://remote/x",
        "https://name@example.org/",
    ] {
        assert!(browser.navigate(input).is_err(), "{input}");
        assert_eq!(browser.active().unwrap().location(), "https://example.org/");
    }
}

#[test]
fn load_progress_alone_never_finishes_navigation() {
    let mut browser = Browser::default();
    let id = browser.open();
    for round in 0..100 {
        browser.receive(id, Event::Started);
        for value in [0, 34, 10, 45, 100, 230] {
            browser.receive(id, Event::Progress(value));
            assert_eq!(browser.dispatch(Command::Stop), Some((id, Command::Stop)));
        }
        assert_eq!(browser.active().unwrap().load(), &Load::Loading(100));
        browser.receive(id, Event::Location(format!("https://example.org/{round}")));
        browser.receive(id, Event::Finished);
        assert_eq!(browser.active().unwrap().load(), &Load::Finished);
        assert!(browser.dispatch(Command::Stop).is_none());
    }
}

#[test]
fn history_permissions_follow_each_view() {
    let mut browser = Browser::default();
    for back in [true, false] {
        for forward in [true, false] {
            let id = browser.open();
            browser.receive(id, Event::History { back, forward });
            assert_eq!(browser.dispatch(Command::Back).is_some(), back);
            assert_eq!(browser.dispatch(Command::Forward).is_some(), forward);
            assert_eq!(
                browser.dispatch(Command::Reload),
                Some((id, Command::Reload))
            );
        }
    }
}

#[test]
fn repeated_close_reopen_and_late_events_are_isolated() {
    let mut browser = Browser::default();
    let original = browser.open();
    browser.receive(original, Event::Title("Original".into()));
    for i in 1..=512 {
        let removed = browser.open();
        let survivor = browser.open();
        browser.close(removed);
        browser.cycle(-1);
        assert_eq!(browser.active().unwrap().id(), original);
        assert!(
            browser
                .receive(removed, Event::Title(i.to_string()))
                .is_none()
        );
        browser.receive(survivor, Event::Failed("unreachable".into()));
        assert_eq!(browser.active().unwrap().title(), "Original");
        browser.close(survivor);
        assert_eq!(browser.tabs().len(), 1);
    }
    browser.close(original);
    browser.cycle(1);
    assert!(browser.active().is_none());
}

#[test]
fn stable_id_under_bulk_reordering_of_selection() {
    let mut browser = Browser::default();
    let ids: Vec<_> = (0..256).map(|_| browser.open()).collect();
    for (i, id) in ids.iter().enumerate() {
        browser.receive(*id, Event::Title(i.to_string()));
    }
    browser.select(ids[129]);
    for id in ids.iter().step_by(2) {
        browser.close(*id);
    }
    for step in [128, -128, 0, 256, -256] {
        browser.cycle(step);
        assert_eq!(browser.active().unwrap().title(), "129");
    }
    browser.close(ids[129]);
    assert_eq!(browser.active().unwrap().id(), ids[131]);
}
