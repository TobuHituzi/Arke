// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! A window's start: the last session's tabs and the start location, once settings are read.

use std::path::Path;
use std::time::Instant;

use arke_core::NavKind;
use gpui::{App, Context, Entity, Window};

use super::{Startup, Workspace, saved};
use crate::explorer::{Explorer, StartClock};
use crate::settings::SettingsStore;

impl Workspace {
    /// Restores the last session. The left group's first tab is already open on its first folder.
    pub(super) fn restore_session(
        &mut self,
        session: &crate::settings::Session,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let groups = pane_groups_of(session);
        let shown = session
            .workspace
            .as_ref()
            .map(|w| (w.name.clone(), crate::saved_workspaces::session_workspace_indices(session, w)));
        let ids = self.restore_groups(&groups, true, window, cx);
        self.restore_shown_workspace(shown.as_ref(), &ids, None);
        self.ratio = crate::saved_workspaces::session_ratio(session).clamp(0.2, 0.8);
        self.restore_orientation(session, cx);
        self.synced = crate::saved_workspaces::session_synced(session);
        let actives = crate::saved_workspaces::session_actives(session);
        for side in 0..2 {
            let len = self.panes[side].tabs.len();
            self.panes[side].active = actives[side].min(len.saturating_sub(1));
        }
        self.focused = crate::saved_workspaces::session_focused(session).min(1);
        self.keep_pins_first();
        self.focus_active(window, cx);
        cx.notify();
    }

    /// Puts the session's pane orientation back into Settings and this frame's cached value.
    fn restore_orientation(&mut self, session: &crate::settings::Session, cx: &mut Context<Self>) {
        let orientation = session.migrated_orientation();
        let store = SettingsStore::global(cx);
        store.update(cx, |store, cx| {
            store.update(|st| st.pane_orientation = orientation, cx);
        });
        self.orientation = orientation;
    }

    /// Restores the last session's tabs before the tabs open now, which stay in front: the
    /// window was opened on a folder before the settings were read.
    pub(crate) fn restore_session_before(
        &mut self,
        session: &crate::settings::Session,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let kept = self.active_view().entity_id();
        let showing = self
            .active_view()
            .read(cx)
            .display_path()
            .map(Path::to_path_buf);
        let on_page = (
            self.tab_has_home(self.focused, self.active_ix()),
            self.tab_page(self.focused, self.active_ix(), cx),
        );
        // The folder or page asked for is open already: no second tab of it, except for one that
        // was left showing a search there. A page is the same over any folder, and a tab on a page
        // isn't one on the folder under it (#2604).
        let mut groups = pane_groups_of(session);
        let mut shown = session
            .workspace
            .as_ref()
            .map(|w| (w.name.clone(), crate::saved_workspaces::session_workspace_indices(session, w)));
        // The tab open now, when it stands for a tab of the session's workspace.
        let mut kept_in_workspace = None;
        if let Some(path) = showing {
            for side in 0..2 {
                // The tab open now stands for the removed one (in the focused pane), and
                // `restore_groups` tops up the other pane if this empties it.
                let Some(ix) = groups[side].iter().position(|t| {
                    (t.home, t.page) == on_page
                        && (on_page != (false, None) || t.path == path)
                        && crate::saved_workspaces::tab_search(t).is_none()
                }) else {
                    continue;
                };
                let saved = groups[side].remove(ix);
                let active = self.panes[self.focused].active;
                if let Some(tab) = self.panes[self.focused].tabs.get_mut(active) {
                    tab.pinned |= saved.pinned;
                    if tab.pinned && tab.name.is_none() {
                        tab.name = saved.name;
                    }
                }
                if let Some((_, indices)) = shown.as_mut() {
                    if indices[side].contains(&ix) {
                        kept_in_workspace = self.panes[self.focused].tabs.get(active).map(|t| t.id);
                    }
                    indices[side].retain(|&t| t != ix);
                    for t in &mut indices[side] {
                        if *t > ix {
                            *t -= 1;
                        }
                    }
                }
                break;
            }
        }
        let ids = self.restore_groups(&groups, false, window, cx);
        self.restore_shown_workspace(shown.as_ref(), &ids, kept_in_workspace);
        self.restore_orientation(session, cx);
        self.keep_pins_first();
        if let Some((side, ix)) = self.locate_id(kept) {
            self.focused = side;
            self.panes[side].active = ix;
        }
        self.focus_active(window, cx);
        cx.notify();
    }

    /// The workspace name the last session showed comes back with the tabs that came from it
    /// (#269). `ids` are the restored tabs per pane by index; `kept` a tab open before that
    /// stands for one of them.
    pub(super) fn restore_shown_workspace(
        &mut self,
        shown: Option<&(String, [Vec<usize>; 2])>,
        ids: &[Vec<Option<u64>>; 2],
        kept: Option<u64>,
    ) {
        let Some((name, indices)) = shown else {
            return;
        };
        let mut tabs: Vec<u64> = Vec::new();
        for side in 0..2 {
            for &ix in &indices[side] {
                tabs.extend(ids[side].get(ix).copied().flatten());
            }
        }
        tabs.extend(kept);
        if !tabs.is_empty() {
            self.saved
                .restore_shown(saved::ShownWorkspace::new(name.clone(), tabs));
        }
    }

    /// Opens `groups`' tabs: the left group's first tab reuses the one already open when
    /// `reuse_first` (it is open on that folder already), else all are new tabs before the ones
    /// open now. A group left empty gets a tab on the other group's first folder. Returns the
    /// ids made, per pane by index.
    pub(super) fn restore_groups(
        &mut self,
        groups: &[Vec<crate::settings::SessionTabV2>; 2],
        reuse_first: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> [Vec<Option<u64>>; 2] {
        let mut ids: [Vec<Option<u64>>; 2] = [Vec::new(), Vec::new()];
        for side in 0..2 {
            let mut next = 0;
            for (ix, saved) in groups[side].iter().enumerate() {
                let tab_ix = if side == 0 && ix == 0 && reuse_first {
                    0
                } else {
                    let at = if reuse_first {
                        self.panes[side].tabs.len()
                    } else {
                        next
                    };
                    self.insert_tab(side, saved.path.clone(), at, false, window, cx)
                };
                next = tab_ix + 1;
                if let Some(tab) = self.panes[side].tabs.get_mut(tab_ix) {
                    tab.pinned = saved.pinned;
                    tab.name = saved.name.clone().filter(|_| saved.pinned);
                    // What it was searched for comes back with it (#1174); nothing runs until
                    // the tab is shown.
                    if let Some(search) = crate::saved_workspaces::tab_search(saved) {
                        tab.view.update(cx, |e, cx| e.keep_search(search, cx));
                    }
                    // The folders that were expanded in its list open again once it is listed
                    // (#760); only a saved workspace has them.
                    if !saved.expanded.is_empty() {
                        let (path, names) = (saved.path.clone(), saved.expanded.clone());
                        tab.view.update(cx, |e, _| e.restore_expanded(path, &names));
                    }
                }
                ids[side].push(self.panes[side].tabs.get(tab_ix).map(|t| t.id));
                // Home and the singleton pages come back as they were left, in their tab.
                self.focused = side;
                self.panes[side].active = tab_ix;
                if saved.home {
                    self.open_home_fresh(false, false, window, cx);
                }
                match saved.page {
                    Some(crate::settings::SessionPage::Settings) => {
                        self.show_settings(window, cx);
                    }
                    Some(crate::settings::SessionPage::Recycle) => {
                        self.show_recycle(true, window, cx);
                        let view = self.active_view().clone();
                        if view.update(cx, |e, _| {
                            e.enter_page(arke_core::NavPage::RecycleBin, true)
                        }) {
                            self.note_navigation(view.entity_id(), cx);
                        }
                    }
                    Some(crate::settings::SessionPage::Shelf) => {
                        let view = self.active_view().clone();
                        view.update(cx, crate::explorer::Explorer::show_shelf_items);
                    }
                    None => {}
                }
            }
            if self.panes[side].tabs.is_empty() {
                let path = groups[1 - side]
                    .first()
                    .map(|t| t.path.clone())
                    .unwrap_or_else(super::home);
                self.insert_tab(side, path, 0, false, window, cx);
            }
        }
        ids
    }

    /// Settings loaded: if no path was given and the start location is the last session, switch once.
    pub(super) fn start_from_settings(
        &mut self,
        store: &Entity<SettingsStore>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.startup == Startup::Done || !store.read(cx).loaded {
            return;
        }
        // Upstream splits a one-sided window here when the last one had two sides. The fork's
        // window always has its two panes, so there is nothing to split; the flag is only
        // consumed. (`last_window_split` still says whether both panes held tabs.)
        let _ = std::mem::take(&mut self.split_at_start);
        self.start_as_set(store, window, cx);
    }

    /// Goes where the settings say a window starts. `true` when it took the tabs of a window of
    /// the last session, which are as they were left.
    fn start_as_set(
        &mut self,
        store: &Entity<SettingsStore>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let store = store.read(cx);
        let startup = std::mem::replace(&mut self.startup, Startup::Done);
        let start = crate::update::start_location(store.settings.start_location);
        crate::update::start_handled();
        // The last session, as read with the settings: a copy, so nothing holds it while the tabs
        // open (they save themselves into it).
        let last = store.state.get().clone();
        if let Some(place) = self.place_from_settings(startup, start, &store.settings, &last, cx) {
            crate::window_place::move_to_place(window, place, cx);
        }
        if startup == Startup::AroundAsked {
            // Opened on a folder before the settings were read: the last session comes back
            // around it, as when they are read in time (`open_explorer_window`).
            if other_explorer_windows(cx) {
                return false;
            }
            let single_window = store.settings.single_window;
            if start != crate::settings::StartLocation::LastSession {
                // Only the pinned tabs come back, in front of the folder asked for.
                let pinned = last.last_pinned_tabs(store.settings.pane_orientation);
                if pinned.panes.iter().any(|g| !g.tabs.is_empty()) {
                    self.restore_session_before(&pinned, window, cx);
                }
                return false;
            }
            let others = last.last_windows();
            if others.is_empty() {
                return false;
            }
            // This window takes the one used last, with the folder in front.
            let took = single_window.then_some(0);
            if single_window {
                self.restore_session_before(&others[0].session, window, cx);
            }
            if others.len() > usize::from(single_window) {
                let services = self.services.clone();
                let handle = window.window_handle();
                cx.defer(move |cx| {
                    crate::app_windows::open_session_windows(cx, &services, others, took, handle);
                });
            }
            return single_window;
        }
        // Pinned tabs come back whatever the start location is; with the last tabs they are part
        // of the session, and another open window has them already.
        let mut pinned = None;
        if start != crate::settings::StartLocation::LastSession && !other_explorer_windows(cx) {
            pinned = Some(last.last_pinned_tabs(store.settings.pane_orientation))
                .filter(|s| s.panes.iter().any(|g| !g.tabs.is_empty()));
            pinned = self.go_to_start_workspace(&[], pinned, cx);
        }
        match start {
            crate::settings::StartLocation::Home => {}
            crate::settings::StartLocation::HomePage => self.open_home_as(false, true, window, cx),
            crate::settings::StartLocation::LastFolder | crate::settings::StartLocation::Folder => {
                let folder = store
                    .settings
                    .start_path(start, store.last_session_folder.as_ref());
                if let Some(folder) = folder {
                    self.active_view()
                        .update(cx, |v, cx| v.navigate(folder, NavKind::New, cx));
                }
            }
            crate::settings::StartLocation::LastSession => {
                // The last tabs are already open in another window (restoring them again would
                // duplicate them): a new window starts on Home instead (#178).
                if other_explorer_windows(cx) {
                    self.open_home_as(false, true, window, cx);
                    return false;
                }
                // This window takes the first in the taskbar; the others open beside it (#1730).
                let others = last.last_windows();
                let took = crate::settings::SessionWindow::first_in_taskbar(&others);
                self.go_to_start_workspace(&others, None, cx);
                let Some(first) = others.get(took).and_then(|w| w.first_folder()).cloned() else {
                    return false;
                };
                self.active_view()
                    .update(cx, |v, cx| v.navigate(first, NavKind::New, cx));
                self.restore_session(&others[took].session, window, cx);
                if others.len() > 1 {
                    let services = self.services.clone();
                    let handle = window.window_handle();
                    let took = Some(took);
                    cx.defer(move |cx| {
                        crate::app_windows::open_session_windows(
                            cx, &services, others, took, handle,
                        );
                    });
                }
                return true;
            }
        }
        // The start tab is in place (Home page, last folder...): the pinned tabs go in front of it
        // and it stays the active one.
        if let Some(pinned) = pinned {
            self.restore_session_before(&pinned, window, cx);
        }
        false
    }

    /// Where the only window goes once the settings are read: to the place of the session's window
    /// it takes the tabs of, or where the last window was when it opened before they said so.
    /// `None` leaves it: it opened there (`open_explorer_window`), or another one is open.
    fn place_from_settings(
        &self,
        startup: Startup,
        start: crate::settings::StartLocation,
        settings: &crate::settings::Settings,
        last: &crate::session_state::SessionState,
        cx: &App,
    ) -> Option<crate::settings::WindowPlace> {
        if other_explorer_windows(cx) {
            return None;
        }
        // Opened on a folder, it takes the window used last in single window mode only; else the
        // first in the taskbar (`start_from_settings`).
        let takes_tabs = start == crate::settings::StartLocation::LastSession
            && (startup == Startup::Default || settings.single_window);
        let windows = last.last_windows();
        let took = if startup == Startup::Default {
            crate::settings::SessionWindow::first_in_taskbar(&windows)
        } else {
            0
        };
        let front = windows.into_iter().nth(took).filter(|_| takes_tabs);
        front
            .and_then(|w| w.place)
            .or_else(|| last.window.clone().filter(|_| self.opened_before_settings))
    }

    /// [`Self::place_from_settings`] for a window opened on a folder (`asked`) or not.
    #[cfg(test)]
    pub(crate) fn place_on_reading(
        &self,
        asked: bool,
        start: crate::settings::StartLocation,
        settings: &crate::settings::Settings,
        last: &crate::session_state::SessionState,
        cx: &App,
    ) -> Option<crate::settings::WindowPlace> {
        let startup = if asked {
            Startup::AroundAsked
        } else {
            Startup::Default
        };
        self.place_from_settings(startup, start, settings, last, cx)
    }

    /// The first window, opened on a folder before the settings were read: once they are, the last
    /// session may come back around it.
    pub(crate) fn restore_session_when_read(&mut self) {
        if self.startup == Startup::Done {
            self.startup = Startup::AroundAsked;
        }
    }

    /// A window opened on a folder asked for (on the command line, by another program): a first
    /// run's welcome page goes beside it, not over it. Call before the window's first frame.
    pub(crate) const fn mark_opened_on_folder(&mut self) {
        self.opened_on_folder = true;
    }

    /// The window's first frame has the folder's list if that is in by now: it was started before
    /// the window was there (`explorer/ahead.rs`). Call before the window's first frame.
    pub(crate) fn list_in_first_frame(&self, cx: &mut Context<Self>) {
        self.active_view().update(cx, Explorer::list_in_first_frame);
    }

    /// A window the resident process opened on request: time its start from `received`, when
    /// the request arrived. Call before the window's first frame.
    pub(crate) const fn time_from_request(&mut self, received: Instant) {
        self.start_clock = StartClock::Request(received);
    }

    /// The window's first frame shows the active tab's panes: the active one takes the window's
    /// start timing. A page in the focused pane's column (Home, Settings) means no folder's
    /// start is timed, as when pages covered the whole window.
    pub(super) fn hand_start_clock(&self, clock: StartClock, cx: &mut Context<Self>) {
        if clock == StartClock::Untimed || self.page_shown(self.focused) {
            return;
        }
        let view = self.active_view().clone();
        view.update(cx, |pane, _| pane.time_start(clock));
    }
}

/// `session`'s tabs as the two pane groups, keeping what a pre-v3 session holds (its tabs'
/// searches, and which side each was on) that `Session::pane_groups` would drop.
fn pane_groups_of(
    session: &crate::settings::Session,
) -> [Vec<crate::settings::SessionTabV2>; 2] {
    let panes = crate::saved_workspaces::session_panes(session);
    [
        panes.first().map_or_else(Vec::new, |g| g.tabs.clone()),
        panes.get(1).map_or_else(Vec::new, |g| g.tabs.clone()),
    ]
}

/// Whether another Arke window is open besides this one. Menus open in windows of their own
/// (`popup.rs`), so not every window counts.
fn other_explorer_windows(cx: &App) -> bool {
    cx.windows()
        .iter()
        .filter(|w| w.downcast::<Workspace>().is_some())
        .count()
        > 1
}
