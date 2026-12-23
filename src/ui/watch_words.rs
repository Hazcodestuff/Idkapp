//! "Watch words": the words to watch for in incoming messages, and what has
//! matched them.
//!
//! Read-only by design. A match is noted and listed here with the message it
//! came in, so a busy group can be kept an eye on without reading every
//! message; nothing is sent, deleted, reacted to or changed, on this device or
//! on WhatsApp.

use egui::{Align, Layout};

use super::widgets;
use crate::app::App;
use crate::i18n::gettext;
use crate::model::{Action, WatchHit};
use crate::theme::{self, Icon};

pub fn show(app: &mut App, ui: &mut egui::Ui, hits: &[WatchHit]) {
    let palette = app.palette;
    let locale = app.locale;
    ui.horizontal(|ui| {
        theme::text(
            ui,
            gettext(locale, "Watch words"),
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
    widgets::rich_text(
        ui,
        &gettext(
            locale,
            "One word or phrase per line. Matching ignores case, and only what arrives from other people is watched.",
        ),
        theme::regular(12.5),
        palette.secondary,
    );
    ui.add_space(6.0);
    ui.add(
        egui::TextEdit::multiline(&mut app.watch_draft)
            .desired_rows(3)
            .desired_width(f32::INFINITY),
    );
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if theme::pill_button(ui, &palette, &gettext(locale, "Save"), false).clicked() {
            let words: Vec<String> = app
                .watch_draft
                .split(['\n', ','])
                .map(str::trim)
                .filter(|word| !word.is_empty())
                .map(str::to_owned)
                .collect();
            app.actions.push(Action::SetWatchWords(words));
            app.toast(gettext(locale, "Watch words saved"));
        }
        if !app.settings.watch_words.is_empty()
            && theme::pill_button(ui, &palette, &gettext(locale, "Clear"), false).clicked()
        {
            app.watch_draft.clear();
            app.actions.push(Action::SetWatchWords(Vec::new()));
        }
    });
    ui.add_space(12.0);
    widgets::rich_text(
        ui,
        &gettext(locale, "What matched"),
        theme::medium(13.0),
        palette.text,
    );
    let height = widgets::dialog_scroll_height(ui);
    egui::ScrollArea::vertical()
        .id_salt("watch-hits")
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
        .max_height(height)
        .min_scrolled_height(height)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.add_space(4.0);
            if hits.is_empty() {
                widgets::rich_text(
                    ui,
                    &gettext(locale, "Nothing has matched yet."),
                    theme::regular(13.0),
                    palette.secondary,
                );
            }
            for hit in hits {
                let when = crate::util::chat_stamp(locale, hit.at);
                let label = match &hit.sender {
                    Some(sender) => format!("{} · {sender} · {}", hit.word, hit.preview),
                    None => format!("{} · {when} · {}", hit.word, hit.preview),
                };
                if widgets::menu_item(ui, &palette, Some(Icon::Eye), &label) {
                    app.actions.push(Action::CloseDialog);
                    app.actions.push(Action::OpenMessage {
                        chat: hit.chat.clone(),
                        message: hit.message.clone(),
                    });
                }
            }
            ui.add_space(4.0);
        });
}
