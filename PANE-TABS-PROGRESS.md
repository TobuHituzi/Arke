# Pane-tabs prototype progress

Base: bed81cd (v0.13.1), branch `pane-tabs`. Design canon:
`/mnt/ssd4tb/muse-projects/arke-pane-tabs-research-20261216.md` §4–§5 and brief
`/mnt/ssd4tb/muse-projects/arke-ember-brief.md`.

Model: `Workspace { panes: [PaneGroup; 2], focused, ratio, synced, compare }`,
`PaneGroup { tabs: Vec<Tab>, active }`, new `Tab` = old `Pane` + id/pinned/name.
Fixed 2 panes, always visible (stage 2). Pages render in their owning pane's column,
fitted to half width, with the focus ring, preview and drop behavior of stage 5
complete (steps 1–5, below).
Last tab in a pane: closing it replaces it with a home-folder tab in that pane;
the window only closes when the last tab of *both* panes is closed (existing
`LastTabAction` then applies). Sidebar vertical tabs, title-bar tabs and
tear-off are disabled (settings values kept, ignored in rendering, stage 2+).

## Environment note (Linux baseline)

This box has no `cc`. Baseline was verified with zig-cc as `cc`
(`zig cc`, `--target` rewritten to zig triples), dev libraries extracted from
`.deb`s under `/tmp/opencode/root` (PKG_CONFIG_PATH), and `ARKE_UNPORTED=1`
(the app's own build.rs escape hatch for non-Windows). Helpers live in
`/tmp/opencode/cargo-env.sh` / `/tmp/opencode/check.sh` and are deleted again
after the work (per global /tmp rule); the extracted root is rebuildable from
`apt-get download` of the *-dev packages.

## Stage 0 — baseline (done)

- `cargo check -p arke-app` passes on Linux with the above env (28.8s first
  build, then incremental).
- No code changes.

## Stage 1 — model inversion + session v2 (in progress)

- New `Tab`/`PaneGroup`, `Workspace.panes[2]` + `focused` + window
  `ratio`/`synced`/`compare`; `locate` now `(side, ix)`; pinned = per-pane
  prefix; close-* scoped per pane; Ctrl+W last-tab rule above.
- Session/workspace v2 (`panes[2]` with per-group `active`, `focused_pane`,
  `ratio`, `synced`) + migration reading the old form per report §4.3;
  `snapshot`/`session_matches` rewritten together.
- Rendering initially: focused pane full-width (allowed by the brief); the
  other pane's active tab still gets correct `PaneInfo` from `sync_panes`.
- Tear-off/window tab move disabled (drop outside cancels the drag);
  title-bar tabs and vertical tabs forced off (`tabs_in_title` = false,
  `horizontal_tabs` = true) so settings values are ignored in rendering.

### Stage 1 results (done)

- Model inverted throughout `workspace/` (+ `settings.rs`, `saved_workspaces.rs`, `api.rs`
  shim, `palette.rs` target, `session.rs` untouched): `locate` is `(side, ix)`, pinned is a
  per-pane prefix, close-others/right/all/duplicates are pane-scoped, sync/compare are
  window-level, Ctrl+W follows the last-tab rule documented at the top. `render_panes` still
  draws only the focused pane (stage 2 draws both); `sync_panes` already fills both panes'
  `PaneInfo` (split=true, peer=other pane, share=ratio/1-ratio, shared preview follows the
  focused pane).
- Session v2 written (`panes[2]`, `focused_pane`, `ratio`, `synced`); migration reads the old
  form per §4.3 (right group's tabs unpinned, empty right group gets a tab on the left group's
  last folder). `snapshot`/`session_matches` rewritten together and agree (debug_assert in
  `save_session_if_changed` passes in tests). `workspaces.json` is FILE_VERSION 2, v1 entries
  migrate on load. Per-tab unknown keys: kept for v2 by (pane, path); dropped when migrating a
  legacy tab (as the report allows).
- Tear-off disabled: releasing a tab drag outside the window cancels it (origin restored);
  `tabghost` never shows. `tabs_in_title` forced false and `horizontal_tabs` forced true
  (vertical tabs/title-bar tabs ignore their settings values). The file menu's
  Copy/Move-to-other-pane items gained access keys (`access.copy_to_peer` = Y,
  `access.move_to_peer` = V in all locales; letters are English-chosen placeholders).
- Tests: helpers (`tab_views` = focused pane, `pane_views` = both panes' active views,
  `split_to` = navigate+focus the other pane) updated; `cargo check -p arke-app` and
  `--tests` pass. Subsets run serially (`--test-threads=1`; upstream uses nextest per-process,
  and a few tests are process-global-sensitive): settings/saved_workspaces, keyboard_reach
  (all), tabs (51 pass, 37 ignored on Linux, 1 deferred to stage 2:
  `split_panes_show_the_type_column_when_there_is_room`), tabs_and_panes, startup, windows,
  workspaces_more, tab_menu, tab_strip, integration_api, sidebar_keys (ignored on Linux),
  tab_drag (tear-off tests replaced by a cancel test). Cold-start tests
  (`tests::startup::*cold_start*`) pass one-per-process; in a single shared process the
  process-start claim is taken by whichever runs first.
- Known gaps at stage 1: only the focused pane is drawn; no cross-pane tab drag yet (stage 3);
  `Strip` state is still single (stage 2); API `tabs` is the focused-pane shim (stage 6 adds
  `panes`); `sidebar_keys`/`tabs_and_panes` Windows-only tests were updated by reading, not
  executed here.

### Stage 2 — two panes always drawn (done)

- `render_pane_area` draws both pane columns at `Workspace.ratio` with the divider gutter
  between them (double-click resets to 50/50, drag clamps to `pane_min`), each column with its
  own tab strip (`strip: [Strip; 2]`, per-pane scroll/hover/hold/reveal; ids and debug
  selectors are per-pane: `tab-strip-0/1`, `tab-strip-tabs-0/1`) and the shared preview at the
  right end following the focused pane. Opening in the other pane slides its tab in (the old
  split cue).
- Strip row end: "+" per pane (focuses that pane, then opens the palette); the workspace
  label/button and layout button only in the left strip. The glide highlight belongs to the
  focused strip; each pane's active tab is highlighted in its own strip
  (`TabRow.active`).
- Title-bar and vertical tab rendering stays forced off (`tabs_in_title` = false,
  `horizontal_tabs` = true; their settings values are kept and the layout editor still writes
  them, with no rendering effect). The editor no longer offers the sidebar Tabs piece.
- Per-pane debug selectors that used to collide across panes are focused-only (`path-bar`,
  `back`, `forward`, `refresh`, `up`, `pane-row`, `pane-nav`): tests read them as the focused
  pane's, as before. `pane.split` is now always true, so the view switcher is always folded
  into the view-options button (pre-existing split behavior in `explorer/view/context_bar.rs`).
- Tests: `tests/title_bar_tabs.rs` deleted (mode gone); vertical-tabs tests deleted
  (heading/new-tab-in-heading, sidebar tab list sizing/stack, places-height divider, editor
  tab-strip-to-title-bar); top_bar widths adjusted to half-window panes; the type-column test
  un-ignored and passing. Subsets green: tabs, top_bar, dividers, tab_strip, preview_pane,
  edit_layout, favorites, keyboard_reach.

### Stage 3 — cross-pane tab drag (done)

- Dragging a tab over the other pane highlights that pane's list area as a drop zone
  (`tabs.drop_other_pane`); letting go there moves the tab to the end of that pane's tabs.
  Dropping it on the other pane's strip (or one of its tabs) moves it there at the cursor's
  place (slot-based `drop_index_in_pane`). Within-pane live reorder, the pin zone (now under
  the dragged tab's own pane strip), Esc restore (now across panes), and file drops onto tabs
  (folder + spring-focus of that pane) all carry over. `move_tab_between_panes` keeps the
  tab's Explorer, keeps a home tab in a source pane it empties, and clamps pinned tabs into
  the target's pinned prefix.
- Tests: three new cross-pane drag tests in `tests/tab_drag.rs` (onto the other pane's tab,
  over its list, Esc over it) pass; full tab_drag + tabs subsets green.

### Stage 4 — keyboard/focus/history (done)

- Most of stage 4 landed in stage 1: Tab stops are `List(Left), List(Right), Sidebar,
  PathBar(focused), Toolbar(focused), Search(focused)`; Ctrl+Tab/Ctrl+1..9 stay within the
  focused pane; the timeline's `pane_of`/`replay_activate` use `(side, ix)` and a switch is
  only a step within the same pane. Added here: F6/Tab first sync the focused pane to wherever
  the keyboard actually is (the other pane's toolbar/path bar take clicks without an
  `Activated`), so walks continue from the pane in use.
- `tests/sidebar_keys.rs` stop-order expectations updated for the two-list ring (those tests
  are Windows-only-ignored on this Linux box; `keyboard_reach` runs and passes in full).

### Stage 6 — integration API (done, additive)

- `state` replies now also carry `panes`: both fixed panes, each
  `{focused, active (index), tabs: [{active, location, selection?}]}`. `tabs` stays exactly
  as before (the focused pane's tabs flattened to one pane each, exactly one active tab/pane),
  so existing tools don't break. The publish key covers both panes, so a change in the
  unfocused pane republishes too. `open` still acts in the focused pane.
  `docs/integration.md` updated.

### Stage 5 step 1 — pages in pane columns (done)

- Side-aware predicates: `shows(owner)` now means the owning tab is its own pane's active
  tab (`tab_of(owner) == (side, panes[side].active)`), with `shows_at(owner, side)` beside
  it. `page_shown`/`home_open`/`settings_open`/`recycle_open`/`whats_new_open`/
  `welcome_open` and the `*_focus` helpers take a `side`: rendering passes the pane's own
  side, keyboard/sidebar/title/status paths pass `self.focused` (so a page in the other
  pane no longer hijacks GoUp/Ctrl+L/F6/swipe/sidebar "here" in the focused pane, and
  `take_shown_page` only steps aside the focused pane's page). `home_at(side)` replaces
  the focused-only `home_here`; the per-frame Home sync (places/favorites/favorite
  images, recent-removal) now covers every Home shown in either column, each from its
  owning tab's places. `hand_start_clock` is again untimed while the focused pane shows a
  page. Same-kind uniqueness (`go_to_page` switches to the tab that has the page) and the
  session format are unchanged, as is the `panes`/`tabs` integration API.
- Per-column rendering: `render_body`'s full-window page branch is gone; `pane_column`
  draws `pane_page(side)` (Settings → Recycle → Home → What's New → Welcome, as the
  window used to pick) when the pane's active tab owns a page, else its folder list, so
  the other pane stays visible and usable and both panes may show different pages at
  once. The page renders keep their own header row (title/search) but no longer draw a
  second tab strip (`tab_strip_under_bar` removed; the column draws each pane's strip)
  or window chrome (`page_caption`/`page_lead` removed; the window title row carries the
  lead and caption buttons, and the Settings panel's own caption went with them). Page
  layouts inside the column are otherwise unchanged, so they look broken at half width,
  as this step allows.
- Tests: `cargo check -p arke-app --tests` and `cargo build -p arke-app` pass.
  Serial subsets green include tabs (53 passed), windows (26), top_bar (31),
  settings_search (10), settings_reset (5), page_filter (6), tests_onboarding (16),
  recycle_bin (19), tests_home_favorites (7), integration_api (6), search (7),
  layout_entry (4), quiet_update (22), source_checks (11), workspaces_more (4),
  tabs_and_panes (3), tab_strip (4), preview_pane (2) and sidebar_home (1).
  Full lib suite under cargo-nextest (one process per test): **1631 passed, 17 failed,
  565 skipped** — every failure is a Settings/What's New page now drawn at column width
  while its internal layout still assumes window width (targets clipped outside the
  column paper, card breakpoints keyed to the window): `keyboard_reach`
  reset_settings_by_keyboard ×2, `menu_customize` ×3, `popup_menus` settings dropdowns
  ×5, `settings_page` ×4 (report copy ×2, wheel scrolling ×2), `text_input_menu` ×1 and
  `whats_new` card widths ×2. Those are steps 3–4 (half-width layouts) and step 5 (test
  updates in `tests/tabs.rs`/`keyboard_reach.rs` and the settings/whats_new groups).
  The startup cold-start tests still interfere in one shared process (pre-existing;
  they pass one-per-process under nextest).
- Known step-1 leftovers: the window title row is still the focused folder's (path bar
  and search box of the folder under a focused page show above the column; the pages'
  header search boxes duplicate them — §3/PathBoxSlot work in steps 2–3); the shared
  preview still follows the focused pane even while it shows a page, and the F6/Tab
  ring still treats a focused page as the only list stop (both step 5); Settings still
  leaves its blank strip-room row inside the panel (step 3).

### Stage 5 step 2 — Home half-width layout (done)

- The workspace now tells each drawn Home how wide its pane column is
  (`pane_width_hint(side)` in `panes.rs`, the same width `pane_column` draws at;
  `HomePage::set_available_width`, set from `render_home_page` every frame, so dragging
  the divider or resizing refits next frame). HomePage derives its padding and card
  widths from it (`sizes()`): below a 560px column the side padding halves (32→16) and
  the quick (132px) and place/drive/network (260px) cards shrink to the content width
  when the column is narrower than they are — they wrap one per row instead of running
  past the paper's edge. A wide column (a pane dragged wide, up to the 1000px content
  cap) is exactly the pre-column page. Recent rows already truncate fluidly.
- Home's header row no longer uses the window-wide `page_title_middle` slot (whose
  search inset/width, computed for the window title row, overflowed a column): it is
  the title, a flexible window-drag area, and the search box at its share of the
  column (45%, clamped 120–600px, shrinking to the header's minimum). The shared
  helper stays for Recycle/Settings until their steps. Home's path row in the paper
  now takes the split pane's path minimum (64px) like a folder pane's row, instead of
  the full-width 160px.
- Tests: `cargo check -p arke-app --tests` passes. New test
  `home_cards_fit_the_pane_column` (tests_home_favorites): at 560px and 1600px windows
  the favorite and drive cards stay inside the left column (stacked at narrow, one row
  at wide) with the right pane drawn beside Home throughout. Serial subsets green:
  tests_home_favorites (8 with the new test), page_filter (6), sidebar_home (1),
  favorites (30), tabs (53). Full lib suite under cargo-nextest: **1632 passed,
  17 failed, 565 skipped** — the same 17 Settings/What's New failures as step 1, no new
  ones; Home is no longer among the broken layouts.

### Stage 5 step 3 — Settings half-width layout (done)

- The workspace tells the panel its pane column width every frame
  (`SettingsPanel::set_available_width` from `render_settings_page`, the column less
  the paper's right margin; the window's content width stands in before the first
  set). Everything that assumed the full window now keys off it:
  - the category list is icons-only below a 640px column (was: a 1040px window;
    resting on the icons still opens their name flyout over the page);
  - the content padding halves (32→16px) below a 560px column, as Home's does;
  - the header search box is sized to the column (title + flexible drag area +
    search at 45% of the column, clamped 120–600px) instead of the window title
    row's `PathBoxSlot` place (`page_title_middle`), whose inset/width overflowed
    a column — the shared helper stays for Recycle until step 4;
  - the blank strip-room row under the header is gone (the column's own strip
    sits over the page), and the external-program command fields (240px) now
    shrink with their row instead of running past the card.
  Dropdown lists were already placed by their button's on-screen rect, so they
  follow the button into the column once it is drawn inside it.
- Tests: `cargo check -p arke-app --tests` passes. Serial subsets green:
  settings_page (17 with the new test), settings_search (10), settings_reset (5),
  menu_customize (9), popup_menus (34), text_input_menu (22) and both
  `reset_settings_by_keyboard` keyboard_reach tests — i.e. 15 of step 1's 17
  failures are fixed here. Two settings_page wheel tests needed taller windows
  (their targets sat below the fold in the taller column layout), and the
  nav-icons test's wide case moved to a 1900px window (the breakpoint is the
  column's width now). New test `settings_controls_fit_the_pane_column`: at
  1200px the nav is icons and the Search switch is inside the column, at 1900px
  the names are back and the switch is inside the wider column, the other pane
  drawn beside Settings throughout. Full lib suite under cargo-nextest:
  **1648 passed, 2 failed, 565 skipped** — only the two What's New card-width
  tests remain (step 4).

### Stage 5 step 4 — Recycle / What's New / Welcome / Workspaces at half width (done)

Per page, all told the pane column's width by the workspace each frame it is shown
(`set_available_width`, as Home/Settings in steps 2–3; the column less the paper's
right margin):
- **Recycle Bin**: the "Original location" column now shows by column width
  (≥720px page width, was ≥980px window) instead of window width, so it no longer
  squeezes the name to nothing in a half-width pane; Deleted/Size keep their
  resizable widths and the name truncates. Its header row is column-fit like
  Home's/Settings' (title, drag, search at 45% of the column clamped 120–600px,
  pin button), replacing the last `page_title_middle` user — the helper and the
  `PathBoxSlot` title-search recording (`title_search_place`/`TitlePlace`) are
  removed with it, since every page now sizes its search to its column.
- **What's New**: the page already measured its own column to lay out its cards;
  it now also starts from the workspace's width hint instead of the window's
  (no wide-layout flash in a pane), halves its side padding below a 560px
  column, and never lets a small card's minimum width (200px) exceed the page
  width. The two card tests' windows were resized so the column is as wide /
  middle / narrow in turn as the full window was before (2200/1700/720px and
  1700/800px).
- **Welcome**: padding halves below a 560px column; summary cells' 300px minimum
  shrinks to the page width; source/theme/material/density/tab tiles are clamped
  to the width their section leaves them (previews drawn at the clamped size).
- **Workspaces**: checked, no code change — it is not a tab page but the saved
  workspaces Dialog (520px, `max_w_full`, fluid rows), already responsive; a new
  test pins its row inside a 640px window.
- Tests: `cargo check -p arke-app --tests` passes. New tests:
  `the_bins_from_column_follows_the_pane_width`,
  `the_welcome_page_fits_the_pane_column`,
  `the_workspaces_panel_fits_a_narrow_window`. Serial subsets green: recycle_bin
  (20), tests_onboarding (17), workspaces_more (5), page_filter (6); whats_new
  (21 passed serially, `settings_about_shows_it_and_turns_it_off` fails only in a
  shared process as it has since step 1 — it passes alone and under nextest).
  Full lib suite under cargo-nextest: **1653 passed, 0 failed, 565 skipped** —
  the first fully green run since stage 5 began; every page now fits its column.

### Stage 5 step 5 — focus, preview, drops (done; stage 5 complete)

- **Tab/F6 ring**: both panes' lists are Tab stops always, a page taking its
  pane's list stop (the path bar/pane row/search stops remain the focused pane's,
  out of the round while it shows a page, back in as soon as Tab lands on the
  other pane); F6 stays per focused pane, its List region taken by the page.
  `sync_focus_to_keyboard` now also follows a page's focus (a click in the other
  pane's page took focus without an `Activated`), and render syncs it every frame,
  so clicking the other pane — folder, page, path bar or toolbar — moves the
  focus there while that pane's page stays up. Page actions from an unfocused
  pane (a Home card picked/opened, Recycle closed or a folder opened from it,
  Settings' Reveal/What's New, What's New's Close, Welcome's Get started) first
  give that pane the keyboard (`activate_owner_side`), so they land in their own
  tab; Home's Tab-enter now takes the target pane's side.
- **Shared preview**: hidden while the *focused* pane shows a page (its folder
  under the page has no selection to preview); the reserved width returns to the
  pane columns. A page in the unfocused pane does not affect it.
- **Tab drop on a page column**: the cross-pane drop overlay already covers the
  whole column, page included — letting go there moves the tab to the end of
  that pane (its page tab stays behind it). File drops on a page do nothing
  (only a page's own card targets, like Home's favorites, take files, as before).
- **Tests** (`cargo check -p arke-app --tests` and `cargo build -p arke-app`
  pass; `target/debug/arke` built): new tests
  `tab_reaches_the_other_pane_while_home_is_shown` (ring reaches the other pane
  and back, a tab added there by Ctrl+T with Home up throughout),
  `clicking_a_page_in_the_other_pane_focuses_it` (single click moves focus,
  double click opens the favorite in that pane's tab),
  `a_tab_dropped_on_a_page_column_moves_to_that_panes_end`,
  `files_drag_in_the_other_pane_while_settings_is_shown` (a file let go over
  Settings does nothing; onto a folder in the other pane it lands),
  `open_settings_switches_to_the_pane_that_has_it` (go_to_page uniqueness
  across panes: same panel, focus switches, no new tab),
  `no_shared_preview_while_the_focused_pane_shows_a_page`, and
  `pages_in_both_panes_come_back_together` (v2 session with Home left + Settings
  right restores and saves back both). Serial subsets green: tabs (55),
  tab_drag (13), settings_page (18), preview_pane (3), keyboard_reach (48, the
  page walks included); startup's two cold-start tests still interfere in one
  shared process (pre-existing, pass one-per-process). Full lib suite under
  cargo-nextest: **1658 passed + the 2 slow sort-flyout tests (which timed out
  at 90s under parallel load but pass alone in ~55s), 0 failed, 565 skipped**
  (1660 run) — effectively fully green.

### Stage 5 — completion summary

Steps 1–5 (commits `5167e43`, `7b57deb`, `1fc0043`, `dc2dca8`, and this step's):
pages went from full-window takeover to rendering inside their owning pane's
column (`pane_page`), with side-aware predicates (rendering per pane, keyboard
per focused pane), every page's layout fitted to its column width (Home,
Settings incl. its search box, Recycle, What's New, Welcome; Workspaces is a
window dialog and needed none), the Tab/F6 ring treating a page as its pane's
list stop with focus following clicks into either pane, no shared preview while
the focused pane shows a page, tab drops accepted on a page column as
move-to-end (no file drops on pages), and session restore bringing back pages
in both panes at once. Same-kind page uniqueness and the session/API formats
are unchanged. Remaining known items are below; none is a stage-5 defect:
a page's own header search box and the focused folder's title-row search both
show while a page is focused (title-row/PathBoxSlot unification was left to the
pages' own steps and only sized to the column here), and
`settings_about_shows_it_and_turns_it_off` still fails in a shared process
only (passes alone and under nextest, as since step 1).

## Verification (final)

- `cargo check -p arke-app` and `--tests` pass; `cargo build -p arke-app` links (3m44s here,
  through the zig-cc shim; ignore the linker-optimization warning from gpui-pre's build script).
- Full lib suite under cargo-nextest (`nextest run -p arke-app --lib --no-fail-fast`, the
  repo's runner, one process per test): **1647 passed, 565 skipped** (Windows-only ignores on
  this Linux box), 1 slow timeout that passes alone in ~56s
  (`tests::keyboard_reach::sort_flyout_by_keyboard`; given a longer override in
  `.config/nextest.toml`). The Windows-only tests (`written with Windows paths`) were updated
  by reading and compile-checked, but only a Windows run can execute them.
- No files under `crates/core` or `crates/platform` were touched. Explorer changes are limited
  to `PaneInfo` semantics (both panes always split) and debug selectors becoming
  focused-pane-only where both panes draw the same control, so tests keep reading the focused
  pane's elements as before.

## Known gaps / follow-ups

- Stage 5 is complete (steps 1–5 above). Left from it: a focused page's header
  search box and the focused folder's title-row search box both show (sized to
  their rows/columns, not unified into one slot), and
  `settings_about_shows_it_and_turns_it_off` still fails serially in a shared
  process (passes alone and under nextest), as it has since step 1.
- The new access-key letters (`access.copy_to_peer` = Y, `access.move_to_peer` = V) and the
  `tabs.drop_other_pane` sentence are English-chosen in every locale; localize them properly.
- `ctx.split_on`/`ctx.split_off` strings remain for now-unreachable states.
- Tear-off could return later on the single-tab `MovedTab` shape kept in `tabmove.rs`.
- The zig-cc shim, extracted `-dev` packages and helper scripts used to build on this Linux
  box lived under `/tmp/opencode` and are deleted after this work; `cargo-nextest` was
  installed to `~/.cargo/bin` (the repo's documented test runner) and left there.
  Stage 5 step 1 recreated them under `/tmp/opencode/arke-stage5/` (Ubuntu `zig0.15` +
  `libclang-common-20-dev` for zig's stddef.h, the gpui `-dev` set including
  `libfontconfig-dev`, `libgio-2.0-dev` and `libxkbcommon-x11-dev`, broken `.so`
  symlinks repointed at the system runtimes, `ARKE_UNPORTED=1`) and deleted them again
  after verification, rebuildable the same way from `apt-get download`. Step 2
  recreated and re-deleted them the same way. Steps 3–5 did the same.

## Perf fixes 1–3 (2026-12-16, audit follow-up)

Scope: findings 1–3 of `arke-perf-audit-20261216.md` only; findings 4–8 untouched.
Behaviour (session save/restore incl. pages in both panes, divider ratio
persistence, page display) is unchanged.

1. **Session "unchanged" check cloned all tabs every frame.** New borrowing accessor
   `Session::pane_groups_ref()` (`settings.rs:691`, returning `PaneGroupsRef`:
   borrowed `&[SessionTabV2]` slices for a v2 session, the migrated groups only for a
   pre-v2 file) and `session_matches` (`session_save.rs:132`) walks through it, so the
   per-frame check clones nothing. The two finding-6 call sites allowed by the brief
   moved to the borrowing form too (`keep_unknown_keys_of` `settings.rs:625`,
   `last_pinned_tabs` `settings.rs:2685`, which also no longer clones every tab of a
   side just to keep its pinned ones). Restore/workspace callers keep the owned
   `pane_groups()`.
2. **Divider drag fired the session-save chain on every mousemove.** The on-screen
   ratio still updates immediately (the missing no-change guard added in
   `drag_pane_gutter`, `panes.rs:176`: a clamped ratio equal to the current one no
   longer notifies), but `session_matches` (`session_save.rs:196`) no longer compares
   the ratio while `dividers.panes` is set, so mid-drag frames return "unchanged"
   without building a snapshot or touching settings. The final ratio is saved at drag
   end through the existing path: the `Splitter` `on_end` clears the flag and
   notifies, the next frame's comparison sees the mismatch and saves once (the
   debug-assert comparing snapshot and saved session is exempted for exactly this
   in-drag window, `session_save.rs:217`). Closing the window mid-drag keeps the last
   saved session (`session.rs` `closed()` retains it; no snapshot is built on close),
   so a mid-drag close restores the pre-drag ratio rather than leaving a transient
   one behind.
3. **`shows`/`shows_at` were O(T) scans on the per-frame path.** They now compare the
   relevant pane's active tab view with `owner.view` directly (`pages.rs:357,364`:
   `shows` over both panes, `shows_at` for one side; a closed tab matches no pane's
   active tab, as before). `tab_has_home` (`home_page.rs:145`) and `tab_page`
   (`session_save.rs:34`) likewise compare the loop's own tab with `owner.view`
   instead of reverse-looking it up via `tab_of`.

Tests: new `pane_groups_ref_matches_pane_groups` (settings unit test: borrowed slices
for v2 — pointer-equal to the session's own — and migrated groups for pre-v2) and
`the_pane_ratio_is_saved_when_the_divider_drag_ends` (dividers GUI test: the saved
ratio is unchanged mid-drag and equals the final on-screen ratio after release).
Verification: `cargo check -p arke-app --tests` and `cargo build -p arke-app` pass;
full lib suite under cargo-nextest: **1661 passed, 565 skipped, 1 timed out** — the
timeout is the known slow `tests::keyboard_reach::sort_flyout_by_keyboard`, which
passes alone in ~58s (its `changed_settings` twin passed in the full run at ~88s).
`settings_about_shows_it_and_turns_it_off` passed under nextest in this run. The
zig-cc env (Ubuntu `zig0.15` + `libclang-common-20-dev`, the gpui `-dev` set incl.
`libfontconfig-dev`, `libgio-2.0-dev`, `libxkbcommon-x11-dev`, `.pc` prefixes and
broken `.so` symlinks repointed, `ARKE_UNPORTED=1`) was recreated for the build —
under the repo's `.perf-env/` this time, as this session's harness refused writes to
`/tmp` — and deleted again after verification. GUI check done afterwards in this
host's `gui-vnc-umi` container (display :102, xdotool; the brief's gui-vnc-levi was
not the container on this box): dragging the divider moved it on screen at once and
the settings file's saved ratio after release matched the on-screen layout exactly
(0.5588); after a restart (`start_location=last_session`) the divider came back at
the dragged position; with Home shown in the left pane the right pane stayed usable
(clicking a file there selected it and took focus while Home stayed up).
Screenshots `arke-perf-fix-{drag,restart,home-right}.png` are on the Samba share
(chmod 644). Arke was closed and its container test files removed; the container
itself was already running and was left running.

## Perf fixes 4–5 (2026-12-16, audit follow-up)

Scope: findings 4–5 of `arke-perf-audit-20261216.md` only; findings 6–8 untouched.
Behaviour (Home display in either/both panes, favorites order/clicks, API JSON) unchanged.

4. **Home in both panes rebuilt the favorites up to 4× per frame.** The paint-time
   `home_follow_navigation` + `home_sync_favorite_images` pair (`render.rs:70`) is
   now one merged sync, `home_sync` (`home_page.rs:530`, entered via
   `home_paint_sync` at paint and `home_follow_navigation` from the navigation
   event): per shown Home it builds `sidebar_favorites` once from its owning tab's
   `places` (still per owner_view — the `places` Arcs may differ per tab) and
   shares that list between the locations/favorites update and the favorite-icon
   sync, instead of building it again for the icons. `home_sync_favorite_images`
   is gone.

5. **The integration API built/scanned the focused pane twice.** `api_input`
   (`requests.rs:207`) now supplies only `panes` (both panes, each tab once);
   `TabInput`/`WindowInput.tabs` are gone. `WindowKey` (`api.rs:911`) keys and
   compares each pane once — the focused pane's keys cover the compat shim, so the
   shim is no longer keyed/compared a second time. `window_state` (`api.rs:1119`)
   builds each pane's `PaneState` once (selection scan included) as
   `Arc<PaneState>` (`TabState.panes`/`PaneGroupState.tabs`, `api.rs:772`) and
   synthesizes the `tabs` shim from `panes[focused]` sharing those Arcs, so the
   focused pane is neither rescanned nor stored twice. The `state` JSON — `tabs`
   shim included — is unchanged (same values, same active flags).
   `state_lists_the_focused_panes_tabs` now also asserts the shim's pane content
   equals `panes[focused]`'s tab by tab and that the states are the same Arcs.

Tests: `cargo check -p arke-app --tests` and `cargo build -p arke-app` pass;
`tests_home_favorites` 8 passed (3 ignored), `integration_api` green including the
extended shim test. The zig-cc env was recreated under the repo's `.perf-env/`
(zig 0.15.1 tarball + extracted `-dev`/runtime packages, `ARKE_UNPORTED=1`) and
deleted again after verification. GUI check skipped (the brief's window left no
room for it); Home-in-both-panes behaviour is covered by the tests above.
