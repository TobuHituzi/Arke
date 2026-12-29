// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Recycle Bin page. Opened from its row in the sidebar's pinned list; shown in its owning tab's
//! pane column, like Settings.
//! The page itself is in `recycle_bin.rs`; this handles open/close, the top bar, and yielding on navigation.

use gpui::{
    AnyElement, App, ClickEvent, Context, Entity, Subscription, Window, div, prelude::*, px, svg,
};
use std::sync::Arc;

use super::Workspace;
use crate::assets::Icon;
use crate::explorer::Explorer;
use crate::page_filter::FilterPage as _;
use crate::recycle_bin::{RecycleBin, RecycleEvent};
use crate::settings::SettingsStore;
use crate::theme;

pub(super) struct RecyclePage {
    view: Entity<RecycleBin>,
    /// Tab that owns the page.
    pub(super) owner: super::pages::Owner,
    /// "Open folders in Arke" showed it after ending File Explorer's launcher (#285), with the
    /// mark's place in order: a File Explorer window on the Recycle Bin that comes anyway shows
    /// here once (`Workspace::merge_early`). Goes with the page.
    pub(super) early: Option<u64>,
    _events: Subscription,
}

impl Workspace {
    /// Whether pane `side`'s active tab is showing the Recycle Bin.
    pub(super) fn recycle_open(&self, side: usize) -> bool {
        self.pages
            .recycle
            .as_ref()
            .is_some_and(|p| self.shows_at(&p.owner, side))
    }

    /// Switches to the tab that already has it open, otherwise opens it in a new or the current tab.
    pub(super) fn open_recycle(
        &mut self,
        new_tab: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let existing = self.pages.recycle.as_ref().map(|p| p.owner.clone());
        if self.go_to_page(existing.as_ref(), window, cx) {
            return;
        }
        // A pinned tab keeps what it shows: the bin gets a tab of its own, as Home and a folder do
        // (#1558).
        let new_tab = self.needs_own_tab(new_tab, cx);
        if new_tab {
            self.open_page_tab(window, cx);
        } else {
            self.clear_pages_here();
        }
        self.show_recycle(new_tab, window, cx);
        let view = self.active_view().clone();
        if view.update(cx, |e, _| {
            e.enter_page(arke_core::NavPage::RecycleBin, new_tab)
        }) {
            self.note_navigation(view.entity_id(), cx);
        }
    }

    /// "Empty Recycle Bin" or "Restore all" from the sidebar row's menu (#679): asks as the page's
    /// own buttons do, once the whole bin is listed. The page asks when it is the one shown;
    /// otherwise the question comes over what is, which stays (#1057).
    pub(super) fn ask_recycle_whole(
        &mut self,
        job: crate::recycle_bin::Job,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(page) = self.pages.recycle.as_ref().filter(|p| self.shows(&p.owner)) {
            page.view.update(cx, |bin, cx| bin.ask_whole(job, cx));
            return;
        }
        // One at a time: the bin is being listed for it, or emptied.
        if self.pages.recycle_ask.is_some() {
            return;
        }
        let shell = Arc::clone(&self.services.shell);
        let back = self
            .page_focus(self.focused, cx)
            .unwrap_or_else(|| gpui::Focusable::focus_handle(self.active_view().read(cx), cx));
        let view = cx.new(|cx| RecycleBin::ask_only(shell, job, back, window, cx));
        let events = cx.subscribe_in(&view, window, Self::on_recycle_event);
        self.pages.recycle_ask = Some((view, events));
        cx.notify();
    }

    /// The question asked without the Recycle Bin page, if one is open.
    pub(super) fn render_recycle_ask(&self) -> Option<AnyElement> {
        let (view, _) = self.pages.recycle_ask.as_ref()?;
        Some(view.clone().into_any_element())
    }

    /// Shows the Recycle Bin page over the active tab (`new_tab`: the tab was opened for it).
    /// The history is the caller's: this only draws the page.
    pub(super) fn show_recycle(
        &mut self,
        new_tab: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let shell = Arc::clone(&self.services.shell);
        let fs = Arc::clone(&self.services.fs);
        let view = cx.new(|cx| RecycleBin::new(shell, Some(fs), window, cx));
        // The tab's list, which hears the drops of what is dragged out of the page (#739).
        let runner = self.active_view().downgrade();
        view.update(cx, |page, _| page.set_runner(runner));
        let events = cx.subscribe_in(&view, window, Self::on_recycle_event);
        self.pages.recycle = Some(RecyclePage {
            view,
            owner: self.owner_here(new_tab, cx),
            early: None,
            _events: events,
        });
        cx.notify();
    }

    /// Focus handle of the Recycle Bin page, while pane `side`'s active tab shows it.
    pub(super) fn recycle_focus(&self, side: usize, cx: &App) -> Option<gpui::FocusHandle> {
        use gpui::Focusable as _;
        self.pages
            .recycle
            .as_ref()
            .filter(|p| self.shows_at(&p.owner, side))
            .map(|p| p.view.focus_handle(cx))
    }

    /// The list that draws the menu of the page's items.
    pub(super) fn recycle_menu_list(&self, cx: &App) -> Option<Entity<Explorer>> {
        self.pages.recycle.as_ref()?.view.read(cx).menu_list()
    }

    /// Whether the keyboard is in the command bar of the page the active tab shows (#1042).
    pub(super) fn recycle_bar_held(&self, window: &Window, cx: &App) -> bool {
        let page = self.pages.recycle.as_ref();
        page.is_some_and(|p| self.shows(&p.owner) && p.view.read(cx).bar_held(window))
    }

    /// Puts the keyboard in that command bar; whether the active tab shows the page.
    pub(super) fn focus_recycle_bar(&self, window: &mut Window, cx: &mut App) -> bool {
        let shown = self.pages.recycle.as_ref().filter(|p| self.shows(&p.owner));
        let Some(page) = shown else {
            return false;
        };
        page.view.update(cx, |bin, cx| bin.focus_bar(window, cx));
        true
    }

    /// Whether the page has notices of its own up.
    pub(super) fn recycle_has_toasts(&self, cx: &App) -> bool {
        let page = self.pages.recycle.as_ref();
        page.is_some_and(|p| p.view.read(cx).has_toasts(cx))
    }

    pub(super) fn close_recycle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(page) = self.pages.recycle.take() {
            self.dismiss_page(&page.owner, window, cx);
        }
    }

    fn on_recycle_event(
        &mut self,
        source: &Entity<RecycleBin>,
        event: &RecycleEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The bin in the unfocused pane acted on (closed, or a folder opened from it):
        // its pane takes the keyboard first, so the folder opens in its tab (see
        // `activate_owner_side`). A change in the bin or an answer to its question
        // asked from elsewhere does not steal the keyboard.
        if matches!(event, RecycleEvent::Close | RecycleEvent::OpenFolder(_))
            && let Some(owner) = self
                .pages
                .recycle
                .as_ref()
                .filter(|p| p.view.entity_id() == source.entity_id())
                .map(|p| p.owner.clone())
        {
            self.activate_owner_side(&owner, window, cx);
        }
        match event {
            RecycleEvent::Close => self.close_recycle(window, cx),
            RecycleEvent::Changed => self.refresh_disk_space(cx),
            RecycleEvent::Asked(said) => {
                self.pages.recycle_ask = None;
                self.active_view().update(cx, |explorer, cx| {
                    match said {
                        Ok(Some(text)) => explorer.notice.text = Some(text.to_string()),
                        Ok(None) => {}
                        Err(why) => explorer.error = Some(why.to_string()),
                    }
                    cx.notify();
                });
                cx.notify();
            }
            RecycleEvent::OpenFolder(path) => {
                let path = path.clone();
                let existing = self
                    .tab_showing_from(self.focused, &path, cx)
                    .map(|(side, ix)| self.panes[side].tabs[ix].view.clone());
                self.close_recycle(window, cx);
                if let Some(view) = existing
                    && let Some((side, ix)) = self.locate(&view)
                {
                    self.activate_in(side, ix, window, cx);
                } else {
                    self.active_view().update(cx, |explorer, cx| {
                        explorer.navigate(path, arke_core::NavKind::New, cx);
                    });
                }
            }
        }
    }

    /// Called before paint: closes the page once its tab is gone or has navigated elsewhere.
    pub(super) fn recycle_follow_navigation(&mut self, cx: &App) {
        let Some(page) = &self.pages.recycle else {
            return;
        };
        if !self.owner_alive(&page.owner, cx) {
            self.pages.recycle = None;
        }
    }

    /// Reloads on window activation; another program may have changed the bin. A listing still
    /// running goes on rather than starting over (#660).
    pub(super) fn recycle_refresh(&self, cx: &mut App) {
        if let Some(page) = &self.pages.recycle {
            page.view.update(cx, RecycleBin::refresh);
        }
    }

    /// Refresh (the button, F5, the menu) while the tab shows the page: lists the bin again, as the
    /// page's own F5 does, rather than the folder under it (#1881).
    pub(super) fn recycle_reload(&self, source: &Entity<crate::explorer::Explorer>, cx: &mut App) {
        let shown = self
            .pages
            .recycle
            .as_ref()
            .filter(|p| self.shows(&p.owner) && source.entity_id() == p.owner.view);
        if let Some(page) = shown {
            page.view.update(cx, RecycleBin::reload);
        }
    }

    /// The Recycle Bin page as the search box's interface sees it, while the focused pane's
    /// active tab shows it (the search paths act on the focused pane).
    pub(super) fn recycle_filter_page<'a>(
        &'a self,
        cx: &'a App,
    ) -> Option<&'a dyn crate::page_filter::FilterPage> {
        let page = self
            .pages
            .recycle
            .as_ref()
            .filter(|p| self.shows_at(&p.owner, self.focused))?;
        Some(page.view.read(cx) as &dyn crate::page_filter::FilterPage)
    }

    #[cfg(test)]
    pub(crate) fn recycle_for_test(&self) -> Option<Entity<RecycleBin>> {
        self.pages.recycle.as_ref().map(|page| page.view.clone())
    }

    /// Settings changes repaint the workspace, so no notify is needed.
    pub(super) fn set_recycle_pinned(pinned: bool, cx: &mut App) {
        SettingsStore::global(cx).update(cx, |s, cx| s.update(|st| st.recycle_pinned = pinned, cx));
    }

    /// Recycle Bin page for pane `side`'s column, or `None` when its active tab doesn't show
    /// it. The column already carries the pane's tab strip and the window's title row (with the
    /// window buttons), so the page keeps only its own header row over its paper: the title,
    /// the window's drag area, the search box sized to the column (not to the window's
    /// title row as before) and, unpinned, its pin button. The page itself is told the
    /// column's width so its "from" column shows only when there is room for it.
    pub(super) fn render_recycle_page(
        &self,
        side: usize,
        _window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let page = self
            .pages
            .recycle
            .as_ref()
            .filter(|p| self.shows_at(&p.owner, side))?;
        let avail = (self.pane_width_hint(side) - theme::paper_gap()).max(px(0.));
        let focused_pane = side == self.focused;
        page.view.update(cx, |bin, cx| {
            bin.set_available_width(avail, cx);
            bin.set_focused_pane(focused_pane, cx);
        });
        let pinned = SettingsStore::global(cx).read(cx).settings.recycle_pinned;
        // The search box, where a folder's is (#559).
        let search = page.view.read(cx).search_box();
        // Unpinned from the sidebar: offer to pin it back.
        let pin = || {
            crate::explorer::ghost_button(
                "recycle-pin",
                Icon::Pin,
                true,
                t!("sidebar.add_favorite"),
                |_: &ClickEvent, _: &mut Window, cx: &mut App| Self::set_recycle_pinned(true, cx),
            )
        };
        // Tabs in the title bar: no title row of the page's own (the window's has the tabs); the
        // search box is the paper's first row, where a folder tab's path box is.
        let in_title = Self::tabs_in_title(cx);
        let search_row = search.clone().filter(|_| in_title).map(|s| {
            crate::explorer::page_search_row(
                s.into_any_element(),
                (!pinned).then(|| pin().into_any_element()),
                cx,
            )
        });
        let top_bar = (!in_title).then(|| {
            let search_w =
                (avail * 0.45).clamp(crate::theme::scaled_px(120.), crate::theme::scaled_px(600.));
            let search_slot = search.map(|s| {
                div()
                    .flex_shrink(1.)
                    .min_w(theme::h_ctl() * 3.)
                    .w(search_w)
                    .child(s)
                    .into_any_element()
            });
            let ws = cx.entity().downgrade();
            div()
                .h(theme::h_bar())
                .flex_none()
                .flex()
                .items_center()
                .gap(theme::s_2())
                .pr(theme::s_8())
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap(theme::s_8())
                        .px(theme::s_8())
                        .child(
                            svg()
                                .path(Icon::Trash.path())
                                .size(theme::icon())
                                .text_color(theme::text_muted()),
                        )
                        .child(
                            div()
                                .font_weight(theme::FW_STRONG)
                                .child(t!("recycle.title").into_owned()),
                        ),
                )
                .child(
                    super::drag_area_of("recycle-drag", ws.clone())
                        .flex_1()
                        .min_w_0()
                        .h_full(),
                )
                .children(search_slot)
                .when(!pinned, |d| d.child(pin()))
                .child(
                    super::drag_area_of("recycle-drag-end", ws)
                        .flex_none()
                        .w(theme::s_8())
                        .h_full(),
                )
        });
        Some(
            div()
                .id("recycle-page")
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .flex_col()
                .children(top_bar)
                .child(
                    // Same paper surface as the file list.
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .mr(theme::paper_gap())
                        .mb(theme::paper_gap())
                        .rounded(theme::r_paper())
                        .bg(theme::paper())
                        .shadow(theme::elev_2())
                        .overflow_hidden()
                        .children(search_row)
                        .child(div().flex().flex_1().min_h_0().child(page.view.clone())),
                )
                .into_any_element(),
        )
    }
}
