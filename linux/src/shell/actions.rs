use super::*;

type Action<'a> = (
    &'static str,
    &'static [&'static str],
    Option<&'a gtk::Button>,
    fn(&Rc<Shell>),
);

impl Shell {
    pub(super) fn bind(self: &Rc<Self>, window: &ApplicationWindow, app: &gtk::Application) {
        let ui = &self.ui;
        let actions: &[Action<'_>] = &[
            ("new", &["<Ctrl>t"], Some(&ui.add), |s| {
                s.open(Some(HOME), None);
                s.focus_address();
            }),
            ("close", &["<Ctrl>w"], None, |s| {
                let id = s.model.borrow().active().map(|t| t.id());
                if let Some(id) = id {
                    s.close(id);
                }
            }),
            ("back", &["<Alt>Left"], Some(&ui.back), |s| {
                s.execute(Command::Back)
            }),
            ("forward", &["<Alt>Right"], Some(&ui.forward), |s| {
                s.execute(Command::Forward)
            }),
            ("reload", &["F5", "<Ctrl>r"], None, |s| {
                s.execute(Command::Reload)
            }),
            ("refresh", &[], Some(&ui.reload), |s| {
                let cmd = s.model.borrow().active().map(|t| t.reload_or_stop());
                if let Some(cmd) = cmd {
                    s.execute(cmd);
                }
            }),
            ("home", &["<Alt>Home"], Some(&ui.home), |s| {
                s.execute(Command::Navigate(HOME.into()))
            }),
            ("fixtures", &[], Some(&ui.fixtures), |s| {
                s.execute(Command::Navigate(FIXTURES.into()))
            }),
            ("focus", &["<Ctrl>l"], None, |s| s.focus_address()),
            ("next", &["<Ctrl>Tab", "<Ctrl>Page_Down"], None, |s| {
                s.cycle(1)
            }),
            (
                "previous",
                &["<Ctrl><Shift>Tab", "<Ctrl>Page_Up"],
                None,
                |s| s.cycle(-1),
            ),
            ("stop", &["Escape"], None, |s| {
                s.execute(Command::Stop);
                s.show_selected();
            }),
        ];
        for &(name, keys, button, callback) in actions {
            let action = gio::SimpleAction::new(name, None);
            let weak = Rc::downgrade(self);
            action.connect_activate(move |_, _| {
                if let Some(shell) = weak.upgrade() {
                    callback(&shell);
                }
            });
            window.add_action(&action);
            let full_name = format!("win.{name}");
            app.set_accels_for_action(&full_name, keys);
            if let Some(button) = button {
                button.set_action_name(Some(&full_name));
            }
        }
        let weak = Rc::downgrade(self);
        ui.entry.connect_activate(move |entry| {
            if let Some(shell) = weak.upgrade() {
                let command = shell.model.borrow().navigate(&entry.text());
                match command {
                    Ok(command) => shell.execute(command),
                    Err(error) => shell.ui.notice(Some(error)),
                }
            }
        });
        ui.entry.connect_icon_release(|entry, position| {
            if position == gtk::EntryIconPosition::Secondary {
                entry.emit_activate();
            }
        });
    }
}
