use std::time::{Duration, Instant};

use crossterm::event::{poll, read};
use termint::{
    enums::{Border, Color},
    geometry::Constraint,
    style::{Style, Stylize},
    term::{backend::KeyCode, Action},
    widgets::{Block, Element, Layout, List, Paragraph, Spacer, ToSpan},
};

use crate::{
    app::{App, Screen},
    asci::time_layout,
    error::Error,
    stats::stat::Stat,
};

/// Idle and running timer implementation
impl App {
    /// Gets the timer screen element.
    pub fn timer_view<M: Clone>(&self) -> Element<M> {
        let scramble = match &self.scramble {
            Some(s) => s.get().to_owned(),
            None => String::new(),
        };
        self.get_timer_element(self.time.as_secs_f64(), scramble)
    }

    /// Listens to pressed keys while showing Timer screen
    pub fn listen_timer(&mut self, code: KeyCode) -> Action {
        match code {
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Char('L') => {
                _ = self.config.set_font(self.config.font.next());
            }
            KeyCode::Left | KeyCode::Char('h') | KeyCode::Char('H') => {
                _ = self.config.set_font(self.config.font.prev());
            }
            KeyCode::Up | KeyCode::Char('k') | KeyCode::Char('K') => {
                {
                    let mut state = self.stats_state.borrow_mut();
                    if let Some(sel) = state.selected {
                        state.selected = Some(sel.saturating_sub(1));
                    }
                }
                return Action::RERENDER;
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
                return Action::RERENDER;
            }
            KeyCode::Tab => self.screen = Screen::Solve,
            KeyCode::Delete => {
                if let Some(sel) = self.stats_state.borrow().selected {
                    self.stats.remove(sel, self.session.as_ref().unwrap());
                    _ = self.stats.save();
                }
            }
            KeyCode::Char('s') | KeyCode::Char('S') => {
                self.screen = Screen::Sessions
            }
            KeyCode::Char('n') | KeyCode::Char('N') => {
                if let Some(scramble) = &mut self.scramble {
                    scramble.generate();
                }
            }
            KeyCode::Char(' ') => _ = self.start_timer(),
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => {
                return Action::QUIT;
            }
            _ => return Action::NONE,
        }
        Action::RENDER
    }

    /// Helper function for rendering timer
    fn _render_timer(
        &mut self,
        time: f64,
        scramble: &str,
    ) -> Result<(), Error> {
        let main = self.get_timer_element(time, scramble.to_owned());
        self.term.render(main)?;
        Ok(())
    }

    fn get_timer_element<M: Clone>(
        &self,
        time: f64,
        scramble: String,
    ) -> Element<M> {
        let mut sl = Layout::vertical();
        sl.push(scramble, Constraint::Min(1));
        let mut slayout = Layout::horizontal().center();
        slayout.push(sl, Constraint::Min(0));

        let mut timer = Layout::vertical();
        timer.push(slayout, Constraint::Min(1));
        timer.push(Spacer::new(), Constraint::Fill(1));

        let (time, height) = time_layout(time, 3, &self.config.font);
        timer.push(time, Constraint::Length(height));
        timer.push(Spacer::new(), Constraint::Length(1));
        self.timer_avg(&mut timer, 5);
        self.timer_avg(&mut timer, 12);

        timer.push(Spacer::new(), Constraint::Fill(1));

        let mut layout = Layout::horizontal();
        layout.push(self.timer_stats(), Constraint::Length(17));
        layout.push(timer, Constraint::Fill(1));

        let mut main = Layout::vertical();
        main.push(layout, Constraint::Fill(1));
        main.push(self.timer_help(), Constraint::Length(1));
        main.into()
    }

    /// Stats the running timer loop
    fn start_timer(&mut self) -> Result<(), Error> {
        let start = Instant::now();

        let wait_time = Duration::from_secs_f64(0.001);
        let mut last = start;

        let mut running = true;
        while running {
            if last.elapsed() >= wait_time {
                self._render_timer(start.elapsed().as_secs_f64(), "")?;
                last = Instant::now();
            }
            if poll(Duration::from_millis(1))? {
                running = self.listen_run_timer()?;
            }
        }

        self.time = start.elapsed();
        if let Some(scramble) = &mut self.scramble {
            self.stats.add(
                Stat::new(self.time, scramble.get().to_owned(), String::new()),
                self.session.as_ref().unwrap(),
            )?;
            self.stats.save()?;
            scramble.generate();
        }
        Ok(())
    }

    /// Key listener when timer is running
    fn listen_run_timer(&mut self) -> Result<bool, Error> {
        let crossterm::event::Event::Key(crossterm::event::KeyEvent {
            code,
            ..
        }) = read()?
        else {
            return Ok(true);
        };

        Ok(!matches!(code, crossterm::event::KeyCode::Char(' ')))
    }

    /// Renders average of n
    fn timer_avg<M: Clone>(&self, layout: &mut Layout<M>, n: usize) {
        let Some(avg) = self.stats.avg_of(self.session.as_ref().unwrap(), n)
        else {
            return;
        };

        let mut wrapper = Layout::vertical();
        wrapper.push(
            Paragraph::new(vec![
                format!("AO{}:", n).fg(Color::Indexed(244)),
                format!("{:.3}", avg.as_secs_f64()).to_span(),
            ])
            .separator(" "),
            Constraint::Min(1),
        );
        let mut center = Layout::horizontal().center();
        center.push(wrapper, Constraint::Min(0));
        layout.push(center, Constraint::Min(0));
    }

    /// Renders timer stats
    pub fn timer_stats<M: Clone>(&self) -> Element<M> {
        let name = self.session.clone().unwrap_or("".to_string());
        let mut block = Block::vertical().title(name.as_str());

        let stats: Vec<String> = self.stats.sessions
            [self.session.as_ref().unwrap()]
        .stats
        .iter()
        .map(|i| format!("{:.3}", i.time.as_secs_f64()))
        .collect();

        if stats.is_empty() {
            block.push("No times set yet...", Constraint::Fill(1));
        } else {
            block.push(
                Paragraph::new(vec![
                    "Solves:".fg(Color::Indexed(244)),
                    stats.len().to_string().to_span(),
                ])
                .separator(" "),
                Constraint::Min(0),
            );
            block.push(
                Paragraph::new(vec![
                    "Mean:".fg(Color::Indexed(244)),
                    format!(
                        "{:.3}",
                        self.stats
                            .avg(self.session.as_ref().unwrap())
                            .unwrap_or(Duration::from_secs(0))
                            .as_secs_f64()
                    )
                    .to_span(),
                ])
                .separator(" "),
                Constraint::Min(0),
            );
            block.push(
                Block::vertical()
                    .borders(Border::BOTTOM)
                    .border_color(Color::Gray),
                Constraint::Length(1),
            );
            block.push(
                List::new(stats, self.stats_state.clone())
                    .selected_style(Style::new().fg(Color::Cyan))
                    .auto_scroll(),
                Constraint::Fill(1),
            );
        }
        block.into()
    }

    /// Renders timer help
    fn timer_help<M: Clone>(&self) -> Element<M> {
        let paragraph = Paragraph::new(vec![
            "[Space]Start".fg(Color::Gray),
            "[s]Sessions".fg(Color::Gray),
            "[↑|k]Next stat".fg(Color::Gray),
            "[↓/j]Prev. stat".fg(Color::Gray),
            "[Del]Delete stat".fg(Color::Gray),
            "[→|l]Next font".fg(Color::Gray),
            "[←|h]Prev. font".fg(Color::Gray),
            "[Esc|q]Quit".fg(Color::Gray),
        ]);
        paragraph.into()
    }
}
