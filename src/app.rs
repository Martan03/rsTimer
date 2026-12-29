use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};

use termint::{
    enums::Modifier,
    geometry::{Constraint, TextAlign},
    term::{
        backend::{Event, KeyEvent},
        Action, Application, Frame,
    },
    widgets::{Element, Layout, ListState, ToSpan},
};

use crate::{config::Config, scramble::Scramble, stats::stats::Stats};

#[derive(Debug, Clone, Default)]
pub enum Screen {
    #[default]
    Sessions,
    Solve,
    Timer,
}

/// App struct containing the main loop, key listeners and rendering
#[derive(Debug)]
pub struct App {
    pub started_at: Option<Instant>,
    pub config: Config,
    pub screen: Screen,
    pub session: Option<String>,
    pub scramble: Option<Scramble>,
    pub stats: Stats,
    pub time: Duration,
    pub sessions_state: Rc<RefCell<ListState>>,
    pub stats_state: Rc<RefCell<ListState>>,
}

impl App {
    /// Creates new [`App`]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates new [`App`] and opens given session
    pub fn open(session: String) -> Self {
        let stats = Stats::load();
        let Some(session_info) = stats.get_session(&session) else {
            return Self::default();
        };

        let mut scramble = Scramble::new(&session_info.scramble_type);
        scramble.generate();

        Self {
            session: Some(session),
            screen: Screen::Timer,
            scramble: Some(scramble),
            stats,
            ..Default::default()
        }
    }

    fn _small_screen() -> Layout {
        let mut layout = Layout::vertical().center();
        layout.push(
            "Terminal too small!"
                .modifier(Modifier::BOLD)
                .align(TextAlign::Center),
            Constraint::Min(0),
        );
        layout.push(
            "You have to increase terminal size".align(TextAlign::Center),
            Constraint::Min(0),
        );
        layout
    }
}

impl Application for App {
    type Message = ();

    fn view(&self, _frame: &Frame) -> Element<Self::Message> {
        match self.screen {
            Screen::Sessions => self.sessions_view(),
            Screen::Solve => self.solve_view(),
            Screen::Timer => self.timer_view(),
        }
    }

    fn poll_timeout(&self) -> Duration {
        Duration::from_millis(16)
    }

    fn update(&mut self, _delta: Duration) -> Action {
        if self.started_at.is_some() {
            Action::RENDER
        } else {
            Action::NONE
        }
    }

    fn event(&mut self, event: Event) -> Action {
        let Event::Key(KeyEvent { code, .. }) = event else {
            return Action::NONE;
        };

        match self.screen {
            Screen::Sessions => self.listen_sessions(code),
            Screen::Solve => self.listen_solve(code),
            Screen::Timer => self.listen_timer(code),
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self {
            started_at: None,
            config: Config::load(),
            screen: Default::default(),
            session: None,
            scramble: None,
            stats: Stats::load(),
            time: Duration::new(0, 0),
            sessions_state: Rc::new(RefCell::new(ListState::selected(0, 0))),
            stats_state: Rc::new(RefCell::new(ListState::selected(0, 0))),
        }
    }
}
