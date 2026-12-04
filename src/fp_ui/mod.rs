//! The app's menu UI: a controller-only, 1920x1080-logical-canvas screen
//! set recreating `freeplay-frontend/FREEPLAY Arcade.dc.html` in SDL2
//! primitives. This is the only menu UI — the legacy `crate::menu` screens
//! it was originally gated alongside (`Config::new_ui`) are gone; what
//! remains of `crate::menu` is the state machine/action plumbing these
//! screens delegate to (`FpResult::ActivateMainItem` riding `nav_accept`),
//! plus the in-game states (Spectate viewer, TextEdit, Rebinding) whose
//! menu-side rendering this module also provides. See `AppState::FpUi` in
//! `crate::menu` for how the two connect in `main.rs`.

pub mod about;
pub mod bandwidth;
pub mod chrome;
mod claim_username;
mod connection_failed;
mod discord_connect;
pub mod geometry;
mod ghost_select;
pub mod input;
mod lab_menu;
pub mod layout;
mod lobby;
mod lobby_room;
mod main_menu;
mod matchmaking;
mod play_menu;
mod profile;
mod quit;
pub mod rankings;
mod rebind_capture;
mod replay_select;
mod session_ended;
pub mod settings;
mod spectate_connecting;
pub mod text_entry;
pub mod theme;
mod toast;

pub use input::{event_to_fp_nav, FpNav};
pub use layout::Scale;
pub use settings::SettingsFields;

use crate::font::FpFontCache;
use crate::menu::{LobbyPreview, MAIN_SETTINGS_INDEX as LEGACY_SETTINGS_INDEX};
use sdl2::render::Canvas;
use sdl2::video::Window;

/// fp_ui's own Main Menu cursor space — 4 rows (Play/Online/Rankings/
/// Settings), decoupled from `crate::menu::MAIN_ITEMS`'s 9-item legacy
/// ordering. Only used for `FpScreen::Main { cursor }` and "return to Main
/// at row X" transitions; never sent to `main.rs` as an `ActivateMainItem`
/// payload (those still carry *legacy* indices — see `LEGACY_*_INDEX`
/// below).
///
/// The mockup's own 5th row, "Network News", is hidden for now rather than
/// removed outright — it's still fully built (`bandwidth.rs`, reachable via
/// `--test-screen fp:bandwidth`), just unreachable from the live menu, since
/// it's admittedly-fabricated static content (no bulletin backend exists
/// anywhere in this app) that shouldn't sit next to real data-backed rows.
const MAIN_PLAY_INDEX: usize = 0;
const MAIN_ONLINE_INDEX: usize = 1;
const MAIN_RANKINGS_INDEX: usize = 2;
const MAIN_SETTINGS_INDEX: usize = 3;
const MAIN_ITEM_COUNT: usize = 4;
/// Sentinel `cursor` value (one past the last real row) meaning "the YOUR
/// STATS panel is focused" rather than any of the 5 menu rows — reached via
/// `FpNav::Right` from any row, `FpNav::Left` to return. Kept as a sentinel
/// on the existing `cursor: usize` rather than a new `FpScreen::Main` field
/// so every other `FpScreen::Main { cursor: N }` construction site (Quit's
/// restore, the various screens' `Back` targets) keeps working unchanged.
const MAIN_STATS_INDEX: usize = MAIN_ITEM_COUNT;
/// Sentinel `cursor` value meaning "the LAST MATCH card is focused" —
/// reached via `FpNav::Down` from the bottom row (SETTINGS), `Up` to
/// return. One past `MAIN_STATS_INDEX` so the two side-target sentinels
/// never collide.
const MAIN_LAST_MATCH_INDEX: usize = MAIN_ITEM_COUNT + 1;

/// Legacy `crate::menu::MAIN_ITEMS` indices this module delegates real
/// actions to via `FpResult::ActivateMainItem`. Named here (rather than
/// inlined as magic numbers) since fp_ui's own Main Menu no longer mirrors
/// legacy's ordering 1:1 the way it used to.
const LEGACY_ARCADE_INDEX: usize = 1;

/// fp_ui's own PlayMenu cursor space (Arcade/Lab/Replays/Drones).
const PLAY_ARCADE_INDEX: usize = 0;
const PLAY_LAB_INDEX: usize = 1;
const PLAY_REPLAYS_INDEX: usize = 2;
const PLAY_DRONES_INDEX: usize = 3;

/// All fp_ui screens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FpScreen {
    Main {
        cursor: usize,
    },
    /// Quit confirmation, rendered on top of the Main Menu rather than
    /// replacing it. `menu_cursor` is preserved so the dimmed menu behind
    /// the modal (and the screen underneath if Cancel is chosen) still
    /// shows the row the player quit from selected.
    Quit {
        choice: usize,
        menu_cursor: usize,
    },
    /// Play's submenu: Arcade / Lab / Replays / Drones. Arcade boots the ROM
    /// directly (no character-select step — see `play_menu.rs`); Replays
    /// still delegates to its legacy screen (follow-up work). Lab and
    /// Drones now have native *chooser/list* screens (`LabMenu`/
    /// `GhostSelect` below) — the actual in-game Lab trainer overlay and
    /// drone gameplay stay legacy, per explicit user direction: only the
    /// menu system needed updating, not the in-game UI.
    PlayMenu {
        cursor: usize,
    },
    /// Lab's own 2-item chooser (Start Lab / Load Drones) — native
    /// redesign of legacy's `MenuScreen::LabMenu`. See `lab_menu.rs`.
    LabMenu {
        cursor: usize,
    },
    /// Load Drones — native redesign of legacy's `MenuScreen::GhostSelect`.
    /// `entries`/`status` are populated/drained by `main.rs` exactly like
    /// the legacy screen's own fields (`FpResult::OpenGhostSelect` kicks off
    /// the same local-scan + remote-fetch this screen just displays).
    /// `cursor` indexes the *full* `entries` list (unchanged from before) —
    /// `section` (0=Local, 1=Remote) is purely a display/navigation scope on
    /// top of it, matching the mockup's LOCAL/REMOTE tabs, so main.rs's
    /// existing population/lookup code (which already treats `entries` as
    /// one combined local-then-remote list) needed no changes. See
    /// `ghost_select.rs`.
    GhostSelect {
        cursor: usize,
        section: usize,
        entries: Vec<crate::menu::GhostEntry>,
        status: Option<String>,
    },
    /// Replays — native redesign of legacy's `MenuScreen::ReplaySelect`.
    /// Same populate/drain pattern as `GhostSelect` above (see
    /// `FpResult::OpenReplaySelect`/`LoadReplay`/`LoadRemoteReplay`); the
    /// replay *playback* viewer itself stays legacy, only this chooser
    /// list is native. See `replay_select.rs`.
    ReplaySelect {
        cursor: usize,
        entries: Vec<crate::menu::ReplayEntry>,
        status: Option<String>,
    },
    /// Static bulletin board ("the wire") — no backend exists for this
    /// content anywhere in the app; see `bandwidth.rs` module doc.
    Bandwidth,
    /// Community leaderboard. Reads real data the caller already fetches
    /// unconditionally at startup (`main_leaderboard` in `main.rs`) rather
    /// than opening a second fetch pipeline — see `rankings.rs`.
    Rankings,
    /// Native Profile screen (rating card, win/loss/streak stats, recent
    /// match history) — reached from the Main Menu's "YOUR STATS" panel.
    /// Reads the same `ProfileScreenState` the caller already fetches for
    /// that panel (`main.rs`'s `main_profile`), same reasoning as
    /// `Rankings`. Unlike Lab/Replays/Drones/Controls, this does *not*
    /// delegate to the legacy bitmap-font Profile screen — see
    /// `profile.rs`'s module doc for why a native one exists here now.
    Profile,
    /// Static build info + keybindings, reachable from any fp_ui screen via
    /// the Info gesture (Y / Triangle) as well as the Main Menu footer icon.
    About,
    /// `fields` mirrors the relevant `Config` fields directly; every
    /// adjustment writes straight into this copy, and `FpResult::SettingsChanged`
    /// tells the caller to sync it into the real `Config` and persist
    /// (`"changes saved automatically"`, per the mockup's footer).
    /// `sidebar_focus`: true while Up/Down drive the category sidebar
    /// (`cat`) instead of the row cursor (`row`) — L1/R1 (`PrevTab`/
    /// `NextTab`) can still switch categories either way, but without this
    /// there was no way to reach the sidebar with Up/Down at all, which
    /// read as "stuck" since both a category and a row are drawn as
    /// selected at once with nothing showing which one input applies to.
    /// `controls_player`: which player's bindings the Controls category
    /// (cat 0) is showing/rebinding — `FpNav::Left`/`Right` switch it while
    /// that category is active instead of adjusting a value (Controls rows
    /// have none to adjust; the mockup's own `rebindPlayerTabs` are a
    /// mouse-only affordance we don't have, so repurposing the otherwise-
    /// idle Left/Right for this category is the closest controller-native
    /// equivalent).
    /// `test_conn_address`/`test_conn_lines` back the Test Connection
    /// category (`settings::TEST_CONN_CAT_INDEX`) — real hardware-keyboard
    /// text entry into `test_conn_address` (same mechanism
    /// `ClaimUsername`/legacy `TestIp` already use), and `test_conn_lines`
    /// is the exact `render::format_probe_result` output a real
    /// `netplay::probe_connection` call produces, targeting this screen's
    /// field instead of legacy `MenuScreen::TestResult`'s.
    Settings {
        cat: usize,
        row: usize,
        fields: SettingsFields,
        sidebar_focus: bool,
        controls_player: crate::input::Player,
        test_conn_address: String,
        test_conn_lines: Vec<String>,
    },
    /// `tab`: 0=Quick Match, 1=Host/Join, 2=Server Browser, 3=Chat, 4=Watch.
    /// `host_join_focus`: 0=Host column, 1=Join column (tab 1 only).
    /// `lobbies`/`cursor`/`status`: the real public-lobby list (tab 2),
    /// kept in sync by main.rs the same way it syncs
    /// `MenuScreen::OnlineHub`'s fields from `lobby_list_rx`.
    /// `chat`/`presence` (tab 3) and `live_matches` (tab 4) are kept in sync
    /// the same way — see `mod.rs`'s `FpResult::SendLobbyChat`/
    /// `WatchSession`/`ComposeChat` doc comments. `cursor` doubles as the
    /// quick-phrase index on tab 3 and the live-match index on tab 4 (same
    /// per-tab reuse `Settings`' `row` already does across categories).
    /// `challenge_pick`/`incoming` back tab 5 (Players) — see
    /// `FpResult::SendChallenge`/`AcceptChallenge`/`DeclineChallenge`.
    /// `incoming` is populated the same way legacy's `MenuScreen::OnlineHub`
    /// is: polled from anywhere in this screen, not just tab 5, since a
    /// challenge can arrive while the player is on any tab.
    Lobby {
        tab: usize,
        host_join_focus: usize,
        cursor: usize,
        lobbies: Vec<LobbyPreview>,
        status: String,
        chat: Vec<crate::matchmaking::LobbyChatMessage>,
        presence: Vec<crate::matchmaking::LobbyUser>,
        live_matches: Vec<crate::matchmaking::LiveMatch>,
        challenge_pick: Option<usize>,
        incoming: Option<crate::matchmaking::IncomingChallenge>,
        /// `Some(status)` once Quick Match (tab 0) has actually queued —
        /// the same human-readable progress string
        /// `crate::menu::MenuScreen::Matchmaking` carries, updated by the
        /// same background-thread round trip in `main.rs`. Matches the
        /// mockup's own Quick Match tab, which shows its radar/searching
        /// state directly in this tab rather than navigating to a separate
        /// screen (`lobby.rs`'s `draw_quick_match` branches on this being
        /// `None` vs `Some`). `None` shows the pre-search "READY TO SEARCH"
        /// prompt.
        quick_match_status: Option<String>,
    },
    /// Post-match summary shown after a netplay session ends (disconnect,
    /// timeout, or a completed set) — native redesign of legacy's
    /// `MenuScreen::SessionEnded`. `lines`/`replay_path` are populated by
    /// `main.rs` exactly the way it already builds the legacy screen's
    /// fields; `choice` picks between the WATCH REPLAY / RETURN TO MENU
    /// buttons the same way `FpScreen::Quit`'s `choice` does (0 = leftmost
    /// button when both are present).
    SessionEnded {
        lines: Vec<String>,
        replay_path: Option<String>,
        choice: usize,
    },
    /// First-time-online username claim — native redesign of legacy's
    /// `MenuScreen::MatchUsername`. Reached from the Lobby's Quick Match tab
    /// (`FpResult::StartFindMatch`) the first time a player queues before
    /// `Config::player_username_confirmed` is set. `value`/`status`/
    /// `checking` are the exact same fields legacy's screen carries, driven
    /// by the same `matchmaking::check_username_available` round trip in
    /// `main.rs` — see `claim_username.rs`'s module doc.
    ClaimUsername {
        value: String,
        status: String,
        checking: bool,
    },
    /// King-of-the-hill lobby room — native redesign of legacy's
    /// `MenuScreen::Lobby`. Reached from Host/Join's Host or Join actions,
    /// or the Server Browser (`FpResult::CreatePrivateLobby`/`JoinLobby`).
    /// `id`/`view`/`status`/`thumb` are the exact same fields legacy's
    /// screen carries, polled by `main.rs` the same way — see
    /// `lobby_room.rs`'s module doc.
    LobbyRoom {
        id: String,
        view: Option<crate::matchmaking::LobbyView>,
        status: String,
        thumb: Option<(Vec<u8>, u32, u32)>,
    },
    /// Automated matchmaking search — native redesign of legacy's
    /// `MenuScreen::Matchmaking`. Reached from the Lobby's Quick Match tab
    /// (`FpResult::StartFindMatch`) once actually queued, closing the
    /// fidelity gap `lobby.rs`'s module doc used to flag ("actually
    /// queueing hands off to the legacy `MenuScreen::Matchmaking` screen").
    /// `status` is the exact same human-readable progress string the legacy
    /// screen carries, updated by the same background-thread round trip in
    /// `main.rs` — see `matchmaking.rs` (the fp_ui module, not
    /// `crate::matchmaking`) for the radar-sweep animation.
    Matchmaking {
        status: String,
    },
    /// Netplay failure report — native replacement for the legacy
    /// `MenuScreen::TestResult` screen's role when a matchmade session
    /// fails to start. `lines` is the exact same verdict list main.rs
    /// builds for the legacy screen — see `connection_failed.rs`.
    ConnectionFailed {
        lines: Vec<String>,
        /// The server's version gate turned us away: the card becomes an
        /// update prompt whose button opens the download page.
        update_required: bool,
    },
    /// Discord OAuth waiting screen — reached from Settings→Account's
    /// Connect row (`FpResult::ToggleDiscordConnect`). `status` is updated
    /// by the same `matchmaking::Update::Status` round trip the
    /// `Matchmaking` screen uses; cancel/completion handling lives in
    /// main.rs — see `discord_connect.rs`.
    DiscordConnect {
        status: String,
    },
}

/// The Settings category the player last had open, so reopening Settings
/// lands where they were working instead of resetting to CONTROLS every
/// time. Deliberately session-scoped rather than a config field: it is a
/// cursor position, not a preference, and it should not outlive the run.
static LAST_SETTINGS_CAT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn last_settings_cat() -> usize {
    LAST_SETTINGS_CAT
        .load(std::sync::atomic::Ordering::Relaxed)
        .min(settings::CATS.len() - 1)
}

fn remember_settings_cat(cat: usize) {
    LAST_SETTINGS_CAT.store(cat, std::sync::atomic::Ordering::Relaxed);
}

impl FpScreen {
    pub fn main() -> Self {
        FpScreen::Main {
            cursor: MAIN_PLAY_INDEX,
        }
    }

    pub fn settings_from_cfg(cfg: &crate::config::Config) -> Self {
        FpScreen::Settings {
            cat: last_settings_cat(),
            row: 0,
            fields: SettingsFields::from_cfg(cfg),
            sidebar_focus: false,
            controls_player: crate::input::Player::P1,
            test_conn_address: String::new(),
            test_conn_lines: Vec::new(),
        }
    }

    /// Settings opened directly onto the Account category — the landing
    /// target for Discord connect/disconnect round trips, so they return to
    /// the row they started from instead of legacy Settings or the main
    /// menu.
    pub fn settings_account(cfg: &crate::config::Config) -> Self {
        let FpScreen::Settings {
            fields,
            sidebar_focus,
            controls_player,
            test_conn_address,
            test_conn_lines,
            ..
        } = Self::settings_from_cfg(cfg)
        else {
            unreachable!()
        };
        // A deliberate landing target, so it also becomes the remembered
        // category — backing out and returning goes where you just were.
        remember_settings_cat(settings::ACCOUNT_CAT_INDEX);
        FpScreen::Settings {
            cat: settings::ACCOUNT_CAT_INDEX,
            row: 0,
            fields,
            sidebar_focus,
            controls_player,
            test_conn_address,
            test_conn_lines,
        }
    }

    pub fn lobby() -> Self {
        FpScreen::Lobby {
            tab: 0,
            host_join_focus: 0,
            cursor: 0,
            lobbies: Vec::new(),
            status: String::new(),
            chat: Vec::new(),
            presence: Vec::new(),
            live_matches: Vec::new(),
            challenge_pick: None,
            incoming: None,
            quick_match_status: None,
        }
    }
}

/// What a nav event asks the caller (main.rs) to do, beyond mutating the
/// screen in place.
pub enum FpResult {
    Stay,
    /// Confirm on the update-required card: open `matchmaking::RELEASES_URL`.
    OpenUpdatePage,
    /// Confirm on a Main Menu row (any but Online/Settings/Quit, which this
    /// module handles itself). `cursor` is the same index space as
    /// `menu::MAIN_ITEMS` — the caller sets
    /// `state = AppState::Menu(MenuScreen::Main { cursor })` and lets the
    /// existing legacy `nav_accept` dispatch take it from there (ROM-present
    /// checks, screen construction, session/profile/replay side effects),
    /// rather than reimplementing any of that here.
    ActivateMainItem(usize),
    /// Same idea as `ActivateMainItem`, but the caller sets
    /// `state = AppState::Menu(MenuScreen::LabMenu { cursor })` instead —
    /// `nav_accept`'s `LabMenu` arm handles both of its rows (Start Lab /
    /// Load Drones) the same way its `Main` arm handles the top-level menu,
    /// so PlayMenu's "Drones" row can jump straight to `GhostSelect` without
    /// fp_ui needing to reimplement Lab's own 2-item chooser.
    ActivateLabMenuItem(usize),
    /// EXIT GAME confirmed on the Quit overlay. The caller breaks the main
    /// loop exactly like the legacy `NavResult::Quit`.
    ExitGame,
    /// LB/RB on the Main Menu: save this ROM (and its game) as preferred
    /// and restart the client on it (`game::relaunch_with_game`).
    SwitchRom(std::path::PathBuf),
    /// A Settings row changed. The caller reads `FpScreen::Settings`'s
    /// current `fields` out of `state`, copies them into `Config`, applies
    /// any that need a live side effect (fullscreen), and calls
    /// `config::save`.
    SettingsChanged,
    /// Confirm on the Quick Match tab. The caller runs the same
    /// username-confirmed check as legacy's `NavResult::OpenUsernameEntry`
    /// and, once queued, hands off to the legacy `MenuScreen::Matchmaking`
    /// screen — see `lobby.rs`'s module doc for why the search itself isn't
    /// re-implemented in the new visual language for this step.
    StartFindMatch,
    /// Confirm on Host/Join's Host column. Caller does what legacy's
    /// `NavResult::CreateLobby(format, true)` does (a real private lobby,
    /// default format), landing on the real `MenuScreen::Lobby`.
    CreatePrivateLobby,
    /// Confirm on Host/Join's Join column. Caller opens the same legacy
    /// join-code text-entry screen `NavResult::OpenJoinCode` does.
    OpenJoinCode,
    /// Confirm on a Server Browser row. Caller does what legacy's
    /// `NavResult::JoinLobby` does with this id.
    JoinLobby(String),
    /// Confirm while the "LAST MATCH" card is focused (`MAIN_LAST_MATCH_INDEX`).
    /// The caller looks up a local replay file matching the most recent
    /// `HistoryRow` (same opponent, score, and date) and, if one exists,
    /// starts reviewing it the same way picking it from the legacy
    /// `ReplaySelect` screen would; otherwise it's a no-op (no replay to
    /// show — not every server-recorded match has a local `.rep` file, e.g.
    /// if it predates this install or was played on another device).
    WatchLastMatchReplay,
    /// Confirm on a Controls-category row (Settings' new 1st category).
    /// The caller enters the exact same `AppState::Rebinding` capture the
    /// legacy Controls screen uses (`came_from` set to the current
    /// `AppState::FpUi(FpScreen::Settings{..})` so it returns here, not to
    /// legacy, once a button is pressed or the rebind is canceled).
    BeginRebind(crate::input::Action, crate::input::Player),
    /// Confirm on Controls' "CLEAR ALL" row. Caller does what legacy's
    /// `NavResult::ClearAllBindings` does: `Bindings::get_mut(player).clear_all()`
    /// + save.
    ClearAllBindings(crate::input::Player),
    /// Confirm on the Account category's Username or Stats Email row.
    /// Caller opens the same legacy `MenuScreen::TextEdit` capture
    /// `NavResult::EditText` does, with `came_from` set to this Settings
    /// screen so commit/cancel return here — rendered natively via
    /// `text_entry.rs` (the shared on-screen keyboard) since the capture
    /// was opened from fp_ui.
    BeginAccountEdit(crate::menu::EditField),
    /// Open the shared on-screen keyboard over the claim screen, carrying the
    /// name currently in the field. Separate from `BeginAccountEdit` because
    /// commit belongs back on the claim screen, not in config — see
    /// `EditField::ClaimName`.
    EditClaimName(String),
    /// Open the shared on-screen keyboard over Settings -> Test Connection,
    /// carrying the address currently in the field. Commit lands back on
    /// that screen; the probe still runs from Confirm there.
    EditTestConnAddress(String),
    /// Confirm on the Account category's Discord row. Caller mirrors
    /// legacy's `NavResult::ConnectDiscord`, but stays native end to end:
    /// connect waits on `FpScreen::DiscordConnect`, and both directions
    /// land back on this Settings→Account category.
    ToggleDiscordConnect,
    /// Entered the (native) Load Drones screen. Caller does exactly what
    /// legacy's `NavResult::OpenGhostSelect` does — scans `ghosts/` for
    /// local `.ncgh` files and kicks off a `fetch_ghost_list` for community
    /// recordings — targeting `FpScreen::GhostSelect`'s fields instead of
    /// the legacy screen's.
    OpenGhostSelect,
    /// Confirm on a local drone entry. Caller does exactly what legacy's
    /// `NavResult::LoadGhost(path)` does.
    LoadGhost(String),
    /// Confirm on a community drone entry. Caller does exactly what
    /// legacy's `NavResult::DownloadGhost(ghost_id)` does.
    DownloadGhost(String),
    /// Entered the (native) Replays screen. Caller does exactly what
    /// legacy's `NavResult::OpenReplaySelect` does — scans local `.ncrp`
    /// files and kicks off a `fetch_public_replays` for community replays —
    /// targeting `FpScreen::ReplaySelect`'s fields instead of the legacy
    /// screen's.
    OpenReplaySelect,
    /// Confirm on a local replay entry. Caller does exactly what legacy's
    /// `NavResult::LoadReplay(path)` does.
    LoadReplay(String),
    /// Confirm on a community replay entry. Caller does exactly what
    /// legacy's `NavResult::LoadRemoteReplay(url)` does.
    LoadRemoteReplay(String),
    /// Confirm on a Chat quick-phrase chip. Caller does exactly what
    /// legacy's `NavResult::SendLobbyChat(message)` does.
    SendLobbyChat(String),
    /// Confirm on the Chat tab's "compose a message" slot (one past the
    /// last quick phrase). fp_ui has no on-screen keyboard of its own —
    /// the caller opens the shared native text-entry capture
    /// (`MenuScreen::TextEdit` with `EditField::ChatMessage`, rendered by
    /// `text_entry.rs`) with `came_from` set to this Lobby screen, so
    /// commit sends the message and cancel returns here — replacing the
    /// old whole-screen handoff to legacy's OnlineHub just to reach an
    /// on-screen keyboard.
    ComposeChat,
    /// Confirm on a Watch tab live-match row. Caller does exactly what
    /// legacy's `NavResult::WatchSession(session_id)` does — the spectator
    /// *view* itself stays legacy (`MenuScreen::Spectate`), same as replay/
    /// ghost playback; only this list is native.
    WatchSession(String),
    /// Confirm on Session Ended's WATCH REPLAY button. Caller does exactly
    /// what legacy's R/Y shortcut on `MenuScreen::SessionEnded` does
    /// (`prepare_replay_review`/`enter_replay_review` on this explicit
    /// path) — the replay *viewer* itself stays legacy, same as every other
    /// playback screen.
    WatchEndedReplay(String),
    /// Confirm on the Claim Username screen (not checking). Caller does
    /// exactly what legacy's `NavResult::SubmitUsername(value)` does —
    /// sanitizes, kicks off `matchmaking::check_username_available`, and
    /// targets this screen's fields instead of the legacy screen's.
    SubmitUsername(String),
    /// Back on the Claim Username screen. Caller drops any in-flight
    /// `check_username_available` round trip (`username_check_rx` and its
    /// bookkeeping) and returns to the Lobby's Quick Match tab the claim
    /// was triggered from.
    CancelUsernameClaim,
    /// Confirm on the Lobby Room when not in a ready check. Caller does
    /// exactly what legacy's `NavResult::SetLobbyQueue(id, queued)` does —
    /// `queued` is the *current* queued state, toggling it via
    /// `matchmaking::join_lobby(tx, id, queued)`.
    SetLobbyQueue(String, bool),
    /// Confirm on the Lobby Room while a ready check names you as
    /// challenger. Caller does exactly what legacy's
    /// `NavResult::ReadyLobby(id)` does.
    ReadyLobby(String),
    /// Back on the Lobby Room. Caller does exactly what legacy's own
    /// Back handling for `MenuScreen::Lobby` does: `matchmaking::leave_lobby(id)`
    /// (a no-op server-side if `id` is still empty/pending), reset the
    /// lobby poll, and return to the Main Menu.
    LeaveLobby(String),
    /// Confirm on a Players-tab row's format chooser. Caller does exactly
    /// what legacy's `NavResult::SendChallenge(target_id, format)` does —
    /// lands on the shared legacy `MenuScreen::Matchmaking` "connecting"
    /// screen, same as `StartFindMatch`'s already-established handoff.
    SendChallenge(String, crate::menu::ChallengeFormat),
    /// Confirm on the incoming-challenge modal. Caller does exactly what
    /// legacy's `NavResult::AcceptChallenge(id)` does.
    AcceptChallenge(String),
    /// Back on the incoming-challenge modal. Caller does exactly what
    /// legacy's own Back handling for `MenuScreen::OnlineHub`'s incoming
    /// modal does: `matchmaking::decline_challenge(id)`.
    DeclineChallenge(String),
    /// Confirm on the Test Connection category. Caller parses the address
    /// (`menu::parse_ip_port`) and, if valid, runs the exact same
    /// `netplay::probe_connection`/`render::format_probe_result` call
    /// legacy's `NavResult::RunProbe` does, writing the result into this
    /// screen's `test_conn_lines` instead of a separate `MenuScreen::TestResult`.
    RunConnectionProbe(String),
}

pub fn nav(screen: &mut FpScreen, input: FpNav, rom_present: bool) -> FpResult {
    let result = nav_inner(screen, input, rom_present);
    // Recorded here rather than in each arm that moves `cat` — the sidebar,
    // the shoulder buttons, and the Account landing all change it, and one
    // missed site would make the memory silently wrong.
    if let FpScreen::Settings { cat, .. } = screen {
        remember_settings_cat(*cat);
    }
    result
}

fn nav_inner(screen: &mut FpScreen, input: FpNav, rom_present: bool) -> FpResult {
    match screen {
        FpScreen::Main { cursor } => match input {
            FpNav::Up => {
                if *cursor == MAIN_LAST_MATCH_INDEX {
                    *cursor = MAIN_SETTINGS_INDEX;
                } else if *cursor < MAIN_ITEM_COUNT {
                    *cursor = cursor.saturating_sub(1);
                }
                FpResult::Stay
            }
            FpNav::Down => {
                if *cursor < MAIN_ITEM_COUNT {
                    *cursor = if *cursor == MAIN_ITEM_COUNT - 1 {
                        MAIN_LAST_MATCH_INDEX
                    } else {
                        *cursor + 1
                    };
                }
                FpResult::Stay
            }
            // The "YOUR STATS" panel sits to the right of the row list —
            // Right focuses it (Confirm there opens the real Profile
            // screen), Left returns focus to the rows.
            FpNav::Right => {
                *cursor = MAIN_STATS_INDEX;
                FpResult::Stay
            }
            FpNav::Left => {
                if *cursor == MAIN_STATS_INDEX {
                    *cursor = MAIN_PLAY_INDEX;
                }
                FpResult::Stay
            }
            FpNav::Confirm if *cursor == MAIN_STATS_INDEX => {
                *screen = FpScreen::Profile;
                FpResult::Stay
            }
            FpNav::Confirm if *cursor == MAIN_LAST_MATCH_INDEX => {
                if crate::game::current().mk2_tooling {
                    FpResult::WatchLastMatchReplay
                } else {
                    FpResult::Stay
                }
            }
            FpNav::Confirm => match *cursor {
                c if c == MAIN_PLAY_INDEX => {
                    // Nothing under Play works without the ROM (Arcade/Lab/
                    // Replays/Drones all end up calling ensure_core_loaded,
                    // which hard-fails without it) — block entry here
                    // rather than letting the player pick a row that can
                    // only silently fail deeper in, matching the dimmed
                    // row `main_menu::draw_row` shows for the same reason.
                    if rom_present {
                        *screen = FpScreen::PlayMenu { cursor: 0 };
                    }
                    FpResult::Stay
                }
                c if c == MAIN_ONLINE_INDEX => {
                    *screen = FpScreen::lobby();
                    FpResult::Stay
                }
                c if c == MAIN_RANKINGS_INDEX => {
                    *screen = FpScreen::Rankings;
                    FpResult::Stay
                }
                _ => FpResult::ActivateMainItem(LEGACY_SETTINGS_INDEX),
            },
            // Not a menu row in the new mockup (no Quit entry in `menuDefs`
            // — its own keybindings table documents "Quit to desktop: HOLD
            // START" instead, a gesture this app has no hold-duration
            // tracking for yet). Back-from-root is the next best fit: the
            // conventional "press Back at the top level to exit" pattern,
            // and it costs no new input plumbing.
            FpNav::Back => {
                *screen = FpScreen::Quit {
                    choice: 0,
                    menu_cursor: *cursor,
                };
                FpResult::Stay
            }
            FpNav::Info => {
                *screen = FpScreen::About;
                FpResult::Stay
            }
            FpNav::PrevTab | FpNav::NextTab => {
                let step = if input == FpNav::NextTab { 1 } else { -1 };
                match crate::rom::neighbouring_rom(step) {
                    Some(rom) => FpResult::SwitchRom(rom),
                    None => FpResult::Stay,
                }
            }
            _ => FpResult::Stay,
        },
        FpScreen::PlayMenu { cursor } => match input {
            FpNav::Up => {
                *cursor = cursor.saturating_sub(1);
                FpResult::Stay
            }
            FpNav::Down => {
                *cursor = (*cursor + 1).min(PLAY_DRONES_INDEX);
                FpResult::Stay
            }
            // Lab, Replays and Drones run on MK2's RAM map and MK2-only
            // file libraries; on another game the rows show as MK2-only.
            FpNav::Confirm
                if *cursor != PLAY_ARCADE_INDEX && !crate::game::current().mk2_tooling =>
            {
                FpResult::Stay
            }
            FpNav::Confirm => match *cursor {
                c if c == PLAY_ARCADE_INDEX => FpResult::ActivateMainItem(LEGACY_ARCADE_INDEX),
                c if c == PLAY_LAB_INDEX => {
                    *screen = FpScreen::LabMenu { cursor: 0 };
                    FpResult::Stay
                }
                c if c == PLAY_REPLAYS_INDEX => {
                    *screen = FpScreen::ReplaySelect {
                        cursor: 0,
                        entries: Vec::new(),
                        status: None,
                    };
                    FpResult::OpenReplaySelect
                }
                _ => {
                    // Drones — jumps straight to the drone list, same shortcut
                    // legacy's own Play submenu gives this row (skipping the
                    // Lab chooser, since there's nothing to choose here).
                    *screen = FpScreen::GhostSelect {
                        cursor: 0,
                        section: 0,
                        entries: Vec::new(),
                        status: None,
                    };
                    FpResult::OpenGhostSelect
                }
            },
            FpNav::Back => {
                *screen = FpScreen::Main {
                    cursor: MAIN_PLAY_INDEX,
                };
                FpResult::Stay
            }
            FpNav::Info => {
                *screen = FpScreen::About;
                FpResult::Stay
            }
            _ => FpResult::Stay,
        },
        FpScreen::LabMenu { cursor } => match input {
            FpNav::Up => {
                *cursor = cursor.saturating_sub(1);
                FpResult::Stay
            }
            FpNav::Down => {
                *cursor = (*cursor + 1).min(lab_menu::ITEMS.len() - 1);
                FpResult::Stay
            }
            FpNav::Confirm if *cursor == 0 => FpResult::ActivateLabMenuItem(0), // Start Lab
            FpNav::Confirm => {
                // Load Drones — same OpenGhostSelect side effect the Play
                // submenu's Drones row triggers directly.
                *screen = FpScreen::GhostSelect {
                    cursor: 0,
                    section: 0,
                    entries: Vec::new(),
                    status: None,
                };
                FpResult::OpenGhostSelect
            }
            FpNav::Back => {
                *screen = FpScreen::PlayMenu {
                    cursor: PLAY_LAB_INDEX,
                };
                FpResult::Stay
            }
            _ => FpResult::Stay,
        },
        FpScreen::GhostSelect {
            cursor,
            section,
            entries,
            ..
        } => match input {
            FpNav::Up => {
                let idxs = ghost_section_indices(entries, *section);
                if let Some(pos) = idxs.iter().position(|i| i == cursor) {
                    if pos > 0 {
                        *cursor = idxs[pos - 1];
                    }
                } else if let Some(&first) = idxs.first() {
                    *cursor = first;
                }
                FpResult::Stay
            }
            FpNav::Down => {
                let idxs = ghost_section_indices(entries, *section);
                if let Some(pos) = idxs.iter().position(|i| i == cursor) {
                    if pos + 1 < idxs.len() {
                        *cursor = idxs[pos + 1];
                    }
                } else if let Some(&first) = idxs.first() {
                    *cursor = first;
                }
                FpResult::Stay
            }
            // LOCAL/REMOTE section tabs — matches the mockup's
            // `droneSectionTabs`. `cursor` jumps to that section's first
            // entry (or stays put if it's already empty) rather than
            // leaving it pointed at an index outside the visible list.
            FpNav::PrevTab | FpNav::NextTab => {
                *section = 1 - *section;
                let idxs = ghost_section_indices(entries, *section);
                if let Some(&first) = idxs.first() {
                    *cursor = first;
                }
                FpResult::Stay
            }
            // Guard against acting on `cursor` before it's been scoped into
            // this section — see `FpScreen::GhostSelect`'s doc comment and
            // `ghost_select.rs`'s matching guard on the same mismatch (fresh
            // entry into the screen, or an async population landing between
            // frames, can leave `cursor` pointing at the *other* section's
            // entry while `section` hasn't caught up yet).
            FpNav::Confirm if ghost_section_indices(entries, *section).contains(cursor) => {
                match entries.get(*cursor) {
                    Some(crate::menu::GhostEntry::Local { path, .. }) => {
                        FpResult::LoadGhost(path.clone())
                    }
                    Some(crate::menu::GhostEntry::Remote(meta)) => {
                        FpResult::DownloadGhost(meta.ghost_id.clone())
                    }
                    None => FpResult::Stay,
                }
            }
            FpNav::Back => {
                *screen = FpScreen::LabMenu { cursor: 1 };
                FpResult::Stay
            }
            _ => FpResult::Stay,
        },
        FpScreen::ReplaySelect {
            cursor, entries, ..
        } => match input {
            FpNav::Up => {
                *cursor = cursor.saturating_sub(1);
                FpResult::Stay
            }
            FpNav::Down => {
                *cursor = (*cursor + 1).min(entries.len().saturating_sub(1));
                FpResult::Stay
            }
            FpNav::Confirm => match entries.get(*cursor) {
                Some(entry) => match &entry.remote_url {
                    Some(url) => FpResult::LoadRemoteReplay(url.clone()),
                    None => FpResult::LoadReplay(entry.path.clone()),
                },
                None => FpResult::Stay,
            },
            FpNav::Back => {
                *screen = FpScreen::PlayMenu {
                    cursor: PLAY_REPLAYS_INDEX,
                };
                FpResult::Stay
            }
            _ => FpResult::Stay,
        },
        FpScreen::Bandwidth => match input {
            // Not reachable from the live Main Menu right now (see
            // `MAIN_ITEM_COUNT`'s doc comment) — only via `--test-screen
            // fp:bandwidth` — so there's no "row it came from" to return
            // to; Back just goes to the top of the menu.
            FpNav::Back => {
                *screen = FpScreen::main();
                FpResult::Stay
            }
            FpNav::Info => {
                *screen = FpScreen::About;
                FpResult::Stay
            }
            _ => FpResult::Stay,
        },
        FpScreen::Rankings => match input {
            FpNav::Back => {
                *screen = FpScreen::Main {
                    cursor: MAIN_RANKINGS_INDEX,
                };
                FpResult::Stay
            }
            FpNav::Info => {
                *screen = FpScreen::About;
                FpResult::Stay
            }
            _ => FpResult::Stay,
        },
        FpScreen::About => match input {
            FpNav::Back => {
                *screen = FpScreen::main();
                FpResult::Stay
            }
            _ => FpResult::Stay,
        },
        FpScreen::Profile => match input {
            // Profile is where a player looks for their own identity, so it
            // is where renaming belongs. The only other route is four levels
            // deep in Settings -> Account, and this screen had no action of
            // its own before.
            FpNav::Confirm => FpResult::BeginAccountEdit(crate::menu::EditField::Username),
            FpNav::Back => {
                *screen = FpScreen::Main {
                    cursor: MAIN_STATS_INDEX,
                };
                FpResult::Stay
            }
            FpNav::Info => {
                *screen = FpScreen::About;
                FpResult::Stay
            }
            _ => FpResult::Stay,
        },
        FpScreen::Quit {
            choice,
            menu_cursor,
        } => match input {
            FpNav::Left | FpNav::Right => {
                *choice = 1 - *choice;
                FpResult::Stay
            }
            FpNav::Confirm => {
                if *choice == 1 {
                    FpResult::ExitGame
                } else {
                    *screen = FpScreen::Main {
                        cursor: *menu_cursor,
                    };
                    FpResult::Stay
                }
            }
            FpNav::Back => {
                *screen = FpScreen::Main {
                    cursor: *menu_cursor,
                };
                FpResult::Stay
            }
            _ => FpResult::Stay,
        },
        FpScreen::Settings {
            cat,
            row,
            fields,
            sidebar_focus,
            controls_player,
            test_conn_address,
            ..
        } => match input {
            FpNav::Up => {
                if *sidebar_focus {
                    *cat = cat.saturating_sub(1);
                } else if *row == 0 {
                    // Nothing above the top row — hand Up/Down over to the
                    // sidebar rather than doing nothing, so a controller
                    // without working shoulder buttons can still reach the
                    // other categories.
                    *sidebar_focus = true;
                } else {
                    *row -= 1;
                }
                FpResult::Stay
            }
            FpNav::Down => {
                if *sidebar_focus {
                    *cat = (*cat + 1).min(settings::CATS.len() - 1);
                } else {
                    *row = (*row + 1).min(settings::rows_in_cat(*cat) - 1);
                }
                FpResult::Stay
            }
            FpNav::Confirm if *sidebar_focus => {
                *sidebar_focus = false;
                *row = 0;
                FpResult::Stay
            }
            FpNav::Confirm if *cat == settings::CONTROLS_CAT_INDEX => {
                if *row < crate::input::actions().len() {
                    FpResult::BeginRebind(crate::input::actions()[*row], *controls_player)
                } else {
                    FpResult::ClearAllBindings(*controls_player)
                }
            }
            FpNav::Confirm if *cat == settings::ACCOUNT_CAT_INDEX => match *row {
                0 => FpResult::BeginAccountEdit(crate::menu::EditField::Username),
                1 => FpResult::BeginAccountEdit(crate::menu::EditField::StatsEmail),
                _ => FpResult::ToggleDiscordConnect,
            },
            // Test Connection has no row list to select into — Confirm
            // always runs a probe against whatever's currently typed into
            // `test_conn_address` (real hardware-keyboard entry, same
            // mechanism `ClaimUsername` uses — see that screen's doc
            // comment for why there's no separate native OSK to delegate
            // to).
            FpNav::Confirm if *cat == settings::TEST_CONN_CAT_INDEX => {
                FpResult::RunConnectionProbe(test_conn_address.clone())
            }
            // Same Select-opens-the-keyboard binding as the claim screen and
            // the Chat tab. This was the last text field a pad could not
            // reach.
            FpNav::Info if !*sidebar_focus && *cat == settings::TEST_CONN_CAT_INDEX => {
                FpResult::EditTestConnAddress(test_conn_address.clone())
            }
            FpNav::PrevTab => {
                *cat = (*cat + settings::CATS.len() - 1) % settings::CATS.len();
                *row = 0;
                FpResult::Stay
            }
            FpNav::NextTab => {
                *cat = (*cat + 1) % settings::CATS.len();
                *row = 0;
                FpResult::Stay
            }
            // Controls rows have nothing to adjust with Left/Right (no
            // toggle/cycle/slider value) — repurposed to switch which
            // player's bindings are shown/rebound instead (see
            // `FpScreen::Settings::controls_player`'s doc comment).
            FpNav::Left | FpNav::Right
                if !*sidebar_focus && *cat == settings::CONTROLS_CAT_INDEX =>
            {
                *controls_player = controls_player.other();
                FpResult::Stay
            }
            // Test Connection has nothing to cycle with Left/Right either —
            // its only input is the real-keyboard address field.
            FpNav::Left | FpNav::Right
                if !*sidebar_focus && *cat == settings::TEST_CONN_CAT_INDEX =>
            {
                FpResult::Stay
            }
            FpNav::Left if !*sidebar_focus => {
                fields.adjust(*cat, *row, -1);
                FpResult::SettingsChanged
            }
            FpNav::Right if !*sidebar_focus => {
                fields.adjust(*cat, *row, 1);
                FpResult::SettingsChanged
            }
            // Back drills up one level at a time: from a category's content,
            // it hands focus to the sidebar (same place Up-at-top-row and
            // L1/R1 already land you) rather than leaving Settings outright;
            // only a second Back — now with the sidebar already focused —
            // exits to the Main Menu.
            FpNav::Back if !*sidebar_focus => {
                *sidebar_focus = true;
                FpResult::Stay
            }
            FpNav::Back => {
                *screen = FpScreen::Main {
                    cursor: MAIN_SETTINGS_INDEX,
                };
                FpResult::Stay
            }
            _ => FpResult::Stay,
        },
        FpScreen::Lobby {
            tab,
            host_join_focus,
            cursor,
            lobbies,
            presence,
            live_matches,
            challenge_pick,
            incoming,
            ..
        } => {
            // An incoming challenge prompt takes priority over everything
            // else on this screen, same as legacy's `MenuScreen::OnlineHub` —
            // it can arrive while any tab is showing, and only Confirm/Back
            // respond to it while it's up.
            if incoming.is_some() {
                return match input {
                    FpNav::Confirm => {
                        FpResult::AcceptChallenge(incoming.take().unwrap().challenge_id)
                    }
                    FpNav::Back => {
                        FpResult::DeclineChallenge(incoming.take().unwrap().challenge_id)
                    }
                    _ => FpResult::Stay,
                };
            }
            match input {
                FpNav::PrevTab => {
                    *tab = (*tab + lobby::TABS.len() - 1) % lobby::TABS.len();
                    *cursor = 0;
                    *challenge_pick = None;
                    FpResult::Stay
                }
                FpNav::NextTab => {
                    *tab = (*tab + 1) % lobby::TABS.len();
                    *cursor = 0;
                    *challenge_pick = None;
                    FpResult::Stay
                }
                FpNav::Up if *tab == 2 => {
                    *cursor = cursor.saturating_sub(1);
                    FpResult::Stay
                }
                FpNav::Down if *tab == 2 => {
                    *cursor = (*cursor + 1).min(lobbies.len().saturating_sub(1));
                    FpResult::Stay
                }
                // Chat: cursor walks the quick-phrase row, plus one sentinel
                // slot past the last phrase for "compose a message" (the
                // native text-entry capture — see `FpResult::ComposeChat`).
                FpNav::Up if *tab == 3 => {
                    *cursor = cursor.saturating_sub(1);
                    FpResult::Stay
                }
                FpNav::Down if *tab == 3 => {
                    *cursor = (*cursor + 1).min(crate::menu::QUICK_PHRASES.len());
                    FpResult::Stay
                }
                FpNav::Up if *tab == 4 => {
                    *cursor = cursor.saturating_sub(1);
                    FpResult::Stay
                }
                FpNav::Down if *tab == 4 => {
                    *cursor = (*cursor + 1).min(live_matches.len().saturating_sub(1));
                    FpResult::Stay
                }
                // Players: Up/Down walks the format-chooser pick while it's
                // open, otherwise the player-row cursor — same reuse of
                // Up/Down legacy's own `OnlineTab::Players` arm does.
                FpNav::Up if *tab == 5 => {
                    if let Some(f) = challenge_pick {
                        *f = f.saturating_sub(1);
                    } else {
                        *cursor = cursor.saturating_sub(1);
                    }
                    FpResult::Stay
                }
                FpNav::Down if *tab == 5 => {
                    if let Some(f) = challenge_pick {
                        *f = (*f + 1).min(crate::menu::ChallengeFormat::ALL.len() - 1);
                    } else {
                        *cursor = (*cursor + 1).min(presence.len().saturating_sub(1));
                    }
                    FpResult::Stay
                }
                FpNav::Left | FpNav::Right if *tab == 1 => {
                    *host_join_focus = 1 - *host_join_focus;
                    FpResult::Stay
                }
                FpNav::Confirm => match *tab {
                    0 => FpResult::StartFindMatch,
                    1 if *host_join_focus == 0 => FpResult::CreatePrivateLobby,
                    1 => FpResult::OpenJoinCode,
                    2 => match lobbies.get(*cursor) {
                        Some(l) => FpResult::JoinLobby(l.id.clone()),
                        None => FpResult::Stay,
                    },
                    3 if *cursor < crate::menu::QUICK_PHRASES.len() => {
                        FpResult::SendLobbyChat(crate::menu::quick_phrase(*cursor).to_string())
                    }
                    3 => FpResult::ComposeChat,
                    4 => match live_matches.get(*cursor) {
                        Some(m) => FpResult::WatchSession(m.session_id.clone()),
                        None => FpResult::Stay,
                    },
                    _ => {
                        if presence.is_empty() {
                            return FpResult::Stay;
                        }
                        match challenge_pick {
                            None => {
                                // Open the format chooser at the same default
                                // (Ranked FT5) legacy's own Players tab does.
                                *challenge_pick =
                                    Some(crate::menu::ChallengeFormat::RankedFt5.index());
                                FpResult::Stay
                            }
                            Some(fmt_idx) => {
                                let fmt = crate::menu::ChallengeFormat::at_index(*fmt_idx);
                                let target = presence.get(*cursor).map(|u| u.player_id.clone());
                                *challenge_pick = None;
                                match target {
                                    Some(id) => FpResult::SendChallenge(id, fmt),
                                    None => FpResult::Stay,
                                }
                            }
                        }
                    }
                },
                // Back closes the format chooser first, same priority as
                // legacy's `nav_back` for `MenuScreen::OnlineHub`.
                FpNav::Back if challenge_pick.is_some() => {
                    *challenge_pick = None;
                    FpResult::Stay
                }
                FpNav::Back => {
                    *screen = FpScreen::Main {
                        cursor: MAIN_ONLINE_INDEX,
                    };
                    FpResult::Stay
                }
                _ => FpResult::Stay,
            }
        }
        FpScreen::SessionEnded {
            replay_path,
            choice,
            ..
        } => match input {
            FpNav::Left | FpNav::Right if replay_path.is_some() => {
                *choice = 1 - *choice;
                FpResult::Stay
            }
            FpNav::Confirm => {
                let watching = replay_path.is_some() && *choice == 0;
                if watching {
                    FpResult::WatchEndedReplay(replay_path.clone().unwrap_or_default())
                } else {
                    *screen = FpScreen::main();
                    FpResult::Stay
                }
            }
            FpNav::Back => {
                *screen = FpScreen::main();
                FpResult::Stay
            }
            _ => FpResult::Stay,
        },
        FpScreen::ClaimUsername {
            value,
            status,
            checking,
        } => match input {
            FpNav::Confirm if !*checking => FpResult::SubmitUsername(value.clone()),
            // Triangle rolls a fresh Wu-style name into the field — the
            // "regenerate" affordance the generator's `variant` seed was
            // built for but that lost its caller when the legacy menus
            // were deleted. Purely in-screen: nothing is claimed until
            // the player confirms.
            FpNav::Action if !*checking => {
                *value = crate::wuname::reroll_username();
                *status = "New callsign rolled - Enter to claim it".into();
                FpResult::Stay
            }
            // Select opens the on-screen keyboard, matching the Chat tab's
            // own "SELECT TO OPEN KEYBOARD" compose row. Without it this
            // screen is hardware-keyboard-only, and it is the screen every
            // fresh install lands on — so a pad-only player had no way to
            // set a name at all.
            FpNav::Info if !*checking => FpResult::EditClaimName(value.clone()),
            // Back abandons the claim and returns to the Lobby's Quick
            // Match tab it was triggered from (matching legacy
            // `MatchUsername`, whose `nav_back` arm exits to the main
            // menu). Allowed even mid-check — a hung availability check is
            // exactly when a player most wants out — so the caller must
            // also drop the in-flight check, which is why this is an
            // `FpResult` rather than an in-place screen swap.
            FpNav::Back => FpResult::CancelUsernameClaim,
            _ => FpResult::Stay,
        },
        FpScreen::LobbyRoom { id, view, .. } => match input {
            FpNav::Confirm => match view {
                Some(v)
                    if v.ready_check
                        .as_ref()
                        .is_some_and(|rc| rc.you_are_challenger) =>
                {
                    FpResult::ReadyLobby(id.clone())
                }
                Some(v) => {
                    FpResult::SetLobbyQueue(id.clone(), v.your_queued || v.your_position.is_some())
                }
                None => FpResult::Stay,
            },
            FpNav::Back => FpResult::LeaveLobby(id.clone()),
            _ => FpResult::Stay,
        },
        // No Back/cancel handling here — same as legacy's own `MenuScreen::Matchmaking`
        // (no `MenuNav` arm either): cancellation is a raw `is_cancel(&event)` check in
        // main.rs's event loop (`is_matchmaking_screen` guard), which intercepts the
        // event before it ever reaches this dispatch. `DiscordConnect` cancels through
        // the same guard.
        FpScreen::Matchmaking { .. } | FpScreen::DiscordConnect { .. } => FpResult::Stay,
        FpScreen::ConnectionFailed {
            update_required, ..
        } => match input {
            FpNav::Confirm if *update_required => {
                *screen = FpScreen::main();
                FpResult::OpenUpdatePage
            }
            FpNav::Confirm | FpNav::Back => {
                *screen = FpScreen::main();
                FpResult::Stay
            }
            _ => FpResult::Stay,
        },
    }
}

/// Indices into `entries` belonging to section 0 (Local) or 1 (Remote) —
/// see `FpScreen::GhostSelect`'s doc comment for why this scopes navigation
/// rather than splitting `entries` itself into two lists.
fn ghost_section_indices(entries: &[crate::menu::GhostEntry], section: usize) -> Vec<usize> {
    entries
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            matches!(
                (section, e),
                (0, crate::menu::GhostEntry::Local { .. })
                    | (1, crate::menu::GhostEntry::Remote(_))
            )
        })
        .map(|(i, _)| i)
        .collect()
}

/// Draw the current fp_ui screen. Caller has already set
/// `canvas.set_logical_size(0, 0)` (raw window pixels) — fp_ui owns all its
/// own logical->window scaling via `Scale`, rather than relying on SDL's
/// logical-size stretch (which would blur re-rasterized text).
#[allow(clippy::too_many_arguments)]
pub fn draw(
    screen: &FpScreen,
    canvas: &mut Canvas<Window>,
    fonts: &mut FpFontCache,
    win_w: i32,
    win_h: i32,
    username: &str,
    leaderboard: &crate::menu::LeaderboardState,
    profile: &crate::menu::ProfileScreenState,
    bindings: &crate::input::Bindings,
    stats_email: &str,
    discord_connected: bool,
    rom_present: bool,
) -> Result<(), String> {
    let scale = Scale::compute(win_w, win_h);
    fonts.begin_frame(scale.s);
    canvas.set_draw_color(theme::BG);
    canvas.clear();

    match screen {
        FpScreen::Main { cursor } => main_menu::draw(
            canvas,
            fonts,
            &scale,
            *cursor,
            username,
            profile,
            rom_present,
        )?,
        FpScreen::Quit {
            choice,
            menu_cursor,
        } => {
            main_menu::draw(
                canvas,
                fonts,
                &scale,
                *menu_cursor,
                username,
                profile,
                rom_present,
            )?;
            quit::draw(canvas, fonts, &scale, *choice)?;
        }
        FpScreen::PlayMenu { cursor } => play_menu::draw(canvas, fonts, &scale, *cursor, username)?,
        FpScreen::LabMenu { cursor } => lab_menu::draw(canvas, fonts, &scale, *cursor, username)?,
        FpScreen::GhostSelect {
            cursor,
            section,
            entries,
            status,
        } => ghost_select::draw(
            canvas,
            fonts,
            &scale,
            *cursor,
            *section,
            entries,
            status.as_deref(),
            username,
        )?,
        FpScreen::ReplaySelect {
            cursor,
            entries,
            status,
        } => replay_select::draw(
            canvas,
            fonts,
            &scale,
            *cursor,
            entries,
            status.as_deref(),
            username,
        )?,
        FpScreen::Bandwidth => bandwidth::draw(canvas, fonts, &scale, username)?,
        FpScreen::Rankings => rankings::draw(canvas, fonts, &scale, username, leaderboard)?,
        FpScreen::Profile => profile::draw(canvas, fonts, &scale, username, profile)?,
        FpScreen::About => about::draw(canvas, fonts, &scale, username)?,
        FpScreen::Settings {
            cat,
            row,
            fields,
            sidebar_focus,
            controls_player,
            test_conn_address,
            test_conn_lines,
        } => settings::draw(
            canvas,
            fonts,
            &scale,
            fields,
            *cat,
            *row,
            *sidebar_focus,
            *controls_player,
            bindings,
            username,
            stats_email,
            discord_connected,
            test_conn_address,
            test_conn_lines,
        )?,
        FpScreen::Lobby {
            tab,
            host_join_focus,
            cursor,
            lobbies,
            status,
            chat,
            presence,
            live_matches,
            challenge_pick,
            incoming,
            quick_match_status,
        } => lobby::draw(
            canvas,
            fonts,
            &scale,
            *tab,
            *host_join_focus,
            *cursor,
            lobbies,
            status,
            chat,
            presence,
            live_matches,
            *challenge_pick,
            incoming.as_ref(),
            quick_match_status.as_deref(),
            username,
        )?,
        FpScreen::SessionEnded {
            lines,
            replay_path,
            choice,
        } => session_ended::draw(
            canvas,
            fonts,
            &scale,
            lines,
            replay_path.as_deref(),
            *choice,
            username,
        )?,
        FpScreen::ClaimUsername {
            value,
            status,
            checking,
        } => claim_username::draw(canvas, fonts, &scale, value, status, *checking)?,
        FpScreen::LobbyRoom {
            view,
            status,
            thumb,
            ..
        } => lobby_room::draw(
            canvas,
            fonts,
            &scale,
            view.as_ref(),
            status,
            thumb.as_ref(),
            username,
        )?,
        FpScreen::Matchmaking { status } => {
            matchmaking::draw(canvas, fonts, &scale, status, username)?
        }
        FpScreen::ConnectionFailed {
            lines,
            update_required,
        } => connection_failed::draw(canvas, fonts, &scale, lines, *update_required, username)?,
        FpScreen::DiscordConnect { status } => {
            discord_connect::draw(canvas, fonts, &scale, status, username)?
        }
    }

    Ok(())
}

/// Overlay/companion frames for states that live *outside* `FpScreen` —
/// legacy state machines (`MenuScreen::TextEdit`, `AppState::Rebinding`,
/// `MenuScreen::Spectate`) whose rendering swaps to the new visual language
/// when they were entered from fp_ui. Each is called by main.rs's draw
/// dispatch after (or instead of) the legacy `menu::draw` — see the
/// individual modules for what stays legacy.
#[allow(clippy::too_many_arguments)]
pub fn draw_text_entry_modal(
    canvas: &mut Canvas<Window>,
    fonts: &mut FpFontCache,
    win_w: i32,
    win_h: i32,
    title: &str,
    label: &str,
    value: &str,
    field: &crate::menu::EditField,
    cursor: (usize, usize),
    shift: bool,
) -> Result<(), String> {
    let scale = Scale::compute(win_w, win_h);
    text_entry::draw_modal(
        canvas, fonts, &scale, title, label, value, field, cursor, shift,
    )
}

pub fn draw_rebind_capture_modal(
    canvas: &mut Canvas<Window>,
    fonts: &mut FpFontCache,
    win_w: i32,
    win_h: i32,
    action: crate::input::Action,
    player: crate::input::Player,
) -> Result<(), String> {
    let scale = Scale::compute(win_w, win_h);
    rebind_capture::draw_modal(canvas, fonts, &scale, action, player)
}

/// Toast notification in the new visual language, drawn on top of an
/// already-rendered fp_ui frame (so no clear, and the font cache's
/// `begin_frame` has already run for this scale this frame).
pub fn draw_toast_overlay(
    canvas: &mut Canvas<Window>,
    fonts: &mut FpFontCache,
    win_w: i32,
    win_h: i32,
    message: &str,
    remaining_ms: u128,
) -> Result<(), String> {
    let scale = Scale::compute(win_w, win_h);
    toast::draw(canvas, fonts, &scale, message, remaining_ms)
}

pub fn draw_spectate_connecting(
    canvas: &mut Canvas<Window>,
    fonts: &mut FpFontCache,
    win_w: i32,
    win_h: i32,
    status: &crate::menu::SpectateStatus,
    username: &str,
) -> Result<(), String> {
    let scale = Scale::compute(win_w, win_h);
    fonts.begin_frame(scale.s);
    canvas.set_draw_color(theme::BG);
    canvas.clear();
    spectate_connecting::draw(canvas, fonts, &scale, status, username)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::EditField;

    fn claim(value: &str, checking: bool) -> FpScreen {
        FpScreen::ClaimUsername {
            value: value.into(),
            status: String::new(),
            checking,
        }
    }

    /// The claim screen is where every fresh install lands, and it took
    /// hardware-keyboard input only. Select has to reach the shared OSK or a
    /// pad-only player cannot set a name at all.
    #[test]
    fn select_opens_the_keyboard_on_the_claim_screen() {
        let mut screen = claim("Drunken_Ninja", false);
        match nav(&mut screen, FpNav::Info, true) {
            FpResult::EditClaimName(v) => assert_eq!(v, "Drunken_Ninja"),
            _ => panic!("Select must return EditClaimName"),
        }
    }

    /// Mid-check the field is frozen, so offering the keyboard would let the
    /// player edit a name whose availability answer is already in flight.
    #[test]
    fn the_keyboard_is_not_offered_while_a_check_is_in_flight() {
        let mut screen = claim("Drunken_Ninja", true);
        assert!(matches!(
            nav(&mut screen, FpNav::Info, true),
            FpResult::Stay
        ));
    }

    /// Select taking over must not have displaced the two bindings that
    /// screen already had.
    #[test]
    fn claim_screen_keeps_its_existing_bindings() {
        let mut screen = claim("Drunken_Ninja", false);
        assert!(matches!(
            nav(&mut screen, FpNav::Confirm, true),
            FpResult::SubmitUsername(_)
        ));

        let mut screen = claim("Drunken_Ninja", false);
        assert!(matches!(
            nav(&mut screen, FpNav::Action, true),
            FpResult::Stay
        ));
        match screen {
            FpScreen::ClaimUsername { value, .. } => {
                assert_ne!(value, "Drunken_Ninja", "Triangle should roll a new name")
            }
            _ => panic!("Triangle should stay on the claim screen"),
        }
    }

    /// Renaming from Profile is the whole point of the shortcut — the other
    /// route is four levels deep in Settings -> Account.
    #[test]
    fn profile_confirm_opens_the_name_editor() {
        let mut screen = FpScreen::Profile;
        assert!(matches!(
            nav(&mut screen, FpNav::Confirm, true),
            FpResult::BeginAccountEdit(EditField::Username)
        ));
        assert!(
            matches!(screen, FpScreen::Profile),
            "Confirm must not navigate away — the editor opens over this screen"
        );
    }

    fn settings_test_conn(address: &str) -> FpScreen {
        let mut screen = FpScreen::settings_account(&crate::config::Config::default());
        if let FpScreen::Settings {
            cat,
            sidebar_focus,
            test_conn_address,
            ..
        } = &mut screen
        {
            *cat = settings::TEST_CONN_CAT_INDEX;
            *sidebar_focus = false;
            *test_conn_address = address.into();
        }
        screen
    }

    /// Reopening Settings should land where the player was working. The
    /// memory is written in `nav`'s wrapper rather than per-arm, so this
    /// also guards against a future arm moving `cat` without recording it.
    #[test]
    fn settings_reopens_on_the_last_category_used() {
        let cfg = crate::config::Config::default();
        let mut screen = FpScreen::settings_from_cfg(&cfg);

        // Walk the sidebar off the default category.
        nav(&mut screen, FpNav::NextTab, true);
        nav(&mut screen, FpNav::NextTab, true);
        let landed = match screen {
            FpScreen::Settings { cat, .. } => cat,
            _ => panic!("should still be on Settings"),
        };
        assert_ne!(landed, 0, "NextTab should have moved off CONTROLS");

        // Leaving and coming back returns to it, not to CONTROLS.
        match FpScreen::settings_from_cfg(&cfg) {
            FpScreen::Settings { cat, .. } => assert_eq!(cat, landed),
            _ => panic!("expected Settings"),
        }
    }

    /// A remembered index outliving a shorter category list would panic the
    /// draw path on `CATS[cat]`.
    #[test]
    fn a_remembered_category_is_clamped_to_the_list() {
        remember_settings_cat(usize::MAX);
        assert!(last_settings_cat() < settings::CATS.len());
        remember_settings_cat(0);
    }

    /// The last text field a pad could not reach.
    #[test]
    fn select_opens_the_keyboard_on_the_test_connection_field() {
        let mut screen = settings_test_conn("192.168.1.5:7000");
        match nav(&mut screen, FpNav::Info, true) {
            FpResult::EditTestConnAddress(v) => assert_eq!(v, "192.168.1.5:7000"),
            _ => panic!("Select must return EditTestConnAddress"),
        }
    }

    /// Confirm still probes rather than opening the keyboard.
    #[test]
    fn test_connection_confirm_still_runs_the_probe() {
        let mut screen = settings_test_conn("10.0.0.2:7001");
        assert!(matches!(
            nav(&mut screen, FpNav::Confirm, true),
            FpResult::RunConnectionProbe(_)
        ));
    }

    /// An address is digits, a dot and a colon; the alphabet is noise. If
    /// this regresses to the alpha grid the field becomes 26 dead keys.
    #[test]
    fn the_address_field_gets_a_number_pad() {
        use crate::menu::EditField;
        let pad = text_entry::layout_for(&EditField::TestConnAddress);
        let alpha = text_entry::layout_for(&EditField::Username);
        assert!(pad.max_cols() < alpha.max_cols(), "pad should be narrower");

        let keys: Vec<char> = (0..pad.char_rows())
            .flat_map(|r| (0..pad.cols_in_row(r)).map(move |c| (r, c)))
            .map(|(r, c)| pad.char_at(r, c, true))
            .collect();
        for needed in ['0', '9', '.', ':'] {
            assert!(keys.contains(&needed), "pad is missing {needed}: {keys:?}");
        }
        assert!(
            !keys.iter().any(|c| c.is_ascii_alphabetic()),
            "pad should carry no letters: {keys:?}"
        );
        // Nothing to shift, so no Shift key is offered.
        assert!(!pad.shifts());
    }

    /// A pad-only player could previously type names in capitals alone,
    /// while a keyboard player got mixed case.
    #[test]
    fn shift_reaches_lower_case_on_the_alpha_grid() {
        use crate::menu::EditField;
        let alpha = text_entry::layout_for(&EditField::Username);
        assert_eq!(alpha.char_at(0, 0, true), 'A');
        assert_eq!(alpha.char_at(0, 0, false), 'a');
        assert!(alpha.shifts());
    }

    /// Chat is the only free-text field, so it is the only one that needs
    /// sentence punctuation.
    #[test]
    fn chat_can_reach_punctuation() {
        use crate::menu::EditField;
        let chat = text_entry::layout_for(&EditField::ChatMessage);
        let keys: Vec<char> = (0..chat.char_rows())
            .flat_map(|r| (0..chat.cols_in_row(r)).map(move |c| (r, c)))
            .map(|(r, c)| chat.char_at(r, c, true))
            .collect();
        for needed in ['?', '!', ',', '.', '\''] {
            assert!(keys.contains(&needed), "chat is missing {needed}");
        }
    }

    /// Adding an action to a screen that previously had none must not have
    /// broken the way out of it.
    #[test]
    fn profile_back_still_returns_to_the_main_menu() {
        let mut screen = FpScreen::Profile;
        assert!(matches!(
            nav(&mut screen, FpNav::Back, true),
            FpResult::Stay
        ));
        assert!(matches!(screen, FpScreen::Main { .. }));
    }
}
