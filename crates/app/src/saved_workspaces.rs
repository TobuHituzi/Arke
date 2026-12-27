// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Saved workspaces: a named set of tabs (with their split panes and folders) to come back to,
//! like "Work" or "Photos". Opening one replaces the open tabs. A window's pinned tabs belong to
//! its workspace, like the others; what should be there in every workspace is a favorite.
//!
//! A workspace may keep up with the window that shows it (`auto`, on for those saved since 0.15),
//! or stay as it was saved until it is updated. Tabs in no workspace are kept too when a window
//! leaves them for one ([`Workspaces::unsaved`]).
//!
//! Stored in its own file, `%APPDATA%\Arke\workspaces.json`, next to `settings.json` (like
//! `folder_views.json`): the entries are this computer's paths, so they stay out of settings
//! export and import, and a damaged file only loses the saved workspaces. The file is read and
//! written on background threads only (`json_store.rs`): soon after a change the user made, and
//! what a workspace picked up by itself with the last session ([`WorkspaceStore::follow`]).

use std::path::PathBuf;
use std::time::Duration;

use arke_core::tags::TagColor;
use gpui::{AnyElement, App, AppContext, Context, Entity, Global, Pixels, Subscription};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};

use crate::json_store::{self, JsonFile, JsonStore, Parsed};
use crate::settings::{
    Session, SessionPaneGroup, SessionSearch, SessionSplit, SessionTab, SessionTabV2,
    SettingsStore, is_half, is_zero, legacy_group_actives, migrated_groups,
};
use crate::workspace_icon::{self, WorkspaceIcon};

/// A burst of changes (renaming twice, deleting a few) becomes one write.
const SAVE_DELAY: Duration = Duration::from_millis(300);
/// Written into the file so a later format can tell old files apart. V1 entries are a tab with
/// one or two folders and pinned tabs that stayed open in every workspace. Two different v2s
/// followed: the fork's (two panes, each with its tabs) and upstream 0.15's (tabs with two
/// sides, pinned tabs belonging to their workspace, `auto`/icon/color). V3 is both: the fork's
/// pane form with upstream's fields; either v2 (and v1) is migrated on load
/// ([`SavedWorkspace::normalize`], [`Workspaces::add_pinned`]).
const FILE_VERSION: u32 = 3;
/// Longest name kept; the list is a menu, not a document.
pub(crate) const NAME_MAX: usize = 60;

/// One saved workspace: two panes, each with its tabs. A pre-v3 entry's `tabs`/`active`/`split`
/// are read only to migrate; once loaded they are cleared and `panes` holds everything.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct SavedWorkspace {
    pub(crate) name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) panes: Vec<SessionPaneGroup>,
    /// Which pane was focused when it was saved (0 left, 1 right).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(crate) focused_pane: usize,
    #[serde(default = "half_ws", skip_serializing_if = "is_half")]
    pub(crate) ratio: f32,
    /// Synchronized browsing was on when it was saved.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) synced: bool,
    /// Pre-v2 only, cleared on load.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) tabs: Vec<SessionTab>,
    /// Pre-v2 only: the active tab when it was saved.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(crate) active: usize,
    /// Tabs on top: the window's two sides, when it had them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) split: Option<SessionSplit>,
    /// It takes the tabs of the window that shows it as they change (#1064). Off for those saved
    /// before 0.15, which people open to get back to where they started.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) auto: bool,
    /// Shown instead of the first letter of its name.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "known"
    )]
    pub(crate) icon: Option<WorkspaceIcon>,
    /// The color of its letter, dot or glyph. `None` in those saved before they had one: it goes
    /// by the name ([`Self::color`]).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "known"
    )]
    color: Option<TagColor>,
}

/// An icon or a color a later version knows and this one doesn't is none, not a workspace lost.
fn known<'de, D: Deserializer<'de>, T: DeserializeOwned>(from: D) -> Result<Option<T>, D::Error> {
    let value = serde_json::Value::deserialize(from)?;
    Ok(serde_json::from_value(value).ok())
}

impl SavedWorkspace {
    /// Its color.
    pub(crate) fn color(&self) -> TagColor {
        self.color
            .unwrap_or_else(|| workspace_icon::color_of_name(&self.name))
    }

    /// Gives it an icon and a color.
    pub(crate) fn set_look(&mut self, (icon, color): (Option<WorkspaceIcon>, TagColor)) {
        self.icon = icon;
        self.color = Some(color);
    }

    /// Its icon, `size` wide.
    pub(crate) fn draw(&self, size: Pixels) -> AnyElement {
        workspace_icon::draw(&self.name, self.icon.as_ref(), self.color(), size)
    }

    /// Its tabs as a window restores them, shown as this workspace: the two pane groups, with
    /// every tab marked as coming from it.
    pub(crate) fn session(&self) -> Session {
        let groups = self.pane_groups();
        let actives = self.group_actives();
        Session {
            panes: (0..2)
                .map(|side| SessionPaneGroup {
                    active: actives[side],
                    tabs: groups[side].clone(),
                    other: self
                        .panes
                        .get(side)
                        .map_or_else(serde_json::Map::new, |g| g.other.clone()),
                })
                .collect(),
            focused_pane: self.migrated_focused(),
            ratio: self.migrated_ratio(),
            synced: self.migrated_synced(),
            workspace: Some(crate::settings::SessionWorkspace {
                name: self.name.clone(),
                panes: (0..2).map(|side| (0..groups[side].len()).collect()).collect(),
                tabs: Vec::new(),
                other: serde_json::Map::new(),
            }),
            // The two panes are the split; the upstream tabs-on-top form is never written.
            split: None,
            ..Session::default()
        }
    }

    /// How many tabs it holds, both panes together.
    pub(crate) fn tab_count(&self) -> usize {
        let groups = self.pane_groups();
        groups[0].len() + groups[1].len()
    }

    /// Whether pane `side` has `tab`'s folder (and page) in a pinned tab.
    pub(crate) fn has_pinned(&self, side: usize, tab: &SessionTabV2) -> bool {
        self.pane_groups()[side]
            .iter()
            .any(|t| t.pinned && same_tab(t, tab))
    }

    /// Takes the tabs of a window. Returns whether that changed anything.
    fn take_tabs(&mut self, session: &Session) -> bool {
        let panes = session_panes(session);
        let (focused, ratio, synced) = (
            session_focused(session),
            session_ratio(session),
            session_synced(session),
        );
        if self.panes == panes
            && self.focused_pane == focused
            && self.ratio == ratio
            && self.synced == synced
            && self.tabs.is_empty()
            && self.split.is_none()
        {
            return false;
        }
        self.panes = panes;
        self.focused_pane = focused;
        self.ratio = ratio;
        self.synced = synced;
        self.tabs = Vec::new();
        self.active = 0;
        self.split = None;
        true
    }
}

/// Whether two saved tabs show the same: Home or the same page, over the same folder however
/// it is spelled (upstream's `SessionTab::shows_same`, for this model's one-folder tabs).
fn same_tab(a: &SessionTabV2, b: &SessionTabV2) -> bool {
    (a.home, a.page) == (b.home, b.page) && arke_core::path::same(&a.path, &b.path)
}

/// The search a saved tab keeps (#1174), if any. `SessionTabV2` has no field for it yet, so it
/// rides in the tab's unknown keys under `search` — the key a later field of that name would
/// read, so files written now stay readable then. `None` for a tab that wasn't searched, or a
/// search this version can't read (only the search is lost).
pub(crate) fn tab_search(tab: &SessionTabV2) -> Option<SessionSearch> {
    tab.other
        .get("search")
        .and_then(|v| serde_json::from_value(v.clone()).ok())
}

/// Keeps `search` with `tab` (see [`tab_search`]), or takes it away.
pub(crate) fn set_tab_search(tab: &mut SessionTabV2, search: Option<SessionSearch>) {
    match search.and_then(|search| serde_json::to_value(search).ok()) {
        Some(value) => {
            tab.other.insert("search".to_owned(), value);
        }
        None => {
            tab.other.remove("search");
        }
    }
}

/// One folder of a pre-v3 tab as a pane tab: `side` is which of its folders (0 keeps the pin,
/// name, Home and page; a split tab's second folder was the free side).
fn leaf(tab: &SessionTab, side: usize) -> Option<SessionTabV2> {
    let first = side == 0;
    let mut out = SessionTabV2 {
        path: tab.panes.get(side)?.clone(),
        pinned: first && tab.pinned,
        name: first.then(|| tab.name.clone()).flatten().filter(|_| tab.pinned),
        home: first && tab.home,
        page: first.then_some(tab.page).flatten(),
        expanded: tab.expanded.get(side).cloned().unwrap_or_default(),
        other: serde_json::Map::new(),
    };
    set_tab_search(&mut out, tab.searches.get(side).cloned().flatten());
    Some(out)
}

/// A pre-v3 entry's (or session's) tabs as the two pane groups, with each group's active tab,
/// the focused pane, the divider ratio and synchronized browsing. Without `split` it is the
/// fork's migration (first folders left, second folders right); with one (upstream's two
/// sides) a tab goes to its own side, and a split tab's second folder to the other pane.
fn legacy_panes(
    tabs: &[SessionTab],
    active: usize,
    split: Option<&SessionSplit>,
) -> ([Vec<SessionTabV2>; 2], [usize; 2], usize, f32, bool) {
    let Some(split) = split else {
        let mut groups = migrated_groups(tabs);
        // `migrated_groups` drops the searches; put each back on its folder's tab.
        for side in 0..2 {
            let searches: Vec<Option<SessionSearch>> = tabs
                .iter()
                .filter(|t| t.panes.get(side).is_some())
                .map(|t| t.searches.get(side).cloned().flatten())
                .collect();
            for (tab, search) in groups[side].iter_mut().zip(searches) {
                set_tab_search(tab, search);
            }
        }
        let focused = tabs.get(active).map_or(0, |t| t.active_pane.min(1));
        let ratio = tabs.get(active).map_or(0.5, |t| t.ratio);
        let synced = tabs.get(active).is_some_and(|t| t.synced);
        return (groups, legacy_group_actives(tabs, active), focused, ratio, synced);
    };
    let mut groups: [Vec<SessionTabV2>; 2] = [Vec::new(), Vec::new()];
    // Where each tab's own folder landed in its side, for the shown tabs.
    let mut landed: Vec<Option<usize>> = Vec::with_capacity(tabs.len());
    for (ix, tab) in tabs.iter().enumerate() {
        let side = usize::from(ix >= split.right_from);
        match leaf(tab, 0) {
            Some(first) => {
                landed.push(Some(groups[side].len()));
                groups[side].push(first);
            }
            None => landed.push(None),
        }
        if let Some(second) = leaf(tab, 1) {
            groups[1 - side].push(second);
        }
    }
    let actives = [0, 1].map(|side| {
        split
            .shown
            .get(side)
            .and_then(|&ix| landed.get(ix).copied().flatten())
            .unwrap_or(0)
            .min(groups[side].len().saturating_sub(1))
    });
    let focused = usize::from(active >= split.right_from);
    (groups, actives, focused, split.ratio, split.synced)
}

/// A session's two pane groups as they are saved: its own when it is in the pane form, migrated
/// when it is a pre-v3 one (tabs, with or without two sides).
pub(crate) fn session_panes(session: &Session) -> Vec<SessionPaneGroup> {
    if session.is_v2() {
        let mut panes = session.panes.clone();
        panes.resize_with(2, SessionPaneGroup::default);
        panes.truncate(2);
        return panes;
    }
    let (groups, actives, ..) = legacy_panes(&session.tabs, session.active, session.split.as_ref());
    (0..2)
        .map(|side| SessionPaneGroup {
            tabs: groups[side].clone(),
            active: actives[side],
            other: serde_json::Map::new(),
        })
        .collect()
}

/// The focused pane of a session in either form. `Session::migrated_focused` knows only the
/// fork's pre-v2 form; an upstream session with two sides focuses the active tab's side.
pub(crate) fn session_focused(session: &Session) -> usize {
    if session.is_v2() {
        session.migrated_focused()
    } else {
        legacy_panes(&session.tabs, session.active, session.split.as_ref()).2
    }
}

/// The divider ratio of a session in either form (see [`session_focused`]).
pub(crate) fn session_ratio(session: &Session) -> f32 {
    if session.is_v2() {
        session.migrated_ratio()
    } else {
        legacy_panes(&session.tabs, session.active, session.split.as_ref()).3
    }
}

/// Synchronized browsing of a session in either form (see [`session_focused`]).
pub(crate) fn session_synced(session: &Session) -> bool {
    if session.is_v2() {
        session.migrated_synced()
    } else {
        legacy_panes(&session.tabs, session.active, session.split.as_ref()).4
    }
}

/// Which tab of each pane was active in a session in either form (see [`session_focused`]).
pub(crate) fn session_actives(session: &Session) -> [usize; 2] {
    let panes = session_panes(session);
    [0, 1].map(|side| {
        panes
            .get(side)
            .map_or(0, |g| g.active.min(g.tabs.len().saturating_sub(1)))
    })
}

/// `shown`'s tab indices per pane of `session`, in either form: the pane form's own, the
/// fork's pre-v2 migration, or an upstream two-sided session's tabs in their sides (a split
/// tab's second folder in the other pane too).
pub(crate) fn session_workspace_indices(
    session: &Session,
    shown: &crate::settings::SessionWorkspace,
) -> [Vec<usize>; 2] {
    let Some(split) = session.split.as_ref().filter(|_| !session.is_v2()) else {
        return session.migrated_workspace_indices(shown);
    };
    // Where each tab's folders land in the pane groups (`legacy_panes`' order).
    let mut next = [0usize; 2];
    let mut landed: Vec<[Option<usize>; 2]> = Vec::with_capacity(session.tabs.len());
    for (ix, tab) in session.tabs.iter().enumerate() {
        let side = usize::from(ix >= split.right_from);
        let mut at = [None, None];
        if !tab.panes.is_empty() {
            at[side] = Some(next[side]);
            next[side] += 1;
        }
        if tab.panes.len() > 1 {
            at[1 - side] = Some(next[1 - side]);
            next[1 - side] += 1;
        }
        landed.push(at);
    }
    let mut out: [Vec<usize>; 2] = [Vec::new(), Vec::new()];
    for &legacy in &shown.tabs {
        if let Some(at) = landed.get(legacy) {
            for side in 0..2 {
                out[side].extend(at[side]);
            }
        }
    }
    out
}

/// `session` in the pane form, shown as no workspace: how the kept unsaved tabs are stored,
/// whatever form they were handed over in.
fn normalized_session(session: &Session) -> Session {
    Session {
        panes: session_panes(session),
        focused_pane: session_focused(session),
        ratio: session_ratio(session),
        orientation: session.migrated_orientation(),
        synced: session_synced(session),
        workspace: None,
        split: None,
        ..Session::default()
    }
}

/// Whether a session holds any tab at all, in either form.
fn session_has_tabs(session: &Session) -> bool {
    session.panes.iter().any(|g| !g.tabs.is_empty()) || !session.tabs.is_empty()
}

const fn half_ws() -> f32 {
    0.5
}

impl SavedWorkspace {
    /// The two pane groups, migrated from the pre-v3 form when an entry hasn't been
    /// normalized yet (a freshly parsed one is, in `parse`).
    pub(crate) fn pane_groups(&self) -> [Vec<SessionTabV2>; 2] {
        if !self.panes.is_empty() {
            let mut groups: [Vec<SessionTabV2>; 2] = [Vec::new(), Vec::new()];
            for (side, group) in self.panes.iter().take(2).map(|g| &g.tabs).enumerate() {
                groups[side] = group.clone();
            }
            groups
        } else {
            legacy_panes(&self.tabs, self.active, self.split.as_ref()).0
        }
    }

    /// Which tab of each group was active when saved.
    pub(crate) fn group_actives(&self) -> [usize; 2] {
        if !self.panes.is_empty() {
            let pick = |side: usize| {
                self.panes
                    .get(side)
                    .map_or(0, |g| g.active.min(g.tabs.len().saturating_sub(1)))
            };
            [pick(0), pick(1)]
        } else {
            legacy_panes(&self.tabs, self.active, self.split.as_ref()).1
        }
    }

    /// The focused pane, migrated from the old active tab's side.
    pub(crate) fn migrated_focused(&self) -> usize {
        if !self.panes.is_empty() {
            self.focused_pane.min(1)
        } else {
            legacy_panes(&self.tabs, self.active, self.split.as_ref()).2
        }
    }

    /// The divider ratio, migrated from the old active tab (or the two sides).
    pub(crate) fn migrated_ratio(&self) -> f32 {
        if !self.panes.is_empty() {
            self.ratio
        } else {
            legacy_panes(&self.tabs, self.active, self.split.as_ref()).3
        }
    }

    /// Synchronized browsing, migrated from the old active tab (or the two sides).
    pub(crate) fn migrated_synced(&self) -> bool {
        if !self.panes.is_empty() {
            self.synced
        } else {
            legacy_panes(&self.tabs, self.active, self.split.as_ref()).4
        }
    }

    /// Turns a pre-v3 entry into the pane form in place (called on load). The pane form wins
    /// when an entry somehow holds both.
    fn normalize(&mut self) {
        if self.panes.is_empty() {
            let (groups, actives, focused, ratio, synced) =
                legacy_panes(&self.tabs, self.active, self.split.as_ref());
            self.focused_pane = focused;
            self.ratio = ratio;
            self.synced = synced;
            self.panes = (0..2)
                .map(|side| SessionPaneGroup {
                    tabs: groups[side].clone(),
                    active: actives[side],
                    other: serde_json::Map::new(),
                })
                .collect();
        }
        self.tabs = Vec::new();
        self.active = 0;
        self.split = None;
    }
}

/// Why a name can't be used. Display is the localized message shown under the name field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum NameProblem {
    #[error("{}", rust_i18n::t!("workspaces.name_empty"))]
    Empty,
    #[error("{}", rust_i18n::t!("workspaces.name_taken"))]
    Taken,
}

/// The name as it will be stored: trimmed, inner runs of whitespace kept, capped at [`NAME_MAX`].
pub(crate) fn clean_name(name: &str) -> String {
    name.trim()
        .chars()
        .take(NAME_MAX)
        .collect::<String>()
        .trim_end()
        .to_owned()
}

pub(crate) fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// The saved workspaces in the order they were first saved, without GPUI or files.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Workspaces {
    list: Vec<SavedWorkspace>,
    /// The tabs a window was on, in no workspace, when it went to one: kept without asking, so
    /// switching never loses any.
    unsaved: Option<Session>,
}

impl Workspaces {
    pub(crate) fn list(&self) -> &[SavedWorkspace] {
        &self.list
    }

    /// The tabs kept that are in no workspace.
    pub(crate) const fn unsaved(&self) -> Option<&Session> {
        self.unsaved.as_ref()
    }

    /// Keeps the tabs of a window that goes to a workspace from none. Those another window left
    /// stay: the new ones go after them in their pane, but for the folders already there.
    pub(crate) fn keep_unsaved(&mut self, session: &Session) {
        let session = normalized_session(session);
        if !session_has_tabs(&session) {
            return;
        }
        let Some(kept) = self.unsaved.as_mut() else {
            self.unsaved = Some(session);
            return;
        };
        *kept = normalized_session(kept);
        for side in 0..2 {
            for tab in &session.panes[side].tabs {
                let there = |t: &SessionTabV2| {
                    same_tab(t, tab)
                        && (tab_search(tab).is_none() || tab_search(t) == tab_search(tab))
                };
                if !kept.panes[side].tabs.iter().any(there) {
                    kept.panes[side].tabs.push(tab.clone());
                }
            }
        }
    }

    /// Takes the kept tabs out: a window opens them, or they are deleted.
    pub(crate) const fn take_unsaved(&mut self) -> Option<Session> {
        self.unsaved.take()
    }

    /// Puts the kept tabs back after they were deleted (Undo), with any kept since.
    pub(crate) fn put_back_unsaved(&mut self, session: Session) {
        let since = self.unsaved.replace(session);
        if let Some(since) = since {
            self.keep_unsaved(&since);
        }
    }

    /// The window showing the workspace `name` has these tabs now: kept in it when it keeps up
    /// with its window. Returns whether it changed.
    pub(crate) fn follow(&mut self, name: &str, session: &Session) -> bool {
        session_has_tabs(session)
            && (self.list.iter_mut())
                .find(|w| w.auto && same_name(&w.name, name))
                .is_some_and(|w| w.take_tabs(session))
    }

    /// Changes the workspace called `name`, for its icon and whether it keeps up.
    pub(crate) fn change(&mut self, name: &str, f: impl FnOnce(&mut SavedWorkspace)) {
        if let Some(w) = self.list.iter_mut().find(|w| same_name(&w.name, name)) {
            f(w);
        }
    }

    /// The tabs pinned when Arke still kept them open in every workspace go into each one, in
    /// front of their pane, so no workspace is without them now that they belong to one. Once,
    /// on reading an older file.
    fn add_pinned(&mut self, pinned: &Session) {
        let groups = session_panes(pinned);
        for saved in &mut self.list {
            saved.normalize();
            for side in 0..2 {
                let missing: Vec<SessionTabV2> = groups[side]
                    .tabs
                    .iter()
                    .filter(|tab| tab.pinned && !saved.has_pinned(side, tab))
                    .cloned()
                    .collect();
                let by = missing.len();
                if by > 0 {
                    saved.panes[side].tabs.splice(0..0, missing);
                    saved.panes[side].active += by;
                }
            }
        }
    }


    fn add_read(&mut self, read: Self) {
        let new = std::mem::replace(self, read);
        for saved in new.list {
            match (self.list.iter_mut()).find(|w| same_name(&w.name, &saved.name)) {
                Some(old) => *old = saved,
                None => self.list.push(saved),
            }
        }
        if let Some(unsaved) = new.unsaved {
            self.keep_unsaved(&unsaved);
        }
    }

    fn to_file(&self) -> StoredFile {
        StoredFile {
            version: FILE_VERSION,
            workspaces: self.list.clone(),
            unsaved: self.unsaved.clone(),
        }
    }

    /// The workspace called `name` (any case).
    pub(crate) fn get(&self, name: &str) -> Option<&SavedWorkspace> {
        self.list.iter().find(|w| same_name(&w.name, name))
    }

    /// The color a new workspace takes: one no other has, while there is one. Those with a picture
    /// don't show theirs. The first ones are far apart, as most people have a few.
    pub(crate) fn free_color(&self) -> TagColor {
        const ORDER: [TagColor; TagColor::SET.len()] = [
            TagColor::Blue,
            TagColor::Orange,
            TagColor::Purple,
            TagColor::Teal,
            TagColor::Green,
            TagColor::Red,
            TagColor::Yellow,
            TagColor::Gray,
        ];
        let shown = |color: TagColor| {
            (self.list.iter())
                .filter(|w| !matches!(w.icon, Some(WorkspaceIcon::Picture(_))))
                .filter(|w| w.color() == color)
                .count()
        };
        ORDER
            .into_iter()
            .min_by_key(|color| shown(*color))
            .unwrap_or_default()
    }

    /// Saves the two panes under `name`. An existing workspace of that name (any case) is
    /// replaced in place, keeping its spot in the list, its icon and color and whether it keeps
    /// up with its window; a new one does.
    pub(crate) fn save(
        &mut self,
        name: &str,
        panes: Vec<SessionPaneGroup>,
        focused_pane: usize,
        ratio: f32,
        synced: bool,
    ) -> Result<String, NameProblem> {
        let name = clean_name(name);
        if name.is_empty() {
            return Err(NameProblem::Empty);
        }
        let mut panes = panes;
        for group in &mut panes {
            group.active = group.active.min(group.tabs.len().saturating_sub(1));
        }
        let saved = SavedWorkspace {
            name: name.clone(),
            panes,
            focused_pane: focused_pane.min(1),
            ratio,
            synced,
            tabs: Vec::new(),
            active: 0,
            split: None,
            auto: true,
            icon: None,
            color: Some(self.free_color()),
        };
        match self.list.iter_mut().find(|w| same_name(&w.name, &name)) {
            Some(old) => {
                *old = SavedWorkspace {
                    auto: old.auto,
                    color: Some(old.color()),
                    icon: old.icon.take(),
                    ..saved
                }
            }
            None => self.list.push(saved),
        }
        Ok(name)
    }

    /// [`Self::save`] of a window's `session`, its two panes with it.
    pub(crate) fn save_window(
        &mut self,
        name: &str,
        session: &Session,
    ) -> Result<String, NameProblem> {
        self.save(
            name,
            session_panes(session),
            session_focused(session),
            session_ratio(session),
            session_synced(session),
        )
    }

    /// Renames `from` to `to`, whose color stays. Changing only the case of a name is allowed.
    pub(crate) fn rename(&mut self, from: &str, to: &str) -> Result<String, NameProblem> {
        let to = clean_name(to);
        if to.is_empty() {
            return Err(NameProblem::Empty);
        }
        if self
            .list
            .iter()
            .any(|w| same_name(&w.name, &to) && !same_name(&w.name, from))
        {
            return Err(NameProblem::Taken);
        }
        if let Some(w) = self.list.iter_mut().find(|w| same_name(&w.name, from)) {
            w.color = Some(w.color());
            w.name.clone_from(&to);
        }
        Ok(to)
    }

    /// Takes the workspace called `name` (any case) out of the list: where it was and what it
    /// held, so Undo can put it back ([`Self::restore`]).
    pub(crate) fn take(&mut self, name: &str) -> Option<(usize, SavedWorkspace)> {
        let ix = self.list.iter().position(|w| same_name(&w.name, name))?;
        Some((ix, self.list.remove(ix)))
    }

    /// Puts back a workspace [`Self::take`] took out, at `ix` (the end if the list got shorter).
    /// Not when one of its name was saved meanwhile: that one is newer and stays. Returns whether
    /// it went back.
    pub(crate) fn restore(&mut self, ix: usize, saved: SavedWorkspace) -> bool {
        if self.get(&saved.name).is_some() {
            return false;
        }
        let ix = ix.min(self.list.len());
        self.list.insert(ix, saved);
        true
    }

    /// Puts back what a workspace held before it was updated (#445), in its place. Not when no
    /// workspace has its name any more (deleted or renamed meanwhile): that change is newer.
    /// Returns whether it went back.
    pub(crate) fn put_back(&mut self, saved: SavedWorkspace) -> bool {
        match self
            .list
            .iter_mut()
            .find(|w| same_name(&w.name, &saved.name))
        {
            Some(old) => {
                *old = saved;
                true
            }
            None => false,
        }
    }

    /// A name for a new workspace that isn't taken: `base`, then `base (2)`, `base (3)`, ...
    pub(crate) fn free_name(&self, base: &str) -> String {
        arke_core::path::unique_name(base, |n| self.get(n).is_some())
    }
}

/// The file as written.
#[derive(Serialize)]
pub(crate) struct StoredFile {
    version: u32,
    workspaces: Vec<SavedWorkspace>,
    #[serde(skip_serializing_if = "Option::is_none")]
    unsaved: Option<Session>,
}

/// What the file held.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Read {
    workspaces: Workspaces,
    /// Written before pinned tabs belonged to a workspace: they are to be added to each.
    without_pinned: bool,
}

/// `%APPDATA%\Arke\workspaces.json`, next to the settings (string work only).
pub(crate) fn default_path() -> Option<PathBuf> {
    crate::paths::roaming_file("workspaces.json")
}

/// The app-wide list. Windows read it to draw the workspaces' icons; it saves itself.
pub(crate) struct WorkspaceStore {
    workspaces: Workspaces,
    file: JsonFile<StoredFile>,
    /// Until the settings are read, which say what was pinned ([`Workspaces::add_pinned`]).
    waiting: Option<Subscription>,
}

struct GlobalWorkspaces(Entity<WorkspaceStore>);

impl Global for GlobalWorkspaces {}

impl JsonStore for WorkspaceStore {
    const NAME: &'static str = "workspaces";
    const SAVE_DELAY: Option<Duration> = Some(SAVE_DELAY);
    type Read = Read;
    type Written = StoredFile;

    /// Entries that can't be read (a mangled hand edit) are skipped one by one, and a name listed
    /// twice keeps its first entry.
    fn parse(mut file: serde_json::Map<String, serde_json::Value>) -> Parsed<Read> {
        let saved: Parsed<Vec<SavedWorkspace>> = json_store::entries(&mut file, "workspaces");
        let mut whole = saved.whole;
        let mut out = Workspaces::default();
        // Which v2 this is (see `FILE_VERSION`): the fork's entries hold panes, upstream's
        // hold tabs. Only the fork's (and v1) still need their pinned tabs added.
        let fork_form = saved.value.iter().any(|w| !w.panes.is_empty());
        for mut saved in saved.value {
            let name = clean_name(&saved.name);
            if name.is_empty() || out.get(&name).is_some() {
                whole = false;
                continue;
            }
            // Drawn from the first frame on, so decoded here.
            if let Some(WorkspaceIcon::Picture(picture)) = &saved.icon {
                picture.decode();
            }
            saved.normalize();
            out.list.push(SavedWorkspace { name, ..saved });
        }
        if let Some(kept) = file.remove("unsaved") {
            match serde_json::from_value::<Session>(kept) {
                Ok(kept) => {
                    out.unsaved = Some(normalized_session(&kept))
                        .filter(|kept| session_has_tabs(kept));
                }
                Err(_) => whole = false,
            }
        }
        let version = file.get("version").and_then(serde_json::Value::as_u64);
        Parsed {
            value: Read {
                without_pinned: version.is_none_or(|v| v < 2 || (v == 2 && fork_form))
                    && !out.list.is_empty(),
                workspaces: out,
            },
            whole,
        }
    }

    fn file(&mut self) -> &mut JsonFile<StoredFile> {
        &mut self.file
    }

    fn to_write(&self) -> StoredFile {
        self.workspaces.to_file()
    }

    /// A file from before pinned tabs belonged to a workspace waits for the settings, which come
    /// with the last session's tabs.
    fn was_read(&mut self, read: Read, cx: &mut Context<Self>) {
        let settings = SettingsStore::global(cx);
        if read.without_pinned && !settings.read(cx).loaded {
            let mut waiting = Some(read);
            self.waiting = Some(cx.observe(&settings, move |store, settings, cx| {
                if settings.read(cx).loaded
                    && let Some(read) = waiting.take()
                {
                    store.was_read(read, cx);
                }
            }));
            return;
        }
        let Read {
            mut workspaces,
            without_pinned,
        } = read;
        if without_pinned {
            let settings = settings.read(cx);
            let pinned = settings
                .state
                .get()
                .last_pinned_tabs(settings.settings.pane_orientation);
            workspaces.add_pinned(&pinned);
        }
        self.workspaces.add_read(workspaces);
        if without_pinned {
            self.file.note_change();
        }
        json_store::loaded(self, cx);
    }
}

impl WorkspaceStore {
    /// Create the app-wide list and read the file in the background. `path` is `None` to keep it
    /// in memory only (tests, benchmarks).
    pub(crate) fn init(path: Option<PathBuf>, cx: &mut App) -> Entity<Self> {
        let store = cx.new(|_| Self {
            workspaces: Workspaces::default(),
            file: JsonFile::default(),
            waiting: None,
        });
        cx.set_global(GlobalWorkspaces(store.clone()));
        json_store::open(&store, path, cx);
        store
    }

    /// Whether the saved workspaces are known yet.
    pub(crate) const fn loaded(&self) -> bool {
        self.file.is_loaded()
    }

    /// Has the next write wait for `first`, which runs on the writing thread.
    pub(crate) fn write_after(&mut self, first: impl FnOnce() + Send + 'static) {
        self.file.before_next_write(first);
    }

    /// The app-wide list; created in memory only if nothing set it up (GPUI tests).
    pub(crate) fn global(cx: &mut App) -> Entity<Self> {
        match cx.try_global::<GlobalWorkspaces>() {
            Some(g) => g.0.clone(),
            None => Self::init(None, cx),
        }
    }

    /// The app-wide list if it was set up, for what can't create it (drawing, building a menu).
    pub(crate) fn try_global(cx: &App) -> Option<Entity<Self>> {
        cx.try_global::<GlobalWorkspaces>().map(|g| g.0.clone())
    }

    pub(crate) const fn workspaces(&self) -> &Workspaces {
        &self.workspaces
    }

    /// Change the list and save soon.
    pub(crate) fn update<R>(
        &mut self,
        f: impl FnOnce(&mut Workspaces) -> R,
        cx: &mut Context<Self>,
    ) -> R {
        let before = self.workspaces.clone();
        let out = f(&mut self.workspaces);
        if self.workspaces != before {
            json_store::changed(self, cx);
            cx.notify();
        }
        out
    }

    /// The window showing the workspace `name` has these tabs now ([`Workspaces::follow`]). Every
    /// folder opened comes here, so nothing is drawn again for it and it is written with the last
    /// session (`session_state::save_soon`), not each time.
    pub(crate) fn follow(&mut self, name: &str, session: &Session) {
        if self.file.is_loaded() && self.workspaces.follow(name, session) {
            self.file.note_change();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn parse(bytes: &[u8], path: &Path) -> Option<Read> {
        json_store::object(bytes, path).map(|file| WorkspaceStore::parse(file).value)
    }

    fn load(path: &Path) -> Option<Read> {
        parse(&std::fs::read(path).ok()?, path)
    }

    fn save(path: &Path, saved: &Workspaces) -> std::io::Result<()> {
        json_store::write(path, &saved.to_file())
    }

    fn tab(path: &str) -> SessionTabV2 {
        SessionTabV2 {
            path: PathBuf::from(path),
            pinned: false,
            name: None,
            home: false,
            page: None,
            expanded: Vec::new(),
            other: serde_json::Map::new(),
        }
    }

    /// Two panes: `left` tabs and `right` tabs, nothing focused specially.
    fn panes(left: &[&str], right: &[&str]) -> Vec<SessionPaneGroup> {
        [left, right]
            .iter()
            .map(|group| SessionPaneGroup {
                tabs: group.iter().map(|p| tab(p)).collect(),
                active: 0,
                other: serde_json::Map::new(),
            })
            .collect()
    }

    fn ws_save(
        w: &mut Workspaces,
        name: &str,
        left: &[&str],
        right: &[&str],
    ) -> Result<String, NameProblem> {
        w.save(name, panes(left, right), 0, 0.5, false)
    }

    fn paths(w: &SavedWorkspace, side: usize) -> Vec<PathBuf> {
        w.pane_groups()[side].iter().map(|t| t.path.clone()).collect()
    }

    /// A window's session with `left`/`right` tabs in its panes.
    fn session(left: &[&str], right: &[&str]) -> Session {
        Session {
            panes: panes(left, right),
            ..Session::default()
        }
    }

    fn pinned(path: &str) -> SessionTabV2 {
        SessionTabV2 {
            pinned: true,
            ..tab(path)
        }
    }

    /// Only a workspace that keeps up with its window takes the window's tabs: one saved now does,
    /// one saved before 0.15 stays as it was (#1064).
    #[test]
    fn only_a_workspace_that_keeps_up_takes_new_tabs() {
        let old = br#"{"version": 1, "workspaces": [
            {"name": "Old", "tabs": [{"panes": ["C:\\a"]}]}
        ]}"#;
        let mut w = parse(old, Path::new("w.json")).unwrap().workspaces;
        ws_save(&mut w, "New", &[r"C:\a"], &[]).unwrap();
        let now = session(&[r"C:\b", r"C:\c"], &[r"D:\d"]);
        assert!(!w.follow("Old", &now));
        assert_eq!(paths(w.get("Old").unwrap(), 0), [PathBuf::from(r"C:\a")]);
        assert!(w.follow("new", &now));
        assert_eq!(w.get("New").unwrap().panes, now.panes);
        assert!(!w.follow("New", &now), "nothing changed");
        assert!(!w.follow("New", &session(&[], &[])), "never emptied");
        // Saved over: it stays as the user set it.
        ws_save(&mut w, "old", &[r"C:\b"], &[]).unwrap();
        assert!(!w.get("Old").unwrap().auto);
    }

    /// The tabs kept from two windows are all there, each folder once, in the pane it was in.
    #[test]
    fn unsaved_tabs_add_up() {
        let mut w = Workspaces::default();
        w.keep_unsaved(&session(&[], &[]));
        assert!(w.unsaved().is_none());
        let mut two = session(&[r"C:\left"], &[r"C:\right"]);
        two.panes[1].active = 0;
        two.focused_pane = 1;
        w.keep_unsaved(&two);
        assert_eq!(w.unsaved(), Some(&two));
        w.keep_unsaved(&session(&[r"C:\right", r"C:\more"], &[r"C:\right"]));
        let kept = w.take_unsaved().unwrap();
        assert_eq!(
            kept.panes[0].tabs.iter().map(|t| &t.path).collect::<Vec<_>>(),
            [&PathBuf::from(r"C:\left"), &PathBuf::from(r"C:\right"), &PathBuf::from(r"C:\more")]
        );
        assert_eq!(kept.panes[1].tabs.len(), 1, "the right pane keeps its own");
        assert_eq!(kept.focused_pane, 1, "the same pane in front");
        assert!(w.unsaved().is_none(), "taken");

        // Deleted, and others kept before Undo: none is lost.
        w.keep_unsaved(&session(&[r"C:\new"], &[]));
        w.put_back_unsaved(kept);
        assert_eq!(w.unsaved().unwrap().panes[0].tabs.len(), 4);
    }

    /// An upstream 0.15 session (tabs with two sides) kept as unsaved tabs lands in the panes
    /// its sides were, a split tab's second folder in the other pane.
    #[test]
    fn unsaved_tabs_from_two_sides_land_in_the_panes() {
        let mut two = Session {
            tabs: vec![
                SessionTab {
                    panes: vec![PathBuf::from(r"C:\left"), PathBuf::from(r"D:\beside")],
                    active_pane: 0,
                    ratio: 0.5,
                    pinned: false,
                    name: None,
                    synced: false,
                    home: false,
                    page: None,
                    expanded: Vec::new(),
                    searches: Vec::new(),
                    other: serde_json::Map::new(),
                },
                SessionTab {
                    panes: vec![PathBuf::from(r"C:\right")],
                    active_pane: 0,
                    ratio: 0.5,
                    pinned: false,
                    name: None,
                    synced: false,
                    home: false,
                    page: None,
                    expanded: Vec::new(),
                    searches: Vec::new(),
                    other: serde_json::Map::new(),
                },
            ],
            active: 1,
            split: Some(SessionSplit {
                right_from: 1,
                shown: [0, 1],
                ratio: 0.4,
                synced: true,
                other: serde_json::Map::new(),
            }),
            ..Session::default()
        };
        two.workspace = None;
        let mut w = Workspaces::default();
        w.keep_unsaved(&two);
        let kept = w.unsaved().unwrap();
        assert!(kept.tabs.is_empty() && kept.split.is_none(), "stored in the pane form");
        assert_eq!(kept.panes[0].tabs[0].path, PathBuf::from(r"C:\left"));
        assert_eq!(
            kept.panes[1].tabs.iter().map(|t| &t.path).collect::<Vec<_>>(),
            [&PathBuf::from(r"D:\beside"), &PathBuf::from(r"C:\right")]
        );
        assert_eq!(kept.focused_pane, 1);
        assert!((kept.ratio - 0.4).abs() < f32::EPSILON && kept.synced);
    }

    /// The pinned tabs go into every workspace once, in front of their pane, but for those it
    /// has pinned; its active tabs stay the same tabs (#1530).
    #[test]
    fn pinned_tabs_are_added_to_older_workspaces() {
        let old = br#"{"version": 1, "workspaces": [
            {"name": "A", "tabs": [{"panes": ["C:\\a"]}, {"panes": ["C:\\b"]}], "active": 1},
            {"name": "B", "tabs": [{"panes": ["C:\\p"], "pinned": true}]}
        ]}"#;
        let read = parse(old, Path::new("w.json")).unwrap();
        assert!(read.without_pinned);
        let mut w = read.workspaces;
        let mut pinned_session = session(&[], &[]);
        pinned_session.panes[0].tabs = vec![pinned(r"C:\p")];
        w.add_pinned(&pinned_session);
        let a = w.get("A").unwrap();
        assert_eq!(
            paths(a, 0),
            [r"C:\p", r"C:\a", r"C:\b"].map(PathBuf::from)
        );
        assert!(a.panes[0].tabs[0].pinned);
        assert_eq!(a.group_actives()[0], 2, "the same tab in front");
        assert_eq!(w.get("B").unwrap().tab_count(), 1, "it has it pinned");

        // The fork's v2 still needs them; upstream's v2 (tabs, `auto`) already has them.
        let fork = br#"{"version": 2, "workspaces": [
            {"name": "A", "panes": [{"tabs": [{"path": "C:\\a"}]}, {"tabs": []}]}
        ]}"#;
        assert!(parse(fork, Path::new("w.json")).unwrap().without_pinned);
        let upstream = br#"{"version": 2, "workspaces": [
            {"name": "A", "tabs": [{"panes": ["C:\\a"]}], "auto": true}
        ]}"#;
        let read = parse(upstream, Path::new("w.json")).unwrap();
        assert!(!read.without_pinned);
        assert_eq!(paths(read.workspaces.get("A").unwrap(), 0), [PathBuf::from(r"C:\a")]);
    }

    /// What was saved before the file was read is added to it, not written over it.
    #[test]
    fn the_file_is_added_to_what_was_saved_first() {
        let mut read = Workspaces::default();
        ws_save(&mut read, "A", &[r"C:\a"], &[]).unwrap();
        ws_save(&mut read, "B", &[r"C:\b"], &[]).unwrap();
        let mut now = Workspaces::default();
        ws_save(&mut now, "b", &[r"C:\new"], &[]).unwrap();
        ws_save(&mut now, "C", &[r"C:\c"], &[]).unwrap();
        now.add_read(read);
        let names: Vec<&str> = now.list().iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["A", "b", "C"]);
        assert_eq!(paths(now.get("B").unwrap(), 0), [PathBuf::from(r"C:\new")]);
    }

    #[test]
    fn saving_under_a_taken_name_replaces_in_place() {
        let mut w = Workspaces::default();
        assert_eq!(ws_save(&mut w, "  Work  ", &[r"C:\a"], &[]), Ok("Work".into()));
        ws_save(&mut w, "Photos", &[r"D:\p"], &[]).unwrap();
        ws_save(&mut w, "work", &[r"C:\b", r"C:\c"], &[r"D:\d"]).unwrap();
        let names: Vec<&str> = w.list().iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["work", "Photos"], "same spot, the new spelling");
        let work = w.get("WORK").unwrap();
        assert_eq!(paths(work, 0), [PathBuf::from(r"C:\b"), PathBuf::from(r"C:\c")]);
        assert_eq!(paths(work, 1), [PathBuf::from(r"D:\d")]);
        assert_eq!(ws_save(&mut w, "   ", &[r"C:\a"], &[]), Err(NameProblem::Empty));
    }

    #[test]
    fn active_is_clamped_to_each_pane() {
        let mut w = Workspaces::default();
        let mut groups = panes(&[r"C:\a"], &[r"C:\b"]);
        groups[0].active = 5;
        groups[1].active = 5;
        w.save("x", groups, 3, 0.5, false).unwrap();
        let x = w.get("x").unwrap();
        assert_eq!(x.group_actives(), [0, 0]);
        assert_eq!(x.focused_pane, 1, "focused pane is clamped to the two panes");
    }

    #[test]
    fn rename_checks_for_empty_and_taken_names() {
        let mut w = Workspaces::default();
        ws_save(&mut w, "A", &[r"C:\a"], &[]).unwrap();
        ws_save(&mut w, "B", &[r"C:\b"], &[]).unwrap();
        assert_eq!(w.rename("A", "b"), Err(NameProblem::Taken));
        assert_eq!(w.rename("A", " "), Err(NameProblem::Empty));
        assert_eq!(w.rename("A", "a"), Ok("a".into()), "only the case changes");
        assert_eq!(w.rename("a", "Archive"), Ok("Archive".into()));
        assert!(w.get("A").is_none());
        assert_eq!(paths(w.get("archive").unwrap(), 0), [PathBuf::from(r"C:\a")]);
        assert!(w.take("ARCHIVE").is_some());
        assert_eq!(w.list().len(), 1);
    }

    /// One saved before workspaces had a color is drawn as it was, whatever it is called later; a
    /// new one takes a color none of the others shows.
    #[test]
    fn colors_stay_and_new_ones_differ() {
        let old = br#"{"version": 1, "workspaces": [
            {"name": "Work", "tabs": [{"panes": ["C:\\a"]}]},
            {"name": "Odd", "tabs": [{"panes": ["C:\\b"]}], "color": "ultraviolet", "icon": 7}
        ]}"#;
        let mut w = parse(old, Path::new("w.json")).unwrap().workspaces;
        let color = |w: &Workspaces, name: &str| w.get(name).unwrap().color();
        let was = color(&w, "Work");
        assert_eq!(was, workspace_icon::color_of_name("Work"));
        w.rename("Work", "Office").unwrap();
        assert_eq!(color(&w, "Office"), was);
        ws_save(&mut w, "office", &[r"C:\c"], &[]).unwrap();
        assert_eq!(color(&w, "office"), was, "updated");

        let mut w = Workspaces::default();
        for ix in 0..TagColor::SET.len() {
            ws_save(&mut w, &format!("w{ix}"), &[r"C:\a"], &[]).unwrap();
        }
        for (ix, saved) in w.list().iter().enumerate() {
            let same = w.list()[..ix].iter().any(|o| o.color() == saved.color());
            assert!(!same, "{}: {}", saved.name, saved.color());
        }
        w.change("w3", |w| w.set_look((None, TagColor::Custom(0x0012_3456))));
        let freed = w.free_color();
        assert!(!w.list().iter().any(|o| o.color() == freed));
    }

    #[test]
    fn a_taken_workspace_goes_back_where_it_was_unless_its_name_was_reused() {
        let mut w = Workspaces::default();
        for name in ["A", "B", "C"] {
            ws_save(&mut w, name, &[r"C:\a"], &[]).unwrap();
        }
        assert!(w.take("x").is_none());
        let (ix, b) = w.take("b").unwrap();
        assert_eq!(ix, 1);
        assert_eq!(b.name, "B");
        assert!(w.restore(ix, b));
        let names: Vec<&str> = w.list().iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["A", "B", "C"], "back in its place");

        // Saved again under its name meanwhile: the newer one stays.
        let (ix, b) = w.take("B").unwrap();
        ws_save(&mut w, "b", &[r"C:\new"], &[]).unwrap();
        assert!(!w.restore(ix, b));
        assert_eq!(paths(w.get("B").unwrap(), 0), [PathBuf::from(r"C:\new")]);
        assert_eq!(w.list().len(), 3);

        // The list got shorter meanwhile: it goes at the end.
        let (_, c) = w.take("C").unwrap();
        assert!(w.restore(10, c));
        assert_eq!(w.list().last().map(|s| s.name.as_str()), Some("C"));
    }

    /// Updating a workspace with the open tabs keeps its name and place, and Undo puts the old
    /// tabs back unless the workspace was renamed or deleted meanwhile (#445).
    #[test]
    fn an_updated_workspace_can_be_put_back() {
        let mut w = Workspaces::default();
        ws_save(&mut w, "A", &[r"C:\a"], &[]).unwrap();
        ws_save(&mut w, "Work", &[r"C:\old"], &[]).unwrap();
        let before = w.get("work").cloned().unwrap();
        ws_save(&mut w, &before.name, &[r"C:\new", r"C:\more"], &[]).unwrap();
        let names: Vec<&str> = w.list().iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["A", "Work"], "same name, same place");
        assert_eq!(paths(w.get("Work").unwrap(), 0).len(), 2);

        assert!(w.put_back(before.clone()));
        assert_eq!(w.get("Work").unwrap(), &before);

        w.rename("Work", "Office").unwrap();
        assert!(!w.put_back(before), "renamed meanwhile: left alone");
        assert!(w.get("Work").is_none());
    }

    /// The folders expanded in a saved tab are kept (#760); a v1 file (tabs with one or two
    /// folders) migrates: first folders go left, second folders right, unpinned.
    #[test]
    fn expanded_folders_are_kept_and_old_files_still_load() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let path = tmp_dir.path().join("workspaces.json");
        let mut grown = tab(r"C:\left");
        grown.expanded = vec!["src".into(), r"src\app".into()];
        let mut groups = panes(&[r"C:\left"], &[r"D:\right"]);
        groups[0].tabs[0] = grown.clone();
        let mut w = Workspaces::default();
        w.save("Tree", groups, 0, 0.5, false).unwrap();
        save(&path, &w).unwrap();
        let read = load(&path).unwrap().workspaces;
        assert_eq!(read.get("Tree").unwrap().panes[0].tabs[0], grown);

        let parsed = parse(
            br#"{"version": 1, "workspaces": [
                {"name": "Old", "tabs": [{"panes": ["C:\\a"]}]},
                {"name": "Odd", "tabs": [{"panes": ["C:\\b"], "expanded": 3}]},
                {"name": "Split", "tabs": [{"panes": ["C:\\l", "D:\\r"], "pinned": true,
                    "expanded": [["src"], ["app"]]}]}
            ]}"#,
            &path,
        )
        .unwrap()
        .workspaces;
        assert!(parsed.get("Old").unwrap().panes[0].tabs[0].expanded.is_empty());
        let odd = parsed.get("Odd").expect("the workspace still loads");
        assert!(odd.panes[0].tabs[0].expanded.is_empty());
        assert_eq!(odd.panes[0].tabs[0].path, PathBuf::from(r"C:\b"));
        let split = parsed.get("Split").unwrap();
        assert_eq!(paths(split, 0), [PathBuf::from(r"C:\l")]);
        assert_eq!(paths(split, 1), [PathBuf::from(r"D:\r")]);
        assert!(split.panes[0].tabs[0].pinned);
        assert!(!split.panes[1].tabs[0].pinned, "the right side of a split was free");
        assert_eq!(split.panes[0].tabs[0].expanded, ["src"]);
        assert_eq!(split.panes[1].tabs[0].expanded, ["app"]);
        assert!(split.tabs.is_empty(), "migrated entries hold the pane form only");
    }

    #[test]
    fn names_are_trimmed_and_capped() {
        let long = "x".repeat(NAME_MAX + 10);
        assert_eq!(clean_name(&long).chars().count(), NAME_MAX);
        assert_eq!(clean_name("  two  words "), "two  words");
        let mut w = Workspaces::default();
        assert_eq!(w.free_name("Workspace"), "Workspace");
        ws_save(&mut w, "Workspace", &[r"C:\a"], &[]).unwrap();
        assert_ne!(w.free_name("Workspace"), "Workspace");
    }

    #[test]
    fn file_round_trip_and_odd_files() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let dir = tmp_dir.path().to_path_buf();
        let path = dir.join("workspaces.json");
        let mut w = Workspaces::default();
        let mut groups = panes(&[r"C:\left", r"C:\x"], &[r"D:\right"]);
        groups[0].tabs[0].pinned = true;
        w.save("Both", groups, 1, 0.4, true).unwrap();
        w.change("Both", |w| {
            let icon = WorkspaceIcon::Glyph("camera".into());
            w.set_look((Some(icon), TagColor::Custom(0x0012_3456)));
        });
        w.keep_unsaved(&session(&[r"C:\loose"], &[]));
        save(&path, &w).unwrap();
        let read = load(&path).unwrap();
        assert_eq!(read.workspaces, w);
        assert!(!read.without_pinned, "written by this version");

        let mut bytes = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice(
            br#"{"version": 1, "workspaces": [
                {"name": "One", "tabs": [{"panes": ["C:\\a"]}]},
                {"name": 7},
                {"name": "one", "tabs": []},
                {"name": "  ", "tabs": []},
                {"name": "Two", "tabs": [], "active": 3}
            ]}"#,
        );
        let parsed = parse(&bytes, &path).unwrap().workspaces;
        let names: Vec<&str> = parsed.list().iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["One", "Two"]);
        assert!((parsed.get("one").unwrap().migrated_ratio() - 0.5).abs() < f32::EPSILON);
        assert!(parse(b"{not json", &path).is_none());
    }

    /// A workspace that is left out, or unsaved tabs that can't be read, make the file one to keep
    /// a copy of: the next save wouldn't have them.
    #[test]
    fn a_file_with_something_left_out_is_not_whole() {
        let whole = |json: &str| {
            let file = json_store::object(json.as_bytes(), Path::new("w.json")).unwrap();
            WorkspaceStore::parse(file).whole
        };
        assert!(whole("{}"));
        assert!(whole(
            r#"{"workspaces": [{"name": "A", "tabs": []}], "unsaved": {"tabs": []}}"#
        ));
        for lossy in [
            r#"{"workspaces": [{"name": 7}]}"#,
            r#"{"workspaces": [{"name": "A", "tabs": []}, {"name": "a", "tabs": []}]}"#,
            r#"{"workspaces": {}}"#,
            r#"{"unsaved": 3}"#,
        ] {
            assert!(!whole(lossy), "{lossy}");
        }
    }
}
