use std::time::{Duration, Instant};

use crossterm::event::Event;

use super::{App, Overlay};
use crate::dungeon::screen::View;
use crate::session_log;

const SNAPSHOT_EVERY: Duration = Duration::from_secs(1);

pub struct Logbook {
    screen: &'static str,
    tank: String,
    snapped: Instant,
}

impl Logbook {
    pub fn open(app: &App) -> Self {
        session_log::info("start", || {
            format!(
                "fishtanks {} {}x{} {}",
                crate::cli::VERSION,
                app.terminal_width,
                app.terminal_height,
                app.snapshot_line()
            )
        });
        Self {
            screen: app.screen_name(),
            tank: app.tank().name.clone(),
            snapped: Instant::now(),
        }
    }

    pub fn heard(event: &Event) {
        session_log::debug("event", || format!("{event:?}"));
    }

    pub fn follow(&mut self, app: &App) {
        let screen = app.screen_name();
        if screen != self.screen {
            session_log::info("screen", || format!("{} -> {screen}", self.screen));
            self.screen = screen;
        }
        if app.tank().name != self.tank {
            self.tank.clone_from(&app.tank().name);
            session_log::info("tank", || self.tank.clone());
        }
        if self.snapped.elapsed() >= SNAPSHOT_EVERY {
            self.snapped = Instant::now();
            session_log::debug("state", || app.snapshot_line());
        }
    }

    pub fn close(app: &App) {
        session_log::info("quit", || app.snapshot_line());
    }
}

impl App {
    fn screen_name(&self) -> &'static str {
        if self.zen {
            return "zen";
        }
        if self.void_ritual.is_blocking() {
            return "ritual";
        }
        match &self.active_overlay {
            None => "tank",
            Some(Overlay::Index(_)) => "index",
            Some(Overlay::Show { .. }) => "show",
            Some(Overlay::Inventory(_)) => "inventory",
            Some(Overlay::Fishing(_)) => "fishing",
            Some(Overlay::Catch(_)) => "catch",
            Some(Overlay::Shop(_)) => "shop",
            Some(Overlay::Fishtanks(_)) => "fishtanks",
            Some(Overlay::Circuit(_)) => "circuit",
            Some(Overlay::Foundry(_)) => "foundry",
            Some(Overlay::Wiring { .. }) => "wiring",
            Some(Overlay::ConsumePicker(_)) => "consume",
            Some(Overlay::Console(_)) => "console",
            Some(Overlay::Naming { .. }) => "naming",
            Some(Overlay::Junkfish(_)) => "junkfish",
            Some(Overlay::Cheat(_)) => "cheat",
            Some(Overlay::Notice(_)) => "notice",
            Some(Overlay::Ledger(_)) => "ledger",
            Some(Overlay::Casino(_)) => "casino",
            Some(Overlay::Toybox(_)) => "toybox",
            Some(Overlay::Dungeon(state)) => match state.view {
                View::Muster(_) => "dungeon party",
                View::Fight(_) => "dungeon fight",
                View::Room(_) => "dungeon room",
                View::Map(_) => "dungeon map",
            },
        }
    }

    fn snapshot_line(&self) -> String {
        format!(
            "screen={} tank={:?} fish={} tanks={} cash={:?} food={}",
            self.screen_name(),
            self.tank().name,
            self.tank().fish.len(),
            self.tanks.len(),
            self.purse.shown(),
            self.food_supply
        )
    }
}
