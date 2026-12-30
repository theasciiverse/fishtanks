use ratatui::buffer::Buffer;
use ratatui::style::Color;

const CUBE_LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
const CUBE_START: u8 = 16;
const GRAY_START: u8 = 232;
const GRAY_STEPS: u8 = 24;
const GRAY_FIRST: u8 = 8;
const GRAY_STEP: u8 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorDepth {
    True,
    Indexed,
}

impl ColorDepth {
    pub fn of_this_terminal() -> Self {
        Self::of(cfg!(windows), |name| std::env::var(name).ok())
    }

    pub fn of(windows: bool, var: impl Fn(&str) -> Option<String>) -> Self {
        let says = |name: &str, words: &[&str]| {
            var(name).is_some_and(|value| {
                let value = value.to_ascii_lowercase();
                words.iter().any(|word| value.contains(word))
            })
        };
        if windows
            || says("COLORTERM", &["truecolor", "24bit"])
            || says("TERM", &["direct", "kitty", "ghostty", "alacritty", "foot"])
        {
            ColorDepth::True
        } else {
            ColorDepth::Indexed
        }
    }

    pub fn fit(self, buffer: &mut Buffer) {
        if self == ColorDepth::True {
            return;
        }
        for cell in &mut buffer.content {
            cell.fg = indexed(cell.fg);
            cell.bg = indexed(cell.bg);
        }
    }
}

pub fn indexed(color: Color) -> Color {
    let Color::Rgb(r, g, b) = color else {
        return color;
    };
    let distance = |(x, y, z): (u8, u8, u8)| {
        let square = |a: u8, b: u8| i32::from(a.abs_diff(b)).pow(2);
        square(r, x) + square(g, y) + square(b, z)
    };
    let step = |channel: u8| {
        (0..CUBE_LEVELS.len())
            .min_by_key(|&level| CUBE_LEVELS[level].abs_diff(channel))
            .unwrap_or_default()
    };
    let (x, y, z) = (step(r), step(g), step(b));
    let cube = distance((CUBE_LEVELS[x], CUBE_LEVELS[y], CUBE_LEVELS[z]));
    let shade = |step: u8| GRAY_FIRST + GRAY_STEP * step;
    let gray = (0..GRAY_STEPS)
        .min_by_key(|&step| distance((shade(step), shade(step), shade(step))))
        .unwrap_or_default();
    if distance((shade(gray), shade(gray), shade(gray))) < cube {
        return Color::Indexed(GRAY_START + gray);
    }
    Color::Indexed(CUBE_START + (x * 36 + y * 6 + z) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn depth(windows: bool, set: &[(&str, &str)]) -> ColorDepth {
        ColorDepth::of(windows, |name| {
            set.iter()
                .find(|(named, _)| *named == name)
                .map(|(_, value)| value.to_string())
        })
    }

    #[test]
    fn a_terminal_gets_the_colors_it_says_it_has() {
        assert_eq!(
            depth(false, &[("COLORTERM", "truecolor")]),
            ColorDepth::True
        );
        assert_eq!(depth(false, &[("TERM", "xterm-kitty")]), ColorDepth::True);
        assert_eq!(depth(true, &[]), ColorDepth::True);
        assert_eq!(
            depth(false, &[("TERM", "xterm-256color")]),
            ColorDepth::Indexed
        );
    }

    #[test]
    fn the_nearest_of_the_256_is_chosen() {
        assert_eq!(indexed(Color::Rgb(255, 215, 0)), Color::Indexed(220));
        assert_eq!(indexed(Color::Rgb(0, 0, 0)), Color::Indexed(16));
        assert_eq!(indexed(Color::Rgb(100, 108, 120)), Color::Indexed(242));
        assert_eq!(indexed(Color::LightRed), Color::LightRed);
    }

    #[test]
    fn no_rgb_is_left_after_the_fit() {
        let mut buffer = Buffer::empty(ratatui::layout::Rect::new(0, 0, 2, 1));
        buffer.content[0].fg = Color::Rgb(1, 2, 3);
        buffer.content[1].bg = Color::Rgb(250, 128, 3);
        ColorDepth::Indexed.fit(&mut buffer);
        assert!(buffer.content.iter().all(|cell| !matches!(
            (cell.fg, cell.bg),
            (Color::Rgb(..), _) | (_, Color::Rgb(..))
        )));
    }
}
