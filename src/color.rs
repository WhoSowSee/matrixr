use crossterm::style::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatrixColor {
    Black,
    Green,
    White,
    Red,
    Cyan,
    Magenta,
    Blue,
    Yellow,
}

impl MatrixColor {
    pub fn from_name(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "black" => Some(Self::Black),
            "green" => Some(Self::Green),
            "white" => Some(Self::White),
            "red" => Some(Self::Red),
            "cyan" => Some(Self::Cyan),
            "magenta" => Some(Self::Magenta),
            "blue" => Some(Self::Blue),
            "yellow" => Some(Self::Yellow),
            _ => None,
        }
    }

    pub fn from_hotkey(value: char) -> Option<Self> {
        match value {
            '!' => Some(Self::Red),
            '@' => Some(Self::Green),
            '#' => Some(Self::Yellow),
            '$' => Some(Self::Blue),
            '%' => Some(Self::Magenta),
            '^' => Some(Self::Cyan),
            '&' => Some(Self::White),
            ')' => Some(Self::Black),
            _ => None,
        }
    }

    pub fn to_terminal_color(self) -> Color {
        match self {
            Self::Black => Color::Black,
            Self::Green => Color::Green,
            Self::White => Color::White,
            Self::Red => Color::Red,
            Self::Cyan => Color::Cyan,
            Self::Magenta => Color::Magenta,
            Self::Blue => Color::Blue,
            Self::Yellow => Color::Yellow,
        }
    }
}

pub const RAINBOW_COLORS: [MatrixColor; 6] = [
    MatrixColor::Green,
    MatrixColor::Blue,
    MatrixColor::Black,
    MatrixColor::Yellow,
    MatrixColor::Cyan,
    MatrixColor::Magenta,
];
