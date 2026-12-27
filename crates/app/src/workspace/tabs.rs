// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Tabs: opening, switching, closing and reopening them (Ctrl+Shift+T), pinning and reordering
//! them, and opening the folders clicked in the sidebar. Everything is scoped to one pane: a
//! tab is addressed by `(side, ix)` — which of the window's two panes, and where in it. The
//! plain `ix`-only helpers act in the focused pane.

use std::path::{Path, PathBuf};
use std::time::Instant;

use arke_core::{History, NavKind, NavPage};
use gpui::{App, Context, Entity, Focusable, KeyDownEvent, Window};

use super::{CloseTab, NewTab, NewWindow, NextTab, PrevTab, ReopenClosedTab, Workspace, home};
use crate::explorer::{Explorer, Printers};
use crate::settings::{SessionPage, SessionSearch, SessionTabV2, SettingsStore};

/// Closed tabs remembered for Ctrl+Shift+T. Tabs closed together count as one.
const CLOSED_TABS_MAX: usize = 20;

/// What a tab takes with it when it comes back, reopened or in another window.
pub(super) struct KeptPane {
    pub(super) path: PathBuf,
    /// Where Back and Forward go from it.
    history: History,
    /// The page it was on, over `path`.
    page: Option<NavPage>,
    /// It listed the shelf in place of `path`.
    shelf: bool,
    /// What it was searched for, which runs again once it is shown (#1174).
    search: Option<SessionSearch>,
}

impl KeptPane {
    /// `None` for a tab that is on no folder.
    pub(super) fn of(view: &Explorer) -> Option<Self> {
        Some(Self {
            path: view.kept_path()?.to_path_buf(),
            history: view.history.clone(),
            page: view.page(),
            shelf: view.shows_shelf(),
            search: view.stored_search(),
        })
    }
}

/// A closed tab: what it kept, its pane and index, and its pin.
pub(super) struct ClosedTab {
    side: usize,
    pane: KeptPane,
    at: usize,
    pinned: bool,
    /// The name a pinned tab was given.
    name: Option<String>,
    /// The page the tab showed, which it comes back showing (#660).
    page: Option<ClosedPage>,
    together: Together,
    /// It was the tab shown.
    shown: bool,
}

impl ClosedTab {
    /// What the tab kept, taken out of `tabs` (the last tab first, as they are put away), for
    /// the one `saved` is in pane `side`: on the same folder, listing the shelf as it was.
    /// (Upstream v0.15.0's `take_panes`, for this model's one-folder tabs: the one kept pane
    /// in a list, as [`Workspace::restore_panes`] takes it.)
    pub(super) fn take_panes(
        tabs: &mut Vec<Self>,
        side: usize,
        saved: &SessionTabV2,
    ) -> Option<Vec<KeptPane>> {
        let shelf = saved.page == Some(SessionPage::Shelf);
        let ix = tabs.iter().rposition(|tab| {
            tab.side == side && tab.pane.path == saved.path && tab.pane.shelf == shelf
        })?;
        Some(vec![tabs.remove(ix).pane])
    }
}

/// Whether a closed tab comes back on its own. Opening a saved workspace replaces all tabs, which
/// come back at once when nothing else keeps them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Together {
    /// On its own, or the last of those closed with it to come back.
    Last,
    /// With the one closed just before it.
    WithPrevious,
}

/// A page a closed tab was showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClosedPage {
    Home,
    Settings,
    Recycle,
}

/// Where the item at `ix` ends up after moving an item from `from` to `to`.
const fn index_after_move(ix: usize, from: usize, to: usize) -> usize {
    if ix == from {
        to
    } else if from < ix && ix <= to {
        ix - 1
    } else if to <= ix && ix < from {
        ix + 1
    } else {
        ix
    }
}

/// The index in `tabs` of an existing tab for `path` in the lane it is opening in, when one tab
/// per folder is on. `tabs` yields `(index, path)`, with `None` for a page covering its folder.
fn existing_folder_tab(
    one_tab_per_folder: bool,
    path: &Path,
    tabs: impl IntoIterator<Item = (usize, Option<PathBuf>)>,
) -> Option<usize> {
    if !one_tab_per_folder {
        return None;
    }
    tabs.into_iter()
        .filter_map(|(ix, p)| p.map(|p| (ix, p)))
        .find(|(_, existing)| crate::explorer::same_folder(existing, path))
        .map(|(ix, _)| ix)
}

impl Workspace {
    /// Inserts a new tab in the focused pane at `at`. Background tabs do not take focus.
    pub(crate) fn open_tab(
        &mut self,
        path: PathBuf,
        at: usize,
        activate: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.insert_tab(self.focused, path, at, activate, window, cx);
    }

    /// [`Self::open_tab`] in pane `side`.
    pub(crate) fn open_tab_in(
        &mut self,
        side: usize,
        path: PathBuf,
        at: usize,
        activate: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.insert_tab(side, path, at, activate, window, cx);
    }

    /// Where a tab opened at the end of the focused pane goes.
    pub(super) fn end_of_tabs(&self) -> usize {
        self.panes[self.focused].tabs.len()
    }

    /// "Open in new tab" and the like: with one tab per folder (a setting, on by default), a tab
    /// already showing `path` in either pane comes forward instead of a second one opening: the
    /// pane it lives in takes the keyboard. Asked for in the background (middle click), that tab
    /// stays where it is (it only flashes): a run of middle clicks isn't interrupted. Duplicate
    /// tab and explicit duplicates still open one ([`Self::open_tab`]).
    pub(crate) fn open_folder_tab(
        &mut self,
        path: PathBuf,
        at: usize,
        activate: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_folder_tab_in(self.focused, path, at, activate, window, cx);
    }

    /// [`Self::open_folder_tab`] opening in pane `side` when no tab in either pane shows the
    /// folder yet; a tab showing it in the other pane comes forward there instead.
    pub(super) fn open_folder_tab_in(
        &mut self,
        side: usize,
        path: PathBuf,
        at: usize,
        activate: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_folder_tab_scoped(side, path, at, activate, true, window, cx);
    }

    /// [`Self::open_folder_tab_in`] for an explicit "open in this pane" (`open_in_other_pane`):
    /// only a tab in pane `side` itself is reused, so asking for the other pane still opens the
    /// folder there even when this pane already shows it.
    pub(super) fn open_folder_tab_only_in(
        &mut self,
        side: usize,
        path: PathBuf,
        at: usize,
        activate: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_folder_tab_scoped(side, path, at, activate, false, window, cx);
    }

    fn open_folder_tab_scoped(
        &mut self,
        side: usize,
        path: PathBuf,
        at: usize,
        activate: bool,
        cross_pane: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let existing = if cross_pane {
            self.tab_showing_from(side, &path, cx)
        } else {
            self.tab_showing_in(side, &path, cx).map(|ix| (side, ix))
        };
        if let Some((found_side, tab_ix)) = existing {
            if activate {
                self.activate_in(found_side, tab_ix, window, cx);
            } else {
                self.flash_tab(found_side, tab_ix, cx);
            }
            return;
        }
        let at = self.insert_tab(side, path, at, activate, window, cx);
        let view = self.panes[side].tabs[at].view.clone();
        view.update(cx, |e, _| e.printers = Printers::HandOver);
    }

    /// The tab showing `path` in either pane, as `(side, ix)`, subject to one-tab-per-folder:
    /// pane `preferred` is searched first, then the other one.
    pub(super) fn tab_showing_from(
        &self,
        preferred: usize,
        path: &Path,
        cx: &App,
    ) -> Option<(usize, usize)> {
        let preferred = preferred.min(1);
        self.tab_showing_in(preferred, path, cx)
            .map(|ix| (preferred, ix))
            .or_else(|| {
                let other = 1 - preferred;
                self.tab_showing_in(other, path, cx).map(|ix| (other, ix))
            })
    }

    /// The tab in pane `side` showing `path`, with no page over it, subject to one-tab-per-folder.
    /// A folder shortcut asked for again (#1891): the tab that went through it shows its target.
    pub(super) fn tab_showing_in(&self, side: usize, path: &Path, cx: &App) -> Option<usize> {
        let tabs = self.panes[side].tabs.iter().enumerate().map(|(ix, tab)| {
            let path = (self.page_title(tab.view.entity_id()).is_none())
                .then(|| {
                    let view = tab.view.read(cx);
                    view.display_path()
                        .is_some_and(|p| crate::explorer::same_folder(p, path))
                        .then(|| path.to_path_buf())
                        .or_else(|| view.reached_through(path).then(|| path.to_path_buf()))
                })
                .flatten();
            (ix, path)
        });
        existing_folder_tab(Self::one_tab_per_folder(cx), path, tabs)
    }

    /// Opens `path` in a new tab from the content of tab `opener`: it goes right after that tab,
    /// and later ones opened in the background from it go after the earlier ones, in the order
    /// they were opened. Anything not opened from a tab's content goes at the end instead.
    pub(crate) fn open_child_tab(
        &mut self,
        opener: (usize, usize),
        path: PathBuf,
        activate: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (side, opener_ix) = opener;
        let Some(opener_id) = self.panes[side].tabs.get(opener_ix).map(|t| t.id) else {
            return;
        };
        let at = self.child_slot(side, opener_ix, opener_id);
        let before: Vec<u64> = self
            .panes
            .iter()
            .flat_map(|group| group.tabs.iter().map(|t| t.id))
            .collect();
        self.open_folder_tab_in(side, path, at, activate, window, cx);
        if let Some(new) = self
            .panes
            .iter()
            .flat_map(|group| group.tabs.iter())
            .find(|t| !before.contains(&t.id))
        {
            self.opener_run = (!activate).then_some((opener_id, new.id));
        }
    }

    /// Several selected folders opened in tabs from tab `opener` (no names to select then), or
    /// "Open file location in new tab" on search results there (#487, #695): each of
    /// `folders` opens in a tab after the opener (in the order given, a folder some tab already
    /// shows comes forward instead, as with any new tab), with its names selected. The first
    /// folder's tab ends up in front. The folder the results were searched in (`source` shows it
    /// under the results) leaves the search in place instead: a tab on it beside the search
    /// would show nothing new.
    pub(super) fn open_locations(
        &mut self,
        source: &Entity<Explorer>,
        opener: (usize, usize),
        folders: &[(PathBuf, Vec<std::sync::Arc<str>>)],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for (dir, names) in folders {
            let searched = source
                .read(cx)
                .display_path()
                .is_some_and(|here| crate::explorer::same_folder(here, dir));
            if searched {
                source.update(cx, |explorer, cx| {
                    explorer.navigate_selecting_all(dir.clone(), NavKind::New, names.clone(), cx);
                });
                continue;
            }
            self.open_child_tab(opener, dir.clone(), false, window, cx);
            if let Some((side, ix)) = self.tab_showing_from(opener.0, dir, cx) {
                let view = self.panes[side].tabs[ix].view.clone();
                view.update(cx, |explorer, cx| {
                    explorer.select_in_folder(dir, names.clone(), cx);
                });
            }
        }
        if let Some((dir, _)) = folders.first()
            && let Some((side, ix)) = self.tab_showing_from(opener.0, dir, cx)
        {
            self.activate_in(side, ix, window, cx);
        }
    }

    /// Where the next tab opened from tab `opener` goes: after the last one of its run.
    fn child_slot(&self, side: usize, opener: usize, opener_id: u64) -> usize {
        if side == self.focused
            && self.panes[side].active == opener
            && let Some((run_opener, last)) = self.opener_run
            && run_opener == opener_id
            && let Some(last_ix) = self.panes[side].tabs.iter().position(|t| t.id == last)
            && last_ix > opener
        {
            return last_ix + 1;
        }
        opener + 1
    }

    pub(super) fn flash_tab(&mut self, side: usize, ix: usize, cx: &mut Context<Self>) {
        let Some(id) = self.panes[side].tabs.get(ix).map(|t| t.id) else {
            return;
        };
        let serial = self.tab_flash.map_or(0, |(_, s)| s.wrapping_add(1));
        self.tab_flash = Some((id, serial));
        cx.notify();
    }

    #[cfg(test)]
    pub(crate) fn tab_flash_for_test(&self, ix: usize) -> Option<u32> {
        self.tab_flash(self.focused, ix)
    }

    /// The flash serial of tab `(side, ix)`, if it is flashing.
    pub(super) fn tab_flash(&self, side: usize, ix: usize) -> Option<u32> {
        let id = self.panes[side].tabs.get(ix)?.id;
        self.tab_flash
            .filter(|&(flashing, _)| flashing == id)
            .map(|(_, serial)| serial)
    }

    pub(super) fn one_tab_per_folder(cx: &App) -> bool {
        cx.try_global::<crate::settings::GlobalSettings>()
            .is_some_and(|g| g.0.read(cx).settings.one_tab_per_folder)
    }

    fn double_click_closes_tab(cx: &App) -> bool {
        cx.try_global::<crate::settings::GlobalSettings>()
            .is_some_and(|g| g.0.read(cx).settings.double_click_closes_tab)
    }

    /// A click on tab `ix` of pane `side`: it comes to the front. The second click of a double
    /// click closes it instead with "Double-click closes a tab" on (#471), when both clicks were
    /// on this tab, the first not on its close button, and it isn't pinned.
    pub(super) fn tab_clicked(
        &mut self,
        side: usize,
        ix: usize,
        clicks: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.panes[side].tabs.get(ix) else {
            return;
        };
        let (id, pinned) = (tab.id, tab.pinned);
        let first = self.tab_drag.clicked.take();
        if clicks == 1 {
            self.tab_drag.clicked = Some(id);
        }
        if clicks == 2 && first == Some(id) && !pinned && Self::double_click_closes_tab(cx) {
            self.close_tab_with_mouse_in(side, ix, window, cx);
            return;
        }
        self.activate_in(side, ix, window, cx);
    }

    /// [`Self::open_tab`], returning where the tab went in pane `side`: new tabs never go among
    /// the pinned ones.
    pub(super) fn insert_tab(
        &mut self,
        side: usize,
        path: PathBuf,
        at: usize,
        activate: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> usize {
        let tab = self.make_tab(path, None, Instant::now(), window, cx);
        self.release_tab_widths(side);
        let at = at.clamp(self.panes[side].pinned_count(), self.panes[side].tabs.len());
        self.panes[side].tabs.insert(at, tab);
        if activate {
            self.activate_in(side, at, window, cx);
        } else {
            if at <= self.panes[side].active {
                self.panes[side].active += 1;
            }
            self.focus_active(window, cx);
        }
        cx.notify();
        at
    }

    /// A drag rested on the tab `id` (`spring.rs`), or ended without a drop after one did: it
    /// comes to the front (its pane takes the keyboard). Returns the tab that was in front, if
    /// it changed.
    pub(crate) fn spring_activate(
        &mut self,
        id: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<u64> {
        let (side, ix) = self.find_tab(id)?;
        if side == self.focused && ix == self.active_ix() {
            return None;
        }
        let was = Some(self.panes[self.focused].active_tab().id);
        self.activate_in(side, ix, window, cx);
        was
    }

    /// Shows tab `ix` of the focused pane.
    pub(crate) fn activate(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let side = self.focused;
        self.activate_in(side, ix, window, cx);
    }

    /// Shows tab `ix` of pane `side` and gives that pane the keyboard.
    pub(crate) fn activate_in(
        &mut self,
        side: usize,
        ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if ix < self.panes[side].tabs.len() {
            if (side, ix) != (self.focused, self.active_ix()) {
                self.opener_run = None;
            }
            self.panes[side].active = ix;
            self.focused = side;
            self.focus_active(window, cx);
            cx.notify();
        }
    }

    /// Gives the other pane the keyboard, keeping its shown tab.
    pub(crate) fn activate_side(
        &mut self,
        side: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if side != self.focused && side < self.panes.len() {
            self.focused = side;
            self.focus_active(window, cx);
            cx.notify();
        }
    }

    /// Focuses what the focused pane's active tab shows: its page (Home, Settings, the Recycle
    /// Bin) when one covers the list, otherwise the list. A hidden list can't take keys, so with
    /// the list focused under a page, shortcuts such as Ctrl+W did nothing.
    /// The active tab's content changed (Back or Forward between a folder and Home, a folder
    /// opened from the Recycle Bin) with the keyboard on what was there: the keyboard goes to
    /// what is shown now, or it would be left on something no longer drawn (#795).
    pub(super) fn keys_follow_content(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = self
            .page_focus(self.focused, cx)
            .unwrap_or_else(|| self.active_view().read(cx).focus_handle(cx));
        if let Some(before) = self.content_keys.replace(now.clone())
            && before != now
            && before.is_focused(window)
        {
            window.focus(&now, cx);
        }
    }

    pub(super) fn focus_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.note_active(cx);
        let focus = self
            .page_focus(self.focused, cx)
            .unwrap_or_else(|| self.active_view().read(cx).focus_handle(cx));
        window.focus(&focus, cx);
    }

    /// A tab closed with the mouse (its close button, a middle click) in the focused pane. On the
    /// horizontal strip the tabs left keep their widths until the pointer leaves the strip
    /// (#488), so the next tab's close button comes under the pointer.
    pub(crate) fn close_tab_with_mouse(
        &mut self,
        ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let side = self.focused;
        self.close_tab_with_mouse_in(side, ix, window, cx);
    }

    /// [`Self::close_tab_with_mouse`] in pane `side`.
    pub(crate) fn close_tab_with_mouse_in(
        &mut self,
        side: usize,
        ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if Self::horizontal_tabs(cx) && self.panes[side].tabs.len() > 1 {
            self.hold_tab_widths(side, ix);
        }
        self.close_tab_in(side, ix, window, cx);
    }

    /// Closes tab `ix` of the focused pane.
    pub(crate) fn close_tab(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let side = self.focused;
        self.close_tab_in(side, ix, window, cx);
    }

    /// Closes tab `ix` of pane `side`. A pane never goes empty: closing its last tab puts a
    /// home-folder tab in its place. The window closes only when the last tab of *both* panes
    /// is closed (then the `LastTabAction` setting applies, as it did for the last tab).
    pub(crate) fn close_tab_in(
        &mut self,
        side: usize,
        ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_tab_in_inner(side, ix, true, window, cx);
    }

    /// [`Self::close_tab_in`]; `allow_window_close`: whether closing both panes' last tabs
    /// may close the window. The split toggle uses `false`: it must never take the window
    /// with it, whichever pane is focused.
    pub(crate) fn close_tab_keep_window(
        &mut self,
        side: usize,
        ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_tab_in_inner(side, ix, false, window, cx);
    }

    fn close_tab_in_inner(
        &mut self,
        side: usize,
        ix: usize,
        allow_window_close: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if ix >= self.panes[side].tabs.len() {
            return;
        }
        if self.panes[side].tabs.len() == 1 {
            // Only a close in the focused pane can be the window's last tab: closing the other
            // pane's only tab (its close button, the split toggle) just puts a home tab there.
            if allow_window_close
                && self.panes[1 - side].tabs.len() == 1
                && side == self.focused
            {
                if SettingsStore::global(cx).read(cx).settings.last_tab
                    == crate::settings::LastTabAction::Home
                {
                    if !(side == self.focused && self.home_open(side)) {
                        self.activate_in(side, ix, window, cx);
                        self.remember_closed(side, ix, cx);
                        self.open_home_fresh(false, true, window, cx);
                    }
                    return;
                }
                window.remove_window();
                return;
            }
            self.remember_closed(side, ix, cx);
            self.panes[side].tabs.remove(ix);
            self.panes[side].active = 0;
            // In the focused pane the home tab takes the keyboard; in the other pane it just
            // appears there (inserting in the background would leave `active` past it).
            let was_focused = side == self.focused;
            self.insert_tab(side, home(), 0, was_focused, window, cx);
            if !was_focused {
                self.panes[side].active = 0;
            }
            return;
        }
        self.remember_closed(side, ix, cx);
        self.panes[side].tabs.remove(ix);
        let group = &mut self.panes[side];
        if ix < group.active || group.active >= group.tabs.len() {
            group.active = group.active.saturating_sub(1);
        }
        if side == self.focused {
            self.focus_active(window, cx);
        }
        cx.notify();
    }

    /// Records a tab about to close, for Ctrl+Shift+T.
    pub(super) fn remember_closed(&mut self, side: usize, ix: usize, cx: &App) {
        if let Some(closed) = self.closed_tab(side, ix, cx) {
            self.push_closed(closed);
        }
    }

    /// Tab `(side, ix)` as Ctrl+Shift+T reopens it.
    fn closed_tab(&self, side: usize, ix: usize, cx: &App) -> Option<ClosedTab> {
        let tab = self.panes[side].tabs.get(ix)?;
        let pane = KeptPane::of(tab.view.read(cx))?;
        let page = match self.tab_page(side, ix, cx) {
            Some(SessionPage::Settings) => Some(ClosedPage::Settings),
            Some(SessionPage::Recycle) => Some(ClosedPage::Recycle),
            // The shelf's list is kept by the tab that shows it.
            Some(SessionPage::Shelf) | None => {
                self.tab_has_home(side, ix).then_some(ClosedPage::Home)
            }
        };
        Some(ClosedTab {
            page,
            side,
            pinned: tab.pinned,
            name: tab.name.clone().filter(|_| tab.pinned),
            pane,
            at: ix,
            together: Together::Last,
            shown: side == self.focused && ix == self.panes[side].active,
        })
    }

    /// Adds a closed tab as the newest, letting the oldest go past [`CLOSED_TABS_MAX`], with the
    /// ones closed together with it.
    fn push_closed(&mut self, closed: ClosedTab) {
        let last = |c: &ClosedTab| c.together == Together::Last;
        let sets = self.closed.iter().filter(|c| last(c)).count();
        if last(&closed) && sets >= CLOSED_TABS_MAX {
            let rest = self.closed.iter().skip(1);
            let oldest = 1 + rest.take_while(|c| !last(c)).count();
            self.closed.drain(..oldest);
        }
        self.closed.push(closed);
    }

    /// Closes the tabs `ids`, replaced by others: one Ctrl+Shift+T brings them all back. The
    /// caller says which tab is shown then.
    pub(super) fn close_replaced(&mut self, ids: &[u64], cx: &mut Context<Self>) {
        let mut together = Together::Last;
        let front = self.panes[self.focused]
            .tabs
            .get(self.panes[self.focused].active)
            .map(|t| t.id);
        // From the back, so indices stay valid; the first closed is restored last.
        for side in 0..2 {
            for ix in (0..self.panes[side].tabs.len()).rev() {
                let id = self.panes[side].tabs[ix].id;
                if !ids.contains(&id) {
                    continue;
                }
                if let Some(closed) = self.closed_tab(side, ix, cx) {
                    self.push_closed(ClosedTab {
                        together,
                        shown: Some(id) == front,
                        ..closed
                    });
                    together = Together::WithPrevious;
                }
                self.panes[side].tabs.remove(ix);
            }
        }
    }

    /// Closes the tabs `ids`, which their workspace keeps: they come back with it, not with
    /// Ctrl+Shift+T. Returns them, for where Back and Forward went in each.
    pub(super) fn put_away(&mut self, ids: &[u64], cx: &mut Context<Self>) -> Vec<ClosedTab> {
        let mut away = Vec::with_capacity(ids.len());
        for side in 0..2 {
            for ix in (0..self.panes[side].tabs.len()).rev() {
                if ids.contains(&self.panes[side].tabs[ix].id) {
                    away.extend(self.closed_tab(side, ix, cx));
                    self.panes[side].tabs.remove(ix);
                }
            }
        }
        away
    }

    /// Ctrl+Shift+T: reopens the most recently closed tab, or the ones closed together with it,
    /// with the one of them that was shown in front.
    pub(super) fn reopen_closed_tab(
        &mut self,
        _: &ReopenClosedTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut shown = None;
        let mut reopened = Vec::new();
        while let Some(closed) = self.closed.pop() {
            let (together, was_shown) = (closed.together, closed.shown);
            let id = self.reopen(closed, window, cx);
            reopened.extend(id);
            if was_shown {
                shown = id;
            }
            if together == Together::Last {
                break;
            }
        }
        if let Some((side, ix)) = shown.and_then(|id| self.find_tab(id))
            && (side, ix) != (self.focused, self.active_ix())
        {
            self.activate_in(side, ix, window, cx);
        }
        // After the switches to them, so that Back goes through their folders first.
        self.note_kept_histories(&reopened, cx);
    }

    /// Gives tab `(side, ix)` what `kept` kept, and with `show_home` draws Home again over it
    /// if it was on it. The caller says which tab is active afterwards.
    pub(super) fn restore_pane(
        &mut self,
        side: usize,
        ix: usize,
        mut kept: KeptPane,
        show_home: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !super::home_on(cx) {
            // Turned off since: no step leads to it, as in the tabs that were open then.
            kept.history.forget(NavPage::Home, Some(&kept.path));
            kept.page = kept.page.filter(|&page| page != NavPage::Home);
        }
        let home = kept.page == Some(NavPage::Home);
        let Some(tab) = self.panes[side].tabs.get(ix) else {
            return;
        };
        tab.view.update(cx, |e, cx| {
            e.history = kept.history;
            e.set_page(kept.page);
            if kept.shelf {
                e.show_shelf_items(cx);
            } else if let Some(search) = kept.search {
                e.keep_search(search, cx);
            }
            cx.notify();
        });
        if show_home && home {
            self.focused = side;
            self.panes[side].active = ix;
            // The tab is on Home already, so this draws it and adds no step.
            self.open_home_fresh(false, false, window, cx);
        }
    }

    /// [`Self::restore_pane`] for the kept panes of a tab: this model's tab has one, so the
    /// first is given to tab `(side, ix)` and any others are let go.
    pub(super) fn restore_panes(
        &mut self,
        side: usize,
        ix: usize,
        panes: Vec<KeptPane>,
        show_homes: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(kept) = panes.into_iter().next() {
            self.restore_pane(side, ix, kept, show_homes, window, cx);
        }
    }

    /// A window has one tab that lists the shelf: when one is open, it comes forward instead of
    /// a tab with `panes` that only lists the shelf too (`true`). With a folder beside the
    /// list, that tab opens on its folder.
    pub(super) fn shelf_is_there(
        &mut self,
        panes: &mut [KeptPane],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !panes.iter().any(|pane| pane.shelf) || self.shelf_tab(cx).is_none() {
            return false;
        }
        for pane in &mut *panes {
            pane.shelf = false;
        }
        panes.len() == 1 && self.go_to_shelf_tab(window, cx)
    }

    /// Reopens `closed` at its old index in its pane, and shows it. Returns the reopened (or
    /// already open) tab's id.
    fn reopen(
        &mut self,
        mut closed: ClosedTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<u64> {
        // Settings and the Recycle Bin exist once: when one is open in another tab, that tab
        // comes forward instead of a second copy.
        let existing = match closed.page {
            Some(ClosedPage::Settings) => self.pages.settings.as_ref().map(|p| p.owner.clone()),
            Some(ClosedPage::Recycle) => self.pages.recycle.as_ref().map(|p| p.owner.clone()),
            _ => None,
        };
        if let Some(owner) = existing.as_ref() {
            let id = self
                .tab_of(owner)
                .and_then(|(side, ix)| self.panes[side].tabs.get(ix))
                .map(|t| t.id);
            if self.go_to_page(Some(owner), window, cx) {
                return id;
            }
        }
        if self.shelf_is_there(std::slice::from_mut(&mut closed.pane), window, cx) {
            // The shelf tab that was already open came forward.
            return self.panes[self.focused]
                .tabs
                .get(self.panes[self.focused].active)
                .map(|t| t.id);
        }
        let side = closed.side.min(1);
        let had_home = closed.pane.page == Some(NavPage::Home);
        let mut at = self.insert_tab(side, closed.pane.path.clone(), closed.at, true, window, cx);
        if closed.pinned {
            if let Some(tab) = self.panes[side].tabs.get_mut(at) {
                tab.pinned = true;
                tab.name = closed.name;
            }
            at = self.move_tab_in(side, at, closed.at, cx);
        }
        self.focused = side;
        self.panes[side].active = at;
        // A page tab comes back as that page (#660), in its place.
        self.restore_pane(side, at, closed.pane, closed.page.is_some(), window, cx);
        self.focused = side;
        self.panes[side].active = at;
        match closed.page {
            // Unless the tab said so itself, and has it back already.
            Some(ClosedPage::Home) if !had_home => self.open_home_fresh(false, false, window, cx),
            Some(ClosedPage::Home) | None => {}
            Some(ClosedPage::Settings) => self.show_settings(window, cx),
            Some(ClosedPage::Recycle) => {
                self.show_recycle(true, window, cx);
                let view = self.active_view().clone();
                if view.update(cx, |e, _| {
                    e.enter_page(arke_core::NavPage::RecycleBin, true)
                }) {
                    self.note_navigation(view.entity_id(), cx);
                }
            }
        }
        self.panes[side].tabs.get(at).map(|t| t.id)
    }

    /// Tab context menu "Duplicate": opens a tab on the same folder next to it in the focused pane.
    pub(crate) fn duplicate_tab(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let side = self.focused;
        self.duplicate_tab_in(side, ix, window, cx);
    }

    /// [`Self::duplicate_tab`] in pane `side`.
    pub(crate) fn duplicate_tab_in(
        &mut self,
        side: usize,
        ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(path) = self.panes[side]
            .tabs
            .get(ix)
            .and_then(|t| t.view.read(cx).display_path().map(Path::to_path_buf))
        else {
            return;
        };
        self.open_tab_in(side, path, ix + 1, true, window, cx);
    }

    /// Tab context menu "Close other tabs": keeps only `keep` (and the pinned tabs) in its pane.
    /// Closed tabs can be restored with Ctrl+Shift+T.
    pub(crate) fn close_other_tabs(
        &mut self,
        keep: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let side = self.focused;
        self.close_other_tabs_in(side, keep, window, cx);
    }

    /// [`Self::close_other_tabs`] in pane `side`.
    pub(crate) fn close_other_tabs_in(
        &mut self,
        side: usize,
        keep: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(id) = self.panes[side].tabs.get(keep).map(|t| t.id) else {
            return;
        };
        self.close_unpinned_except_in(side, Some(id), window, cx);
    }

    /// Tab context menu "Close all tabs" for the focused pane: closes every tab in the pane
    /// that isn't pinned. With nothing pinned, one tab on the home folder stays in the pane.
    pub(crate) fn close_all_tabs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let side = self.focused;
        self.close_all_tabs_in(side, window, cx);
    }

    /// [`Self::close_all_tabs`] in pane `side`.
    pub(crate) fn close_all_tabs_in(
        &mut self,
        side: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.panes[side].pinned_count() == 0 {
            let at = self.panes[side].tabs.len();
            let at = self.insert_tab(side, home(), at, false, window, cx);
            let id = self.panes[side].tabs[at].id;
            self.close_unpinned_except_in(side, Some(id), window, cx);
        } else {
            self.close_unpinned_except_in(side, None, window, cx);
        }
    }

    /// Tab context menu "Close tabs to the right" ("below" in the vertical list, #457): closes
    /// the tabs after `from` in its pane that aren't pinned. Closed tabs can be restored with
    /// Ctrl+Shift+T.
    pub(crate) fn close_tabs_after(
        &mut self,
        from: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let side = self.focused;
        self.close_tabs_after_in(side, from, window, cx);
    }

    /// [`Self::close_tabs_after`] in pane `side`.
    pub(crate) fn close_tabs_after_in(
        &mut self,
        side: usize,
        from: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(keep) = self.panes[side].tabs.get(from).map(|t| t.id) else {
            return;
        };
        let doomed: Vec<u64> = self.panes[side]
            .tabs
            .iter()
            .skip(from + 1)
            .filter(|t| !t.pinned)
            .map(|t| t.id)
            .collect();
        self.close_tabs_by_id_in(side, &doomed, Some(keep), window, cx);
    }

    /// The tabs "Close duplicate tabs" closes in pane `side` (#440): those showing a folder
    /// another tab before them in the pane shows. Of the tabs on one folder the first stays;
    /// but a pinned one, and the pane's active tab, always stay (and then the ones that are not
    /// either go). The same folder spelled differently (`C:\Work`, `c:\work\`) counts as one.
    /// A tab with a page over its folder, and the shelf's tab, neither count nor close.
    pub(crate) fn duplicate_tabs_in(&self, side: usize, cx: &App) -> Vec<u64> {
        let group = &self.panes[side];
        let keys: Vec<Option<String>> = group
            .tabs
            .iter()
            .enumerate()
            .map(|(ix, tab)| {
                if self.page_title(tab.view.entity_id()).is_some()
                    || self.tab_has_home(side, ix)
                    || tab.view.read(cx).shows_shelf()
                {
                    return None;
                }
                tab.view.read(cx).display_path().map(arke_core::path::key)
            })
            .collect();
        let stays = |ix: usize, tab: &super::Tab| tab.pinned || ix == group.active;
        let mut held: std::collections::HashSet<&str> = std::collections::HashSet::new();
        for (ix, tab) in group.tabs.iter().enumerate() {
            if let Some(key) = &keys[ix]
                && stays(ix, tab)
            {
                held.insert(key);
            }
        }
        let mut doomed = Vec::new();
        for (ix, tab) in group.tabs.iter().enumerate() {
            let Some(key) = &keys[ix] else {
                continue;
            };
            if stays(ix, tab) {
                continue;
            }
            if held.contains(key.as_str()) || !held.insert(key) {
                doomed.push(tab.id);
            }
        }
        doomed
    }

    /// [`Self::duplicate_tabs_in`] for the focused pane.
    pub(crate) fn duplicate_tabs(&self, cx: &App) -> Vec<u64> {
        self.duplicate_tabs_in(self.focused, cx)
    }

    /// Tab context menu "Close duplicate tabs" (#440) in the focused pane.
    pub(crate) fn close_duplicate_tabs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let side = self.focused;
        self.close_duplicate_tabs_in(side, window, cx);
    }

    /// [`Self::close_duplicate_tabs`] in pane `side`.
    pub(crate) fn close_duplicate_tabs_in(
        &mut self,
        side: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let doomed = self.duplicate_tabs_in(side, cx);
        self.close_tabs_by_id_in(side, &doomed, None, window, cx);
    }

    /// Closes every unpinned tab of pane `side` except the one with id `keep`. They can be
    /// restored with Ctrl+Shift+T. The pane's active tab stays active if it's still open, else
    /// the kept one is.
    fn close_unpinned_except_in(
        &mut self,
        side: usize,
        keep: Option<u64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let doomed: Vec<u64> = self.panes[side]
            .tabs
            .iter()
            .filter(|t| Some(t.id) != keep)
            .map(|t| t.id)
            .collect();
        self.close_tabs_by_id_in(side, &doomed, keep, window, cx);
    }

    /// Closes the unpinned tabs among `doomed` (ids) in pane `side`. The pane's active tab
    /// stays active if it's still open, else the tab `fallback` is (or the first). Closed tabs
    /// can be restored with Ctrl+Shift+T.
    fn close_tabs_by_id_in(
        &mut self,
        side: usize,
        doomed: &[u64],
        fallback: Option<u64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.panes[side]
            .tabs
            .iter()
            .any(|t| !t.pinned && doomed.contains(&t.id))
        {
            return;
        }
        let active_id = self.panes[side].active_tab().id;
        for ix in (0..self.panes[side].tabs.len()).rev() {
            let tab = &self.panes[side].tabs[ix];
            if !tab.pinned && doomed.contains(&tab.id) {
                self.remember_closed(side, ix, cx);
                self.panes[side].tabs.remove(ix);
            }
        }
        self.panes[side].active = self.panes[side]
            .tabs
            .iter()
            .position(|t| t.id == active_id)
            .or_else(|| self.panes[side].tabs.iter().position(|t| Some(t.id) == fallback))
            .unwrap_or(0);
        if side == self.focused {
            self.focus_active(window, cx);
        }
        cx.notify();
    }

    /// How many tabs of the focused pane are pinned (they are the first ones).
    pub(super) fn pinned_count(&self) -> usize {
        self.panes[self.focused].pinned_count()
    }

    /// Pins or unpins tab `ix` of the focused pane. Pinning moves it to the end of the pinned
    /// tabs, unpinning to just after them.
    pub(crate) fn toggle_pin(&mut self, ix: usize, cx: &mut Context<Self>) {
        let side = self.focused;
        self.toggle_pin_in(side, ix, cx);
    }

    /// [`Self::toggle_pin`] in pane `side`.
    pub(crate) fn toggle_pin_in(&mut self, side: usize, ix: usize, cx: &mut Context<Self>) {
        let Some(tab) = self.panes[side].tabs.get_mut(ix) else {
            return;
        };
        tab.pinned = !tab.pinned;
        tab.name = None;
        let pinned = self.panes[side].tabs.iter().filter(|t| t.pinned).count();
        let to = if self.panes[side].tabs[ix].pinned {
            pinned - 1
        } else {
            pinned
        };
        self.move_tab_in(side, ix, to, cx);
        self.sync_locks(cx);
        cx.notify();
    }

    /// Pinned tabs keep their folder: their panes send moves elsewhere to a new tab. Run on
    /// pinning and before every paint (sessions, workspaces and Ctrl+Shift+T bring pins back).
    /// A tab that lists the shelf does the same: a folder opens beside it.
    pub(super) fn sync_locks(&self, cx: &mut Context<Self>) {
        for group in &self.panes {
            for tab in &group.tabs {
                let view = tab.view.read(cx);
                let keeps = tab.keeps() || view.shows_shelf();
                if view.locked != keeps {
                    tab.view.update(cx, |e, cx| {
                        e.locked = keeps;
                        cx.notify();
                    });
                }
            }
        }
    }

    /// Restores the rule that pinned tabs come first in each pane (after loading a session or a
    /// workspace that broke it, e.g. a hand-edited file). Each pane's active tab stays active.
    pub(super) fn keep_pins_first(&mut self) {
        for group in &mut self.panes {
            let active_id = group.tabs.get(group.active).map(|t| t.id);
            group.tabs.sort_by_key(|t| !t.pinned);
            group.active = group
                .tabs
                .iter()
                .position(|t| Some(t.id) == active_id)
                .unwrap_or(0);
        }
    }

    /// Opens a new tab on the focused pane's current folder without going through Ctrl+T.
    pub(super) fn new_tab(&mut self, _: &NewTab, window: &mut Window, cx: &mut Context<Self>) {
        let path = self.current_dir(cx);
        let at = self.panes[self.focused].tabs.len();
        self.open_folder_tab(path, at, true, window, cx);
    }

    /// Ctrl+N: opens another window on this tab's folder. On a page (Home, Settings...) there is
    /// no folder to show, and none on a server or in an archive (the menu offers no new window
    /// for one there), so the new window starts where any new window does.
    pub(super) fn new_window(&mut self, _: &NewWindow, _: &mut Window, cx: &mut Context<Self>) {
        crate::instance::open_new_window(self.new_window_folder(cx));
    }

    fn new_window_folder(&self, cx: &App) -> Option<PathBuf> {
        if self.page_shown(self.focused) {
            return None;
        }
        self.active_view()
            .read(cx)
            .display_path()
            .filter(|path| !arke_core::site::off_disk(path))
            .map(Path::to_path_buf)
    }

    pub(super) fn current_dir(&self, cx: &App) -> PathBuf {
        self.active_view()
            .read(cx)
            .display_path()
            .map_or_else(home, Path::to_path_buf)
    }

    /// Ctrl+W: closes the focused pane's active tab (a pane's last tab is replaced by a home
    /// tab; see [`Self::close_tab_in`]).
    pub(super) fn close_active(
        &mut self,
        _: &CloseTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (side, ix) = (self.focused, self.active_ix());
        self.close_tab_in(side, ix, window, cx);
    }

    pub(super) fn next_tab(&mut self, _: &NextTab, window: &mut Window, cx: &mut Context<Self>) {
        let len = self.panes[self.focused].tabs.len();
        let ix = (self.active_ix() + 1) % len;
        self.activate(ix, window, cx);
    }

    pub(super) fn prev_tab(&mut self, _: &PrevTab, window: &mut Window, cx: &mut Context<Self>) {
        let len = self.panes[self.focused].tabs.len();
        let ix = (self.active_ix() + len - 1) % len;
        self.activate(ix, window, cx);
    }

    /// Ctrl+1..8 switches to tab N of the focused pane, Ctrl+9 to its last tab, as in browsers.
    pub(super) fn on_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ks = &event.keystroke;
        if !ks.modifiers.control || ks.modifiers.alt || ks.modifiers.shift {
            return;
        }
        let Ok(n) = ks.key.parse::<usize>() else {
            return;
        };
        let ix = match n {
            1..=8 => n - 1,
            9 => self.panes[self.focused].tabs.len() - 1,
            _ => return,
        };
        self.activate(ix, window, cx);
        cx.stop_propagation();
    }

    pub(crate) fn navigate_active(
        &mut self,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some((side, ix)) = self
            .tab_showing_from(self.focused, &path, cx)
            .filter(|&(side, ix)| (side, ix) != (self.focused, self.active_ix()))
        {
            self.activate_in(side, ix, window, cx);
            return;
        }
        if self.active_pinned_elsewhere(&path, cx) {
            self.open_child_tab((self.focused, self.active_ix()), path, true, window, cx);
            return;
        }
        self.drop_shown_page();
        let view = self.active_view().clone();
        view.update(cx, |e, cx| e.navigate(path, NavKind::New, cx));
        self.focus_active(window, cx);
    }

    /// A folder typed or picked in the path bar of a folder tab: opens in that tab, or with one
    /// tab per folder on, switches to a tab in either pane already showing it.
    pub(super) fn path_typed(
        &mut self,
        source: &Entity<Explorer>,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.locate(source) == Some((self.focused, self.active_ix())) {
            self.navigate_active(path, window, cx);
        } else {
            source.update(cx, |e, cx| e.navigate(path, NavKind::New, cx));
        }
    }

    /// The focused pane's active tab is pinned and `path` isn't its folder (a pinned tab whose
    /// folder failed to open can go elsewhere in place, see
    /// [`Explorer::keeps_folder`](crate::explorer::Explorer::keeps_folder)).
    pub(super) fn active_pinned_elsewhere(&self, path: &Path, cx: &App) -> bool {
        self.active_keeps_folder(cx)
            && (self.active_shows_page()
                || self
                    .active_view()
                    .read(cx)
                    .display_path()
                    .is_none_or(|here| !crate::explorer::same_folder(here, path)))
    }

    /// Whether a place (a page such as Home or the Recycle Bin) opens in a tab of its own: asked
    /// for, or because the active tab is pinned. Every page opener goes through this, so a
    /// pinned tab is never navigated away by a new entry point (#1558).
    pub(super) fn needs_own_tab(&self, asked: bool, cx: &App) -> bool {
        asked || self.active_keeps_folder(cx)
    }

    /// The active side shows a page (Home, the Recycle Bin, Settings...) over its folder.
    pub(super) fn active_shows_page(&self) -> bool {
        self.page_icon(self.active_view().entity_id()).is_some()
    }

    /// The active side of the active tab keeps its folder (a pinned tab) or lists the shelf:
    /// any other place, Home too (#1558), opens in a new tab. A pinned tab that shows a page
    /// keeps the page the same way, whether or not a folder is under it.
    pub(super) fn active_keeps_folder(&self, cx: &App) -> bool {
        let view = self.active_view().read(cx);
        if view.shows_shelf() {
            return true;
        }
        let released = view.locked && !view.keeps_folder() && !self.active_shows_page();
        let tab = self.panes[self.focused].active_tab();
        tab.keeps() && !released
    }

    /// Middle click on a folder in the sidebar: a new tab in the background, in front with Ctrl
    /// (#591), in the focused pane.
    pub(super) fn open_middle_clicked(
        &mut self,
        path: PathBuf,
        modifiers: gpui::Modifiers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.open_favorite_file(&path, cx) {
            return;
        }
        let at = self.panes[self.focused].tabs.len();
        self.open_folder_tab(path, at, modifiers.control, window, cx);
    }

    /// A favorite that is a file (#348): opened with its program, as a double-click in the list
    /// opens it, from its row, the column of icons or the keyboard. Returns whether `path` was
    /// one.
    pub(super) fn open_favorite_file(
        &self,
        path: &std::path::Path,
        cx: &mut Context<Self>,
    ) -> bool {
        if !crate::settings::SettingsStore::global(cx)
            .read(cx)
            .settings
            .is_favorite_file(path)
        {
            return false;
        }
        self.open_with_shell(path.to_path_buf(), cx);
        true
    }

    /// A click on a folder in the sidebar: opens it in the focused pane, or with Ctrl in a new
    /// tab there, in the background or with Shift too in front, as a link in a browser (#291).
    pub(super) fn open_clicked(
        &mut self,
        path: PathBuf,
        modifiers: gpui::Modifiers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.open_favorite_file(&path, cx) {
            return;
        }
        if modifiers.control {
            let at = self.panes[self.focused].tabs.len();
            self.open_folder_tab(path, at, modifiers.shift, window, cx);
        } else {
            self.navigate_active(path, window, cx);
        }
    }

    /// Where tab `from` of pane `side` may go when asked to move to `to`: pinned tabs stay
    /// among the pinned ones and the others below them.
    pub(super) fn clamp_move(&self, side: usize, from: usize, to: usize) -> usize {
        let group = &self.panes[side];
        let pinned = group.tabs.iter().filter(|t| t.pinned).count();
        let to = to.min(group.tabs.len().saturating_sub(1));
        if group.tabs.get(from).is_some_and(|t| t.pinned) {
            to.min(pinned.saturating_sub(1))
        } else {
            to.max(pinned)
        }
    }

    /// [`Self::move_tab_in`] in the focused pane.
    pub(super) fn move_tab(&mut self, from: usize, to: usize, cx: &mut Context<Self>) -> usize {
        let side = self.focused;
        self.move_tab_in(side, from, to, cx)
    }

    /// Moves tab `from` of pane `side` to position `to` (after it when dragging down, before it
    /// when dragging up), kept on its side of the pinned tabs. Returns where it went. The pane's
    /// active tab stays the same tab regardless of reordering.
    pub(super) fn move_tab_in(
        &mut self,
        side: usize,
        from: usize,
        to: usize,
        cx: &mut Context<Self>,
    ) -> usize {
        if from >= self.panes[side].tabs.len() {
            return from;
        }
        let to = self.clamp_move(side, from, to);
        if from == to {
            return from;
        }
        let tab = self.panes[side].tabs.remove(from);
        self.panes[side].tabs.insert(to, tab);
        self.panes[side].active = index_after_move(self.panes[side].active, from, to);
        cx.notify();
        to
    }
}

#[cfg(test)]
mod tab_order_tests {
    use super::index_after_move;

    #[test]
    fn indices_follow_the_moved_tab() {
        for len in 1..6 {
            for from in 0..len {
                for to in 0..len {
                    let mut order: Vec<usize> = (0..len).collect();
                    let moved = order.remove(from);
                    order.insert(to, moved);
                    for ix in 0..len {
                        assert_eq!(
                            order[index_after_move(ix, from, to)],
                            ix,
                            "len {len} from {from} to {to} ix {ix}"
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::existing_folder_tab;
    use std::path::{Path, PathBuf};

    #[test]
    fn duplicate_tab_dedupe_decision() {
        let a = PathBuf::from("folder/a");
        let b = PathBuf::from("folder/b");
        let tabs = || {
            vec![
                (0, Some(a.clone())),
                (1, None), // a page covering its folder is not a duplicate folder tab
                (2, Some(b.clone())),
            ]
        };
        assert_eq!(existing_folder_tab(true, Path::new("folder/b"), tabs()), Some(2));
        assert_eq!(existing_folder_tab(true, Path::new("folder/a"), tabs()), Some(0));
        assert_eq!(existing_folder_tab(true, Path::new("folder/c"), tabs()), None);
        assert_eq!(
            existing_folder_tab(false, Path::new("folder/a"), tabs()),
            None,
            "with the setting off duplicates are allowed"
        );
    }
}
