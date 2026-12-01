use app_core::{
    AppConfig, CoreError, NewNote, Note, ThemePreference, WindowGeometry, fuzzy_filter,
};
use app_infra::{AsyncRuntime, ConfigStore, Database};
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, WindowExt as _,
    button::Button,
    input::{InputEvent, InputState},
    notification::Notification,
};
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Context, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, KeyDownEvent, ParentElement as _, Render, Styled as _, Subscription, Window, div,
};
use rust_i18n::t;

use crate::command_palette::open_command_palette;
use crate::panels::{render_notes, render_settings, render_sidebar};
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
    window_handle: AnyWindowHandle,
    focus_handle: FocusHandle,
    section: ActiveSection,
    notes: Vec<Note>,
    filtered_notes: Vec<Note>,
    search_query: String,
    note_input: Entity<InputState>,
    search_input: Entity<InputState>,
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
        let input_sub = cx.subscribe_in(&note_input, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.submit_note(window, cx);
            }
        });

        let search_placeholder = t!("notes.search_placeholder").into_owned();
        let search_input = cx.new(|cx| InputState::new(window, cx).placeholder(search_placeholder));
        let search_sub = cx.subscribe_in(&search_input, window, |this, state, event, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.search_query = state.read(cx).value().to_string();
                this.recompute_filter();
                cx.notify();
            }
        });

        let bounds_sub = cx.observe_window_bounds(window, |this, window, _| {
            let size = window.bounds().size;
            let next = WindowGeometry {
                width: f32::from(size.width),
                height: f32::from(size.height),
            }
            .clamped();
            if (this.config.window.width - next.width).abs() >= 4.0
                || (this.config.window.height - next.height).abs() >= 4.0
            {
                this.config.window = next;
                this.save_config_async();
            }
        });

        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);

        let mut view = Self {
            config,
            config_store,
            db,
            runtime,
            window_handle: window.window_handle(),
            focus_handle,
            section: ActiveSection::Notes,
            notes: Vec::new(),
            filtered_notes: Vec::new(),
            search_query: String::new(),
            note_input,
            search_input,
            _subscriptions: vec![input_sub, search_sub, bounds_sub],
        };
        view.refresh_notes(cx);
        view
    }

    /// Returns the filtered notes slice for virtualized rendering.
    #[must_use]
    pub fn filtered_notes(&self) -> &[Note] {
        &self.filtered_notes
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

    /// Applies and persists a theme preference asynchronously.
    pub fn set_theme(&mut self, pref: ThemePreference, cx: &mut Context<'_, Self>) {
        self.config.theme = pref;
        apply_theme(pref, cx);
        self.save_config_async();
        cx.notify();
    }

    /// Validates and persists a new note from the input field.
    pub fn submit_note(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let raw = self.note_input.read(cx).value().to_string();
        let Ok(valid) = NewNote::try_new(raw) else {
            window.push_notification(Notification::error(t!("notes.empty_error").as_ref()), cx);
            return;
        };

        self.note_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        let db = self.db.clone();
        self.spawn_db_task(
            cx,
            move || db.create_note(&valid),
            |view, note, cx| {
                view.notes.insert(0, note);
                view.recompute_filter();
                cx.notify();
            },
        );
    }

    /// Toggles a note's completed state in SQLite.
    pub fn toggle_note(&mut self, id: i64, cx: &mut Context<'_, Self>) {
        let db = self.db.clone();
        self.spawn_db_task(
            cx,
            move || db.toggle_note(id),
            |view, updated, cx| {
                if let Some(item) = view.notes.iter_mut().find(|n| n.id == updated.id) {
                    *item = updated;
                }
                view.recompute_filter();
                cx.notify();
            },
        );
    }

    /// Deletes a note from SQLite.
    pub fn delete_note(&mut self, id: i64, cx: &mut Context<'_, Self>) {
        let db = self.db.clone();
        self.spawn_db_task(
            cx,
            move || db.delete_note(id),
            move |view, (), cx| {
                view.notes.retain(|n| n.id != id);
                view.recompute_filter();
                cx.notify();
            },
        );
    }

    fn recompute_filter(&mut self) {
        self.filtered_notes = fuzzy_filter(&self.notes, &self.search_query, |n| &n.title)
            .into_iter()
            .cloned()
            .collect();
    }

    fn refresh_notes(&mut self, cx: &mut Context<'_, Self>) {
        let db = self.db.clone();
        self.spawn_db_task(
            cx,
            move || db.list_notes(),
            |view, notes, cx| {
                view.notes = notes;
                view.recompute_filter();
                cx.notify();
            },
        );
    }

    fn save_config_async(&self) {
        let store = self.config_store.clone();
        let cfg = self.config.clone();
        self.runtime.spawn_blocking(move || {
            if let Err(err) = store.save(&cfg) {
                tracing::warn!(%err, "failed to persist config");
            }
        });
    }

    fn spawn_db_task<T, F, H>(&self, cx: &mut Context<'_, Self>, work: F, on_ok: H)
    where
        T: Send + 'static,
        F: FnOnce() -> Result<T, CoreError> + Send + 'static,
        H: FnOnce(&mut Self, T, &mut Context<'_, Self>) + 'static,
    {
        let (tx, rx) = async_channel::bounded(1);
        self.runtime.spawn_blocking(move || {
            let _ = tx.send_blocking(work());
        });

        let window_handle = self.window_handle;
        cx.spawn(async move |this, cx| match rx.recv().await {
            Ok(Ok(value)) => {
                let _ = this.update(cx, |view, cx| on_ok(view, value, cx));
            }
            Ok(Err(err)) => {
                tracing::error!(%err, "database operation failed");
                let _ = window_handle.update(cx, |_, window, cx| {
                    window.push_notification(Notification::error(err.to_string()), cx);
                });
            }
            Err(_) => {
                tracing::warn!("background database task channel closed");
            }
        })
        .detach();
    }
}

impl Render for WorkspaceView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let content = match self.section {
            ActiveSection::Notes => render_notes(
                self.notes.is_empty(),
                self.filtered_notes.len(),
                &self.note_input,
                &self.search_input,
                cx,
            )
            .into_any_element(),
            ActiveSection::Settings => render_settings(self.config.theme, cx).into_any_element(),
        };

        div()
            .id("workspace-root")
            .track_focus(&self.focus_handle)
            .size_full()
            .flex()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .on_key_down(cx.listener(|_this, event: &KeyDownEvent, window, cx| {
                let cmd_or_ctrl =
                    event.keystroke.modifiers.platform || event.keystroke.modifiers.control;
                if cmd_or_ctrl && event.keystroke.key == "k" {
                    open_command_palette(cx.entity().clone(), window, cx);
                }
            }))
            .child(render_sidebar(self.section, cx))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .min_h_0()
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
                                                open_command_palette(
                                                    cx.entity().clone(),
                                                    window,
                                                    cx,
                                                );
                                            })),
                                    )
                                    .child(
                                        Button::new("theme-toggle-btn")
                                            .small()
                                            .icon(IconName::Sun)
                                            .label(t!("theme.toggle").into_owned())
                                            .on_click(
                                                cx.listener(|this, _, _, cx| this.toggle_theme(cx)),
                                            ),
                                    ),
                            ),
                    )
                    .child(content),
            )
    }
}
