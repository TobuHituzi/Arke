//! Saving a window: its tabs in the session whenever they change, beside every other open
//! window's (`session.rs`), and its place once moving or resizing settles. Restoring them is in
//! `workspace.rs` (`restore_tabs`, `start_from_settings`).

use std::path::Path;

use gpui::{App, Context, Subscription, Window};

use super::{Startup, Workspace};
use crate::settings::{KeepsUnknownKeys, SettingsStore};

/// What a window saves of itself: its tabs in the session, again only when they change, and its
/// place, once moving or resizing settles.
pub(super) struct SessionSave {
    /// Last session saved to settings; only saved again when it changes.
    saved: Option<crate::settings::Session>,
    /// The order the window opened in, which keeps its place in the taskbar when the session
    /// comes back (#1730).
    number: u64,
    /// Window position is saved only after moving or resizing settles.
    _bounds: Subscription,
    bounds_task: Option<gpui::Task<()>>,
}

impl SessionSave {
    /// For a window that is opening.
    pub(super) fn new(bounds: Subscription, cx: &mut App) -> Self {
        Self {
            saved: None,
            number: crate::session::number_window(cx),
            _bounds: bounds,
            bounds_task: None,
        }
    }
}

impl Workspace {
    /// The Settings or Recycle Bin page tab `(side, ix)` shows, which it comes back as (#598).
    pub(super) fn tab_page(&self, side: usize, ix: usize) -> Option<crate::settings::SessionPage> {
        use crate::settings::SessionPage;
        let Some(tab) = self.panes.get(side).and_then(|g| g.tabs.get(ix)) else {
            return None;
        };
        let view = tab.view.entity_id();
        let here = |owner: &super::pages::Owner| owner.view == view;
        if self.pages.settings.as_ref().is_some_and(|p| here(&p.owner)) {
            Some(SessionPage::Settings)
        } else if self.pages.recycle.as_ref().is_some_and(|p| here(&p.owner)) {
            Some(SessionPage::Recycle)
        } else {
            None
        }
    }

    /// Snapshot of this window's tabs for the last session. Panes without a path are skipped.
    pub(crate) fn session_snapshot(&self, cx: &App) -> crate::settings::Session {
        self.snapshot(false, cx)
    }

    /// [`Self::session_snapshot`] with the folders expanded in each pane's Details list, as a
    /// saved workspace keeps them (#760).
    pub(super) fn workspace_snapshot(&self, cx: &App) -> crate::settings::Session {
        self.snapshot(true, cx)
    }

    /// This window's pane groups; `expanded`: with each tab's expanded folders.
    fn snapshot(&self, expanded: bool, cx: &App) -> crate::settings::Session {
        let shown = self.saved.shown();
        let mut shown_tabs: [Vec<usize>; 2] = [Vec::new(), Vec::new()];
        let mut panes: Vec<crate::settings::SessionPaneGroup> = Vec::with_capacity(2);
        for side in 0..2 {
            let group = &self.panes[side];
            let mut tabs: Vec<crate::settings::SessionTabV2> = Vec::with_capacity(group.tabs.len());
            let mut active = 0;
            for (ix, tab) in group.tabs.iter().enumerate() {
                let Some(path) = tab.view.read(cx).display_path().map(Path::to_path_buf) else {
                    continue;
                };
                if shown.is_some_and(|s| s.has(tab.id)) {
                    shown_tabs[side].push(tabs.len());
                }
                if ix == group.active {
                    active = tabs.len();
                }
                tabs.push(crate::settings::SessionTabV2 {
                    path,
                    pinned: tab.pinned,
                    name: tab.name.clone().filter(|_| tab.pinned),
                    home: self.tab_has_home(side, ix),
                    page: self.tab_page(side, ix),
                    expanded: if expanded {
                        tab.view.read(cx).expanded_folders()
                    } else {
                        Vec::new()
                    },
                    other: serde_json::Map::new(),
                });
            }
            if group
                .tabs
                .get(group.active)
                .is_some_and(|t| t.view.read(cx).display_path().is_none())
            {
                active = tabs.len().saturating_sub(1);
            }
            panes.push(crate::settings::SessionPaneGroup {
                tabs,
                active,
                other: serde_json::Map::new(),
            });
        }
        let workspace = shown
            .filter(|_| !shown_tabs[0].is_empty() || !shown_tabs[1].is_empty())
            .map(|s| crate::settings::SessionWorkspace {
                name: s.name().to_owned(),
                panes: shown_tabs.to_vec(),
                tabs: Vec::new(),
                other: serde_json::Map::new(),
            });
        crate::settings::Session {
            panes,
            focused_pane: self.focused,
            ratio: self.ratio,
            orientation: Self::settings_orientation(cx),
            synced: self.synced,
            tabs: Vec::new(),
            active: 0,
            workspace,
            other: serde_json::Map::new(),
        }
    }

    /// Whether [`Self::session_snapshot`] would be `saved`, found by walking the tabs instead of
    /// building it: the window asks on every frame, and nearly always nothing changed. Mirrors
    /// the snapshot field by field; a `false` only costs building it.
    pub(super) fn session_matches(&self, saved: &crate::settings::Session, cx: &App) -> bool {
        let shown = self.saved.shown();
        let saved_groups = saved.pane_groups_ref();
        let saved_actives = saved.group_actives();
        // How many tabs the snapshot keeps (those with a path) per pane, and which came from
        // the shown workspace.
        let mut shown_tabs: [Vec<usize>; 2] = [Vec::new(), Vec::new()];
        for side in 0..2 {
            let group = &self.panes[side];
            let mut kept = 0;
            let mut active = 0;
            for (ix, tab) in group.tabs.iter().enumerate() {
                let Some(path) = tab.view.read(cx).display_path() else {
                    continue;
                };
                let Some(saved_tab) = saved_groups.side(side).get(kept) else {
                    return false;
                };
                // Compared exactly, as the derived `PartialEq` of `SessionTabV2` does.
                let own_name = tab.name.as_deref().filter(|_| tab.pinned);
                if saved_tab.path != path
                    || saved_tab.pinned != tab.pinned
                    || saved_tab.name.as_deref() != own_name
                    || saved_tab.home != self.tab_has_home(side, ix)
                    || saved_tab.page != self.tab_page(side, ix)
                {
                    return false;
                }
                if ix == group.active {
                    active = kept;
                }
                if shown.is_some_and(|s| s.has(tab.id)) {
                    shown_tabs[side].push(kept);
                }
                kept += 1;
            }
            if group
                .tabs
                .get(group.active)
                .is_some_and(|t| t.view.read(cx).display_path().is_none())
            {
                active = kept.saturating_sub(1);
            }
            if kept != saved_groups.side(side).len() || saved_actives[side] != active {
                return false;
            }
        }
        let workspace = shown
            .filter(|_| !shown_tabs[0].is_empty() || !shown_tabs[1].is_empty())
            .map(|s| {
                (
                    s.name().to_owned(),
                    shown_tabs[0].clone(),
                    shown_tabs[1].clone(),
                )
            });
        let saved_workspace = saved.workspace.as_ref().map(|w| {
            let indices = saved.migrated_workspace_indices(w);
            (w.name.clone(), indices[0].clone(), indices[1].clone())
        });
        saved.migrated_focused() == self.focused
            // While the divider is dragged the on-screen ratio moves on every mousemove, but
            // saving it waits for the drag's end: the `Splitter`'s `on_end` notifies with the
            // drag over, and this comparison then saves the final ratio in one go. Comparing
            // here would run the whole save chain (snapshot, settings clone and notify to
            // every tab) on every mousemove of the drag.
            && (self.dividers.panes || saved.migrated_ratio() == self.ratio)
            && saved.migrated_orientation() == Self::settings_orientation(cx)
            && saved.migrated_synced() == self.synced
            && saved_workspace == workspace
    }

    /// Saves this window's tabs in the session whenever they change (open, close, reorder,
    /// navigate), beside every other open window's (`session.rs`). Skipped until settings are
    /// loaded and the startup switch is done, so the previous session is not overwritten.
    pub(super) fn save_session_if_changed(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.startup != Startup::Done || !SettingsStore::global(cx).read(cx).loaded {
            return;
        }
        // Nothing changed (the usual frame): no snapshot is built. A saved session is never
        // empty, so this returns only where the comparison below would.
        if let Some(saved) = &self.session.saved
            && self.session_matches(saved, cx)
        {
            // Tests run with debug assertions: they check the two agree. While the divider
            // is dragged they legitimately differ in the ratio alone, whose save is deferred
            // to the drag's end (see `session_matches`).
            debug_assert!(
                self.dividers.panes || self.session_snapshot(cx) == *saved,
                "session_matches disagrees with session_snapshot"
            );
            return;
        }
        let snapshot = self.session_snapshot(cx);
        if snapshot.panes.iter().all(|g| g.tabs.is_empty())
            || self.session.saved.as_ref() == Some(&snapshot)
        {
            return;
        }
        // Where the window is, the first time; moving it saves it again (`remember_bounds`).
        let place = self.session.saved.is_none().then(|| window_place(window));
        self.session.saved = Some(snapshot.clone());
        let id = window.window_handle().window_id();
        let number = self.session.number;
        // Do not update other entities during paint; defer to the end of this cycle.
        cx.defer(move |cx| crate::session::save_tabs(id, number, snapshot, place, cx));
    }

    /// Writes window position and size to settings 400 ms after it stops changing, so a drag does
    /// not notify every view on each frame.
    pub(super) fn remember_bounds(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let place = window_place(window);
        let id = window.window_handle().window_id();
        self.session.bounds_task = Some(cx.spawn(async move |_, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(400))
                .await;
            cx.update(|cx| {
                SettingsStore::global(cx).update(cx, |s, cx| {
                    s.update(
                        |st| {
                            let mut place = place.clone();
                            place.keep_unknown_keys_of(st.window.as_ref());
                            st.window = Some(place);
                        },
                        cx,
                    );
                });
                crate::session::save_place(id, place, cx);
            });
        }));
    }
}

/// Where `window` is, in logical pixels; when maximized, the size it restores to.
fn window_place(window: &Window) -> crate::settings::WindowPlace {
    let (bounds, maximized) = match window.window_bounds() {
        gpui::WindowBounds::Windowed(b) => (b, false),
        gpui::WindowBounds::Maximized(b) | gpui::WindowBounds::Fullscreen(b) => (b, true),
    };
    crate::settings::WindowPlace {
        x: f32::from(bounds.origin.x),
        y: f32::from(bounds.origin.y),
        width: f32::from(bounds.size.width),
        height: f32::from(bounds.size.height),
        maximized,
        other: serde_json::Map::new(),
    }
}
