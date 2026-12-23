//! "Edit history": what an edited message said before its current text.
//!
//! WhatsApp sends an edit as a replacement, never as a list of versions, so
//! this shows what the archive managed to keep: the original, read back from
//! the message's own protobuf, and each version an edit replaced since. It is
//! read-only: nothing here edits, resends or deletes anything.

use egui::{Align, Layout};

use super::widgets;
use crate::app::App;
use crate::i18n::gettext;
use crate::model::{Action, Content, EditVersion};
use crate::theme::{self, Icon};

pub fn show(app: &mut App, ui: &mut egui::Ui, chat: &str, id: &str, versions: &[EditVersion]) {
    let palette = app.palette;
    let locale = app.locale;
    ui.horizontal(|ui| {
        theme::text(
            ui,
            gettext(locale, "Edit history"),
            theme::semibold(18.0),
            palette.text,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::icon_button(
                ui,
                Icon::X,
                16.0,
                palette.secondary,
                palette.text,
                &gettext(locale, "Close"),
            )
            .clicked()
            {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
    let current = app
        .conversations
        .get(chat)
        .and_then(|conversation| conversation.message(id))
        .map(|message| message.content.clone());
    // Everything below the title scrolls together, as Message info does.
    let height = widgets::dialog_scroll_height(ui);
    egui::ScrollArea::vertical()
        .id_salt(("edit-history", chat, id))
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
        .max_height(height)
        .min_scrolled_height(height)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.add_space(8.0);
            if versions.is_empty() {
                widgets::rich_text(
                    ui,
                    &gettext(
                        locale,
                        "No earlier version was kept for this message. WhatsApp sends an edit as a replacement, so only an edit that arrived while ZapFast was running could be kept.",
                    ),
                    theme::regular(13.5),
                    palette.secondary,
                );
                ui.add_space(10.0);
            }
            for (index, version) in versions.iter().enumerate() {
                let label = match (index, version.at) {
                    (0, None) => gettext(locale, "Original").into_owned(),
                    (_, Some(at)) => gettext(locale, "Edited {time}")
                        .replace("{time}", &crate::util::chat_stamp(locale, at)),
                    _ => gettext(locale, "Version {number}")
                        .replace("{number}", &(index + 1).to_string()),
                };
                widgets::rich_text(ui, &label, theme::medium(12.5), palette.secondary);
                ui.add_space(2.0);
                widgets::rich_text(ui, &said(&version.content), theme::regular(14.0), palette.text);
                ui.add_space(12.0);
            }
            if let Some(current) = &current {
                widgets::rich_text(
                    ui,
                    &gettext(locale, "Current"),
                    theme::medium(12.5),
                    palette.secondary,
                );
                ui.add_space(2.0);
                widgets::rich_text(ui, &said(current), theme::regular(14.0), palette.text);
            }
            ui.add_space(8.0);
        });
}

/// What one version said: its own text or caption, or what it held.
fn said(content: &Content) -> String {
    match content {
        Content::Text { text, .. } => text.clone(),
        other => other.summary(),
    }
}
