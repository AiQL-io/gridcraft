//! A page that keeps the files ([`crate::Services::host_files`], the web build's `?files=host`): this window edits the
//! one workbook the page sends. What makes, opens, closes, renames or copies a workbook, and the pages about the app,
//! are the page's to offer, so the user's way to them is refused here and not shown.
//!
//! The page itself runs any command: [`SheetApp::as_page`] marks its calls (`window.gridcraft`, a workbook it sends).

use super::{Json, SheetApp, now_ms};

const REFUSAL: &str = "Files are managed on the page this editor is in";

const PAGE_KEEPS: &[&str] = &[
    "file.new",
    "file.open",
    "file.close",
    "file.saveAs",
    "file.exportPdf",
    "file.exportCsv",
    "file.exportHtml",
    // On the File tab, which is not shown.
    "file.options",
    // They make a workbook of the file, or need its path.
    "data.getData",
    "data.fromTextCsv",
    "view.newWindow",
    "window.close",
    "app.checkForUpdates",
    "help.checkForUpdates",
];

/// Dialogs that open or copy a workbook, or are about the app. Save As is not here: Save itself goes through it.
const PAGE_DIALOGS: &[&str] = &["open", "start", "saveCopy", "about", "agents"];

impl SheetApp {
    /// Whether the page keeps the files, so what it offers itself is not shown.
    pub(crate) fn host_files(&self) -> bool {
        self.services.host_files
    }

    /// Whether command `id` is the page's to do, so no control offers it.
    pub(crate) fn host_keeps(&self, id: &str) -> bool {
        self.host_files() && PAGE_KEEPS.contains(&id)
    }

    /// Runs `f` for the page, which may do anything.
    pub(crate) fn as_page<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let before = std::mem::replace(&mut self.page_call, true);
        let result = f(self);
        self.page_call = before;
        result
    }

    /// The refusal for a command the user ran that is the page's to do; `None` lets it run.
    pub(super) fn host_refusal(&mut self, id: &str) -> Option<String> {
        (self.host_keeps(id) && !self.page_call).then(|| {
            self.refuse_file();
            REFUSAL.to_string()
        })
    }

    /// Whether dialog `name` is the page's to offer, telling the user so.
    pub(super) fn host_refuses_dialog(&mut self, name: &str) -> bool {
        let refused = self.host_files() && !self.page_call && PAGE_DIALOGS.contains(&name);
        if refused {
            self.refuse_file();
        }
        refused
    }

    /// Says that files are the page's, such as for a workbook dropped on the window.
    pub fn refuse_file(&mut self) {
        self.toast = Some((REFUSAL.to_string(), now_ms()));
    }

    /// Runs a command that finishes opening the page's own workbook (its password dialog).
    pub(crate) fn run_opening(&mut self, id: &str, params: Json) -> Result<Json, String> {
        self.as_page(|app| app.run(id, params))
    }
}

#[cfg(test)]
mod tests {
    use gridcraft_engine::Session;

    use super::super::json;
    use super::*;
    use crate::{Inbox, Services};

    fn window(host_files: bool) -> (SheetApp, Inbox) {
        let inbox = Inbox::default();
        let mut session = Session::new();
        session.new_workbook();
        (SheetApp::new(session, Services { inbox: Some(inbox.clone()), host_files, ..Default::default() }), inbox)
    }

    fn active(app: &SheetApp) -> Option<u64> {
        app.session.active().map(|d| d.uid)
    }

    #[test]
    fn the_page_sends_the_workbook_and_the_user_cannot_replace_it() {
        let (mut app, inbox) = window(true);
        let empty = active(&app);
        inbox.lock().unwrap().push(("Plan.csv".into(), b"1,2".to_vec()));
        app.poll_async_opens();
        let sent = active(&app);
        assert_ne!(sent, empty, "the page's workbook opens");

        for (id, params) in [
            ("file.new", json!({})),
            ("file.open", json!({"name": "x.csv", "base64": "MQ=="})),
            ("file.close", json!({"force": true})),
            ("file.saveAs", json!({"path": "Other.xlsx"})),
            ("view.newWindow", json!({})),
        ] {
            assert!(app.run(id, params.clone()).is_err(), "{id} is the page's");
            app.run_or_alert(id, params);
            assert!(app.message.is_none(), "{id} by its key opens no message over the sheet");
        }
        for name in ["open", "about", "start"] {
            app.open_dialog(name, json!({}));
            assert!(app.dialog.is_none(), "{name} is the page's");
        }
        assert_eq!(active(&app), sent);
    }

    #[test]
    fn a_call_from_the_page_runs_what_is_refused_to_the_user() {
        let (mut app, _) = window(true);
        let before = active(&app);
        let (requests, waiting) = std::sync::mpsc::channel();
        let (reply, answer) = std::sync::mpsc::channel();
        app.control_rx = Some(waiting);
        let params = json!({"id": "file.new", "params": {}});
        requests.send(crate::control::ControlRequest { method: "engine.execute".into(), params, reply, state: Default::default() }).unwrap();
        crate::control::poll(&mut app, &egui::Context::default());
        let answer = answer.try_recv().unwrap();
        assert_ne!(active(&app), before, "{answer:?}");

        assert!(app.run("file.new", json!({})).is_err(), "the user's commands stay refused after it");
        app.run("file.print", json!({})).unwrap();
    }

    #[test]
    fn the_rest_stays_the_users_and_other_windows_keep_their_files() {
        let (mut app, _) = window(true);
        assert!(app.run("file.saveBytes", json!({"format": "xlsx"})).is_ok(), "Save");
        app.open_dialog("commandSearch", json!({}));
        assert!(app.dialog.is_some());

        let (mut app, _) = window(false);
        let first = active(&app);
        assert!(app.run("file.new", json!({})).is_ok());
        assert_ne!(active(&app), first);
    }
}
