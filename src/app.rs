use crate::device::{self, DeviceConnection, DeviceEvent};
use crate::ui;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use std::io;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Ports,
    Monitor,
}

pub struct App {
    pub should_quit: bool,
    pub ports: Vec<serialport::SerialPortInfo>,
    pub port_selected: usize,
    pub baud: u32,
    pub device: Option<DeviceConnection>,
    pub connected: bool,
    pub log: Vec<String>,
    pub log_scroll: usize,
    pub focus: Focus,
    status_msg: Option<(Instant, String)>,
}

impl Default for App {
    fn default() -> Self {
        let (ports, initial_log) = match device::list_ports() {
            Ok(ports) => (ports, "Hazır. Salt okunur izleme modu.".to_string()),
            Err(error) => (Vec::new(), error),
        };

        Self {
            should_quit: false,
            ports,
            port_selected: 0,
            baud: 9600,
            device: None,
            connected: false,
            log: vec![initial_log],
            log_scroll: 0,
            focus: Focus::Ports,
            status_msg: None,
        }
    }
}

impl App {
    pub fn run(&mut self, terminal: &mut ratatui::DefaultTerminal) -> io::Result<()> {
        loop {
            terminal.draw(|frame| ui::draw(frame, self))?;

            if event::poll(Duration::from_millis(80))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        self.handle_key(key);
                    }
                }
            }

            self.poll_device();
            self.clear_status();

            if self.should_quit {
                drop(self.device.take()); // Drop sends stop and joins the reader thread.
                self.connected = false;
                return Ok(());
            }
        }
    }

    fn handle_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(key.code, KeyCode::Char('c') | KeyCode::Char('q'))
        {
            self.should_quit = true;
            return;
        }

        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Tab | KeyCode::BackTab => {
                self.focus = match self.focus {
                    Focus::Ports => Focus::Monitor,
                    Focus::Monitor => Focus::Ports,
                };
            }
            _ if self.focus == Focus::Ports => self.handle_ports(key),
            _ if self.focus == Focus::Monitor => self.handle_monitor(key),
            _ => {}
        }
    }

    fn handle_monitor(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Up => {
                self.log_scroll = self.log_scroll.saturating_add(1).min(self.log.len());
            }
            KeyCode::Down => self.log_scroll = self.log_scroll.saturating_sub(1),
            KeyCode::PageUp => {
                self.log_scroll = self.log_scroll.saturating_add(10).min(self.log.len());
            }
            KeyCode::PageDown => self.log_scroll = self.log_scroll.saturating_sub(10),
            KeyCode::End => self.log_scroll = 0,
            _ => {}
        }
    }

    fn handle_ports(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Up => self.port_selected = self.port_selected.saturating_sub(1),
            KeyCode::Down => {
                if self.port_selected + 1 < self.ports.len() {
                    self.port_selected += 1;
                }
            }
            KeyCode::Char('r') => self.refresh_ports(),
            KeyCode::Char('b') => {
                if self.device.is_some() {
                    self.set_status("Baud değiştirmek için önce bağlantıyı kes");
                    return;
                }

                self.baud = match self.baud {
                    9600 => 19200,
                    19200 => 38400,
                    38400 => 57600,
                    57600 => 115200,
                    _ => 9600,
                };
                self.set_status(&format!("Baud: {}", self.baud));
            }
            KeyCode::Enter => self.toggle_connection(),
            _ => {}
        }
    }

    fn refresh_ports(&mut self) {
        match device::list_ports() {
            Ok(ports) => {
                self.ports = ports;
                self.port_selected = self.port_selected.min(self.ports.len().saturating_sub(1));
                self.push_log(format!(
                    "Port listesi yenilendi: {} cihaz",
                    self.ports.len()
                ));
            }
            Err(error) => self.push_log(format!("HATA: {error}")),
        }
    }

    fn toggle_connection(&mut self) {
        if self.device.is_some() {
            drop(self.device.take());
            self.connected = false;
            self.push_log("Bağlantı kesildi".into());
            return;
        }

        let Some(port) = self.ports.get(self.port_selected) else {
            self.set_status("Önce bir seri port seç");
            return;
        };

        let name = port.port_name.clone();
        self.push_log(format!("Bağlantı deneniyor: {} @ {} baud", name, self.baud));

        match device::connect(name, self.baud) {
            Ok(connection) => self.device = Some(connection),
            Err(error) => self.push_log(format!("HATA: {error}")),
        }
    }

    fn poll_device(&mut self) {
        let mut events = Vec::new();
        if let Some(device) = &self.device {
            while let Ok(event) = device.rx.try_recv() {
                events.push(event);
            }
        }

        for event in events {
            match event {
                DeviceEvent::Connected { port_name, baud } => {
                    self.connected = true;
                    self.push_log(format!("BAĞLANDI: {} @ {} baud", port_name, baud));
                }
                DeviceEvent::Data(data) => self.push_data(&data),
                DeviceEvent::Disconnected(reason) => {
                    self.connected = false;
                    self.push_log(reason);
                    drop(self.device.take());
                }
            }
        }
    }

    fn push_data(&mut self, data: &str) {
        for line in data.lines() {
            let clean: String = line
                .chars()
                .map(|character| {
                    if character == '\t' {
                        ' '
                    } else if character.is_control() {
                        '�'
                    } else {
                        character
                    }
                })
                .collect();
            let clean = clean.trim_end_matches('\r');

            if !clean.is_empty() {
                self.push_log(format!("← {clean}"));
            }
        }
    }

    fn push_log(&mut self, message: String) {
        let timestamp = chrono::Local::now().format("%H:%M:%S");
        self.log.push(format!("[{timestamp}] {message}"));

        if self.log.len() > 1200 {
            drop(self.log.drain(..200));
        }
        self.log_scroll = self.log_scroll.min(self.log.len());
    }

    fn set_status(&mut self, message: &str) {
        self.status_msg = Some((Instant::now(), message.to_string()));
    }

    fn clear_status(&mut self) {
        if self
            .status_msg
            .as_ref()
            .is_some_and(|(created, _)| created.elapsed() > Duration::from_secs(3))
        {
            self.status_msg = None;
        }
    }

    pub fn current_status(&self) -> Option<&str> {
        self.status_msg
            .as_ref()
            .map(|(_, message)| message.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::App;

    #[test]
    fn non_newline_terminated_data_is_logged_once() {
        let mut app = App::default();
        app.push_data("telemetry-fragment");
        let count = app
            .log
            .iter()
            .filter(|line| line.contains("telemetry-fragment"))
            .count();
        assert_eq!(count, 1);
    }

    #[test]
    fn terminal_control_characters_are_sanitized() {
        let mut app = App::default();
        app.push_data("safe\u{1b}[31mtext");
        assert!(app.log.iter().any(|line| line.contains('�')));
        assert!(!app.log.iter().any(|line| line.contains('\u{1b}')));
    }

    #[test]
    fn log_buffer_is_bounded() {
        let mut app = App::default();
        for index in 0..1300 {
            app.push_log(format!("entry-{index}"));
        }
        assert!(app.log.len() <= 1200);
        assert!(app.log.iter().any(|line| line.contains("entry-1299")));
    }
}
