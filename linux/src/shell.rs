mod actions;
use crate::{
    chrome::{Chrome, TabButton},
    pages, renderer,
};
use browser_core::{Browser, Command, Event, FIXTURES, HOME, Load, TabId};
use gtk::{ApplicationWindow, gio, glib, prelude::*};
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use webkit6::{NetworkSession, WebContext, WebView, prelude::WebViewExt};

struct Page {
    view: WebView,
    button: TabButton,
}

pub struct Shell {
    window: glib::WeakRef<ApplicationWindow>,
    ui: Chrome,
    model: RefCell<Browser>,
    pages: RefCell<HashMap<TabId, Page>>,
    context: WebContext,
    session: NetworkSession,
}

impl Shell {
    pub fn build(app: &gtk::Application) -> (ApplicationWindow, Rc<Self>) {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("TheWebBrowser")
            .default_width(1160)
            .default_height(780)
            .build();
        let shell = Rc::new(Self {
            window: window.downgrade(),
            ui: Chrome::new(&window),
            model: RefCell::default(),
            pages: RefCell::default(),
            context: pages::context(),
            session: NetworkSession::new_ephemeral(),
        });
        shell.bind(&window, app);
        let owner = shell.clone();
        window.connect_destroy(move |_| owner.pages.borrow_mut().clear());
        (window, shell)
    }

    pub fn focus_address(&self) {
        self.ui.entry.grab_focus();
        self.ui.entry.select_region(0, -1);
    }

    pub fn open(self: &Rc<Self>, uri: Option<&str>, related: Option<&WebView>) -> WebView {
        let id = self.model.borrow_mut().open();
        let view = match related {
            Some(parent) => WebView::builder().related_view(parent).build(),
            None => WebView::builder()
                .web_context(&self.context)
                .network_session(&self.session)
                .build(),
        };
        let button = TabButton::new();
        let weak = Rc::downgrade(self);
        button.select.connect_clicked(move |_| {
            if let Some(shell) = weak.upgrade() {
                shell.model.borrow_mut().select(id);
                shell.show_selected();
            }
        });
        let weak = Rc::downgrade(self);
        button.close.connect_clicked(move |_| {
            if let Some(shell) = weak.upgrade() {
                shell.close(id);
            }
        });
        let weak = Rc::downgrade(self);
        renderer::observe(&view, move |event| {
            if let Some(shell) = weak.upgrade() {
                shell.update(id, event);
            }
        });
        let weak = Rc::downgrade(self);
        view.connect_create(move |parent, _| {
            if let Some(shell) = weak.upgrade() {
                shell.open(None, Some(parent)).upcast()
            } else {
                WebView::builder().related_view(parent).build().upcast()
            }
        });
        self.ui.strip.append(&button.root);
        self.ui.pages.add_child(&view);
        self.pages.borrow_mut().insert(
            id,
            Page {
                view: view.clone(),
                button,
            },
        );
        self.show_selected();
        if let Some(uri) = uri {
            view.load_uri(uri);
        }
        view
    }

    fn execute(&self, command: Command) {
        let action = self.model.borrow().dispatch(command);
        if let Some((id, command)) = action {
            let view = self.pages.borrow()[&id].view.clone();
            view.grab_focus();
            renderer::run(&view, command);
        }
    }

    fn cycle(&self, step: isize) {
        self.model.borrow_mut().cycle(step);
        self.show_selected();
    }

    fn close(&self, id: TabId) {
        let active = self.model.borrow().active().is_some_and(|t| t.id() == id);
        self.model.borrow_mut().close(id);
        let page = self.pages.borrow_mut().remove(&id);
        if let Some(page) = page {
            self.ui.strip.remove(&page.button.root);
            self.ui.pages.remove(&page.view);
        }
        if self.model.borrow().active().is_none() {
            if let Some(window) = self.window.upgrade() {
                window.close();
            }
        } else if active {
            self.show_selected();
        }
    }

    fn show_selected(&self) {
        let model = self.model.borrow();
        let Some(active) = model.active() else { return };
        let pages = self.pages.borrow();
        for tab in model.tabs() {
            pages[&tab.id()]
                .button
                .refresh(tab, tab.id() == active.id());
        }
        let page = &pages[&active.id()];
        self.ui.pages.set_visible_child(&page.view);
        page.button.select.grab_focus();
        page.view.grab_focus();
        self.ui.location(active.location());
        self.ui.refresh(active);
        self.notice(active.load());
    }

    fn notice(&self, load: &Load) {
        self.ui.notice(match load {
            Load::Failed(error) => Some(error),
            Load::Stopped => Some("Loading stopped"),
            _ => None,
        });
    }

    fn update(&self, id: TabId, event: Event) {
        let location = matches!(event, Event::Location(_));
        let update_tab = !matches!(event, Event::History { .. } | Event::Progress(_));
        let status = matches!(event, Event::Started | Event::Failed(_) | Event::Stopped);
        let mut model = self.model.borrow_mut();
        let selected = model.active().is_some_and(|a| a.id() == id);
        let Some(tab) = model.receive(id, event) else {
            return;
        };
        if update_tab && let Some(page) = self.pages.borrow().get(&id) {
            page.button.refresh(tab, selected);
        }
        if selected {
            if location {
                self.ui.location(tab.location());
            }
            if status {
                self.notice(tab.load());
            }
            self.ui.refresh(tab);
        }
    }
}

#[cfg(test)]
mod tests;
