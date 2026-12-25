//! The error window, shown by a copy of the app started with `--crash-report`. Native, not a
//! web view: the web view may be the very thing that is missing.

use std::path::Path;

use rfd::{MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};

use super::log;
use crate::i18n::{Locale, for_tag};
use crate::settings::Settings;

const SHOWN_LINES: usize = 12;
const COPIED_LINES: usize = 300;

pub fn show() {
    let t = locale();
    let dir = log::dir();
    let (shown, copied) = match &dir {
        Some(d) => (
            text(t, &log::tail(d, SHOWN_LINES), d),
            text(t, &log::tail(d, COPIED_LINES), d),
        ),
        None => (t.t("crashText"), t.t("crashText")),
    };
    let (copy, open) = (t.t("crashCopy"), t.t("crashOpenLogs"));
    loop {
        let choice = MessageDialog::new()
            .set_level(MessageLevel::Error)
            .set_title(t.t("crashTitle"))
            .set_description(&shown)
            .set_buttons(MessageButtons::YesNoCancelCustom(
                copy.clone(),
                open.clone(),
                t.t("crashClose"),
            ))
            .show();
        match choice {
            // The window closes on any button; it comes back so the person can still open the
            // folder after copying.
            MessageDialogResult::Custom(c) if c == copy => copy_text(&copied),
            MessageDialogResult::Custom(c) if c == open => {
                if let Some(d) = &dir {
                    let _ = open_folder(d);
                }
                return;
            }
            _ => return,
        }
    }
}

fn text(t: &Locale, tail: &str, dir: &Path) -> String {
    let at = t.with(
        "crashLogAt",
        "path",
        &dir.join(log::FILE).display().to_string(),
    );
    format!("{}\n\n{tail}\n\n{at}", t.t("crashText"))
}

fn locale() -> &'static Locale {
    let tag = crate::bootstrap::data_dir().map_or("en", |d| {
        Settings::load(&d.join("settings.json")).language.tag()
    });
    for_tag(tag)
}

fn copy_text(text: &str) {
    if let Ok(mut clipboard) = arboard::Clipboard::new() {
        let _ = clipboard.set_text(text);
    }
}

pub fn open_folder(dir: &Path) -> std::io::Result<()> {
    let opener = if cfg!(windows) {
        "explorer.exe"
    } else {
        "open"
    };
    std::process::Command::new(opener)
        .arg(dir)
        .spawn()
        .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_text_has_the_message_the_log_and_where_it_is() {
        let t = for_tag("en");
        let shown = text(t, "12:00 panic: boom", Path::new("logs"));
        assert!(shown.starts_with(&t.t("crashText")));
        assert!(shown.contains("12:00 panic: boom"));
        assert!(shown.ends_with(&t.with(
            "crashLogAt",
            "path",
            &Path::new("logs").join("rc4.log").display().to_string()
        )));
        assert_ne!(t.t("crashText"), "crashText", "the key is translated");
    }
}
