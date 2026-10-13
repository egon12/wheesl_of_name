use crate::event::{AppEvent, Event, EventHandler};
use ratatui::{
    DefaultTerminal,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    style::Color,
};
use std::time::Instant;

/// Application.
#[derive(Debug)]
pub struct App {
    pub running: bool,
    pub events: EventHandler,
    pub wheel_options: Vec<String>,
    pub wheel_colors: Vec<Color>,

    pub rotation_angle: f64,
    pub is_spinning: bool,
    pub spin_speed: f64,
    pub last_tick: Instant,
    pub selected_option: Option<usize>,

    pub show_legend: bool,
    pub new_option: String,

    pub mode: AppMode,
}

#[derive(Debug)]
pub enum AppMode {
    Spin,
    AddOption,
    SelectLegend,
}

impl Default for App {
    fn default() -> Self {
        let wheel_options = vec![ ];

        let wheel_colors = Self::generate_colors(wheel_options.len());

        Self {
            running: true,
            events: EventHandler::new(),
            wheel_options,
            wheel_colors,
            rotation_angle: 0.0,
            is_spinning: false,
            spin_speed: 5.0,
            last_tick: Instant::now(),
            selected_option: None,
            show_legend: false,

            new_option: "".to_string(),

            mode: AppMode::Spin,
        }
    }
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Run the application's main loop.
    pub fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        while self.running {
            terminal.draw(|frame| frame.render_widget(&self, frame.area()))?;
            self.handle_events()?;
        }
        Ok(())
    }

    pub fn handle_events(&mut self) -> color_eyre::Result<()> {
        match self.events.next()? {
            Event::Tick => self.tick(),
            Event::Crossterm(event) => match event {
                crossterm::event::Event::Key(key_event) => self.handle_key_event(key_event)?,
                _ => {}
            },
            Event::App(app_event) => match app_event {
                AppEvent::Quit => self.quit(),
                AppEvent::ToggleSpin => self.toggle_spin(),
                AppEvent::StopAndSelect => self.stop_and_select(),
                AppEvent::DeleteOption => self.delete_option(),
                AppEvent::AddOption(_) => todo!(),
                AppEvent::ChangeMode => self.change_mode(),
            },
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`App`].
    pub fn handle_key_event(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        match self.mode {
            AppMode::Spin => self.handle_key_event_in_spin_mode(key_event),
            AppMode::AddOption => self.handle_key_event_in_add_input_mode(key_event),
            AppMode::SelectLegend => todo!(),
        }
    }

    pub fn handle_key_event_in_spin_mode(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        match key_event.code {
            KeyCode::Esc | KeyCode::Char('q') => self.events.send(AppEvent::Quit),
            KeyCode::Char('c' | 'C') if key_event.modifiers == KeyModifiers::CONTROL => {
                self.events.send(AppEvent::Quit)
            }
            KeyCode::Char(' ') => self.events.send(AppEvent::ToggleSpin),
            KeyCode::Enter => self.events.send(AppEvent::StopAndSelect),
            KeyCode::Char('l') => {
                self.show_legend = !self.show_legend;
            }
            KeyCode::Char('d') => {
                self.delete_option();
            }
            KeyCode::Char('a') => self.events.send(AppEvent::ChangeMode),
            // Other handlers you could add here.
            _ => {}
        }
        Ok(())
    }
    pub fn handle_key_event_in_add_input_mode(
        &mut self,
        key_event: KeyEvent,
    ) -> color_eyre::Result<()> {
        match key_event.code {
            KeyCode::Esc => self.events.send(AppEvent::ChangeMode),
            KeyCode::Char(c) => self.add_char(c),
            KeyCode::Backspace => self.del_last_char(),
            KeyCode::Enter => self.add_option(),
            _ => {}
        }
        Ok(())
    }

    /// Handles the tick event of the terminal.
    ///
    /// The tick event is where you can update the state of your application with any logic that
    /// needs to be updated at a fixed frame rate. E.g. polling a server, updating an animation.
    pub fn tick(&mut self) {
        let now = Instant::now();
        let delta = now.duration_since(self.last_tick).as_secs_f64();
        self.last_tick = now;

        if self.is_spinning {
            self.rotation_angle += self.spin_speed * delta * 60.0; // 60 FPS normalization
            if self.rotation_angle >= 360.0 {
                self.rotation_angle %= 360.0;
            }
        }
    }

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }

    pub fn toggle_spin(&mut self) {
        self.is_spinning = !self.is_spinning;
        if self.is_spinning {
            self.selected_option = None;
            self.spin_speed = 180.0; // Start with fast spin
        }
    }

    pub fn stop_and_select(&mut self) {
        if self.is_spinning {
            self.is_spinning = false;
            // Calculate which option is selected based on rotation angle
            let option_count = self.wheel_options.len() as f64;
            let angle_per_option = 360.0 / option_count;
            let selected_index =
                (self.rotation_angle / angle_per_option) as usize % self.wheel_options.len();
            self.selected_option = Some(selected_index);
        }
    }

    fn generate_colors(count: usize) -> Vec<Color> {
        let base_colors = vec![
            Color::Red,
            Color::Blue,
            Color::Green,
            Color::Yellow,
            Color::Magenta,
            Color::Cyan,
            Color::LightRed,
            Color::LightBlue,
            Color::LightGreen,
            Color::LightYellow,
            Color::LightMagenta,
            Color::LightCyan,
        ];

        let mut colors = Vec::new();
        for i in 0..count {
            colors.push(base_colors[i % base_colors.len()]);
        }
        colors
    }

    fn delete_option(&mut self) {
        let Some(index) = self.selected_option else {
            return;
        };

        let option = self.wheel_options[index].to_string();
        self.wheel_options = self
            .wheel_options
            .iter()
            .filter(move |o| **o != option)
            .cloned()
            .collect();
        self.selected_option = None;

        self.wheel_colors = Self::generate_colors(self.wheel_options.len());
    }

    fn add_option(&mut self) {
        self.wheel_options.push(self.new_option.clone());
        self.wheel_colors = Self::generate_colors(self.wheel_options.len());
        self.new_option = String::new();
        self.change_mode();
    }

    fn change_mode(&mut self) {
        match self.mode {
            AppMode::AddOption => {
                self.mode = AppMode::Spin;
            }
            AppMode::Spin => {
                self.mode = AppMode::AddOption;
            }
            AppMode::SelectLegend => {
                self.mode = AppMode::Spin;
            }
        }
    }

    fn add_char(&mut self, c: char) {
        self.new_option.push(c);
    }

    fn del_last_char(&mut self) {
        self.new_option.pop();
    }
}
