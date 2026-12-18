use super::*;

#[test]
fn closing_selects_a_neighbor_and_preserves_background_selection() {
    let mut browser = Browser::default();
    let first = browser.open();
    let second = browser.open();
    let third = browser.open();
    browser.select(second);
    browser.close(first);
    assert_eq!(browser.active().unwrap().id(), second);
    browser.close(second);
    assert_eq!(browser.active().unwrap().id(), third);
    browser.close(third);
    browser.cycle(-1);
    assert!(browser.active().is_none());
    assert!(browser.dispatch(Command::Reload).is_none());
}

#[test]
fn late_notifications_do_not_change_other_tabs() {
    let mut browser = Browser::default();
    let old = browser.open();
    let next = browser.open();
    browser.receive(old, Event::Title("Background".into()));
    assert_eq!(browser.active().unwrap().title(), "New tab");
    browser.close(old);
    browser.receive(old, Event::Failed("Gone".into()));
    browser.select(old);
    assert_eq!(browser.active().unwrap().id(), next);
    assert_eq!(browser.active().unwrap().load(), &Load::Idle);
    assert_ne!(browser.open(), old);
}

#[test]
fn navigation_uses_the_selected_views_history() {
    let mut browser = Browser::default();
    let first = browser.open();
    browser.receive(
        first,
        Event::History {
            back: true,
            forward: false,
        },
    );
    let second = browser.open();
    assert_eq!(browser.dispatch(Command::Back), None);
    browser.cycle(1);
    assert_eq!(
        browser.dispatch(Command::Back),
        Some((first, Command::Back))
    );
    assert_eq!(browser.dispatch(Command::Forward), None);
    browser.cycle(-1);
    assert_eq!(browser.active().unwrap().id(), second);
}

#[test]
fn failed_and_cancelled_loads_survive_webkit_finished_events() {
    let mut browser = Browser::default();
    let id = browser.open();
    browser.receive(id, Event::Started);
    browser.receive(id, Event::Failed("offline".into()));
    browser.receive(id, Event::Finished);
    assert_eq!(
        browser.active().unwrap().load(),
        &Load::Failed("offline".into())
    );
    browser.receive(id, Event::Started);
    browser.receive(id, Event::Stopped);
    browser.receive(id, Event::Finished);
    assert_eq!(browser.active().unwrap().load(), &Load::Stopped);
    assert_eq!(browser.dispatch(Command::Stop), None);
}

#[test]
fn progress_is_monotonic_and_resets_on_each_load() {
    let mut browser = Browser::default();
    let id = browser.open();
    browser.receive(id, Event::Started);
    browser.receive(id, Event::Progress(180));
    browser.receive(id, Event::Progress(40));
    assert_eq!(browser.active().unwrap().load(), &Load::Loading(100));
    assert_eq!(browser.active().unwrap().reload_or_stop(), Command::Stop);
    browser.receive(id, Event::Finished);
    browser.receive(id, Event::Progress(12));
    assert_eq!(browser.active().unwrap().load(), &Load::Finished);
    assert_eq!(browser.active().unwrap().reload_or_stop(), Command::Reload);
    browser.receive(id, Event::Started);
    assert_eq!(browser.active().unwrap().load(), &Load::Loading(0));
}
