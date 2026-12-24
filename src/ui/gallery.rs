//! The gallery: every picture, clip and sticker across the chats, in one
//! grid he can search and narrow, with the save the message itself offers.
//!
//! The tiles come from the archive rather than from the chats in memory, so a
//! picture in a chat he has not opened in weeks still shows. A locked chat
//! keeps its media out of the grid, as it keeps its messages off the window.

use egui::{Rect, Sense, Vec2};

use super::widgets;
use crate::app::App;
use crate::i18n::gettext;
use crate::model::{Action, GalleryHit};
use crate::theme::{self, Icon};

/// The filters the gallery offers, in the order its chips show them: the
/// content kind the archive matches, and the words the chip reads.
const FILTERS: [(Option<&str>, &str); 4] = [
    (None, "All"),
    (Some("image"), "Photos"),
    (Some("video"), "Videos"),
    (Some("sticker"), "Stickers"),
];

/// Draws the gallery over the chat list: its search, its filters and its grid.
/// Its title and its way back are in the list header above.
pub(super) fn panel(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    // A way out that does not depend on the list header, so the grid can
    // never trap the reader in it.
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(14, 6))
        .show(ui, |ui| {
            if theme::icon_button(
                ui,
                Icon::ArrowLeft,
                18.0,
                palette.secondary,
                palette.text,
                &gettext(locale, "Back to chats"),
            )
            .clicked()
            {
                app.show_gallery = false;
            }
        });
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(14, 6))
        .show(ui, |ui| {
            // The words are edited in a copy, so a frame that changes nothing
            // does not ask the archive again.
            let mut query = app.gallery_query.clone();
            let field = ui.add(
                egui::TextEdit::singleline(&mut query)
                    .hint_text(gettext(locale, "Search the gallery").as_ref())
                    .desired_width(f32::INFINITY),
            );
            if field.changed() {
                app.gallery_query = query;
                app.reload_gallery();
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                for (kind, label) in FILTERS {
                    let selected = app.gallery_kind.as_deref() == kind;
                    if ui
                        .selectable_label(selected, gettext(locale, label).as_ref())
                        .clicked()
                        && !selected
                    {
                        app.gallery_kind = kind.map(str::to_owned);
                        app.reload_gallery();
                    }
                }
            });
        });
    // Taken for the frame rather than cloned: the tiles only push actions.
    let hits = std::mem::take(&mut app.gallery);
    if hits.is_empty() {
        ui.add_space(24.0);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new(gettext(locale, "No media").as_ref())
                    .font(theme::regular(13.0))
                    .color(palette.dim),
            );
            let hint = if app.gallery_loading {
                gettext(locale, "Looking through the archive")
            } else {
                gettext(locale, "Photos, videos and stickers from every chat show here.")
            };
            ui.label(
                egui::RichText::new(hint.as_ref())
                    .font(theme::regular(12.0))
                    .color(palette.dim),
            );
        });
        app.gallery = hits;
        return;
    }
    let width = (ui.available_width() - 28.0).max(96.0);
    let gap = 4.0;
    let columns = (((width + gap) / (96.0 + gap)).floor() as usize).max(3);
    let cell = (width - (columns - 1) as f32 * gap) / columns as f32;
    ui.add_space(4.0);
    ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
    egui::ScrollArea::vertical()
        .id_salt("gallery-grid")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let rows = hits.len().div_ceil(columns);
            for row in 0..rows {
                ui.horizontal(|ui| {
                    ui.add_space(14.0);
                    for column in 0..columns {
                        let Some(hit) = hits.get(row * columns + column) else {
                            break;
                        };
                        let (rect, response) =
                            ui.allocate_exact_size(Vec2::splat(cell), Sense::click());
                        let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
                        tile(app, ui, rect, hit);
                        if response.clicked() {
                            app.actions.push(Action::OpenMessage {
                                chat: hit.chat.clone(),
                                message: hit.item.id.clone(),
                            });
                            app.show_gallery = false;
                        }
                        // A right click saves the file where he keeps his
                        // other downloads, as the message itself does.
                        if response.secondary_clicked()
                            && let Some(path) = &hit.item.path
                            && let Some(name) = path.file_name()
                        {
                            app.actions.push(Action::SaveAttachmentAs {
                                path: path.clone(),
                                name: name.to_string_lossy().into_owned(),
                            });
                        }
                    }
                });
            }
            ui.add_space(12.0);
        });
    app.gallery = hits;
}

/// Paints one square: the stored preview, the file itself, or a plain surface
/// while neither is there, with a play mark on a clip.
fn tile(app: &App, ui: &mut egui::Ui, rect: Rect, hit: &GalleryHit) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let palette = app.palette;
    ui.painter().rect_filled(rect, 6.0, palette.surface);
    let image = match (&hit.item.thumbnail, &hit.item.path) {
        (Some(bytes), _) => {
            let uri = format!("gallery:{}:{}", hit.item.id, hit.item.timestamp);
            crate::image_cache::include(ui.ctx(), &uri, bytes);
            Some(egui::Image::new(uri))
        }
        (None, Some(path)) => Some(widgets::file_image(ui, path)),
        _ => None,
    };
    if let Some(image) = image {
        image.fit_to_exact_size(rect.size()).paint_at(ui, rect);
    } else {
        theme::paint_icon(ui, Icon::Image, rect, 22.0, palette.dim);
    }
    if hit.item.video {
        let disc = Rect::from_center_size(rect.center(), Vec2::splat(30.0));
        ui.painter()
            .circle_filled(disc.center(), 15.0, egui::Color32::from_black_alpha(140));
        theme::paint_icon(ui, Icon::Play, disc, 14.0, egui::Color32::WHITE);
    }
}
