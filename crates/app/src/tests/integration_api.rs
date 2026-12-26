// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! GPUI tests for the integration API (`api.rs`, `docs/integration.md`): the state a window
//! publishes, and `open` and `run` as the UI thread applies them. The `WM_COPYDATA` and Z-order
//! parts need real windows and are left thin (`third_party/gpui-pre-windows`,
//! `platform::sys::windows_front_to_back`).

use serde_json::{Value, json};

use super::*;
use crate::api::{self, Action, Probe, Snapshot, Target};

/// `C:\work` (a.txt, b.txt, c.txt), `C:\other` and `E:\backup`.
fn folders() -> Arc<FakeFs> {
    let fs = FakeFs::new();
    fs.insert_dir(
        r"C:\work",
        vec![
            dir("sub"),
            file("a.txt", 1),
            file("b.txt", 2),
            file("c.txt", 3),
        ],
    );
    fs.insert_dir(r"C:\work\sub", vec![file("deep.txt", 1)]);
    fs.insert_dir(r"C:\other", vec![file("x.txt", 1)]);
    fs.insert_dir(r"E:\backup", vec![file("old.zip", 1)]);
    fs
}

/// The full path of `name` in `C:\work`, as the state lists it.
fn in_work(name: &str) -> String {
    Path::new(r"C:\work")
        .join(name)
        .to_string_lossy()
        .into_owned()
}

fn start(cx: &mut TestAppContext) -> (Entity<Workspace>, &mut VisualTestContext) {
    let (ws, cx) = setup_workspace(cx, folders(), r"C:\work");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\work"));
    (ws, cx)
}

/// The `state` reply for this window alone.
fn state(ws: &Entity<Workspace>, cx: &mut VisualTestContext) -> Value {
    cx.run_until_parked();
    let window = ws.update(cx, |ws, cx| ws.api_state_for_test(cx));
    api::state_json(
        &Snapshot {
            windows: vec![Arc::new(window)],
        },
        true,
    )
}

/// Exactly one `active: true` among these.
fn one_active(items: &Value) -> usize {
    let items = items.as_array().unwrap();
    let active: Vec<usize> = items
        .iter()
        .enumerate()
        .filter(|(_, i)| i["active"] == true)
        .map(|(ix, _)| ix)
        .collect();
    assert_eq!(active.len(), 1, "one active item: {items:?}");
    active[0]
}

/// Answers a request with the files and folders of the test, and no windows.
struct TestEnv;

impl api::Env for TestEnv {
    fn snapshot(&self) -> Snapshot {
        Snapshot::default()
    }

    fn probe(&self, path: &Path) -> Probe {
        match path.to_str() {
            Some(r"C:\work" | r"C:\other" | r"E:\backup") => Probe::Folder,
            Some(r"C:\work\a.txt") => Probe::File,
            _ => Probe::Missing,
        }
    }

    fn search(&self, _: &api::Search) -> Result<api::Found, api::ApiError> {
        Err(api::ApiError::new(api::ErrorCode::Unavailable, "no index"))
    }
}

fn answer(request: &str) -> (Value, Option<Action>) {
    let answer = api::answer(request.as_bytes(), Target::LastUsed, &TestEnv);
    (
        serde_json::from_slice(&answer.reply).unwrap(),
        answer.action,
    )
}

#[gpui::test]
fn state_lists_the_focused_panes_tabs(cx: &mut TestAppContext) {
    let (ws, cx) = start(cx);
    let left = ws.update(cx, |ws, _| ws.active_view().clone());
    left.update(cx, |e, cx| {
        e.select_in_folder(
            Path::new(r"C:\work"),
            vec![Arc::from("c.txt"), Arc::from("a.txt")],
            cx,
        );
    });
    // The other pane, on E:\backup (in `panes`, not in the `tabs` compat shim).
    let right = ws.update(cx, |ws, _| ws.pane_views()[1].clone());
    right.update(cx, |e, cx| {
        e.navigate(PathBuf::from(r"E:\backup"), NavKind::New, cx);
    });
    wait_until(cx, &right, "backup", loaded(r"E:\backup"));
    // A second tab in the focused (left) pane, which is the active one.
    ws.update_in(cx, |ws, window, cx| {
        let at = ws.tab_views().count();
        ws.open_tab(PathBuf::from(r"C:\other"), at, true, window, cx);
    });
    let other = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &other, "other", loaded(r"C:\other"));

    let value = state(&ws, cx);
    assert_eq!(value["v"], 1);
    let window = &value["windows"][0];
    assert_eq!(window["active"], true);
    assert!(window["hwnd"].as_str().unwrap().starts_with("0x"));
    let tabs = &window["tabs"];
    assert_eq!(tabs.as_array().unwrap().len(), 2);
    assert_eq!(one_active(tabs), 1);

    let first = &tabs[0]["panes"];
    assert_eq!(first.as_array().unwrap().len(), 1, "the shim flattens to one pane");
    assert_eq!(first[0]["active"], true);
    assert_eq!(
        first[0]["location"],
        json!({ "kind": "folder", "path": r"C:\work" })
    );
    // Full paths, in list order.
    assert_eq!(
        first[0]["selection"],
        json!([in_work("a.txt"), in_work("c.txt")])
    );

    let single = &tabs[1]["panes"];
    assert_eq!(single.as_array().unwrap().len(), 1);
    assert_eq!(single[0]["location"], json!({ "kind": "folder", "path": r"C:\other" }));

    // Additive `panes`: both panes with all their tabs (here: the other pane included).
    let panes = &window["panes"];
    assert_eq!(panes.as_array().unwrap().len(), 2);
    assert_eq!(panes[0]["focused"], true);
    assert_eq!(panes[0]["active"], 1, "the second left tab");
    assert_eq!(panes[1]["focused"], false);
    assert_eq!(panes[1]["active"], 0);
    let left_tabs = &panes[0]["tabs"];
    assert_eq!(one_active(left_tabs), 1);
    assert_eq!(left_tabs[0]["active"], false);
    assert_eq!(
        left_tabs[0]["location"],
        json!({ "kind": "folder", "path": r"C:\work" })
    );
    assert_eq!(
        left_tabs[0]["selection"],
        json!([in_work("a.txt"), in_work("c.txt")])
    );
    let right_tabs = &panes[1]["tabs"];
    assert_eq!(one_active(right_tabs), 0);
    assert_eq!(
        right_tabs[0]["location"],
        json!({ "kind": "folder", "path": r"E:\backup" })
    );
    assert_eq!(right_tabs[0]["selection"], json!([]));

    // The compat shim is the focused pane, content for content (its per-pane `active`
    // differs by design: the shim's single pane is always the active one).
    for (shim, pane) in tabs
        .as_array()
        .unwrap()
        .iter()
        .zip(left_tabs.as_array().unwrap())
    {
        assert_eq!(shim["panes"][0]["location"], pane["location"]);
        assert_eq!(shim["panes"][0]["selection"], pane["selection"]);
    }
    // And it shares the very pane states, built once, rather than copies of them.
    let direct = ws.update(cx, |ws, cx| ws.api_state_for_test(cx));
    let focused = &direct.panes[direct.focused_pane];
    assert_eq!(direct.tabs.len(), focused.tabs.len());
    for (tab, pane) in direct.tabs.iter().zip(&focused.tabs) {
        assert_eq!(tab.panes.len(), 1);
        assert!(Arc::ptr_eq(&tab.panes[0], pane));
    }
}

#[gpui::test]
fn home_shows_as_its_own_kind(cx: &mut TestAppContext) {
    let (ws, cx) = start(cx);
    open_home(cx, false);
    let value = state(&ws, cx);
    let pane = &value["windows"][0]["tabs"][0]["panes"][0];
    assert_eq!(pane["location"], json!({ "kind": "home" }));
    assert_eq!(pane["selection"], json!([]));
}

/// What a window publishes is what the API answers with, and it follows changes.
#[gpui::test]
fn the_published_state_follows_the_window(cx: &mut TestAppContext) {
    let (ws, cx) = start(cx);
    // A made-up window id and HWND, so windows of tests running alongside don't show.
    let (id, hwnd): (u64, isize) = (u64::MAX - 0x7E57, 0x7E57_A410);
    let selection_now = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        ws.update(cx, |ws, cx| ws.api_publish_for_test(id, hwnd, cx));
        let value = api::state_json(&api::snapshot(Some(&[hwnd][..])), true);
        assert_eq!(value["windows"].as_array().unwrap().len(), 1);
        value["windows"][0]["tabs"][0]["panes"][0]["selection"].clone()
    };
    assert_eq!(selection_now(cx), json!([]));
    assert_eq!(api::window_of(hwnd), Some(id));
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    view.update(cx, |e, cx| {
        e.select_in_folder(Path::new(r"C:\work"), vec![Arc::from("b.txt")], cx);
    });
    assert_eq!(selection_now(cx), json!([in_work("b.txt")]));
    // Another item, as many selected as before.
    view.update(cx, |e, cx| {
        e.select_in_folder(Path::new(r"C:\work"), vec![Arc::from("c.txt")], cx);
    });
    assert_eq!(selection_now(cx), json!([in_work("c.txt")]));
    // A window that closed is gone.
    api::forget(id);
    assert_eq!(api::window_of(hwnd), None);
    assert!(api::snapshot(Some(&[hwnd][..])).windows.is_empty());
}

/// A frame where nothing changed builds nothing: the last key is compared with the panes in
/// place. Any change to the selection, even one that keeps how many are selected, or another
/// folder builds the state again.
#[gpui::test]
fn an_unchanged_window_is_not_published_again(cx: &mut TestAppContext) {
    let (ws, cx) = start(cx);
    // Made up, as above, and not the ones that test uses.
    let (id, hwnd): (u64, isize) = (u64::MAX - 0x7E58, 0x7E58_A410);
    let publish = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        ws.update(cx, |ws, cx| ws.api_publish_for_test(id, hwnd, cx))
    };
    assert!(publish(cx), "the first time builds the state");
    assert!(!publish(cx), "nothing changed");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    let select = |name: &str, cx: &mut VisualTestContext| {
        view.update(cx, |e, cx| {
            e.select_in_folder(Path::new(r"C:\work"), vec![Arc::from(name)], cx);
        });
    };
    select("a.txt", cx);
    assert!(publish(cx), "selected");
    assert!(!publish(cx), "the same selection");
    select("b.txt", cx);
    assert!(publish(cx), "another item, as many selected");
    view.update(cx, |e, cx| {
        e.navigate(PathBuf::from(r"C:\other"), NavKind::New, cx);
    });
    wait_until(cx, &view, "other", loaded(r"C:\other"));
    assert!(publish(cx), "another folder");
    api::forget(id);
}

/// The rename box is in the state while it is open, as it is typed in, and takes another program's
/// text like typed text: one Undo takes it back, and nothing is renamed before Enter (#1879).
#[gpui::test]
fn another_program_can_fill_in_the_rename_box(cx: &mut TestAppContext) {
    let (ws, cx) = start(cx);
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    let rename = |cx: &mut VisualTestContext| {
        let state = state(&ws, cx);
        state["windows"][0]["tabs"][0]["panes"][0]
            .get("rename")
            .cloned()
    };
    let id = 9_000_002;
    let publish = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        ws.update(cx, |ws, cx| ws.api_publish_for_test(id, 0x9001, cx))
    };
    cx.simulate_keystrokes("end up up f2");
    assert_eq!(
        rename(cx),
        Some(json!({ "text": "a.txt", "selection": [0, 1] }))
    );
    assert!(publish(cx) && !publish(cx), "published once");
    cx.simulate_input("b");
    assert!(publish(cx), "typing publishes again");
    ws.update(cx, |ws, cx| {
        ws.api_rename_text("b 2026.txt".into(), 6, cx);
    });
    assert_eq!(
        rename(cx),
        Some(json!({ "text": "b 2026.txt", "selection": [6, 6] }))
    );
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(rename(cx).unwrap()["text"], "b.txt");
    // What can't be a name is told under the box, as when it is typed.
    ws.update(cx, |ws, cx| ws.api_rename_text("a:b".into(), 0, cx));
    assert!(view.read_with(cx, |v, _| {
        v.renaming.as_ref().is_some_and(|r| r.problem.is_some())
    }));
    cx.simulate_keystrokes("escape");
    assert_eq!(rename(cx), None);
    // Too late: nothing to fill in.
    ws.update(cx, |ws, cx| ws.api_rename_text("c.txt".into(), 0, cx));
    assert_eq!(rename(cx), None);
    api::forget(id);
}

/// A name another program put in the rename box is only ever applied by Enter: not by a command it
/// runs next, nor by Tab, also when the user typed more. What the user typed alone still counts
/// however the box closes.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "Windows drive letters")]
fn only_enter_applies_a_name_another_program_filled_in(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    let (ws, cx) = setup_workspace_with(cx, folders(), Arc::clone(&shell), r"C:\work");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\work"));
    let run = |cx: &mut VisualTestContext, id: &str| {
        let command = crate::commands::find(id).unwrap();
        ws.update_in(cx, |ws, window, cx| ws.api_run(command, window, cx));
        cx.run_until_parked();
    };
    let fill = |cx: &mut VisualTestContext, text: &str| {
        ws.update(cx, |ws, cx| {
            ws.api_rename_text(text.into(), text.len(), cx);
        });
    };
    let renaming = |cx: &mut VisualTestContext| {
        view.read_with(cx, |v, _| v.renaming.as_ref().map(|r| r.name.to_string()))
    };
    let renamed = |from: &str, to: &str| FileOp::Rename {
        path: PathBuf::from(in_work(from)),
        new_name: to.into(),
    };

    // Only the window in front hears that the box lost the focus.
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    // Filled in, and then a command that takes the focus from the box.
    cx.simulate_keystrokes("end up up");
    run(cx, "rename");
    assert_eq!(renaming(cx).as_deref(), Some("a.txt"));
    fill(cx, "x.txt");
    run(cx, "expand_all_groups");
    assert_eq!(renaming(cx), None, "the box closed");
    // The user typed on in it, and Tab: the next item's turn, and this one keeps its name.
    run(cx, "rename");
    fill(cx, "x.txt");
    cx.simulate_input("t");
    cx.simulate_keystrokes("tab");
    assert_eq!(renaming(cx).as_deref(), Some("b.txt"));
    assert!(shell.ops().is_empty(), "{:?}", shell.ops());

    // Taken back with Undo, what is in the box is the user's own again.
    cx.simulate_input("d");
    fill(cx, "x.txt");
    cx.simulate_keystrokes("ctrl-z");
    run(cx, "expand_all_groups");
    wait_shell_in(cx, "the typed name", || !shell.ops().is_empty());
    assert_eq!(shell.ops(), [renamed("b.txt", "d.txt")]);

    // Enter applies it.
    cx.simulate_keystrokes("end f2");
    let last = renaming(cx).expect("the last item is renamed");
    fill(cx, "y.txt");
    cx.simulate_keystrokes("enter");
    wait_shell_in(cx, "the name filled in", || shell.ops().len() == 2);
    assert_eq!(shell.ops()[1], renamed(&last, "y.txt"));
}

#[gpui::test]
#[cfg_attr(not(windows), ignore = "Windows drive letters")]
fn open_with_select_selects_once_listed(cx: &mut TestAppContext) {
    let (ws, cx) = start(cx);
    let (reply, action) = answer(r#"{"v":1,"cmd":"open","path":"C:\\other","select":["x.txt"]}"#);
    assert_eq!(reply, json!({ "v": 1, "ok": true }));
    let Some(Action::Open {
        path,
        new_tab,
        select,
        ..
    }) = action
    else {
        panic!("open queues an open");
    };
    let select: Vec<Arc<str>> = select.iter().map(|n| Arc::from(n.as_str())).collect();
    ws.update_in(cx, |ws, window, cx| {
        ws.api_open(path, new_tab, select, window, cx);
    });
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "other", loaded(r"C:\other"));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| selected_names(v)), vec!["x.txt"]);
    // In the same tab.
    assert_eq!(ws.update(cx, |ws, _| ws.tab_views().count()), 1);

    // A file: its folder, with it selected, here in a new tab.
    let (_, action) = answer(r#"{"v":1,"cmd":"open","path":"C:\\work\\a.txt","new_tab":true}"#);
    let Some(Action::Open {
        path,
        new_tab,
        select,
        ..
    }) = action
    else {
        panic!("open queues an open");
    };
    assert_eq!(path, PathBuf::from(r"C:\work"));
    let select: Vec<Arc<str>> = select.iter().map(|n| Arc::from(n.as_str())).collect();
    ws.update_in(cx, |ws, window, cx| {
        ws.api_open(path, new_tab, select, window, cx);
    });
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "work", loaded(r"C:\work"));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| selected_names(v)), vec!["a.txt"]);
    assert_eq!(ws.update(cx, |ws, _| ws.tab_views().count()), 2);

    // Selecting in the folder already shown.
    ws.update_in(cx, |ws, window, cx| {
        ws.api_open(
            PathBuf::from(r"C:\work"),
            false,
            vec![Arc::from("b.txt")],
            window,
            cx,
        );
    });
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| selected_names(v)), vec!["b.txt"]);

    let (reply, action) = answer(r#"{"v":1,"cmd":"open","path":"C:\\nowhere"}"#);
    assert_eq!(reply["error"]["code"], "not_found");
    assert!(action.is_none());
}

#[gpui::test]
fn run_dispatches_allowed_commands_and_refuses_the_others(cx: &mut TestAppContext) {
    let (ws, cx) = start(cx);
    // Fork: one-tab-per-folder would reuse the current tab for a new tab on the same folder.
    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx)
            .update(cx, |s, cx| s.update(|st| st.one_tab_per_folder = false, cx))
    });

    let (reply, action) = answer(r#"{"v":1,"cmd":"run","id":"new_tab"}"#);
    assert_eq!(reply["ok"], true);
    let Some(Action::Run { id, .. }) = action else {
        panic!("run queues a run");
    };
    let command = crate::commands::find(id).unwrap();
    ws.update_in(cx, |ws, window, cx| ws.api_run(command, window, cx));
    cx.run_until_parked();
    assert_eq!(ws.update(cx, |ws, _| ws.tab_views().count()), 2);

    for blocked in [
        "paste",
        "delete",
        "delete_permanently",
        "new_folder",
        "undo",
    ] {
        let (reply, action) = answer(&format!(r#"{{"v":1,"cmd":"run","id":"{blocked}"}}"#));
        assert_eq!(reply["error"]["code"], "not_allowed", "{blocked}");
        assert!(action.is_none());
    }
    assert_eq!(ws.update(cx, |ws, _| ws.tab_views().count()), 2);
}

#[gpui::test]
fn commands_lists_what_run_takes(cx: &mut TestAppContext) {
    let (_ws, _cx) = start(cx);
    let (reply, _) = answer(r#"{"v":1,"cmd":"commands"}"#);
    let commands = reply["commands"].as_array().unwrap();
    let ids: Vec<&str> = commands.iter().map(|c| c["id"].as_str().unwrap()).collect();
    for command in crate::commands::COMMANDS {
        assert_eq!(
            ids.contains(&command.id),
            !command.changes_files,
            "{}",
            command.id
        );
    }
    let refresh = commands.iter().find(|c| c["id"] == "refresh").unwrap();
    assert_eq!(refresh["name"], &*t!("cmd.refresh"));
}
