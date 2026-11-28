use crate::data::task::TaskStatus;
use crate::ui::components::quick_add;
use crate::ui::components::status_bar;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum Message {
    // --- Tracker screen ---
    // Defaults
    Tick,
    StartTimer(Uuid),
    CycleStatus(Uuid),
    PauseTimer,
    ResumeTimer,
    OpenReview,

    // Edit task panel
    OpenEditTask(Uuid),
    CloseEditTask,
    EditTaskName(String),
    EditUrgentChanged(bool),
    EditImportantChanged(bool),
    EditDescriptionChanged(iced::widget::text_editor::Action),
    SaveEditTask,

    // Deletion
    RequestDeleteTask(Uuid),
    ConfirmDeleteTask,
    CancelDeleteTask,

    // Stop prompt modal
    OpenStopPrompt,
    StopPromptNoteChange(iced::widget::text_editor::Action),
    StopPromptStatusChanged(TaskStatus),
    ConfirmStop,
    CancelStop,

    // --- Review screen ---
    // Navigation
    CloseReview,
    ReviewPrevDay,
    ReviewNextDay,

    // Inline note editing
    OpenEditNote(Uuid),
    EditNoteChanged(iced::widget::text_editor::Action),
    SaveEditNote,
    CancelEditNote,

    // Deletion
    RequestDeleteEntry(Uuid),
    ConfirmDeleteEntry,
    CancelDeleteEntry,

    // Live notes
    OpenNoteModal,
    NoteModalChanged(iced::widget::text_editor::Action),
    SaveNoteModal,
    CancelNoteModal,

    // Keyboard shortcuts
    SubmitActiveEditor,
    TogglePauseTimer,
    ToggleReview,
    CloseActiveModal,

    // Time Editing
    OpenEditTime(Uuid),
    EditTimeStartChanged(String),
    EditTimeEndChanged(String),
    SaveEditTime,
    CancelEditTime,

    // Copy to clipboard
    CopyEntryNote(String),

    // Wrappers for components internal messages
    QuickAdd(quick_add::Message),
    StatusBar(status_bar::Message),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Screen {
    Tracker,
    Review,
}
