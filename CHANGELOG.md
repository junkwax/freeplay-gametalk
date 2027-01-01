# Changelog

## 0.12.0 - 2027-01-01

**0.12.0 does not match 0.11.x players.** The emulator core changed, so
both sides need this version, and the same ROM.

### Added

- **Mortal Kombat II rev 4.1's extra art.** Rev 4.1 on the T-unit board adds
  a fourth bank of image chips (`ug18`, `uj18`, `ug23`, `uj23`). The bundled
  emulator core now loads them from `mk2.zip`, so the game shows the art
  stored there, such as the Warrior Shrine, instead of its stand-ins. There
  is nothing to turn on. ROMs without those chips run as before.

## 0.11.1 - 2026-12-04

**0.11.1 does not match 0.11.0 players.** Update both sides. From now on
the matchmaking server turns away clients older than the latest release
and points them to the download page.

### Added

- **Update prompt.** If the matchmaking server says this build is out of
  date, the client shows an "Update required" card instead of a connection
  failure, with a button that opens the download page.
- **Why you aren't being matched.** While searching, the radar now says
  when someone is waiting but can't be paired with you: a different ROM
  (your ROM's hash is shown so you can compare), a different Freeplay
  version, or a different emulator core. Both players need the same ROM.

### Fixed

- Two players with identical installs could queue side by side and never
  be paired if one had played a local game first and the other went
  straight to Online. The emulator core's version is now read up front.

## 0.11.0 - 2026-12-01

**0.11.0 does not match 0.10.x players.** Matchmaking now identifies a ROM
by the chips inside the zip rather than the zip file itself (see below), so
the key every MK2 player sends has changed. Update both sides. Ghosts
uploaded by 0.10.x are filed under the old key and won't show in 0.11.0's
list.

### Added

- **MK2 rev 4.0 as FBNeo's `mk2rev4.zip`.** FBNeo now lists the rev 4.0
  release as its own set, `mk2rev4`, "Mortal Kombat II (rev 4.0)". Put it in
  `roms\` as `mk2rev4.zip` and it boots. It is picked ahead of `mk2.zip`, so
  a stock rev L3.1 `mk2.zip` next to it no longer wins, and the LB/RB
  switcher offers both. Before this, the client always booted `mk2.zip`, and
  the bundled core didn't know the `mk2rev4` set at all.
- **Local-play DIP switches.** Ctrl+D in a local game opens the cabinet's
  operator settings (blood, difficulty, attract sound...). Choices are kept
  per ROM and never apply online.
- **Screenshots.** Ctrl+S or Print Screen saves the game screen to
  `screenshots\`.

### Changed

- The ROM hash used for matchmaking, netplay checks and ghosts is taken from
  each chip's socket, CRC and size, not from the zip's bytes. The same chips
  zipped differently (FBNeo's `mk2rev4.zip` with `mk2rev4.uj12` names, or the
  same set as `mk2.zip` with `l3.1_...uj12` names, or a recompressed copy)
  now hash alike and pair online. Both rev 4.0 zips boot to the same state.
- The "FBNeo rejected the romset" error no longer says the client needs rev
  L3.1.

## 0.10.2 - 2026-11-02

**0.10.2 does not match 0.10.0 players.** The emulator core changed how it
loads the Wolf-unit MK2 set, and two cores that load it differently fall out
of sync, so matchmaking only pairs 0.10.2 with 0.10.2. Update both sides.
There is no 0.10.1 release.

### Fixed

- MK2 on the Wolf unit (`umk3.zip`) now loads its extra image ROM chips
  (u102-u109, u114-u117). The core skipped them, so that part of image ROM
  read as empty and the game ran with missing data. Its extra sound chips
  (u6-u9) were already loaded. A retail UMK3 set, which has no such chips,
  still loads.

## 0.10.0 - 2026-10-15

**0.10.0 does not match 0.9.x players.** The netcode library moved from GGRS
0.10 to 0.13, whose network format is different, so matchmaking only pairs
0.10.0 with 0.10.0. Update both sides.

### Fixed

- Online matches no longer end with "desync detected" when nothing desynced.
  GGRS 0.10 could send a frame's sync checksum in the same step that queued a
  rollback through that frame, so the checksum came from the mispredicted
  state. The other side then reported a desync and the match was torn down.
  It got likelier the higher the ping, and a lot of the uploaded desync
  incidents were probably this. GGRS 0.11 fixed it upstream.
- A session can no longer get stuck on "synchronizing" forever when the first
  sync packets are lost (GGRS 0.12 gave sync retries their own timer).
- The emulator core never loads saved NVRAM/CMOS from disk any more, so a
  player's cabinet settings can never leak into an online match's start state.

### Changed

- Lower netplay and audio latency:
  - Time-sync waits are spent one frame at a time, and only while your input
    is idle, instead of as frozen ticks that could land mid-combo.
  - Input delay is picked per match from the ping measured right after
    connecting. AUTO is the new default; relay and direct-IP play keep the
    manual value, and a delay you picked by hand is kept.
  - Audio latency is down from about 360 ms to about 75 ms at the default
    buffer setting.
  - The process runs at high priority on Windows.
- Online run-ahead (one extra predicted frame on screen) is on by default.
- Rollback can now look up to 15 frames ahead (was 8), so a lag spike keeps
  the game moving instead of freezing it.
- The network overlay (F11) shows the send queue instead of KB/s.

### Added

- Both sides check that they start a match from the same machine state, and
  the session log says whether they did.
- `freeplay --net-probe`: a two-player netplay test on one machine. Two
  hidden copies of the app play each other over a simulated connection
  (`--latency`, `--jitter`, `--loss`) and every confirmed frame is compared.
  It prints PASS or FAIL.
- Groundwork for more games: NBA Jam and NBA Hangtime ROMs in `roms/` can be
  picked with LB/RB on the new UI's main menu (the new UI is still off by
  default). Each game keeps its own matchmaking pool and ratings.

## 0.9.1 - 2026-10-10

No core or gameplay changes: 0.9.1 matches 0.9.0, 0.8.9 and 0.8.8 players.

### Fixed

- The macOS and Linux downloads now include the FBNeo core. Since the core
  was renamed `fbneo_mk2_libretro`, both packaging scripts had looked for the
  old name, found nothing, and shipped without it, so the game could never
  start there. A missing core now fails the release build instead of warning.
- Editing your username (or stats email) from Settings or Profile works. The
  Cross/Enter press that opened the on-screen keyboard was handled a second
  time as Confirm, which saved the unchanged value and closed the keyboard in
  the same frame. That save also cleared the cached sign-in and marked the
  name unconfirmed. Chat compose had the same problem.

### Added

- Three GPU CRT filters under Settings > Video > Video Filter:
  - **CRT LOTTES GL**: an arcade monitor with a shadow mask. Light is blended
    linearly and scanlines widen on bright rows. Closest to an MK2 cabinet.
  - **CRT SLOT GL**: the same model with a slot mask.
  - **CRT HYLLIAN GL**: a sharp, flat PVM-style tube, and about 5x lighter
    than Lottes on the GPU. Use it on weaker laptops.
- **Keep running with lid closed** (Settings > Video, off by default), for
  playing a laptop docked to a monitor. On Windows it sets the plugged-in lid
  action to "Do nothing" while Freeplay is open and restores it on exit, or
  on the next launch after a crash. Battery behavior is never changed. On
  Linux it holds a logind lid inhibitor. Macs already do this in clamshell
  mode.

### Changed

- The client is now licensed MIT OR Apache-2.0. FBNeo, the bundled fonts, and
  `mk2.ttf` keep their own terms (see `LICENSE`).

## 0.9.0 - 2026-10-09

This release bundles a rebuilt FBNeo core that adds the Midway Wolf unit
(the MK3/UMK3 board). Its FBNeo commit is unchanged (the compat tag is still
`cf53523`), and MK2 on the T-unit plays exactly as before, so 0.9.0 still
matches 0.8.8 and 0.8.9 players on `mk2.zip`.

### Added

- MK2 built for the Wolf unit runs in the client, with every Lab feature.
  mk2-main's `makewolf.py` packages it as `umk3.zip`. Drop that in `roms\` or
  launch with `--rom <path>\umk3.zip`; if both zips are present, `mk2.zip`
  is used. The main menu adds `· WOLF UNIT` to the build label. Wolf and
  T-unit players are never paired, because matchmaking keys on the ROM.
- `--rom <zip>` boots a specific ROM zip instead of searching for one.
- `--sync-probe` checks that the loaded set can roll back. It plays a
  scripted fight, reloads a mid-fight savestate twice, requires identical
  RAM, and prints a boot hash that must match on every run.

### Fixed

- A rebuilt ROM set whose chips no longer match FBNeo's checksums is now
  matched by file name instead of being rejected
  (`tools/fbneo-patches/0003-match-content-romset-by-name.patch`).

### Wolf-unit core details

`tools/fbneo-patches/0002-wunit-mk2-on-wolf.patch` recognises MK2 by the
address manifest in its program ROM; real UMK3 is untouched. For MK2 it:

- turns off the UMK3-only Scorpion voice patch and palette hack
- loads the sound board's spare sockets u6-u9, which hold about 380 of MK2's
  own audio streams
- reads the three DIP switches UMK3 does not declare as on, as MAME does, so
  back-block and low blows stay enabled
- seeds the security PIC, whose random bytes otherwise differ per boot and
  would desync two peers from frame 0
- applies the same byte-wide VRAM fix 0.8.9 made for the T-unit, so box
  overlays draw cleanly

## 0.8.9 - 2026-10-06

This release bundles a rebuilt FBNeo core. Its FBNeo commit is unchanged
(the compat tag is still `cf53523`), so players on 0.8.9 can still match
players on 0.8.8.

### Fixed

- Hit, hurt, and strike boxes no longer show a dark 1px line with red/purple
  flecks beside each edge. FBNeo's TMS34010 core wrote every 8-bit pixel as a
  read-modify-write of the whole 16-bit word, and T-Unit VRAM re-stamps both
  pixels' palette selectors on a word write. That redrew the neighbouring
  pixel in the box's palette. The bundled core now writes only the addressed
  byte (`tools/fbneo-patches/0001-tunit-byte-vram-writes.patch`, applied by
  all three `tools/build-fbneo-*` scripts). VRAM is not game state, so a
  patched peer stays in sync with an unpatched one.
- Lab, the trainer, and the online free-play flag stopped working whenever the
  ROM was rebuilt: they used a RAM address table compiled into the client,
  which was valid for exactly one `mk2.zip`. ROMs from mk2-main now carry
  their own address manifest (`fp_addr_manifest`), and the client reads it
  from whatever `mk2.zip` is loaded. Older ROMs without a manifest fall back
  to the compiled table and warn, as before, if that table doesn't match the
  zip.
- Audio delivery is paced. The SDL queue is now held near a 320 ms target by
  small resampling adjustments instead of being fed as-is, which in earlier
  builds could run dry and click. `FREEPLAY_AUDIO_DRC=0` restores the old
  path for A/B testing.

### Added

- F2 in Lab cycles the box overlay: HIT+HURT → HIT+HURT+BODY → ALL → OFF.
  The HUD shows the current mode.
- The main menu shows the loaded ROM's build under the MK2 caption, for
  example `REVISION 4.0 PLAYTEST BUILD (A71B5*)`, so two players can see at
  a glance whether they have the same ROM. A ROM without a manifest shows no
  line.
- `--audio-probe [frames]` writes the core's raw audio to `audio_probe.wav`.
  Use it to tell a dirty source from a delivery problem.

### Changed

- The MK2 ROM is a coin-operated board again; free play is no longer built
  into it. Freeplay sets the ROM's `f_netplay` flag when an online match
  starts and clears it when the match ends, so **online is free play**, while
  local Lab and Arcade behave like a real cabinet: credits, `INSERT COIN` on
  the attract title, and a working TEST switch.
- Lab's auto-start feeds the coin slot before pressing Start. Offline, the
  ROM refuses Start at zero credits, so the old Start-only pulse would have
  sat at the attract screen forever.
- `set_netplay_flag` refuses to write when the address table is known not to
  fit the loaded ROM. On the wrong build, that address is some other
  variable.
- Release CI now keys its cached FBNeo core on the patch set as well as the
  pin. Without that, a patch-only change would have shipped the cached,
  unpatched core.

### Note for anyone rebuilding the ROM

A ROM with a manifest needs nothing copied into the client. Rebuild it, then
copy the zip. The exported table (`src/mk2_addrs.rs`) only needs
regenerating when a new symbol is added to the exporter's `SYMBOL_ADDRS`.
That table's `COMPILED` values and `SOURCE_ROM_FNV` matter only for ROMs
without a manifest.

## 0.8.8 - 2026-08-12

### Fixed

- The first-time "claim your callsign" screen took hardware-keyboard input
  only, so a player on a controller could not set a name at all — on the one
  screen every fresh install lands on. Select now opens the same on-screen
  keyboard the Chat tab uses. Its footer advertises the binding, and Cross is
  labelled "Claim" rather than the generic "Select".
- Settings → Test Connection's address field was reachable the same way, and
  now takes Select too.
- The selected Controls row hid its own binding: the "CROSS TO REBIND" prompt
  replaced the value instead of sitting beside it, so the one row you were
  about to change was the one row whose current binding you could not see.
- Pressing "New Name" could hand back the name already on screen, which reads
  as a dead button. The re-roll drew a fresh seed each time but never checked
  the resulting *name*, and the name space is small enough for two seeds to
  collide roughly once in every `adjectives × nouns` presses.

### Added

- The on-screen keyboard has a shift key, so a controller can type mixed case.
  It was uppercase-only, which meant a pad player's name could never match the
  form a keyboard player (or the name generator) produces.
- The keyboard's layout now follows the field. An address gets a number pad
  instead of 26 dead letters; chat gets a punctuation row, so a message can
  carry a question mark or an apostrophe.
- Settings reopens on the category you last had open instead of resetting to
  Controls each time.
- Change your name from the Profile screen with Cross. Renaming previously
  lived four levels deep in Settings → Account, and Profile — the screen
  players actually look at for their identity — had no action of its own.
- Matchmaking's pairing key now covers what netplay input bits *mean*, not
  just the ROM and core build. The packet's bit order and each action's
  libretro slot are protocol: peers that disagree don't error, they read each
  other's High Punch as Low Kick. Nothing can disagree yet — the action list
  is one compiled-in constant — but it stops being one as soon as a game
  profile supplies it. The fingerprint is omitted while it matches the set
  every release so far shipped, so this build pairs with v0.8.7 exactly as
  before; only a genuinely different action set gets its own pool.
- A ROM that predates the address table now says so instead of leaving Lab's
  RAM tools reading the wrong memory. The exporter records the ROM's hash into
  the table and the client compares it against the zip it loaded, logging at
  boot and showing a message on entering Lab. Advisory — nothing is disabled.
  `--addr-probe` reports the pairing and dumps what the table reads.
- Lab frame trace: a per-frame CSV written alongside the ghost recording on
  the same hotkey, with decoded inputs next to each fighter's action id,
  health, position, and the gap between them. A move's real frame data reads
  straight off it — action id on startup, opponent health drop on the active
  frame, id cleared on recovery — which is data MK2 has never had published,
  since it is normally eyeballed off video. Requires the regenerated
  `mk2_addrs` table it ships with, so **a release carrying this wants the
  matching `mk2.zip`** — the address table and the ROM build are a pair.
  Players on an older ROM are now told rather than left guessing (see above),
  but telling them is not the same as shipping them the ROM.

### Changed

- The generated starting name draws from a much larger pool: the canonical
  45 adjectives and 40 nouns, plus a block mined from Wu-Tang affiliate and
  Killa Beez stage names split into their modifier and agent halves. 79 x 90
  = 7,110 names, up from 1,760. Collisions are a birthday problem, so this
  moves the more-likely-than-not point from ~49 players to ~99 rather than
  eliminating it; the server's username check remains what settles
  uniqueness.
- `Tha` and `Mad` are two adjectives again, matching the upstream list they
  were taken from. Merged as `Tha_Mad` they were the only two-word adjective
  and so the only source of three-part names.

## 0.8.7 - 2026-08-10

### Fixed

- A controller already plugged in when the app launched claimed **both**
  player slots: SDL announces a device present at startup through both the
  initial enumeration and a queued `ControllerDeviceAdded` event, and each
  was assigned its own slot. A second pad connected afterwards was then
  turned away with "Both pad slots full", so local two-player only worked if
  neither pad was connected before launch.
- Pads SDL has no mapping for — most notably the DualShock 3 on Windows,
  whose various third-party drivers present GUIDs the built-in database
  doesn't cover — were skipped entirely at startup rather than mapped. Since
  the whole app (bindings, rebind capture, menu navigation) speaks only in
  SDL `GameController` events, such a pad was invisible even to Settings ->
  Controls, so it could not be rebound into working. Unrecognized devices
  now get a mapping synthesized from their own reported capabilities, using
  the DualShock 3 HID button order when the device reports itself as one and
  a positional layout otherwise. A `gamecontrollerdb.txt` dropped next to
  the binary (or in `assets/`) overrides both.
- SDL's HIDAPI PS3 driver is now enabled explicitly; it is compiled in but
  defaults to off on Windows.
- Windows release packages shipped the packager's own `config.toml` with
  only the webhook URL scrubbed, so every download arrived carrying one
  person's identity: the same display name — flagged as confirmed, so the
  app never offered to choose another — the same stats email, and the same
  `guest_device_id`, which is supposed to be unique per install and anchors
  a player's guest stats profile server-side. `package.ps1` now strips those
  keys, and existing installs carrying the shipped values clear them on next
  launch and generate a real identity. That recognition is done by SHA-256
  digest rather than by storing the values, so the binary itself carries
  nobody's email address or device id.
- The generated starting name is now drawn from OS entropy. It was derived by
  running a formatted timestamp through a mixer built for hashing a name the
  player typed, which reached every name but over-represented the most common
  one by 3.1x where a uniform draw peaks at ~1.5x. Now measured at 1.44x.

### Added

- `--pad-probe` lists every attached joystick with its GUID, control counts,
  and SDL mapping (or the mapping that would be synthesized for it) — enough
  to tell "SDL never saw the pad" apart from "SDL saw it and put the buttons
  somewhere unexpected".

## 0.8.6 - 2026-07-15

### Changed

- The overhead scoreboard now scales smoothly with window size instead of
  staying at a fixed pixel size (tiny in fullscreen) or jumping in whole
  doubling steps: the overlay font renders at exact fractional point sizes,
  and the plate art, gaps, and spacing follow the same factor. The default
  window renders exactly as before; 1080p fullscreen lands at ~1.4×.
- Lab now starts with both players joined from the first frame — P1 and P2
  Start pulse together during attract — instead of the dummy trickling in
  partway through the select screen.
- A one-shot toast announces the Lab select handoff ("Your controls now
  move P2 — pick the dummy's fighter") the moment P1 locks in.
- The punish trainer teaches its workflow: turning it on without a recorded
  dummy loop explains the Ctrl+F5 record step (the trainer only arms when a
  loop wraps), and saving a loop while it's on confirms the window is armed.

### Fixed

- Three Lab dummy modes were mis-wired against MK2's mechanics: REV MASH
  and THROW TECH pressed Low Punch while holding Block, which MK2 ignores —
  the dummy just blocked forever. Both now release block for clean press
  frames and guard in between. JUMP IN hardcoded "up-left" and jumped away
  from you after a side switch; it now reads both fighters' positions and
  always jumps toward P1.

## 0.8.5 - 2026-07-13

### Fixed

- Replay takeover was laggy to the point of unplayable: the viewer's
  scrub controls stayed active during takeover, so every movement input
  also triggered a timeline seek that re-simulates the recording from
  the start (seconds-long stalls when deep into a set), jumping changed
  playback speed, and attack buttons dropped bookmarks and clip points.
  While a takeover is active, your inputs now go only to the fighter.
- Takeover no longer arms with under 3 seconds of recording left — it
  would freeze straight into the retry screen mid-countdown. A toast
  explains instead.
- Finished sets no longer appear twice in Replays. The auto-uploaded
  copy of your own recording coming back from the public index is now
  recognized and collapses onto its local row (which also picks up the
  score/winner from the index).

### Added

- Replay viewer visibility toggles: **H** hides the whole review panel,
  **E** hides the event sidebar and timeline markers. Purely visual —
  every control (seeks, pause, speed, bookmarks, clips, takeover) keeps
  working while hidden, and the choice sticks for the session.

## 0.8.4 - 2026-07-13

### Changed

- **ROM compatibility**: the RAM address table was regenerated for the
  current mk2-main ROM build (linked 2026-07-13) — the previous table
  dated back to v0.7.7, which is why every Lab tool (hitboxes, infinite
  health, freeze timer, punish trainer) had gone dead and the training
  dummy mashed punch through character select. This build requires the
  matching mk2.zip. Drones (`.ncgh`) and replays (`.ncrp`) recorded on
  older ROM builds no longer load: their anchor savestates only prime
  against the build that captured them, and the shared drone/replay
  catalogues are filtered by ROM hash, so the remote lists start empty
  until matches are played on the new build.
- Lab now hands you the dummy's character select: the dummy auto-joins
  during select but presses nothing that picks, and the moment you lock
  in P1 your controls steer P2's cursor (any attack button confirms). A
  release guard keeps the button that confirmed P1 from insta-picking.
  A second controller on P2 keeps working throughout.
- The Claim Username screen re-rolls a fresh generated callsign on
  Triangle (Tab on keyboard); nothing is claimed until Enter.
- Replays shorter than one minute (join failures, abandoned sessions)
  no longer appear in any replay list. The files are kept on disk.
- The Lab menu's shortcut panel and the About screen's in-lab key list
  now match the real F2–F12 bindings (both claimed F7 was the punish
  trainer — it's F10 — and misdescribed F4/F5/F6/F8/F9).

### Fixed

- Watching a public replay no longer leaves a second, score-less "—"
  row for the same match: the downloaded copy now gets the same score
  summary sidecar netplay recordings write, and the public index merge
  recognizes already-downloaded replays instead of listing them twice.
- Loading an incompatible drone now reports "recorded on a different
  ROM/core build" on the drone screen instead of silently bouncing back
  to the Lab menu with a console-only message.

## 0.8.3 - 2026-07-13

### Changed

- The new angular/red UI is now the one and only menu UI. The `new_ui`
  config flag is gone (a leftover line in config.toml is harmless), and
  the legacy menu screens — main menu, online hub, settings, controls,
  profile, replay/drone browsers, and friends — have been removed
  (~7,600 lines). In-game views (Lab trainer overlay, drone gameplay,
  replay/spectate playback) are unchanged by design.
- Completed the native screen set from the updated design mockup: an
  on-screen keyboard for controller text entry (username, email, lobby
  chat, join codes), a rebind-capture modal, a "connecting to live
  match" spectate screen, a netplay Connection Failed report card, and
  a Discord OAuth waiting card.
- Toast notifications over menu screens now match the new visual
  language; slightly smaller header wordmark.

### Fixed

- Packaged builds failed to launch on Windows: the fp_ui fonts and logo
  were never bundled, and the app aborted on its first frame. All three
  platform packages now ship `assets/fonts/` (with OFL licenses) and the
  wordmark, and the app fails loudly at startup with a clear message if
  they are missing.
- The username-claim screen can now back out to the Lobby.
- The matchmaking radar animation no longer freezes (f32 timestamp
  precision loss).

## 0.8.1 - 2026-07-07

### Fixed

- Windows packaging: bundle `libwinpthread-1.dll` alongside the trimmed
  `fbneo_mk2_libretro.dll` core. The MinGW/MSYS2-built core dynamically
  depends on it; without it next to `freeplay.exe`, the core silently
  failed to load and Arcade mode crashed on launch with no visible error.
- Release CI: FBNeo build cache keys no longer float on FBNeo's `master`
  branch — release builds now correctly track the pinned commit baked
  into `tools/build-fbneo-*`, and cache paths point at the trimmed
  `fbneo_mk2_libretro.*` artifact instead of the old full-driver name.
- Removed a dead `load_ok` field from `retro::Core`.

### Added

- Settings menu: "Runahead (offline)" and "Runahead (online,
  experimental)" toggles, bound to the runahead speculation added in
  the 0.8.0 core overhaul.

## 0.7.30 - 2026-06-20

### Fixed

- Online matches now always start from a clean, identical state on both
  clients. Previously a `retro_reset` left a prior Lab or Arcade session
  bleeding into the netplay match — the game "picked up from there," the two
  peers started from different leftover state (desyncing), and the match never
  reached a clean fight (so the player-name bar above the life bars never
  showed). The client now captures a pristine boot savestate at startup and
  reloads it for every online match.
- Shift+D (Doctor) works again. It previously shelled out with broken nested
  quoting (and freeplay has no console to print to). It now writes a diagnostics
  report and opens it in your default text viewer.

## 0.7.29 - 2026-06-20

### Changed

- King-of-the-hill lobbies now correctly show as FT1 everywhere (create
  buttons, the lobby browser, and the lobby screen) instead of FT3/FT5/FT10.
  KOH is always first-to-one (winner stays); the format chooser only picks
  ranked vs unranked for a lobby. (Player-to-player challenges still use
  FT3/FT5/FT10.)

## 0.7.28 - 2026-06-20

### Diagnostics

- Netplay log now records the score-bar inputs (work-RAM size, game state,
  health, match score) the first time fighters spawn in an online match, to
  pin down why the score bar isn't drawing for some matches.

## 0.7.27 - 2026-06-19

### Fixed

- Netplay desync checksum is now computed over the game's work RAM, not the
  full emulator savestate. A 2-PC capture showed the recurring "desync detected
  at frame 30" was a false positive: only ~0.1% of the savestate differed
  between perfectly-synced peers, all of it in non-gameplay state (the sound
  CPU RAM, audio chips, and host clock) — none in gameplay RAM. Hashing only the
  work RAM removes those false desyncs that were ending matches almost as soon
  as they started. (Falls back to the old whole-savestate hash if work RAM
  isn't available.)
- The in-match name bar showed "P1"/"P2" for guest players instead of their
  name. It now uses the claimed guest name when you're not signed in with
  Discord.

### Diagnostics

- The netplay log now lists every wall-clock-like savestate slot, not just the
  one masked, to make any remaining false-desync source easy to spot.

## 0.7.26 - 2026-06-19

### Added

- Replay takeover. While reviewing a replay, press **1** to take over P1 or
  **2** to take over P2 from the current moment. The game reloads that exact
  frame, counts down 3-2-1, then hands you that fighter for ~20 seconds while
  the opponent replays its recorded inputs — so you can practice a situation,
  try a different response, and retry. **R** reloads the moment to try again;
  **ESC** returns to the replay. (Controller: B back, Start/A retry.)

## 0.7.25 - 2026-06-19

### Added

- King-of-the-hill lobbies now show a live thumbnail of the current match. The
  two active players stream a small screenshot every ~25s; everyone in the
  lobby sees it in the "Now Playing" panel (updating every ~15s). It's a
  periodic screenshot, not a video feed — a few KB at a time.

## 0.7.24 - 2026-06-19

### Fixed

- The Profile screen was effectively blank before your first match. It now
  shows a proper empty profile — your claimed name, "Unranked 0 - 0", and a
  note that your rating, record, and recent games appear after your first
  online match — instead of a bare error line.

## 0.7.23 - 2026-06-19

### Fixed

- The Lab on-screen control overlay said "F8 LOAD GHOST / F9 SAVE GHOST /
  F12 VS GHOST". Renamed to DRONE to match the rest of the Lab UI (the menu,
  hints, and toasts all already say "drone").

## 0.7.22 - 2026-06-19

### Fixed

- Replays, ghosts, and shared drones failed to download with a "gzip header"
  error. The stats service serves these binary files with chunked transfer
  encoding, which the client wasn't decoding — it fed the chunk framing
  straight into the gzip decoder. The downloader now de-chunks first.

### Changed

- King-of-the-hill lobby matches are now FT1 (first to one game). The winner of
  a single game stays and the queue rotates every game, instead of playing a
  best-of set before rotating.

## 0.7.21 - 2026-06-19

### Changed

- Name claiming is now a real reservation. When you claim a name it's
  atomically reserved to you in a global registry (case-insensitive), so two
  new players can no longer end up with the same name. Re-claiming your own
  name just re-affirms it, and changing your name frees the old one.

### Fixed

- Crash and disconnect reports now upload even when you're not signed in.
  Incidents are attributed to your Discord account when available and otherwise
  to a stable per-install id, so problems get captured without depending on
  players being logged in or shipping logs.

## 0.7.20 - 2026-06-18

### Added

- First-run name claim. The auto-generated Wu-style name is your identity, but
  the first time you go online you now get a "Choose your name" screen to keep
  or change it — and it's checked for availability before it's claimed. After
  you claim a name once, going online never re-prompts.

### Changed

- The home-screen "FREEPLAY" wordmark is larger and left-aligned.

### Fixed

- Online features (username availability, leaderboards, profiles) now work out
  of the box without a hand-written `.env`: config falls back to the bundled
  `.env.public`, per key, so `FREEPLAY_STATS_URL`/`FREEPLAY_SIGNALING_URL` are
  always resolved. Previously a missing `.env` left the stats service
  unconfigured and the name check couldn't run.

## 0.7.19 - 2026-06-18

### Added

- King-of-the-hill lobbies now play matches automatically. When it's your turn
  the client connects to the paired opponent and starts netplay; when the set
  ends you return to the lobby (winner stays, loser re-queues) instead of the
  normal end-of-session screen.
- Ready check before each lobby match. The next two players pair up visually
  and the challenger gets a 10-second countdown to confirm — press ENTER to
  ready up. If they don't confirm in time they drop to spectating and the next
  player in the queue is pulled up. The champion (the player staying on) is
  auto-ready.

### Fixed

- Lobby queue rotation no longer happens mid-set: the winner-stays hand-off now
  waits for the whole best-of-N set to finish rather than rotating after the
  first game.

## 0.7.18 - 2026-06-18

### Added

- Private king-of-the-hill lobbies. The Lobbies tab now offers "Create Public
  Lobby", "Create Private Lobby", and "Join by Invite Code". A private lobby is
  hidden from the public browser and shows a short invite code; share the code
  and others join with "Join by Invite Code".

## 0.7.17 - 2026-06-18

### Added

- King-of-the-hill lobbies: the Lobbies tab now creates and joins persistent
  lobbies with a play queue. The lobby screen shows the current match, the
  "up next" queue with your position, and your queue/spectate status; you can
  toggle between queuing and spectating, and leaving destroys the lobby when
  it's empty. (The automatic winner-stays match hand-off is the next step.)

## 0.7.16 - 2026-06-18

### Added

- The lobby presence list and Players section now show each player's ranking
  next to their name (e.g. `reptilefan (1403)`) when the server has a rating.

## 0.7.15 - 2026-06-18

### Changed

- Reduced the Online hub font size and title scale for a more readable, less
  oversized layout, and left-aligned the hub title.
- The chat on-screen keyboard now only appears when navigating with a
  controller; keyboard users just type. The chat input bar is clearly
  highlighted (accent border + caret) when focused.

### Added

- Added a quick common-phrase strip above the chat input (GG / GGS / WP /
  one more? / rematch? / nice / lag?) — click to drop it into your message.
- Added a `--test-screen` debug flag (e.g. `--test-screen online:chat`,
  `controls`, `main`; plus `--test-osk`) that jumps straight into a screen with
  sample data for layout testing.

## 0.7.14 - 2026-06-17

### Added

- Added direct player challenges to the Online hub. A new "Players" section
  lists everyone in the lobby; select a player and pick a format
  (Unranked VS / FT3 / FT5 / FT10) to send a challenge. You can also right-click
  a name in chat or the players list to open the format chooser, then left-click
  a format to send.
- Incoming challenges raise an accept/decline prompt (Enter accepts, Esc
  declines).

## 0.7.13 - 2026-06-17

### Added

- Added an on-screen keyboard on the Online → Chat section so controller players
  can type without a physical keyboard: the d-pad moves the key cursor, A
  presses a key, and a SEND key posts the message. Physical keyboard and Enter
  still work.

### Changed

- Finding or creating an online match no longer re-prompts for a name — it uses
  the name you already chat with (set in Settings, or an autogenerated default).

### Fixed

- Local builds and `package.ps1` now report the released version (derived from
  the git tag) instead of the committed Cargo.toml version.

## 0.7.12 - 2026-06-17

### Changed

- Redesigned the Online hub into a left nav rail (Play / Chat / Lobbies / Watch)
  with a content pane and a clear rail-vs-content focus model. Up/Down switch
  section on the rail and move within content; Right/Enter dive in; Left/Esc
  step back out. Footer hints follow the current focus.
- General lobby chat now shows colored sender names, scrollback, and an
  "Online (N)" presence list, and chat typing works on the Chat section.

### Added

- Lobbies tab browses live public rooms and joins the selected one. "Create
  Lobby" now hosts a public room with the chosen Play format and waits for a
  challenger to join from their lobby browser.

### Fixed

- The ROM-missing banner no longer names a specific file; it reads "No valid
  .zip found in the roms folder".
- Release builds now stamp the crate version from the git tag, so a tagged
  release always reports the tag's version.

## 0.7.11 - 2026-06-16

### Added

- Added an Online Hub menu with General, Lobbies, Ranked, and Watch tabs,
  including ranked challenge formats (Unranked VS, Ranked FT3/FT5/FT10) and a
  Spectate/Watch flow.
- Added an in-match network stats overlay (rollback depth, save/load counts,
  and MK2 performance sampling).
- Added persistent net-match settings and completed-match tracking.
- Added audio-recovery ramping to smooth the audio tail after a stall or
  rollback gap.
- Added a dedicated high-resolution frame timer (Windows `winmm` backed) for
  steadier pacing.
- Added native title-bar dragging for the client window on Windows.

### Changed

- Expanded launch CLI, doctor diagnostics, and incident reporting.

## 0.7.6 - 2026-06-12

### Added

- Added hardware render profiles with local renderer probing and automatic
  profile recommendation on first launch.
- Added OpenGL CRT shader filters: balanced CRT Shader, heavier CRT Arcade GL,
  and sharper CRT PVM GL.
- Added a `Ctrl+F10` render debug overlay with FPS, renderer, active filter, and
  online-overlay status.
- Added `appicon.png` as the runtime window icon source and refreshed packaged
  icon assets.

### Changed

- The application window title now shows `FREEPLAY v<version>`.
- The Windows executable description now says `Freeplay - Netplay Client`.
- Netplay player-name overlays appear during the round intro again instead of
  waiting until the fighters have fully spawned.

### Fixed

- Restored OpenGL state after CRT shader rendering so SDL menu and netplay
  overlays continue drawing correctly after leaving arcade or switching views.

## 0.7.5 - 2026-06-12

### Changed

- macOS releases now build Intel packages on GitHub's current
  `macos-15-intel` runner and publish both per-architecture `.tar.gz` archives
  and `.dmg` images.

### Fixed

- Renamed the Wu-name retry variant field so CodeQL no longer flags the
  username generator as using a hard-coded cryptographic nonce.

## 0.7.4 - 2026-06-12

### Added

- Added an Input Delay setting to the Options menu, backed by `config.toml`.
  Netplay now reads the persisted delay value when starting direct or relay
  matches, making rollback/input-latency tuning available without editing files.

## 0.7.2 - 2026-06-10

### Fixed

- Guest players without a registered email now accumulate stats persistently.
  A stable device ID is generated on first run and stored in `config.toml`;
  it is sent to the matchmaking server so every player gets a consistent profile
  across sessions without needing to register an account.

## 0.7.1 - 2026-06-10

### Fixed

- Fixed the Find Match name flow getting stuck on a "Checking name" screen for
  fresh installs. The bundled environment no longer seeds a fixed username, so
  a new install again auto-generates a Wu-style name and shows the confirm
  screen before the first match instead of silently checking a shared default.

### Added

- Find Match now picks an auto-generated name the stats service reports as
  available before offering it for confirmation, and still re-checks
  availability when you set a custom name.

### Changed

- macOS releases now ship both Apple Silicon (arm64) and Intel (x86_64)
  builds as separate archives.

## 0.7.0 - 2026-06-10

### Added

- Added a configurable GGRS input delay (`input_delay` in `config.toml`,
  default 3, range 0–8). Higher values trade input latency for fewer rollbacks
  on high-latency connections; the value is now threaded through direct UDP and
  TURN-relay netplay sessions.

### Fixed

- Hardened netplay desync detection by mixing an MK2 sync word into the GGRS
  savestate checksum, so divergent states are caught earlier instead of
  surfacing as a late desync.
- Corrected the MK2 SYSTEM_RAM addresses (game state, player/match win counts,
  round number, winner status, player health, hitbox-overlay flag, freeze
  timer, and player positions) to match the current ROM map. This restores
  accurate live scoring, the hitbox overlay, health/freeze trainer pokes, and
  Lab/drone positioning.

## 0.6.1 - 2026-05-21

### Fixed

- Fixed controller direction merging so D-pad and analog stick bindings no
  longer cancel each other when both are mapped to the same movement action.

## 0.6.0 - 2026-05-10

### Added

- Added Replay Review Mode for saved full-match replays with pause/resume,
  one-frame stepping, 5-second seek jumps, live P1/P2 input display, frame/time
  readout, and a timeline with round, hit, and match-end markers.
- Added replay review speed controls and previous/next marker jumps for quickly
  navigating long sets.
- Added a Replay Review event sidebar that lists round starts, hits, and match
  end markers with the current event highlighted.
- Added replay clip export: set in/out marks during review and press `Ctrl+R`
  to export that replay segment through the MP4 clip pipeline.
- Added Replays browser actions for deleting selected online replays, opening the
  replay folder, and showing readable replay duration/date metadata.
- Added persistent replay bookmarks and replay notes. Bookmarks appear on the
  review timeline/sidebar, marker jumps include them, and notes show in the
  Replays browser.
- Added Replay Review event filters for narrowing the timeline, sidebar, and
  previous/next event jumps to hits, bookmarks, rounds, or match-end markers.
- Added Replay Review learning auto-markers for first hit, big damage,
  low-health scrambles, and P1/P2 round wins, plus a `LEARN` event filter.
- Added a separate main-menu `Arcade` entry under Find Match for normal local
  coin/start play without Lab dummy input, Lab assist, or training pokes.
- Added a compact Lab submenu for Start Lab and Load Ghosts.
- Added online match replay capture so completed Find Match sets can save a
  reviewable `.ncrp` replay.
- Added an opt-in `F11` network stats overlay for matchmaking and online play,
  showing FPS and live ping once connected.
- Added the `F11` stats hint directly to the Find Match queue screen.
- Added a post-online-match replay shortcut on the match-ended screen (`R` or
  controller `Y`) when an online replay was saved.
- Added richer online diagnostics to the `F11` stats panel: quality, rollback
  frames, load count, frames behind, and send rate.
- Added Lab dummy controls. Lab now defaults to a local 2P dummy, `F5` cycles
  stand/crouch/block/crouch-block/jump/jump-in/reversal/throw-tech/wakeup-block/off
  modes, and `OFF` preserves the old single-player CPU behavior.
- Added Lab dummy presets for jump-in, reversal mash, throw-tech, and wakeup
  block practice.
- Added Lab dummy loop recording with `Ctrl+F5`: record P2 live controls for up
  to five seconds, loop them as the dummy, and clear the loop with `Shift+F5`.
- Added Lab quick position reset on `Ctrl+F6`, cycling midscreen, P2-corner,
  and P1-corner placements without leaving the match.
- Added three Lab reset slots. `F6/F7` load/save the active slot, `Ctrl+F7`
  cycles slots, and the Lab assist panel marks saved slots with `*`.
- Added Punish Trainer with `F10`: recorded dummy loops arm a punish window and
  score `PUNISH`, `LATE`, `BLOCKED`, or `MISSED` from P2 health and P1 attacks.
- Added passive Lab damage tracking for last damage, hit count, attempts, and
  best damage in the Lab assist panel.
- Changed the Find Match name gate so generated names only need first-run
  confirmation; accepted/custom names skip the blinking name box on later
  queues unless the name check fails.
- Changed the replay browser back to a top-level `Replays` main-menu item and
  scoped it to online match replays.
- Changed Arcade/Lab/Ghost local play to stop creating Replays entries.
- Changed Arcade to suppress the extra scorebar overlay so it feels like the
  normal arcade path.
- Changed the in-game Lab hotkeys panel to a compact F-key-only quick reference;
  modifier shortcuts remain documented in About/README.
- Changed the About and Settings screens to use tighter reference text instead
  of large bottom note blocks.
- Changed input display direction formatting so Up displays as `U`, including
  controller conflict cases that previously collapsed to neutral.

### Fixed

- Fixed Arcade starts after Lab so the core resets back to a clean arcade boot
  instead of inheriting the last Lab match state.
- Fixed the lower-right `Logged in as` badge disappearing on the Find Match
  matchmaking screen.

## 0.5.21 - 2026-05-10

### Fixed

- Updated the Lab hitbox overlay flag to the current `mk2.map` derived
  `f_colbox` RAM offset (`0x25772`), matching `w@0x225772=1` from
  `hitbox_info.py`.

## 0.5.20 - 2026-05-10

### Fixed

- Added proper header-to-body padding in the in-game Lab hotkeys and P1 input
  panels so the first row no longer overlaps the yellow headers.
- Restored the Lab hitbox flag to the old working `0x2576E` RAM slot used by
  earlier builds and the netplay reset path.

## 0.5.19 - 2026-05-10

### Fixed

- Fixed the Lab hitbox overlay poke to match the 68000 word write used by the
  debugger, restoring the green MK2 collision boxes when `F2` is enabled.
- Changed the Lab assist body rows under `LAB HOTKEYS` and `P1 INPUTS` to use
  the cleaner menu font style from the About screen.

## 0.5.18 - 2026-05-10

### Fixed

- Anchored the Lab hotkeys and P1 input-history panels together in the lower
  right corner and prevented hotkey labels or frame counts from overlapping.
- Rendered in-game toast feedback during play so `F2` and other Lab toggles
  visibly report their new state.

### Changed

- Added live `ON`/`OFF` state text for Lab hitboxes, health, and timer in the
  Lab assist hotkey panel.

## 0.5.17 - 2026-05-10

### Changed

- Reassigned Lab hotkeys into ordered pairs: `F6/F7` load/save Lab reset
  points and `F8/F9` load/save local ghosts.
- Reserved `F1` for online match quit only; `F2` is now the single hitbox
  toggle.
- Moved the rewind determinism diagnostic from `F9` to `Shift+F9`.

## 0.5.16 - 2026-05-10

### Fixed

- Restored Lab hitbox display by poking the correct MK2 `f_colbox` RAM offset
  and applying trainer flags before the emulated frame runs.
- Made broken shared ghost downloads fail cleanly by removing unavailable
  remote entries from Load Ghosts instead of leaving a raw HTTP 404 on screen.

### Changed

- Tightened the in-game Lab assist panel with lower placement, two-column
  hotkeys, grouped save/load actions, grouped ghost actions, and capped
  input-history frame labels.

## 0.5.12 - 2026-05-07

### Added

- Added optional Discord account linking back into Settings. Choose
  `Discord Account` to open the Discord OAuth flow, cache the token locally,
  and use that identity for matchmaking/stats/profile features.

### Changed

- Matchmaking now prefers a connected Discord account when one is available,
  otherwise it falls back to username-based guest sign-in. Discord remains
  optional and is no longer required for Find Match.

## 0.5.11 - 2026-05-07

### Added

- Added username-based guest sign-in for online matchmaking. Players can set
  the public name shown to opponents in Settings and match without Discord
  OAuth.
- Added an optional Stats Email field in Settings. When filled in, guest stats
  use the email-derived identity so ratings and history can follow the same
  player across machines.

### Changed

- Discord is no longer required for Find Match or Join/Spectate links. Discord
  remains available as optional Rich Presence when configured.

## 0.5.10 - 2026-05-07

### Fixed

- Discord Rich Presence join and spectate callbacks now route to the
  correct in-app flows. Join opens the spar/join path; Spectate opens the
  watch-match screen.

### Changed

- Discord Rich Presence text now calls out MK2 ranked queue/match state,
  opponent name, and set score more clearly.
- README onboarding now documents the public online flow and Discord watch
  behavior for desktop users.

## 0.5.9 - 2026-05-07

### Added

- Added a small relay-backed in-match chat overlay. Press `T` during
  online play, type a short message, then press Enter to send.

### Changed

- Moved Find Match to the top of the main menu, with Practice directly
  underneath it.
- Load Ghosts now shows privacy-safe recording labels and timestamps
  instead of exposing peer endpoint details from local filenames.

## 0.5.8 - 2026-05-07

### Fixed

- Ranked results now include a per-session `match_index`, so multiple
  completed games in one netplay set can each count on the leaderboard
  instead of only the first completed game being recorded.
- Ghost uploads now mark successfully uploaded local recordings and skip
  them during later backfill/retry scans. This prevents an already-uploaded
  ghost from being retried and requeued after a later auth failure.

## 0.5.7 - 2026-05-07

### Added

- Installed a process panic hook that uploads a `panic` incident when a
  logged-in client crashes from a Rust panic. The signaling server then
  stores the private log bundle in GCS and opens/comments on the
  matching GitHub issue.

## 0.5.6 - 2026-05-07

### Fixed

- Windows CI now downloads the official libretro buildbot
  `fbneo_libretro.dll` artifact instead of building from upstream source.
  The v0.5.5 Windows release job failed because the cloned source tree no
  longer had the expected `src/burner/libretro` build path.

## 0.5.5 - 2026-05-07

### Fixed

- Windows release archives now fail packaging if `fbneo_libretro.dll` is
  missing, and GitHub Actions builds the Windows FBNeo core before
  packaging. This prevents public zips from crashing or exiting when
  Find Match hands off into the emulator path.
- Relay sessions now use a 10s GGRS disconnect timeout instead of the
  old 1.5s direct-UDP timeout, giving internet relay setup time to
  synchronize.
- Relay setup no longer aborts solely because the relay control ACKs are
  missing. Incidents showed one client reaching the relay repeatedly
  while not receiving the relay's tiny control packets; the client now
  proceeds to GGRS after the bounded relay warmup and logs whether
  `REGISTERED`/`PEER_READY` were observed.
- Added `tools/test-relay-local.ps1`, a one-machine relay smoke test
  that starts the sibling relay, simulates both roles, and verifies
  control packets plus bidirectional DATA forwarding.

## 0.5.4 - 2026-05-06

### Fixed

- Matchmaking now uses the relay whenever relay credentials are present,
  instead of letting each client independently decide whether direct UDP
  succeeded. The old flow could split-brain: one peer would start GGRS
  direct while the other peer routed through `freeplay-relay`, so both
  sat in Synchronizing until timeout.
- `RelaySocket::connect` now waits for the relay's `PEER_READY` signal
  before starting GGRS, with a 20s setup window. This prevents one peer
  from starting GGRS while the partner is still reaching relay setup.

## 0.5.3 - 2026-05-06

### Fixed

- Relay/GGRS setup failures after matchmaking now upload an incident to
  the signaling server instead of only showing the local error screen.
  The incident includes the room id, session id, peer endpoint, role,
  ROM hash, and `freeplay-net.log` tail.

## 0.5.2 - 2026-05-06

### Fixed

- Actually track `.env.public` in git. v0.5.1 updated the packagers to
  fall back to `.env.public`, but `.gitignore` still excluded `.env.*`
  except `.env.example`, so CI never received the public defaults file
  and the Windows archive still shipped without a runtime `.env`.
- `.env.example` now contains the public production defaults instead of
  placeholder URLs, and packagers can use it as a final fallback.
- Windows package README now reflects the current fresh-download flow:
  ROM first, then run the app; no manual env setup is needed for public
  matchmaking.

## 0.5.1 - 2026-05-06

### Fixed

- Release archives now bundle a working `.env` next to the binary with
  public defaults baked in (signaling URL, Discord client ID, stats URL).
  Previously a clean download of v0.5.0 hit "FREEPLAY_SIGNALING_URL is
  not configured" — users had to know to create `.env` manually with
  values copied out of band. New users can now download, drop their
  ROM in `roms/`, and click Find Match.
- Added tracked `.env.public` with the public values. Local `.env`
  still wins if present (so dev/self-host overrides are unchanged);
  CI builds fall back to `.env.public`. Discord webhook URL is always
  blank in the bundled `.env` — that's the one private value.

## 0.5.0 - 2026-05-06

### Changed

- Replaced TURN/coturn relay path with a custom UDP relay
  (`freeplay-relay`). coturn refused to install permissions for its own
  external IP (`is_my_address` hardcoded check), so the TURN-to-TURN
  routing the v0.4.7-v0.4.9 design needed was unworkable without
  forking coturn. The new relay is a 250-line UDP forwarder that just
  pairs clients on a room ID — no STUN, no permissions, no NAT
  traversal at all (both clients send to the relay, relay forwards to
  partner).

- Removed `src/turn_relay.rs` and `src/turn_socket.rs` (~960 lines).
  Replaced with `src/relay_socket.rs` (~250 lines) speaking the new
  protocol. Same `NonBlockingSocket<SocketAddr>` trait so GGRS plumbing
  is unchanged.

- Signaling server's MatchInfo.turn payload still has uri/username/
  password/ttl_secs (wire format unchanged), but contents now describe
  relay credentials: uri = `relay://...`, username =
  `<role>:<expiry>:<room_id>`, password = hex HMAC-SHA256.

### Fixed

- Cross-NAT matches between two real machines now connect. Previously
  hole-punch + TURN both failed for residential ISP NAT pairs (Cox/
  Comcast etc.). The relay sidesteps NAT entirely.

## 0.4.9 - 2026-05-06

### Changed

- TURN address-exchange diagnostics now go to `freeplay-net.log` (and
  therefore the incident bucket) instead of stdout-only. Without this
  the bucket couldn't tell us whether the exchange even ran on a
  failure — we'd see `[session] ready (TURN): peer @ <STUN endpoint>`
  with no clue whether that was a successful exchange routing through
  coturn (impossible — STUN endpoints aren't on coturn) or a silent
  fallback (correct interpretation).

- TURN exchange deadline raised from 5s to 15s, polled every 200ms.
  TURN allocation alone can take 1-3s per side; the old 5s budget
  raced both peers' handshakes and timed out before either had time
  to publish.

## 0.4.8 - 2026-05-06

### Fixed

- Windows release archive now bundles `freetype.dll` and the rest of
  vcpkg's SDL2_ttf transitive dependencies (zlib, bzip2, libpng,
  brotli). v0.4.7 only shipped `SDL2.dll` and `SDL2_ttf.dll`, so a
  clean Windows install failed at launch with "freetype.dll was not
  found". Dev machines didn't see this because they had freetype on
  PATH from another install.

  No client-code changes — same v0.4.7 binary, just a complete
  Windows DLL bundle.

## 0.4.7 - 2026-05-06

### Fixed

- TURN sessions now route through the partner's TURN-relayed address
  rather than the partner's STUN endpoint. The previous design sent
  packets to the peer's NAT-mapped public IP via TURN's Send Indication;
  coturn forwarded them as raw UDP, but the receiving NAT dropped the
  unsolicited packets. GGRS sat at `Synchronizing` for 10 frames then
  timed out — the failure mode that the v0.4.5 / v0.4.6 incident bucket
  captured.
  
  The new flow uses the signaling server's `/match/turn-ready` and
  `/match/peer-relay` endpoints (which were always there, just unused
  by the client). After both sides publish their relayed addresses,
  each TurnSocket re-targets itself at the partner's relayed addr.
  coturn then routes between its own two allocations internally,
  bypassing the receiving side's NAT entirely. 5-second deadline; if
  the partner doesn't publish in time, falls back to the legacy STUN-
  endpoint path (better than aborting).

## 0.4.6 - 2026-05-06

### Fixed

- `/match/cancel` now hits the correct route. The client was POSTing to
  `/match/cancel/<session_id>` (a 404), so cancels silently failed. The
  server resolves the session from the JWT, no path param needed. Stale
  prior sessions on the server were causing "match doesn't happen" /
  ghost-match symptoms when players re-queued.

### Added

- Auto-incident upload on failed matches. When a match fails to start
  (hole-punch failure, TURN fallback failure) or ends abnormally
  (peer disconnect, GGRS timeout, score-mismatch rejection), the client
  now POSTs an incident JSON to the signaling server with the last
  256 KB of `freeplay-net.log`, role, frames advanced, ROM hash, and a
  short kind tag. The server stores these in
  `gs://quarterframe-freeplay-incidents/YYYY/MM/DD/<id>.json` for
  offline investigation.
- Pre-LFG self-cleanup: every Find Match starts by calling
  `/match/cancel` (best effort) so a previously-matched session that
  ended unexpectedly doesn't linger and trip up the next pairing.

## 0.4.5 - 2026-05-06

### Fixed

- Spectator frame push (`/spectate/push/:sid`) now sends the cached JWT
  in `Authorization: Bearer ...`. The signaling server was updated in the
  same release window to require auth on this endpoint; v0.4.4 silently
  failed every push with 401, so the live-match scoreboard never
  reflected in-progress matches.
- Ghost upload (`/ghosts/upload`) now sends the JWT. Same root cause —
  the stats server now verifies the uploader's identity from the JWT
  `sub` rather than the trusted-but-spoofable `X-Freeplay-Discord-Id`
  header. v0.4.4 ghost uploads were 401-bouncing into the retry queue
  forever after the server upgrade.

### Changed

- `drain_upload_queue` now skips entirely when no JWT is cached, instead
  of attempting unauthenticated retries that would just re-enqueue. The
  queue is drained again as soon as Discord login completes, so nothing
  is lost.

## 0.4.4 - 2026-05-05

### Changed

- STUN discovery now tries `stun.l.google.com`, `stun1.l.google.com`, and
  `stun.cloudflare.com` (resolved via DNS) instead of a single hardcoded
  Google IP, so matchmaking survives Google rotating its STUN backends or
  a single provider being down.
- "UDP port already in use" now produces a clearer error pointing at a
  stray freeplay.exe instead of the generic OS message.
- `poll_status` now retries up to 5 transient HTTP failures (502/503,
  connection resets, brief network blips) with linear backoff before
  failing the queue session. Cloud Run cold starts no longer end a queue.

### Fixed

- Workflow now clones `libretro/FBNeo` (which carries `src/burner/libretro/`)
  instead of `finalburnneo/FBNeo` (which does not), so Linux/macOS release
  builds actually find the libretro Makefile.
- macOS workflow exports `LIBRARY_PATH`/`CPATH`/`PKG_CONFIG_PATH` from the
  Homebrew prefix (`/opt/homebrew` on Apple Silicon runners) so the
  release link step actually finds `-lSDL2`/`-lSDL2_ttf`. Previously the
  cargo build failed with `library 'SDL2' not found` even though brew
  install had succeeded.

## 0.4.3 - 2026-05-05

### Added

- Scorebar style option in Settings: PLATES (slanted scoreplates with names +
  win count) or CENTERED (gamertags-only HUD pulled toward the center of the
  screen above the timer).
- Linux release packaging job in `release.yml`. Tagged pushes now produce a
  `freeplay-gametalk-v<version>-linux.tar.gz` and attach it to the GitHub
  Release alongside the Windows build.
- macOS release packaging job in `release.yml` (folder package, unsigned).
  Tagged pushes now produce `freeplay-gametalk-v<version>-macos.tar.gz`.
- `FBNEO_REF` env var support in `tools/build-fbneo-{linux,macos}.sh` so the
  FBNeo libretro core is checked out at a known ref. Defaults to `master`.
  Release workflows cache `vendor/FBNeo` and `cores/` keyed on this ref so
  subsequent builds skip the FBNeo compile step.
- Per-platform README inside Linux/macOS release packages: prereqs (SDL2
  install per distro / Homebrew), Gatekeeper unquarantine note for macOS,
  troubleshooting for the common runtime-library and core-not-found errors.

### Changed

- The fight overlay is now suppressed on attract / VS / character-select
  screens. It only renders when MK2's `round_num` (RAM 0x256D6) is non-zero,
  so the HUD appears with the round intro instead of overlapping menus.
- Default `ScorebarStyle` is now CENTERED.
- Centered scorebar Y position scales with window height (~6.5% of height,
  clamped 36–84 px) to sit just under MK2's timer instead of overlapping the
  life bars.

## 0.4.2 - 2026-05-01

### Added

- Watch Live screen for browsing active online matches and joining spectator mode.
- Spectator view with live score/status polling and copyable watch links.
- Leaderboard screen with manual refresh.
- Settings screen for Discord RPC, fullscreen, volume, doctor launch, and log folder access.
- Training menu toggles for hitboxes, infinite health, and timer control.
- Toast notifications for refreshes, clipboard actions, controller changes, bindings, and settings changes.
- Post-match exit summary screen for completed sets, intentional quits, disconnects, and timeouts.
- Windows CI packaging job that uploads release artifacts after builds.

### Changed

- Debug console stays hidden during normal Windows runtime and only launches from the menu with `Shift+D` or the Settings screen.
- Online matches ignore `Esc` so players do not accidentally leave ranked/session play.
- Release packaging now ships only `mk2.ttf` as the bundled TTF font.
- Scoreboard and fight overlay font resolution now uses `mk2.ttf`.
- Build/release docs now target `v0.4.2`.

### Fixed

- Graceful disconnect handling now routes players to a clearer exit screen.
- CI workflow now produces a packaged Windows artifact instead of only checking the build.
