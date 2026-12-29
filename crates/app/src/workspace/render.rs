// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Drawing the window: the frame with the sidebar column, the page or the panes, the overlays over
//! them, and the tabs on top.

use gpui::{
    AnyElement, App, ClickEvent, Context, MouseButton, MouseDownEvent, MouseUpEvent, Window, div,
    prelude::*, px,
};

use super::sidebar::SidebarAction;
use super::tooltips::{note_drop, note_menu_open};
use super::{
    ClearShelf, CompareFolders, DuplicateTab, GoHome, OpenPalette, OpenSetupGuide,
    OpenTerminal, OpenWorkspaces, SameFolderInOtherPane, SelectDifferences, ShelfCopyHere,
    ShelfMoveHere, SwapPanes, ToggleSplit, ToggleSyncBrowsing, Workspace, drag_area,
    strip_drag_area, tabmove, tabstrip,
};
use crate::a11y::A11yExt as _;
use crate::settings::{PaneOrientation, SettingsStore};
use crate::theme::{self, UiFont as _};
use crate::workspace::TooltipBelowExt as _;

/// The space above the Ctrl+T palette, which it takes back in a window too short for both.
fn above_palette() -> gpui::Div {
    div()
        .h(crate::theme::scaled_px(96.))
        .min_h(theme::s_8())
        .flex_shrink(1.)
}

impl Render for Workspace {
    #[expect(
        clippy::too_many_lines,
        reason = "the window's element tree reads top to bottom"
    )]
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::redraw::drawing(cx.entity_id());
        crate::frame_probe::frame_started();
        crate::a11y::sync(window);
        // Only the first frame times the start.
        let start_clock = std::mem::take(&mut self.start_clock);
        let viewport = window.viewport_size();
        self.last_viewport_width = viewport.width;
        self.last_viewport_height = viewport.height;
        self.orientation = Self::settings_orientation(cx);
        // A resize did this already; the scale and the sidebar's width change it too.
        if self.squeeze_sidebar(window, cx) {
            cx.defer_in(window, Self::focus_active);
        }
        self.sync_window_title(window, cx);
        self.publish_api_state(window, cx);
        self.drop_stale_menu();
        let place_menu = self.render_place_menu(cx);
        // Tooltips stay hidden under a menu and while the layout editor is open (its layer
        // takes the pointer, so a tooltip shown as it opened would never go).
        let menu_open = self.menu.is_some() || place_menu.is_some();
        note_menu_open(window, menu_open || self.edit.is_some());
        let sidebar_menu = self.render_sidebar_menu(window, cx);
        // After the menu: one that just closed gives the keyboard back to the sidebar this frame,
        // which has to hold it now, or nothing does (#795).
        {
            let sidebar = self.sidebar.read(cx);
            let focused = sidebar.focus.is_focused(window);
            sidebar.keys.focused.set(focused);
            // The keyboard left the sidebar that "Show shelf" opened over the content.
            if !focused && sidebar.peek.held_for_keys() {
                cx.defer_in(window, |this, _, cx| this.end_rename_peek(cx));
            }
        }
        // The settings dropdown's list shown last frame draws again after this one: with the rows
        // the page draws now, or not at all once its dropdown (or the page) closed, and its window
        // goes.
        if let Some(popup) = self.dropdown_window.take() {
            App::defer(cx, move |cx| {
                let _ = popup.update(cx, |_, window, _| window.refresh());
            });
        }
        self.after_drag(window, cx);
        self.tab_drag.frame();
        self.sidebar.update(cx, |s, cx| {
            s.favorite_drag.frame();
            s.pin_target.update(window, cx);
        });
        self.tab_layout.borrow_mut().clear();
        self.sync_locks(cx);
        // The focused pane follows the keyboard wherever a click put it — the other
        // pane's list arrives as `Activated`, but its page, path bar and toolbar take
        // clicks without one — so a click in the other pane (on its page included)
        // moves the focus there while that pane's page stays up. (Tab/F6 sync too, in
        // `sync_focus_to_keyboard`'s own callers.)
        self.sync_focus_to_keyboard(window, cx);
        self.sync_panes(cx);
        self.settings_follow_navigation(cx);
        self.recycle_follow_navigation(cx);
        self.home_paint_sync(window, cx);
        self.sync_history_pages(cx);
        self.whats_new_follow_navigation(cx);
        self.welcome_follow_navigation(cx);
        // Once the pages followed the navigation: what the tab shows now is settled.
        self.keys_follow_content(window, cx);
        self.run_kept_searches(cx);
        let questions = self.render_covered_questions(window, cx);
        Self::whats_new_on_startup(window, cx);
        Self::welcome_on_startup(window, cx);
        self.sync_shown_workspace(window, cx);
        self.save_session_if_changed(window, cx);
        self.refresh_compare(cx);
        let horizontal = Self::horizontal_tabs(cx);
        // The tabs on top and every section hidden: the sidebar has nothing to show, and its
        // column goes (the layout editor brings it back while open, the hidden ones faded).
        let by_hand = SettingsStore::global(cx)
            .read(cx)
            .settings
            .sidebar_collapsed;
        let gone = horizontal && self.edit.is_none() && !by_hand && {
            let runs = super::sidebar::SectionRuns::of(true, cx);
            // Its bottom row stays for the Shelf and the Recycle Bin. With neither, Settings and
            // the workspaces go to the title row (`window_lead`).
            !runs.sticky_home
                && !runs.above_drawn
                && !runs.below_drawn
                && super::sidebar::Sidebar::foot_items(cx).is_empty()
        };
        if theme::set_sidebar_gone(gone) {
            for group in &self.panes {
                group.active_view().update(cx, |_, cx| cx.notify());
            }
        }
        let rows_h = Self::top_rows_height(cx);
        // What the sidebar draws from the window, as of this frame: it redraws only if that
        // changed.
        let props = self.sidebar_props(cx);
        self.sidebar.update(cx, |s, cx| s.set_props(props, cx));
        self.begin_layout_frame(cx);
        let body = self.render_body(start_clock, window, cx);
        // The layout editor, while it is open, over the window as it is drawn (`edit_layout.rs`);
        // nothing of it is built otherwise.
        let editor = self.render_layout_editor(window, cx);
        let root = div().id("workspace").key_context("Workspace");
        // Where no place under the pointer takes a drop, the drag card and the cursor of a drag
        // from another program say so.
        crate::explorer::report_nothing(root, crate::explorer::drop_policy::Target::Nothing)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            // Under a translucent material the frame is drawn with a grain instead, which keeps
            // the material's gradient from showing as bands (`grain.rs`, #1164).
            .when(!theme::mica(), |d| d.bg(theme::frame()))
            .text_color(theme::text())
            .ui_font()
            .text_size(theme::fs_14())
            // First, so it hears every mouse event before the elements do.
            .child(self.held_buttons.watch())
            .child(self.touch_hold.watch())
            // Under everything else.
            .children(super::grain::frame_layer())
            .when(self.dividers.panes, |d| {
                if self.orientation == PaneOrientation::Vertical {
                    d.cursor_row_resize()
                } else {
                    d.cursor_col_resize()
                }
            })
            .when(self.dividers.sidebar, gpui::Styled::cursor_col_resize)
            .when(
                self.sidebar.read(cx).places_divider.is_some(),
                gpui::Styled::cursor_row_resize,
            )
            .on_action(cx.listener(Self::new_tab))
            .on_action(cx.listener(|this, _: &DuplicateTab, window, cx| {
                this.duplicate_tab(this.active_ix(), window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenTerminal, _, cx| {
                let view = this.active_view().clone();
                view.update(cx, |e, _| e.open_terminal(&[]));
            }))
            .on_action(cx.listener(Self::new_window))
            .on_action(cx.listener(Self::toggle_sidebar))
            .on_action(cx.listener(Self::edit_layout))
            .on_action(cx.listener(Self::read_status_line))
            .on_action(cx.listener(Self::show_shelf))
            .on_action(cx.listener(|this, _: &ShelfCopyHere, _, cx| {
                this.shelf_command(&SidebarAction::ShelfToHere { is_move: false }, cx);
            }))
            .on_action(cx.listener(|this, _: &ShelfMoveHere, _, cx| {
                this.shelf_command(&SidebarAction::ShelfToHere { is_move: true }, cx);
            }))
            .on_action(cx.listener(|this, _: &ClearShelf, _, cx| {
                this.shelf_command(&SidebarAction::ShelfClear, cx);
            }))
            .on_action(cx.listener(Self::sidebar_toggle_row))
            .on_action(cx.listener(Self::sidebar_extend_up))
            .on_action(cx.listener(Self::sidebar_extend_down))
            .on_action(cx.listener(Self::sidebar_select_all))
            .on_action(cx.listener(Self::sidebar_take_off))
            .on_action(cx.listener(Self::focus_next_region))
            .on_action(cx.listener(Self::focus_prev_region))
            .on_action(cx.listener(Self::focus_next_stop))
            .on_action(cx.listener(Self::focus_prev_stop))
            .on_mouse_move(cx.listener(|this, e: &gpui::MouseMoveEvent, _, cx| {
                this.peek_pointer_moved(e, cx);
            }))
            .on_action(cx.listener(Self::open_palette))
            .on_action(cx.listener(Self::open_command_palette))
            .on_action(cx.listener(Self::open_settings))
            .on_action(cx.listener(Self::close_active))
            .on_action(cx.listener(Self::reopen_closed_tab))
            .on_action(cx.listener(Self::next_tab))
            .on_action(cx.listener(Self::prev_tab))
            .on_action(cx.listener(|this, _: &ToggleSplit, window, cx| {
                this.toggle_split_here(window, cx);
            }))
            .on_action(cx.listener(|this, _: &SwapPanes, window, cx| {
                this.swap_sides(window, cx);
            }))
            .on_action(cx.listener(|this, _: &SameFolderInOtherPane, window, cx| {
                this.same_folder_beside(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleSyncBrowsing, _, cx| {
                this.toggle_sync(cx);
            }))
            .on_action(cx.listener(|this, _: &CompareFolders, _, cx| {
                this.toggle_compare(cx);
            }))
            .on_action(cx.listener(|this, _: &SelectDifferences, _, cx| {
                this.select_differences(cx);
            }))
            .on_action(cx.listener(|this, _: &OpenWorkspaces, window, cx| {
                this.open_workspaces(window, cx);
            }))
            .on_action(cx.listener(Self::toggle_takeover))
            .on_action(|_: &super::Quit, _, cx| crate::tray::quit(cx))
            .on_action(cx.listener(|this, _: &OpenSetupGuide, window, cx| {
                this.open_welcome(false, None, window, cx);
            }))
            .on_key_down(cx.listener(Self::on_key_down))
            // With the sidebar collapsed, Ctrl+F / Ctrl+Shift+F / Ctrl+K expand it first so the
            // search box is actually drawn and can take the keyboard.
            .capture_action(cx.listener(
                |this, _: &crate::explorer::FocusComputerSearch, window, cx| {
                    if theme::sidebar_collapsed() {
                        cx.stop_propagation();
                        this.reveal_search(super::rail::SearchFocus::Computer, window, cx);
                    }
                },
            ))
            .capture_action(cx.listener(
                |this, _: &crate::explorer::FocusSearch, window, cx| {
                    if theme::sidebar_collapsed() {
                        cx.stop_propagation();
                        this.reveal_search(super::rail::SearchFocus::Subfolders, window, cx);
                    }
                },
            ))
            .capture_action(cx.listener(
                |this, _: &crate::explorer::FocusFilter, window, cx| {
                    // A page with a search box of its own (Settings, Home, the Recycle Bin) keeps
                    // Ctrl+F, collapsed sidebar or not.
                    if theme::sidebar_collapsed() && !this.page_shown(this.focused) {
                        cx.stop_propagation();
                        this.reveal_search(super::rail::SearchFocus::Filter, window, cx);
                    }
                },
            ))
            .on_action(cx.listener(|this, a: &crate::explorer::FocusComputerSearch, window, cx| {
                this.page_key(window, cx, |e, window, cx| e.focus_computer_search(a, window, cx));
            }))
            .on_action(cx.listener(|this, a: &crate::explorer::FocusSearch, window, cx| {
                this.page_key(window, cx, |e, window, cx| e.focus_search(a, window, cx));
            }))
            .on_action(cx.listener(|this, a: &crate::explorer::FocusFilter, window, cx| {
                // A page with a search box of its own (the Recycle Bin, Home) keeps the key
                // (#559); otherwise the page steps aside for the folder under it (#77).
                if !this.focus_page_search(window, cx) {
                    this.page_key(window, cx, |e, window, cx| e.focus_filter(a, window, cx));
                }
            }))
            .on_action(cx.listener(|this, a: &crate::explorer::FocusPathBar, window, cx| {
                // Home has the path bar too (#479): the key edits it there, and Home stays.
                if let Some(home) = this.home_focus(this.focused, cx) {
                    let view = this.active_view().clone();
                    view.update(cx, |e, cx| e.edit_path_on_home(home, window, cx));
                    return;
                }
                this.page_key(window, cx, |e, window, cx| e.focus_path_bar(a, window, cx));
            }))
            .on_action(cx.listener(|this, a: &crate::explorer::GoUp, window, cx| {
                // Nothing is above Home (#878); its Up button is disabled too.
                if this.home_open(this.focused) {
                    return;
                }
                // Another page steps aside; from a drive's root Up would open Home over it.
                this.page_key(window, cx, |e, window, cx| {
                    if !e.at_drive_root() {
                        e.go_up(a, window, cx);
                    }
                });
            }))
            .on_action(cx.listener(|this, _: &GoHome, window, cx| {
                this.open_home(false, window, cx);
            }))
            // Back and forward on a page, as the mouse buttons there: the pane steps through its
            // history, pages included.
            .on_action(cx.listener(|this, a: &crate::explorer::GoBack, window, cx| {
                let view = this.active_view().clone();
                view.update(cx, |e, cx| e.go_back(a, window, cx));
            }))
            .on_action(cx.listener(|this, a: &crate::explorer::GoForward, window, cx| {
                let view = this.active_view().clone();
                view.update(cx, |e, cx| e.go_forward(a, window, cx));
            }))
            // From a page or the sidebar; a pane with the keyboard undoes by itself.
            .on_action(cx.listener(|this, a: &crate::explorer::UndoFileOp, window, cx| {
                let view = this.active_view().clone();
                view.update(cx, |e, cx| e.undo_file_op(a, window, cx));
            }))
            .on_action(cx.listener(|this, a: &crate::explorer::RedoFileOp, window, cx| {
                let view = this.active_view().clone();
                view.update(cx, |e, cx| e.redo_file_op(a, window, cx));
            }))
            .capture_action(cx.listener(|this, _: &crate::explorer::GoBack, window, cx| {
                if Self::across_tabs(cx) {
                    cx.stop_propagation();
                    this.step_timeline(true, window, cx);
                }
            }))
            .capture_action(cx.listener(|this, _: &crate::explorer::GoForward, window, cx| {
                if Self::across_tabs(cx) {
                    cx.stop_propagation();
                    this.step_timeline(false, window, cx);
                }
            }))
            // Mouse back/forward act on release, like File Explorer and browsers (#497).
            .capture_any_mouse_up(cx.listener(|this, event: &MouseUpEvent, window, cx| {
                if event.button == MouseButton::Left && cx.has_active_drag() {
                    note_drop(window);
                }
                let MouseButton::Navigate(direction) = event.button else {
                    return;
                };
                if crate::press_guard::is_cancel(event) {
                    return;
                }
                let back = direction == gpui::NavigationDirection::Back;
                if Self::across_tabs(cx) {
                    cx.stop_propagation();
                    this.step_timeline(back, window, cx);
                }
            }))
            // A two-finger touchpad swipe anywhere in the window goes back or forward (#70).
            .on_scroll(cx.listener(Self::on_swipe))
            // Mouse back/forward anywhere in the window (the sidebar, the tab list, Home and the
            // other pages) move the active tab; over a list the pane itself handles them (#8).
            .on_mouse_up(
                MouseButton::Navigate(gpui::NavigationDirection::Back),
                cx.listener(|this, _: &MouseUpEvent, window, cx| {
                    let view = this.active_view().clone();
                    view.update(cx, |e, cx| e.go_back(&crate::explorer::GoBack, window, cx));
                }),
            )
            .on_mouse_up(
                MouseButton::Navigate(gpui::NavigationDirection::Forward),
                cx.listener(|this, _: &MouseUpEvent, window, cx| {
                    let view = this.active_view().clone();
                    view.update(cx, |e, cx| {
                        e.go_forward(&crate::explorer::GoForward, window, cx);
                    });
                }),
            )
            // Pressing or releasing Ctrl/Shift/Alt during a drag updates the drop action shown on
            // the drag card at once (#1474).
            .on_modifiers_changed(|_, window, cx| {
                crate::explorer::keys_changed_mid_drag(window, cx);
            })
            .child(body)
            .child(Self::watch_pointer_exit(cx))
            .children(self.render_split_drop_zone(cx))
            // Horizontal tabs: the pin zone floats under the start of the strip, where the pinned
            // tabs are, without moving the tabs.
            .when(horizontal, |d| {
                // Under the start of the dragged tab's own pane strip.
                let side = self.tab_drag.tab.map_or(self.focused, |(side, _)| side);
                let reserve = self
                    .shared_preview
                    .map_or(px(0.), crate::explorer::SharedPreview::reserve);
                let content_w = self.panes_width_hint();
                let (pin_left, pin_top, pin_w) =
                    if self.orientation == PaneOrientation::Vertical {
                        (
                            theme::sidebar_width() + theme::s_8(),
                            rows_h
                                + if side == 0 {
                                    px(0.)
                                } else {
                                    self.pane_height_hint(0)
                                }
                                + theme::s_4(),
                            content_w - reserve - theme::s_16(),
                        )
                    } else {
                        let left_w = (content_w - reserve) * self.ratio;
                        if side == 0 {
                            (
                                theme::sidebar_width() + theme::s_8(),
                                rows_h + theme::s_4(),
                                left_w - theme::s_16(),
                            )
                        } else {
                            (
                                theme::sidebar_width() + left_w + theme::s_8(),
                                rows_h + theme::s_4(),
                                content_w - reserve - left_w - theme::s_16(),
                            )
                        }
                    };
                d.children(self.pin_drop_zone(cx).map(|zone| {
                    // An opaque card under the accent wash, since it covers the panes (and keeps
                    // the drop from reaching what is under it).
                    div()
                        .occlude()
                        .absolute()
                        .top(pin_top)
                        .left(pin_left)
                        .w(pin_w)
                        .rounded(theme::r_8())
                        .bg(theme::overlay())
                        .shadow(theme::elev_float())
                        .child(zone)
                }))
            })
            .children(self.render_drag_out_watch(cx))
            .children(Self::render_drag_end_watch(cx))
            .children(self.render_tab_drop_watch(cx))
            .children(editor)
            .children(sidebar_menu)
            .children(place_menu)
            .children(questions)
            // One note at a time in the corner.
            .map(|d| match Self::render_unsaved_note(cx) {
                Some(note) => d.child(note),
                None => d
                    .children(self.render_welcome_tip(cx))
                    .children(self.render_update_notice(cx))
                    .children(self.render_updated_notice(cx)),
            })
            .children(self.render_recycle_ask())
            .children(self.dialogs.net())
            .children(self.dialogs.archive_password())
            .children(self.saved.card())
            .children(self.palette.open.as_ref().map(|(palette, _)| {
                // Ctrl+T: clicking the backdrop closes it.
                let veil = div()
                    .id("palette-veil")
                    .absolute()
                    .inset_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    // A light scrim over the whole window (sidebar and title bar too), like
                    // Quick Look; it occludes so the list underneath shows no hover.
                    .occlude()
                    .bg(theme::scrim())
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _: &MouseDownEvent, window, cx| {
                            this.dismiss_palette(window, cx);
                        }),
                    )
                    .child(above_palette())
                    // Ctrl+T panel slides down and fades in (with the veil).
                    .child(crate::motion::appear(
                        div().child(palette.clone()),
                        "palette-appear",
                        0.,
                        -crate::motion::SLIDE,
                    ));
                crate::motion::appear(veil, "palette-veil-appear", 0., 0.)
            }))
            // Dismissed: the veil and panel fade out together, inert.
            .children(
                self.palette.closing
                    .as_ref()
                    .filter(|_| self.palette.open.is_none())
                    .map(|ghost| {
                        gpui::AnimationExt::with_animation(
                            div()
                                .absolute()
                                .inset_0()
                                .flex()
                                .flex_col()
                                .items_center()
                                .bg(theme::scrim())
                                .child(above_palette())
                                .child(crate::motion::inert(div().child(ghost.value.clone()))),
                            ghost.id("palette-leave"),
                            crate::motion::exit(),
                            |el, t| crate::motion::slide_out(el, t, 0., 0.),
                        )
                    }),
            )
            .children(crate::frame_probe::marker())
            // Over everything else: the edges that resize the window where the system doesn't.
            .children(crate::chrome::resize_frame(window))
            // What "Read status line" says (`status_read.rs`).
            .children(self.status_said.element())
            // Last, so it is what a screen reader finds at the window's bottom edge.
            .children(self.render_status_line(cx))
    }
}

/// How far the window's status bar reaches past the window's left, right and bottom edges, into
/// the invisible resize border Windows counts as part of the window.
const STATUS_REACH: f32 = 24.;

impl Workspace {
    /// The window under its overlays: the sidebar's column and the two panes (each showing its
    /// active tab's folder or page), with the tabs over it when they are in the title bar.
    fn render_body(
        &self,
        start_clock: crate::explorer::StartClock,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // Left column: title row (window drag area) and sidebar, or the column of icons it
        // collapses to. The sidebar draws itself, as a view of its own.
        let left = div()
            .id("sidebar-column")
            .debug_selector(|| "sidebar-column".to_owned())
            .w(theme::sidebar_width())
            .flex_none()
            .h_full()
            .relative()
            .flex()
            .flex_col()
            .child(self.sidebar.clone());
        // Pages live inside their owning pane's column (`pane_page` in `panes.rs`): the panes
        // are always drawn, and the sidebar stays.
        self.hand_start_clock(start_clock, cx);
        let content = self.render_panes(window, cx);
        // Tabs in the title bar: the window's title row (tabs, window buttons) is over whatever
        // the tab shows, which then has no title row of its own (`title_bar.rs`).
        let content = if Self::tabs_in_title(cx) {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .h_full()
                .child(self.render_title_tabs(window, cx))
                .child(div().flex().flex_1().min_h_0().child(content))
                .into_any_element()
        } else {
            content
        };
        // While the layout editor is open, its dock under the content, which it pushes up
        // (`edit_layout.rs`).
        let content = match self.render_layout_dock(window, cx) {
            Some(dock) => div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .h_full()
                .child(div().flex().flex_1().min_h_0().min_w_0().child(content))
                .child(dock)
                .into_any_element(),
            None => content,
        };
        // With nothing to show the sidebar's column isn't drawn (`theme::sidebar_gone`): the
        // window leaves the gap before the paper it leaves after it, its top a drag area as the
        // title row's.
        let gone = theme::sidebar_gone();
        let left = if gone {
            div()
                .w(theme::sidebar_width())
                .flex_none()
                .h_full()
                .child(drag_area("sidebar-gap", cx).w_full().h(theme::h_bar()))
                .into_any_element()
        } else {
            left.into_any_element()
        };
        div()
            .relative()
            .flex()
            .flex_1()
            .min_h_0()
            .child(left)
            .child(content)
            .when(!gone, |d| d.children(self.render_sidebar_edge(cx)))
            .into_any_element()
    }

    /// The window's status bar for screen readers (#795): the active pane's status row, as one
    /// status bar along the window's bottom edge. NVDA's "read status bar" (NVDA+End) takes the
    /// element at the window's bottom-left corner and looks for a status bar among it and its
    /// parents; the panes' own rows start right of the sidebar, so it never found one. It reaches
    /// past the edges (the corner NVDA uses may be the window's outer one) and is 2 px tall
    /// inside, takes no pointer and draws nothing. Only while a screen reader is attached, and
    /// none while a page (Home, Settings, the Recycle Bin) is shown.
    fn render_status_line(&self, cx: &App) -> Option<AnyElement> {
        if !crate::a11y::active() || self.page_focus(self.focused, cx).is_some() {
            return None;
        }
        let text = self.active_view().read(cx).status_line(cx)?;
        Some(
            div()
                .id("window-status")
                .debug_selector(|| "window-status".to_owned())
                .a11y(gpui::Role::Status, text)
                .absolute()
                .left(px(-STATUS_REACH))
                .right(px(-STATUS_REACH))
                .bottom(px(-STATUS_REACH))
                .h(px(STATUS_REACH + 2.))
                .into_any_element(),
        )
    }
}

impl Workspace {
    /// Tabs on top: each pane draws its own strip in its column (`pane_column` in
    /// `panes.rs`), so there is no strip under the title row to add here. Kept, returning
    /// `None`, for the pages that ask for one.
    pub(super) fn tab_strip_under_bar(
        &self,
        _window: &Window,
        _cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        None
    }

    /// While tabs closed with the mouse keep their widths (#488): watches the window's pointer
    /// and lets them go once it is off the strip. The tabs over the strip take its hover, so the
    /// strip's own hover can't tell.
    fn strip_leave_watch(&self, side: usize, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.strip[side].hold.get()?;
        let ws = cx.entity().downgrade();
        Some(
            gpui::canvas(
                |_, _, _| {},
                move |bounds, (), window, _| {
                    window.on_mouse_event(move |e: &gpui::MouseMoveEvent, phase, _, cx| {
                        if phase == gpui::DispatchPhase::Capture && !bounds.contains(&e.position) {
                            let _ = ws.update(cx, |this, cx| this.strip_left(side, cx));
                        }
                    });
                },
            )
            .absolute()
            .size_full()
            .into_any_element(),
        )
    }

    /// The tabs on top: in a row of their own under the title row, with "+", the drag area, the
    /// Workspaces button and the tab layout button; or (`in_title`) just the tabs, for the title
    /// row that has the rest (`title_bar.rs`), where they shrink further before the "All tabs"
    /// list takes over from the scroll buttons. `part` is which strip: with two sides each has
    /// one, the left one without what the window has once (the Workspaces and layout buttons).
    #[expect(
        clippy::too_many_lines,
        reason = "the strip's parts left to right, as on screen"
    )]
    pub(super) fn render_tab_strip(
        &self,
        side: usize,
        in_title: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // The active tab's highlight travels to the new one when it changes (#605).
        let active = Some(self.panes[side].active_tab().id);
        self.sidebar.read(cx).tabs_glide[side].target(active.as_ref());
        // Row index into the sidebar snapshot (both panes, left then right).
        let offset = (side == 1).then(|| self.panes[0].tabs.len()).unwrap_or(0);
        let gap = theme::s_4();
        let specs: Vec<(gpui::Pixels, gpui::Pixels)> = self.panes[side]
            .tabs
            .iter()
            .enumerate()
            .map(|(ix, tab)| {
                if tab.pinned {
                    // Pinned tabs are as wide as their title needs and don't shrink, like a
                    // browser's (#1513).
                    let w = self.pinned_tab_width(side, ix, window, cx);
                    (w, w)
                } else {
                    (
                        self.unpinned_tab_width(side),
                        crate::theme::scaled_px(tabstrip::TAB_MIN_W),
                    )
                }
            })
            .collect();
        let measured = self.strip[side].tabs_w.get();
        let strip_w = in_title.then(|| self.title_strip_width()).flatten();
        let available = if measured > gpui::Pixels::ZERO {
            measured
        } else if let Some(w) = strip_w {
            w
        } else {
            (self.pane_width_hint(side) - theme::s_16() - crate::theme::scaled_px(120.))
                .max(crate::theme::scaled_px(tabstrip::TAB_MIN_W))
        };
        let rows = tabstrip::layout_tabs(available, &specs, gap);
        let mut tab_ix = 0;
        let row_elems: Vec<AnyElement> = rows
            .iter()
            .map(|row| {
                let last = row.len().saturating_sub(1);
                let tabs: Vec<AnyElement> = row
                    .iter()
                    .enumerate()
                    .filter_map(|(pos, &width)| {
                        let ix = tab_ix;
                        tab_ix += 1;
                        let tab = self.panes[side].tabs.get(ix)?;
                        let pinned = tab.pinned;
                        let strip_close = self.strip_close_shown(side, ix);
                        let id = tab.id;
                        // The gap after a tab is the tab's own (`tab_gap_space`), so the
                        // wrapper carries it instead of the row's flex gap.
                        let after = if pos == last { gpui::Pixels::ZERO } else { gap };
                        Some(
                            div()
                                .relative()
                                .when(pinned, |d| d.flex_none())
                                .w(width + after)
                                .flex_none()
                                .child(
                                    div().w(width).child(self.sidebar.update(cx, |s, cx| {
                                        s.render_tab(offset + ix, strip_close, cx)
                                    })),
                                )
                                .when(pos != last, |d| {
                                    d.child(
                                        self.sidebar
                                            .read(cx)
                                            .tab_gap_space(offset + ix, id, gap),
                                    )
                                })
                                .into_any_element(),
                        )
                    })
                    .collect();
                div()
                    .flex()
                    .items_center()
                    .min_w_0()
                    .children(tabs)
                    .into_any_element()
            })
            .collect();
        let scroll = &self.strip[side].scroll;
        // Tabs fit by shrinking, then wrap; no horizontal scrolling is needed. Keep the reveal
        // bookkeeping harmless for tests that inspect the scroll handle.
        let edges = tabstrip::StripEdges::of(scroll);
        let strip = div()
            .id(("tab-strip", side))
            .debug_selector(move || format!("tab-strip-{side}"))
            .relative()
            .child(self.tab_area_recorder(tabmove::AreaPart::Strip(side)))
            .a11y(gpui::Role::TabList, self.strip_label(side, cx))
            .on_drop(cx.listener(move |this, dragged: &super::DraggedTab, window, cx| {
                this.drop_tab_on_strip(side, dragged, window, cx);
            }))
            .on_scroll(cx.listener(move |this, event: &gpui::ScrollEvent, window, cx| {
                this.scroll_tab_strip(side, event, window, cx);
            }))
            .children(self.strip_leave_watch(side, cx))
            .flex()
            .items_center()
            .gap(theme::s_4())
            .min_w_0()
            .when(in_title, |d| {
                d.h_full()
                    .min_w_0()
                    .when_some(strip_w, gpui::Styled::w)
            })
            .when(!in_title, |d| {
                d.min_h(theme::h_tab_strip())
                    .py(theme::density_px(2., 3., 4.))
                    .pl(crate::theme::density_px(6., 8., 8.))
                    .pr(crate::theme::density_px(6., 8., 8.))
                    .flex_none()
            });
        strip
            .child(self.sidebar.read(cx).tabs_glide[side].layer(scroll.clone()))
            // Maximized, the screen's top edge is the pointer's stop: the tabs reach it, where the
            // title row's drag area would take the click and start moving the window (#1095).
            // Under the tabs' own area, or it would keep the wheel from them.
            .when(in_title && window.is_maximized(), |d| {
                d.child(
                    div()
                        .id("tab-strip-edge")
                        .debug_selector(|| "tab-strip-edge".to_owned())
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .h(tabstrip::top_edge_reach())
                        .cursor_pointer()
                        // Under the pointer the drag area behind it isn't asked: not a caption.
                        .occlude()
                        .on_click(cx.listener(|this, e: &ClickEvent, window, cx| {
                            this.click_tab_column(e.position().x, window, cx);
                        })),
                )
            })
            .child(
                div()
                    .id(("tab-strip-tabs", side))
                    .debug_selector(move || format!("tab-strip-tabs-{side}"))
                    .relative()
                    .flex()
                    .flex_col()
                    .gap(theme::s_2())
                    .min_w_0()
                    .flex_1()
                    .child(Self::measure_tabs_width(&self.strip[side].tabs_w))
                    .children(row_elems),
            )
            .when(in_title && edges.overflow, |d| {
                d.child(Self::all_tabs_list(side, tabstrip::TitleFold::KEPT, cx))
            })
            // After the tabs, so it reads their layout of this frame.
            .when(in_title, |d| d.child(self.strip_watch(side, edges)))
            .when(!in_title, |d| d.children(self.strip_row_end(side, edges, cx)))
            .into_any_element()
    }

    /// What a pane strip's own row has after its tabs: "+", its drag area, and (in the left
    /// pane's strip only, once per window) the saved workspace's name with the Workspaces
    /// button and the tab layout button.
    fn strip_row_end(
        &self,
        side: usize,
        edges: tabstrip::StripEdges,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let (name, command) = super::palette_overlay::new_tab_button_hint(cx);
        let tip = crate::commands::with_key(&name, command, cx);
        let mut end = vec![
            div()
                .id(("strip-new-tab", side))
                .debug_selector(|| "strip-new-tab".to_owned())
                .a11y_button(name)
                .when_some(crate::commands::key_now(command, cx), |d, key| {
                    d.aria_keyshortcuts(key)
                })
                .tooltip_below(tip)
                .size(theme::h_ctl())
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded(theme::r_8())
                .cursor_pointer()
                .hover(|s| s.bg(theme::wash_strong()))
                .child(
                    gpui::svg()
                        .path(crate::assets::Icon::Plus.path())
                        .size(theme::icon())
                        .text_color(theme::text_muted()),
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    // "+" belongs to this pane: focus it first, then the palette (which opens
                    // in the focused pane).
                    this.activate_side(side, window, cx);
                    this.open_palette(&OpenPalette, window, cx);
                }))
                .into_any_element(),
            strip_drag_area(side, cx)
                .debug_selector(|| "strip-drag".to_owned())
                .flex_none()
                .w(theme::s_32())
                .h_full()
                .into_any_element(),
        ];
        if side == 0 {
            // The saved workspace this window shows, muted before its button (#269).
            end.extend(self.workspace_label(cx).map(|label| {
                label
                    .max_w(crate::theme::scaled_px(160.))
                    .into_any_element()
            }));
            end.push(Self::workspaces_button(cx.entity().downgrade()).into_any_element());
        }
        // After the tabs, so it reads their layout of this frame.
        end.push(self.strip_watch(side, edges));
        end
    }

    /// "+" of a pane's strip: a new tab in that pane, as Ctrl+T there.
    pub(super) fn new_tab_on(
        &mut self,
        side: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.activate_side(side, window, cx);
        self.open_palette(&OpenPalette, window, cx);
    }

    /// What a pane's strip is called for a screen reader: which side's it is.
    fn strip_label(&self, side: usize, cx: &mut Context<Self>) -> String {
        let label = self.tabs_label(cx);
        let side = if side == 1 {
            t!("split.right_side")
        } else {
            t!("split.left_side")
        };
        crate::a11y::item_label(&label, &[side.into_owned()])
    }
}
