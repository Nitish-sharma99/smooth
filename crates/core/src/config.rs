//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use crate::i18n::tr;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(
    /// What the processor island tells.
    CpuShows { Usage, Both }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Gpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    Tray,
    ShowDesktop,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Gpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Tray,
        Island::ShowDesktop,
    ];
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
}

/// The pages of the settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    General,
    Look,
    Bar,
    Home,
    Search,
    Alerts,
    Keys,
    Ai,
    Feeds,
    Privacy,
    About,
}
impl Page {
    pub const ALL: [Page; 11] = [Page::General, Page::Look, Page::Bar, Page::Home, Page::Search, Page::Alerts, Page::Keys, Page::Ai, Page::Feeds, Page::Privacy, Page::About];
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub clock_seconds: bool,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    pub shadows: bool,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    /// Each slider shows its value.
    pub numbers: bool,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    /// Titles and the bars of the music rest on the screens where nobody works.
    pub rest_elsewhere: bool,
    pub album_colour: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    pub order: Vec<Island>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub cpu: CpuShows,
    pub disk: DiskShows,
    /// None follows the first available drive, as before.
    pub disk_letter: Option<char>,
    /// Show battery ring for connected Bluetooth audio devices on the status island.
    pub bluetooth_battery: bool,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
}

impl Bar {
    /// A missing drive may come back. Use the first one in the meantime, without changing the choice.
    pub fn shown_disk<'a, T>(&self, disks: &'a [T], letter: impl Fn(&T) -> char) -> Option<&'a T> {
        self.disk_letter.and_then(|wanted| disks.iter().find(|d| letter(d) == wanted)).or_else(|| disks.first())
    }

    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            self.show_tray();
        }
    }
    fn show_tray(&mut self) {
        if !self.order.contains(&Island::Tray) {
            let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
            self.order.insert(at, Island::Tray);
        }
    }
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
    /// Break length in minutes started automatically after Focus ends (`0` = off).
    pub focus_break: i64,
    /// Two quick timer button durations in minutes shown on the Home panel.
    pub quick_timers: [i64; 2],
}

impl Home {
    /// Step a duration up or down cleanly (`1` min under 10, `5` min under 60, `15` min above).
    pub fn step_minutes(cur: i64, up: bool, min: i64, max: i64) -> i64 {
        let next = if up {
            if cur == 0 && min == 0 {
                5
            } else if cur < 10 {
                cur + 1
            } else if cur < 60 {
                ((cur / 5) + 1) * 5
            } else {
                ((cur / 15) + 1) * 15
            }
        } else if cur <= 10 {
            cur - 1
        } else if cur <= 60 {
            ((cur - 1) / 5) * 5
        } else {
            ((cur - 1) / 15) * 15
        };
        next.clamp(min, max)
    }
    /// Compact duration label (`5m`, `15m`, `1h`, `1h 30`).
    pub fn short_minutes(m: i64) -> String {
        let m = m.max(0);
        if m < 60 {
            format!("{m}m")
        } else if m % 60 == 0 {
            format!("{}h", m / 60)
        } else {
            format!("{}h {:02}", m / 60, m % 60)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    /// Hide notifications, login codes and screenshots from the pill during presentations and full screen.
    pub quiet_when_presenting: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
    /// Leave API keys, tokens and private keys out of the clipboard history.
    pub skip_secrets: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    /// Read what the Claude app and Claude Code tell.
    pub claude: bool,
    pub codex: bool,
    /// Opt-in: runs `agy.exe usage --json` periodically when enabled.
    pub antigravity: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            clock: Clock::Auto,
            clock_seconds: false,
            week_starts_monday: true,
            welcomed: false,
            updates: true,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            shadows: true,
            accent: String::new(),
            font: String::new(),
            numbers: true,
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            marquee: true,
            rest_elsewhere: false,
            album_colour: true,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            order: vec![Disk, Memory, Cpu, Status, Pill, Apps, Ai],
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            hide: Hide::Never,
            reserve_space: true,
            icon_size: 26.0,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            cpu: CpuShows::Usage,
            disk: DiskShows::Free,
            disk_letter: None,
            bluetooth_battery: true,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25, focus_break: 0, quick_timers: [5, 15] }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, quiet_when_presenting: false, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true, skip_secrets: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: true, claude: true, codex: true, antigravity: false, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, accounts: BTreeMap::new() }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
    /// The same in words, for a limit of which `used` per cent are gone: "62% used" or "38% left".
    /// A number on its own could be read either way.
    pub fn says(&self, used: f32) -> String {
        let n = (self.shown(used / 100.0).clamp(0.0, 1.0) * 100.0).round() as u32;
        let words = match self.count {
            Count::Left => tr("{} left"),
            Count::Used => tr("{} used"),
        };
        words.replace("{}", &crate::i18n::percent(n))
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
        };
        c.repair();
        c
    }
    /// Does anything need the notifications of other programs? If not, nobody reads them.
    pub fn reads_notifications(&self) -> bool {
        self.home.notifications || self.alerts.in_pill || self.alerts.codes
    }
    /// Put back what one page of the settings shows. What is arranged elsewhere stays: pins, icons that
    /// were chosen, programs that count as games.
    pub fn reset(&mut self, page: Page) {
        let new = Config::default();
        match page {
            Page::General => {
                let old = &self.general;
                self.general =
                    General { win_key: old.win_key, alt_tab: old.alt_tab, media_keys: old.media_keys, clips_key: old.clips_key, updates: old.updates, welcomed: old.welcomed, ..new.general };
                self.games.step_aside = new.games.step_aside;
            }
            Page::Look => self.look = new.look,
            Page::Bar => {
                let old = std::mem::take(&mut self.bar);
                self.bar = Bar { pins: old.pins, icons: old.icons, start_pins: old.start_pins, tray_pins: old.tray_pins, ..new.bar };
                if !self.bar.tray_pins.is_empty() {
                    self.bar.show_tray();
                }
            }
            Page::Home => self.home = new.home,
            Page::Search => self.search = new.search,
            Page::Alerts => {
                self.alerts = Alerts { quiet_when_presenting: self.alerts.quiet_when_presenting, ..new.alerts };
            }
            Page::Keys => {
                let (g, n) = (&mut self.general, new.general);
                (g.win_key, g.alt_tab, g.media_keys, g.clips_key) = (n.win_key, n.alt_tab, n.media_keys, n.clips_key);
            }
            Page::Ai => {
                self.ai = new.ai;
                // Its island is switched on that page too.
                if !self.bar.order.contains(&Island::Ai) {
                    self.bar.order.push(Island::Ai);
                }
            }
            Page::Feeds => {
                self.weather = new.weather;
                self.feeds = Feeds { clipboard: self.feeds.clipboard, skip_secrets: self.feeds.skip_secrets, ..new.feeds };
            }
            Page::Privacy => {
                self.feeds.clipboard = new.feeds.clipboard;
                self.feeds.skip_secrets = new.feeds.skip_secrets;
                self.alerts.quiet_when_presenting = new.alerts.quiet_when_presenting;
            }
            Page::About => self.general.updates = new.general.updates,
        }
    }
    pub fn repair(&mut self) {
        // A language this version does not have, from a newer one or a typo, follows the system.
        if crate::i18n::find(&self.general.language).is_none() {
            self.general.language = crate::i18n::AUTO.into();
        }
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        self.bar.disk_letter = self.bar.disk_letter.filter(char::is_ascii_alphabetic).map(|l| l.to_ascii_uppercase());
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
        self.home.focus_break = self.home.focus_break.clamp(0, 60);
        for m in &mut self.home.quick_timers {
            *m = (*m).clamp(1, 180);
        }
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        assert!(Config::default().look.shadows);
        assert!(!Config::parse("[look]\nshadows = false").look.shadows);
        assert!(Config::default().bar.bluetooth_battery);
        assert!(!Config::parse("[bar]\nbluetooth_battery = false").bar.bluetooth_battery);
        assert_eq!(Config::default().bar.cpu, CpuShows::Usage);
        assert_eq!(Config::parse("[bar]\ncpu = \"both\"").bar.cpu, CpuShows::Both);
        c.bar.floating_panels = true;
        c.look.shadows = false;
        c.bar.bluetooth_battery = false;
        c.bar.cpu = CpuShows::Both;
        assert!(!c.bar.order.contains(&Island::ShowDesktop));
        c.bar.order.push(Island::ShowDesktop);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn disk_choice_follows_the_letter_and_survives_a_missing_drive() {
        let mut c = Config::parse("[bar]\ndisk = 'activity'");
        let shown = |bar: &Bar, drives: &[char]| bar.shown_disk(drives, |d| *d).copied();
        assert_eq!(shown(&c.bar, &['A', 'C']), Some('A'));
        c.bar.disk_letter = Some('D');
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!(saved.bar.disk, DiskShows::Activity);
        assert_eq!(shown(&saved.bar, &['A', 'C', 'D']), Some('D'));
        assert_eq!(shown(&saved.bar, &['C']), Some('C'));
        assert_eq!(shown(&saved.bar, &[]), None);
        assert_eq!(shown(&saved.bar, &['C', 'D']), Some('D'));
    }

    #[test]
    fn disk_letters_are_uppercase_or_unset() {
        assert_eq!(Config::parse("[bar]\ndisk_letter = 'd'").bar.disk_letter, Some('D'));
        assert_eq!(Config::parse("[bar]\ndisk_letter = '?'").bar.disk_letter, None);
    }

    #[test]
    fn slider_numbers_default_on_and_round_trip() {
        let mut c = Config::parse("[look]\ntint = 0.5");
        assert!(c.look.numbers);
        c.look.numbers = false;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(!saved.look.numbers);
        assert_eq!(saved.look.tint, 0.5);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    /// Settings in which nothing is as it came.
    fn all_changed() -> Config {
        Config::parse(
            r##"
[general]
language = "pl"
name = "Ola"
size = "large"
replace_taskbar = false
win_key = false
alt_tab = false
media_keys = false
clips_key = false
clock = "h12"
clock_seconds = true
week_starts_monday = false
welcomed = true
updates = false
[look]
theme = "dark"
glass = "solid"
tint = 0.3
shadows = false
accent = "#7aa2f7"
font = "Arial"
numbers = false
style = "calm"
speed = "snappy"
marquee = false
rest_elsewhere = true
album_colour = false
[bar]
edge = "top"
order = ["pill", "apps", "status"]
all_screens = false
apps_on = "own"
floating_panels = true
hide = "covered"
reserve_space = false
icon_size = 20.0
magnify = false
middle_click_closes = true
labels = false
cpu = "both"
disk = "activity"
disk_letter = "D"
bluetooth_battery = false
pins = ["a"]
hidden_apps = ["b"]
start_pins = ["c"]
tray_pins = ["g"]
[bar.icons]
a = "x.png"
[home]
media = false
timer = false
stash = false
todo = false
notifications = false
calendar = false
focus_minutes = 45
focus_break = 5
quick_timers = [10, 20]
[weather]
units = "fahrenheit"
town = { name = "Ruse", region = "BG", lat = 43.8, lon = 25.9 }
[search]
engine = "bing"
files = false
recent = false
all_apps = false
[alerts]
do_not_disturb = true
in_pill = false
codes = false
seconds = 10
agents = "all"
shots = false
quiet_when_presenting = true
muted = ["d"]
[games]
step_aside = false
exes = ["e.exe"]
[feeds]
github = "ola"
calendars = ["https://x/y.ics"]
clipboard = false
skip_secrets = false
[ai]
t3 = false
claude = false
codex = false
antigravity = true
sources = ["f.json"]
number = "week"
count = "used"
detail = "names"
warn = false
[ai.accounts]
claude = "hidden"
"##,
        )
    }
    /// Every value by its path, so that two settings can be compared.
    fn values(c: &Config) -> BTreeMap<String, String> {
        let t = toml::Table::try_from(c).unwrap();
        t.iter().flat_map(|(s, v)| v.as_table().unwrap().iter().map(move |(k, v)| (format!("{s}.{k}"), v.to_string()))).collect()
    }
    #[test]
    fn all_pages_together_put_everything_back() {
        let was = all_changed();
        for (k, v) in values(&Config::default()) {
            assert_ne!(values(&was).get(&k), Some(&v), "{k} should be changed for this test");
        }
        let mut c = was.clone();
        Page::ALL.into_iter().for_each(|p| c.reset(p));
        let mut want = Config::default();
        want.general.welcomed = true;
        want.games.exes = was.games.exes;
        (want.bar.pins, want.bar.start_pins, want.bar.icons) = (was.bar.pins, was.bar.start_pins, was.bar.icons);
        // Icons that stay pinned need their island, or nobody would see them.
        want.bar.tray_pins = was.bar.tray_pins;
        want.bar.order.insert(3, Island::Tray);
        assert_eq!(c, want);
    }
    #[test]
    fn a_page_puts_back_only_its_own() {
        let was = values(&all_changed());
        let mut by: BTreeMap<String, Page> = BTreeMap::new();
        for p in Page::ALL {
            let mut c = all_changed();
            c.reset(p);
            let now = values(&c);
            let changed: Vec<_> = was.keys().chain(now.keys()).filter(|k| was.get(*k) != now.get(*k)).cloned().collect::<std::collections::BTreeSet<_>>().into_iter().collect();
            assert!(!changed.is_empty(), "{p:?}");
            for k in changed {
                // The island of the AI limits is the one thing that is on two pages.
                if let (Some(other), true) = (by.insert(k.clone(), p), k != "bar.order") {
                    panic!("{k} belongs to {other:?} and {p:?}");
                }
            }
        }
        let mut c = all_changed();
        c.reset(Page::Ai);
        assert_eq!(c.bar.order, [Island::Pill, Island::Apps, Island::Status, Island::Ai], "the others stay where they are");
    }
    #[test]
    fn languages_round_trip() {
        for lang in ["auto", "en", "pl", "ru"] {
            let c = Config::parse(&format!("[general]\nlanguage = \"{lang}\"\n"));
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
            assert_eq!(c.general.language, lang);
        }
        assert_eq!(Config::parse("[general]\nlanguage = \"unknown\"\n").general.language, "auto");
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
        assert!(ai("[ai]\ncodex = false\n").claude);
        assert!(!ai("[ai]\nclaude = false\n").claude);
        assert!(!ai("[ai]\ncodex = false\n").antigravity);
        assert!(ai("[ai]\nantigravity = true\n").antigravity);
    }
    #[test]
    fn a_share_says_what_it_is() {
        let ai = |count| Ai { count, ..Ai::default() };
        assert_eq!((ai(Count::Used).says(62.0), ai(Count::Left).says(62.0)), ("62% used".into(), "38% left".into()));
        assert_eq!((ai(Count::Used).says(130.0), ai(Count::Left).says(130.0)), ("100% used".into(), "0% left".into()));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
    #[test]
    fn privacy_and_rest_settings_keep_defaults_and_round_trip() {
        let mut c = Config::parse("[feeds]\nclipboard = true\n[alerts]\nin_pill = true\n");
        assert!(c.feeds.skip_secrets);
        assert!(!c.alerts.quiet_when_presenting);
        assert!(!c.look.rest_elsewhere);
        c.feeds.skip_secrets = false;
        c.alerts.quiet_when_presenting = true;
        c.look.rest_elsewhere = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(!saved.feeds.skip_secrets);
        assert!(saved.alerts.quiet_when_presenting);
        assert!(saved.look.rest_elsewhere);
    }
    #[test]
    fn home_timer_presets_clamp_step_and_round_trip() {
        let mut c = Config::parse("[home]\nfocus_minutes = 52\nfocus_break = 999\nquick_timers = [0, 500]\n");
        assert_eq!((c.home.focus_minutes, c.home.focus_break, c.home.quick_timers), (52, 60, [1, 180]));
        c.home.focus_break = 17;
        c.home.quick_timers = [10, 45];
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()).home, c.home);
        assert_eq!(Home::step_minutes(0, true, 0, 60), 5);
        assert_eq!(Home::step_minutes(52, true, 1, 240), 55);
        assert_eq!(Home::step_minutes(52, false, 1, 240), 50);
        assert_eq!(Home::step_minutes(60, true, 1, 240), 75);
        assert_eq!(Home::step_minutes(60, false, 1, 240), 55);
        assert_eq!((Home::short_minutes(5), Home::short_minutes(60), Home::short_minutes(90)), ("5m".into(), "1h".into(), "1h 30".into()));
    }
}
