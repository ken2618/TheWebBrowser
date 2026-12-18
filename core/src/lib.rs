mod address;
pub use address::{FIXTURES, HOME, address};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TabId(u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Load {
    Idle,
    Loading(u8),
    Finished,
    Stopped,
    Failed(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Navigate(String),
    Back,
    Forward,
    Reload,
    Stop,
}

pub enum Event {
    Started,
    Progress(u8),
    Location(String),
    Title(String),
    History { back: bool, forward: bool },
    Finished,
    Stopped,
    Failed(String),
}

#[derive(Debug)]
pub struct Tab {
    id: TabId,
    location: String,
    title: String,
    load: Load,
    back: bool,
    forward: bool,
}

impl Tab {
    pub fn id(&self) -> TabId {
        self.id
    }
    pub fn location(&self) -> &str {
        &self.location
    }
    pub fn title(&self) -> &str {
        if !self.title.is_empty() {
            &self.title
        } else if self.location == HOME || self.location.is_empty() {
            "New tab"
        } else {
            &self.location
        }
    }
    pub fn load(&self) -> &Load {
        &self.load
    }
    pub fn can_go_back(&self) -> bool {
        self.back
    }
    pub fn can_go_forward(&self) -> bool {
        self.forward
    }
    pub fn loading(&self) -> bool {
        matches!(self.load, Load::Loading(_))
    }

    pub fn reload_or_stop(&self) -> Command {
        if self.loading() {
            Command::Stop
        } else {
            Command::Reload
        }
    }

    fn update(&mut self, event: Event) {
        match event {
            Event::Started => {
                self.load = Load::Loading(0);
                self.title.clear();
            }
            Event::Progress(value) => {
                if let Load::Loading(progress) = &mut self.load {
                    *progress = (*progress).max(value.min(100));
                }
            }
            Event::Location(uri) => self.location = uri,
            Event::Title(title) => self.title = title,
            Event::History { back, forward } => {
                self.back = back;
                self.forward = forward;
            }
            Event::Finished if self.loading() => self.load = Load::Finished,
            Event::Stopped if self.loading() => self.load = Load::Stopped,
            Event::Finished | Event::Stopped => (),
            Event::Failed(reason) => self.load = Load::Failed(reason),
        }
    }
}

#[derive(Default)]
pub struct Browser {
    tabs: Vec<Tab>,
    active: Option<usize>,
    next_id: u64,
}

impl Browser {
    pub fn open(&mut self) -> TabId {
        let id = TabId(self.next_id);
        self.next_id += 1;
        self.active = Some(self.tabs.len());
        self.tabs.push(Tab {
            id,
            location: String::new(),
            title: String::new(),
            load: Load::Idle,
            back: false,
            forward: false,
        });
        id
    }

    pub fn active(&self) -> Option<&Tab> {
        self.active.map(|i| &self.tabs[i])
    }

    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    fn index(&self, id: TabId) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == id)
    }

    pub fn select(&mut self, id: TabId) {
        if let Some(index) = self.index(id) {
            self.active = Some(index);
        }
    }

    pub fn cycle(&mut self, step: isize) {
        if let Some(index) = self.active {
            self.active = Some(
                (index + step.rem_euclid(self.tabs.len() as isize) as usize) % self.tabs.len(),
            );
        }
    }

    pub fn close(&mut self, id: TabId) {
        let Some(index) = self.index(id) else { return };
        self.tabs.remove(index);
        self.active = self.active.and_then(|active| {
            if self.tabs.is_empty() {
                None
            } else if index < active {
                Some(active - 1)
            } else {
                Some(active.min(self.tabs.len() - 1))
            }
        });
    }

    pub fn receive(&mut self, id: TabId, event: Event) -> Option<&Tab> {
        let index = self.index(id)?;
        self.tabs[index].update(event);
        Some(&self.tabs[index])
    }

    pub fn navigate(&self, input: &str) -> Result<Command, &'static str> {
        address(input).map(Command::Navigate)
    }

    pub fn dispatch(&self, command: Command) -> Option<(TabId, Command)> {
        let tab = self.active()?;
        match command {
            Command::Back if !tab.back => None,
            Command::Forward if !tab.forward => None,
            Command::Stop if !tab.loading() => None,
            _ => Some((tab.id, command)),
        }
    }
}

#[cfg(test)]
mod tests;
