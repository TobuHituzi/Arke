//! Dual pane extras and saved workspaces, the parts of `Workspace` that look at more than one
//! pane or tab at a time:
//!
//! - **Synchronized browsing** (Ctrl+Shift+S): going into a subfolder or up in the active pane
//!   repeats the same relative move in the other pane, when that folder exists there.
//! - **Compare folders** (Ctrl+Shift+D): marks items that only one side has or that differ in size
//!   or modified time (`arke_core::compare`, run off the UI thread). Stops when either pane goes
//!   to another folder; refreshes when a listing changes.
//! - **Saved workspaces**: the open tabs, with their splits, folders and the folders expanded in
//!   their lists, saved under a name (`saved_workspaces.rs`). Opening one replaces the open tabs;
//!   pinned tabs stay. One is changed only when asked ("Update with current tabs", #445).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use arke_core::NavKind;
use arke_core::path::{PathMove, apply_move, path_move};
use gpui::{
    App, ClickEvent, Context, Entity, EventEmitter, Focusable, SharedString, Subscription, Task,
    Window, div, prelude::*, svg,
};
use rust_i18n::t;

use super::Workspace;
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::explorer::Explorer;
use crate::saved_workspaces::{SavedWorkspace, WorkspaceStore, clean_name};
use crate::settings::SessionTabV2;
use crate::text_input::{InputEvent, TextInput};
use crate::theme;
use crate::workspace::TooltipBelowExt as _;

/// This window's saved workspaces: the Workspaces panel while it is open, and the saved workspace
/// its tabs came from. Only this module changes it; the session code reads what the window shows
/// with [`Saved::shown`] and puts it back with [`Saved::restore_shown`].
pub(super) struct Saved {
    /// The Workspaces panel, while it is open.
    panel: Option<(Entity<WorkspacesPanel>, Subscription)>,
    /// The panel closed without a choice, fading out (it draws itself leaving).
    closing: Option<crate::motion::Leaving<Entity<WorkspacesPanel>>>,
    /// The saved workspace this window was opened from or saved as last (#269).
    shown: Option<ShownWorkspace>,
}

impl Saved {
    /// No panel open and no saved workspace shown. The window follows the saved workspaces itself
    /// (`redraw::Stores::WORKSPACES`).
    pub(super) const fn new() -> Self {
        Self {
            panel: None,
            closing: None,
            shown: None,
        }
    }

    /// The saved workspace this window shows, if any.
    pub(super) const fn shown(&self) -> Option<&ShownWorkspace> {
        self.shown.as_ref()
    }

    /// The window shows `shown` again, as the last session left it.
    pub(super) fn restore_shown(&mut self, shown: ShownWorkspace) {
        self.shown = Some(shown);
    }

    /// The Workspaces panel to draw: the open one, or one closed without a choice fading out.
    pub(super) fn panel(&self) -> Option<Entity<WorkspacesPanel>> {
        self.panel.as_ref().map_or_else(
            || self.closing.as_ref().map(|ghost| ghost.value.clone()),
            |(panel, _)| Some(panel.clone()),
        )
    }
}

/// A running folder comparison in a split tab.
pub(super) struct CompareState {
    /// Listing (generation, version) of each pane the current marks belong to; when either
    /// changes (a refresh, a file copied over) the comparison runs again.
    seen: Option<[(u64, u64); 2]>,
    _task: Option<Task<()>>,
}

impl Workspace {
    // --- Synchronized browsing ---

    /// Turns synchronized browsing on or off (window-wide). Not while the focused pane's active
    /// tab is pinned: it keeps its folder, so there would be nothing to repeat.
    pub(super) fn toggle_sync(&mut self, cx: &mut Context<Self>) {
        if self.panes[self.focused].active_tab().pinned {
            return;
        }
        self.synced = !self.synced;
        // Start from where both panes are now.
        for group in &mut self.panes {
            let path = group.active_view().read(cx).current_path().map(Path::to_path_buf);
            group.active_tab_mut().last = path;
        }
        cx.notify();
    }

    /// A pane's tab finished opening `path`. Ends a comparison, and with synchronized browsing
    /// repeats the move in the other pane (only for moves the user made in the focused pane's
    /// active tab, so the repeated move doesn't bounce back).
    pub(super) fn pane_navigated(
        &mut self,
        side: usize,
        ix: usize,
        path: &Path,
        cx: &mut Context<Self>,
    ) {
        let (old, was_pinned) = {
            let Some(tab) = self.panes[side].tabs.get_mut(ix) else {
                return;
            };
            // The mark of "Open folders in Arke" (#285) holds only while this tab stays on its folder.
            if tab
                .early
                .as_ref()
                .is_some_and(|(early, _)| !crate::explorer::same_folder(early, path))
            {
                tab.early = None;
            }
            (tab.last.replace(path.to_path_buf()), tab.pinned)
        };
        if old.as_deref() == Some(path) {
            // A refresh: the comparison picks the new listing up by itself.
            return;
        }
        if self.compare.take().is_some() {
            for group in &self.panes {
                group.active_view().update(cx, |e, cx| e.set_compare(None, cx));
            }
            cx.notify();
        }
        if !self.synced
            || was_pinned
            || (side, ix) != (self.focused, self.panes[self.focused].active)
        {
            return;
        }
        let Some(step) = old.and_then(|old| path_move(&old, path)) else {
            return;
        };
        let other = self.panes[1 - side].active_view().clone();
        let Some(base) = other.read(cx).current_path().map(Path::to_path_buf) else {
            return;
        };
        // A parent always exists; a subfolder of the same name may not, which is looked up off
        // the UI thread (it may be a slow network folder).
        let fs = Arc::clone(&self.services.fs);
        let (tx, rx) = flume::bounded(1);
        let from = base.clone();
        crate::explorer::spawn_thread("sync-browse", move || {
            let target = match &step {
                PathMove::Down(names) => find_subfolder(fs.as_ref(), &from, names),
                PathMove::Up(_) => apply_move(&from, &step),
            };
            let _ = tx.send(target);
        });
        cx.spawn(async move |_, cx| {
            let Ok(Some(target)) = rx.recv_async().await else {
                return;
            };
            other.update(cx, |e, cx| {
                // Skip it if that pane went somewhere else in the meantime.
                if e.current_path() == Some(base.as_path()) {
                    e.navigate(target, NavKind::New, cx);
                }
            });
        })
        .detach();
    }

    // --- Compare folders ---

    pub(super) fn toggle_compare(&mut self, cx: &mut Context<Self>) {
        self.compare = match self.compare.take() {
            Some(_) => None,
            None => Some(CompareState {
                seen: None,
                _task: None,
            }),
        };
        for group in &self.panes {
            group.active_view().update(cx, |e, cx| e.set_compare(None, cx));
        }
        cx.notify();
    }

    pub(super) fn select_differences(&mut self, cx: &mut Context<Self>) {
        if self.compare.is_none() {
            return;
        }
        for group in &self.panes {
            group.active_view().update(cx, Explorer::select_compared);
        }
    }

    /// Before paint: (re)runs the comparison of the panes' active tabs once both listings are
    /// complete and whenever either changes. The work happens on a background thread.
    pub(super) fn refresh_compare(&mut self, cx: &mut Context<Self>) {
        if self.compare.is_none() {
            return;
        }
        let listing = |side: usize| {
            self.panes[side]
                .active_view()
                .read(cx)
                .model
                .as_ref()
                .filter(|m| m.complete)
                .map(|m| ((m.generation, m.version), Arc::clone(&m.entries)))
        };
        let (Some((left_key, left)), Some((right_key, right))) = (listing(0), listing(1)) else {
            return;
        };
        let key = [left_key, right_key];
        let views = [
            self.panes[0].active_view().clone(),
            self.panes[1].active_view().clone(),
        ];
        if self.compare.as_ref().is_some_and(|c| c.seen == Some(key)) {
            return;
        }
        let work = cx
            .background_executor()
            .spawn(async move { arke_core::compare::compare(&left, &right) });
        let task = cx.spawn(async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |this, cx| {
                // Still comparing the same listings in the same tabs?
                let current = (this.panes[0].active_view() == &views[0]
                    && this.panes[1].active_view() == &views[1])
                    && this.compare.as_ref().is_some_and(|c| c.seen == Some(key));
                if !current {
                    return;
                }
                let [left, right] = views;
                left.update(cx, |e, cx| e.set_compare(Some(Arc::new(result.left)), cx));
                right.update(cx, |e, cx| e.set_compare(Some(Arc::new(result.right)), cx));
            });
        });
        self.compare = Some(CompareState {
            seen: Some(key),
            _task: Some(task),
        });
    }

    // --- Saved workspaces ---

    /// Opens the Workspaces panel: save the open tabs (under a name made from them), open, update,
    /// rename or delete saved ones.
    pub(crate) fn open_workspaces(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.saved.panel.is_some() {
            return;
        }
        let snapshot = self.workspace_snapshot(cx);
        let count: usize = snapshot.panes.iter().map(|g| g.tabs.len()).sum();
        let base = self.name_from_tabs(count, cx);
        let panel = cx.new(|cx| WorkspacesPanel::new(snapshot, &base, window, cx));
        let events = cx.subscribe_in(&panel, window, |this, panel, event, window, cx| {
            if let PanelEvent::Renamed { from, to } = event {
                // The panel stays open; the name shown beside the tabs follows.
                if let Some(shown) = this.saved.shown.as_mut()
                    && shown.name.to_lowercase() == from.to_lowercase()
                {
                    shown.name.clone_from(to);
                }
                cx.notify();
                return;
            }
            this.saved.panel = None;
            match event {
                PanelEvent::Open(name) => this.open_saved_workspace(name, window, cx),
                PanelEvent::Saved(name) => {
                    this.saved.shown = Some(ShownWorkspace {
                        name: name.clone(),
                        tabs: this
                            .panes
                            .iter()
                            .flat_map(|g| g.tabs.iter().map(|t| t.id))
                            .collect(),
                    });
                }
                PanelEvent::Updated(before) => {
                    this.saved.shown = Some(ShownWorkspace {
                        name: before.name.clone(),
                        tabs: this
                            .panes
                            .iter()
                            .flat_map(|g| g.tabs.iter().map(|t| t.id))
                            .collect(),
                    });
                    this.offer_update_undo(before.clone(), cx);
                }
                PanelEvent::Deleted { ix, saved } => {
                    this.offer_workspace_undo(*ix, saved.clone(), cx);
                }
                PanelEvent::Closed => {
                    crate::motion::Leaving::start(
                        this,
                        panel.clone(),
                        |this| &mut this.saved.closing,
                        cx,
                    );
                }
                PanelEvent::Renamed { .. } => {}
            }
            this.focus_active(window, cx);
            cx.notify();
        });
        self.saved.panel = Some((panel, events));
        cx.notify();
    }

    /// A saved workspace was deleted in the panel, which closed so the toast is in reach: the
    /// toast says so and offers Undo for a while, as for a favorite taken off the sidebar. Undo
    /// puts it back in its place.
    fn offer_workspace_undo(&self, ix: usize, saved: SavedWorkspace, cx: &mut Context<Self>) {
        let text = t!("workspaces.deleted", name = saved.name.as_str()).into_owned();
        self.active_view().update(cx, |view, cx| {
            view.notice.text = Some(text.clone());
            view.notice.actions = vec![crate::explorer::NoticeAction {
                text,
                label: t!("toast.undo").into_owned().into(),
                run: std::rc::Rc::new(move |cx: &mut App| {
                    WorkspaceStore::global(cx).update(cx, |store, cx| {
                        store.update(|w| w.restore(ix, saved.clone()), cx);
                    });
                }),
            }];
            cx.notify();
        });
    }

    /// A saved workspace was updated with the open tabs in the panel, which closed (#445): the
    /// toast says so and offers Undo for a while, which puts back the tabs it had (`before`).
    fn offer_update_undo(&self, before: SavedWorkspace, cx: &mut Context<Self>) {
        let text = t!("workspaces.updated", name = before.name.as_str()).into_owned();
        self.active_view().update(cx, |view, cx| {
            view.notice.text = Some(text.clone());
            view.notice.actions = vec![crate::explorer::NoticeAction {
                text,
                label: t!("toast.undo").into_owned().into(),
                run: std::rc::Rc::new(move |cx: &mut App| {
                    WorkspaceStore::global(cx).update(cx, |store, cx| {
                        store.update(|w| w.put_back(before.clone()), cx);
                    });
                }),
            }];
            cx.notify();
        });
    }

    /// The name a new workspace is offered under (#829): the title of the first tab that isn't
    /// pinned (pinned tabs stay in every workspace, so they don't tell one apart), and how many
    /// tabs come with it, as in "Downloads + 2". `count` is the number of tabs saved. "Workspace"
    /// when no tab has a title.
    fn name_from_tabs(&self, count: usize, cx: &App) -> String {
        let tab = self
            .panes
            .iter()
            .flat_map(|g| g.tabs.iter())
            .find(|t| !t.pinned)
            .or_else(|| self.panes[0].tabs.first());
        let title = tab.map(|tab| {
            let view = &tab.view;
            tab.name
                .clone()
                .filter(|_| tab.pinned)
                .or_else(|| self.page_title(view.entity_id()).map(|(title, _)| title))
                .unwrap_or_else(|| view.read(cx).folder_title().to_string())
        });
        match title.as_deref().map(clean_name).filter(|t| !t.is_empty()) {
            Some(title) if count > 1 => t!(
                "workspaces.name_more",
                name = title,
                count = arke_core::format::format_count(count - 1)
            )
            .into_owned(),
            Some(title) => title,
            None => t!("workspaces.default_name").into_owned(),
        }
    }

    /// Opens the saved workspace `name`: its tabs replace the open ones in each pane, except
    /// pinned tabs, which stay (a pinned tab the workspace also has in that pane isn't opened
    /// twice). One Ctrl+Shift+T brings the replaced tabs back.
    pub(crate) fn open_saved_workspace(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let saved: Option<SavedWorkspace> = WorkspaceStore::global(cx)
            .read(cx)
            .workspaces()
            .get(name)
            .cloned();
        let Some(saved) = saved else {
            return;
        };
        let groups = saved.pane_groups();
        if groups.iter().all(Vec::is_empty) {
            return;
        }
        let replaced: Vec<u64> = self
            .panes
            .iter()
            .flat_map(|g| g.tabs.iter())
            .filter(|t| !t.pinned)
            .map(|t| t.id)
            .collect();
        let pinned: [Vec<(u64, PathBuf)>; 2] = [0, 1].map(|side| {
            self.panes[side]
                .tabs
                .iter()
                .filter(|t| t.pinned)
                .filter_map(|t| {
                    t.view
                        .read(cx)
                        .display_path()
                        .map(|path| (t.id, path.to_path_buf()))
                })
                .collect()
        });
        let mut opened: Vec<u64> = Vec::new();
        let mut first: Option<u64> = None;
        let mut active: Option<u64> = None;
        let actives = saved.group_actives();
        let focused_side = saved.migrated_focused();
        for side in 0..2 {
            for (ix, tab) in groups[side].iter().enumerate() {
                // The same folder in another spelling (`C:\Work` and `c:\work\`) is the same tab.
                let already = tab.pinned.then(|| {
                    pinned[side]
                        .iter()
                        .find(|(_, path)| crate::explorer::same_folder(path, &tab.path))
                }).flatten();
                let id = match already {
                    Some((id, _)) => *id,
                    None => match self.open_saved_tab(side, tab, window, cx) {
                        Some(id) => id,
                        None => continue,
                    },
                };
                first.get_or_insert(id);
                opened.push(id);
                if side == focused_side && ix == actives[side] {
                    active = Some(id);
                }
            }
        }
        self.close_replaced(&replaced, cx);
        // A pane the workspace left empty (it had no tabs for it) keeps a home tab.
        for side in 0..2 {
            if self.panes[side].tabs.is_empty() {
                let at = self.insert_tab(side, super::home(), 0, false, window, cx);
                let _ = at;
                self.panes[side].active = 0;
            }
        }
        self.keep_pins_first();
        self.saved.shown = (!opened.is_empty()).then(|| ShownWorkspace {
            name: saved.name.clone(),
            tabs: opened.clone(),
        });
        let active = active.or(first);
        if let Some(id) = active
            && let Some((side, ix)) = self.find_tab(id)
        {
            self.panes[side].active = ix;
            self.focused = side;
        }
        self.focus_active(window, cx);
        cx.notify();
    }

    /// Opens one saved tab at the end of pane `side`; returns its id.
    fn open_saved_tab(
        &mut self,
        side: usize,
        saved: &SessionTabV2,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<u64> {
        let at = self.panes[side].tabs.len();
        let ix = self.insert_tab(side, saved.path.clone(), at, false, window, cx);
        let tab = self.panes[side].tabs.get_mut(ix)?;
        tab.pinned = saved.pinned;
        tab.name = saved.name.clone().filter(|_| saved.pinned);
        let id = tab.id;
        // The folders that were expanded in the tab's list open again once it is listed (#760).
        if !saved.expanded.is_empty() {
            let path = saved.path.clone();
            let names = saved.expanded.clone();
            tab.view.update(cx, |e, _| e.restore_expanded(path, &names));
        }
        Some(id)
    }
}

/// `base` followed by `names`, each matched case-insensitively against the folders actually
/// there (so the path keeps the other side's own spelling). `None` if one is missing.
fn find_subfolder(
    fs: &dyn arke_core::Fs,
    base: &Path,
    names: &[std::ffi::OsString],
) -> Option<PathBuf> {
    let mut dir = base.to_path_buf();
    for name in names {
        let want = name.to_string_lossy().to_lowercase();
        let found = fs
            .read_dir(&dir)
            .ok()?
            .filter_map(Result::ok)
            .find(|e| e.is_dir_like() && *e.sort_key == *want.as_str())?;
        dir.push(&*found.name);
    }
    Some(dir)
}

/// The saved workspace a window shows (#269): opened from it, or saved as it last.
pub(super) struct ShownWorkspace {
    name: String,
    /// The tabs that came from it (or were saved in it): once they are all closed, the window
    /// no longer shows it.
    tabs: Vec<u64>,
}

impl ShownWorkspace {
    /// The workspace `name` shown by the tabs `tabs` (ids), as the last session left it.
    pub(super) const fn new(name: String, tabs: Vec<u64>) -> Self {
        Self { name, tabs }
    }

    pub(super) fn name(&self) -> &str {
        &self.name
    }

    /// Whether the tab `id` came from the workspace.
    pub(super) fn has(&self, id: u64) -> bool {
        self.tabs.contains(&id)
    }
}

impl Workspace {
    /// The name of the saved workspace this window shows, while one of its tabs is open and it
    /// is still saved.
    pub(super) fn shown_workspace_name(&self, cx: &mut App) -> Option<String> {
        let shown = self.saved.shown.as_ref()?;
        if !self
            .panes
            .iter()
            .flat_map(|g| g.tabs.iter())
            .any(|t| shown.tabs.contains(&t.id))
        {
            return None;
        }
        let store = WorkspaceStore::global(cx);
        store
            .read(cx)
            .workspaces()
            .get(&shown.name)
            .map(|w| w.name.clone())
    }

    /// The workspace's name, small and muted, after the Tabs heading or before the Workspaces
    /// button of the tab strip.
    pub(super) fn workspace_label(&self, cx: &mut App) -> Option<gpui::Div> {
        workspace_label_of(self.shown_workspace_name(cx))
    }

    /// The tab list's name for screen readers: "Tabs", then the workspace's name.
    pub(super) fn tabs_label(&self, cx: &mut App) -> String {
        tabs_label_of(self.shown_workspace_name(cx))
    }

    /// Tabs header and tab strip button that opens the Workspaces panel of window `ws`.
    pub(super) fn workspaces_button(ws: gpui::WeakEntity<Self>) -> gpui::Stateful<gpui::Div> {
        crate::components::IconButton::new(
            "open-workspaces",
            Icon::Workspaces,
            t!("workspaces.title").into_owned(),
        )
        .size(crate::components::IconButtonSize::Compact)
        .icon_color(theme::text_subtle())
        .into_div()
        .on_click(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            let _ = ws.update(cx, |this, cx| this.open_workspaces(window, cx));
        })
        .tooltip_below(t!("workspaces.title").into_owned())
    }
}

/// The name of the saved workspace a window shows (`name`), small and muted, after the Tabs
/// heading or before the Workspaces button of the tab strip.
pub(super) fn workspace_label_of(name: Option<String>) -> Option<gpui::Div> {
    let name = name?;
    Some(
        div()
            .debug_selector(|| "tabs-workspace".to_owned())
            .min_w_0()
            .truncate()
            .text_size(theme::fs_12())
            .text_color(theme::text_subtle())
            .child(name),
    )
}

/// The tab list's name for screen readers: "Tabs", then the name of the saved workspace shown.
pub(super) fn tabs_label_of(name: Option<String>) -> String {
    let tabs = t!("sidebar.tabs");
    match name {
        Some(name) => crate::a11y::item_label(&tabs, &[name]),
        None => tabs.into_owned(),
    }
}

/// What the panel asks the window to do.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PanelEvent {
    Open(String),
    /// The open tabs were saved under this name (the panel closes).
    Saved(String),
    /// A saved workspace now holds the open tabs instead of these (the panel closes): the window
    /// offers to undo it (#445).
    Updated(SavedWorkspace),
    /// A saved workspace was renamed (the panel stays open).
    Renamed {
        from: String,
        to: String,
    },
    /// The workspace that was at `ix` in the list was deleted (the panel closes): the window
    /// offers to undo it.
    Deleted {
        ix: usize,
        saved: SavedWorkspace,
    },
    Closed,
}

/// The Workspaces panel: a name field to save the open tabs, then the saved workspaces, each
/// opened with a click and updated with the open tabs, renamed or deleted from its row. It saves
/// and edits the list itself; only opening one, and Undo after updating or deleting one, go back
/// to the window.
pub(crate) struct WorkspacesPanel {
    /// The open panes when the panel opened (it is modal, so they can't change meanwhile).
    session: crate::settings::Session,
    name: Entity<TextInput>,
    /// The dialog's own focus, which keeps Tab inside it (#795).
    focus: gpui::FocusHandle,
    error: Option<SharedString>,
    /// Row being renamed: its current name and the input.
    renaming: Option<(String, Entity<TextInput>, Subscription)>,
    rename_error: Option<SharedString>,
    /// Closed without a choice, and fading out until the window drops it.
    leaving: bool,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<PanelEvent> for WorkspacesPanel {}

impl WorkspacesPanel {
    /// `base`: the name offered for the open tabs, made free of the saved ones' names.
    fn new(session: crate::settings::Session, base: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let name =
            cx.new(|cx| TextInput::new(t!("workspaces.name_hint").into_owned(), cx).key_stop());
        // A free name ready to keep or type over.
        let suggested = WorkspaceStore::global(cx)
            .read(cx)
            .workspaces()
            .free_name(&clean_name(base));
        name.update(cx, |input, cx| {
            input.set_text(suggested, cx);
            input.select_all_text(cx);
        });
        let focus = name.read(cx).focus_handle(cx);
        window.focus(&focus, cx);
        let events = cx.subscribe_in(&name, window, |this, _, event, window, cx| match event {
            InputEvent::Confirm => this.save(window, cx),
            InputEvent::Cancel => this.close(cx),
            InputEvent::Changed => {
                this.error = None;
                cx.notify();
            }
        });
        let mut subscriptions = crate::redraw::follow(crate::redraw::Stores::WORKSPACES, cx);
        subscriptions.push(events);
        Self {
            session,
            name,
            focus: cx.focus_handle(),
            error: None,
            renaming: None,
            rename_error: None,
            leaving: false,
            _subscriptions: subscriptions,
        }
    }

    /// Saves the open tabs under the typed name (replacing a workspace of that name).
    /// Closes the panel without a choice (Esc, a press outside): it fades out.
    fn close(&mut self, cx: &mut Context<Self>) {
        if !std::mem::replace(&mut self.leaving, true) {
            cx.emit(PanelEvent::Closed);
        }
    }

    /// The panel's one "go" button and Enter in the name box: while a row is being renamed they
    /// finish that rename, not save the open tabs under the name box's text (#2051).
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.renaming.is_some() {
            self.finish_rename(window, cx);
            return;
        }
        self.save_tabs(cx);
    }

    fn save_tabs(&mut self, cx: &mut Context<Self>) {
        let name = self.name.read(cx).committed_text();
        let session = self.session.clone();
        let result = WorkspaceStore::global(cx).update(cx, |store, cx| {
            store.update(|w| {
                w.save(
                    &name,
                    session.panes.clone(),
                    session.focused_pane,
                    session.ratio,
                    session.synced,
                )
            }, cx)
        });
        match result {
            Ok(name) => cx.emit(PanelEvent::Saved(name)),
            Err(problem) => {
                self.error = Some(problem.to_string().into());
                cx.notify();
            }
        }
    }

    fn start_rename(&mut self, name: String, window: &mut Window, cx: &mut Context<Self>) {
        let input = cx.new(|cx| TextInput::new(String::new(), cx).key_stop());
        input.update(cx, |input, cx| {
            input.set_text(name.clone(), cx);
            input.select_all_text(cx);
        });
        let focus = input.read(cx).focus_handle(cx);
        window.focus(&focus, cx);
        let events = cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
            InputEvent::Confirm => this.finish_rename(window, cx),
            InputEvent::Cancel => this.cancel_rename(window, cx),
            InputEvent::Changed => {
                this.rename_error = None;
                cx.notify();
            }
        });
        self.renaming = Some((name, input, events));
        self.rename_error = None;
        cx.notify();
    }

    fn finish_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((from, input, _)) = self.renaming.as_ref() else {
            return;
        };
        let (from, to) = (from.clone(), input.read(cx).committed_text());
        let result = WorkspaceStore::global(cx)
            .update(cx, |store, cx| store.update(|w| w.rename(&from, &to), cx));
        match result {
            Ok(to) => {
                cx.emit(PanelEvent::Renamed { from, to });
                self.cancel_rename(window, cx);
            }
            Err(problem) => {
                self.rename_error = Some(problem.to_string().into());
                cx.notify();
            }
        }
    }

    fn cancel_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.renaming = None;
        self.rename_error = None;
        let focus = self.name.read(cx).focus_handle(cx);
        window.focus(&focus, cx);
        cx.notify();
    }

    /// Puts the open tabs in the workspace `name` in place of the tabs it had, keeping its name
    /// and its place in the list (#445). Only when asked: a workspace is a starting point that
    /// stays as saved. Undo is offered on the toast, as for deleting.
    fn update_with_tabs(&mut self, name: &str, cx: &mut Context<Self>) {
        let session = self.session.clone();
        let before = WorkspaceStore::global(cx).update(cx, |store, cx| {
            let before = store.workspaces().get(name).cloned()?;
            store
                .update(|w| {
                    w.save(
                        &before.name,
                        session.panes.clone(),
                        session.focused_pane,
                        session.ratio,
                        session.synced,
                    )
                }, cx)
                .ok()?;
            Some(before)
        });
        if let Some(before) = before {
            cx.emit(PanelEvent::Updated(before));
        }
    }

    /// Deletes the workspace `name`. Undo is offered on the toast, not asked first: it can be
    /// put back as it was.
    fn delete(name: &str, cx: &mut Context<Self>) {
        let taken =
            WorkspaceStore::global(cx).update(cx, |store, cx| store.update(|w| w.take(name), cx));
        if let Some((ix, saved)) = taken {
            cx.emit(PanelEvent::Deleted { ix, saved });
        }
    }

    fn render_row(
        &self,
        ix: usize,
        saved: &SavedWorkspace,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let renaming = self
            .renaming
            .as_ref()
            .filter(|(name, _, _)| *name == saved.name)
            .map(|(_, input, _)| input.clone());
        if let Some(input) = renaming {
            return div()
                .flex()
                .flex_col()
                .gap(theme::s_4())
                .child(field(&input, window, cx))
                .children(self.rename_error.clone().map(crate::components::error_line))
                .into_any_element();
        }
        let group = SharedString::from(format!("ws-row-{ix}"));
        let open = saved.name.clone();
        let update = saved.name.clone();
        let rename = saved.name.clone();
        let delete = saved.name.clone();
        let groups = saved.pane_groups();
        let tabs: usize = groups[0].len();
        let panes: usize = groups.iter().map(Vec::len).sum();
        let detail = if !groups[1].is_empty() {
            tn!("workspaces.tabs_split", tabs, panes = panes).into_owned()
        } else {
            tn!("workspaces.tabs", panes).into_owned()
        };
        let spoken = (saved.name.clone(), detail.clone());
        div()
            .id(("ws-row", ix))
            .debug_selector(move || format!("ws-row-{ix}"))
            .a11y_lazy(gpui::Role::ListItem, move || {
                crate::a11y::item_label(&spoken.0, &[&spoken.1])
            })
            .group(group.clone())
            .h(theme::h_row())
            .px(theme::s_8())
            .flex()
            .items_center()
            .gap(theme::s_8())
            .rounded(theme::r_8())
            .cursor_pointer()
            .hover(|s| s.bg(theme::wash()))
            .child(
                svg()
                    .path(Icon::Workspaces.path())
                    .size(theme::icon())
                    .flex_none()
                    .text_color(theme::text_muted()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(saved.name.clone()),
            )
            .child(
                div()
                    .flex_none()
                    .text_size(theme::fs_12())
                    .text_color(theme::text_subtle())
                    .child(detail),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .gap(theme::s_2())
                    .invisible()
                    .group_hover(group, gpui::Styled::visible)
                    .child(
                        row_button(("ws-update", ix), Icon::Refresh, t!("workspaces.update"))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                cx.stop_propagation();
                                this.update_with_tabs(&update, cx);
                            })),
                    )
                    .child(
                        row_button(("ws-rename", ix), Icon::Rename, t!("workspaces.rename"))
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                cx.stop_propagation();
                                this.start_rename(rename.clone(), window, cx);
                            })),
                    )
                    .child(
                        row_button(("ws-delete", ix), Icon::Trash, t!("workspaces.delete"))
                            .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                                cx.stop_propagation();
                                Self::delete(&delete, cx);
                            })),
                    ),
            )
            .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                cx.emit(PanelEvent::Open(open.clone()));
            }))
            .into_any_element()
    }
}

/// A text field in the panel, growing with its row.
fn field(input: &Entity<TextInput>, window: &Window, cx: &App) -> impl IntoElement {
    crate::components::field(input, window, cx)
        .flex_1()
        .min_w_0()
}

/// A saved workspace's update, rename and delete buttons: 24 px icon buttons with their tooltip.
fn row_button(
    id: impl Into<gpui::ElementId>,
    icon: Icon,
    tip: impl std::fmt::Display,
) -> crate::components::IconButton {
    let tip = tip.to_string();
    crate::components::IconButton::new(id, icon, tip.clone())
        .size(crate::components::IconButtonSize::Compact)
        .icon_color(theme::text_subtle())
        .tooltip(crate::workspace::tooltip(tip))
}

impl Render for WorkspacesPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::redraw::drawing(cx.entity_id());
        let list: Vec<SavedWorkspace> = WorkspaceStore::global(cx)
            .read(cx)
            .workspaces()
            .list()
            .to_vec();
        let typed = clean_name(self.name.read(cx).text());
        let replaces = list
            .iter()
            .any(|w| w.name.to_lowercase() == typed.to_lowercase());
        let rows: Vec<gpui::AnyElement> = list
            .iter()
            .enumerate()
            .map(|(ix, saved)| self.render_row(ix, saved, window, cx))
            .collect();
        let empty = rows.is_empty();
        crate::components::Dialog::new("workspaces-panel", t!("workspaces.title").into_owned())
            .width(crate::components::DialogWidth::Form)
            .message(t!("workspaces.intro").into_owned())
            .leaving(self.leaving.then(|| "workspaces-leave".into()))
            .focus_scope(&self.focus)
            .on_dismiss(cx.listener(|this, _: &gpui::MouseDownEvent, _, cx| this.close(cx)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(theme::s_8())
                    .child(field(&self.name, window, cx))
                    .child(
                        // Beside the name box, at its height.
                        crate::components::Button::new(
                            "workspaces-save",
                            if self.renaming.is_some() {
                                t!("workspaces.rename").into_owned()
                            } else if replaces {
                                t!("workspaces.replace").into_owned()
                            } else {
                                t!("workspaces.save").into_owned()
                            },
                        )
                        .variant(crate::components::ButtonVariant::Primary)
                        .size(crate::components::ButtonSize::Regular)
                        .key_stop()
                        .on_click(
                            cx.listener(|this, _: &ClickEvent, window, cx| this.save(window, cx)),
                        ),
                    ),
            )
            // Read out as it appears: a screen reader hears why the name was refused.
            .children(self.error.clone().map(|error| {
                div()
                    .id("workspaces-error")
                    .a11y_live(gpui::Role::Alert, error.clone())
                    .child(crate::components::error_line(error))
            }))
            .child(
                theme::type_panel_label(div().pt(theme::s_4()))
                    .child(t!("workspaces.saved").into_owned()),
            )
            .child(
                div()
                    .id("workspaces-list")
                    .max_h(crate::theme::scaled_px(320.))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(theme::s_2())
                    .when(empty, |d| {
                        d.child(
                            div()
                                .h(theme::h_row())
                                .px(theme::s_8())
                                .flex()
                                .items_center()
                                .text_color(theme::text_subtle())
                                .child(t!("workspaces.none").into_owned()),
                        )
                    })
                    .children(rows),
            )
    }
}

impl Focusable for WorkspacesPanel {
    fn focus_handle(&self, cx: &App) -> gpui::FocusHandle {
        self.name.read(cx).focus_handle(cx)
    }
}
