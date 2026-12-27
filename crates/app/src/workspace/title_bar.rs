// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! The window's title row when the tab strip is placed in the title bar (tabs on top,
//! `Settings::tab_strip_place`).
//!
//! Tabs in the title bar, the row reads, left to right: the tabs, "All tabs" once they don't fit, "+" right after them, the
//! empty drag area (what the tabs at their own widths leave, never narrower than
//! [`tabstrip::drag_min`]), the button that moves the tabs to the sidebar, the operations button
//! and the window buttons. The tab strip's own row goes away, and the search moves into each
//! pane's path box (`explorer/top_bar.rs`). The command palette (Ctrl+Shift+P) is in a tab's menu
//! instead of on the row.
//!
//! - Too narrow for the tabs: they shrink to their icon ([`tabstrip::TITLE_TAB_MIN_W`]), then
//!   the "All tabs" button lists them all. Narrower still, "+" goes into that list too
//!   ([`tabstrip::title_fold`]), so the drag area keeps its room. The Workspaces button stands
//!   with the mark and Settings while the sidebar's column isn't drawn ([`Self::window_lead`]).
//! - Every empty part of the row drags the window, and a double click there maximizes it (the
//!   system's title bar, through the drag areas); right click opens the window menu.
//!
//! The navigation group (back, forward, refresh) stays in the sidebar's top row or the panes'
//! bars (`Settings::nav_place`): in the title bar it would take the tabs' room.

use gpui::{AnyElement, App, ClickEvent, Context, Window, div, prelude::*};
use rust_i18n::t;

use super::sidebar::SidebarAction;
use super::{OpenPalette, Workspace, drag_area, tabstrip};
use crate::assets::Icon;
use crate::theme;
use crate::workspace::TooltipBelowExt as _;

impl Workspace {
    /// The tab strip is in the title bar: never in this model. Each pane has its own strip on
    /// its own row; the `TabStripPlace` setting is kept but ignored in rendering, so this
    /// row's tabs-in-title rendering is unreachable (kept compiling for the settings value).
    pub(super) fn tabs_in_title(_cx: &App) -> bool {
        false
    }

    /// The tabs are on top in a row of their own, under the title row: the default with tabs on
    /// top.
    pub(super) fn strip_own_row(cx: &App) -> bool {
        Self::horizontal_tabs(cx) && !Self::tabs_in_title(cx)
    }

    /// How tall the rows above the panes (or the page) are: the title row, and the tab strip's
    /// own row under it.
    pub(super) fn top_rows_height(cx: &App) -> gpui::Pixels {
        if Self::strip_own_row(cx) {
            theme::h_bar() * 2.
        } else {
            theme::h_bar()
        }
    }

    /// The end of a page's own title row: the operations button while there are jobs, as a
    /// folder tab's title row has it (#2821), and the window buttons; none with the tabs in the
    /// title bar, whose row has them.
    pub(super) fn page_caption(&self, window: &Window, cx: &mut App) -> Vec<AnyElement> {
        if Self::tabs_in_title(cx) {
            return Vec::new();
        }
        let ops = self
            .active_view()
            .clone()
            .update(cx, |e, cx| e.render_title_ops(window, cx));
        let buttons = crate::explorer::caption_buttons(window).into_any_element();
        ops.into_iter().chain([buttons]).collect()
    }

    /// The start of a page's own title row: the mark, Settings and the workspaces while the
    /// sidebar's column isn't drawn ([`Self::window_lead`]).
    pub(super) fn page_lead(cx: &mut Context<Self>) -> Option<AnyElement> {
        theme::sidebar_gone().then(|| Self::window_lead(cx))
    }

    /// Which of the title row's buttons stay on it, from where the row was laid out last.
    fn title_fold(&self) -> tabstrip::TitleFold {
        let cells = &self.strip[self.focused].title;
        tabstrip::title_fold(
            cells.row.get(),
            cells.tail.get() + tabstrip::title_chrome() + Self::lead_workspaces_w(),
            theme::h_ctl(),
            theme::h_ctl(),
            tabstrip::drag_min(),
        )
    }

    /// The room of the Workspaces button at the start of the row, which only stands there while
    /// the sidebar's column isn't drawn ([`Self::window_lead`]).
    fn lead_workspaces_w() -> gpui::Pixels {
        if theme::sidebar_gone() {
            theme::h_ctl_xs() + theme::s_4()
        } else {
            gpui::Pixels::ZERO
        }
    }

    /// How wide the tab strip is drawn in the title bar: the tabs at their own widths and no
    /// more, or what the row leaves them once its other parts and the drag area's minimum have
    /// theirs, whichever is less. So the tabs take their normal width first and shrink only when
    /// the row is full, and the drag area is what is left over. `None` before the row was laid
    /// out (the strip then takes its content's width).
    pub(super) fn title_strip_width(&self) -> Option<gpui::Pixels> {
        let cells = &self.strip[self.focused].title;
        let row = cells.row.get();
        if row <= gpui::Pixels::ZERO {
            return None;
        }
        let fold = self.title_fold();
        let gap = theme::s_4();
        // The row's other parts, as `title_fold` counts them: the list button is always counted.
        let mut other = cells.tail.get()
            + tabstrip::title_chrome()
            + Self::lead_workspaces_w()
            + theme::h_ctl()
            + tabstrip::drag_min();
        if fold.new_tab {
            other += theme::h_ctl();
        }
        // The tabs and the gaps between them, with a gap of slack for the strip's own first child.
        let natural = self.panes[self.focused]
            .tabs
            .iter()
            .map(|tab| {
                if tab.pinned {
                    theme::scaled_px(tabstrip::PINNED_TAB_W)
                } else {
                    self.unpinned_tab_width(self.focused)
                }
            })
            .fold(gap, |sum, w| sum + w + gap);
        Some(natural.min((row - other).max(gpui::Pixels::ZERO)))
    }

    /// The window's title row with the tab strip in it (see the module docs), over the panes or
    /// the page the active tab shows.
    pub(super) fn render_title_tabs(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let cells = self.strip[self.focused].title.clone();
        let fold = self.title_fold();
        let edges = tabstrip::StripEdges::of(&self.strip[self.focused].scroll);
        // The list shows the tabs that don't fit, and what the row had no room for.
        let list = edges.overflow || !fold.new_tab;
        let ops = self
            .active_view()
            .clone()
            .update(cx, |e, cx| e.render_title_ops(window, cx));
        // The window buttons and the space after them, which the bands above and below the
        // controls leave alone (maximized, the buttons reach up to the screen edge).
        let caption_w = theme::h_ctl() * 3. + theme::s_2() * 2. + theme::s_8() * 2.;
        div()
            .id("title-row")
            .debug_selector(|| "title-row".to_owned())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .h(theme::h_bar())
            .child(tabstrip::measure_width(&cells.row))
            .children(Self::title_bands(caption_w, cx))
            // Dropping a tab on the row past the tabs moves it to the end, as on the strip.
            .on_drop(cx.listener(Self::drop_tab_at_end))
            // Without the sidebar's column, what it had: the mark, Settings and the workspaces.
            .when(theme::sidebar_gone(), |d| d.child(Self::window_lead(cx)))
            .child(drag_area("title-start", cx).flex_none().w(theme::s_8()).h_full())
            .child(self.render_tab_strip(self.focused, true, window, cx))
            .when(list, |d| d.child(Self::all_tabs_list(self.focused, fold, cx)))
            .when(fold.new_tab, |d| d.child(Self::title_new_tab(cx)))
            // The empty title bar: the window's drag area, never narrower than its minimum.
            .child(
                drag_area("title-drag", cx)
                    .debug_selector(|| "title-drag".to_owned())
                    .flex_1()
                    .min_w(tabstrip::drag_min())
                    .h_full(),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_none()
                    .items_center()
                    .h_full()
                    .child(tabstrip::measure_width(&cells.tail))
                    .children(ops)
                    .child(crate::explorer::caption_buttons(window))
                    .child(
                        drag_area("title-end", cx)
                            .debug_selector(|| "title-end".to_owned())
                            .w(theme::s_8())
                            .h_full(),
                    ),
            )
            .into_any_element()
    }

    /// Empty title bar above and below the controls (they're shorter than the row), as drag
    /// areas, stopping `right` short of the row's end where the window buttons sit. First in the
    /// row, so the controls are on top of them.
    fn title_bands(right: gpui::Pixels, cx: &mut Context<Self>) -> [AnyElement; 2] {
        let band = (theme::h_bar() - theme::h_ctl()) / 2.;
        [
            drag_area("title-band-top", cx)
                .absolute()
                .top_0()
                .left_0()
                .right(right)
                .h(band)
                .into_any_element(),
            drag_area("title-band-bottom", cx)
                .absolute()
                .bottom_0()
                .left_0()
                .right(right)
                .h(band)
                .into_any_element(),
        ]
    }

    /// The start of the title row while the sidebar's column isn't drawn (`theme::sidebar_gone`,
    /// every section hidden with the tabs on top): the Arke mark and Settings, which its top row
    /// and its foot had.
    pub(super) fn window_lead(cx: &mut Context<Self>) -> AnyElement {
        Self::window_lead_of(cx.entity().downgrade(), cx)
    }

    /// [`Self::window_lead`] for a view of the window other than the workspace (Settings).
    pub(super) fn window_lead_of(ws: gpui::WeakEntity<Self>, cx: &gpui::App) -> AnyElement {
        let workspaces = Self::workspaces_button(ws.clone());
        div()
            .debug_selector(|| "window-lead".to_owned())
            .flex()
            .flex_none()
            .items_center()
            .gap(theme::s_4())
            // After the window's gap before the paper (`theme::sidebar_width`).
            .pl(theme::s_8())
            .child(crate::brand::sidebar_mark())
            .child(
                crate::components::IconButton::new(
                    "title-settings",
                    Icon::Settings,
                    t!("settings.title"),
                )
                .into_div()
                .when_some(crate::commands::key_now("open_settings", cx), |d, key| {
                    d.aria_keyshortcuts(key)
                })
                .tooltip_below(t!("settings.title").into_owned())
                .on_click(move |_: &ClickEvent, window, cx| {
                    let _ = ws.update(cx, |this, cx| {
                        this.open_settings(&super::OpenSettings, window, cx);
                    });
                }),
            )
            .child(workspaces)
            .into_any_element()
    }

    /// "+" right after the last tab: a new tab, as Ctrl+T.
    fn title_new_tab(cx: &mut Context<Self>) -> AnyElement {
        let (name, command) = super::palette_overlay::new_tab_button_hint(cx);
        let tip = crate::commands::with_key(&name, command, cx);
        crate::components::IconButton::new("strip-new-tab", Icon::Plus, name)
            .into_div()
            .when_some(crate::commands::key_now(command, cx), |d, key| {
                d.aria_keyshortcuts(key)
            })
            .tooltip_below(tip)
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.open_palette(&OpenPalette, window, cx);
            }))
            .into_any_element()
    }

    /// "All tabs": lists every tab to switch to, with what the row had no room for (`fold`).
    pub(super) fn all_tabs_list(
        side: usize,
        fold: tabstrip::TitleFold,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        crate::components::IconButton::new(("all-tabs", side), Icon::ChevronRight, t!("tabs.all"))
            .selector("all-tabs")
            .turn(std::f32::consts::FRAC_PI_2)
            .into_div()
            .tooltip_below(t!("tabs.all").into_owned())
            .on_click(cx.listener(move |this, e: &ClickEvent, _, cx| {
                // This pane's tabs, as rows of the sidebar's list (the left pane's first).
                let start = if side == 1 {
                    this.panes[0].tabs.len()
                } else {
                    0
                };
                let tabs = start..start + this.panes[side.min(1)].tabs.len();
                let items = this.all_tabs_menu(tabs, fold, cx);
                this.open_sidebar_menu(e.position(), items, cx);
            }))
            .into_any_element()
    }

    /// The rows of the "All tabs" list: each of `tabs` (rows of the sidebar's list, the left
    /// pane's first) by its title, then a new tab when the row had no room for its button.
    pub(super) fn all_tabs_menu(
        &self,
        tabs: std::ops::Range<usize>,
        fold: tabstrip::TitleFold,
        cx: &App,
    ) -> Vec<(gpui::SharedString, SidebarAction)> {
        let rows = &self.sidebar.read(cx).props.tabs.rows;
        let mut items: Vec<(gpui::SharedString, SidebarAction)> = rows
            .iter()
            .enumerate()
            .filter(|(ix, _)| tabs.contains(ix))
            .map(|(_, row)| {
                let titles: Vec<&str> = row.titles.iter().map(gpui::SharedString::as_ref).collect();
                (
                    titles.join(" | ").into(),
                    SidebarAction::SwitchToTab(row.side, row.ix),
                )
            })
            .collect();
        if !fold.new_tab {
            let name = super::palette_overlay::new_tab_button_hint(cx).0;
            items.push((name, SidebarAction::NewTab));
        }
        items
    }
}
