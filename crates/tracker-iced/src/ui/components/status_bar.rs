use crate::data::entry::TimeEntry;
use chrono::{DateTime, Utc};
use iced::widget::{button, row, text, text_input};
use iced::{Element, Length};
use iced_fonts::bootstrap;

#[derive(Debug, Clone)]
pub enum Message {
    InputChanged(String),
    Submit,
    OpenReview,
}

#[derive(Debug, Clone)]
pub enum Action {
    SubmitTask(String),
    OpenReview,
}

#[derive(Default)]
pub struct State {
    input: String,
}

impl State {
    pub fn update(
        &mut self,
        message: Message,
        _entries: &[TimeEntry],
        _active_entry: &Option<TimeEntry>,
    ) -> Option<Action> {
        match message {
            Message::InputChanged(value) => {
                self.input = value;
                None
            }
            Message::Submit => {
                let name = self.input.trim().to_string();
                if name.is_empty() {
                    return None;
                }
                self.input.clear();
                Some(Action::SubmitTask(name))
            }
            Message::OpenReview => Some(Action::OpenReview),
        }
    }
}

pub fn view<'a>(
    state: &'a State,
    entries: &'a [TimeEntry],
    active_entry: &'a Option<TimeEntry>,
) -> Element<'a, Message> {
    let total = today_total_minutes(entries, active_entry);
    let h = total / 60;
    let m = total % 60;
    row![
        text(format!("Today: {h}h {m}m")),
        text_input("Add task...", &state.input)
            .on_input(Message::InputChanged)
            .on_submit(Message::Submit)
            .width(Length::Fill),
        button(bootstrap::clock_history())
            .on_press(Message::OpenReview)
            .style(button::text),
    ]
    .padding(8)
    .spacing(8)
    .into()
}

// Sums completed entry minutes for today, plus net minutes for the active entry.
fn today_total_minutes(entries: &[TimeEntry], active_entry: &Option<TimeEntry>) -> i64 {
    let today = Utc::now().format("%Y-%m-%d").to_string();

    let completed: i64 = entries
        .iter()
        .filter(|e| e.started_at.starts_with(&today) && e.minutes.is_some())
        .map(|e| e.minutes.unwrap_or(0))
        .sum();

    let active: i64 = active_entry
        .as_ref()
        .filter(|e| e.started_at.starts_with(&today))
        .and_then(|e| {
            let effective_now = if let Some(p) = &e.paused_at {
                DateTime::parse_from_rfc3339(p).ok()?.with_timezone(&Utc)
            } else {
                Utc::now()
            };
            DateTime::parse_from_rfc3339(&e.started_at).ok().map(|dt| {
                let gross = (effective_now - dt.with_timezone(&Utc))
                    .num_minutes()
                    .max(0);
                (gross - e.total_paused).max(0)
            })
        })
        .unwrap_or(0);

    completed + active
}
