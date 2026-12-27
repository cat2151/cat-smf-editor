use super::*;

impl Session {
    pub(super) fn list(&mut self, ui: &mut egui::Ui) -> Action {
        if let Some(error) = &self.error {
            ui.colored_label(egui::Color32::LIGHT_RED, error);
        }
        if let Some(naming) = &mut self.naming {
            let action = naming.show(ui);
            ui.add_enabled_ui(false, |ui| self.rows(ui, None));
            return action;
        }
        let can_name = self.can_name();
        // Only a history has files to name.
        let edit = self
            .history
            .is_some()
            .then(|| ui.add_enabled(can_name, egui::Button::new(t("layout_history_edit_name"))));
        let last = self.rows.len();
        let pinnable = self.pinnable(self.selected);
        let keys = ui.input_mut(|input| {
            let none = egui::Modifiers::NONE;
            if input.consume_key(none, egui::Key::Escape) {
                Action::Cancel
            } else if input.consume_key(none, egui::Key::Enter) {
                Action::Confirm
            } else if input.consume_key(none, egui::Key::ArrowUp) {
                Action::Select(self.selected.saturating_sub(1))
            } else if input.consume_key(none, egui::Key::ArrowDown) {
                Action::Select((self.selected + 1).min(last))
            } else if can_name && input.consume_key(none, egui::Key::F2) {
                Action::EditName
            } else if pinnable && input.consume_key(none, egui::Key::P) {
                Action::TogglePin(self.selected)
            } else {
                Action::None
            }
        });
        let scroll = match keys {
            Action::Select(index) => Some(index),
            _ => None,
        };
        let clicked = self.rows(ui, scroll);
        match (keys, clicked) {
            (Action::None, _) if edit.is_some_and(|edit| edit.clicked()) => Action::EditName,
            (Action::None, Some(action)) => action,
            (keys, _) => keys,
        }
    }

    /// What a click on a row asks for; `scroll` is the row the keys moved to.
    fn rows(&self, ui: &mut egui::Ui, scroll: Option<usize>) -> Option<Action> {
        egui::ScrollArea::vertical()
            .show(ui, |ui| {
                let original = t("layout_history_original");
                let label = match self.original_entry().and_then(history::Entry::name) {
                    Some(name) => format!("{name}  ·  {original}"),
                    None => original.into(),
                };
                let mut clicked = self.draw_row(ui, scroll, ORIGINAL_ROW, &label, None);
                for (index, row) in self.rows.iter().enumerate() {
                    let index = index + ORIGINAL_ROW + 1;
                    let error = row.spec.as_ref().err().map(String::as_str);
                    let action = ui
                        .horizontal(|ui| {
                            let pin = row
                                .entry
                                .as_ref()
                                .and_then(|entry| pin_button(ui, entry).then_some(index));
                            let selected = self.draw_row(ui, scroll, index, &row.label, error);
                            pin.map(Action::TogglePin).or(selected)
                        })
                        .inner;
                    clicked = clicked.or(action);
                }
                clicked
            })
            .inner
    }

    /// `Select(index)` when the row was clicked. A row that cannot be read shows why in red.
    fn draw_row(
        &self,
        ui: &mut egui::Ui,
        scroll: Option<usize>,
        index: usize,
        label: &str,
        error: Option<&str>,
    ) -> Option<Action> {
        let selected = self.selected == index;
        let text = match error {
            Some(error) => {
                egui::RichText::new(format!("{label}: {error}")).color(egui::Color32::LIGHT_RED)
            }
            None => egui::RichText::new(label),
        };
        let response = ui.selectable_label(selected, text);
        if scroll == Some(index) {
            response.scroll_to_me(None);
        }
        response.clicked().then_some(Action::Select(index))
    }
}

/// The pin of a history row, lit while pinned; `true` when clicked.
fn pin_button(ui: &mut egui::Ui, entry: &history::Entry) -> bool {
    let pinned = entry.pinned();
    let label = if pinned {
        t("layout_history_unpin")
    } else {
        t("layout_history_pin")
    };
    let button = egui::Button::selectable(pinned, "").min_size(egui::vec2(24.0, 18.0));
    let response = ui.add_enabled(entry.snapshot.is_ok(), button);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, response.enabled(), pinned, label)
    });
    let center = response.rect.center();
    let stroke = ui.style().interact_selectable(&response, pinned).fg_stroke;
    let outline = [
        (-4.0, -5.0),
        (4.0, -5.0),
        (3.0, -3.0),
        (3.0, -1.0),
        (5.0, 1.0),
        (-5.0, 1.0),
        (-3.0, -1.0),
        (-3.0, -3.0),
    ];
    ui.painter().add(egui::Shape::closed_line(
        outline
            .into_iter()
            .map(|(x, y)| center + egui::vec2(x, y))
            .collect(),
        stroke,
    ));
    ui.painter().line_segment(
        [center + egui::vec2(0.0, 1.0), center + egui::vec2(0.0, 5.0)],
        stroke,
    );
    response.on_hover_text(label).clicked()
}

impl Naming {
    /// Enter saves and Escape gives up, except while the IME is composing.
    fn show(&mut self, ui: &mut egui::Ui) -> Action {
        crate::view::text_input::keep_ime(ui.ctx());
        let none = egui::Modifiers::NONE;
        let mut save = ui.input_mut(|input| input.consume_key(none, egui::Key::Enter));
        let mut cancel = ui.input_mut(|input| input.consume_key(none, egui::Key::Escape));
        let field = ui.add(egui::TextEdit::singleline(&mut self.draft));
        if std::mem::take(&mut self.focus) {
            field.request_focus();
        }
        ui.horizontal(|ui| {
            save |= ui.button(t("rename_rename_enter")).clicked();
            cancel |= ui.button(t("rename_cancel_esc")).clicked();
        });
        if cancel {
            Action::CancelName
        } else if save {
            Action::SaveName
        } else {
            Action::None
        }
    }
}
