use gpui::{IntoElement, div, prelude::*, px, rgb};

use crate::models::note::{Note, NoteId};

pub fn render<T, F>(
    notes: &[Note],
    selected_note_id: Option<NoteId>,
    cx: &mut Context<'_, T>,
    on_select: F,
) -> impl IntoElement
where
    T: 'static,
    F: Fn(&mut T, NoteId) + Clone + 'static,
{
    let note_items = notes.iter().map(|note| {
        let note_id = note.id;

        let title = note.title.clone();

        let preview = note
            .content
            .lines()
            .find(|line| !line.trim().is_empty())
            .unwrap_or("No preview")
            .to_string();

        let is_selected = Some(note_id) == selected_note_id;

        let on_select = on_select.clone();

        div()
            .id(("note-row", note_id))
            .on_click(cx.listener(move |state, _event, _window, cx| {
                on_select(state, note_id);

                cx.notify();
            }))
            .w_full()
            .p_3()
            .rounded_md()
            .flex()
            .flex_col()
            .gap_2()
            .bg(if is_selected {
                rgb(0x45475a)
            } else {
                rgb(0x313244)
            })
            .text_color(rgb(0xcdd6f4))
            .child(div().text_sm().child(title))
            .child(div().text_xs().text_color(rgb(0xa6adc8)).child(preview))
    });

    div()
        .w(px(280.0))
        .h_full()
        .p_4()
        .flex()
        .flex_col()
        .gap_3()
        .bg(rgb(0x1e1e2e))
        .text_color(rgb(0xcdd6f4))
        .child(div().text_lg().child("All notes"))
        .child(
            div()
                .w_full()
                .p_2()
                .bg(rgb(0x313244))
                .text_color(rgb(0x6c7086))
                .child("Search notes..."),
        )
        .child(
            div()
                .p_2()
                .bg(rgb(0x45475a))
                .rounded_md()
                .child("+ New note"),
        )
        .children(note_items)
}
