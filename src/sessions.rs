use termint::{
    enums::Color,
    geometry::Constraint,
    style::{Style, Stylize},
    term::{backend::KeyCode, Action},
    widgets::{Element, Layout, List, Spacer, Span},
};

use crate::{
    app::{App, Screen},
    scramble::Scramble,
};

impl App {
    /// Gets the sessions list view element.
    pub fn sessions_view<M: Clone>(&self) -> Element<M> {
        let mut layout: Layout<M> = Layout::vertical();
        layout.push(Spacer::new(), Constraint::Fill(1));
        layout.push(self.title(), Constraint::Length(6));
        layout.push(Spacer::new(), Constraint::Length(1));
        layout.push(self.list(), Constraint::Fill(1));
        layout.push(self.sessions_help(), Constraint::Length(1));
        layout.into()
    }

    /// Listens to pressed keys while showing Sessions screen
    pub fn listen_sessions(&mut self, code: KeyCode) -> Action {
        match code {
            KeyCode::Up | KeyCode::Char('k') | KeyCode::Char('K') => {
                {
                    let mut state = self.sessions_state.borrow_mut();
                    if let Some(sel) = state.selected {
                        state.selected = Some(sel.saturating_sub(1));
                    }
                }
                Action::RERENDER
            }
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Char('J') => {
                {
                    let mut state = self.sessions_state.borrow_mut();
                    if let Some(sel) = state.selected {
                        if sel + 1 < self.stats.sessions.len() {
                            state.selected = Some(sel + 1);
                        }
                    }
                }
                Action::RERENDER
            }
            KeyCode::Enter => {
                let Some(sel) = self.sessions_state.borrow().selected else {
                    return Action::NONE;
                };

                let session =
                    self.stats.get_sessions().get(sel).unwrap().to_string();
                let Some(session_info) = self.stats.get_session(&session)
                else {
                    return Action::NONE;
                };

                let mut scramble = Scramble::new(&session_info.scramble_type);
                scramble.generate();
                self.scramble = Some(scramble);

                self.session = Some(session);
                self.screen = Screen::Timer;
                Action::RENDER
            }
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => {
                Action::QUIT
            }
            _ => Action::NONE,
        }
    }

    /// Inserts title to the given block
    fn title<M: Clone>(&self) -> Layout<M> {
        let title = format!(
            "{}\n{}\n{}\n{}\n{}\n{}",
            "██████╗ ███████╗████████╗██╗███╗   ███╗███████╗██████╗ ",
            "██╔══██╗██╔════╝╚══██╔══╝██║████╗ ████║██╔════╝██╔══██╗",
            "██████╔╝███████╗   ██║   ██║██╔████╔██║█████╗  ██████╔╝",
            "██╔══██╗╚════██║   ██║   ██║██║╚██╔╝██║██╔══╝  ██╔══██╗",
            "██║  ██║███████║   ██║   ██║██║ ╚═╝ ██║███████╗██║  ██║",
            "╚═╝  ╚═╝╚══════╝   ╚═╝   ╚═╝╚═╝     ╚═╝╚══════╝╚═╝  ╚═╝",
        );

        let mut layout = Layout::horizontal().center();
        layout.push(
            Span::new(title).fg(Color::DarkCyan),
            Constraint::Length(56),
        );
        layout
    }

    fn list<M: Clone>(&self) -> Layout<M> {
        let mut layout = Layout::horizontal().center();
        let keys = self.stats.get_sessions();
        if keys.is_empty() {
            layout.push("No sessions...", Constraint::Min(0));
        } else {
            layout.push(
                List::new(keys, self.sessions_state.clone())
                    .selected_style(Style::new().fg(Color::DarkCyan))
                    .auto_scroll(),
                Constraint::Length(5),
            );
        }
        layout
    }

    /// Gets sessions help layout
    fn sessions_help<M: Clone>(&self) -> Layout<M> {
        let mut layout = Layout::horizontal();
        layout.push(
            Span::new("[↑|k]Move up ").fg(Color::Gray),
            Constraint::Min(0),
        );
        layout.push(
            Span::new("[↓/j]Move down ").fg(Color::Gray),
            Constraint::Min(0),
        );
        layout.push(
            Span::new("[Enter]Select session ").fg(Color::Gray),
            Constraint::Min(0),
        );
        layout.push(
            Span::new("[Esc|q]Quit ").fg(Color::Gray),
            Constraint::Min(0),
        );
        layout
    }
}
