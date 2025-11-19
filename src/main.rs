use iced::widget::{button, checkbox, column, container, row, slider, text, text_input, Column};
use iced::{Alignment, Element, Length, Sandbox, Settings};
use rand::prelude::*;

const CONSERVATIVE_SPECIAL: &str = "!@#$%&*()-_=+[]{};:,.?/|~^";
const MIN_LEN: f64 = 8.0;
const MAX_LEN: f64 = 128.0;

pub fn main() -> iced::Result {
    PasswordGenerator::run(Settings::default())
}

struct PasswordGenerator {
    length: f64,
    include_lowercase: bool,
    include_uppercase: bool,
    include_numbers: bool,
    include_special: bool,
    generated: String,
    message: String,
}

#[derive(Debug, Clone)]
enum Message {
    LengthChanged(f64),
    LowercaseToggled(bool),
    UppercaseToggled(bool),
    NumbersToggled(bool),
    SpecialToggled(bool),
    Generate,
    Copy,
}

impl Default for PasswordGenerator {
    fn default() -> Self {
        Self {
            length: 12.0,
            include_lowercase: true,
            include_uppercase: true,
            include_numbers: true,
            include_special: true,
            generated: String::new(),
            message: String::from("Configure options and click Generate"),
        }
    }
}

impl Sandbox for PasswordGenerator {
    type Message = Message;

    fn new() -> Self {
        Self::default()
    }

    fn title(&self) -> String {
        String::from("Password Generator (Conservative Special Characters)")
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::LengthChanged(len) => {
                self.length = len.clamp(MIN_LEN, MAX_LEN);
            }
            Message::LowercaseToggled(val) => {
                self.include_lowercase = val;
            }
            Message::UppercaseToggled(val) => {
                self.include_uppercase = val;
            }
            Message::NumbersToggled(val) => {
                self.include_numbers = val;
            }
            Message::SpecialToggled(val) => {
                self.include_special = val;
            }
            Message::Generate => match self.generate_password() {
                Ok(pw) => {
                    self.generated = pw.clone();
                    self.message =
                        "Password generated! Click Copy to copy to clipboard.".to_string();
                }
                Err(e) => {
                    self.generated = String::new();
                    self.message = format!("Error: {}", e);
                }
            },
            Message::Copy => {
                if !self.generated.is_empty() {
                    match try_copy_to_clipboard(&self.generated) {
                        Ok(()) => self.message = "Copied to clipboard!".to_string(),
                        Err(e) => {
                            self.message = format!(
                                "Copy failed: {}. Install wl-copy/xclip/xsel/pbcopy/clip",
                                e
                            )
                        }
                    }
                } else {
                    self.message = "Nothing to copy".to_string();
                }
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let length_slider = row![
            text("Length:").width(80),
            slider(MIN_LEN..=MAX_LEN, self.length, Message::LengthChanged).step(1.0),
            text(format!("{}", self.length as usize)).width(50),
        ]
        .spacing(10)
        .align_items(Alignment::Center);

        let checkboxes = column![
            checkbox("Lowercase (a-z)", self.include_lowercase)
                .on_toggle(Message::LowercaseToggled),
            checkbox("Uppercase (A-Z)", self.include_uppercase)
                .on_toggle(Message::UppercaseToggled),
            checkbox("Numbers (0-9)", self.include_numbers).on_toggle(Message::NumbersToggled),
            checkbox("Special (widely compatible)", self.include_special)
                .on_toggle(Message::SpecialToggled),
        ]
        .spacing(10);

        let special_info = text(format!("Special characters: {}", CONSERVATIVE_SPECIAL))
            .size(12)
            .style(iced::theme::Text::Color(iced::Color::from_rgb(
                0.5, 0.5, 0.5,
            )));

        let buttons = row![
            button("Generate").on_press(Message::Generate),
            button("Copy").on_press(Message::Copy),
        ]
        .spacing(10);

        // Create text_input with green style if password is generated
        let output = if !self.generated.is_empty() {
            text_input("Generated password will appear here", &self.generated)
                .width(Length::Fill)
                .style(iced::theme::TextInput::Custom(Box::new(GreenTextInput)))
        } else {
            text_input("Generated password will appear here", &self.generated).width(Length::Fill)
        };

        let message_text =
            text(&self.message)
                .size(14)
                .style(iced::theme::Text::Color(iced::Color::from_rgb(
                    0.3, 0.5, 0.8,
                )));

        let content: Column<Message> = column![
            text("Password Generator").size(24),
            length_slider,
            checkboxes,
            special_info,
            buttons,
            output,
            message_text,
        ]
        .spacing(20)
        .padding(20)
        .max_width(600);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x()
            .center_y()
            .into()
    }
}

// Custom style for green text input
struct GreenTextInput;

impl iced::widget::text_input::StyleSheet for GreenTextInput {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style) -> iced::widget::text_input::Appearance {
        iced::widget::text_input::Appearance {
            background: iced::Background::Color(iced::Color::from_rgb(0.85, 1.0, 0.85)),
            border: iced::Border {
                color: iced::Color::from_rgb(0.2, 0.7, 0.2),
                width: 2.0,
                radius: 4.0.into(),
            },
            icon_color: iced::Color::BLACK,
        }
    }

    fn focused(&self, _style: &Self::Style) -> iced::widget::text_input::Appearance {
        iced::widget::text_input::Appearance {
            background: iced::Background::Color(iced::Color::from_rgb(0.80, 1.0, 0.80)),
            border: iced::Border {
                color: iced::Color::from_rgb(0.1, 0.6, 0.1),
                width: 2.0,
                radius: 4.0.into(),
            },
            icon_color: iced::Color::BLACK,
        }
    }

    fn placeholder_color(&self, _style: &Self::Style) -> iced::Color {
        iced::Color::from_rgb(0.4, 0.4, 0.4)
    }

    fn value_color(&self, _style: &Self::Style) -> iced::Color {
        iced::Color::from_rgb(0.0, 0.5, 0.0)
    }

    fn disabled_color(&self, _style: &Self::Style) -> iced::Color {
        iced::Color::from_rgb(0.5, 0.5, 0.5)
    }

    fn selection_color(&self, _style: &Self::Style) -> iced::Color {
        iced::Color::from_rgb(0.6, 0.9, 0.6)
    }

    fn disabled(&self, _style: &Self::Style) -> iced::widget::text_input::Appearance {
        self.active(_style)
    }
}

impl PasswordGenerator {
    fn generate_password(&self) -> Result<String, String> {
        let length = self.length as usize;
        if length < 8 {
            return Err("Password length must be at least 8".into());
        }

        let lowercase = "abcdefghijklmnopqrstuvwxyz";
        let uppercase = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
        let numbers = "0123456789";
        let special = CONSERVATIVE_SPECIAL;

        let mut pools: Vec<&str> = Vec::new();
        if self.include_lowercase {
            pools.push(lowercase);
        }
        if self.include_uppercase {
            pools.push(uppercase);
        }
        if self.include_numbers {
            pools.push(numbers);
        }
        if self.include_special {
            if special.is_empty() {
                return Err("Special character set is empty".into());
            }
            pools.push(special);
        }

        if pools.is_empty() {
            return Err("Select at least one character class".into());
        }

        let combined: String = pools.concat();
        if combined.is_empty() {
            return Err("No characters available".into());
        }

        let mut rng = thread_rng();
        let mut chars: Vec<char> = Vec::with_capacity(length);

        // guarantee at least one from each selected pool
        for pool in &pools {
            let ch = pool.chars().choose(&mut rng).ok_or("empty pool")?;
            chars.push(ch);
        }

        // fill remaining
        for _ in chars.len()..length {
            let ch = combined.chars().choose(&mut rng).unwrap();
            chars.push(ch);
        }

        chars.shuffle(&mut rng);
        Ok(chars.into_iter().collect())
    }
}

fn try_copy_to_clipboard(text: &str) -> Result<(), String> {
    use std::io::Write;
    use std::process::{Command, Stdio};

    if text.is_empty() {
        return Err("Nothing to copy".into());
    }

    // Try Windows clipboard using arboard (native API) — fastest and most reliable on Windows
    if cfg!(target_os = "windows") {
        match arboard::Clipboard::new() {
            Ok(mut cb) => match cb.set_text(text.to_string()) {
                Ok(()) => return Ok(()),
                Err(e) => {
                    // fallthrough to clip.exe fallback
                    eprintln!("arboard set_text failed: {}", e);
                }
            },
            Err(e) => {
                eprintln!("arboard open failed: {}", e);
                // continue to fallback
            }
        }

        // Windows fallback: try clip.exe (writes stdin to clipboard)
        if let Ok(mut p) = Command::new("clip").stdin(Stdio::piped()).spawn() {
            if let Some(mut stdin) = p.stdin.take() {
                let _ = stdin.write_all(text.as_bytes());
            }
            if let Ok(status) = p.wait() {
                if status.success() {
                    return Ok(());
                }
            }
        }
    }

    // Try wl-copy (Wayland)
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        if let Ok(mut p) = Command::new("wl-copy").stdin(Stdio::piped()).spawn() {
            if let Some(mut stdin) = p.stdin.take() {
                let _ = stdin.write_all(text.as_bytes());
            }
            if let Ok(status) = p.wait() {
                if status.success() {
                    return Ok(());
                }
            }
        }
    }

    // Try xclip
    if let Ok(mut p) = Command::new("xclip")
        .args(&["-selection", "clipboard"])
        .stdin(Stdio::piped())
        .spawn()
    {
        if let Some(mut stdin) = p.stdin.take() {
            let _ = stdin.write_all(text.as_bytes());
        }
        if let Ok(status) = p.wait() {
            if status.success() {
                return Ok(());
            }
        }
    }

    // Try xsel
    if let Ok(mut p) = Command::new("xsel")
        .args(&["--clipboard", "--input"])
        .stdin(Stdio::piped())
        .spawn()
    {
        if let Some(mut stdin) = p.stdin.take() {
            let _ = stdin.write_all(text.as_bytes());
        }
        if let Ok(status) = p.wait() {
            if status.success() {
                return Ok(());
            }
        }
    }

    // macOS fallback: pbcopy
    if cfg!(target_os = "macos") {
        if let Ok(mut p) = Command::new("pbcopy").stdin(Stdio::piped()).spawn() {
            if let Some(mut stdin) = p.stdin.take() {
                let _ = stdin.write_all(text.as_bytes());
            }
            if let Ok(status) = p.wait() {
                if status.success() {
                    return Ok(());
                }
            }
        }
    }

    Err("No clipboard helper found (install wl-copy, xclip, xsel, pbcopy or use Windows built-in clip)".into())
}