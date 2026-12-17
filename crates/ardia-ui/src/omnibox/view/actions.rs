use ardia_theme::tokens::{TypeSize, popover_width, space};
use gpui::{
    AnyElement, IntoElement, MouseButton, ParentElement, Pixels, Point, SharedString, Styled,
    anchored, deferred, div, point, prelude::*,
};

use crate::msg::Msg;
use crate::omnibox::row_actions::{RowActionsMsg, row_title};
use crate::omnibox::{CommandPanel, PanelMsg};
use crate::primitives::a11y::{Accessible, Role};
use crate::primitives::controls::{MenuRow, field_box, popover, separator};
use crate::primitives::icons::{Icon, icon};
use crate::scale::px;
use crate::window::chrome::Chrome;

pub const GAP: f32 = 8.0;
const MARGIN: f32 = 8.0;
const SEARCH_GLYPH: f32 = 12.0;

pub fn anchor(left: f32, top: f32, width: f32) -> Point<Pixels> {
    point(gpui::px(left + width + GAP), gpui::px(top))
}

pub fn panel(c: &Chrome, panel: &CommandPanel, at: Point<Pixels>) -> Option<AnyElement> {
    let state = panel.row_actions.as_ref()?;
    let (_, row) = panel.actions_row()?;
    let lines = state.shown(&panel.action_lines());
    let chosen = state.selected.min(lines.len().saturating_sub(1));
    let subject = SharedString::from(row_title(row));
    let query = state.query.clone();
    let p = c.p;
    let close = c.emit.clone();
    let mut rows: Vec<AnyElement> = Vec::new();
    let mut last_group = None;
    for (at, line) in lines.iter().enumerate() {
        if query.is_empty() && last_group.is_some_and(|g| g != line.group) {
            rows.push(separator(p).into_any_element());
        }
        last_group = Some(line.group);
        let run = c.emit.clone();
        let hover = c.emit.clone();
        let action = line.action;
        let mut row = MenuRow::new(("command-row-action", at), line.title, p)
            .icon(line.icon)
            .selected(at == chosen)
            .destructive(line.destructive)
            .on_click(move |_, window, cx| {
                run.send(
                    Msg::Panel(PanelMsg::RowActions(RowActionsMsg::Run(action))),
                    window,
                    cx,
                )
            });
        if let Some(keys) = line.keys {
            row = row.trailing(keys);
        }
        rows.push(
            div()
                .id(("command-row-action-hover", at))
                .on_hover(move |over, window, cx| {
                    if *over {
                        hover.send(
                            Msg::Panel(PanelMsg::RowActions(RowActionsMsg::Hover(at))),
                            window,
                            cx,
                        );
                    }
                })
                .child(row)
                .into_any_element(),
        );
    }
    let field = field_box(p)
        .debug_selector(|| "command-row-actions-search".into())
        .mx(px(space::M))
        .gap(px(space::S))
        .text_size(px(TypeSize::Body.points()))
        .child(icon(Icon::Search, SEARCH_GLYPH, p.text_secondary))
        .child(div().flex_1().min_w_0().child(panel.action_input.clone()));
    let caption = div()
        .px(px(space::L))
        .pt(px(space::XS))
        .pb(px(space::XS))
        .text_size(px(TypeSize::Caption.points()))
        .text_color(p.text_secondary)
        .truncate()
        .child(subject.clone());
    let body = popover("command-row-actions", p.glass, popover_width::S, p)
        .debug_selector(|| "command-row-actions".into())
        .a11y(Role::Menu, format!("Actions for {subject}"))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(field)
        .child(caption)
        .child(separator(p))
        .when(rows.is_empty(), |this| {
            this.child(
                div()
                    .px(px(space::L))
                    .py(px(space::M))
                    .text_size(px(TypeSize::Body.points()))
                    .text_color(p.text_secondary)
                    .child(SharedString::new_static("No matching actions")),
            )
        })
        .children(rows);
    Some(
        div()
            .child(
                deferred(
                    div()
                        .id("command-row-actions-catcher")
                        .absolute()
                        .size(px(100_000.))
                        .left(px(-50_000.))
                        .top(px(-50_000.))
                        .occlude()
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            close.send(
                                Msg::Panel(PanelMsg::RowActions(RowActionsMsg::Close)),
                                window,
                                cx,
                            );
                        }),
                )
                .with_priority(2),
            )
            .child(
                deferred(
                    anchored()
                        .position(at)
                        .snap_to_window_with_margin(gpui::px(MARGIN))
                        .child(body),
                )
                .with_priority(3),
            )
            .into_any_element(),
    )
}
