//! Local-play DIP switches: the operator settings a cabinet owner would flip
//! (blood, difficulty, attract sound...), exposed as an in-game overlay.
//!
//! FBNeo declares each driver's DIPs as core options
//! (`fbneo-dipswitch-<driver>-<Name>`) and reads them back with
//! `GET_VARIABLE` at load and whenever `GET_VARIABLE_UPDATE` says something
//! changed (checked at the end of every `retro_run`). Answering those is all
//! a change takes; no reload.
//!
//! The catch: DIP values live outside the savestate (the T-unit and Wolf
//! scan functions never touch them), so reloading the clean boot state does
//! NOT put them back. A DIP a player changed locally would ride straight
//! into an online match and desync it. Overrides therefore only answer while
//! `active` — set on entering local play, cleared (and pushed into the core
//! synchronously, via `deactivate`) before anything else runs the core.
//! DIPs a game's `Profile::dip_options` pins are never overridable.

use crate::retro::{self, AvMode, Core};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

#[derive(Clone, Debug)]
pub struct DipDef {
    pub key: String,
    pub label: String,
    pub values: Vec<String>,
    pub default: String,
}

struct State {
    defs: Vec<DipDef>,
    /// key -> value, only for values that differ from the default.
    overrides: BTreeMap<String, String>,
    active: bool,
    /// Keys ever answered with an override this process. Those must be
    /// answered with their default afterwards, because FBNeo leaves a DIP
    /// alone when `GET_VARIABLE` has no answer for it. Untouched keys stay
    /// unanswered, exactly as before this module existed.
    touched: BTreeSet<String>,
}

static STATE: Mutex<State> = Mutex::new(State {
    defs: Vec::new(),
    overrides: BTreeMap::new(),
    active: false,
    touched: BTreeSet::new(),
});

static UPDATE_PENDING: AtomicBool = AtomicBool::new(false);

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// The core's DIP declarations, from `SET_CORE_OPTIONS` during load.
pub fn register_defs(defs: Vec<DipDef>) {
    crate::dlog!("retro", "core declared {} DIP switches", defs.len());
    state().defs = defs;
}

/// `GET_VARIABLE` answer for a DIP key the game profile doesn't pin.
pub fn answer(key: &str) -> Option<String> {
    let st = state();
    if st.active {
        if let Some(v) = st.overrides.get(key) {
            return Some(v.clone());
        }
    }
    if st.touched.contains(key) {
        return st
            .defs
            .iter()
            .find(|d| d.key == key)
            .map(|d| d.default.clone());
    }
    None
}

/// `GET_VARIABLE_UPDATE` answer. Consumed by the read.
pub fn take_update() -> bool {
    UPDATE_PENDING.swap(false, Ordering::Relaxed)
}

/// Seed from config.toml at startup. Doesn't touch the core: nothing is
/// active until local play starts.
pub fn set_overrides(map: BTreeMap<String, String>) {
    state().overrides = map;
}

pub fn overrides() -> BTreeMap<String, String> {
    state().overrides.clone()
}

/// The DIPs a player may change, with each one's current value.
pub fn entries() -> Vec<(DipDef, String)> {
    let st = state();
    st.defs
        .iter()
        .filter(|d| crate::game::core_option(&d.key).is_none())
        .map(|d| {
            let cur = st
                .overrides
                .get(&d.key)
                .cloned()
                .unwrap_or_else(|| d.default.clone());
            (d.clone(), cur)
        })
        .collect()
}

/// Step one DIP through its values. Takes effect at the end of the next
/// emulated frame.
pub fn cycle(key: &str, delta: i32) {
    let mut st = state();
    let Some(def) = st.defs.iter().find(|d| d.key == key).cloned() else {
        return;
    };
    if def.values.is_empty() {
        return;
    }
    let cur = st.overrides.get(key).unwrap_or(&def.default);
    let idx = def.values.iter().position(|v| v == cur).unwrap_or(0) as i32;
    let n = def.values.len() as i32;
    let next = def.values[(idx + delta).rem_euclid(n) as usize].clone();
    if next == def.default {
        st.overrides.remove(key);
    } else {
        st.overrides.insert(key.to_string(), next);
    }
    st.touched.insert(key.to_string());
    if st.active {
        UPDATE_PENDING.store(true, Ordering::Relaxed);
    }
}

pub fn clear_overrides() {
    let mut st = state();
    let keys: Vec<String> = st.overrides.keys().cloned().collect();
    st.touched.extend(keys);
    st.overrides.clear();
    if st.active {
        UPDATE_PENDING.store(true, Ordering::Relaxed);
    }
}

/// Local play started: overrides apply from the next frame.
pub fn activate() {
    let mut st = state();
    if st.active {
        return;
    }
    st.active = true;
    if !st.overrides.is_empty() {
        let keys: Vec<String> = st.overrides.keys().cloned().collect();
        st.touched.extend(keys);
        UPDATE_PENDING.store(true, Ordering::Relaxed);
    }
}

/// Leaving local play: put every DIP back to the driver default *now*, not
/// on the next frame, because the next frame may be canonical frame 0 of an
/// online match or a replay. Returns whether the core had to be touched.
pub fn deactivate(core: &Core) -> bool {
    let touched = {
        let mut st = state();
        if !st.active {
            return false;
        }
        st.active = false;
        !st.touched.is_empty()
    };
    if touched {
        apply_now(core);
        crate::dlog!("retro", "local DIP overrides withdrawn");
    }
    touched
}

/// Push pending DIP answers into the core immediately: FBNeo only re-reads
/// them at the end of a `retro_run`, so run one hidden frame and roll it
/// back. DIPs aren't in the savestate, so they survive the rollback.
pub fn apply_now(core: &Core) {
    UPDATE_PENDING.store(true, Ordering::Relaxed);
    let saved = core.save_state();
    retro::set_av_mode(AvMode::Silent);
    unsafe {
        (core.run)();
    }
    retro::set_av_mode(AvMode::Normal);
    if let Some(s) = saved {
        core.load_state(&s);
    }
    retro::clear_audio_buffer();
}

/// Reset the machine with the current DIPs in place, for the ones a game
/// only reads at power-on.
pub fn reset_machine(core: &Core) {
    apply_now(core);
    core.reset();
}

/// In-game overlay cursor. Rows are the DIPs, then two actions.
#[derive(Default)]
pub struct DipMenu {
    pub cursor: usize,
}

pub const ACTION_ROWS: [&str; 2] = ["RESET MACHINE", "RESTORE DEFAULTS"];

pub enum MenuOutcome {
    Stay,
    Close,
    /// Overrides changed; persist them.
    Changed,
    Reset,
}

impl DipMenu {
    pub fn nav(&mut self, nav: crate::menu_input::MenuNav) -> MenuOutcome {
        use crate::menu_input::MenuNav;
        let entries = entries();
        let rows = entries.len() + ACTION_ROWS.len();
        self.cursor = self.cursor.min(rows - 1);
        let dip = entries.get(self.cursor).map(|(d, _)| d.key.clone());
        match nav {
            MenuNav::Up => self.cursor = (self.cursor + rows - 1) % rows,
            MenuNav::Down => self.cursor = (self.cursor + 1) % rows,
            MenuNav::Left | MenuNav::Right | MenuNav::Accept if dip.is_some() => {
                let delta = if matches!(nav, MenuNav::Left) { -1 } else { 1 };
                cycle(&dip.unwrap(), delta);
                return MenuOutcome::Changed;
            }
            MenuNav::Accept if self.cursor == entries.len() => return MenuOutcome::Reset,
            MenuNav::Accept => {
                clear_overrides();
                return MenuOutcome::Changed;
            }
            MenuNav::Back | MenuNav::ToggleMenu => return MenuOutcome::Close,
            _ => {}
        }
        MenuOutcome::Stay
    }
}
