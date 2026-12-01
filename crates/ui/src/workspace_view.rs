use app_core::{AppConfig, NewNote, Note, ThemePreference};
use app_infra::{AsyncRuntime, ConfigStore, Database};
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, WindowExt as _,
    button::{Button, ButtonVariants as _},
    checkbox::Checkbox,
    input::{Input, InputEvent, InputState},
    notification::Notification,
    radio::RadioGroup,
};
use gpui_kit::base::{Selectable as _, StyledExt as _};
use gpui_kit::{
    AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, Render, Styled as _, Subscription, Window, div, px,
};
use rust_i18n::t;

use crate::command_palette::open_command_palette;
use crate::theme::{apply_theme, next_theme_preference};

/// Active navigation section inside the main workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveSection {
    Notes,
    Settings,
}

/// Main desktop workspace view demonstrating `gpui-kit`, async SQLite CRUD, and theme persistence.
pub struct WorkspaceView {
    config: AppConfig,
    config_store: ConfigStore,
    db: Database,
    runtime: AsyncRuntime,
    section: ActiveSection,
    notes: Vec<Note>,
    note_input: Entity<InputState>,
    _subscriptions: Vec<Subscription>,
}

impl WorkspaceView {
    /// Constructs the workspace view and triggers the initial async notes load.
    pub fn new(
        config: AppConfig,
        config_store: ConfigStore,
        db: Database,
        runtime: AsyncRuntime,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        let placeholder = t!("notes.placeholder").into_owned();
        let note_input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        let sub = cx.subscribe_in(&note_input, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.submit_note(window, cx);
            }
        });

        let mut view = Self {
            config,
            config_store,
            db,
            runtime,
            section: ActiveSection::Notes,
            notes: Vec::new(),
            note_input,
            _subscriptions: vec![sub],
        };
        view.refresh_notes(cx);
        view
    }

    /// Switches the active sidebar section.
    pub fn set_section(&mut self, section: ActiveSection, cx: &mut Context<'_, Self>) {
        self.section = section;
        cx.notify();
    }

    /// Cycles between light and dark themes and saves the preference.
    pub fn toggle_theme(&mut self, cx: &mut Context<'_, Self>) {
        let next = next_theme_preference(self.config.theme);
        self.set_theme(next, cx);
    }

    fn refresh_notes(&mut self, cx: &mut Context<'_, Self>) {
        let db = self.db.clone();
        let (tx, rx) = async_channel::bounded(1);
        self.runtime.spawn(async move {
            let _ = tx.send(db.list_notes()).await;
        });

        cx.spawn(async move |this, cx| {
            if let Ok(Ok(notes)) = rx.recv().await {
                let _ = this.update(cx, |view, cx| {
                    view.notes = notes;
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn submit_note(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let raw = self.note_input.read(cx).value().to_string();
        let Ok(valid) = NewNote::try_new(raw) else {
            window.push_notification(Notification::error(t!("notes.empty_error").as_ref()), cx);
            return;
        };

        self.note_input.update(cx, |state, cx| state.set_value("", window, cx));
        let db = self.db.clone();
        let (tx, rx) = async_channel::bounded(1);
        self.runtime.spawn(async move {
            let _ = tx.send(db.create_note(&valid)).await;
        });

        cx.spawn(async move |this, cx| {
            if let Ok(Ok(note)) = rx.recv().await {
                let _ = this.update(cx, |view, cx| {
                    view.notes.insert(0, note);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn toggle_note(&mut self, id: i64, cx: &mut Context<'_, Self>) {
        let db = self.db.clone();
        let (tx, rx) = async_channel::bounded(1);
        self.runtime.spawn(async move {
            let _ = tx.send(db.toggle_note(id)).await;
        });

        cx.spawn(async move |this, cx| {
            if let Ok(Ok(updated)) = rx.recv().await {
                let _ = this.update(cx, |view, cx| {
                    if let Some(item) = view.notes.iter_mut().find(|n| n.id == updated.id) {
                        *item = updated;
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn delete_note(&mut self, id: i64, cx: &mut Context<'_, Self>) {
        let db = self.db.clone();
        let (tx, rx) = async_channel::bounded(1);
        self.runtime.spawn(async move {
            let _ = tx.send(db.delete_note(id)).await;
        });

        cx.spawn(async move |this, cx| {
            if let Ok(Ok(())) = rx.recv().await {
                let _ = this.update(cx, |view, cx| {
                    view.notes.retain(|n| n.id != id);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn set_theme(&mut self, pref: ThemePreference, cx: &mut Context<'_, Self>) {
        self.config.theme = pref;
        apply_theme(pref, cx);
        if let Err(err) = self.config_store.save(&self.config) {
            tracing::warn!(%err, "failed to persist theme preference");
        }
        cx.notify();
    }

    fn render_sidebar(&self, cx: &mut Context<'_, Self>) -> impl IntoElement {
        div()
            .w(px(210.0))
            .h_full()
            .flex()
            .flex_col()
            .gap_1()
            .p_3()
            .border_r_1()
            .border_color(cx.theme().border)
            .child(div().px_2().py_2().font_semibold().child(t!("app.title").into_owned()))
            .child(
                Button::new("nav-notes")
                    .ghost()
                    .selected(self.section == ActiveSection::Notes)
                    .icon(IconName::File)
                    .label(t!("sidebar.notes").into_owned())
                    .on_click(cx.listener(|this, _, _, cx| this.set_section(ActiveSection::Notes, cx))),
            )
            .child(
                Button::new("nav-settings")
                    .ghost()
                    .selected(self.section == ActiveSection::Settings)
                    .icon(IconName::Settings)
                    .label(t!("sidebar.settings").into_owned())
                    .on_click(cx.listener(|this, _, _, cx| this.set_section(ActiveSection::Settings, cx))),
            )
    }

    fn render_notes(&self, cx: &mut Context<'_, Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .flex_1()
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(div().flex_1().child(Input::new(&self.note_input)))
                    .child(
                        Button::new("add-note")
                            .primary()
                            .icon(IconName::Plus)
                            .label(t!("notes.add").into_owned())
                            .on_click(cx.listener(|this, _, window, cx| this.submit_note(window, cx))),
                    ),
            )
            .children(self.notes.iter().map(|note| {
                let id = note.id;
                let uid = u64::try_from(id).unwrap_or_default();
                div()
                    .id(("note-row", uid))
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .border_1()
                    .border_color(cx.theme().border)
                    .child(
                        Checkbox::new(("note-chk", uid))
                            .checked(note.completed)
                            .label(note.title.clone())
                            .on_change(cx.listener(move |this, _, _, cx| this.toggle_note(id, cx))),
                    )
                    .child(
                        Button::new(("note-del", uid))
                            .ghost()
                            .xsmall()
                            .icon(IconName::Delete)
                            .on_click(cx.listener(move |this, _, _, cx| this.delete_note(id, cx))),
                    )
            }))
    }

    fn render_settings(&self, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let selected = match self.config.theme {
            ThemePreference::System => Some(0),
            ThemePreference::Light => Some(1),
            ThemePreference::Dark => Some(2),
        };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(div().font_semibold().child(t!("settings.title").into_owned()))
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
}

impl Render for WorkspaceView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let content = match self.section {
            ActiveSection::Notes => self.render_notes(cx).into_any_element(),
            ActiveSection::Settings => self.render_settings(cx).into_any_element(),
        };

        div()
            .id("workspace-root")
            .size_full()
            .flex()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .on_key_down(cx.listener(|_this, event: &KeyDownEvent, window, cx| {
                let cmd_or_ctrl = event.keystroke.modifiers.platform || event.keystroke.modifiers.control;
                if cmd_or_ctrl && event.keystroke.key == "k" {
                    open_command_palette(cx.entity().clone(), window, cx);
                }
            }))
            .child(self.render_sidebar(cx))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .p_4()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(div().text_sm().child(t!("app.subtitle").into_owned()))
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(
                                        Button::new("cmd-palette-btn")
                                            .small()
                                            .icon(IconName::Search)
                                            .label(t!("command.open_palette").into_owned())
                                            .on_click(cx.listener(|_, _, window, cx| {
                                                open_command_palette(cx.entity().clone(), window, cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("theme-toggle-btn")
                                            .small()
                                            .icon(IconName::Sun)
                                            .label(t!("theme.toggle").into_owned())
                                            .on_click(cx.listener(|this, _, _, cx| this.toggle_theme(cx))),
                                    ),
                            ),
                    )
                    .child(content),
            )
    }
}
