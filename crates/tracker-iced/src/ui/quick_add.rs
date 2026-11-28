use crate::app::{App, Message};
use crate::data::task::Task;
use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Element, Length};
use iced_fonts::bootstrap;

pub const QUICK_ADD_ID: &str = "quick_add_input";

pub fn view(app: &App) -> Element<'_, Message> {
    let input_text = app.quick_add_input.as_str();
    let filtered: Vec<&Task> = app
        .tasks
        .iter()
        .filter(|t| t.name.to_lowercase().contains(&input_text.to_lowercase()))
        .collect();

    let max_idx = if input_text.is_empty() {
        filtered.len().saturating_sub(1)
    } else {
        filtered.len()
    };
    let selected = app.quick_add_selected.min(max_idx);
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
                    .on_press(Message::StartTimer(task.id))
                    .style(button::primary)
            } else {
                button(text(task.name.as_str()))
                    .width(Length::Fill)
                    .on_press(Message::StartTimer(task.id))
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
                .on_press(Message::QuickAddConfirm)
                .style(button::primary)
        } else {
            button(text(format!("Create \"{}\"", input_text)))
                .width(Length::Fill)
                .on_press(Message::QuickAddConfirm)
        };
        rows.push(create_btn.into());
    }

    let list = scrollable(column(rows).spacing(2)).height(Length::Fixed(240.0));

    let panel = column![
        text("Start a task"),
        text_input("Filter or create new...", &app.quick_add_input)
            .id(QUICK_ADD_ID)
            .on_input(Message::QuickAddInputChanged)
            .on_submit(Message::QuickAddConfirm),
        list,
        row![button(bootstrap::x_circle())
            .on_press(Message::CloseQuickAdd)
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
