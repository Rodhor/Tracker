use crate::data::task::Task;
use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Element, Length};
use iced_fonts::bootstrap;
use uuid::Uuid;

pub const QUICK_ADD_ID: &str = "quick_add_input";

// Internal messages
#[derive(Debug, Clone)]
pub enum Message {
    Open,
    Close,
    InputChanged(String),
    MoveUp,
    MoveDown,
    SelectTask(Uuid),
    Confirm,
}

// Requests routed to the parent application
#[derive(Debug, Clone)]
pub enum Action {
    StartTask(Uuid),
    CreateAndStart(String),
}

// Internal state of the component
#[derive(Default)]
pub struct State {
    is_open: bool,
    input: String,
    selected: usize,
}

impl State {
    pub fn is_open(&self) -> bool {
        self.is_open
    }
    pub fn close(&mut self) {
        self.is_open = false;
        self.input.clear();
        self.selected = 0;
    }

    pub fn update(&mut self, message: Message, tasks: &[Task]) -> Option<Action> {
        match message {
            Message::Open => {
                self.is_open = true;
                self.input.clear();
                self.selected = 0;
                None
            }
            Message::Close => {
                self.close();
                None
            }
            Message::InputChanged(input) => {
                self.input = input;
                self.selected = 0;
                None
            }
            Message::MoveUp => {
                self.selected = self.selected.saturating_sub(1);
                None
            }
            Message::MoveDown => {
                self.selected = self.selected.saturating_add(1);
                None
            }
            Message::SelectTask(id) => {
                self.close();
                Some(Action::StartTask(id))
            }
            Message::Confirm => {
                // Check if open, if not, do nothing
                if !self.is_open {
                    return None;
                }

                // normalize input to use when filtering tasklist
                let input = self.input.trim().to_string();
                let query = input.to_lowercase();

                // Filter tasks by names containing the input
                let filtered: Vec<_> = tasks
                    .iter()
                    .filter(|task| task.name.to_lowercase().contains(&query))
                    .collect();

                // If a task was selected, use the usize to index into the task
                // and ask the parent app to start said task
                let action = if self.selected < filtered.len() {
                    Some(Action::StartTask(filtered[self.selected].id))

                    // If no task was selected, but input was given, ask the parent to create and start
                    // said task
                } else if !input.is_empty() {
                    Some(Action::CreateAndStart(input))

                    // If neither a task was selected nor input was given, simply do nothing
                } else {
                    None
                };

                // If an action was defined - close the dialog and return the action to the parent
                if action.is_some() {
                    self.close();
                }
                action
            }
        }
    }
}

pub fn view<'a>(state: &'a State, tasks: &'a [Task]) -> Element<'a, Message> {
    let input_text = state.input.as_str();
    let filtered: Vec<&Task> = tasks
        .iter()
        .filter(|t| t.name.to_lowercase().contains(&input_text.to_lowercase()))
        .collect();

    let max_idx = if input_text.is_empty() {
        filtered.len().saturating_sub(1)
    } else {
        filtered.len()
    };
    let selected = state.selected.min(max_idx);
    let mut rows: Vec<Element<Message>> = filtered
        .iter()
        .enumerate()
        .map(|(i, task)| {
            let btn = if i == selected {
                let content: Element<Message> =
                    row![bootstrap::play_fill(), text(task.name.as_str())]
                        .spacing(8)
                        .into();
                button(content)
                    .width(Length::Fill)
                    .on_press(Message::SelectTask(task.id))
                    .style(button::primary)
            } else {
                button(text(task.name.as_str()))
                    .width(Length::Fill)
                    .on_press(Message::SelectTask(task.id))
            };
            btn.into()
        })
        .collect();

    if !input_text.is_empty() {
        let create_btn = if selected == filtered.len() {
            let content: Element<Message> = row![
                bootstrap::plus_circle(),
                text(format!("Create \"{}\"", input_text))
            ]
            .spacing(8)
            .into();
            button(content)
                .width(Length::Fill)
                .on_press(Message::Confirm)
                .style(button::primary)
        } else {
            button(text(format!("Create \"{}\"", input_text)))
                .width(Length::Fill)
                .on_press(Message::Confirm)
        };
        rows.push(create_btn.into());
    }

    let list = scrollable(column(rows).spacing(2)).height(Length::Fixed(240.0));

    let panel = column![
        text("Start a task"),
        text_input("Filter or create new...", &state.input)
            .id(QUICK_ADD_ID)
            .on_input(Message::InputChanged)
            .on_submit(Message::Confirm),
        list,
        row![button(bootstrap::x_circle())
            .on_press(Message::Close)
            .style(button::text),]
        .spacing(8),
    ]
    .spacing(12)
    .padding(24)
    .width(Length::Fixed(420.0));

    container(container(panel).style(container::rounded_box).padding(4))
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
}
