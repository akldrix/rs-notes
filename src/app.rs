use gpui::{Context, FocusHandle, IntoElement, Render, Window, div, prelude::*, rgb};

use crate::{
    ToggleFullscreen,
    models::note::{Note, NoteId},
    ui,
};

pub struct RsNotes {
    notes: Vec<Note>,
    selected_note_id: Option<NoteId>,
    focus_handle: FocusHandle,
}
impl RsNotes {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let notes = vec![
            Note {
                id: 1,
                title: "Welcome to RustNotes".into(),
                content: "Welcome to RustNotes!\n\n\
                          This is your first note.\n\n\
                          Start writing something interesting."
                    .into(),
            },
            Note {
                id: 2,
                title: "Project ideas".into(),
                content: "My project ideas:\n\n\
                          - RustNotes\n\
                          - Personal finance tracker\n\
                          - Task manager"
                    .into(),
            },
        ];
        Self {
            notes,
            selected_note_id: Some(1),
            focus_handle: cx.focus_handle(),
        }
    }
}

impl Render for RsNotes {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selected_note = self
            .notes
            .iter()
            .find(|note| Some(note.id) == self.selected_note_id);

        if !self.focus_handle.is_focused(window) {
            self.focus_handle.focus(window, cx);
        }

        div()
            .size_full()
            .flex()
            .flex_row()
            .bg(rgb(0x1e1e2e))
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|_this, _: &ToggleFullscreen, window, _cx| {
                window.toggle_fullscreen();
            }))
            .child(ui::sidebar::render())
            .child(ui::note_list::render(
                &self.notes,
                self.selected_note_id,
                cx,
                |state: &mut RsNotes, note_id| {
                    state.selected_note_id = Some(note_id);
                },
            ))
            .child(ui::editor::render())
    }
}
