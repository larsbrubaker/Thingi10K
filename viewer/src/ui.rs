use super::{catalog::FILTERS, Action, Browser, ViewAction, ROW};
use agg_gui::{Color, DrawCtx, Point, Rect};

const INK: u32 = 0x162d3a;
const MUTED: u32 = 0x516976;
const TEAL: u32 = 0x006e71;
const SOFT: u32 = 0xe5eeef;
const WHITE: u32 = 0xffffff;

fn color(c: u32) -> Color {
    Color::from_rgb8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

struct Ui<'a> {
    ctx: &'a mut dyn DrawCtx,
    hits: Vec<(Rect, Action)>,
    mouse: Point,
}

impl Ui<'_> {
    fn panel(&mut self, r: Rect, radius: f64, c: u32) {
        self.ctx.set_fill_color(color(c));
        self.ctx.begin_path();
        self.ctx.rounded_rect(r.x, r.y, r.width, r.height, radius);
        self.ctx.fill();
    }
    fn text(&mut self, x: f64, y: f64, size: f64, c: u32, s: &str) {
        self.ctx.set_font_size(size);
        self.ctx.set_fill_color(color(c));
        self.ctx.fill_text(s, x, y - size * 0.35);
    }
    fn label(&mut self, x: f64, y: f64, width: f64, size: f64, c: u32, s: &str) {
        self.ctx.save();
        self.ctx.clip_rect(x, y - size, width, size * 2.);
        self.text(x, y, size, c, s);
        self.ctx.restore();
    }
    fn button(&mut self, r: Rect, a: Action, s: &str, active: bool) {
        self.hits.push((r, a));
        let hover = r.contains(self.mouse);
        self.panel(
            r,
            6.,
            if active {
                TEAL
            } else if hover {
                0xc8e4e6
            } else {
                SOFT
            },
        );
        self.ctx.set_font_size(13.);
        let w = self.ctx.measure_text(s).map_or(0., |m| m.width);
        self.text(
            r.x + (r.width - w) / 2.,
            r.y + r.height / 2.,
            13.,
            if active { WHITE } else { INK },
            s,
        );
    }
    fn sidebar(&mut self, b: &Browser) {
        let h = b.bounds.height;
        let w = b.sidebar_width();
        self.panel(Rect::new(0., 0., w, h), 0., 0xf8fafb);
        self.panel(Rect::new(0., h - 56., w, 56.), 0., INK);
        self.text(17., h - 28., 25., WHITE, "Thingi");
        self.ctx.set_font_size(25.);
        let left = 17. + self.ctx.measure_text("Thingi").map_or(71., |m| m.width);
        self.text(left, h - 28., 25., 0x68e2cb, "10K");
        self.button(
            Rect::new(w - 94., h - 42., 78., 28.),
            if b.compact() {
                Action::Browse
            } else {
                Action::Source
            },
            if b.compact() { "Viewer" } else { "GitHub" },
            false,
        );
        let short = h < 480.;
        if !short {
            self.text(17., h - 118., 12., MUTED, "MESH QUALITY");
            self.button(
                Rect::new(w - 84., h - 130., 68., 24.),
                Action::Reset,
                "Reset",
                false,
            );
            for (i, label) in FILTERS.iter().enumerate() {
                let y = h - 145. - i as f64 * 26.;
                self.text(17., y, 13., INK, label);
                for (j, (v, title)) in [(None, "All"), (Some(true), "Yes"), (Some(false), "No")]
                    .into_iter()
                    .enumerate()
                {
                    self.button(
                        Rect::new(w - 165. + 51. * j as f64, y - 11., 47., 22.),
                        Action::Filter(i, v),
                        title,
                        b.query.flags[i] == v,
                    );
                }
            }
            self.text(17., h - 284., 14., INK, "Faces");
        }
        let list_y = h - b.list_top();
        for (i, title) in ["ID", "Thing", "Name", "Faces"].into_iter().enumerate() {
            let selected = b.query.sort == i;
            let width = (w - 27.) / 4.;
            let rect = Rect::new(16. + width * i as f64, list_y + 38., width - 5., 27.);
            self.button(rect, Action::Sort(i), title, selected);
            if selected {
                // The bundled font lacks arrow glyphs.
                let x = rect.x + rect.width - 9.;
                let y = rect.y + rect.height / 2.;
                let dy = if b.query.descending { -2.5 } else { 2.5 };
                self.ctx.set_fill_color(color(WHITE));
                self.ctx.begin_path();
                self.ctx.move_to(x - 3.5, y - dy);
                self.ctx.line_to(x + 3.5, y - dy);
                self.ctx.line_to(x, y + dy);
                self.ctx.fill();
            }
        }
        self.text(
            17.,
            list_y + 20.,
            14.,
            MUTED,
            &format!("{} models", b.results.len()),
        );
        if short {
            self.button(
                Rect::new(w - 84., list_y + 8., 68., 24.),
                Action::Reset,
                "Reset",
                false,
            );
        }
        if b.results.is_empty() {
            self.text(
                17.,
                list_y - 23.,
                14.,
                INK,
                "No matches. Try resetting the filters.",
            );
        }
        for (row, &i) in b.results.iter().skip(b.first).take(b.rows()).enumerate() {
            let m = &b.models[i];
            let y = list_y - (row + 1) as f64 * ROW;
            let rect = Rect::new(9., y, w - 18., ROW - 2.);
            let selected = b.selected == Some(i);
            self.hits.push((rect, Action::Select(i)));
            if selected || rect.contains(self.mouse) {
                self.panel(rect, 6., if selected { 0xd3eeeb } else { SOFT });
                if selected {
                    self.panel(Rect::new(9., y + 6., 4., ROW - 14.), 2., TEAL);
                }
            }
            self.label(
                21.,
                y + 31.,
                w - 40.,
                15.,
                if selected { TEAL } else { INK },
                &m.name,
            );
            self.text(
                21.,
                y + 13.,
                12.,
                MUTED,
                &format!(
                    "#{}    /    {}    /    {} faces",
                    m.id,
                    m.format.to_uppercase(),
                    m.faces
                ),
            );
        }
        let end = (b.first + b.rows()).min(b.results.len());
        if b.first > 0 {
            self.button(
                Rect::new(14., 10., 74., 28.),
                Action::Page(-1),
                "Previous",
                false,
            );
        }
        if end > 0 {
            self.text(
                w / 2. - 43.,
                24.,
                13.,
                MUTED,
                &format!("{} - {}", b.first + 1, end),
            );
        }
        if end < b.results.len() {
            self.button(
                Rect::new(w - 88., 10., 74., 28.),
                Action::Page(1),
                "Next",
                false,
            );
        }
    }
    fn viewer(&mut self, b: &mut Browser) {
        let r = b.viewport();
        let x = r.x;
        let w = r.width;
        let h = b.bounds.height;
        let small = b.compact();
        self.panel(Rect::new(x, 0., w, h), 0., WHITE);
        self.panel(r, 0., 0xe8f0f2);
        if small {
            self.button(
                Rect::new(x + 8., h - 48., 74., 30.),
                Action::Browse,
                "Models",
                false,
            );
        } else if w >= 660. {
            self.text(x + 22., h - 33., 16., INK, "3D preview");
        }
        let end = x + w - 10.;
        // Two rows on narrow windows leave room for the Models button.
        let cols = if w < 560. { 5 } else { ViewAction::ALL.len() };
        let space = (w - if small { 98. } else { 20. }).max(1.);
        let slot = (space / cols as f64).min(59.);
        for (i, action) in ViewAction::ALL.into_iter().enumerate() {
            let right = end - (cols - i % cols) as f64 * slot;
            let label = if action == ViewAction::Trackball {
                "Free"
            } else {
                action.label()
            };
            self.button(
                Rect::new(right, h - 48. - (i / cols) as f64 * 35., slot - 3., 30.),
                Action::View(action),
                label,
                action.active(&b.viewer),
            );
        }
        let Some(i) = b.selected else {
            self.text(
                x + 23.,
                r.y + r.height / 2.,
                17.,
                MUTED,
                "Select a model to preview",
            );
            return;
        };
        let m = &b.models[i];
        if b.pending.is_some() {
            self.text(
                x + w / 2. - 64.,
                r.y + r.height / 2.,
                17.,
                MUTED,
                "Loading mesh...",
            );
        } else if let Some(error) = &b.error {
            self.label(
                x + 20.,
                r.y + r.height / 2. + 24.,
                w - 40.,
                14.,
                0x8b3231,
                error,
            );
            self.button(
                Rect::new(x + 20., r.y + r.height / 2. - 26., 84., 32.),
                Action::Retry,
                "Retry",
                true,
            );
        } else {
            b.viewer.paint(self.ctx, r);
            if !small {
                self.text(x + 22., r.y + 18., 12., MUTED, b.viewer.navigation.hint());
            }
        }
        let top = r.y;
        self.label(x + 18., top - 24., w - 166., 19., INK, &m.name);
        if b.bytes.is_some() {
            self.button(
                Rect::new(end - 132., top - 40., 132., 31.),
                Action::Download,
                &format!("Download {}", m.format.to_uppercase()),
                true,
            );
        }
        self.label(
            x + 18.,
            top - 54.,
            w - 32.,
            14.,
            MUTED,
            &format!(
                "#{}    /    {} faces    /    {} vertices",
                m.id, m.faces, m.vertices
            ),
        );
        let columns = if w >= 690. {
            4
        } else if w >= 460. {
            3
        } else {
            2
        };
        let spacing = (w - 24.) / columns as f64;
        for (k, (name, flag)) in FILTERS
            .into_iter()
            .zip(m.flags())
            .chain([
                ("Duplicates", m.duplicated_faces),
                ("Degenerate", m.degenerate_faces),
            ])
            .enumerate()
        {
            let left = x + 18. + (k % columns) as f64 * spacing;
            let y = top - 81. - (k / columns) as f64 * 20.;
            self.label(
                left,
                y,
                spacing - 3.,
                13.,
                INK,
                &format!("{name}  {}", if flag { "Yes" } else { "No" }),
            );
        }
        if let Some(result) = &m.weld_result {
            self.label(
                x + 18. + (7 % columns) as f64 * spacing,
                top - 81. - (7 / columns) as f64 * 20.,
                spacing - 3.,
                13.,
                TEAL,
                &format!("Weld  {result}"),
            );
        }
        self.button(
            Rect::new(x + 16., 9., 130., 27.),
            Action::Thing,
            &format!("Thing {}", m.thing_id),
            false,
        );
        let license = if w < 460. {
            m.license
                .replace("Creative Commons - ", "CC ")
                .replace("Attribution", "BY")
                .replace(" - Non-Commercial", "-NC")
                .replace(" - Share Alike", "-SA")
                .replace(" - No Derivatives", "-ND")
        } else {
            m.license.clone()
        };
        self.label(
            x + 156.,
            22.,
            w - 167.,
            12.,
            MUTED,
            if b.notice.is_empty() {
                &license
            } else {
                &b.notice
            },
        );
    }
}

pub fn draw(b: &mut Browser, ctx: &mut dyn DrawCtx) -> Vec<(Rect, Action)> {
    let mut ui = Ui {
        ctx,
        hits: Vec::new(),
        mouse: b.mouse,
    };
    if !b.compact() || !b.browsing {
        ui.viewer(b);
    }
    if b.show_sidebar() {
        ui.sidebar(b);
    }
    ui.hits
}
