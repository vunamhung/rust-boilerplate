use app_core::{ThemePreference, format_unix_timestamp};
use gpui_kit::base::{Selectable as _, StyledExt as _};
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _,
    button::{Button, ButtonVariants as _},
    checkbox::Checkbox,
    input::{Input, InputState},
    radio::RadioGroup,
};
use gpui_kit::{
    Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _, Styled as _, div,
    px, uniform_list,
};
use rust_i18n::t;

use crate::workspace_view::{ActiveSection, WorkspaceView};

/// Renders the left navigation sidebar.
pub fn render_sidebar(
    section: ActiveSection,
    cx: &mut Context<'_, WorkspaceView>,
) -> impl IntoElement {
    div()
        .w(px(210.0))
        .h_full()
        .flex()
        .flex_col()
        .gap_1()
        .p_3()
        .border_r_1()
        .border_color(cx.theme().border)
        .child(
            div()
                .px_2()
                .py_2()
                .font_semibold()
                .child(t!("app.title").into_owned()),
        )
        .child(
            Button::new("nav-notes")
                .ghost()
                .selected(section == ActiveSection::Notes)
                .icon(IconName::File)
                .label(t!("sidebar.notes").into_owned())
                .on_click(cx.listener(|this, _, _, cx| this.set_section(ActiveSection::Notes, cx))),
        )
        .child(
            Button::new("nav-settings")
                .ghost()
                .selected(section == ActiveSection::Settings)
                .icon(IconName::Settings)
                .label(t!("sidebar.settings").into_owned())
                .on_click(
                    cx.listener(|this, _, _, cx| this.set_section(ActiveSection::Settings, cx)),
                ),
        )
}

/// Renders the notes input bar, fuzzy search bar, and virtualized notes list.
pub fn render_notes(
    all_empty: bool,
    filtered_count: usize,
    note_input: &Entity<InputState>,
    search_input: &Entity<InputState>,
    cx: &mut Context<'_, WorkspaceView>,
) -> impl IntoElement {
    let list_body = if all_empty {
        div()
            .py_6()
            .text_sm()
            .text_color(cx.theme().muted_foreground)
            .child(t!("notes.empty").into_owned())
            .into_any_element()
    } else if filtered_count == 0 {
        div()
            .py_6()
            .text_sm()
            .text_color(cx.theme().muted_foreground)
            .child(t!("notes.no_matches").into_owned())
            .into_any_element()
    } else {
        uniform_list(
            "notes-list",
            filtered_count,
            cx.processor(|this, range: std::ops::Range<usize>, _window, cx| {
                this.filtered_notes()[range]
                    .iter()
                    .map(|note| {
                        let id = note.id;
                        let uid = u64::try_from(id).unwrap_or_default();
                        let timestamp = format_unix_timestamp(note.created_at);
                        div().pb_2().child(
                            div()
                                .id(("note-row", uid))
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_3()
                                .px_3()
                                .py_2()
                                .rounded_md()
                                .border_1()
                                .border_color(cx.theme().border)
                                .child(
                                    Checkbox::new(("note-chk", uid))
                                        .checked(note.completed)
                                        .label(note.title.clone())
                                        .on_change(cx.listener(move |this, _, _, cx| {
                                            this.toggle_note(id, cx);
                                        })),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(cx.theme().muted_foreground)
                                                .child(timestamp),
                                        )
                                        .child(
                                            Button::new(("note-del", uid))
                                                .ghost()
                                                .xsmall()
                                                .icon(IconName::Delete)
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.delete_note(id, cx);
                                                })),
                                        ),
                                ),
                        )
                    })
                    .collect()
            }),
        )
        .flex_1()
        .size_full()
        .into_any_element()
    };

    div()
        .flex()
        .flex_col()
        .gap_3()
        .flex_1()
        .min_h_0()
        .child(
            div()
                .flex()
                .gap_2()
                .child(div().flex_1().child(Input::new(note_input)))
                .child(
                    Button::new("add-note")
                        .primary()
                        .icon(IconName::Plus)
                        .label(t!("notes.add").into_owned())
                        .on_click(cx.listener(|this, _, window, cx| this.submit_note(window, cx))),
                ),
        )
        .child(
            Input::new(search_input)
                .cleanable(true)
                .prefix(Icon::new(IconName::Search).small()),
        )
        .child(list_body)
}

/// Renders the preferences panel.
pub fn render_settings(
    theme: ThemePreference,
    cx: &mut Context<'_, WorkspaceView>,
) -> impl IntoElement {
    let selected = match theme {
        ThemePreference::System => Some(0),
        ThemePreference::Light => Some(1),
        ThemePreference::Dark => Some(2),
    };
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .font_semibold()
                .child(t!("settings.title").into_owned()),
        )
        .child(div().child(t!("settings.theme_label").into_owned()))
        .child(
            RadioGroup::new("theme-radio")
                .children([
                    t!("theme.system").into_owned(),
                    t!("theme.light").into_owned(),
                    t!("theme.dark").into_owned(),
                ])
                .selected_index(selected)
                .on_change(cx.listener(|this, idx, _, cx| {
                    let pref = match *idx {
                        1 => ThemePreference::Light,
                        2 => ThemePreference::Dark,
                        _ => ThemePreference::System,
                    };
                    this.set_theme(pref, cx);
                })),
        )
}
