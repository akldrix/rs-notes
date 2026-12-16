use gpui::{IntoElement, div, prelude::*, rgb};

pub fn render() -> impl IntoElement {
    div()
        .flex_1()
        .h_full()
        .p_6()
        .flex()
        .flex_col()
        .gap_4()
        .bg(rgb(0x1e1e2e))
        .text_color(rgb(0xcdd6f4))
        .child(div().text_2xl().child("Welcome to RustNotes"))
        .child(
            div()
                .flex()
                .gap_3()
                .text_sm()
                .text_color(rgb(0xa6adc8))
                .child("B")
                .child("I")
                .child("U")
                .child("H")
                .child("Link")
                .child("Image"),
        )
        .child(div().flex_1().mt_3().text_color(rgb(0xcdd6f4)).child(
            "Welcome to RustNotes!\n\n\
                     This is your first note.\n\n\
                     You can write anything here.",
        ))
        .child(
            div()
                .text_xs()
                .text_color(rgb(0x6c7086))
                .child("Markdown  |  Local storage"),
        )
}
