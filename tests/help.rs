use crossterm::event::KeyCode;
use fishtank::testing::Tui;

const HELP: &str = "Help#show";
const GHOST: &str = "/help lists the commands";
const SIZES: [(u16, u16); 4] = [(100, 30), (80, 24), (60, 18), (40, 14)];

#[test]
fn help_reads_whole_at_every_size() {
    for (cols, rows) in SIZES {
        let mut tui = Tui::with_size(cols, rows);
        tui.run("/help");
        tui.screen().expect_find(HELP);
        let mut read = String::new();
        for _ in 0..100 {
            read.push_str(&tui.screen().text());
            tui.key(KeyCode::Down);
        }
        for command in ["/fish:", "/feed:", "/index:", "/dungeon:", "/zen:", "/exit"] {
            assert!(read.contains(command), "{command} at {cols}x{rows}");
        }
        tui.key(KeyCode::Esc);
        tui.screen().expect_absent(HELP);
    }
}

#[test]
fn a_newcomer_is_told_about_help_until_the_first_command() {
    let mut tui = Tui::with_size(80, 24);
    tui.screen().expect_find(GHOST);
    tui.type_text("/");
    tui.screen().expect_absent(GHOST);
    tui.key(KeyCode::Backspace);
    tui.screen().expect_find(GHOST);
    tui.run("/names");
    tui.screen().expect_absent(GHOST);
}
