// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! A tab keeps its search (#1174): what a search is made of, and how a tab takes it back, is in
//! `explorer/kept_search.rs`; the search itself rides with the saved tab
//! (`saved_workspaces::tab_search`). Here the shown tabs run theirs once their folders list.

use gpui::Context;

use super::Workspace;
use crate::explorer::Explorer;

impl Workspace {
    /// The tabs on screen run the searches they were given back, each once its folder is listed.
    /// One under a page (Home) waits until the page is left, and one in a tab behind the others
    /// until that tab is shown.
    pub(super) fn run_kept_searches(&self, cx: &mut Context<Self>) {
        for group in &self.panes {
            let view = group.active_view();
            if view.read(cx).kept_search_ready() && self.page_icon(view.entity_id()).is_none() {
                view.update(cx, Explorer::run_kept_search);
            }
        }
    }
}
