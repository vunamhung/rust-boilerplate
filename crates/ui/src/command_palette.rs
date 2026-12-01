use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::{Context, Entity, ParentElement as _, Styled as _, Window, div};
use rust_i18n::t;

use crate::workspace_view::{ActiveSection, WorkspaceView};

/// Opens the quick-action command palette dialog (`Cmd/Ctrl+K`).
pub fn open_command_palette(
    entity: Entity<WorkspaceView>,
    window: &mut Window,
    cx: &mut Context<'_, WorkspaceView>,
) {
    window.open_dialog(cx, move |dialog, _, _| {
        let e_notes = entity.clone();
        let e_settings = entity.clone();
        let e_theme = entity.clone();
        dialog
            .title(t!("command.palette_title").into_owned())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(t!("command.palette_hint").into_owned())
                    .child(
                        Button::new("cmd-notes")
                            .ghost()
                            .label(t!("sidebar.notes").into_owned())
                            .on_click(move |_, window, cx| {
                                e_notes.update(cx, |view, cx| {
                                    view.set_section(ActiveSection::Notes, cx);
                                });
                                window.close_dialog(cx);
                            }),
                    )
                    .child(
                        Button::new("cmd-settings")
                            .ghost()
                            .label(t!("sidebar.settings").into_owned())
                            .on_click(move |_, window, cx| {
                                e_settings.update(cx, |view, cx| {
                                    view.set_section(ActiveSection::Settings, cx);
                                });
                                window.close_dialog(cx);
                            }),
                    )
                    .child(
                        Button::new("cmd-theme")
                            .ghost()
                            .label(t!("theme.toggle").into_owned())
                            .on_click(move |_, window, cx| {
                                e_theme.update(cx, |view, cx| {
                                    view.toggle_theme(cx);
                                });
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}
