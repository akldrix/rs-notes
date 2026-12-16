use gpui::{IntoElement, div, prelude::*, px, rgb};

pub fn render() -> impl IntoElement {
    div()
        .w(px(220.0))
        .h_full()
        .p_4()
        .flex()
        .flex_col()
        .gap_3()
        .bg(rgb(0x181825))
        .text_color(rgb(0xcdd6f4))
        .child(div().text_lg().child("Rs Notes"))
        .child(
            div()
                .mt_4()
                .text_sm()
                .text_color(rgb(0x6c7086))
                .child("LIBRARY"),
        )
        .child("All notes")
        .child("Favorites")
        .child("Pinned")
        .child("Archive")
        .child("Trash")
        .child(
            div()
                .mt_4()
                .text_sm()
                .text_color(rgb(0x6c7086))
                .child("FOLDERS"),
        )
        .child("+ New folder")
        .child(div().flex_1().justify_end().child("Settings"))
}
