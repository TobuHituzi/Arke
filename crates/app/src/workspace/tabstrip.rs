// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Tabs on top when they don't all fit (#533, #541): how narrow a tab gets before the strip
//! scrolls, the close button that only takes room from the title where it shows, and the scroll
//! buttons at the ends of the strip that show there are more tabs and step to them. With the tabs
//! in the title bar (`workspace/title_bar.rs`) they shrink further, to their icon, and an "All
//! tabs" list takes the place of the scroll buttons; what else the row leaves out to keep its
//! drag area is [`title_fold`]'s.
//!
//! Everything here reads what the strip's scroll handle already holds from the last layout (its
//! bounds, offset, largest offset and the tabs' places); the title row only measures the parts
//! of it that don't depend on the tabs ([`TitleCells`]).

use std::ops::Range;
use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Context, Pixels, Point, ScrollDelta, ScrollEvent, ScrollHandle,
    Window, canvas, div, point, prelude::*, px, svg,
};
use rust_i18n::t;

use super::Workspace;
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::theme;

/// The narrowest an unpinned tab shrinks to (logical pixels at 100%) before tabs wrap onto a
/// second row. Small enough for a compact multi-row strip, while keeping an icon and a few
/// characters of the title readable.
pub(super) const TAB_MIN_W: f32 = 80.;

/// The natural width of an unpinned tab before the strip shrinks them.
pub(super) const TAB_NATURAL_W: f32 = 200.;

/// The narrowest a tab in the title bar gets (logical pixels at 100%) before the "All tabs"
/// button shows (U-2-4): its icon and, on the active one, its close button.
pub(super) const TITLE_TAB_MIN_W: f32 = 56.;

/// The width of a pinned tab on top (logical pixels at 100%).
pub(super) const PINNED_TAB_W: f32 = 132.;

/// The least room the title bar keeps empty to drag the window by, with the tabs in it: about a
/// button and a half, enough to grab the window. The tabs take the rest at their normal width
/// before they shrink.
pub(super) fn drag_min() -> Pixels {
    theme::scaled_px(48.)
}

/// The title row's room besides its controls, with the tabs in it: the drag spaces at its start
/// and between its groups.
pub(super) fn title_chrome() -> Pixels {
    theme::s_8() + theme::s_4() * 2.
}

/// What rounding may leave of an offset at either end.
const EDGE: Pixels = px(0.5);

/// Where the title row with the tabs in it was laid out last (`workspace/title_bar.rs`): the
/// row, the navigation group and what follows the drag area (the operations and window
/// buttons). None of them depends on the tabs, so the row settles at once.
#[derive(Clone, Default)]
pub(super) struct TitleCells {
    /// The whole row.
    pub(super) row: Rc<std::cell::Cell<Pixels>>,
    /// The operations button, the window buttons and the space after them.
    pub(super) tail: Rc<std::cell::Cell<Pixels>>,
}

/// Which of the title row's buttons stay on it, with the tabs in the title bar: the rest goes
/// into the "All tabs" list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct TitleFold {
    /// "+", right after the tabs.
    pub(super) new_tab: bool,
}

impl TitleFold {
    /// It keeps its place: the "All tabs" list has the tabs alone (the strip on a row of its own,
    /// the stack in the sidebar).
    pub(super) const KEPT: Self = Self { new_tab: true };
}

/// What the title row keeps (`row` wide; `fixed`: its controls that always stay, the navigation
/// group and the operations and window buttons, with the spaces between). The tabs give way
/// first, down to nothing beside the "All tabs" button (`list`); then "+" (`new_tab`) goes into
/// that list, so the drag area keeps `drag`. Before the row was laid out (`row` zero) it stays.
pub(super) fn title_fold(
    row: Pixels,
    fixed: Pixels,
    new_tab: Pixels,
    list: Pixels,
    drag: Pixels,
) -> TitleFold {
    TitleFold {
        new_tab: row <= Pixels::ZERO || fixed + list + drag + new_tab <= row,
    }
}

/// Records the width of the element it's drawn in (which must be `relative`); draws once more
/// when it changes.
pub(super) fn measure_width(cell: &Rc<std::cell::Cell<Pixels>>) -> AnyElement {
    let cell = Rc::clone(cell);
    canvas(
        move |b, window, _| {
            if cell.replace(b.size.width) != b.size.width {
                crate::redraw::after_this_frame(window);
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

/// The room the close button takes at the end of a tab when it shows: the button and the gap
/// before it.
pub(super) fn close_room() -> Pixels {
    theme::s_20() + theme::s_2()
}

/// Lays out tab widths in the strip of `available` width. Tabs shrink from their natural width
/// down to their minimum on one row first; when even their minimum widths don't fit, they wrap
/// into rows, filling each row greedily with tabs at their minimum widths and then widening them
/// back toward natural widths within the row. Returns one vector of widths per row.
pub(super) fn layout_tabs(
    available: Pixels,
    tabs: &[(Pixels, Pixels)],
    gap: Pixels,
) -> Vec<Vec<Pixels>> {
    if tabs.is_empty() {
        return Vec::new();
    }
    let fit_row = |row: &[(Pixels, Pixels)]| -> Vec<Pixels> {
        let natural = row.iter().map(|(n, _)| *n).sum::<Pixels>();
        let minimum = row.iter().map(|(_, m)| *m).sum::<Pixels>();
        let gaps = gap * (row.len().saturating_sub(1) as f32);
        if natural + gaps <= available + px(0.01) {
            return row.iter().map(|(n, _)| *n).collect();
        }
        if minimum + gaps >= available {
            return row.iter().map(|(_, m)| *m).collect();
        }
        let deficit = natural + gaps - available;
        let slack = natural - minimum;
        let keep = if slack > Pixels::ZERO {
            ((slack - deficit) / slack).clamp(0., 1.)
        } else {
            0.
        };
        row.iter()
            .map(|(n, m)| *m + (*n - *m) * keep)
            .collect()
    };
    let natural = tabs.iter().map(|(n, _)| *n).sum::<Pixels>();
    let minimum = tabs.iter().map(|(_, m)| *m).sum::<Pixels>();
    let gaps = gap * (tabs.len().saturating_sub(1) as f32);
    if natural + gaps <= available + px(0.01) || minimum + gaps <= available + px(0.01) {
        return vec![fit_row(tabs)];
    }
    let mut rows = Vec::new();
    let mut start = 0;
    while start < tabs.len() {
        let mut end = start;
        let mut used = Pixels::ZERO;
        while end < tabs.len() {
            let need = tabs[end].1
                + if end == start {
                    Pixels::ZERO
                } else {
                    gap
                };
            if end > start && used + need > available + px(0.01) {
                break;
            }
            used += need;
            end += 1;
        }
        if end == start {
            end = start + 1;
        }
        rows.push(fit_row(&tabs[start..end]));
        start = end;
    }
    rows
}

/// One of the strips drawn: each pane has its own over it. This is the upstream v0.15.0
/// `StripPart` shape kept as a compatibility shim over the fork's pane model: `side` is the
/// pane (0 left, 1 right), `tabs` are that pane's tab indices, and both panes are always
/// drawn, so `two` is always true and there is no divider line inside a strip.
#[allow(dead_code)]
#[derive(Clone, Debug)]
pub(super) struct StripPart {
    /// 0 the left pane, 1 the right pane.
    pub(super) side: usize,
    /// Its tabs, as indices in that pane.
    pub(super) tabs: Range<usize>,
    /// The other pane has a strip too (always, in this model).
    pub(super) two: bool,
    /// Where on it the right side's tabs start: never, each pane has its own strip.
    pub(super) line_at: Option<usize>,
}

#[allow(dead_code)]
impl StripPart {
    /// Of the right pane.
    pub(super) const fn is_right(&self) -> bool {
        self.side == 1
    }

    /// The last thing on its row: the window's own buttons are at its end.
    pub(super) const fn ends_row(&self) -> bool {
        !self.two || self.side == 1
    }

    /// `name` for the left strip, with "-right" for the right one's parts.
    pub(super) fn selector(&self, name: &str) -> String {
        if self.is_right() {
            format!("{name}-right")
        } else {
            name.to_owned()
        }
    }
}

/// The strip's own state, apart from the sidebar's: tabs on top don't draw the sidebar's tab list.
/// Places on it are counted from its pane's first tab.
#[derive(Default)]
pub(super) struct Strip {
    /// The strip, which scrolls sideways when the tabs don't fit.
    pub(super) scroll: ScrollHandle,
    /// The tab last scrolled into view there (the active one, once each time it changes), and
    /// the strip's width then.
    pub(super) revealed: std::cell::Cell<Option<(usize, Pixels)>>,
    /// The tab on top the pointer rests on (its place), as the strip was last laid out: its
    /// close button shows and takes its room from the title.
    pub(super) hovered: Rc<std::cell::Cell<Option<usize>>>,
    /// Where the title row was laid out, with the tabs in the title bar.
    pub(super) title: TitleCells,
    /// After a tab was closed with the mouse, the width the unpinned tabs keep until the pointer
    /// leaves the strip (#488), as in Chrome: the next tab's close button comes under the
    /// pointer, so several can be closed in a row.
    pub(super) hold: std::cell::Cell<Option<Pixels>>,
    /// Width of the strip's tab area as last laid out (for wrapping tabs onto rows).
    pub(super) tabs_w: Rc<std::cell::Cell<Pixels>>,
    /// Wheel delta built up over the strip, for switching tabs in this pane.
    pub(super) wheel: std::cell::Cell<TabWheel>,
}

/// How far a fractional (trackpad) line delta adds up before one tab is switched.
const WHEEL_FRACTIONAL_LINES: f32 = 3.0;
/// How far a pixel delta (precision touchpad) adds up before one tab is switched.
const WHEEL_TAB_PX: f32 = 48.0;

/// The wheel over a pane's tab strip: one notch switches one tab; fractional or pixel trackpad
/// deltas build up to a threshold first so a flick doesn't fly through the tabs. Positive steps
/// are a wheel down (next tab), negative a wheel up (previous tab).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct TabWheel {
    lines: f32,
    px: f32,
}

impl TabWheel {
    /// Adds `delta`, returning `-1`, `0` or `1`: the one tab to switch to this event. A wheel
    /// notch switches at once and drops what was left over; a trackpad's smaller deltas
    /// accumulate and switch once the threshold is reached, then start over.
    pub(super) fn step(&mut self, delta: ScrollDelta) -> i32 {
        let switch = |y: f32| {
            if y < 0. {
                1
            } else if y > 0. {
                -1
            } else {
                0
            }
        };
        match delta {
            ScrollDelta::Lines(d) => {
                self.px = 0.;
                let y = d.y;
                if y == 0. {
                    return 0;
                }
                // A discrete wheel event: one notch (Windows usually sends 3 lines, X11 3)
                // switches exactly one tab however many lines it carries.
                if y.abs() >= 1. {
                    self.lines = 0.;
                    return switch(y);
                }
                if self.lines != 0. && self.lines.signum() != y.signum() {
                    self.lines = 0.;
                }
                self.lines += y;
                if self.lines.abs() >= WHEEL_FRACTIONAL_LINES {
                    self.lines = 0.;
                    switch(y)
                } else {
                    0
                }
            }
            ScrollDelta::Pixels(d) => {
                self.lines = 0.;
                let y = f32::from(d.y);
                if y == 0. {
                    return 0;
                }
                if self.px != 0. && self.px.signum() != y.signum() {
                    self.px = 0.;
                }
                self.px += y;
                if self.px.abs() >= WHEEL_TAB_PX {
                    self.px = 0.;
                    switch(y)
                } else {
                    0
                }
            }
        }
    }
}

/// Whether the tabs overflow the strip and which ways it can scroll, as last laid out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct StripEdges {
    /// The tabs are wider than the strip: the scroll buttons show.
    pub(super) overflow: bool,
    /// Tabs are cut off at the start (the back button works).
    pub(super) back: bool,
    /// Tabs are cut off at the end (the forward button works).
    pub(super) forward: bool,
}

impl StripEdges {
    /// From the strip's scroll handle.
    pub(super) fn of(scroll: &ScrollHandle) -> Self {
        let max = scroll.max_offset().x;
        let x = scroll.offset().x;
        let overflow = max > EDGE;
        Self {
            overflow,
            back: overflow && x < -EDGE,
            forward: overflow && x > -max + EDGE,
        }
    }
}

/// Where a press on a scroll button moves the strip's offset: the next tab cut off at that end
/// comes fully into view, about one tab's width. `view` is the strip's visible left and right
/// edge, `items` each tab's left and right edge unscrolled, `x` the offset now (0 or less) and
/// `max` the largest scroll.
fn step_to(
    view: (Pixels, Pixels),
    items: &[(Pixels, Pixels)],
    x: Pixels,
    max: Pixels,
    forward: bool,
) -> Pixels {
    let target = if forward {
        items
            .iter()
            .find(|(_, right)| *right + x > view.1 + EDGE)
            .map_or(-max, |(_, right)| view.1 - *right)
    } else {
        items
            .iter()
            .rev()
            .find(|(left, _)| *left + x < view.0 - EDGE)
            .map_or(px(0.), |(left, _)| view.0 - *left)
    };
    target.clamp(-max, px(0.))
}

/// The tab under `mouse` in the strip, if any: only where the strip shows it, not where it is
/// scrolled out of view.
fn tab_at(scroll: &ScrollHandle, mouse: Point<Pixels>) -> Option<usize> {
    if !scroll.bounds().contains(&mouse) {
        return None;
    }
    let at = point(mouse.x - scroll.offset().x, mouse.y);
    (0..scroll.children_count()).find(|&ix| {
        scroll
            .bounds_for_item(ix)
            .is_some_and(|bounds| bounds.contains(&at))
    })
}

/// The tab the pointer rests on, as hover styles count it: not while something is dragged or
/// after a key press.
fn hovered_tab(scroll: &ScrollHandle, window: &Window, cx: &App) -> Option<usize> {
    if cx.has_active_drag() || window.last_input_was_keyboard() {
        return None;
    }
    tab_at(scroll, window.mouse_position())
}

impl Workspace {
    /// The strips there are: one over each pane (compatibility shim, see [`StripPart`]).
    #[allow(dead_code)]
    pub(super) fn strip_parts(&self) -> (StripPart, Option<StripPart>) {
        let part = |side: usize| StripPart {
            side,
            tabs: 0..self.panes[side].tabs.len(),
            two: true,
            line_at: None,
        };
        (part(0), Some(part(1)))
    }

    /// Whether tab `ix` of pane `side` is the one its strip shows: the pane's active tab.
    #[allow(dead_code)]
    pub(super) fn shown_on_strip(&self, side: usize, ix: usize) -> bool {
        ix == self.panes[side].active
    }

    /// A press on the scroll button at one end of pane `side`'s strip.
    fn scroll_strip(&mut self, side: usize, forward: bool, cx: &mut Context<Self>) {
        let scroll = &self.strip[side].scroll;
        let view = scroll.bounds();
        let items: Vec<(Pixels, Pixels)> = (0..scroll.children_count())
            .filter_map(|ix| scroll.bounds_for_item(ix))
            .map(|b| (b.left(), b.right()))
            .collect();
        let offset = scroll.offset();
        let x = step_to(
            (view.left(), view.right()),
            &items,
            offset.x,
            scroll.max_offset().x,
            forward,
        );
        if x != offset.x {
            scroll.set_offset(point(x, offset.y));
            cx.notify();
        }
    }

    /// The scroll button at the start (`forward` false) or the end of the strip, drawn while the
    /// tabs overflow; dimmed once the strip is scrolled all the way that way (#541).
    pub(super) fn strip_scroll_button(
        side: usize,
        forward: bool,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (name, label) = if forward {
            ("strip-scroll-right", t!("sidebar.scroll_tabs_right"))
        } else {
            ("strip-scroll-left", t!("sidebar.scroll_tabs_left"))
        };
        div()
            .id((name, side))
            .debug_selector(|| {
                if side == 1 {
                    format!("{name}-right")
                } else {
                    name.to_owned()
                }
            })
            .a11y_button(label)
            .a11y_disabled(!enabled)
            .w(theme::s_24())
            .h(theme::h_ctl())
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(theme::r_8())
            .when(enabled, |d| {
                d.cursor_pointer()
                    .hover(|s| s.bg(theme::wash_strong()))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.scroll_strip(side, forward, cx);
                    }))
            })
            .child(
                svg()
                    .path(Icon::ChevronRight.path())
                    .size(theme::icon_sm())
                    .when(!forward, |s| {
                        s.with_transformation(gpui::Transformation::rotate(gpui::radians(
                            std::f32::consts::PI,
                        )))
                    })
                    .text_color(if enabled {
                        theme::text_muted()
                    } else {
                        theme::text_disabled()
                    }),
            )
            .into_any_element()
    }

    /// Draws the strip once more when this frame's layout changed what it was drawn from: the
    /// tabs started or stopped overflowing, reached an end (the active tab was scrolled into
    /// view), or another tab is under the pointer. `drawn` is what this frame's buttons were
    /// drawn from. It settles at once: neither depends on what it changes (a hovered tab's title
    /// gives way inside the tab, which keeps its width).
    pub(super) fn strip_watch(&self, side: usize, drawn: StripEdges) -> AnyElement {
        let scroll = self.strip[side].scroll.clone();
        let hovered = Rc::clone(&self.strip[side].hovered);
        let drawn_hover = hovered.get();
        let ids: Vec<u64> = self.panes[side].tabs.iter().map(|t| t.id).collect();
        let layout = Rc::clone(&self.tab_layout);
        canvas(
            move |_, window, cx| {
                let hover = if cx.has_active_drag() || window.last_input_was_keyboard() {
                    None
                } else {
                    let at = window.mouse_position();
                    let slots = layout.borrow();
                    ids.iter().position(|id| {
                        slots
                            .slots
                            .get(id)
                            .is_some_and(|bounds| bounds.contains(&at))
                    })
                };
                if StripEdges::of(&scroll) != drawn || hover != drawn_hover {
                    hovered.set(hover);
                    crate::redraw::after_this_frame(window);
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element()
    }

    /// The width an unpinned tab on top is given (it shrinks from there, see `TAB_MIN_W`): the
    /// width of the tab just closed with the mouse while the pointer stays on the strip (#488),
    /// else the usual one.
    pub(super) fn unpinned_tab_width(&self, side: usize) -> Pixels {
        self.strip[side]
            .hold
            .get()
            .unwrap_or_else(|| theme::scaled_px(TAB_NATURAL_W))
    }

    /// The width of the pinned tab `ix` of pane `side` on top (#1513): what its title needs
    /// beside the icon and the pin, up to a normal tab's width, so a name is whole while the
    /// strip has room and the pin sits by it. It was a fixed width, which cut a name of ten
    /// characters in an empty strip. A split tab and a tab being renamed get the normal width.
    pub(super) fn pinned_tab_width(
        &self,
        side: usize,
        ix: usize,
        window: &Window,
        cx: &App,
    ) -> Pixels {
        let widest = self.unpinned_tab_width(side);
        let sidebar = self.sidebar.read(cx);
        let offset = (side == 1).then(|| self.panes[0].tabs.len()).unwrap_or(0);
        let Some(row) = sidebar.props.tabs.rows.get(offset + ix) else {
            return widest;
        };
        if row.is_split() || sidebar.tab_rename_input(row.id).is_some() {
            return widest;
        }
        let title = row.full_title();
        let text = if title.is_empty() {
            Pixels::ZERO
        } else {
            let run = gpui::TextRun {
                len: title.len(),
                font: theme::ui_font_at(gpui::FontWeight::NORMAL),
                color: gpui::Hsla::default(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            // Pinned tabs are drawn in the smaller size (`TabRow` in `render_tab`).
            window
                .text_system()
                .shape_line(title, theme::fs_13(), &[run], None)
                .width
        };
        // As `render_tab` lays a tab out: the padding, the icon, the title between gaps, the pin.
        let chrome =
            theme::s_8() * 3. + theme::icon() + theme::s_20() + theme::s_6() + theme::s_2();
        (text + chrome).clamp(theme::scaled_px(TITLE_TAB_MIN_W), widest)
    }

    /// The tab `ix` on top is about to be closed with the mouse: the tabs left keep its width.
    /// Closing another one meanwhile keeps the first width, so the strip doesn't creep.
    pub(super) fn hold_tab_widths(&self, side: usize, ix: usize) {
        if self.strip[side].hold.get().is_some() {
            return;
        }
        let width = self.panes[side]
            .tabs
            .get(ix)
            .and_then(|tab| {
                self.tab_layout
                    .borrow()
                    .slots
                    .get(&tab.id)
                    .map(|b| b.size.width)
            })
            .filter(|w| *w > Pixels::ZERO);
        self.strip[side].hold.set(width);
    }

    /// Records the tab area's width when it changes, asking for one more frame to settle the rows.
    pub(super) fn measure_tabs_width(cell: &Rc<std::cell::Cell<Pixels>>) -> AnyElement {
        let cell = Rc::clone(cell);
        canvas(
            move |b, window, _| {
                if cell.replace(b.size.width) != b.size.width {
                    window.on_next_frame(|window, _| window.refresh());
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element()
    }

    /// The tabs take their normal widths again. Whether they were held.
    pub(super) fn release_tab_widths(&self, side: usize) -> bool {
        self.strip[side].hold.take().is_some()
    }

    /// The pointer left the strip: the held widths go.
    pub(super) fn strip_left(&mut self, side: usize, cx: &mut Context<Self>) {
        if self.release_tab_widths(side) {
            cx.notify();
        }
    }

    /// The wheel over pane `side`'s tab strip: switch that pane's active tab (down: next, up:
    /// previous, wrapping like Ctrl+Tab). Only the hovered pane changes; another pane takes no
    /// focus, and a tab drag or a sideways swipe is left alone.
    pub(super) fn scroll_tab_strip(
        &mut self,
        side: usize,
        event: &ScrollEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.tab_drag.tab.is_some() || cx.has_active_drag() {
            return;
        }
        let vertical = match event.delta {
            ScrollDelta::Lines(d) => d.y != 0.,
            ScrollDelta::Pixels(d) => d.y != px(0.),
        };
        if !vertical {
            return;
        }
        cx.stop_propagation();
        let mut wheel = self.strip[side].wheel.get();
        let step = wheel.step(event.delta);
        self.strip[side].wheel.set(wheel);
        if step == 0 {
            return;
        }
        let len = self.panes[side].tabs.len();
        if len <= 1 {
            return;
        }
        let active = self.panes[side].active.min(len - 1);
        let ix = if step > 0 {
            (active + 1) % len
        } else {
            (active + len - 1) % len
        };
        if ix == active {
            return;
        }
        if side == self.focused {
            self.activate_in(side, ix, window, cx);
        } else {
            self.panes[side].active = ix;
            cx.notify();
        }
    }

    /// Whether tab `(side, ix)` on top shows its close button: it is its pane's active tab and
    /// that pane is focused, or the pointer rests on it in this (the focused pane's) strip.
    pub(super) fn strip_close_shown(&self, side: usize, ix: usize) -> bool {
        ix == self.panes[side].active || self.strip[side].hovered.get() == Some(ix)
    }

    /// A click on the strip's top edge (maximized, tabs in the title bar): the tab under the
    /// pointer's column is opened, as a click on the tab itself (#1095).
    pub(super) fn click_tab_column(
        &mut self,
        x: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let places: Vec<(Pixels, Pixels)> = (0..self.panes[self.focused].tabs.len())
            .map(|ix| {
                self.strip[self.focused]
                    .scroll
                    .bounds_for_item(ix)
                    .map_or((Pixels::ZERO, Pixels::ZERO), |b| (b.left(), b.right()))
            })
            .collect();
        if let Some(ix) = tab_in_column(&places, x) {
            self.activate(ix, window, cx);
        }
    }
}

/// How far the strip's tabs are stretched up to the screen's top edge when the window is
/// maximized: the room above the tabs in the title row, which is the window's drag area otherwise
/// (`title_bar.rs`). A tab on top is `h_row` tall, centered in the row.
pub(super) fn top_edge_reach() -> Pixels {
    ((theme::h_bar() - theme::h_row()) / 2.).max(Pixels::ZERO)
}

/// The tab whose column (its left and right, in the order of the tabs) holds `x`. A tab with no
/// place yet (empty) holds nothing.
fn tab_in_column(places: &[(Pixels, Pixels)], x: Pixels) -> Option<usize> {
    places
        .iter()
        .position(|&(left, right)| left < right && left <= x && x < right)
}

#[cfg(test)]
impl Workspace {
    /// The strip's scroll offset (0 or less).
    pub(crate) fn strip_offset_for_test(&self) -> Pixels {
        self.strip[self.focused].scroll.offset().x
    }

    /// The strip's largest scroll offset.
    pub(crate) fn strip_max_offset_for_test(&self) -> Pixels {
        self.strip[self.focused].scroll.max_offset().x
    }

    /// Whether the strip's back and forward buttons work.
    pub(crate) fn strip_edges_for_test(&self) -> (bool, bool) {
        let edges = StripEdges::of(&self.strip[self.focused].scroll);
        (edges.back, edges.forward)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tabs(count: usize, width: f32) -> Vec<(Pixels, Pixels)> {
        let mut left = 0.;
        (0..count)
            .map(|_| {
                let tab = (px(left), px(left + width));
                left += width;
                tab
            })
            .collect()
    }

    #[test]
    fn the_edge_click_finds_the_tab_in_its_column() {
        let items = tabs(3, 100.);
        assert_eq!(tab_in_column(&items, px(0.)), Some(0));
        assert_eq!(tab_in_column(&items, px(99.)), Some(0));
        assert_eq!(tab_in_column(&items, px(100.)), Some(1));
        assert_eq!(tab_in_column(&items, px(299.)), Some(2));
        assert_eq!(tab_in_column(&items, px(300.)), None, "after the last");
        assert_eq!(tab_in_column(&items, px(-1.)), None, "before the first");
        // A tab not laid out yet holds no column.
        let unplaced = [(px(0.), px(0.)), (px(0.), px(80.))];
        assert_eq!(tab_in_column(&unplaced, px(10.)), Some(1));
    }

    #[test]
    fn the_tabs_reach_up_through_the_room_above_them() {
        let reach = top_edge_reach();
        assert!(reach > Pixels::ZERO, "the row is taller than a tab");
        assert!(reach * 2. + theme::h_row() <= theme::h_bar() + px(0.5));
    }

    #[test]
    fn forward_brings_the_next_cut_off_tab_into_view() {
        // Ten 100 px tabs in a 350 px strip: 650 px of scroll.
        let items = tabs(10, 100.);
        let view = (px(0.), px(350.));
        let x = step_to(view, &items, px(0.), px(650.), true);
        assert_eq!(
            x,
            px(-50.),
            "the fourth tab, half shown, comes fully into view"
        );
        let x = step_to(view, &items, x, px(650.), true);
        assert_eq!(x, px(-150.), "then one tab further");
    }

    #[test]
    fn back_brings_the_previous_cut_off_tab_into_view() {
        let items = tabs(10, 100.);
        let view = (px(0.), px(350.));
        let x = step_to(view, &items, px(-150.), px(650.), false);
        assert_eq!(
            x,
            px(-100.),
            "the second tab, half shown, comes fully into view"
        );
        let x = step_to(view, &items, x, px(650.), false);
        assert_eq!(x, px(0.), "then the first");
    }

    /// The title row at 720 px with the full sidebar (248): 472 px, with the window buttons and
    /// the space around them (132), the list button (32) and the drag area (160).
    #[test]
    fn the_title_row_keeps_its_drag_area() {
        let fold =
            |row: f32, nav: f32| title_fold(px(row), px(132. + nav), px(32.), px(32.), px(160.));
        let all = TitleFold::KEPT;
        // Navigation in the sidebar: room for everything (the tabs shrink beside them).
        assert_eq!(fold(472., 0.), all);
        // The navigation group in the title bar too (three buttons, 100 px) still leaves "+" its
        // place; with a fourth button it goes into the list.
        assert_eq!(fold(472., 100.), all);
        assert_eq!(fold(472., 134.), TitleFold { new_tab: false });
        // A wide window keeps them; one not laid out yet too.
        assert_eq!(fold(1252., 134.), all);
        assert_eq!(fold(0., 134.), all);
    }

    #[test]
    fn steps_stop_at_the_ends() {
        let items = tabs(10, 100.);
        let view = (px(0.), px(350.));
        assert_eq!(step_to(view, &items, px(0.), px(650.), false), px(0.));
        assert_eq!(step_to(view, &items, px(-650.), px(650.), true), px(-650.));
        // A strip that doesn't start at the window's edge.
        let view = (px(200.), px(550.));
        let items: Vec<_> = items
            .into_iter()
            .map(|(l, r)| (l + px(200.), r + px(200.)))
            .collect();
        assert_eq!(step_to(view, &items, px(0.), px(650.), true), px(-50.));
    }

    #[test]
    fn tabs_shrink_before_wrapping_and_wrap_at_the_minimum() {
        let gap = px(4.);
        let tab = (px(200.), px(80.));
        // One row at natural width.
        assert_eq!(layout_tabs(px(820.), &[tab, tab, tab, tab], gap), vec![vec![px(200.); 4]]);
        // Shrinks evenly to fit one row, down to the minimum.
        let shrunk = layout_tabs(px(500.), &[tab, tab, tab], gap);
        assert_eq!(shrunk.len(), 1);
        for w in &shrunk[0] {
            assert!(*w < px(200.) && *w >= px(80.), "{w:?}");
        }
        // Below the minimum total width, wraps into multiple rows.
        let wrapped = layout_tabs(px(420.), &[tab; 8], gap);
        assert!(wrapped.len() >= 2, "{wrapped:?}");
        for row in &wrapped {
            assert!(!row.is_empty());
            let total = row.iter().copied().sum::<Pixels>()
                + gap * (row.len().saturating_sub(1) as f32);
            assert!(total <= px(420.5), "{row:?} fits");
            for w in row {
                assert!(*w >= px(80.) && *w <= px(200.));
            }
        }
        assert_eq!(wrapped.iter().map(Vec::len).sum::<usize>(), 8);
        // Fixed-width pinned tabs never shrink; other tabs shrink around them.
        let pinned = (px(132.), px(132.));
        let mixed = layout_tabs(px(400.), &[pinned, tab, tab], gap);
        assert_eq!(mixed.len(), 1);
        assert_eq!(mixed[0][0], px(132.));
        assert!(mixed[0][1] < px(200.));
        // Empty strip.
        assert!(layout_tabs(px(400.), &[], gap).is_empty());
    }

    #[test]
    fn wheel_one_notch_switches_one_tab_and_trackpads_accumulate() {
        // A wheel notch (3 lines on Windows/X11) is one step down (next) or up (previous).
        let mut wheel = TabWheel::default();
        assert_eq!(wheel.step(ScrollDelta::Lines(point(0., -3.))), 1);
        assert_eq!(wheel.step(ScrollDelta::Lines(point(0., 3.))), -1);
        // Even an unusually large wheel event only turns one tab.
        assert_eq!(wheel.step(ScrollDelta::Lines(point(0., -9.))), 1);
        assert_eq!(wheel.step(ScrollDelta::Lines(point(0., 0.))), 0);

        // Fractional trackpad lines add up to one tab and don't fly through them.
        let mut wheel = TabWheel::default();
        for _ in 0..7 {
            assert_eq!(wheel.step(ScrollDelta::Lines(point(0., -0.4))), 0);
        }
        // 3.2 lines accumulated: this event crosses the 3-line threshold once.
        assert_eq!(wheel.step(ScrollDelta::Lines(point(0., -0.4))), 1);
        // Reversing direction drops the stale fractional remainder.
        assert_eq!(wheel.step(ScrollDelta::Lines(point(0., 0.4))), 0);
        assert_eq!(wheel.step(ScrollDelta::Lines(point(0., 0.4))), 0);
        assert_eq!(wheel.step(ScrollDelta::Lines(point(0., -0.4))), 0);

        // Precision touchpad pixel deltas accumulate to the pixel threshold.
        let mut wheel = TabWheel::default();
        assert_eq!(wheel.step(ScrollDelta::Pixels(point(px(0.), px(-20.)))), 0);
        assert_eq!(wheel.step(ScrollDelta::Pixels(point(px(0.), px(-20.)))), 0);
        assert_eq!(wheel.step(ScrollDelta::Pixels(point(px(0.), px(-20.)))), 1);
        // A big pixel event still switches one tab, not several.
        assert_eq!(
            wheel.step(ScrollDelta::Pixels(point(px(0.), px(-500.))),),
            1
        );
        // Opposite direction starts over.
        assert_eq!(wheel.step(ScrollDelta::Pixels(point(px(0.), px(20.)))), 0);
        assert_eq!(wheel.step(ScrollDelta::Pixels(point(px(0.), px(20.)))), 0);
        assert_eq!(wheel.step(ScrollDelta::Pixels(point(px(0.), px(20.)))), -1);
    }
}
