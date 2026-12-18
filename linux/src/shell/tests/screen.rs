use super::*;
use serde_json::{Value, json};
use x11rb::{
    connection::Connection,
    protocol::{xproto::*, xtest::ConnectionExt as _},
    rust_connection::RustConnection,
};

pub(super) struct Screen {
    connection: RustConnection,
    root: u32,
}

impl Screen {
    pub fn new() -> Self {
        let (connection, index) = x11rb::connect(None).unwrap();
        let root = connection.setup().roots[index].root;
        Self { connection, root }
    }

    fn origin(view: &WebView, window: &ApplicationWindow) -> (i16, i16) {
        let (x, y) = view.translate_coordinates(window, 0., 0.).unwrap();
        let (dx, dy) = window.surface_transform();
        ((x + dx) as i16, (y + dy) as i16)
    }

    fn read(&self, x: i16, y: i16, width: u16, height: u16) -> Vec<[u8; 3]> {
        let reply = self
            .connection
            .get_image(
                ImageFormat::Z_PIXMAP,
                self.root,
                x,
                y,
                width,
                height,
                u32::MAX,
            )
            .unwrap()
            .reply()
            .unwrap();
        assert_eq!(reply.depth, 24);
        assert_eq!(reply.data.len(), width as usize * height as usize * 4);
        reply
            .data
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| [p[2], p[1], p[0]])
            .collect()
    }

    pub fn green(&self, view: &WebView, window: &ApplicationWindow) -> bool {
        let (_, y) = Self::origin(view, window);
        self.read(0, 0, window.width() as u16, y as u16)
            .iter()
            .filter(|[r, g, b]| *g >= 125 && *g > r.saturating_add(40) && *g > b.saturating_add(20))
            .count()
            >= 12
    }

    pub fn sample(&self, view: &WebView, window: &ApplicationWindow, op: &Value) -> Value {
        let (left, top) = Self::origin(view, window);
        let x = op["x"].as_i64().unwrap() as i16;
        let y = op["y"].as_i64().unwrap() as i16;
        let w = op["width"].as_u64().unwrap_or(1) as u16;
        let h = op["height"].as_u64().unwrap_or(1) as u16;
        assert!(
            x >= 0
                && y >= 0
                && i32::from(x) + i32::from(w) <= view.width()
                && i32::from(y) + i32::from(h) <= view.height()
        );
        if let Some(event) = op["mouse"].as_str() {
            let (kind, button) = match event {
                "move" => (MOTION_NOTIFY_EVENT, 0),
                "down" => (BUTTON_PRESS_EVENT, 1),
                "up" => (BUTTON_RELEASE_EVENT, 1),
                _ => panic!("unknown pointer event"),
            };
            self.connection
                .xtest_fake_input(kind, button, 0, self.root, left + x, top + y, 0)
                .unwrap()
                .check()
                .unwrap();
            return Value::Null;
        }
        json!(self.read(left + x, top + y, w, h))
    }
}
