# Custom Smooth Feature Integration Log

- **Fork**: `Nitish-sharma99/smooth`
- **Upstream Base**: `fursonek/smooth` `v0.6.0` (`f8599a8`, merged cleanly into `integration/v0.7.0`)
- **Integration Branch**: `integration/v0.7.0`
- **Target Release**: `v0.7.0` (Upstream `v0.6.0` + Batches 1–5 custom features)
- **Auto-updater Target**: `Nitish-sharma99/smooth` (rejects upstream `fursonek/smooth` URLs so customized builds are never overwritten by official upstream releases)
- **License**: GPL-3.0-only (`LICENSE`), with MIT / Apache-2.0 preserved for `smooth-motion`, `smooth-shapes`, and `smooth-compose`. All upstream contributor attributions are preserved below and in `CHANGELOG.md`.

## Status Legend

- **Integrated**: Merged cleanly or cherry-picked directly.
- **Adapted**: Cherry-picked and modified to resolve conflicts, follow zero-polling architecture, improve security/defaults, or harmonize with upstream `main`.
- **Already Upstream**: Already present in upstream `fursonek/smooth` `main`.
- **Excluded / Superseded**: Omitted due to overlap, conflict, security/privacy risk, or architecture mismatch.

---

## Batch 1 — Fork Safety, Security, Privacy & Stability

| PR | Author | Feature / Fix | Status | Notes / Conflicts / Adaptations |
| --- | --- | --- | --- | --- |
| Fork | `@Nitish-sharma99` | Redirect auto-updater & release announce script to `Nitish-sharma99/smooth` | **Integrated** | Updated `crates/core/src/release.rs`, `crates/core/tests/garbage.rs`, `.github/announce.py`; added unit test rejecting `fursonek/smooth` URLs. |
| #157 (part) | `@desmonub` | Start-menu shortcut deduplication (`apps::once`) | **Integrated** | Slider numbers were already integrated on `main` (`d3e64c3`); cherry-picked `once()` shortcut deduplication + unit test. Excluded unrelated greeting/tray tweaks already superseded by upstream. |
| #452 | `@Sypho144iq` | Skip API keys and secrets in clipboard history | **Integrated** | Structural secret detector (`looks_secret`) in `crates/core/src/stash.rs`, toggle `[feeds] skip_secrets = true` under Settings → Privacy. |
| #453 | `@Sypho144iq` | Hide pill pop-ups while presenting or in full screen | **Integrated** | Uses `SHQueryUserNotificationState` (`wins::presenting()`), opt-in `[alerts] quiet_when_presenting = false` under Settings → Privacy. Paired with #526 `overlay_width` so Smooth's own overlay never triggers false `QUNS_BUSY`. |
| #510 | `@BlackSoul1337` | Rest titles and music bars on inactive screens | **Integrated** | New `crates/core/src/presence.rs`, opt-in `[look] rest_elsewhere = false` under Settings → Appearance → Motion. Zero idle polling. |
| #515 | `@Istiak-ahamed` | Safe URL path parsing & empty URL refusal in `web.rs` | **Integrated** | Guards empty URLs, handles URLs without trailing slash, custom ports, and `#fragments`. |
| #522 | `@vijaydotin` | Keep Settings open when another window takes focus | **Adapted** | Uses `!in_the_middle(w)` while preserving upstream `main`'s multi-monitor `here(&self.shown.panel)` guard in `app.rs`. |
| #526 (part) | `@yanyuweiyang` | 1px overlay width inset to prevent false `QUNS_BUSY` | **Adapted** | Cherry-picked `overlay_width(m.w)` only; excluded the 2px auto-hide reserved strip to preserve upstream full-screen maximized area behavior. |
| #532 | `@dxrk666` | Fix `PowerSetActiveOverlayScheme` pointer ABI & laptop brightness AC/DC policy | **Integrated** | Caches `powrprof.dll` via `OnceLock`, fixes `*const GUID` ABI bug, reads active AC/DC LCD brightness policy. |
| #539 | `@dxrk666` | Fix Wi-Fi interface selection, WPA3-SAE/WPA2/WPA/Open profile creation & saved-profile safety | **Integrated** | Prefers connected/ready WLAN interface, rejects empty passwords & enterprise networks, preserves known profiles on transient errors. |
| #543 | `@C4LLZ` | Give Alt+Tab focus so games release mouse capture | **Integrated** | Removes `what != What::Switcher` focus skip in `app.rs` and restores prior foreground focus on cancel or empty pick (`end_switch(back)`). |
| #546 | `@Incognito391` | Prevent Windows Start menu popup on kept Win shortcuts under CPU load | **Integrated** | Emits early Win mask (`VK_F24`) on key-down of kept Win shortcuts. Harmonized with #581 in `crates/platform/src/keys.rs`. |
| #550 | `@dxrk666` | Hide empty input overlay window & react to foreground changes | **Adapted** | Harmonized `sync_input()` / `vanished` / `input_visible` with upstream `main`'s `input_bounds` + `win::place` changes in `overlay.rs`. |
| #552 | `@ssh-gaurav` | Re-apply taskbar auto-hide when Explorer starts after Smooth | **Adapted** | Guarded `set_state(ABS_AUTOHIDE)` with `if hidden()` in `taskbar::cover_again()` so Smooth never modifies Explorer taskbar state unless hiding is active. |
| #560 | `@dxrk666` | Refresh power mode, plans & brightness on resume and AC/saver changes | **Adapted** | Adapted `refresh_power()` to dispatch asynchronously via `self.to.power.send(power::Pick::Refresh)` (upstream's non-blocking `schemes` worker) + `self.to.light.send(power::Cmd::Refresh)`. |
| #581 | `@9050nasser` | Ignore Win key release after modifier shortcuts or stray releases | **Integrated** | Prevents accidental Start open on `Ctrl+Win+Left/Right` or stray Win releases. Harmonized with #546 in `keys.rs` with combined unit tests. |
| #598 | `@Incognito391` | Fix Alt+Tab thumbnail flicker, edge touch glow spam, and stale windows on close | **Integrated** | Immediately drops closed windows from `st.wins`/`st.switch`/`switch_all`, skips `Side::Panel` in `at_the_edge`, and clears `thumbs_for` on cargo drop. |

---

## Batch 2 — Slider Percentages, Media Controls & Settings Polish

| PR | Author | Feature / Fix | Status | Notes / Conflicts / Adaptations |
| --- | --- | --- | --- | --- |
| #157 | `@desmonub` | Percentage numbers on volume, brightness, mixer, tint & icon-size sliders (`[look] numbers = true`) | **Integrated** | Already integrated on `main` (`d3e64c3`) and preserved through upstream merge. |
| #582 | `@andrushikk` | Per-app volume slider & mute on Home music card | **Adapted** | Demand-driven audio session watching (`watching_audio` in `demand()`), wheel scroll support on the card slider, and adapted `%` readout to respect `[look] numbers`. |
| #575 | `@pavelsiller` | Click album cover or track title in Home card to focus/launch media player | **Integrated** | Harmonized cleanly with #582 in `views/home.rs`. |
| #138 | `@edeyow` | Optional seconds on bar clock (`[general] clock_seconds = false`) | **Adapted** | Optional toggle under Settings → General; adapted `demand()` to only schedule `Tick::Second` while the bar itself is visible (`bar`), avoiding wakeups when hidden or in a game. |
| #357 | `@ipadairm2` | Optional glass shadows toggle (`[look] shadows = true`) | **Integrated** | Optional toggle under Settings → Appearance (`GlassStyle::shadow_on`, `Overlay::shadow`, `render::glass`). |
| #437 | `@daviddimi` | Reset settings per page or all pages with inline confirmation | **Adapted** | Extended `Config::reset()` and `all_changed()` integrity tests to cover every Batch 1 & Batch 2 setting (`clock_seconds`, `shadows`, `numbers`, `rest_elsewhere`, `skip_secrets`, `quiet_when_presenting`). |

---

## Batch 3 — AI Usage Tracking

| PR | Author | Feature / Fix | Status | Notes / Conflicts / Adaptations |
| --- | --- | --- | --- | --- |
| #281 | `@desmonub` | Explicit `"X% left"` / `"X% used"` labels & named window tooltips for AI limits | **Integrated** | Added `Ai::says()` in `config.rs`, named window tooltips on bar hover, widened widget readout, explicit `left`/`used` in `claude_line()`. |
| #520 | `@BlackSoul1337` | Read Claude desktop app local `plan-usage-history.json` & merge with Claude Code | **Integrated** | Added `Ai::claude`, `usage::claude_app()`, `merge()` reset preservation, `Claude::{Off, App, Code}` segmented picker under Settings → AI limits; zero network calls. |
| #444 | `@vaszuevvas-coder` | Native Antigravity CLI limits (`agy.exe usage --json`) | **Adapted** | Chosen over #577/#403/#114/#342 for process safety (`CREATE_NO_WINDOW`, 8s timeout + kill, 256 KB cap, `FETCH_LOCK`, `LIMITS_GEN`). Adapted default to opt-in `[ai] antigravity = false` (from #577) so zero subprocesses run unless enabled, and preserved upstream's `codex_since` guard alongside `LIMITS_GEN`. |

---

## Batch 4 — Hardware Monitoring

| PR | Author | Feature / Fix | Status | Notes / Conflicts / Adaptations |
| --- | --- | --- | --- | --- |
| #511 | `@vijaydotin` | Read CPU usage from `% Processor Utility` (PDH) to match Task Manager | **Adapted** | Uses typed `windows::Win32::System::Performance` PDH APIs enabled alongside #286, with `GetSystemTimes` fallback and `utility_load` clamping unit test. |
| #286 | `@X1nDi` | Optional GPU island (`Island::Gpu`): load, VRAM, temperature, per-engine breakdown & top GPU apps | **Integrated** | Chosen over #594/#141/#512 for hardware LUID selection, `D3DKMTQueryAdapterInfo` temp, and lazy PDH handle teardown when disabled (`StatsAsk` + `SampleOpts`). |
| #594 (part) | `@pavelsiller` | Optional CPU clock readout (`[bar] cpu = CpuShows::Usage | Both`) | **Adapted** | Cherry-picked optional CPU clock only; GPU part superseded by #286. Adapted `CpuClock` to open/close lazily via `SampleOpts::cpu_clock` ONLY when `CpuShows::Both` or the CPU popover is active. |
| #343 | `@feelvm` | Group CPU and memory usage under parent apps in widget popovers | **Integrated** | Pure core grouping in `crates/core/src/stats.rs` harmonized with upstream's `top_at` stale-reset, `clear_top()`, and `process_cpu()` PID-reuse guards. |
| #442 + #251 | `@cremedebacuri`, `@networkchannel` | Selectable disk drive on Disk island (`[bar] disk_letter`) + smart free-space warning thresholds | **Adapted** | Combined #442's drive picker and scrollable disk list with #251's large-drive-friendly `disk_color` thresholds; excluded #251's all-drive summing to preserve per-drive selection. |
| #530 | `@MMETehrani` | Bluetooth audio battery ring on Status island | **Adapted** | Added `crates/core/src/bt.rs` and gated rendering behind optional Settings → Bar toggle `[bar] bluetooth_battery = true`. |

---

## Batch 5 — Productivity & Quick Settings

| PR | Author | Feature / Fix | Status | Notes / Conflicts / Adaptations |
| --- | --- | --- | --- | --- |
| #436 | `@daviddimi` | Mute all microphones with one click (Quick Settings, Status island, Start search) | **Integrated** | Added `crates/core/src/mic.rs` + event-driven WASAPI capture endpoint mute in `audio.rs`, quick-mute Status button, Quick Settings footer button, and Start search command; zero polling. |
| #230 | `@X1nDi` | Toggle Windows Night light directly from Quick Settings | **Integrated** | Added `crates/core/src/night_light.rs` + `crates/platform/src/night_light.rs` CloudStore binary parser/writer and debounced `Switch` state machine; preserved async `power::Pick::Refresh`. |
| #554 | `@4i8` | Clear clipboard list & inline row Copy / Keep / Delete actions | **Integrated** | Added Clear button on left of toolbar and inline row actions on selected row in `views/clips.rs`; harmonized cleanly alongside #445's Colours tab. |
| #445 | `@Devilkil` | Dedicated Colours tab in clipboard history with swatches & CSS copy | **Integrated** | Added `Sort::Colours`, 100-colour shelf in `stash.rs`, `css_rgb()`/`css_hsl()` in `shapes/color.rs`, Colour picker button on Colours tab, and right-click RGB/HSL copy items in `views/menu.rs`. |
| #454 | `@Sypho144iq` | Pomodoro Focus breaks & configurable quick timers inline in Home panel | **Integrated** | Added `focus_break` (default `0`) & `quick_timers` (`[5, 15]`), inline setup panel with presets/steppers, break auto-start & pill label, `KeptTimer` backward compatibility, and `all_changed()` reset-test coverage. |
| #451 + #180 | `@Sypho144iq`, `@VitorAf0nso` | Search apps by executable name, skip generated folders & 1-typo fuzzy matching | **Integrated** | Combined `slip()` 1-typo matcher (#180) and `target_name()` exe-name fallback + `files.rs` noise-folder filter & over-fetch (#451). |
| #340 | `@Ravindusasanka1` | Hibernate in Power menu and Start search | **Adapted** | Removed the PR's 1-second background polling thread (`watch_hibernate`); instead refreshes `power::can_hibernate()` on startup, `Tick::Minute`, `Ev::Power`, `Ev::Resumed`, `What::Start`, and `Menu::Power` (zero idle CPU). |
| #463 | `@damian5602` | Optional Show desktop island (`Island::ShowDesktop`, off by default) | **Adapted** | Chosen over 5 overlapping PRs; posts `WM_COMMAND 407` directly to Explorer (`taskbar::toggle_desktop()`). Harmonized `s.tip` in `views/bar.rs` with Batch 3's always-on AI hover tooltips (#281). |
| #574 | `@andrushikk` | Close button (`×`) on each Alt+Tab window card | **Adapted** | Chosen over #226 for `remove_switch_window`, click-target race guard (`window_target`), and `adjacent_row` keyboard nav. Harmonized `close_switch_window()` with Batch 1 #598 (`st.wins.retain`) and #543 (`end_switch(true)`). |
| #588 | `@pavelsiller` | Open Start with `Ctrl+Esc` | **Integrated** | Low-level hook addition in `keys.rs` (leaves `Ctrl+Shift+Esc` for Task Manager); listed under Settings → Shortcuts. |
| #556 | `@ssh-gaurav` | Open Sound mixer with `Ctrl+Win+V` | **Adapted** | Adapted with Batch 1 #546 early Win mask (`mask: down && !was`) and upstream 3-arg `toggle(self, What::Quick(Quick::Sound), false)`; listed under Settings → Shortcuts. |
| #531 | `@MMETehrani` | `Win+N` shortcut to toggle Notifications | **Adapted** | Harmonized with Batch 1 #546 early Win mask and multi-monitor `toggle` in `input.rs`; listed under Settings → Shortcuts. |
| #307 | `@uqruu8` | *Show again* option in Start context menu for hidden bar apps | **Integrated** | Added hidden-app unhide action in `crates/shell/src/search.rs::with_app()`. |

---

## Batch 6 — Upstream v0.6.0 Sync (`fursonek/smooth` `f8599a8` → Custom `v0.7.0`)

| PR / Commit | Author | Feature / Fix | Status | Notes / Conflicts / Adaptations |
| --- | --- | --- | --- | --- |
| #475, #10, #505, #27, #523, #249, #567, #36, #105, #177, #456, #414 | `@fursonek` & language contributors | 16-language UI (`crates/core/src/lang/*.txt`) & multilingual date/timer parsing | **Integrated** | Replaced legacy `pl.txt` with `lang/*.txt`, added `Menu::Language` picker, updated `Ai::says()` / `bar::percent` / `i18n::span` / `i18n::exact` / 3-arg `plural()`, and translated all 54 custom fork strings across all 15 non-English catalogs (`catalogs_are_whole` green). |
| #562, `66d8544`, `e2db693`, `0fc496b` | `@fursonek` | Full-screen game shortcut handling, Run dialog & cursor release | **Integrated** | Adopted upstream `keys.rs` (`WIN_ONLY`, `NOTES`, `deaf`/`hidden`, `Key::Native`), `taskbar::run_dialog()`, `win::cursor_confined()`/`release_cursor()`, and `app.rs` game focus handling alongside fork's Alt+Tab close button (#574). |
| `07d4f48` | `@fursonek` | Never persist notification login codes to disk unless pinned | **Integrated** | Kept `lasting` serializer & `forget_codes()` on startup alongside fork's `looks_secret()` (#452) and 100-colour shelf (#445) in `stash.rs`. |
| `a32f6ac` | `@fursonek` | Read notifications only while home panel, pill, or login codes need them | **Integrated** | Adopted `Config::reads_notifications()` and dynamic `to.notes` start/stop in `app.rs` + `acts.rs`. |
| `70764a4` | `@fursonek` | Safety limits on internet calendar parsing & downloads | **Integrated** | Merged cleanly in `crates/core/src/ics.rs`. |
| #534 | `@fursonek` | Clean uninstall (`store::forget`, `clean_beside`, `claude_undo`, `before_us`) | **Integrated** | Cleanly merged in `store.rs`, `update.rs`, and `install.rs`. |
| `c4416a4` | `@fursonek` | Adaptive dB audio visualizer & per-player output selection | **Integrated** | Merged `listen(app, ...)`, `output_of`, and `Dance` in `audio.rs` alongside fork's microphone mute (#436) and demand-driven `watching_audio` (#582). |
| `fc9081f` | `@fursonek` | Keep bar visible while tray-icon menu is open | **Integrated** | Merged `wins::menu_of()` (alongside fork's `screen_of()`) and `in_tray_menu()` in `app.rs`. |
| #463 (corner) | `@fursonek`, `@damian5602` | Place Show desktop button in bar corner with full corner hit-target | **Integrated** | Adopted upstream `layout.rs` corner placement, `overlay.rs::to_the_edge` corner hit-testing, and `acts.rs::show_desktop()`. |
| #609, #610 | `@fursonek` | Parse `"30 seconds"`, `"1 minute"`, and `"3 pm, room 5"` | **Integrated** | Cleanly merged in `quickadd.rs`. |
| #611 | `@fursonek` | Center incomplete last row in Alt+Tab | **Integrated** | Combined `cell(i, n, cols)` with fork's `adjacent_row()` and close (`×`) buttons (#574) in `views/switcher.rs`. |
| #612 | `@fursonek` | Prevent Spacebar button press from also typing into search | **Integrated** | Adopted `key_used` in `app.rs` and `input.rs`. |
| #619 | `@fursonek` | Snipping Tool "Draw on it" compatibility fix | **Integrated** | Merged cleanly in `crates/shell/src/views/` / platform helper. |
| `1043222` | `@fursonek` | Hardened two-job release provenance workflow | **Integrated** | Read-only Windows `build` job + Ubuntu `publish` job (`sha256sum --check --strict`, `actions/attest@v4`, `gh release create`, `python3 .github/announce.py`). |

*Note*: The following 16 PRs previously integrated in Batches 1–5 also landed in upstream `fursonek/smooth` `v0.6.0` and were harmonized cleanly: `#463`, `#515`, `#520`, `#522`, `#531`, `#532`, `#539`, `#546`, `#552`, `#554`, `#556`, `#560`, `#575`, `#581`, `#588`, `#598`.

---

## Excluded, Overlapping & Already-Upstream PRs

| PR | Author | Summary | Disposition | Rationale |
| --- | --- | --- | --- | --- |
| #595 | `@xiaohuang114` | Codex: keep limits of signed-in account | **Already Upstream** | Already merged in upstream `fursonek/smooth` `main` (`codex_home`, `auth.json`, `newest_codex`). |
| #201 | `@Aprovei` | Cursor plan limits via DPAPI-decrypted SQLite token | **Excluded (Security/Privacy)** | Decrypts another application's DPAPI/AES-GCM `os_crypt` credential from Cursor's local DB and transmits it to `api2.cursor.sh` enabled by default; also adds `serde_json` to `smooth-platform`. |
| #577 | `@Darriault` | Antigravity limits via `agy` CLI | **Superseded by #444** | #444 has stronger subprocess hardening (timeout + kill, stdout cap, lock); adopted #577's opt-in `antigravity = false` default. |
| #403, #114, #342 | `@Marwanelh`, `@atostivint`, `@BigGuang` | Alternative Antigravity / third-party AI limit readers | **Excluded (Overlap)** | Overlap with #444; #114/#342 also add extra external API endpoints / credential flows out of scope. |
| #594 (GPU part) | `@pavelsiller` | GPU island (usage/VRAM) | **Superseded by #286** | #286 provides hardware LUID filtering, VRAM, temperature, per-engine breakdown, top GPU processes, and lazy PDH teardown. Cherry-picking #594's optional CPU clock only. |
| #289 | `@X1nDi` | Compact/detailed view modes for Memory/CPU/GPU | **Excluded (Scope)** | Adds broad layout permutations on top of #286; deferred to keep bar config clean and predictable. |
| #141 | `@AHelijao` | Intel iGPU, NVIDIA dGPU & CPU temp on bar | **Excluded (Overlap)** | Overlaps with #286 and introduces vendor-specific probing dependencies. |
| #512 | `@ahannan5293-create` | Bundled Performance Island, Live Wallpaper, Quick Share, Window Mgmt | **Excluded (Monolithic / Risk)** | Large multi-feature bundle with overlapping hardware monitoring and heavy background/video wallpaper footprint. |
| #420, #587, #369, #178, #7 | `@melkor2193`, `@pavelsiller`, `@feelvm`, `@VitorAf0nso`, `@Aryanxp1` | Alternative Show desktop implementations | **Superseded by #463** | #463 uses direct Explorer `WM_COMMAND 407` instead of synthetic `Win+D` keystrokes and is cleanly opt-in via Settings → Bar → Islands. |
| #226 | `@MihCWats` | Close button on hovered Alt+Tab windows | **Superseded by #574** | #574 adds race-safe `window_target`, `remove_switch_window`, and keyboard navigation handling. |
| #526 (2px strip) | `@yanyuweiyang` | Reserve 2px work area strip while auto-hidden | **Excluded (Behavior)** | Alters maximized window geometry when auto-hide is enabled; kept only `overlay_width` for `QUNS_BUSY` correctness. |
| #340 (`watch_hibernate`) | `@Ravindusasanka1` | 1-second background polling thread for hibernate availability | **Excluded (Architecture)** | Replaced with event-driven / on-demand checks to maintain zero idle CPU wakeup. |
