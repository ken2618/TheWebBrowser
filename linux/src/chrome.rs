use browser_core::{HOME, Load, Tab};
use gtk::{Orientation::Horizontal, prelude::*};

pub struct Chrome {
    pub strip: gtk::Box,
    pub pages: gtk::Stack,
    pub entry: gtk::Entry,
    pub back: gtk::Button,
    pub forward: gtk::Button,
    pub reload: gtk::Button,
    pub home: gtk::Button,
    pub add: gtk::Button,
    pub fixtures: gtk::Button,
    pub message: gtk::Label,
    progress: gtk::ProgressBar,
}

fn button(icon: &str, hint: &str) -> gtk::Button {
    gtk::Button::builder()
        .icon_name(icon)
        .tooltip_text(hint)
        .css_classes(["flat"])
        .valign(gtk::Align::Center)
        .build()
}

impl Chrome {
    pub fn new(window: &gtk::ApplicationWindow) -> Self {
        let css = gtk::CssProvider::new();
        css.load_from_data(include_str!("../assets/chrome.css"));
        gtk::style_context_add_provider_for_display(
            &WidgetExt::display(window),
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        let strip = gtk::Box::new(Horizontal, 3);
        let scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Automatic)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_width(true)
            .child(&strip)
            .build();
        let add = button("list-add-symbolic", "New tab (Ctrl+T)");
        let bar = gtk::Box::new(Horizontal, 6);
        bar.add_css_class("tabs");
        bar.append(&scroll);
        bar.append(&add);
        let drag = gtk::WindowHandle::new();
        drag.set_hexpand(true);
        drag.set_size_request(32, -1);
        bar.append(&drag);
        bar.append(&gtk::WindowControls::new(gtk::PackType::End));
        window.set_titlebar(Some(&bar));

        let back = button("go-previous-symbolic", "Back (Alt+Left)");
        let forward = button("go-next-symbolic", "Forward (Alt+Right)");
        let reload = button("view-refresh-symbolic", "Reload (Ctrl+R)");
        let home = button("go-home-symbolic", "Start page (Alt+Home)");
        let entry = gtk::Entry::builder()
            .hexpand(true)
            .placeholder_text("Enter a web address")
            .primary_icon_name("web-browser-symbolic")
            .primary_icon_activatable(false)
            .secondary_icon_name("go-next-symbolic")
            .secondary_icon_tooltip_text("Go")
            .build();
        let fixtures = button("applications-science-symbolic", "Local test pages");
        let toolbar = gtk::Box::new(Horizontal, 3);
        toolbar.add_css_class("navigation");
        for b in [&back, &forward, &reload, &home] {
            toolbar.append(b);
        }
        toolbar.append(&entry);
        toolbar.append(&fixtures);
        let message = gtk::Label::builder()
            .visible(false)
            .css_classes(["notice"])
            .selectable(true)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        let pages = gtk::Stack::builder().hexpand(true).vexpand(true).build();
        let progress = gtk::ProgressBar::builder()
            .valign(gtk::Align::Start)
            .visible(false)
            .build();
        let overlay = gtk::Overlay::new();
        overlay.set_child(Some(&pages));
        overlay.add_overlay(&progress);
        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        root.append(&toolbar);
        root.append(&message);
        root.append(&overlay);
        window.set_child(Some(&root));
        Self {
            strip,
            pages,
            entry,
            back,
            forward,
            reload,
            home,
            add,
            fixtures,
            message,
            progress,
        }
    }

    pub fn notice(&self, text: Option<&str>) {
        self.message.set_label(text.unwrap_or_default());
        self.message.set_visible(text.is_some());
    }

    pub fn location(&self, uri: &str) {
        let text = if uri == HOME { "" } else { uri };
        if self.entry.text() != text {
            self.entry.set_text(text);
            self.entry.set_position(0);
        }
        self.entry
            .set_primary_icon_name(Some(if uri.starts_with("file:") {
                "text-x-generic-symbolic"
            } else if uri.starts_with("browser:") {
                "go-home-symbolic"
            } else {
                "web-browser-symbolic"
            }));
    }

    pub fn refresh(&self, tab: &Tab) {
        self.back.set_sensitive(tab.can_go_back());
        self.forward.set_sensitive(tab.can_go_forward());
        let (icon, hint) = if tab.loading() {
            ("process-stop-symbolic", "Stop (Esc)")
        } else {
            ("view-refresh-symbolic", "Reload (Ctrl+R)")
        };
        self.reload.set_icon_name(icon);
        self.reload.set_tooltip_text(Some(hint));
        self.progress.set_visible(tab.loading());
        if let Load::Loading(value) = tab.load() {
            self.progress
                .set_fraction(f64::from(*value).max(3.0) / 100.0);
        }
    }
}

pub struct TabButton {
    pub root: gtk::Box,
    pub select: gtk::Button,
    pub close: gtk::Button,
    title: gtk::Label,
    spinner: gtk::Spinner,
    icon: gtk::Image,
}

impl TabButton {
    pub fn new() -> Self {
        let root = gtk::Box::new(Horizontal, 0);
        root.add_css_class("tab");
        let inner = gtk::Box::new(Horizontal, 9);
        let title = gtk::Label::builder()
            .width_chars(17)
            .max_width_chars(17)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .xalign(0.0)
            .build();
        let icon = gtk::Image::from_icon_name("web-browser-symbolic");
        let spinner = gtk::Spinner::new();
        inner.append(&icon);
        inner.append(&spinner);
        inner.append(&title);
        let select = gtk::Button::builder()
            .child(&inner)
            .css_classes(["flat"])
            .build();
        let close = button("window-close-symbolic", "Close tab (Ctrl+W)");
        root.append(&select);
        root.append(&close);
        Self {
            root,
            select,
            close,
            title,
            spinner,
            icon,
        }
    }

    pub fn refresh(&self, tab: &Tab, selected: bool) {
        if selected {
            self.root.add_css_class("selected");
        } else {
            self.root.remove_css_class("selected");
        }
        self.title.set_label(tab.title());
        self.select.set_tooltip_text(Some(tab.title()));
        self.icon.set_visible(!tab.loading());
        self.spinner.set_visible(tab.loading());
        self.spinner.set_spinning(tab.loading());
    }
}
