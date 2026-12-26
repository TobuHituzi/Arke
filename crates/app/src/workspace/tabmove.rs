// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Moving a tab to another window — disabled in this model: a tab dragged out of the window
//! and let go outside cancels the drag (the tabs go back to where they started, as on Esc).
//! The pieces that remain are the layout cache the strips record into, and the single-tab
//! `MovedTab` an adopted tab arrives as (kept so `app_windows` and a future tear-off have a
//! shape to use).

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

use gpui::{
    AnyElement, Bounds, Context, DispatchPhase, MouseButton, MouseUpEvent, Pixels, Point, Styled,
    Window, canvas, point, prelude::*, px,
};

use super::Workspace;
use super::tabs::KeptPane;
use crate::explorer::Explorer;

/// A tab on its way to another window: what it kept, and how it was set up.
pub(crate) struct MovedTab {
    pane: KeptPane,
    pinned: bool,
    /// The name a pinned tab was given.
    name: Option<String>,
}

impl MovedTab {
    /// The folder it opens on.
    pub(crate) fn first_folder(&self) -> Option<&Path> {
        Some(&self.pane.path)
    }
}

/// The parts of the window's tab area, recorded where they are drawn.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum AreaPart {
    /// The "Tabs" heading of the vertical list.
    ListHead,
    /// The empty space under the last tab of the vertical list.
    ListEnd,
    /// A pane's horizontal tab strip (by pane side).
    Strip(usize),
    /// The right side's strip, as upstream v0.15.0 names it; kept so callers using that
    /// name still compile. This model records [`AreaPart::Strip`]`(1)` for the right pane.
    #[allow(dead_code)]
    RightStrip,
}

/// Where each tab and the tab area were drawn in the last frame, in window coordinates.
#[derive(Default)]
pub(super) struct TabLayoutCache {
    pub(super) slots: HashMap<u64, Bounds<Pixels>>,
    area: HashMap<AreaPart, Bounds<Pixels>>,
    /// [`Self::list_room`] of the last frame that drew the vertical list, kept past [`Self::clear`]:
    /// the sidebar decides on it while the frame being drawn hasn't recorded anything yet.
    room: Option<Pixels>,
}

impl TabLayoutCache {
    /// Forgets the last frame; the next one records what it draws.
    pub(super) fn clear(&mut self) {
        self.room = self.drawn_room().or(self.room);
        self.slots.clear();
        self.area.clear();
    }

    /// The vertical list's room as last drawn: from under its heading to the bottom of the space
    /// under its last tab. The same whether the tabs are listed or stacked, so the choice between
    /// the two doesn't change what it is decided on.
    pub(super) fn list_room(&self) -> Option<Pixels> {
        self.drawn_room().or(self.room)
    }

    fn drawn_room(&self) -> Option<Pixels> {
        let head = self.area.get(&AreaPart::ListHead)?;
        let end = self.area.get(&AreaPart::ListEnd)?;
        Some(end.bottom() - head.bottom())
    }

    /// The tab area: the strip, or the vertical list from its heading to the bottom.
    pub(super) fn area(&self) -> Option<Bounds<Pixels>> {
        self.area.values().copied().reduce(|a, b| a.union(&b))
    }
}

/// A zero-size element that records its parent's bounds (the parent must be `relative`).
fn recorder(
    cache: &Rc<RefCell<TabLayoutCache>>,
    put: impl Fn(&mut TabLayoutCache, Bounds<Pixels>) + 'static,
) -> AnyElement {
    let cache = Rc::clone(cache);
    canvas(
        move |bounds, _, _| put(&mut cache.borrow_mut(), bounds),
        |_, (), _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

/// Records in `cache` where tab `id` is drawn (inside its slot, which is `relative`).
pub(super) fn slot_recorder(cache: &Rc<RefCell<TabLayoutCache>>, id: u64) -> AnyElement {
    recorder(cache, move |cache, bounds| {
        cache.slots.insert(id, bounds);
    })
}

/// Records in `cache` where a part of the tab area is drawn (inside it; it must be `relative`).
pub(super) fn area_recorder(cache: &Rc<RefCell<TabLayoutCache>>, part: AreaPart) -> AnyElement {
    recorder(cache, move |cache, bounds| {
        cache.area.insert(part, bounds);
    })
}

/// Where a tab dropped at `at` goes among tabs drawn at `slots` (in tab order): before the first
/// one whose middle is past the cursor.
pub(super) fn insert_index(slots: &[Bounds<Pixels>], at: Point<Pixels>, horizontal: bool) -> usize {
    if !horizontal {
        return slots.iter().filter(|b| at.y > b.center().y).count();
    }
    // Multi-row horizontal strips: pick the row nearest the pointer's y, then count tabs before
    // the pointer along that row, plus every tab in the rows above it.
    if slots.is_empty() {
        return 0;
    }
    let rows: Vec<Pixels> = slots
        .iter()
        .map(|b| b.top())
        .fold(Vec::new(), |mut tops, top| {
            if !tops.iter().any(|t| (*t - top).abs() < px(1.)) {
                tops.push(top);
            }
            tops
        });
    let row = rows
        .iter()
        .copied()
        .min_by(|a, b| {
            let da = (at.y - (*a + px(15.))).abs();
            let db = (at.y - (*b + px(15.))).abs();
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or(px(0.));
    let mut before = 0usize;
    let mut in_row = 0usize;
    for slot in slots {
        if (slot.top() - row).abs() < px(1.) {
            if at.x > slot.center().x {
                in_row += 1;
            }
        } else if slot.top() < row {
            before += 1;
        }
    }
    before + in_row
}

/// Where a window torn off at `screen` (the cursor) goes: `grab` is where its first tab will be
/// inside it, kept under the cursor, as long as the whole window stays on `screen_bounds`. Near
/// an edge it moves in instead: a window whose middle is off every screen is opened by GPUI at the
/// size of the whole screen.
#[allow(
    dead_code,
    reason = "tear-off is disabled for now; kept with its test for when it returns"
)]
fn torn_window_origin(
    screen: Point<Pixels>,
    grab: Point<Pixels>,
    size: gpui::Size<Pixels>,
    screen_bounds: Option<Bounds<Pixels>>,
) -> Point<Pixels> {
    let origin = screen - grab;
    let Some(vis) = screen_bounds else {
        return origin;
    };
    // Bigger than the screen: its top-left corner stays on it.
    let right = (vis.right() - size.width).max(vis.left());
    let bottom = (vis.bottom() - size.height).max(vis.top());
    point(
        origin.x.clamp(vis.left(), right),
        origin.y.clamp(vis.top(), bottom),
    )
}

impl Workspace {
    /// Where a tab dropped at `local` goes among pane `side`'s tabs (by their drawn slots):
    /// before the first whose middle is past the cursor, or at the end if any slot is missing.
    pub(super) fn drop_index_in_pane(&self, side: usize, local: Point<Pixels>) -> usize {
        let layout = self.tab_layout.borrow();
        let slots: Vec<Bounds<Pixels>> = self.panes[side]
            .tabs
            .iter()
            .filter_map(|t| layout.slots.get(&t.id).copied())
            .collect();
        if slots.len() != self.panes[side].tabs.len() {
            return self.panes[side].tabs.len();
        }
        insert_index(&slots, local, true)
    }

    /// Where a tab let go at `local`, over pane `side`'s strip, goes among its tabs.
    /// (Upstream v0.15.0's `strip_index`, with the pane side in place of its right flag.)
    #[allow(dead_code)]
    pub(super) fn strip_index(&self, side: usize, local: Point<Pixels>) -> usize {
        self.drop_index_in_pane(side, local)
    }

    /// Records where a part of the tab area is drawn (inside it; it must be `relative`).
    pub(super) fn tab_area_recorder(&self, part: AreaPart) -> AnyElement {
        area_recorder(&self.tab_layout, part)
    }

    /// While a tab is dragged: watches for it being released outside the window (or over another
    /// program's window on top of this one), where nothing else sees the release. Tear-off is
    /// disabled, so a release out there cancels the drag instead of moving the tab.
    pub(super) fn render_tab_drop_watch(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.tab_drag.tab?;
        let workspace = cx.entity().downgrade();
        let shell = std::sync::Arc::clone(&self.services.shell);
        Some(
            canvas(
                |_, _, _| (),
                move |_, (), window, _| {
                    window.on_mouse_event(move |e: &MouseUpEvent, phase, window, cx| {
                        if phase != DispatchPhase::Bubble
                            || e.button != MouseButton::Left
                            || crate::press_guard::is_cancel(e)
                        {
                            return;
                        }
                        let size = window.viewport_size();
                        let outside = e.position.x < px(0.)
                            || e.position.y < px(0.)
                            || e.position.x >= size.width
                            || e.position.y >= size.height;
                        if !outside && !shell.covered_at_cursor(Explorer::owner_from(window)) {
                            return;
                        }
                        let screen = window.bounds().origin + e.position;
                        let _ =
                            workspace.update(cx, |ws, cx| ws.drop_tab_outside(screen, window, cx));
                    });
                },
            )
            .absolute()
            .size_0()
            .into_any_element(),
        )
    }

    /// The dragged tab was released outside this window. Tear-off is disabled in this model:
    /// the drag is cancelled and the tabs go back to how they were when it started (as on Esc).
    pub(super) fn drop_tab_outside(
        &mut self,
        _screen: Point<Pixels>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_tab_ghost(cx);
        self.tab_drag.tab = None;
        self.restore_tabs_origin(cx);
        cx.notify();
    }

    /// A tab from another window arrives at `at` in the focused pane (pinned ones at the end of
    /// the pinned group) and becomes the active one. Unreachable while tear-off is disabled.
    #[expect(
        dead_code,
        reason = "tear-off is disabled for now; kept for when it returns"
    )]
    pub(super) fn adopt_tab(
        &mut self,
        mut moved: MovedTab,
        at: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.shelf_is_there(std::slice::from_mut(&mut moved.pane), window, cx) {
            return;
        }
        let side = self.focused;
        let at = if moved.pinned {
            at.min(self.panes[side].pinned_count())
        } else {
            at
        };
        let ix = self.insert_tab(side, moved.pane.path.clone(), at, true, window, cx);
        if moved.pinned
            && let Some(tab) = self.panes[side].tabs.get_mut(ix)
        {
            tab.pinned = true;
            tab.name.clone_from(&moved.name);
        }
        self.keep_pins_first();
        self.apply_moved(side, ix, moved, window, cx);
    }

    /// A new window opened for a torn-off tab takes it as its left pane's first tab (already on
    /// its folder).
    pub(crate) fn adopt_first(
        &mut self,
        moved: MovedTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(tab) = self.panes[0].tabs.first_mut() {
            tab.pinned = moved.pinned;
            tab.name.clone_from(&moved.name);
        }
        self.apply_moved(0, 0, moved, window, cx);
    }

    /// Gives tab `(side, ix)` (open on the moved tab's folder) what it kept: its history, its
    /// page, the shelf's list or its search.
    fn apply_moved(
        &mut self,
        side: usize,
        ix: usize,
        moved: MovedTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(id) = self.panes[side].tabs.get(ix).map(|t| t.id) else {
            return;
        };
        self.focused = side;
        self.panes[side].active = ix;
        self.restore_pane(side, ix, moved.pane, true, window, cx);
        self.focused = side;
        self.panes[side].active = ix;
        self.focus_active(window, cx);
        self.note_kept_histories(&[id], cx);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::{insert_index, torn_window_origin};
    use gpui::{Bounds, point, px, size};

    fn slot(x: f32, y: f32, w: f32, h: f32) -> Bounds<gpui::Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(w), px(h)))
    }

    #[test]
    fn a_dropped_tab_goes_before_the_first_tab_past_the_cursor() {
        // Vertical: three rows 30 tall, 2 apart.
        let rows = [
            slot(0., 0., 200., 30.),
            slot(0., 32., 200., 30.),
            slot(0., 64., 200., 30.),
        ];
        assert_eq!(insert_index(&rows, point(px(50.), px(5.)), false), 0);
        assert_eq!(insert_index(&rows, point(px(50.), px(20.)), false), 1);
        assert_eq!(insert_index(&rows, point(px(50.), px(300.)), false), 3);
        // Horizontal: the x position counts.
        let strip = [slot(0., 0., 100., 30.), slot(104., 0., 100., 30.)];
        assert_eq!(insert_index(&strip, point(px(120.), px(10.)), true), 1);
        assert_eq!(insert_index(&strip, point(px(170.), px(10.)), true), 2);
        // Wrapped rows: a later row counts the rows above it.
        let rows = [
            slot(0., 0., 100., 24.),
            slot(104., 0., 100., 24.),
            slot(0., 28., 100., 24.),
            slot(104., 28., 100., 24.),
        ];
        assert_eq!(insert_index(&rows, point(px(20.), px(36.)), true), 2);
        assert_eq!(insert_index(&rows, point(px(130.), px(36.)), true), 3);
        assert_eq!(insert_index(&rows, point(px(250.), px(36.)), true), 4);
    }

    #[test]
    fn a_torn_off_window_keeps_its_first_tab_under_the_cursor_and_stays_on_screen() {
        let screen = slot(0., 0., 1920., 1040.);
        let window = size(px(1200.), px(800.));
        let at = |cursor: (f32, f32), grab: (f32, f32)| {
            let origin = torn_window_origin(
                point(px(cursor.0), px(cursor.1)),
                point(px(grab.0), px(grab.1)),
                window,
                Some(screen),
            );
            assert!(screen.contains(&Bounds::new(origin, window).center()));
            origin
        };
        assert_eq!(at((700., 200.), (100., 60.)), point(px(600.), px(140.)));
        // Near the right and bottom edges: moved in, whole on the screen.
        assert_eq!(at((1919., 1039.), (10., 10.)), point(px(720.), px(240.)));
        assert_eq!(at((1500., 300.), (100., 400.)), point(px(720.), px(0.)));
        // Above the top and past the left: the corner stays on the screen.
        assert_eq!(at((50., 5.), (100., 60.)), point(px(0.), px(0.)));
        // Bigger than the screen: from its top-left corner.
        let huge = torn_window_origin(
            point(px(900.), px(500.)),
            point(px(100.), px(60.)),
            size(px(2400.), px(1400.)),
            Some(screen),
        );
        assert_eq!(huge, point(px(0.), px(0.)));
    }
}
