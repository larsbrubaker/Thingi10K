mod catalog;
mod decode;
mod loader;
mod platform;
mod ui;

use agg_gui::{
    animation,
    event::{Event, EventResult, Key, MouseButton},
    widgets::TextField,
    App, DrawCtx, Point, Rect, Size, Widget,
};
use agg_view3d::{camera::Projection, MeshViewer};
use catalog::{Model, Query};
use std::{cell::RefCell, rc::Rc, sync::Arc};

const SIDE: f64 = 322.;
const LIST_TOP: f64 = 374.;
const ROW: f64 = 49.;

#[derive(Clone, Copy)]
enum Action {
    Browse,
    Reset,
    Filter(usize, Option<bool>),
    Sort(usize),
    Select(usize),
    Page(isize),
    Home,
    Projection,
    Wire,
    Download,
    Thing,
    Source,
    Retry,
}

struct Browser {
    models: Vec<Model>,
    query: Query,
    results: Vec<usize>,
    first: usize,
    selected: Option<usize>,
    pending: Option<loader::Pending>,
    bytes: Option<Vec<u8>>,
    error: Option<String>,
    notice: String,
    viewer: MeshViewer,
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    fields: [Rc<RefCell<String>>; 3],
    buttons: Vec<(Rect, Action)>,
    mouse: Point,
    drag: Option<bool>,
    browsing: bool,
    scroll_fraction: f64,
}

impl Browser {
    fn compact(&self) -> bool {
        self.bounds.width < 800.
    }
    fn show_sidebar(&self) -> bool {
        !self.compact() || self.browsing
    }
    fn sidebar_width(&self) -> f64 {
        if self.compact() {
            self.bounds.width
        } else {
            SIDE
        }
    }
    fn list_top(&self) -> f64 {
        if self.bounds.height < 480. {
            170.
        } else {
            LIST_TOP
        }
    }
    fn rows(&self) -> usize {
        ((self.bounds.height - self.list_top() - 46.) / ROW)
            .floor()
            .max(1.) as usize
    }
    fn viewport(&self) -> Rect {
        let x = if self.compact() { 0. } else { SIDE };
        let bottom = if self.compact() {
            188.
        } else if self.bounds.width - x < 690. {
            172.
        } else {
            156.
        };
        Rect::new(
            x,
            bottom,
            self.bounds.width - x,
            (self.bounds.height - bottom - 66.).max(1.),
        )
    }

    fn refresh(&mut self) {
        self.results = self.query.results(&self.models);
        self.first = 0;
        if let Ok(json) = serde_json::to_string(&self.query) {
            platform::remember(&json);
        }
    }
    fn fields_changed(&mut self) {
        let term = self.fields[0].borrow().clone();
        let min = self.fields[1].borrow().trim().parse().unwrap_or_default();
        let max = self.fields[2].borrow().trim().parse().ok();
        if self.query.text != term || self.query.min_faces != min || self.query.max_faces != max {
            self.query.text = term;
            self.query.min_faces = min;
            self.query.max_faces = max;
            self.refresh();
        }
    }
    fn select(&mut self, i: usize) {
        self.selected = Some(i);
        self.browsing = false;
        self.notice.clear();
        self.bytes = None;
        self.error = None;
        self.viewer.set_mesh(None);
        let m = &self.models[i];
        self.pending = Some(loader::start(m.clone()));
        platform::selection(m.id);
        animation::request_layout();
    }
    fn poll(&mut self) {
        use std::sync::mpsc::TryRecvError;
        let Some(pending) = &self.pending else { return };
        match pending.rx.try_recv() {
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => self.error = Some("Mesh loader stopped".into()),
            Ok(Err(e)) => self.error = Some(e),
            Ok(Ok(data)) => {
                self.bytes = Some(data.raw);
                match data.mesh {
                    Ok(mesh) => self.viewer.set_mesh(Some(mesh)),
                    Err(e) => self.error = Some(e),
                }
            }
        }
        self.pending = None;
    }
    fn scroll(&mut self, rows: isize) {
        self.first = self
            .first
            .saturating_add_signed(rows)
            .min(self.results.len().saturating_sub(self.rows()));
    }
    fn navigate(&mut self, d: isize) {
        if self.results.is_empty() {
            return;
        }
        let at = self
            .results
            .iter()
            .position(|&i| Some(i) == self.selected)
            .map_or(self.first, |at| at.saturating_add_signed(d))
            .min(self.results.len() - 1);
        self.first = self.first.min(at).max((at + 1).saturating_sub(self.rows()));
        self.select(self.results[at]);
    }
    fn act(&mut self, action: Action) {
        match action {
            Action::Browse => {
                self.browsing = !self.browsing;
                animation::request_layout();
            }
            Action::Reset => {
                self.query = Query::default();
                for cell in &self.fields {
                    cell.borrow_mut().clear();
                }
                animation::request_layout();
                self.refresh();
            }
            Action::Filter(i, v) => {
                self.query.flags[i] = v;
                self.refresh();
            }
            Action::Sort(i) => {
                self.query.descending = self.query.sort == i && !self.query.descending;
                self.query.sort = i;
                self.refresh();
            }
            Action::Select(i) => self.select(i),
            Action::Page(d) => self.scroll(self.rows() as isize * d),
            Action::Home => self.viewer.home(),
            Action::Wire => self.viewer.wireframe = !self.viewer.wireframe,
            Action::Projection => {
                self.viewer.camera.projection = match self.viewer.camera.projection {
                    Projection::Perspective => Projection::Orthographic,
                    Projection::Orthographic => Projection::Perspective,
                }
            }
            Action::Retry => {
                if let Some(i) = self.selected {
                    self.select(i);
                }
            }
            Action::Download => {
                if let (Some(i), Some(bytes)) = (self.selected, &self.bytes) {
                    self.notice =
                        platform::save(&self.models[i].file(), bytes).unwrap_or_else(|e| e);
                }
            }
            Action::Thing => {
                if let Some(i) = self.selected {
                    platform::link(&format!(
                        "https://www.thingiverse.com/thing:{}",
                        self.models[i].thing_id
                    ));
                }
            }
            Action::Source => platform::link("https://github.com/larsbrubaker/Thingi10K"),
        }
    }
}

impl Widget for Browser {
    fn type_name(&self) -> &'static str {
        "Thingi10K"
    }
    fn bounds(&self) -> Rect {
        self.bounds
    }
    fn set_bounds(&mut self, b: Rect) {
        self.bounds = b;
    }
    fn children(&self) -> &[Box<dyn Widget>] {
        &self.children
    }
    fn children_mut(&mut self) -> &mut Vec<Box<dyn Widget>> {
        &mut self.children
    }
    fn is_focusable(&self) -> bool {
        true
    }
    fn layout(&mut self, s: Size) -> Size {
        self.bounds.width = s.width;
        self.bounds.height = s.height;
        let w = self.sidebar_width();
        let x = if self.show_sidebar() { 16. } else { -2. * w };
        let range_x = if s.height < 480. { -2. * w } else { x };
        let half = (w - 100.) / 2.;
        for (child, (left, top, width)) in self.children.iter_mut().zip([
            (x, 80., w - 32.),
            (range_x + 60., 284., half),
            (range_x + 68. + half, 284., half),
        ]) {
            let size = child.layout(Size::new(width, 32.));
            child.set_bounds(Rect::new(
                left,
                s.height - top - size.height / 2.,
                width,
                size.height,
            ));
        }
        s
    }
    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        self.poll();
        self.fields_changed();
        self.scroll(0);
        ctx.save();
        ctx.set_font(agg_gui::font_settings::current_system_font().unwrap());
        self.buttons = ui::draw(self, ctx);
        ctx.restore();
    }
    fn on_event(&mut self, e: &Event) -> EventResult {
        match e {
            Event::MouseDown {
                pos,
                button,
                modifiers,
            } => {
                self.mouse = *pos;
                if let Some(&(_, a)) = self.buttons.iter().rev().find(|(r, _)| r.contains(*pos)) {
                    if *button == MouseButton::Left {
                        self.act(a);
                    }
                } else if self.viewport().contains(*pos) && !(self.compact() && self.browsing) {
                    self.drag = Some(*button != MouseButton::Left || modifiers.shift);
                }
            }
            Event::MouseMove { pos } => {
                if let Some(pan) = self.drag {
                    self.viewer.drag(
                        Point::new(pos.x - self.mouse.x, pos.y - self.mouse.y),
                        self.viewport().height,
                        pan,
                    );
                }
                self.mouse = *pos;
            }
            Event::MouseUp { .. } | Event::FocusLost => self.drag = None,
            Event::MouseWheel { pos, delta_y, .. } => {
                if self.show_sidebar() && pos.x < self.sidebar_width() {
                    self.scroll_fraction -= delta_y * 2.;
                    self.scroll(self.scroll_fraction.trunc() as isize);
                    self.scroll_fraction = self.scroll_fraction.fract();
                } else if self.viewport().contains(*pos) {
                    self.viewer.zoom(*delta_y);
                }
            }
            Event::KeyDown { key, .. } => match key {
                Key::ArrowUp => self.navigate(-1),
                Key::ArrowDown => self.navigate(1),
                Key::PageUp => self.act(Action::Page(-1)),
                Key::PageDown => self.act(Action::Page(1)),
                Key::Char('f' | 'F') => self.viewer.home(),
                Key::Char('w' | 'W') => self.act(Action::Wire),
                _ => return EventResult::Ignored,
            },
            _ => return EventResult::Ignored,
        }
        animation::request_draw();
        EventResult::Consumed
    }
}

fn build() -> App {
    let font = Arc::new(agg_gui::fonts::standard_ui_font());
    agg_gui::font_settings::set_system_font(Some(font.clone()));
    agg_gui::theme::set_visuals(agg_gui::theme::Visuals::light());
    let models = catalog::models();
    let requested = platform::initial().and_then(|id| models.iter().position(|m| m.id == id));
    let mut query: Query = platform::restore()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let mut results = query.results(&models);
    if requested.is_some_and(|i| !results.contains(&i)) {
        query = Query::default();
        results = query.results(&models);
    }
    let fields = [
        query.text.clone(),
        if query.min_faces > 0 {
            query.min_faces.to_string()
        } else {
            String::new()
        },
        query.max_faces.map(|n| n.to_string()).unwrap_or_default(),
    ]
    .map(|s| Rc::new(RefCell::new(s)));
    let children = fields
        .iter()
        .zip(["Search name, model ID or Thing ID", "Min", "Max"])
        .map(|(cell, hint)| {
            Box::new(
                TextField::new(font.clone())
                    .with_text_cell(cell.clone())
                    .with_font_size(14.)
                    .with_placeholder(hint),
            ) as Box<dyn Widget>
        })
        .collect();
    let mut browser = Browser {
        models,
        results,
        query,
        fields,
        children,
        first: 0,
        selected: None,
        pending: None,
        bytes: None,
        error: None,
        notice: String::new(),
        buttons: vec![],
        viewer: MeshViewer::default(),
        bounds: Rect::default(),
        mouse: Point::default(),
        drag: None,
        browsing: false,
        scroll_fraction: 0.,
    };
    if let Some(i) = requested.or_else(|| browser.results.first().copied()) {
        browser.first = browser
            .results
            .iter()
            .position(|&j| j == i)
            .unwrap_or_default()
            .saturating_sub(2);
        browser.select(i);
    } else {
        browser.browsing = true;
    }
    let mut app = App::new(Box::new(browser));
    app.focus_first();
    app
}

#[cfg(not(target_arch = "wasm32"))]
pub fn run() -> Result<(), agg_gui_shell::ShellError> {
    use agg_gui_shell::{NoHost, ShellConfig};
    let mut config = ShellConfig::new("Thingi10K")
        .with_logical_size(1240., 800.)
        .with_min_logical_size(840., 580.);
    if let Some(path) = std::env::var_os("THINGI10K_SCREENSHOT") {
        config = config.with_screenshot(path, 12);
    }
    agg_gui_shell::run(config, |_| Ok((build(), NoHost)))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() -> Result<(), wasm_bindgen::JsValue> {
    use agg_gui_web_shell::{start, NoHost, WebShellConfig};
    start(
        WebShellConfig::new("viewer").with_app_name("Thingi10K"),
        |_| Ok((build(), NoHost)),
    )
    .map_err(|e| wasm_bindgen::JsValue::from_str(&e.to_string()))
}
