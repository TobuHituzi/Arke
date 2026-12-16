//! Saved workspaces: a named set of tabs (with their split panes and folders) to come back to,
//! like "Work" or "Photos". Opening one replaces the open tabs except the pinned ones.
//!
//! Stored in its own file, `%APPDATA%\Arke\workspaces.json`, next to `settings.json` (like
//! `folder_views.json`): the entries are this computer's paths, so they stay out of settings
//! export and import, and a damaged file only loses the saved workspaces. The file is read and
//! written on background threads only.

use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui::{App, AppContext, Context, Entity, Global, Task};
use serde::{Deserialize, Serialize};

use crate::settings::{
    SessionPaneGroup, SessionTab, SessionTabV2, is_half, is_zero, legacy_group_actives,
    migrated_groups,
};

/// A burst of changes (renaming twice, deleting a few) becomes one write.
const SAVE_DELAY: Duration = Duration::from_millis(300);
/// Written into the file so a later format can tell old files apart. V1 entries (a tab with
/// one or two folders) are migrated to the two-pane form on load and written back as v2.
const FILE_VERSION: u32 = 2;
/// Longest name kept; the list is a menu, not a document.
pub(crate) const NAME_MAX: usize = 60;

/// One saved workspace: two panes, each with its tabs. A v1 entry's `tabs`/`active` are read
/// only to migrate; once loaded they are cleared and the v2 fields hold everything.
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
}

const fn half_ws() -> f32 {
    0.5
}

impl SavedWorkspace {
    /// The two pane groups, migrated from the pre-v2 form when a v1 entry hasn't been
    /// normalized yet (a freshly parsed one is, in `parse`).
    pub(crate) fn pane_groups(&self) -> [Vec<SessionTabV2>; 2] {
        if !self.panes.is_empty() {
            let mut groups: [Vec<SessionTabV2>; 2] = [Vec::new(), Vec::new()];
            for (side, group) in self.panes.iter().take(2).map(|g| &g.tabs).enumerate() {
                groups[side] = group.clone();
            }
            groups
        } else {
            migrated_groups(&self.tabs)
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
            legacy_group_actives(&self.tabs, self.active)
        }
    }

    /// The focused pane, migrated from the old active tab's active side.
    pub(crate) fn migrated_focused(&self) -> usize {
        if !self.panes.is_empty() {
            self.focused_pane.min(1)
        } else {
            self.tabs
                .get(self.active)
                .map_or(0, |t| t.active_pane.min(1))
        }
    }

    /// The divider ratio, migrated from the old active tab's.
    pub(crate) fn migrated_ratio(&self) -> f32 {
        if !self.panes.is_empty() {
            self.ratio
        } else {
            self.tabs.get(self.active).map_or(0.5, |t| t.ratio)
        }
    }

    /// Synchronized browsing, migrated from the old active tab's.
    pub(crate) fn migrated_synced(&self) -> bool {
        if !self.panes.is_empty() {
            self.synced
        } else {
            self.tabs.get(self.active).is_some_and(|t| t.synced)
        }
    }

    /// Turns a pre-v2 entry into the v2 form in place (called on load).
    fn normalize(&mut self) {
        if !self.panes.is_empty() {
            return;
        }
        let groups = migrated_groups(&self.tabs);
        let actives = legacy_group_actives(&self.tabs, self.active);
        self.focused_pane = self.migrated_focused();
        self.ratio = self.migrated_ratio();
        self.synced = self.migrated_synced();
        self.panes = (0..2)
            .map(|side| SessionPaneGroup {
                tabs: groups[side].clone(),
                active: actives[side],
                other: serde_json::Map::new(),
            })
            .collect();
        self.tabs = Vec::new();
        self.active = 0;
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

/// Errors reading or writing the file. They are logged, never shown.
#[derive(Debug, thiserror::Error)]
pub(crate) enum WorkspacesError {
    #[error("could not read {}: {source}", .path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("{} is not a workspaces file: {source}", .path.display())]
    Parse {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("could not encode the workspaces: {0}")]
    Encode(#[source] serde_json::Error),
    #[error("could not write {}: {source}", .path.display())]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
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

fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// The saved workspaces in the order they were first saved, without GPUI or files.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Workspaces {
    list: Vec<SavedWorkspace>,
}

impl Workspaces {
    pub(crate) fn list(&self) -> &[SavedWorkspace] {
        &self.list
    }

    /// The workspace called `name` (any case).
    pub(crate) fn get(&self, name: &str) -> Option<&SavedWorkspace> {
        self.list.iter().find(|w| same_name(&w.name, name))
    }

    /// Saves the two panes under `name`. An existing workspace of that name (any case) is
    /// replaced in place, keeping its spot in the list.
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
        };
        match self.list.iter_mut().find(|w| same_name(&w.name, &name)) {
            Some(old) => *old = saved,
            None => self.list.push(saved),
        }
        Ok(name)
    }

    /// Renames `from` to `to`. Changing only the case of a name is allowed.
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
struct StoredFile<'a> {
    version: u32,
    workspaces: &'a [SavedWorkspace],
}

/// Parse the file. Entries that can't be read (a mangled hand edit) are skipped one by one, and a
/// name listed twice keeps its first entry.
fn parse(bytes: &[u8], path: &Path) -> Result<Workspaces, WorkspacesError> {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|source| WorkspacesError::Parse {
            path: path.to_path_buf(),
            source,
        })?;
    let mut out = Workspaces::default();
    for item in value
        .get("workspaces")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
    {
        let Ok(mut saved) = serde_json::from_value::<SavedWorkspace>(item.clone()) else {
            continue;
        };
        let name = clean_name(&saved.name);
        if name.is_empty() || out.get(&name).is_some() {
            continue;
        }
        saved.normalize();
        out.list.push(SavedWorkspace { name, ..saved });
    }
    Ok(out)
}

/// Read the file; a missing file is simply no workspaces yet.
fn load(path: &Path) -> Result<Workspaces, WorkspacesError> {
    match std::fs::read(path) {
        Ok(bytes) => parse(&bytes, path),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Workspaces::default()),
        Err(source) => Err(WorkspacesError::Read {
            path: path.to_path_buf(),
            source,
        }),
    }
}

/// Write through a temporary file and a rename, so a crash halfway never leaves a broken file.
fn save(path: &Path, list: &[SavedWorkspace]) -> Result<(), WorkspacesError> {
    let write_err = |source| WorkspacesError::Write {
        path: path.to_path_buf(),
        source,
    };
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(write_err)?;
    }
    let json = serde_json::to_vec_pretty(&StoredFile {
        version: FILE_VERSION,
        workspaces: list,
    })
    .map_err(WorkspacesError::Encode)?;
    let tmp = path.with_extension("json.tmp");
    arke_core::fs::replace_file(path, &tmp, json).map_err(write_err)
}

/// `%APPDATA%\Arke\workspaces.json`, next to the settings (string work only).
pub(crate) fn default_path() -> Option<PathBuf> {
    crate::paths::roaming_file("workspaces.json")
}

/// The app-wide list. Windows read it to draw the Workspaces panel; it saves itself.
pub(crate) struct WorkspaceStore {
    workspaces: Workspaces,
    /// Changed before the file finished loading (kept over what was on disk).
    dirty: bool,
    path: Option<PathBuf>,
    writer: Option<flume::Sender<Vec<SavedWorkspace>>>,
    save_task: Option<Task<()>>,
}

struct GlobalWorkspaces(Entity<WorkspaceStore>);

impl Global for GlobalWorkspaces {}

impl WorkspaceStore {
    /// Create the app-wide list and read the file in the background. `path` is `None` to keep it
    /// in memory only (tests, benchmarks).
    pub(crate) fn init(path: Option<PathBuf>, cx: &mut App) -> Entity<Self> {
        let store = cx.new(|_| Self {
            workspaces: Workspaces::default(),
            dirty: false,
            path: path.clone(),
            writer: None,
            save_task: None,
        });
        cx.set_global(GlobalWorkspaces(store.clone()));
        let Some(path) = path else {
            return store;
        };
        let (tx, rx) = flume::bounded::<Workspaces>(1);
        crate::explorer::spawn_thread("workspaces-load", move || {
            let list = load(&path).unwrap_or_else(|err| {
                // Keep the broken file for the user to look at; it is replaced on the next save
                log::warn!("{err}");
                Workspaces::default()
            });
            let _ = tx.send(list);
        });
        let weak = store.downgrade();
        cx.spawn(async move |cx| {
            let Ok(loaded) = rx.recv_async().await else {
                return;
            };
            let _ = weak.update(cx, |store, cx| {
                if !store.dirty {
                    store.workspaces = loaded;
                }
                cx.notify();
            });
        })
        .detach();
        store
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
            self.dirty = true;
            self.schedule_save(cx);
            cx.notify();
        }
        out
    }

    fn schedule_save(&mut self, cx: &mut Context<Self>) {
        if self.path.is_none() {
            return;
        }
        self.save_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SAVE_DELAY).await;
            let _ = this.update(cx, |store, _| store.send_to_writer());
        }));
    }

    fn send_to_writer(&mut self) {
        let Some(path) = self.path.clone() else {
            return;
        };
        let list = self.workspaces.list.clone();
        let writer = self.writer.get_or_insert_with(|| {
            let (tx, rx) = flume::unbounded::<Vec<SavedWorkspace>>();
            // One thread writes in order, so an older list can never land after a newer one.
            crate::explorer::spawn_thread("workspaces-save", move || {
                while let Ok(mut list) = rx.recv() {
                    while let Ok(newer) = rx.try_recv() {
                        list = newer;
                    }
                    if let Err(err) = save(&path, &list) {
                        log::warn!("{err}");
                    }
                }
            });
            tx
        });
        if writer.send(list).is_err() {
            self.writer = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    fn ws_save(w: &mut Workspaces, name: &str, left: &[&str], right: &[&str]) -> Result<String, NameProblem> {
        w.save(name, panes(left, right), 0, 0.5, false)
    }

    fn paths(w: &SavedWorkspace, side: usize) -> Vec<PathBuf> {
        w.pane_groups()[side].iter().map(|t| t.path.clone()).collect()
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
        save(&path, w.list()).unwrap();
        assert_eq!(load(&path).unwrap().get("Tree").unwrap().panes[0].tabs[0], grown);

        let parsed = parse(
            br#"{"version": 1, "workspaces": [
                {"name": "Old", "tabs": [{"panes": ["C:\\a"]}]},
                {"name": "Odd", "tabs": [{"panes": ["C:\\b"], "expanded": 3}]},
                {"name": "Split", "tabs": [{"panes": ["C:\\l", "D:\\r"], "pinned": true,
                    "expanded": [["src"], ["app"]]}]}
            ]}"#,
            &path,
        )
        .unwrap();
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
        assert!(split.tabs.is_empty(), "migrated entries hold the v2 form only");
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
        assert!(load(&path).unwrap().list().is_empty(), "no file yet");
        let mut w = Workspaces::default();
        let mut groups = panes(&[r"C:\left", r"C:\x"], &[r"D:\right"]);
        groups[0].tabs[0].pinned = true;
        w.save("Both", groups, 1, 0.4, true).unwrap();
        save(&path, w.list()).unwrap();
        assert_eq!(load(&path).unwrap(), w);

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
        let parsed = parse(&bytes, &path).unwrap();
        let names: Vec<&str> = parsed.list().iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["One", "Two"]);
        assert!((parsed.get("one").unwrap().migrated_ratio() - 0.5).abs() < f32::EPSILON);
        assert!(matches!(
            parse(b"{not json", &path),
            Err(WorkspacesError::Parse { .. })
        ));
    }
}
