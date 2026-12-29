// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! The two fixed panes: opening in the other pane, moving a tab between panes, each pane's
//! layout info (`PaneInfo`), the divider between them and their shared preview.

use std::path::{Path, PathBuf};

use gpui::{
    AnyElement, Context, Entity, MouseDownEvent, MouseMoveEvent, Window, div, prelude::*, px,
};

use super::{DraggedTab, Workspace};
use crate::explorer::{Explorer, PaneInfo};
use crate::settings::PaneOrientation;
use crate::splitter::{DragEnd, Splitter};
use crate::theme;

/// Minimum width of each side side by side.
fn pane_min() -> gpui::Pixels {
    crate::theme::scaled_px(420.)
}

/// Minimum height of each pane stacked top and bottom.
fn pane_min_height() -> gpui::Pixels {
    crate::theme::scaled_px(240.)
}

impl Workspace {
    /// Opens `path` in the other pane: in its active tab when that tab can go there, else in a
    /// new tab there after the active one. That pane takes the keyboard. (This was "split the
    /// tab" before the inversion; both panes are always there now.)
    pub(crate) fn open_in_other_pane(
        &mut self,
        from_side: usize,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let other = 1 - from_side.min(1);
        let view = self.panes[other].active_view().clone();
        if let Some(ix) = self
            .tab_showing_in(other, &path, cx)
            .filter(|&ix| ix != self.panes[other].active)
        {
            self.activate_in(other, ix, window, cx);
            return;
        }
        let stays = {
            let tab = self.panes[other].active_tab();
            tab.pinned
                && self.page_title(view.entity_id()).is_none()
                && view
                    .read(cx)
                    .display_path()
                    .is_some_and(|here| !crate::explorer::same_folder(here, &path))
        };
        let covered = self.page_title(view.entity_id()).is_some();
        if stays || covered {
            let at = self.panes[other].active + 1;
            self.open_folder_tab_only_in(other, path, at, true, window, cx);
            return;
        }
        self.split_cue.0 = Some(view.entity_id());
        self.split_cue.1.fire();
        view.update(cx, |e, cx| e.navigate(path, arke_core::NavKind::New, cx));
        let active = self.panes[other].active;
        self.activate_in(other, active, window, cx);
    }

    /// The pane's split toggle (the explorer menus' "split" action): both panes always exist
    /// now, so it closes the other pane's active tab — the pane itself stays, with a home tab
    /// if that was its last. Ctrl+Shift+T brings the tab back in its pane.
    pub(super) fn close_other_pane_tab(
        &mut self,
        from_side: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let other = 1 - from_side.min(1);
        let ix = self.panes[other].active;
        self.close_tab_keep_window(other, ix, window, cx);
    }

    /// The split button's command, for the pane in use. Both panes always exist, so it closes
    /// the other pane's active tab (see [`Self::close_other_pane_tab`]); a page over the
    /// focused pane (other than Home) has no button and nothing to toggle.
    pub(super) fn toggle_split_here(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.page_shown(self.focused) || self.home_open(self.focused) {
            self.close_other_pane_tab(self.focused, window, cx);
        }
    }

    /// The other pane goes to the folder of the one in use, which stays in use.
    pub(super) fn same_folder_beside(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.page_shown(self.focused) {
            return;
        }
        let here = self.focused;
        let Some(folder) = self
            .active_view()
            .read(cx)
            .display_path()
            .map(Path::to_path_buf)
        else {
            return;
        };
        self.open_in_other_pane(here, folder, window, cx);
        self.activate_side(here, window, cx);
    }

    /// Dual pane: the left pane goes to the right and the right one to the left, each keeping
    /// its width (the ratio flips with them) and its tab strip's state.
    pub(super) fn swap_sides(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.panes.swap(0, 1);
        self.strip.swap(0, 1);
        self.focused = 1 - self.focused;
        self.ratio = 1. - self.ratio;
        self.focus_active(window, cx);
        cx.notify();
    }

    /// Moves tab `(from_side, from_ix)` into pane `to_side` at `to_ix` (clamped to its side of
    /// the pinned tabs), keeping its `Explorer`. The source pane keeps a home tab when its last
    /// tab moves out. The moved tab becomes its pane's active tab and that pane takes the
    /// keyboard. Returns where it landed.
    pub(crate) fn move_tab_between_panes(
        &mut self,
        from: (usize, usize),
        to_side: usize,
        to_ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (usize, usize) {
        let (from_side, from_ix) = (from.0.min(1), from.1);
        let to_side = to_side.min(1);
        if from_side == to_side {
            let to = self.move_tab_in(to_side, from_ix, to_ix, cx);
            return (to_side, to);
        }
        if from_ix >= self.panes[from_side].tabs.len() {
            return (to_side, self.panes[to_side].active);
        }
        let mut from_ix = from_ix;
        if self.panes[from_side].tabs.len() == 1 {
            // A pane never goes empty: its place is taken by a home tab first.
            self.insert_tab(from_side, super::home(), 0, false, window, cx);
            from_ix += 1;
        }
        let tab = self.panes[from_side].tabs.remove(from_ix);
        let source = &mut self.panes[from_side];
        if from_ix < source.active || source.active >= source.tabs.len() {
            source.active = source.active.saturating_sub(1);
        }
        let pinned = self.panes[to_side].pinned_count();
        let at = if tab.pinned {
            to_ix.min(pinned)
        } else {
            to_ix.clamp(pinned, self.panes[to_side].tabs.len())
        };
        self.panes[to_side].tabs.insert(at, tab);
        self.panes[to_side].active = at;
        self.focused = to_side;
        self.focus_active(window, cx);
        cx.notify();
        (to_side, at)
    }

    /// Before paint, gives each pane's active tab its layout info (split, active, the other
    /// pane's folder). Both panes are always shown, so both are always "split".
    pub(super) fn sync_panes(&mut self, cx: &mut Context<Self>) {
        // One preview for the window, at its right end, following the focused pane.
        let views = [self.panes[0].active_view(), self.panes[1].active_view()];
        let shared = self.preview_beside(views, self.focused, self.ratio, cx);
        let reserve = shared.map_or(px(0.), crate::explorer::SharedPreview::reserve);
        let paths: [Option<PathBuf>; 2] = [0, 1].map(|side| {
            self.panes[side]
                .active_view()
                .read(cx)
                .current_path()
                .map(Path::to_path_buf)
        });
        for side in 0..2 {
            let tab = self.panes[side].active_tab();
            let info = PaneInfo {
                split: true,
                beside: true,
                active: side == self.focused,
                peer: if self.home_open(1 - side) {
                    None
                } else {
                    paths[1 - side].clone()
                },
                synced: self.synced && !tab.pinned,
                syncable: !tab.pinned,
                comparing: self.compare.is_some(),
                pair_toggles: side == 1,
                share: if self.orientation == PaneOrientation::Vertical {
                    1.
                } else if side == 0 {
                    self.ratio
                } else {
                    1. - self.ratio
                },
                reserve,
                trailing: self.orientation == PaneOrientation::Horizontal
                    && shared.is_some()
                    && side == 1,
                preview_host: (side == self.focused).then_some(shared).flatten(),
            };
            tab.view.update(cx, |e, cx| e.set_pane_info(info, cx));
        }
        self.shared_preview = shared;
        self.note_panes_drawn(cx);
    }

    /// The preview beside `views`, the two panes sharing the space at `ratio`: one preview for
    /// the window, at its right end, following the side `in_use`. A side in the column view
    /// previews in its own last column instead, so none is drawn then: it would only say so, in
    /// a panel taking room from the columns (#806). Nor while `in_use` shows a page: the page is
    /// what the pane shows, and the folder under it has no selection to preview, so the width
    /// it reserved returns to the pane columns.
    fn preview_beside(
        &self,
        views: [&Entity<Explorer>; 2],
        in_use: usize,
        ratio: f32,
        cx: &gpui::App,
    ) -> Option<crate::explorer::SharedPreview> {
        let host = views[in_use];
        let followed = host.read(cx);
        if !followed.display.preview_pane
            || followed.columns_active()
            || self.page_shown(in_use)
        {
            return None;
        }
        crate::explorer::shared_preview(
            self.last_viewport_width,
            self.panes_width_hint(),
            self.orientation,
            ratio,
            views.map(|view| view.read(cx).bare_list_width()),
            views.map(|view| view.read(cx).comfy_list_width()),
            crate::prefs::preview_width(),
            crate::prefs::preview_room(),
        )
    }

    /// The left pane's share of the width: the divider's place, but with room for both panes in
    /// a window that got narrower since.
    pub(super) fn drawn_ratio(&self) -> f32 {
        let ratio = self.ratio;
        let least = (pane_min() / self.panes_width_hint()).clamp(0., 0.5);
        ratio.clamp(least, 1. - least)
    }

    /// How far from the content's left edge the two panes meet: the ratio applies to what the
    /// shared preview leaves.
    pub(super) fn divider_at(&self) -> gpui::Pixels {
        (self.panes_width_hint() - self.preview_reserve()) * self.drawn_ratio()
    }

    /// The room the shared preview takes at the right end of the panes, its gap included.
    fn preview_reserve(&self) -> gpui::Pixels {
        self.shared_preview
            .map_or(px(0.), crate::explorer::SharedPreview::reserve)
    }

    /// Tells the panes that came to the front since the last frame, and the ones now behind
    /// another tab, so what those keep up to date waits until they are back. One that went to
    /// another window hears from that one.
    fn note_panes_drawn(&mut self, cx: &mut Context<Self>) {
        let panes: Vec<&Entity<Explorer>> = self
            .panes
            .iter()
            .map(|group| group.active_view())
            .collect();
        let same = panes.len() == self.panes_drawn.len()
            && panes
                .iter()
                .zip(&self.panes_drawn)
                .all(|(pane, drawn)| pane.entity_id() == drawn.entity_id());
        if same {
            return;
        }
        let now: Vec<Entity<Explorer>> = panes.into_iter().cloned().collect();
        let before = std::mem::replace(
            &mut self.panes_drawn,
            now.iter().map(Entity::downgrade).collect(),
        );
        for view in before.iter().filter_map(gpui::WeakEntity::upgrade) {
            if !now.contains(&view) && self.locate(&view).is_some() {
                view.update(cx, |e, cx| e.set_tab_behind(true, cx));
            }
        }
        for view in now {
            view.update(cx, |e, cx| e.set_tab_behind(false, cx));
        }
    }

    /// The divider between the panes moved: they share the space left along the split axis at
    /// that ratio, each keeping at least its minimum so the top bar and columns don't get crushed.
    fn drag_pane_gutter(
        &mut self,
        position: gpui::Point<gpui::Pixels>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let ratio = if self.orientation == PaneOrientation::Vertical {
            let top = theme::h_bar();
            let height = (window.viewport_size().height - top).max(px(1.));
            let ratio = (position.y - top) / height;
            let min = (pane_min_height() / height).min(0.5);
            ratio.clamp(min, 1. - min)
        } else {
            let reserve = self.preview_reserve();
            let width =
                (window.viewport_size().width - theme::sidebar_width() - reserve).max(px(1.));
            let ratio = (position.x - theme::sidebar_width()) / width;
            let min = (pane_min() / width).min(0.5);
            ratio.clamp(min, 1. - min)
        };
        // The mousemove that does not move the clamped divider changes nothing: notifying
        // would redraw both panes (and re-ask the session check) for the same frame.
        if ratio != self.ratio {
            self.ratio = ratio;
            cx.notify();
        }
    }

    /// The title row (drag area, operations and window buttons) over the panes. The focused pane draws it,
    /// with its own search box; it spans both panes, so focusing a pane doesn't move it.
    pub(super) fn render_panes(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let title_row = (!Self::tabs_in_title(cx)).then(|| {
            let view = self.active_view().clone();
            let title = self.title_layout.clone();
            let row = view.update(cx, |e, cx| e.render_title_row(&title, window, cx));
            if theme::sidebar_gone() {
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .child(Self::window_lead(cx))
                    .child(div().flex_1().min_w_0().child(row))
                    .into_any_element()
            } else {
                row
            }
        });
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .children(title_row)
            .child(self.render_pane_area(window, cx))
            .into_any_element()
    }

    /// Both panes at `self.ratio` — side by side, or stacked top and bottom — each with its own
    /// strip, the divider between them, and the shared preview (the focused pane's) at the right
    /// end.
    fn render_pane_area(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let gap = theme::paper_gap();
        let shared = self.shared_preview.and_then(|shared| {
            let host = self.active_view().clone();
            let preview = host.update(cx, |e, cx| e.render_shared_preview(window, cx))?;
            Some(
                div()
                    .absolute()
                    .top_0()
                    .bottom(gap)
                    .right(gap)
                    .w(shared.width)
                    .child(preview),
            )
        });
        let area = div()
            .relative()
            .flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .when(self.orientation == PaneOrientation::Vertical, |d| {
                d.flex_col()
            });
        area.child(self.pane_column(0, window, cx))
            .child(self.pane_gutter(cx))
            .child(self.pane_column(1, window, cx))
            .children(shared)
            .into_any_element()
    }

    /// What pane `side`'s active tab shows: its page when it owns one (Settings over Recycle
    /// over Home over What's new over Welcome, as the window used to pick), else its folder
    /// list. A page therefore lives only inside its owning pane's column, and the other pane
    /// stays visible and usable beside it; both panes may show different pages at once.
    fn pane_page(
        &self,
        side: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if let Some(page) = self.render_settings_page(side, window, cx) {
            return Some(self.over_covered_pane(side, page, cx));
        }
        if let Some(page) = self.render_recycle_page(side, window, cx) {
            return Some(self.over_covered_pane(side, page, cx));
        }
        if let Some(page) = self.render_home_page(side, window, cx) {
            return Some(page);
        }
        if let Some(page) = self.render_whats_new_page(side, window, cx) {
            return Some(self.over_covered_pane(side, page, cx));
        }
        self.render_welcome_page(side, window, cx)
            .map(|page| self.over_covered_pane(side, page, cx))
    }

    /// How wide pane `side`'s column is drawn, from the last painted viewport: the content
    /// right of the sidebar, less what the shared preview reserves, at `self.ratio` for the
    /// left pane and the rest for the right — or the full remaining width for both when
    /// stacked. Pages drawn in a column size themselves by it (Home first; Settings and the
    /// messages follow in their own steps).
    pub(super) fn pane_width_hint(&self, side: usize) -> gpui::Pixels {
        let reserve = self
            .shared_preview
            .map_or(px(0.), crate::explorer::SharedPreview::reserve);
        let total = (self.panes_width_hint() - reserve).max(px(0.));
        if self.orientation == PaneOrientation::Vertical {
            total
        } else if side == 0 {
            total * self.ratio
        } else {
            total * (1. - self.ratio)
        }
    }

    /// The pane area's height under the title row, from the last painted viewport.
    fn pane_area_height(&self) -> gpui::Pixels {
        (self.last_viewport_height - theme::h_bar()).max(px(0.))
    }

    /// How tall pane `side`'s column is drawn when the panes are stacked, from the last painted
    /// viewport: `self.ratio` for the top pane and the rest for the bottom one.
    pub(super) fn pane_height_hint(&self, side: usize) -> gpui::Pixels {
        let total = self.pane_area_height();
        if side == 0 {
            total * self.ratio
        } else {
            total * (1. - self.ratio)
        }
    }

    /// One pane's column: its tab strip over what its active tab shows (a page, or its folder
    /// list). Side by side, the left column takes the ratio's share of what the shared preview
    /// leaves and the right one the rest; stacked, the top column takes the ratio's share of the
    /// height and the bottom one the rest, both the same width. Just opened in the other pane,
    /// its tab slides in from the right as it fades in (`open_in_other_pane`).
    fn pane_column(&self, side: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let content = self
            .pane_page(side, window, cx)
            .unwrap_or_else(|| self.panes[side].active_view().clone().into_any_element());
        let list = div().flex_1().min_h_0().w_full().child(content);
        let list =
            if side == 1 && self.split_cue.0 == Some(self.panes[side].active_view().entity_id()) {
                self.split_cue
                    .1
                    .slide(
                        list,
                        window,
                        crate::motion::ease_out,
                        crate::motion::SLIDE_LG,
                        0.,
                    )
                    .into_any_element()
            } else {
                list.into_any_element()
            };
        let column = div()
            .relative()
            .flex()
            .flex_col()
            .min_w_0()
            .children(
                Self::strip_own_row(cx).then(|| self.render_tab_strip(side, false, window, cx)),
            )
            .child(list)
            // The pane without the keyboard greys out as a whole; the focused one keeps its
            // plain paper. The veil has no mouse handlers, so clicks still reach the pane
            // under it and focusing it lifts the veil.
            .when(side != self.focused, |d| {
                d.child(
                    div()
                        .debug_selector(move || format!("pane-dim-{side}"))
                        .absolute()
                        .inset_0()
                        .bg(theme::pane_dim()),
                )
            });
        if self.orientation == PaneOrientation::Vertical {
            if side == 0 {
                column
                    .w(self.pane_width_hint(side))
                    .h(self.pane_height_hint(side))
                    .min_h_0()
                    .flex_none()
                    .into_any_element()
            } else {
                column
                    .w(self.pane_width_hint(side))
                    .min_h_0()
                    .flex_1()
                    .into_any_element()
            }
        } else if side == 0 {
            column
                .w(self.pane_width_hint(0))
                .h_full()
                .flex_none()
                .into_any_element()
        } else {
            column.flex_1().h_full().into_any_element()
        }
    }

    /// The divider between the panes: zero-width side by side (or zero-height stacked), its
    /// hit area extending into the gap between the two papers, centered on it.
    fn pane_gutter(&self, cx: &mut Context<Self>) -> AnyElement {
        let gap = theme::paper_gap();
        let vertical = self.orientation == PaneOrientation::Vertical;
        let hit = if vertical {
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(-gap / 2. - theme::s_6())
                .h(theme::s_12())
                .flex()
                .items_center()
                .justify_center()
        } else {
            div()
                .absolute()
                .top_0()
                .bottom(gap)
                .left(-gap / 2. - theme::s_6())
                .w(theme::s_12())
                .flex()
                .items_center()
                .justify_center()
        };
        let pill = if vertical {
            div()
                .h(crate::theme::scaled_px(3.))
                .w(theme::s_32() + theme::s_8())
                .rounded(theme::R_FULL)
                .bg(theme::line_strong())
        } else {
            div()
                .w(crate::theme::scaled_px(3.))
                .h(theme::s_32() + theme::s_8())
                .rounded(theme::R_FULL)
                .bg(theme::line_strong())
        };
        let cursor = if vertical {
            gpui::CursorStyle::ResizeRow
        } else {
            gpui::CursorStyle::ResizeColumn
        };
        let handle = Splitter::new("pane-gutter", cursor)
            .round(true)
            .dragging(self.dividers.panes)
            .on_start(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                this.dividers.panes = true;
                cx.notify();
            }))
            .on_double_click(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                this.ratio = 0.5;
                cx.notify();
            }))
            .on_drag(cx.listener(|this, e: &MouseMoveEvent, window, cx| {
                this.drag_pane_gutter(e.position, window, cx);
            }))
            .on_end(cx.listener(|this, _: &DragEnd, _, cx| {
                if std::mem::take(&mut this.dividers.panes) {
                    cx.notify();
                }
            }))
            .render(hit, pill);
        if vertical {
            div()
                .relative()
                .w(self.pane_width_hint(0))
                .h(px(0.))
                .flex_none()
                .child(handle)
                .into_any_element()
        } else {
            div()
                .relative()
                .w(px(0.))
                .h_full()
                .child(handle)
                .into_any_element()
        }
    }

    /// While dragging a tab over the other pane, that pane's area is a drop zone for moving it
    /// there: let go anywhere over its list and the tab lands at the end of its unpinned tabs.
    pub(super) fn render_split_drop_zone(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (from_side, from_ix) = self.tab_drag.tab?;
        let to_side = 1 - from_side;
        let tab = self.panes[from_side].tabs.get(from_ix)?;
        let title: String = self.page_title(tab.view.entity_id()).map_or_else(
            || tab.view.read(cx).tab_title().to_string(),
            |(title, _)| title,
        );
        let reserve = self
            .shared_preview
            .map_or(px(0.), crate::explorer::SharedPreview::reserve);
        let content_w = self.panes_width_hint();
        let sidebar_w = theme::sidebar_width();
        let vertical = self.orientation == PaneOrientation::Vertical;
        let (left, top, width, height) = if vertical {
            let width = (content_w - reserve).max(px(0.));
            let top = Self::top_rows_height(cx)
                + if to_side == 0 {
                    px(0.)
                } else {
                    self.pane_height_hint(0)
                };
            let height =
                (self.pane_height_hint(to_side) - theme::h_bar() - theme::paper_gap()).max(px(0.));
            (sidebar_w, top, width, Some(height))
        } else {
            let left_w = (content_w - reserve) * self.ratio;
            let (left, width) = if to_side == 0 {
                (sidebar_w, left_w)
            } else {
                (sidebar_w + left_w, content_w - reserve - left_w)
            };
            (left, Self::top_rows_height(cx), width, None)
        };
        let zone = div()
            .id(("tab-pane-drop", to_side))
            .absolute()
            .top(top)
            .left(left)
            .w(width);
        let zone = match height {
            Some(height) => zone.h(height),
            None => zone.bottom(theme::paper_gap()),
        };
        Some(
            zone.flex()
                .items_center()
                .justify_center()
                .rounded(theme::r_paper())
                .border_2()
                .border_color(theme::signal_line())
                .bg(theme::signal_wash())
                .text_color(theme::text())
                .font_weight(theme::FW_STRONG)
                .child(t!("tabs.drop_other_pane", name = title).to_string())
                .drag_over::<DraggedTab>(|s, _, _, _| s.border_color(theme::signal()))
                .on_drop(cx.listener(move |this, dragged: &DraggedTab, window, cx| {
                    let from = this
                        .tab_drag
                        .tab
                        .take()
                        .unwrap_or((dragged.side, dragged.ix));
                    let at = this.panes[to_side].tabs.len();
                    this.move_tab_between_panes(from, to_side, at, window, cx);
                }))
                .into_any_element(),
        )
    }

    /// Content area width (right of the sidebar), from the last painted viewport width.
    pub(super) fn panes_width_hint(&self) -> gpui::Pixels {
        self.last_viewport_width - theme::sidebar_width()
    }
}
