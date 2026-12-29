use termint::{
    enums::Color,
    geometry::{Constraint, Unit},
    style::Stylize,
    term::{backend::KeyCode, Action},
    widgets::{Block, Element, Grid, Layout, Paragraph, Spacer},
};

use crate::app::{App, Screen};

impl App {
    /// Gets the solve screen view element.
    pub fn solve_view<M: Clone>(&self) -> Element<M> {
        let mut layout = Layout::horizontal();
        layout.push(self.timer_stats(), Constraint::Length(17));
        layout.push(self.solve_details(), Constraint::Fill(1));

        let mut main = Layout::vertical();
        main.push(layout, Constraint::Fill(1));
        main.push(App::solve_help(), Constraint::Min(0));

        main.into()
    }

    /// Listens to pressed keys while showing Solve screen
    pub fn listen_solve(&mut self, code: KeyCode) -> Action {
        match code {
            KeyCode::Up | KeyCode::Char('k') | KeyCode::Char('K') => {
                {
                    let mut state = self.stats_state.borrow_mut();
                    if let Some(sel) = state.selected {
                        state.selected = Some(sel.saturating_sub(1));
                    }
                }
                Action::RERENDER
            }
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Char('J') => {
                {
                    let mut state = self.stats_state.borrow_mut();
                    if let Some(sel) = state.selected {
                        if sel + 1
                            < self
                                .stats
                                .get_session(self.session.as_ref().unwrap())
                                .unwrap()
                                .stats
                                .len()
                        {
                            state.selected = Some(sel + 1);
                        }
                    }
                }
                Action::RERENDER
            }
            KeyCode::Tab => {
                self.screen = Screen::Timer;
                Action::RENDER
            }
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => {
                Action::QUIT
            }
            _ => Action::NONE,
        }
    }
}

impl App {
    fn solve_details<M: Clone>(&self) -> Element<M> {
        let mut details = Grid::new(
            vec![Unit::Length(6), Unit::Fill(1)],
            vec![Unit::Length(1); 3],
        );

        let stat = &self.stats.sessions[self.session.as_ref().unwrap()].stats
            [self.stats_state.borrow().selected.unwrap()];

        details.push("ID:".fg(Color::Indexed(244)), 0, 0);
        details.push(
            (self.stats.sessions[self.session.as_ref().unwrap()]
                .stats
                .len()
                - self.stats_state.borrow().selected.unwrap())
            .to_string(),
            1,
            0,
        );

        details.push("Time:".fg(Color::Indexed(244)), 0, 1);
        details.push(
            format!("{:.3}", stat.time.as_secs_f64()).fg(Color::Cyan),
            1,
            1,
        );

        details.push("Date:".fg(Color::Indexed(244)), 0, 2);
        details.push(
            stat.datetime.format("%Y-%m-%d %H:%M:%S").to_string(),
            1,
            2,
        );

        let mut block = Block::vertical();
        block.push(details, Constraint::Min(0));
        block.push(Spacer::new(), Constraint::Length(1));
        block.push(stat.scramble.clone().fg(Color::White), Constraint::Min(0));

        block.into()
    }

    /// Renders solve help
    fn solve_help() -> Paragraph {
        Paragraph::new(vec![
            "[[↑|k]Next stat".fg(Color::Gray),
            "[↓/j]Prev. stat".fg(Color::Gray),
            "[Tab]Close stats".fg(Color::Gray),
            "[Esc|q]Quit".fg(Color::Gray),
        ])
        .separator(" ")
    }
}
