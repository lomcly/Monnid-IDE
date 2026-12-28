use super::{
    Msg,
    tokens::{self, Palette},
};
use iced::advanced::Renderer as _;
use iced::{
    Background, Color, Event, Font, Length, Pixels, Point, Rectangle, Renderer, Size, Theme,
    Transformation,
    advanced::{
        Clipboard, Layout, Shell, Widget, graphics, image, layout, mouse, renderer,
        text::{self, Renderer as _},
        widget::{Operation, Tree, tree},
    },
    alignment,
};

type Draw = Box<dyn FnOnce(&mut Renderer)>;

// TextEditor owns the shaped buffer. Decorate its draw pass so numbers and guides
// follow the exact visible layout, including soft wraps and fractional scrolling.
pub struct Pass {
    draws: Vec<Draw>,
    issues: std::sync::Arc<Vec<crate::analysis::Issue>>,
    column: usize,
    anchor: Option<Point>,
    mouse: Option<Point>,
    hover: Option<(Point, usize)>,
    palette: Palette,
    line: usize,
    font: f32,
    gutter: f32,
    empty: bool,
    query: String,
    selected: Option<(usize, usize)>,
}

impl Pass {
    fn quad(&mut self, bounds: Rectangle, color: Color) {
        self.fill_quad(
            renderer::Quad {
                bounds,
                ..Default::default()
            },
            color,
        );
    }
    fn number(&mut self, index: usize, origin: Point, height: f32, clip: Rectangle) {
        let color = if index == self.line {
            self.palette.accent
        } else {
            self.palette.gutter
        };
        let size = (self.font - 2.).max(10.);
        let label = text::Text {
            content: (index + 1).to_string(),
            bounds: Size::new(self.gutter - 16., height),
            size: Pixels(size),
            line_height: text::LineHeight::Absolute(Pixels(height)),
            font: tokens::CODE,
            align_x: text::Alignment::Right,
            align_y: alignment::Vertical::Top,
            shaping: text::Shaping::Basic,
            wrapping: text::Wrapping::None,
        };
        self.fill_text(label, Point::new(origin.x - 18., origin.y), color, clip);
    }
    fn gutter(&mut self, editor: &graphics::text::Editor, pos: Point, clip: Rectangle) {
        let left = pos.x - self.gutter;
        let viewport = Rectangle {
            x: left,
            width: clip.width + self.gutter,
            ..clip
        };

        let mut prev = None;
        let query = std::mem::take(&mut self.query);
        for run in editor.buffer().layout_runs() {
            let top = pos.y + run.line_top;
            let y = top.max(clip.y);
            let visible_height = ((top + run.line_height).min(clip.y + clip.height) - y).max(0.);
            if visible_height == 0. {
                continue;
            }
            if run.line_i == self.line {
                self.quad(
                    Rectangle {
                        x: left,
                        y,
                        width: viewport.width,
                        height: visible_height,
                    },
                    self.palette.active_line,
                );
            }
            if run.line_i == self.line && run.glyphs.first().is_none_or(|g| g.start <= self.column)
            {
                let x = run
                    .glyphs
                    .iter()
                    .find(|g| g.start >= self.column)
                    .map_or_else(|| run.glyphs.last().map_or(0., |g| g.x + g.w), |g| g.x);
                self.anchor = Some(Point::new(pos.x + x, top + run.line_height + 2.));
            }
            let rows = self.issues.clone();
            let start = rows.partition_point(|d| d.line < run.line_i);
            for (i, issue) in rows[start..]
                .iter()
                .take_while(|d| d.line == run.line_i)
                .enumerate()
            {
                let color = match issue.severity {
                    1 => self.palette.error,
                    2 => self.palette.warning,
                    _ => self.palette.information,
                };
                if prev != Some(run.line_i) {
                    self.quad(
                        Rectangle {
                            x: left + 5.,
                            y: y + 3.,
                            width: 3.,
                            height: (visible_height - 6.).max(0.),
                        },
                        color,
                    )
                }
                let mut glyphs = run
                    .glyphs
                    .iter()
                    .filter(|g| g.end > issue.start && g.start < issue.end.max(issue.start + 1));
                let (x, end) = if let Some(first) = glyphs.next() {
                    (
                        first.x,
                        glyphs.next_back().map_or(first.x + first.w, |g| g.x + g.w),
                    )
                } else if issue.start == run.text.len()
                    && run.glyphs.last().is_none_or(|g| g.end == issue.start)
                {
                    (run.line_w, run.line_w + 8.)
                } else {
                    continue;
                };
                if self.mouse.is_some_and(|pt| {
                    pt.y >= y
                        && pt.y < y + visible_height
                        && ((pt.x >= pos.x + x && pt.x <= pos.x + end) || pt.x < pos.x)
                }) {
                    self.hover = Some((Point::new(pos.x + x, y), start + i));
                }
                if visible_height > 5. {
                    let mut x = pos.x + x;
                    let mut up = false;
                    while x < pos.x + end {
                        self.quad(
                            Rectangle {
                                x,
                                y: y + visible_height - if up { 4. } else { 2.5 },
                                width: 2.,
                                height: 1.65,
                            },
                            color,
                        );
                        up = !up;
                        x += 2.;
                    }
                }
            }
            if !query.is_empty() {
                let mut glyphs = run.glyphs.iter().peekable();
                for (start, _) in run.text.match_indices(&query) {
                    while glyphs.next_if(|g| g.end <= start).is_some() {}
                    let Some(first) = glyphs.peek() else { break };
                    let x = first.x;
                    let mut end = x;
                    while let Some(g) = glyphs.next_if(|g| g.start < start + query.len()) {
                        end = end.max(g.x + g.w);
                    }
                    if end > x {
                        let color = if self.selected == Some((run.line_i, start)) {
                            self.palette.focus.scale_alpha(0.42)
                        } else {
                            self.palette.warning.scale_alpha(0.24)
                        };
                        self.quad(
                            Rectangle {
                                x: pos.x + x,
                                y,
                                width: end - x,
                                height: visible_height,
                            },
                            color,
                        );
                    }
                }
            }
            if prev != Some(run.line_i) && run.glyphs.first().is_none_or(|g| g.start == 0) {
                self.number(
                    run.line_i,
                    Point::new(pos.x, top),
                    run.line_height,
                    viewport,
                );
                for glyph in run.glyphs.iter().take_while(|g| {
                    run.text
                        .get(g.start..g.end)
                        .is_some_and(|s| s == " " || s == "\t")
                }) {
                    if glyph.start % 4 == 0 {
                        self.quad(
                            Rectangle {
                                x: pos.x + glyph.x,
                                y,
                                width: 1.,
                                height: visible_height,
                            },
                            self.palette.guide,
                        );
                    }
                }
            }
            prev = Some(run.line_i);
        }
    }
}
impl renderer::Renderer for Pass {
    fn start_layer(&mut self, b: Rectangle) {
        self.draws.push(Box::new(move |r| r.start_layer(b)))
    }
    fn end_layer(&mut self) {
        self.draws.push(Box::new(|r| r.end_layer()))
    }
    fn start_transformation(&mut self, t: Transformation) {
        self.draws
            .push(Box::new(move |r| r.start_transformation(t)))
    }
    fn end_transformation(&mut self) {
        self.draws.push(Box::new(|r| r.end_transformation()))
    }
    fn fill_quad(&mut self, q: renderer::Quad, bg: impl Into<Background>) {
        let bg = bg.into();
        self.draws.push(Box::new(move |r| r.fill_quad(q, bg)));
        if self.empty && self.draws.len() == 1 {
            let bounds = q.bounds;
            let h = tokens::line_height(self.font as u16);
            self.quad(
                Rectangle {
                    x: bounds.x,
                    y: bounds.y + 10.,
                    width: bounds.width,
                    height: h,
                },
                self.palette.active_line,
            );
            self.number(
                0,
                Point::new(bounds.x + self.gutter, bounds.y + 10.),
                h,
                bounds,
            );
        }
    }
    fn reset(&mut self, bounds: Rectangle) {
        self.draws.clear();
        self.draws.push(Box::new(move |r| r.reset(bounds)))
    }
    fn allocate_image(
        &mut self,
        handle: &image::Handle,
        cb: impl FnOnce(Result<image::Allocation, image::Error>) + Send + 'static,
    ) {
        let handle = handle.clone();
        self.draws
            .push(Box::new(move |r| r.allocate_image(&handle, cb)))
    }
}
impl text::Renderer for Pass {
    type Font = Font;
    type Paragraph = graphics::text::Paragraph;
    type Editor = graphics::text::Editor;
    const ICON_FONT: Font = Renderer::ICON_FONT;
    const CHECKMARK_ICON: char = Renderer::CHECKMARK_ICON;
    const ARROW_DOWN_ICON: char = Renderer::ARROW_DOWN_ICON;
    const SCROLL_DOWN_ICON: char = Renderer::SCROLL_DOWN_ICON;
    const SCROLL_UP_ICON: char = Renderer::SCROLL_UP_ICON;
    const SCROLL_LEFT_ICON: char = Renderer::SCROLL_LEFT_ICON;
    const SCROLL_RIGHT_ICON: char = Renderer::SCROLL_RIGHT_ICON;
    const ICED_LOGO: char = Renderer::ICED_LOGO;
    fn default_font(&self) -> Font {
        tokens::CODE
    }
    fn default_size(&self) -> Pixels {
        self.font.into()
    }
    fn fill_paragraph(&mut self, t: &Self::Paragraph, pos: Point, c: Color, clip: Rectangle) {
        let weak = t.downgrade();
        self.draws.push(Box::new(move |r| {
            if let Some(t) = weak.upgrade() {
                r.fill_paragraph(&t, pos, c, clip)
            }
        }))
    }
    fn fill_editor(&mut self, t: &Self::Editor, pos: Point, c: Color, clip: Rectangle) {
        self.gutter(t, pos, clip);
        let weak = t.downgrade();
        self.draws.push(Box::new(move |r| {
            if let Some(t) = weak.upgrade() {
                r.fill_editor(&t, pos, c, clip)
            }
        }))
    }
    fn fill_text(&mut self, t: text::Text, pos: Point, c: Color, clip: Rectangle) {
        self.draws
            .push(Box::new(move |r| r.fill_text(t, pos, c, clip)))
    }
}

pub struct CodeView<'a, W> {
    pub assist: &'a crate::assist::Assist,
    pub column: usize,
    pub inner: W,
    pub palette: Palette,
    pub line: usize,
    pub font: f32,
    pub gutter: f32,
    pub empty: bool,
    pub query: String,
    pub selected: Option<(usize, usize)>,
}
impl<W> CodeView<'_, W> {
    fn pass(&self) -> Pass {
        Pass {
            draws: vec![],
            issues: self.assist.issues.clone(),
            column: self.column,
            anchor: None,
            mouse: None,
            hover: None,
            palette: self.palette,
            line: self.line,
            font: self.font,
            gutter: self.gutter,
            empty: self.empty,
            query: String::new(),
            selected: self.selected,
        }
    }
}
impl<W: Widget<Msg, Theme, Pass>> Widget<Msg, Theme, Renderer> for CodeView<'_, W> {
    fn size(&self) -> Size<Length> {
        self.inner.size()
    }
    fn tag(&self) -> tree::Tag {
        self.inner.tag()
    }
    fn state(&self) -> tree::State {
        self.inner.state()
    }
    fn layout(&mut self, t: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        self.inner.layout(t, &self.pass(), limits)
    }
    fn operate(&mut self, t: &mut Tree, l: Layout<'_>, _: &Renderer, op: &mut dyn Operation) {
        self.inner.operate(t, l, &self.pass(), op)
    }
    fn update(
        &mut self,
        t: &mut Tree,
        event: &Event,
        l: Layout<'_>,
        c: mouse::Cursor,
        _: &Renderer,
        clipboard: &mut dyn Clipboard,
        s: &mut Shell<'_, Msg>,
        v: &Rectangle,
    ) {
        if !self.assist.issues.is_empty()
            && matches!(
                event,
                Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft)
            )
        {
            s.request_redraw();
        }
        if let Some(i) = super::suggestions::hit(self.assist, c) {
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                    s.publish(Msg::Accept(i));
                    s.capture_event();
                    return;
                }
                Event::Mouse(mouse::Event::CursorMoved { .. }) => s.request_redraw(),
                Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                    let (mouse::ScrollDelta::Lines { y, .. }
                    | mouse::ScrollDelta::Pixels { y, .. }) = delta;
                    s.publish(Msg::SuggestMove(if *y > 0. { -1 } else { 1 }));
                    s.capture_event();
                    return;
                }
                _ => {}
            }
        }
        self.inner
            .update(t, event, l, c, &self.pass(), clipboard, s, v)
    }
    fn mouse_interaction(
        &self,
        t: &Tree,
        l: Layout<'_>,
        c: mouse::Cursor,
        v: &Rectangle,
        _: &Renderer,
    ) -> mouse::Interaction {
        if super::suggestions::hit(self.assist, c).is_some() {
            return mouse::Interaction::Pointer;
        }
        self.inner.mouse_interaction(t, l, c, v, &self.pass())
    }
    fn draw(
        &self,
        t: &Tree,
        r: &mut Renderer,
        theme: &Theme,
        s: &renderer::Style,
        l: Layout<'_>,
        c: mouse::Cursor,
        v: &Rectangle,
    ) {
        let mut pass = self.pass();
        pass.mouse = c.position_over(l.bounds());
        pass.query.clone_from(&self.query);
        self.inner.draw(t, &mut pass, theme, s, l, c, v);
        for draw in pass.draws {
            draw(r)
        }
        if self.assist.choices.is_empty()
            && let Some((pt, i)) = pass.hover
        {
            super::suggestions::diagnostic(self.palette, r, l.bounds(), pt, &self.assist.issues[i]);
        }
        super::suggestions::draw(
            self.assist,
            self.palette,
            r,
            l.bounds(),
            pass.anchor
                .unwrap_or(Point::new(l.bounds().x + self.gutter, l.bounds().y + 32.)),
            c,
        );
    }
}
