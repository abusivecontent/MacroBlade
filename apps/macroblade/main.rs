#![windows_subsystem = "windows"]
//! MacroBlade pour Windows, interface native egui.
//! Les touches sont envoyées avec SendInput (API standard Windows). Aucune injection dans Roblox,
//! aucune modification de ses fichiers, aucun contournement d'anti-cheat.

use config::{Config, Mode};
use eframe::egui;
mod ui;
use std::sync::atomic::Ordering::Relaxed as R;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

// =====================================================================================
// platform : Win32
// =====================================================================================
mod platform {
    use std::mem::size_of;
    use windows_sys::Win32::Foundation::{CloseHandle, HWND};
    use windows_sys::Win32::Media::{timeBeginPeriod, timeEndPeriod};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
        KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, MAPVK_VK_TO_VSC,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

    /// La touche (ou le bouton souris) est-elle enfoncée ?
    #[inline]
    pub fn key_down(vk: u32) -> bool {
        if vk == 0 {
            return false;
        }
        unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 }
    }

    fn tap(vk: u32) -> [INPUT; 2] {
        let scan = unsafe { MapVirtualKeyW(vk, MAPVK_VK_TO_VSC) } as u16;
        let extended = matches!(vk, 0x21..=0x28 | 0x2D | 0x2E);
        let base = KEYEVENTF_SCANCODE | if extended { KEYEVENTF_EXTENDEDKEY } else { 0 };
        let mk = |flags: u32| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: 0,
                    wScan: scan,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        [mk(base), mk(base | KEYEVENTF_KEYUP)]
    }

    /// Une "salve" pré-construite : touche 1 (+ touche 2 si définie). Aucune allocation à l'usage.
    #[derive(Clone, Copy)]
    pub struct Taps {
        inputs: [INPUT; 4],
        count: u32,
        pub keys: u32,
    }

    pub fn build_taps(k1: u32, k2: u32) -> Taps {
        let a = if k1 != 0 {
            tap(k1)
        } else {
            [unsafe { std::mem::zeroed() }; 2]
        };
        let (b, n) = if k2 != 0 {
            (tap(k2), if k1 != 0 { 4u32 } else { 2u32 })
        } else {
            (a, if k1 != 0 { 2u32 } else { 0u32 })
        };
        let keys = if k1 != 0 && k2 != 0 {
            2
        } else if k1 != 0 || k2 != 0 {
            1
        } else {
            0
        };
        Taps {
            inputs: [a[0], a[1], b[0], b[1]],
            count: n,
            keys,
        }
    }

    pub fn foreground() -> Option<(HWND, u32)> {
        let mut pid = 0;
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.is_null() || GetWindowThreadProcessId(hwnd, &mut pid) == 0 || pid == 0 {
                return None;
            }
            Some((hwnd, pid))
        }
    }

    pub fn app_focused() -> bool {
        foreground().is_some_and(|(_, pid)| pid == std::process::id())
    }

    pub fn player_path(path: &str) -> bool {
        let mut parts = path.rsplit('\\');
        parts
            .next()
            .is_some_and(|n| n.eq_ignore_ascii_case("RobloxPlayerBeta.exe"))
            && parts
                .next()
                .is_some_and(|v| v.starts_with("version-") && v.len() > 8)
            && parts.next().is_some_and(|n| n.eq_ignore_ascii_case("Versions"))
            && parts.next().is_some_and(|n| n.eq_ignore_ascii_case("Roblox"))
    }

    pub fn player() -> Option<(HWND, u32)> {
        let target = foreground()?;
        let mut buf = [0u16; 1024];
        let mut size = buf.len() as u32;
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, target.1);
            if handle.is_null() {
                return None;
            }
            let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut size);
            CloseHandle(handle);
            if ok == 0 {
                return None;
            }
        }
        player_path(&String::from_utf16_lossy(&buf[..size as usize])).then_some(target)
    }

    pub fn send(t: &Taps, target: (HWND, u32)) -> bool {
        // SendInput is global. Minimize the gap between checking focus and sending.
        if t.count == 0 || [0x11, 0x12, 0x5B, 0x5C].into_iter().any(key_down) || foreground() != Some(target)
        {
            return false;
        }
        unsafe { SendInput(t.count, t.inputs.as_ptr(), size_of::<INPUT>() as i32) == t.count }
    }

    pub fn apply_boost(level: u8) {
        if level > 0 {
            unsafe {
                timeBeginPeriod(1);
            }
        }
    }

    pub fn release_boost(level: u8) {
        if level > 0 {
            unsafe {
                timeEndPeriod(1);
            }
        }
    }
}

// =====================================================================================
// keys : noms et capture
// =====================================================================================
mod keys {
    use crate::platform;

    pub fn name(vk: u32) -> String {
        if vk == 0 {
            return "Aucune".into();
        }
        match vk {
            0x30..=0x39 | 0x41..=0x5A => (vk as u8 as char).to_string(),
            0x70..=0x87 => format!("F{}", vk - 0x6F),
            0x04 => "Souris 3".into(),
            0x05 => "Souris 4".into(),
            0x06 => "Souris 5".into(),
            0x08 => "Retour".into(),
            0x09 => "TAB".into(),
            0x0D => "Entrée".into(),
            0x14 => "CAPS".into(),
            0x20 => "Espace".into(),
            0x21 => "PGUP".into(),
            0x22 => "PGDN".into(),
            0x23 => "END".into(),
            0x24 => "HOME".into(),
            0x25 => "Gauche".into(),
            0x26 => "Haut".into(),
            0x27 => "Droite".into(),
            0x28 => "Bas".into(),
            0x2D => "INSERT".into(),
            0x2E => "Suppr".into(),
            0x60..=0x69 => format!("NUM{}", vk - 0x60),
            0x6A => "NUM*".into(),
            0x6B => "NUM+".into(),
            0x6D => "NUM-".into(),
            0x6E => "NUM.".into(),
            0x6F => "NUM/".into(),
            0xA0 => "LSHIFT".into(),
            0xA1 => "RSHIFT".into(),
            0xA2 => "LCTRL".into(),
            0xA3 => "RCTRL".into(),
            0xA4 => "LALT".into(),
            0xA5 => "RALT".into(),
            0xBA => ";".into(),
            0xBB => "=".into(),
            0xBC => ",".into(),
            0xBD => "-".into(),
            0xBE => ".".into(),
            0xBF => "/".into(),
            0xC0 => "`".into(),
            0xDB => "[".into(),
            0xDC => "\\".into(),
            0xDD => "]".into(),
            0xDE => "'".into(),
            _ => format!("0x{vk:02X}"),
        }
    }

    /// Première touche enfoncée. Echap (annulation) et clics gauche/droit sont ignorés.
    pub fn capture(allow_mouse: bool) -> Option<u32> {
        for vk in 0x04u32..=0xFE {
            if (0x04..=0x06).contains(&vk) && !allow_mouse {
                continue;
            }
            if matches!(vk, 0x07 | 0x0A..=0x0C | 0x10..=0x12 | 0x1B) {
                continue;
            }
            if platform::key_down(vk) {
                return Some(vk);
            }
        }
        None
    }
}

// =====================================================================================
// config : paramètres, validation, sauvegarde
// =====================================================================================
mod config {
    use serde::{Deserialize, Serialize};
    use std::path::PathBuf;

    #[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Lang {
        Fr,
        En,
        Ru,
        Ko,
    }
    #[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Mode {
        Hold,
        Toggle,
    }

    #[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Theme {
        Snow,
        Rain,
        Hearts,
        Matrix,
        Confetti,
        Stars,
        Glitch,
        Sparks,
    }
    #[derive(Serialize, Deserialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct Profile {
        pub name: String,
        pub interval_ms: f32,
        pub mode: Mode,
        pub trigger_vk: u32,
        pub key1_vk: u32,
        pub key2_vk: u32,
        pub hide_vk: u32,
        pub start_burst: bool,
        pub burst_power: u8,
    }

    impl Default for Profile {
        fn default() -> Self {
            Self {
                name: "Default".into(),
                interval_ms: 2.0,
                mode: Mode::Hold,
                trigger_vk: 0x06, // Mouse 5
                key1_vk: 0x45,    // E
                key2_vk: 0,
                hide_vk: 0x73, // F4
                start_burst: true,
                burst_power: 47,
            }
        }
    }

    #[derive(Serialize, Deserialize, Clone, Debug)]
    #[serde(default)]
    pub struct Config {
        pub language: Lang,
        pub mode: Mode,
        pub trigger_vk: u32,
        pub key1_vk: u32,
        pub key2_vk: u32, // 0 = aucune
        pub hide_vk: u32,
        pub quit_vk: u32,
        pub interval_ms: f32,
        pub start_burst: bool,
        pub burst_power: u8,
        pub boost_duration_s: u8,
        pub theme: Theme,
        pub intensity: u32,
        pub accent: [u8; 3],
        pub bg_path: String,
        pub logo_path: String,
        pub boost: u8, // 0 Off, 1 Standard, 2 Max
        pub active_profile: String,
        pub profiles: Vec<Profile>,
    }

    impl Default for Config {
        fn default() -> Self {
            let def_prof = Profile::default();
            Self {
                language: Lang::Fr,
                mode: def_prof.mode,
                trigger_vk: def_prof.trigger_vk,
                key1_vk: def_prof.key1_vk,
                key2_vk: def_prof.key2_vk,
                hide_vk: def_prof.hide_vk,
                quit_vk: 0x77, // F8
                interval_ms: def_prof.interval_ms,
                start_burst: def_prof.start_burst,
                burst_power: def_prof.burst_power,
                boost_duration_s: 3,
                theme: Theme::Sparks,
                intensity: 0,
                accent: [224, 48, 22],
                bg_path: String::new(),
                logo_path: String::new(),
                boost: 1,
                active_profile: "Default".into(),
                profiles: vec![def_prof],
            }
        }
    }

    impl Config {
        pub fn keys_ok(&self) -> bool {
            keys_valid(
                self.trigger_vk,
                self.key1_vk,
                self.key2_vk,
                self.hide_vk,
                self.quit_vk,
            )
        }

        pub fn sanitize(&mut self) {
            if !self.interval_ms.is_finite() {
                self.interval_ms = 2.0;
            }
            self.interval_ms = self.interval_ms.clamp(0.5, 500.0);
            self.burst_power = self.burst_power.min(100);
            self.boost_duration_s = self.boost_duration_s.clamp(1, 10);
            self.intensity = self.intensity.min(150);
            self.boost = self.boost.min(2);
            if !self.keys_ok() {
                let d = Config::default();
                self.trigger_vk = d.trigger_vk;
                self.key1_vk = d.key1_vk;
                self.key2_vk = d.key2_vk;
                self.quit_vk = d.quit_vk;
                self.hide_vk = d.hide_vk;
            }
            self.profiles.retain(|p| p.valid(self.quit_vk));
            if self.profiles.is_empty() {
                self.quit_vk = STOP;
                self.profiles.push(Profile::default());
            }
        }
    }

    pub const STOP: u32 = 0x77; // F8 is always available, even with legacy settings.

    fn keys_valid(trigger: u32, key1: u32, key2: u32, hide: u32, quit: u32) -> bool {
        let output = |v| {
            matches!(v, 0x08 | 0x09 | 0x0D | 0x14 | 0x20..=0x28 | 0x2D..=0x2E
            | 0x30..=0x39 | 0x41..=0x5A | 0x60..=0x6B | 0x6D..=0x87 | 0xBA..=0xC0 | 0xDB..=0xDE)
        };
        let shortcut = |v| output(v) || matches!(v, 4..=6 | 0xA0..=0xA5);
        let keys = [trigger, key1, key2, hide];
        output(key1)
            && (key2 == 0 || output(key2))
            && shortcut(quit)
            && !matches!(trigger, 0xA2..=0xA5)
            && [trigger, hide].iter().all(|&v| v == 0 || shortcut(v))
            && keys
                .iter()
                .enumerate()
                .all(|(i, &v)| v == 0 || (v != STOP && v != quit && !keys[..i].contains(&v)))
    }

    pub fn valid_name(name: &str) -> bool {
        !name.is_empty()
            && name.len() <= 128
            && name.trim() == name
            && name.chars().all(|c| c.is_alphanumeric() || " _-".contains(c))
    }

    impl Profile {
        pub fn valid(&self, quit: u32) -> bool {
            valid_name(&self.name)
                && (0.5..=500.0).contains(&self.interval_ms)
                && self.burst_power <= 100
                && keys_valid(self.trigger_vk, self.key1_vk, self.key2_vk, self.hide_vk, quit)
        }
    }

    pub fn import(reader: impl std::io::Read, quit: u32) -> Option<Profile> {
        use std::io::Read;
        const MAX: u64 = 16 * 1024;
        let mut bytes = Vec::new();
        reader.take(MAX + 1).read_to_end(&mut bytes).ok()?;
        if bytes.len() as u64 > MAX {
            return None;
        }
        let profile: Profile = serde_json::from_slice(&bytes).ok()?;
        profile.valid(quit).then_some(profile)
    }

    fn path() -> PathBuf {
        let base = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
        PathBuf::from(base).join("KS").join("config.json")
    }

    pub fn load() -> Config {
        let p = path();
        let mut c = match std::fs::read_to_string(&p) {
            Ok(s) => match serde_json::from_str::<Config>(&s) {
                Ok(c) => c,
                Err(_) => {
                    let _ = std::fs::rename(&p, p.with_extension("json.bak"));
                    Config::default()
                }
            },
            Err(_) => Config::default(),
        };
        if !c.keys_ok() || c.profiles.iter().any(|profile| !profile.valid(c.quit_vk)) {
            let _ = std::fs::copy(&p, p.with_extension("json.bak"));
        }
        c.sanitize();
        c
    }

    pub fn save(c: &Config) -> bool {
        if !c.keys_ok() {
            return false;
        }
        let p = path();
        if let Some(dir) = p.parent() {
            if std::fs::create_dir_all(dir).is_err() {
                return false;
            }
        }
        let Ok(s) = serde_json::to_string_pretty(c) else {
            return false;
        };
        let tmp = p.with_extension("json.tmp");
        std::fs::write(&tmp, s).is_ok() && std::fs::rename(&tmp, &p).is_ok()
    }
}

// =====================================================================================
mod engine {
    use crate::config::{Config, Mode};
    use crate::platform;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed as R};
    use std::sync::Arc;
    use std::thread::{self, JoinHandle};
    use std::time::{Duration, Instant};

    pub struct Shared {
        pub interval_us: AtomicU32,
        pub toggle_mode: AtomicBool,
        pub trigger_vk: AtomicU32,
        pub key1_vk: AtomicU32,
        pub key2_vk: AtomicU32,
        pub hide_vk: AtomicU32,
        pub quit_vk: AtomicU32,
        pub start_burst: AtomicBool,
        pub burst_power: AtomicU32,
        pub boost_duration_ms: AtomicU32,
        pub boost_request: AtomicBool,
        pub boost_active: AtomicBool,
        pub running: AtomicBool,
        pub arm_requested: AtomicBool,
        pub blocked: AtomicBool,
        pub failed: AtomicBool,
        pub actual_kps: AtomicU32,
        pub capturing: AtomicBool,
        pub hide_requested: AtomicBool,
        pub quit_requested: AtomicBool,
        pub quit: AtomicBool,
    }

    impl Shared {
        pub fn from_cfg(c: &Config) -> Self {
            let s = Self {
                interval_us: AtomicU32::new(2_000),
                toggle_mode: AtomicBool::new(false),
                trigger_vk: AtomicU32::new(0),
                key1_vk: AtomicU32::new(0),
                key2_vk: AtomicU32::new(0),
                hide_vk: AtomicU32::new(0),
                quit_vk: AtomicU32::new(0),
                start_burst: AtomicBool::new(true),
                burst_power: AtomicU32::new(47),
                boost_duration_ms: AtomicU32::new(3_000),
                boost_request: AtomicBool::new(false),
                boost_active: AtomicBool::new(false),
                running: AtomicBool::new(false),
                arm_requested: AtomicBool::new(false),
                blocked: AtomicBool::new(false),
                failed: AtomicBool::new(false),
                actual_kps: AtomicU32::new(0),
                capturing: AtomicBool::new(false),
                hide_requested: AtomicBool::new(false),
                quit_requested: AtomicBool::new(false),
                quit: AtomicBool::new(false),
            };
            s.sync(c);
            s
        }

        pub fn sync(&self, c: &Config) {
            self.interval_us
                .store(((c.interval_ms * 1000.0) as u32).max(500), R);
            self.toggle_mode.store(c.mode == Mode::Toggle, R);
            self.trigger_vk.store(c.trigger_vk, R);
            self.key1_vk.store(c.key1_vk, R);
            self.key2_vk.store(c.key2_vk, R);
            self.hide_vk.store(c.hide_vk, R);
            self.quit_vk.store(c.quit_vk, R);
            self.start_burst.store(c.start_burst, R);
            self.burst_power.store(c.burst_power as u32, R);
            self.boost_duration_ms.store(c.boost_duration_s as u32 * 1_000, R);
        }
    }

    pub fn spawn(sh: Arc<Shared>, boost: u8, ui: eframe::egui::Context) -> JoinHandle<()> {
        thread::Builder::new()
            .name("ks-engine".into())
            .stack_size(128 * 1024)
            .spawn(move || run(sh, boost, ui))
            .expect("engine thread")
    }

    fn run(sh: Arc<Shared>, boost: u8, ui: eframe::egui::Context) {
        platform::apply_boost(boost);

        let (mut k1, mut k2) = (sh.key1_vk.load(R), sh.key2_vk.load(R));
        let mut taps = platform::build_taps(k1, k2);

        let mut prev_trig = true;
        let mut prev_hide = false;
        let mut sending = false;
        let mut next = Instant::now();
        let mut win_start = Instant::now();
        let mut count = 0u32;
        let mut target = None;
        let mut wait_until = None;
        let mut boost_until: Option<Instant> = None;

        while !sh.quit.load(R) {
            if platform::key_down(crate::config::STOP) || platform::key_down(sh.quit_vk.load(R)) {
                sh.running.store(false, R);
                sh.actual_kps.store(0, R);
                sh.quit_requested.store(true, R);
                ui.request_repaint();
                break;
            }
            if sh.capturing.load(R) {
                target = None;
                wait_until = None;
                sh.arm_requested.store(false, R);
                sh.blocked.store(false, R);
                sh.running.store(false, R);
                if sending {
                    sending = false;
                    sh.actual_kps.store(0, R);
                }
                prev_trig = true;
                prev_hide = true;
                thread::sleep(Duration::from_millis(5));
                continue;
            }

            let h = platform::key_down(sh.hide_vk.load(R));
            if h && !prev_hide {
                sh.hide_requested.store(true, R);
                ui.request_repaint();
            }
            prev_hide = h;

            let trig = platform::key_down(sh.trigger_vk.load(R));
            if trig != prev_trig {
                let toggle = sh.toggle_mode.load(R);
                if trig {
                    if toggle {
                        let r = sh.running.load(R);
                        sh.running.store(!r, R);
                    } else {
                        sh.running.store(true, R);
                    }
                } else if !toggle {
                    sh.running.store(false, R);
                }
                prev_trig = trig;
            }

            let now = Instant::now();
            // Le clic prépare le boost, le chrono démarrera au premier envoi
            if !sh.start_burst.load(R) {
                sh.boost_request.store(false, R);
                boost_until = None;
                sh.boost_active.store(false, R);
            }
            if boost_until.is_some_and(|until| now >= until) {
                boost_until = None;
                sh.boost_active.store(false, R);
            }
            if sh.arm_requested.swap(false, R) {
                wait_until = Some(now + Duration::from_secs(10));
                sh.running.store(true, R);
            }
            if !sh.running.load(R) {
                target = None;
                wait_until = None;
            } else if let Some(window) = target {
                if platform::foreground() != Some(window) {
                    target = None;
                }
            } else if wait_until.is_some_and(|deadline| now >= deadline) {
                wait_until = None;
            } else if wait_until.is_none() || !platform::app_focused() {
                target = platform::player();
                wait_until = None;
            }
            if target.is_none() && wait_until.is_none() && sh.running.swap(false, R) && !sending {
                sh.failed.store(true, R);
                ui.request_repaint();
            }
            let was_waiting = sh.blocked.swap(wait_until.is_some(), R);
            let want = target.is_some();
            if want != sending || was_waiting != wait_until.is_some() {
                ui.request_repaint();
            }

            if want && sh.boost_request.swap(false, R) {
                let ms = sh.boost_duration_ms.load(R).clamp(1_000, 10_000) as u64;
                boost_until = Some(now + Duration::from_millis(ms));
                sh.boost_active.store(true, R);
                next = now;
            }

            if want && !sending {
                next = now;
                win_start = now;
                count = 0;
            } else if !want && sending {
                boost_until = None;
                sh.boost_active.store(false, R);
                sh.actual_kps.store(0, R);
                count = 0;
            }
            sending = want;

            if want {
                let (n1, n2) = (sh.key1_vk.load(R), sh.key2_vk.load(R));
                if n1 != k1 || n2 != k2 {
                    k1 = n1;
                    k2 = n2;
                    taps = platform::build_taps(k1, k2);
                }

                let base_interval = sh.interval_us.load(R).max(500);
                let iv_us = if sh.boost_active.load(R) {
                    let power = sh.burst_power.load(R).min(100) as f32 / 100.0;
                    ((base_interval as f32) / (1.0 + power)).round() as u32
                } else {
                    base_interval
                };
                let iv = Duration::from_micros(iv_us.max(500) as u64);
                if now >= next {
                    if !target.is_some_and(|window| platform::send(&taps, window)) {
                        sh.running.store(false, R);
                        sh.failed.store(true, R);
                        sh.actual_kps.store(0, R);
                        target = None;
                        continue;
                    }
                    count += taps.keys;
                    next += iv;
                    if next + iv < now {
                        next = now;
                    }
                }

                let el = now.duration_since(win_start);
                if el >= Duration::from_millis(500) {
                    let ms = el.as_millis().max(1) as u32;
                    sh.actual_kps.store(count * 1000 / ms, R);
                    count = 0;
                    win_start = now;
                }

                let rem = next.saturating_duration_since(Instant::now());
                thread::sleep(rem.min(Duration::from_millis(2)));
            } else {
                thread::sleep(Duration::from_millis(2));
            }
        }

        sh.boost_active.store(false, R);
        platform::release_boost(boost);
    }
}

// =====================================================================================
#[derive(Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    Core,
    Boost,
    Journal,
    Profiles,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CaptureTarget {
    None,
    SpamKey,
    SecondKey,
    ActivationKey,
    HideKey,
}

struct LogEntry {
    ts: String,
    msg: String,
}

struct App {
    cfg: Config,
    sh: Arc<engine::Shared>,
    engine_handle: Option<JoinHandle<()>>,
    tab: ActiveTab,
    capture: CaptureTarget,
    logs: Vec<LogEntry>,
    logo: egui::TextureHandle,
    confirm_delete: bool,
    selected_profile: usize,
    new_profile_name: String,
    status_msg: Option<(String, Instant)>,
    hidden_minimized: bool,
}

impl App {
    fn now_hms() -> String {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() % 86400)
            .unwrap_or(0);
        let h = secs / 3600;
        let m = (secs % 3600) / 60;
        let s = secs % 60;
        format!("{h:02}:{m:02}:{s:02}")
    }

    fn push_log(&mut self, msg: impl Into<String>) {
        self.logs.insert(
            0,
            LogEntry {
                ts: Self::now_hms(),
                msg: msg.into(),
            },
        );
        if self.logs.len() > 80 {
            self.logs.pop();
        }
    }

    fn set_msg(&mut self, msg: impl Into<String>) {
        self.status_msg = Some((msg.into(), Instant::now()));
    }

    fn target_kps(&self) -> u32 {
        let iv = self.cfg.interval_ms.max(0.5);
        (1000.0 / iv).round() as u32
    }

    fn sync_active_profile_fields(&mut self) {
        if let Some(p) = self.cfg.profiles.get_mut(self.selected_profile) {
            p.interval_ms = self.cfg.interval_ms;
            p.mode = self.cfg.mode;
            p.trigger_vk = self.cfg.trigger_vk;
            p.key1_vk = self.cfg.key1_vk;
            p.key2_vk = self.cfg.key2_vk;
            p.hide_vk = self.cfg.hide_vk;
            p.start_burst = self.cfg.start_burst;
            p.burst_power = self.cfg.burst_power;
        }
    }

    fn save_config(&mut self) {
        if !config::save(&self.cfg) {
            self.set_msg("Impossible de sauvegarder les réglages.");
        }
    }

    fn available_name(&self, name: &str) -> bool {
        config::valid_name(name) && !self.cfg.profiles.iter().any(|p| p.name == name)
    }

    fn load_profile(&mut self, idx: usize) {
        if let Some(p) = self.cfg.profiles.get(idx).cloned() {
            self.sh.running.store(false, R);
            self.capture = CaptureTarget::None;
            self.selected_profile = idx;
            self.cfg.active_profile = p.name.clone();
            self.cfg.interval_ms = p.interval_ms;
            self.cfg.mode = p.mode;
            self.cfg.trigger_vk = p.trigger_vk;
            self.cfg.key1_vk = p.key1_vk;
            self.cfg.key2_vk = p.key2_vk;
            self.cfg.hide_vk = p.hide_vk;
            self.cfg.start_burst = p.start_burst;
            self.cfg.burst_power = p.burst_power;
            self.confirm_delete = false;
            self.sh.boost_request.store(false, R);
            self.sh.sync(&self.cfg);
            self.save_config();
            self.push_log(format!("Profil chargé · {}", p.name));
        }
    }

    fn new(cc: &eframe::CreationContext<'_>, icon: &egui::IconData) -> Self {
        let cfg = config::load();

        let sh = Arc::new(engine::Shared::from_cfg(&cfg));
        let engine_handle = Some(engine::spawn(Arc::clone(&sh), cfg.boost, cc.egui_ctx.clone()));

        let selected_profile = cfg
            .profiles
            .iter()
            .position(|p| p.name == cfg.active_profile)
            .unwrap_or(0);

        ui::style(&cc.egui_ctx);
        let logo = cc.egui_ctx.load_texture(
            "Koni",
            egui::ColorImage::from_rgba_unmultiplied([icon.width as usize, icon.height as usize], &icon.rgba),
            egui::TextureOptions::LINEAR,
        );

        let mut app = Self {
            cfg,
            sh,
            engine_handle,
            tab: ActiveTab::Core,
            capture: CaptureTarget::None,
            logs: Vec::new(),
            logo,
            confirm_delete: false,
            selected_profile,
            new_profile_name: String::new(),
            status_msg: None,
            hidden_minimized: false,
        };

        app.push_log("MacroBlade est prêt.");
        app
    }

    fn handle_key_capture(&mut self, ctx: &egui::Context) {
        if self.capture == CaptureTarget::None {
            self.sh.capturing.store(false, R);
            return;
        }
        self.sh.capturing.store(true, R);
        ctx.request_repaint_after(Duration::from_millis(16));

        if !platform::app_focused() || ctx.input(|i| !i.focused || i.key_pressed(egui::Key::Escape)) {
            self.capture = CaptureTarget::None;
            self.sh.capturing.store(false, R);
            return;
        }

        if let Some(vk) = keys::capture(true) {
            let mut candidate = self.cfg.clone();
            let (field, label) = match self.capture {
                CaptureTarget::SpamKey => (&mut candidate.key1_vk, "Touche répétée"),
                CaptureTarget::SecondKey => (&mut candidate.key2_vk, "Deuxième touche"),
                CaptureTarget::ActivationKey => (&mut candidate.trigger_vk, "Activation"),
                CaptureTarget::HideKey => (&mut candidate.hide_vk, "Réduction"),
                CaptureTarget::None => return,
            };
            *field = vk;
            self.capture = CaptureTarget::None;
            if !candidate.keys_ok() || !platform::app_focused() {
                self.set_msg("Touche indisponible ou déjà utilisée.");
                return;
            }
            self.cfg = candidate;
            self.push_log(format!("{label} · {}", keys::name(vk)));
            self.sync_active_profile_fields();
            self.sh.sync(&self.cfg);
            self.save_config();
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.sh.quit_requested.swap(false, R) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        if self.sh.failed.swap(false, R) {
            self.set_msg(
                "Macro arrêtée. Vérifie que Roblox est au premier plan et relâche Ctrl, Alt et Windows.",
            );
        }

        if self.sh.hide_requested.swap(false, R) {
            self.hidden_minimized = !self.hidden_minimized;
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(self.hidden_minimized));
        }

        self.handle_key_capture(ctx);
        if self.sh.running.load(R) || self.status_msg.is_some() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }

        self.draw(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.sh.quit.store(true, R);
        if let Some(h) = self.engine_handle.take() {
            let _ = h.join();
        }
        self.save_config();
    }
}

fn main() -> eframe::Result<()> {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../../data/assetskoni/favicon.png"))
        .expect("favicon Koni invalide");
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([840.0, 600.0])
            .with_min_inner_size([800.0, 520.0])
            .with_icon(icon.clone())
            .with_decorations(false),
        ..Default::default()
    };

    eframe::run_native(
        "MacroBlade",
        native_options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, &icon)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use config::{Profile, STOP};

    #[test]
    fn only_player_install_layout_matches() {
        assert!(platform::player_path(
            r"C:\Apps\Roblox\Versions\version-123\RobloxPlayerBeta.exe"
        ));
        for path in [
            r"C:\Other\RobloxPlayerBeta.exe",
            r"C:\Roblox\Versions\version-1\RobloxPlayerBeta.exe.bak",
            "Roblox",
        ] {
            assert!(!platform::player_path(path));
        }
    }

    #[test]
    fn reject_shortcut_collisions_and_invalid_output() {
        let mut p = Profile::default();
        for key in [0, STOP, p.trigger_vk, p.hide_vk, 0x5B, 0xA2, 0xFF] {
            p.key1_vk = key;
            assert!(!p.valid(STOP));
        }
        p.key1_vk = 0x45;
        p.key2_vk = 0x45;
        assert!(!p.valid(STOP));
        p.key2_vk = 0;
        p.hide_vk = STOP;
        assert!(!p.valid(STOP));
    }

    #[test]
    fn import_is_bounded_and_strict() {
        let mut data = serde_json::to_vec(&Profile::default()).unwrap();
        assert!(config::import(&data[..], STOP).is_some());
        data.resize(16385, b' ');
        assert!(config::import(&data[..], STOP).is_none());
        assert!(config::import(&b"{}"[..], STOP).is_none());
        for (field, value) in [
            ("name", serde_json::json!("../escape")),
            ("interval_ms", serde_json::json!(0.1)),
            ("burst_power", serde_json::json!(101)),
            ("quit_vk", serde_json::json!(0)),
        ] {
            let mut p = serde_json::to_value(Profile::default()).unwrap();
            p[field] = value;
            assert!(config::import(&serde_json::to_vec(&p).unwrap()[..], STOP).is_none());
        }
    }

    #[test]
    fn legacy_settings_cannot_disable_safety() {
        let mut c: Config = serde_json::from_str(r#"{"roblox_only":false,"key1_vk":119}"#).unwrap();
        c.profiles[0].trigger_vk = STOP;
        c.sanitize();
        assert!(c.keys_ok());
        assert!(c.profiles[0].valid(c.quit_vk));
        assert!(serde_json::to_value(c).unwrap().get("roblox_only").is_none());
    }
}
