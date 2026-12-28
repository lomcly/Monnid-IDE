use super::tokens::{self, Palette};
use crate::assist::Assist;
use iced::{
    Color, Point, Rectangle, Renderer, Size,
    advanced::{
        Renderer as _, renderer,
        text::{self, Renderer as _},
    },
    alignment,
};

const ROW: f32 = 25.;
pub fn first(a: &Assist) -> usize {
    a.selected.saturating_sub(6)
}
pub fn hit(a: &Assist, c: iced::mouse::Cursor) -> Option<usize> {
    let p = c.position_in(a.popup.get()?)?;
    let i = (p.y - 3.).max(0.) / ROW;
    let index = first(a) + i as usize;
    (index < a.choices.len()).then_some(index)
}
fn label(r: &mut Renderer, s: &str, pos: Point, width: f32, color: Color, clip: Rectangle) {
    if width < 8. {
        return;
    }
    let n = (width / 7.8) as usize;
    let content = if s.chars().count() > n {
        format!(
            "{}…",
            s.chars().take(n.saturating_sub(1)).collect::<String>()
        )
    } else {
        s.to_owned()
    };
    r.fill_text(
        text::Text {
            content,
            bounds: Size::new(width, ROW),
            size: 13.into(),
            line_height: text::LineHeight::Absolute(ROW.into()),
            font: tokens::CODE,
            align_x: text::Alignment::Left,
            align_y: alignment::Vertical::Top,
            shaping: text::Shaping::Basic,
            wrapping: text::Wrapping::None,
        },
        pos,
        color,
        clip,
    );
}
pub fn draw(
    a: &Assist,
    p: Palette,
    r: &mut Renderer,
    area: Rectangle,
    anchor: Point,
    c: iced::mouse::Cursor,
) {
    let width = 408f32.min(area.width - 12.);
    let height = a.choices.len().min(7) as f32 * ROW + 6.;
    if width < 100. || a.choices.is_empty() {
        a.popup.set(None);
        return;
    }
    let x = anchor
        .x
        .min(area.x + area.width - width - 5.)
        .max(area.x + 4.);
    let y = if anchor.y + height > area.y + area.height {
        (anchor.y - height - 26.).max(area.y)
    } else {
        anchor.y
    };
    let b = Rectangle {
        x,
        y,
        width,
        height,
    };
    a.popup.set(Some(b));
    r.start_layer(area);
    r.fill_quad(
        renderer::Quad {
            bounds: b,
            border: iced::Border::default()
                .color(p.border_strong)
                .rounded(4)
                .width(1),
            shadow: iced::Shadow {
                color: Color::from_rgba(0., 0., 0., 0.35),
                offset: iced::Vector::new(0., 3.),
                blur_radius: 9.,
            },
            ..Default::default()
        },
        p.surface_raised,
    );
    for (idx, item) in a.choices.iter().enumerate().skip(first(a)).take(7) {
        let top = y + 3. + (idx - first(a)) as f32 * ROW;
        let row = Rectangle {
            x: x + 3.,
            y: top,
            width: width - 6.,
            height: ROW,
        };
        if idx == a.selected || c.is_over(row) {
            r.fill_quad(
                renderer::Quad {
                    bounds: row,
                    ..Default::default()
                },
                if idx == a.selected {
                    p.selection
                } else {
                    p.surface_hover
                },
            );
            if idx == a.selected {
                r.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle { width: 2., ..row },
                        ..Default::default()
                    },
                    p.focus,
                );
            }
        }
        let (sigil, color) = match item.kind {
            2 | 3 => ("fn", p.orange),
            5 | 10 => ("·f", p.success),
            7 | 8 | 13 | 22 => ("T", p.warning),
            14 => ("kw", p.accent),
            _ => ("v", p.information),
        };
        label(r, sigil, Point::new(x + 11., top), 22., color, b);
        let main = (width * 0.53).max(90.).min(width - 45.);
        label(
            r,
            &item.label,
            Point::new(x + 37., top),
            main,
            p.text_primary,
            b,
        );
        label(
            r,
            &item.detail.replace('\n', " "),
            Point::new(x + main + 43., top),
            width - main - 51.,
            p.text_secondary,
            b,
        );
    }
    r.end_layer();
}

pub fn diagnostic(
    p: Palette,
    r: &mut Renderer,
    area: Rectangle,
    anchor: Point,
    issue: &crate::analysis::Issue,
) {
    let color = match issue.severity {
        1 => p.error,
        2 => p.warning,
        _ => p.information,
    };
    let msg = format!("{}  {}", issue.code, issue.message);
    let width = (area.width - 12.)
        .min(620.)
        .min(34. + msg.chars().count() as f32 * 7.8);
    if width < 60. {
        return;
    }
    let x = anchor
        .x
        .min(area.x + area.width - width - 5.)
        .max(area.x + 4.);
    let y = if anchor.y - 40. >= area.y {
        anchor.y - 40.
    } else {
        anchor.y + 27.
    };
    let b = Rectangle {
        x,
        y,
        width,
        height: 34.,
    };
    r.start_layer(area);
    r.fill_quad(
        renderer::Quad {
            bounds: b,
            border: iced::Border::default()
                .color(p.border_strong)
                .rounded(3)
                .width(1),
            ..Default::default()
        },
        p.surface_raised,
    );
    r.fill_quad(
        renderer::Quad {
            bounds: Rectangle { width: 3., ..b },
            ..Default::default()
        },
        color,
    );
    label(
        r,
        &msg,
        Point::new(x + 12., y + 4.),
        width - 20.,
        p.text_primary,
        b,
    );
    r.end_layer();
}
