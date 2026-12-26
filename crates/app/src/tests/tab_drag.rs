// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! GPUI tests for dragging tabs and folders around the sidebar: a tab dragged out of the window
//! becomes a window of its own or moves into another one (`workspace/tabmove.rs`), files dropped
//! on a tab go into its folder (#32), and tabs and folders dragged onto the favorites or the
//! pinned list are added there (`workspace/pindrop.rs`).

use gpui::{ExternalPaths, FileDropEvent, Modifiers, MouseButton, Point, point, px};

use super::*;
use crate::settings::{SettingsStore, TabLayout};

fn p(path: &str) -> PathBuf {
    PathBuf::from(path)
}

/// `name` in `C:\f`, as the list there joins it.
fn in_f(name: &str) -> PathBuf {
    Path::new(r"C:\f").join(name)
}

fn workspaces(cx: &VisualTestContext) -> Vec<gpui::WindowHandle<Workspace>> {
    cx.windows()
        .into_iter()
        .filter_map(|w| w.downcast::<Workspace>())
        .collect()
}

/// The folder of each tab of `window` (through the app: the test's own window may have closed).
fn tabs_in(
    window: gpui::WindowHandle<Workspace>,
    cx: &mut VisualTestContext,
) -> Vec<Option<PathBuf>> {
    cx.cx.update(|cx| tab_paths(window.read(cx).unwrap(), cx))
}

/// Settings read, with `f` applied (the session is only saved once they are).
fn with_settings(cx: &mut VisualTestContext, f: impl FnOnce(&mut crate::settings::Settings)) {
    cx.update(|_, cx| {
        SettingsStore::global(cx).update(cx, |store, cx| {
            f(&mut store.settings);
            store.mark_loaded(cx);
        });
    });
    cx.run_until_parked();
}

/// Opens a tab on each of `paths` after the others and waits for it to list.
fn open_tabs(ws: &Entity<Workspace>, cx: &mut VisualTestContext, paths: &[&str]) {
    for path in paths {
        ws.update_in(cx, |ws, window, cx| {
            let at = ws.tab_views().count();
            ws.open_tab(p(path), at, true, window, cx);
        });
        let view = ws.update(cx, |ws, _| ws.active_view().clone());
        wait_until(cx, &view, path, loaded(path));
    }
}

/// Presses at `at` and moves a little, so a drag starts.
fn start_drag_at(cx: &mut VisualTestContext, at: Point<gpui::Pixels>) {
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(
        at + point(px(12.), px(1.)),
        Some(MouseButton::Left),
        Modifiers::none(),
    );
    cx.run_until_parked();
    cx.update(|_, cx| assert!(cx.has_active_drag(), "the drag should have started"));
}

fn start_tab_drag(cx: &mut VisualTestContext, selector: &'static str) {
    let at = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} should be drawn"))
        .center();
    start_drag_at(cx, at);
}

/// Starts dragging list row `row` of `view`.
pub(super) fn start_row_drag(cx: &mut VisualTestContext, view: &Entity<Explorer>, row: usize) {
    let (bounds, height) = view.update(cx, |v, _| (v.list_bounds_for_test(), v.row_height()));
    let at = point(
        bounds.left() + px(60.),
        bounds.top() + height * (row as f32 + 0.5),
    );
    start_drag_at(cx, at);
}

pub(super) fn move_to(cx: &mut VisualTestContext, at: Point<gpui::Pixels>) {
    cx.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::none());
    cx.run_until_parked();
}

pub(super) fn release_at(
    cx: &mut VisualTestContext,
    at: Point<gpui::Pixels>,
    modifiers: Modifiers,
) {
    cx.simulate_mouse_move(at, Some(MouseButton::Left), modifiers);
    cx.run_until_parked();
    cx.simulate_mouse_up(at, MouseButton::Left, modifiers);
    cx.run_until_parked();
}

/// Tear-off is disabled: a tab dragged out of the window and released there cancels the drag
/// (the tabs go back to how they were when it started), and no window or ghost appears.
#[gpui::test]
fn a_tab_released_outside_the_window_cancels_the_drag(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    for dir in [r"C:\a", r"C:\b"] {
        fs.insert_many(dir, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\a");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "a", loaded(r"C:\a"));
    open_tabs(&ws, cx, &[r"C:\b"]);
    cx.run_until_parked();

    // Reorder live (b over a), then let go past the window's edge.
    start_tab_drag(cx, "tab-1");
    let a = cx.debug_bounds("tab-0").expect("tab a");
    move_to(
        cx,
        gpui::point(a.left() + gpui::px(4.), a.center().y),
    );
    cx.run_until_parked();
    assert_eq!(
        tabs_in(workspaces(cx)[0], cx),
        [Some(p(r"C:\b")), Some(p(r"C:\a"))],
        "reordered live during the drag"
    );
    assert_eq!(
        ws.update(cx, |ws, _| ws.tab_ghost_shown_for_test()),
        None,
        "no ghost: nothing to tear off"
    );
    release_at(cx, point(px(-40.), px(300.)), Modifiers::none());
    cx.run_until_parked();
    assert_eq!(workspaces(cx).len(), 1, "still one window");
    assert_eq!(
        tabs_in(workspaces(cx)[0], cx),
        [Some(p(r"C:\a")), Some(p(r"C:\b"))],
        "back as they were when the drag started"
    );
}

/// A tab drag whose release went to another program ends on the next move with no button down:
/// the tab stays in its window, and no window is torn off.
#[gpui::test]
fn a_tab_drag_whose_release_was_lost_tears_off_nothing(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    for dir in [r"C:\a", r"C:\b"] {
        fs.insert_many(dir, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\a");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "a", loaded(r"C:\a"));
    open_tabs(&ws, cx, &[r"C:\b"]);
    cx.run_until_parked();

    start_tab_drag(cx, "tab-1");
    move_to(cx, point(px(-40.), px(300.)));
    // Released over another program's window; the next move Arke hears has no button down.
    cx.simulate_mouse_move(point(px(300.), px(300.)), None, Modifiers::none());
    cx.run_until_parked();
    cx.update(|_, cx| assert!(!cx.has_active_drag(), "the drag is over"));
    assert_eq!(ws.update(cx, |ws, _| ws.tab_ghost_shown_for_test()), None);
    assert_eq!(workspaces(cx).len(), 1, "no window torn off");
    assert_eq!(
        tabs_in(workspaces(cx)[0], cx),
        [Some(p(r"C:\a")), Some(p(r"C:\b"))]
    );
}


/// Files dropped on another tab (#32) go into its folder, as on a folder: moved on the same
/// drive, copied with Ctrl. While they hover, a bar fills under the tab until it comes forward.
fn drop_files_on_a_tab(cx: &mut TestAppContext, layout: TabLayout) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\s", vec![file("a.txt", 1), file("b.txt", 1)]);
    fs.insert_dir(r"C:\t", vec![]);
    let shell = Arc::new(FakeShell::default());
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::clone(&shell), r"C:\s");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "s", loaded(r"C:\s"));
    with_settings(cx, |s| s.tab_layout = layout);
    open_tabs(&ws, cx, &[r"C:\t"]);
    ws.update_in(cx, |ws, window, cx| ws.activate(0, window, cx));
    cx.run_until_parked();

    // a.txt onto the second tab.
    start_row_drag(cx, &first, 0);
    let tab = cx
        .debug_bounds("tab-1")
        .expect("the second tab should be drawn");
    move_to(cx, tab.center());
    move_to(cx, tab.center() + point(px(2.), px(0.)));
    assert!(
        cx.debug_bounds("spring-bar").is_some(),
        "a bar fills under the tab while files hover"
    );
    release_at(cx, tab.center(), Modifiers::none());
    wait_shell("move", || !shell.ops().is_empty());
    assert_eq!(
        shell.ops()[0],
        FileOp::Move {
            sources: vec![p(r"C:\s\a.txt")],
            dest: p(r"C:\t"),
        }
    );
    // The drop clears the countdown when the drag ends, and the next frame draws no bar.
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("spring-bar").is_none(),
        "gone after the drop"
    );

    // b.txt with Ctrl: copied.
    start_row_drag(cx, &first, 1);
    release_at(cx, tab.center(), Modifiers::control());
    wait_shell("copy", || shell.ops().len() > 1);
    assert_eq!(
        shell.ops()[1],
        FileOp::Copy {
            sources: vec![p(r"C:\s\b.txt")],
            dest: p(r"C:\t"),
        }
    );
}

#[gpui::test]
#[cfg_attr(not(windows), ignore = "Windows drive letters")]
fn files_dropped_on_a_vertical_tab_go_into_its_folder(cx: &mut TestAppContext) {
    drop_files_on_a_tab(cx, TabLayout::Vertical);
}

#[gpui::test]
#[cfg_attr(not(windows), ignore = "Windows drive letters")]
fn files_dropped_on_a_horizontal_tab_go_into_its_folder(cx: &mut TestAppContext) {
    drop_files_on_a_tab(cx, TabLayout::Horizontal);
}

fn favorites(cx: &mut VisualTestContext) -> Option<Vec<PathBuf>> {
    cx.update(|_, cx| {
        SettingsStore::global(cx)
            .read(cx)
            .settings
            .favorites
            .clone()
    })
}

/// The tab menu adds the tab's folder to the favorites (the tiles while there is room, then the
/// list below) and takes it off again. "Pin" is only about the tab itself.
#[gpui::test]
fn the_tab_menu_adds_and_removes_a_favorite(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    for dir in [r"C:\a", r"C:\b", r"C:\w"] {
        fs.insert_many(dir, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\w");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "w", loaded(r"C:\w"));
    with_settings(cx, |s| s.favorites = Some(vec![p(r"C:\a"), p(r"C:\b")]));
    let add = t!("sidebar.add_favorite").into_owned();
    let remove = t!("sidebar.remove_favorite").into_owned();

    let labels = side_menus::tab_menu_labels(cx, 0);
    assert!(labels.contains(&add), "{labels:?}");
    let pins: Vec<&String> = labels
        .iter()
        .filter(|l| l.to_lowercase().contains("pin"))
        .collect();
    assert_eq!(pins, [&t!("sidebar.pin_tab").into_owned()], "{labels:?}");
    side_menus::pick(cx, &add);
    assert_eq!(
        favorites(cx),
        Some(vec![p(r"C:\a"), p(r"C:\b"), p(r"C:\w")])
    );
    // It is on the tiles now: shown with its name.
    assert!(cx.debug_bounds("tile-slot-2").is_some());

    let labels = side_menus::tab_menu_labels(cx, 0);
    assert!(
        labels.contains(&remove) && !labels.contains(&add),
        "{labels:?}"
    );
    side_menus::pick(cx, &remove);
    assert_eq!(favorites(cx), Some(vec![p(r"C:\a"), p(r"C:\b")]));

    // Full tiles: the list below takes it, and the menu still says it is a favorite.
    let full: Vec<PathBuf> = (0..crate::settings::FAVORITES_MAX)
        .map(|n| p(&format!(r"C:\t{n}")))
        .collect();
    with_settings(cx, |s| s.favorites = Some(full.clone()));
    side_menus::run_tab_menu(cx, 0, &add);
    assert_eq!(favorites(cx), Some(full));
    let pinned = cx.update(|_, cx| SettingsStore::global(cx).read(cx).settings.pinned.clone());
    assert_eq!(pinned, [p(r"C:\w")]);
    let labels = side_menus::tab_menu_labels(cx, 0);
    assert!(labels.contains(&remove), "{labels:?}");
}

/// The thin band at a tile's left edge: where a folder dragged there goes in before it.
fn left_edge(cx: &mut VisualTestContext, tile: &'static str) -> Point<gpui::Pixels> {
    let b = cx.debug_bounds(tile).expect("the tile should be drawn");
    point(b.left() + px(2.), b.center().y)
}

/// A folder dragged from the list onto the edge of a tile is added to the favorites there, with
/// a mark showing where; its middle still drops into the tile's folder. A tab dropped on a tile
/// adds its folder. Files are not added.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "Windows drive letters")]
fn folders_and_tabs_dragged_onto_the_favorites_are_added_where_the_mark_shows(
    cx: &mut TestAppContext,
) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\f", vec![dir("one"), dir("two"), file("x.txt", 1)]);
    for dir in [r"C:\a", r"C:\b", r"C:\c", r"C:\f\one", r"C:\f\two", r"C:\t"] {
        fs.insert_many(dir, 1);
    }
    let shell = Arc::new(FakeShell::default());
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::clone(&shell), r"C:\f");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "f", loaded(r"C:\f"));
    with_settings(cx, |s| {
        s.favorites = Some(vec![p(r"C:\a"), p(r"C:\b"), p(r"C:\c")]);
    });
    assert!(
        cx.debug_bounds("tile-add-favorite").is_none(),
        "no slot without a drag"
    );

    // "one" onto the left edge of b: a mark, and it goes before b. One sign at a time: the
    // "Add to favorites" slot steps aside (the dragged chip says what the drop does).
    start_row_drag(cx, &view, 0);
    let edge = left_edge(cx, "tile-slot-1");
    move_to(cx, edge);
    move_to(cx, edge + point(px(1.), px(0.)));
    assert!(
        cx.debug_bounds("pin-insertion-mark").is_some(),
        "the mark shows where"
    );
    assert!(
        cx.debug_bounds("tile-add-favorite").is_none(),
        "no second sign"
    );
    release_at(cx, edge + point(px(1.), px(0.)), Modifiers::none());
    assert_eq!(
        favorites(cx),
        Some(vec![p(r"C:\a"), p(r"C:\f\one"), p(r"C:\b"), p(r"C:\c")])
    );
    assert!(shell.ops().is_empty(), "nothing moved into b");
    assert!(cx.debug_bounds("tile-add-favorite").is_none());

    // The middle of a tile still drops into its folder.
    start_row_drag(cx, &view, 1);
    let middle = cx.debug_bounds("tile-slot-0").unwrap().center();
    move_to(cx, middle);
    assert!(cx.debug_bounds("pin-insertion-mark").is_none());
    release_at(cx, middle, Modifiers::none());
    wait_shell("move", || !shell.ops().is_empty());
    assert_eq!(
        shell.ops()[0],
        FileOp::Move {
            sources: vec![p(r"C:\f\two")],
            dest: p(r"C:\a"),
        }
    );
    assert_eq!(favorites(cx).map(|f| f.len()), Some(4));

    // A file gets no mark and no slot; dropped beside the tiles it does nothing.
    start_row_drag(cx, &view, 2);
    let edge = left_edge(cx, "tile-slot-1");
    move_to(cx, edge);
    assert!(
        cx.debug_bounds("pin-insertion-mark").is_none(),
        "files are not added"
    );
    assert!(cx.debug_bounds("tile-add-favorite").is_none());
    let grid = cx.debug_bounds("pin-tiles").unwrap();
    let last = cx.debug_bounds("tile-slot-3").unwrap();
    let beside = point(grid.right() - px(4.), last.center().y);
    release_at(cx, beside, Modifiers::none());
    assert_eq!(shell.ops().len(), 1, "the file stayed");
    assert_eq!(favorites(cx).map(|f| f.len()), Some(4));

    // A tab (on C:\t) onto the right half of the first tile: after it.
    let at = ws.update(cx, |ws, _| ws.tab_views().count());
    ws.update_in(cx, |ws, window, cx| {
        ws.open_tab(p(r"C:\t"), at, false, window, cx);
    });
    cx.run_until_parked();
    start_tab_drag(cx, "tab-1");
    let tile = cx.debug_bounds("tile-slot-0").unwrap();
    let right = point(tile.right() - px(6.), tile.center().y);
    move_to(cx, right);
    assert!(cx.debug_bounds("pin-insertion-mark").is_some());
    release_at(cx, right, Modifiers::none());
    assert_eq!(
        favorites(cx),
        Some(vec![
            p(r"C:\a"),
            p(r"C:\t"),
            p(r"C:\f\one"),
            p(r"C:\b"),
            p(r"C:\c")
        ])
    );
    assert_eq!(
        ws.update(cx, |ws, cx| tab_paths(ws, cx)),
        [Some(p(r"C:\f")), Some(p(r"C:\t"))],
        "the tab stays where it was"
    );
}

/// A folder from Explorer dropped on the "Add to favorites" slot is added, once the background
/// check has found it is one: until then nothing offers to add it (the drop policy doesn't
/// promise an insertion the drop may not do). A folder together with a file adds nothing.
#[gpui::test]
fn folders_from_explorer_dropped_on_the_favorites_are_added(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\f", vec![dir("two"), file("x.txt", 1)]);
    for dir in [r"C:\a", r"C:\f\two"] {
        fs.insert_many(dir, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\f");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "f", loaded(r"C:\f"));
    with_settings(cx, |s| s.favorites = Some(vec![p(r"C:\a")]));

    // A folder and a file: checked, nothing offers to add them.
    let grid = cx.debug_bounds("pin-tiles").unwrap();
    explorer_drag(cx, &[r"C:\f\two", r"C:\f\x.txt"], grid.center());
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(10));
        explorer_move(cx, grid.center());
    }
    assert!(
        cx.debug_bounds("tile-add-favorite").is_none(),
        "a file among them: nothing to add"
    );
    cx.simulate_event(FileDropEvent::Exited);
    cx.run_until_parked();

    // The folder alone: once checked, the slot shows, and it is added there.
    let paths = ExternalPaths(vec![p(r"C:\f\two")].into());
    cx.simulate_event(FileDropEvent::Entered {
        position: grid.center(),
        paths,
    });
    cx.run_until_parked();
    let deadline = Instant::now() + Duration::from_secs(20);
    let slot = loop {
        explorer_move(cx, grid.center());
        if let Some(slot) = cx.debug_bounds("tile-add-favorite") {
            break slot.center();
        }
        assert!(Instant::now() < deadline, "the slot shows once checked");
        std::thread::sleep(Duration::from_millis(5));
    };
    cx.simulate_event(FileDropEvent::Pending { position: slot });
    cx.run_until_parked();
    cx.simulate_event(FileDropEvent::Pending {
        position: slot + point(px(1.), px(0.)),
    });
    cx.run_until_parked();
    cx.simulate_event(FileDropEvent::Submit {
        position: slot + point(px(1.), px(0.)),
    });
    let deadline = Instant::now() + Duration::from_secs(20);
    while favorites(cx).map_or(0, |f| f.len()) < 2 {
        assert!(Instant::now() < deadline, "the folder should be added");
        cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        favorites(cx).and_then(|f| f.last().cloned()),
        Some(p(r"C:\f\two"))
    );
    assert_eq!(favorites(cx).map(|f| f.len()), Some(2));
}

/// A folder dragged onto the "Pinned" heading goes first in the list; onto the lower edge of a
/// pinned row, below it.
#[gpui::test]
fn folders_dragged_onto_the_pinned_list_are_pinned_there(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\f", vec![dir("one"), dir("two")]);
    for dir in [r"C:\a", r"C:\f\one", r"C:\f\two", r"C:\p"] {
        fs.insert_many(dir, 1);
    }
    let shell = Arc::new(FakeShell::default());
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::clone(&shell), r"C:\f");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "f", loaded(r"C:\f"));
    with_settings(cx, |s| {
        s.favorites = Some(vec![p(r"C:\a")]);
        s.pinned = vec![p(r"C:\p")];
    });
    let pinned = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| SettingsStore::global(cx).read(cx).settings.pinned.clone())
    };

    start_row_drag(cx, &view, 0);
    let head = cx.debug_bounds("pin-list-label").unwrap().center();
    move_to(cx, head);
    move_to(cx, head + point(px(1.), px(0.)));
    assert!(cx.debug_bounds("pin-insertion-mark").is_some());
    release_at(cx, head + point(px(1.), px(0.)), Modifiers::none());
    assert_eq!(pinned(cx), [in_f("one"), p(r"C:\p")]);

    start_row_drag(cx, &view, 1);
    let row = cx.debug_bounds("pin-row-1").expect("the second pinned row");
    let low = point(row.center().x, row.bottom() - px(2.));
    move_to(cx, low);
    move_to(cx, low + point(px(1.), px(0.)));
    release_at(cx, low + point(px(1.), px(0.)), Modifiers::none());
    assert_eq!(pinned(cx), [in_f("one"), p(r"C:\p"), in_f("two")]);
    assert!(
        shell.ops().is_empty(),
        "nothing moved into the pinned folders"
    );
    assert_eq!(favorites(cx), Some(vec![p(r"C:\a")]));
}

/// Starts a drag of `paths` from Explorer at `at` and moves it a little, so the favorites report
/// where it would go in.
fn explorer_drag(cx: &mut VisualTestContext, paths: &[&str], at: Point<gpui::Pixels>) {
    let paths = ExternalPaths(paths.iter().map(|p| PathBuf::from(*p)).collect());
    cx.simulate_event(FileDropEvent::Entered {
        position: at,
        paths,
    });
    cx.run_until_parked();
    explorer_move(cx, at);
    explorer_move(cx, at + point(px(1.), px(0.)));
}

fn explorer_move(cx: &mut VisualTestContext, at: Point<gpui::Pixels>) {
    cx.simulate_event(FileDropEvent::Pending { position: at });
    cx.run_until_parked();
}

/// Waits, without moving the drag, until the hover check has answered "no folders": the
/// insertion mark and the "Add to favorites" slot are both gone.
fn wait_for_no_mark(cx: &mut VisualTestContext) {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        cx.run_until_parked();
        if cx.debug_bounds("pin-insertion-mark").is_none()
            && cx.debug_bounds("tile-add-favorite").is_none()
        {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "the mark and the slot should go once no path is a folder"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Files dragged in from Explorer are not favorites. Dropped on the edge of a tile they are moved
/// into its folder as on its middle, during the drop: before the hover check has answered, or once
/// it has shown there is no folder among them.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "Windows drive letters")]
fn files_from_explorer_dropped_on_a_tile_edge_go_into_it(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\f", vec![file("x.txt", 1), file("y.txt", 1)]);
    for dir in [r"C:\a", r"C:\b", r"C:\c"] {
        fs.insert_many(dir, 1);
    }
    let shell = Arc::new(FakeShell::default());
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::clone(&shell), r"C:\f");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "f", loaded(r"C:\f"));
    with_settings(cx, |s| {
        s.favorites = Some(vec![p(r"C:\a"), p(r"C:\b"), p(r"C:\c")]);
    });

    // Let go on the edge without waiting for the hover check.
    let edge = left_edge(cx, "tile-slot-1");
    explorer_drag(cx, &[r"C:\f\x.txt"], edge);
    cx.simulate_event(FileDropEvent::Submit {
        position: edge + point(px(1.), px(0.)),
    });
    wait_shell_in(cx, "move", || !shell.ops().is_empty());
    assert_eq!(
        shell.ops()[0],
        FileOp::Move {
            sources: vec![p(r"C:\f\x.txt")],
            dest: p(r"C:\b"),
        }
    );
    assert_eq!(
        favorites(cx),
        Some(vec![p(r"C:\a"), p(r"C:\b"), p(r"C:\c")]),
        "files are not added"
    );

    // The same once checked: no mark, and the whole tile takes them.
    let edge = left_edge(cx, "tile-slot-2");
    explorer_drag(cx, &[r"C:\f\y.txt"], edge);
    wait_for_no_mark(cx);
    assert!(
        cx.debug_bounds("tile-add-favorite").is_none(),
        "nothing to add, no slot"
    );
    cx.simulate_event(FileDropEvent::Submit {
        position: edge + point(px(1.), px(0.)),
    });
    wait_shell_in(cx, "second move", || shell.ops().len() > 1);
    assert_eq!(
        shell.ops()[1],
        FileOp::Move {
            sources: vec![p(r"C:\f\y.txt")],
            dest: p(r"C:\c"),
        }
    );
    assert_eq!(favorites(cx).map(|f| f.len()), Some(3));
}

/// The same on the pinned list: the top edge of a row takes files into its folder.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "Windows drive letters")]
fn files_from_explorer_dropped_on_a_pinned_row_edge_go_into_it(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\f", vec![file("x.txt", 1)]);
    for dir in [r"C:\a", r"C:\p"] {
        fs.insert_many(dir, 1);
    }
    let shell = Arc::new(FakeShell::default());
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::clone(&shell), r"C:\f");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "f", loaded(r"C:\f"));
    with_settings(cx, |s| {
        s.favorites = Some(vec![p(r"C:\a")]);
        s.pinned = vec![p(r"C:\p")];
    });

    let row = cx.debug_bounds("pin-row-0").expect("the pinned row");
    let top = point(row.center().x, row.top() + px(2.));
    explorer_drag(cx, &[r"C:\f\x.txt"], top);
    wait_for_no_mark(cx);
    cx.simulate_event(FileDropEvent::Submit {
        position: top + point(px(1.), px(0.)),
    });
    wait_shell_in(cx, "move", || !shell.ops().is_empty());
    assert_eq!(
        shell.ops()[0],
        FileOp::Move {
            sources: vec![p(r"C:\f\x.txt")],
            dest: p(r"C:\p"),
        }
    );
    let pinned = cx.update(|_, cx| SettingsStore::global(cx).read(cx).settings.pinned.clone());
    assert_eq!(pinned, [p(r"C:\p")]);
}

/// #1444: a program from Explorer goes in the pinned list where the mark shows, once the check has
/// told it from a folder.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "Windows drive letters")]
fn a_program_from_explorer_is_added_to_the_pinned_list(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\f", vec![file("tool.exe", 1)]);
    for dir in [r"C:\a", r"C:\p"] {
        fs.insert_many(dir, 1);
    }
    let shell = Arc::new(FakeShell::default());
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::clone(&shell), r"C:\f");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "f", loaded(r"C:\f"));
    with_settings(cx, |s| {
        s.favorites = Some(vec![p(r"C:\a")]);
        s.pinned = vec![p(r"C:\p")];
    });
    let row = cx.debug_bounds("pin-row-0").expect("the pinned row");
    let top = point(row.center().x, row.top() + px(2.));
    explorer_drag(cx, &[r"C:\f\tool.exe"], top);
    let adds = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            crate::explorer::hovered_at(window.mouse_position(), cx).is_some_and(|p| {
                p.decision.label == Some(crate::explorer::drop_policy::Label::AddFavorite)
            })
        })
    };
    let deadline = Instant::now() + Duration::from_secs(20);
    // The check runs on its own thread.
    while !adds(cx) {
        assert!(Instant::now() < deadline, "the list offers to add it");
        std::thread::sleep(Duration::from_millis(5));
        explorer_move(cx, top);
    }
    cx.simulate_event(FileDropEvent::Submit { position: top });
    let pinned = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let s = &SettingsStore::global(cx).read(cx).settings;
            (s.pinned.clone(), s.favorite_files.clone())
        })
    };
    while pinned(cx).0.len() < 2 {
        assert!(Instant::now() < deadline, "the program should be added");
        cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        pinned(cx),
        (
            vec![p(r"C:\f\tool.exe"), p(r"C:\p")],
            vec![p(r"C:\f\tool.exe")]
        )
    );
    assert!(shell.ops().is_empty(), "nothing is moved");
}

/// Folders from Explorer keep their insertion mark after the check and are added where it shows.
/// Among files they aren't added: the drop at the edge goes into the tile's folder, as on its
/// middle (the drop policy adds only when every item is a folder).
#[gpui::test]
#[cfg_attr(not(windows), ignore = "Windows drive letters")]
fn folders_from_explorer_dropped_on_a_tile_edge_are_still_added(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\f", vec![dir("one"), dir("two"), file("x.txt", 1)]);
    for dir in [r"C:\a", r"C:\b", r"C:\f\one", r"C:\f\two"] {
        fs.insert_many(dir, 1);
    }
    let shell = Arc::new(FakeShell::default());
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::clone(&shell), r"C:\f");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "f", loaded(r"C:\f"));
    with_settings(cx, |s| s.favorites = Some(vec![p(r"C:\a"), p(r"C:\b")]));

    let added = |cx: &mut VisualTestContext, n: usize| {
        let deadline = Instant::now() + Duration::from_secs(20);
        while favorites(cx).map_or(0, |f| f.len()) < n {
            assert!(Instant::now() < deadline, "the folder should be added");
            cx.run_until_parked();
            std::thread::sleep(Duration::from_millis(5));
        }
    };

    // A folder: given time to be checked, the mark still shows.
    let edge = left_edge(cx, "tile-slot-1");
    explorer_drag(cx, &[r"C:\f\one"], edge);
    let deadline = Instant::now() + Duration::from_secs(20);
    while cx.debug_bounds("pin-insertion-mark").is_none() {
        assert!(Instant::now() < deadline, "the tiles offer to add it");
        std::thread::sleep(Duration::from_millis(10));
        explorer_move(cx, edge);
    }
    cx.simulate_event(FileDropEvent::Submit {
        position: edge + point(px(1.), px(0.)),
    });
    added(cx, 3);
    assert_eq!(
        favorites(cx),
        Some(vec![p(r"C:\a"), p(r"C:\f\one"), p(r"C:\b")])
    );

    assert!(shell.ops().is_empty(), "nothing moved into a folder");

    // A folder and a file: no mark, and they go into the tile's folder.
    let edge = left_edge(cx, "tile-slot-1");
    explorer_drag(cx, &[r"C:\f\two", r"C:\f\x.txt"], edge);
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(10));
        explorer_move(cx, edge);
    }
    assert!(cx.debug_bounds("pin-insertion-mark").is_none());
    cx.simulate_event(FileDropEvent::Submit {
        position: edge + point(px(1.), px(0.)),
    });
    wait_shell_in(cx, "move", || !shell.ops().is_empty());
    assert_eq!(
        shell.ops()[0],
        FileOp::Move {
            sources: vec![p(r"C:\f\two"), p(r"C:\f\x.txt")],
            dest: p(r"C:\f\one"),
        }
    );
    assert_eq!(favorites(cx).map(|f| f.len()), Some(3), "nothing added");
}

/// Files let go on the Recycle Bin's row are recycled, with Shift deleted permanently after the
/// usual confirm. A section of its own since 0.13 (#1026), it adds nothing to the favorites.
#[gpui::test]
fn files_dropped_on_the_recycle_bin_are_recycled(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\f", vec![dir("one"), file("x.txt", 1)]);
    for dir in [r"C:\a", r"C:\f\one"] {
        fs.insert_many(dir, 1);
    }
    let shell = Arc::new(FakeShell::default());
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::clone(&shell), r"C:\f");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "f", loaded(r"C:\f"));
    with_settings(cx, |s| {
        s.favorites = Some(vec![p(r"C:\a")]);
        s.recycle_pinned = true;
    });

    // x.txt onto the middle of the row: recycled.
    start_row_drag(cx, &view, 1);
    let bin = cx
        .debug_bounds("open-recycle")
        .expect("the Recycle Bin is drawn");
    move_to(cx, bin.center());
    release_at(cx, bin.center() + point(px(1.), px(0.)), Modifiers::none());
    wait_shell("recycle", || !shell.ops().is_empty());
    assert_eq!(
        shell.ops()[0],
        FileOp::Delete {
            paths: vec![in_f("x.txt")],
            recycle: true,
        }
    );
}

/// Esc while a tab is dragged puts the tabs back in the order they had when it started.
#[gpui::test]
fn esc_puts_dragged_tabs_back(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    for dir in [r"C:\a", r"C:\b", r"C:\c"] {
        fs.insert_many(dir, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\a");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "a", loaded(r"C:\a"));
    open_tabs(&ws, cx, &[r"C:\b", r"C:\c"]);
    cx.run_until_parked();
    let order = |cx: &mut VisualTestContext| ws.update(cx, |ws, cx| tab_paths(ws, cx));
    let before = order(cx);

    // The first tab past the second one's middle: moved there live.
    start_tab_drag(cx, "tab-0");
    let second = cx.debug_bounds("tab-1").unwrap();
    let past = point(second.right() - px(2.), second.bottom() - px(2.));
    move_to(cx, past);
    move_to(cx, past + point(px(1.), px(0.)));
    assert_ne!(order(cx), before, "reordered while dragged");

    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    cx.update(|_, cx| assert!(!cx.has_active_drag()));
    assert_eq!(order(cx), before, "back as it was");
}

/// A tab dragged onto the other pane's tab moves there, at that tab's place, keeping its
/// Explorer; the source pane keeps its other tabs.
#[gpui::test]
fn a_tab_dragged_onto_the_other_panes_tab_moves_there(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    for dir in [r"C:\a", r"C:\b", r"C:\c"] {
        fs.insert_many(dir, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\a");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "a", loaded(r"C:\a"));
    open_tabs(&ws, cx, &[r"C:\b"]);
    // The right pane starts on C:\c.
    let right = ws.update(cx, |ws, _| ws.pane_views()[1].clone());
    right.update(cx, |e, cx| e.navigate(p(r"C:\c"), NavKind::New, cx));
    wait_until(cx, &right, "c", loaded(r"C:\c"));
    cx.run_until_parked();

    // Left tabs are rows 0-1 in the snapshot, the right pane's tab is row 2.
    start_tab_drag(cx, "tab-0");
    let target = cx.debug_bounds("tab-2").expect("the other pane's tab");
    release_at(
        cx,
        point(target.left() + px(4.), target.center().y),
        Modifiers::none(),
    );
    ws.update(cx, |ws, cx| {
        assert_eq!(
            all_pane_paths(ws, cx),
            [vec![p(r"C:\b")], vec![p(r"C:\a"), p(r"C:\c")]],
            "a moved into the right pane, at c's place"
        );
        assert_eq!(ws.focused_pane(), 1, "the pane it moved to takes focus");
        assert_eq!(ws.active_ix(), 0);
    });
}

/// A tab let go over the other pane's list lands at the end of that pane's tabs.
#[gpui::test]
fn a_tab_dragged_over_the_other_pane_moves_there(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    for dir in [r"C:\a", r"C:\b", r"C:\c"] {
        fs.insert_many(dir, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\a");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "a", loaded(r"C:\a"));
    open_tabs(&ws, cx, &[r"C:\b"]);
    let right = ws.update(cx, |ws, _| ws.pane_views()[1].clone());
    right.update(cx, |e, cx| e.navigate(p(r"C:\c"), NavKind::New, cx));
    wait_until(cx, &right, "c", loaded(r"C:\c"));
    cx.run_until_parked();

    start_tab_drag(cx, "tab-1");
    let target = cx.debug_bounds("tab-2").expect("the other pane's tab");
    let over_list = point(target.center().x, target.bottom() + px(200.));
    release_at(cx, over_list, Modifiers::none());
    ws.update(cx, |ws, cx| {
        assert_eq!(
            all_pane_paths(ws, cx),
            [vec![p(r"C:\a")], vec![p(r"C:\c"), p(r"C:\b")]],
            "b moved into the right pane, at its end"
        );
    });
}

/// Esc over the other pane cancels the whole drag: nothing has moved panes live, and the live
/// reorder within the source pane is put back too.
#[gpui::test]
fn esc_over_the_other_pane_cancels_the_drag(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    for dir in [r"C:\a", r"C:\b", r"C:\c"] {
        fs.insert_many(dir, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\a");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "a", loaded(r"C:\a"));
    open_tabs(&ws, cx, &[r"C:\b"]);
    let right = ws.update(cx, |ws, _| ws.pane_views()[1].clone());
    right.update(cx, |e, cx| e.navigate(p(r"C:\c"), NavKind::New, cx));
    wait_until(cx, &right, "c", loaded(r"C:\c"));
    cx.run_until_parked();

    start_tab_drag(cx, "tab-0");
    // Reorder live within the left pane, then hover the other pane.
    let second = cx.debug_bounds("tab-1").unwrap();
    move_to(cx, point(second.right() - px(2.), second.center().y));
    let target = cx.debug_bounds("tab-2").expect("the other pane's tab");
    move_to(cx, point(target.center().x, target.bottom() + px(120.)));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    cx.update(|_, cx| assert!(!cx.has_active_drag()));
    ws.update(cx, |ws, cx| {
        assert_eq!(
            all_pane_paths(ws, cx),
            [vec![p(r"C:\a"), p(r"C:\b")], vec![p(r"C:\c")]],
            "everything back as it was"
        );
    });
}

/// A pinned tab dragged past the pinned group is unpinned there, which takes its name; Esc brings
/// both back. (Upstream drags below the group in the sidebar; here the tab bar is horizontal, so
/// the drag goes past the next tab's right edge.)
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn esc_puts_a_dragged_pinned_tabs_name_back(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    for dir in [r"C:\a", r"C:\b"] {
        fs.insert_many(dir, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\a");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "a", loaded(r"C:\a"));
    open_tabs(&ws, cx, &[r"C:\b"]);
    ws.update(cx, |ws, cx| ws.toggle_pin(0, cx));
    cx.run_until_parked();
    side_menus::run_tab_menu(cx, 0, &t!("menu.rename"));
    cx.simulate_input("Docs");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(tab_names(cx), ["Docs", "b"]);

    start_tab_drag(cx, "tab-0");
    let second = cx.debug_bounds("tab-1").unwrap();
    let past = point(second.right() - px(2.), second.center().y);
    move_to(cx, past);
    move_to(cx, past + point(px(1.), px(0.)));
    let pinned = |cx: &mut VisualTestContext| ws.update(cx, |ws, cx| pinned_tabs(ws, cx));
    assert_eq!(pinned(cx), [false, false], "unpinned while dragged");

    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(pinned(cx), [true, false]);
    assert_eq!(tab_names(cx), ["Docs", "b"]);
}

/// What a program extracted to the temp folder for the drag (7-Zip and others delete it once the
/// drop returns) is never added to the favorites (#13): nothing offers to add it, and let go on
/// the Favorites heading it is left alone. A folder from elsewhere is still added there.
#[gpui::test]
fn folders_from_the_temp_folder_are_not_added(cx: &mut TestAppContext) {
    let extracted = std::env::temp_dir().join("7zE5D0C");
    let photos = extracted.join("photos").to_string_lossy().into_owned();
    let fs = FakeFs::new();
    fs.insert_dir(extracted.clone(), vec![dir("photos")]);
    fs.insert_many(extracted.join("photos"), 1);
    fs.insert_dir(r"C:\f", vec![dir("two")]);
    for dir in [r"C:\a", r"C:\f\two", r"C:\p"] {
        fs.insert_many(dir, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\f");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "f", loaded(r"C:\f"));
    with_settings(cx, |s| {
        s.favorites = Some(vec![p(r"C:\a")]);
        s.pinned = vec![p(r"C:\p")];
    });
    let pinned = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| SettingsStore::global(cx).read(cx).settings.pinned.clone())
    };
    let head = cx
        .debug_bounds("pin-list-label")
        .expect("the Favorites heading")
        .center();

    // Given time to be checked: still no mark, and let go there nothing is added.
    explorer_drag(cx, &[photos.as_str()], head);
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(10));
        explorer_move(cx, head);
    }
    assert!(
        cx.debug_bounds("pin-insertion-mark").is_none(),
        "nothing offers to add it"
    );
    cx.simulate_event(FileDropEvent::Submit {
        position: head + point(px(1.), px(0.)),
    });
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(10));
        cx.run_until_parked();
    }
    assert_eq!(pinned(cx), [p(r"C:\p")]);
    assert_eq!(favorites(cx), Some(vec![p(r"C:\a")]));

    // A folder from elsewhere goes first in the list.
    explorer_drag(cx, &[r"C:\f\two"], head);
    let deadline = Instant::now() + Duration::from_secs(20);
    while cx.debug_bounds("pin-insertion-mark").is_none() {
        assert!(Instant::now() < deadline, "the list offers to add it");
        std::thread::sleep(Duration::from_millis(10));
        explorer_move(cx, head);
    }
    cx.simulate_event(FileDropEvent::Submit {
        position: head + point(px(1.), px(0.)),
    });
    let deadline = Instant::now() + Duration::from_secs(20);
    while pinned(cx).len() < 2 {
        assert!(Instant::now() < deadline, "the folder should be added");
        cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(pinned(cx), [p(r"C:\f\two"), p(r"C:\p")]);
}

/// A tab let go over a page column lands at the end of that pane's tabs (stage 5
/// step 5): the page's own tab stays behind it, and that pane takes the focus.
#[gpui::test]
fn a_tab_dropped_on_a_page_column_moves_to_that_panes_end(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    for dir in [r"C:\a", r"C:\b", r"C:\c"] {
        fs.insert_many(dir, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\a");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "a", loaded(r"C:\a"));
    open_tabs(&ws, cx, &[r"C:\b"]);
    let right = ws.update(cx, |ws, _| ws.pane_views()[1].clone());
    right.update(cx, |e, cx| e.navigate(p(r"C:\c"), NavKind::New, cx));
    wait_until(cx, &right, "c", loaded(r"C:\c"));
    // Home over the right pane's tab.
    ws.update_in(cx, |ws, window, cx| ws.activate_side(1, window, cx));
    open_home(cx, false);
    cx.run_until_parked();
    assert!(cx.debug_bounds("home-path-row").is_some(), "Home is shown");

    // Drag the left pane's b tab over the Home page and let go there.
    start_tab_drag(cx, "tab-1");
    let target = cx.debug_bounds("tab-2").expect("the right pane's tab");
    let over_page = point(target.center().x, target.bottom() + px(200.));
    release_at(cx, over_page, gpui::Modifiers::none());
    ws.update(cx, |ws, cx| {
        assert_eq!(
            all_pane_paths(ws, cx),
            [vec![p(r"C:\a")], vec![p(r"C:\c"), p(r"C:\b")]],
            "b landed at the end of the right pane, after the tab showing Home"
        );
        assert_eq!(ws.focused_pane(), 1, "that pane takes the focus");
    });
    // The Home tab is still there behind the moved one (the snapshot saves it as
    // the first right-pane tab showing Home).
    let snapshot = ws.update(cx, |ws, cx| ws.session_snapshot(cx));
    assert!(
        snapshot.panes[1].tabs[0].home,
        "the Home tab survived the drop: {snapshot:?}"
    );
}

/// Files still drag in the other pane while a page is shown in this one, and a
/// file let go over the page itself goes nowhere (stage 5 step 5): pages take
/// no file drops.
#[gpui::test]
fn files_drag_in_the_other_pane_while_settings_is_shown(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\l", vec![]);
    fs.insert_dir(r"C:\r", vec![dir("sub"), file("a.txt", 1)]);
    fs.insert_dir(r"C:\r\sub", vec![]);
    let shell = Arc::new(FakeShell::default());
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::clone(&shell), r"C:\l");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "l", loaded(r"C:\l"));
    let right = ws.update(cx, |ws, _| ws.pane_views()[1].clone());
    right.update(cx, |e, cx| e.navigate(p(r"C:\r"), NavKind::New, cx));
    wait_until(cx, &right, "r", loaded(r"C:\r"));
    // Settings over the left pane (the focused one); the right pane stays a folder.
    cx.dispatch_action(crate::workspace::OpenSettings);
    cx.run_until_parked();
    assert!(
        read_settings(&ws, cx, |_, _| ()).is_some(),
        "Settings is shown in the left column"
    );

    // a.txt (row 1, after the sub folder) let go over the Settings page: nothing happens.
    start_row_drag(cx, &right, 1);
    let strip = cx.debug_bounds("tab-strip-0").expect("the left pane's strip");
    release_at(
        cx,
        point(strip.center().x, strip.bottom() + px(200.)),
        Modifiers::none(),
    );
    assert!(shell.ops().is_empty(), "no file drop on a page: {:?}", shell.ops());

    // The same file onto the sub folder in its own pane: moved, page still up.
    start_row_drag(cx, &right, 1);
    let (bounds, height) = right.update(cx, |v, _| (v.list_bounds_for_test(), v.row_height()));
    let sub = point(bounds.left() + px(60.), bounds.top() + height * 0.5);
    release_at(cx, sub, Modifiers::none());
    wait_shell("move", || !shell.ops().is_empty());
    // The drag started in the unfocused pane, so the drop policy takes it as a
    // copy into the folder rather than a move within it; either way a.txt
    // landed in sub, which is the operability being proved here.
    let ops = shell.ops();
    let (sources, dest) = match &ops[0] {
        FileOp::Move { sources, dest } => (sources, dest),
        FileOp::Copy { sources, dest } => (sources, dest),
        other => panic!("unexpected op {other:?}"),
    };
    assert_eq!(dest, &PathBuf::from(r"C:\r").join("sub"));
    assert_eq!(sources.len(), 1);
    assert!(
        sources[0].display().to_string().ends_with("a.txt"),
        "{sources:?}"
    );
    assert!(
        read_settings(&ws, cx, |_, _| ()).is_some(),
        "Settings is still shown in the left column"
    );
}
