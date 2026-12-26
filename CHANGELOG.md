# Changes

What is under a version here becomes the text of its release, and what the program shows before it updates. So it is written for
those who use Smooth: what they will notice, in plain words.

## 0.7.0

### New

- Full upstream `fursonek/smooth` 0.6.0 support merged with all custom fork features (slider percentages, GPU island, CPU clock & Utility load, Disk picker, BT battery ring, Antigravity limits, Mic mute, Night light, Pomodoro breaks, clipboard Colours & secret skipping, Hibernate, Alt+Tab close ×, settings reset, clock seconds, glass shadows).
- Smooth speaks 16 languages (English, Czech, German, Spanish, French, Italian, Hungarian, Polish, Portuguese, Vietnamese, Turkish, Russian, Japanese, Korean, Simplified and Traditional Chinese) including all custom fork settings, under Settings → General → Language.
- Date and timer quick-add work in all 16 languages and installed keyboard layouts.
- Win and Alt+Tab work in full-screen games following Settings → Shortcuts, with automatic cursor release and direct Run dialog support.
- The Show desktop island sits neatly in the bar corner when placed at the end of the row and yields to open panels.
- Hardened two-job release workflow: Windows builds read-only and Ubuntu verifies SHA-256, attests provenance, and publishes.

### Better

- Login codes from notifications are never written to disk unless pinned, and older saved codes are removed automatically on startup.
- Notifications are read only while the home panel, pill, or login codes need them.
- Music visualizer bars adapt to quiet songs and follow whichever audio output the player is using.
- Internet calendar downloads have safety limits, and uninstall cleans up Smooth helper files cleanly (#534).
- Auto-updater continues targeting `Nitish-sharma99/smooth` and rejects official upstream URLs so customized builds are never overwritten.

### Fixed

- The bar stays visible while a tray-icon menu is open.
- Centered incomplete last row in Alt+Tab (#611) while keeping close (×) buttons and arrow navigation (#574).
- "Draw on it" opens newer Snipping Tool versions properly (#619).
- Pressing Space on a focused button no longer types a space into the search box (#612).
- Timer and quick-add understand "30 seconds", "1 minute", and "3 pm, room 5" (#609, #610).

Upstream 0.6.0 language contributors: @AlexBrin, @ltwpzhg3794-cmyk, @NikolaJyun, @giorno3247, @nazunamoe, @networkchannel, @pavelsiller, @ardakrt, @aquirozdev, @DeadforKen, @miguepaintball, @VitorAf0nso, @luh3o, @recn1, @23xjzjdfqif123175, @Carpethuret, and @Taekominami.

Upstream 0.6.0 contributors (with @fursonek): @4i8, @9050nasser, @AakashMutum, @adityasinha-4real, @akashsaladi, @benoitzelsmann, @BlackSoul1337, @CJKaufman, @cremedebacuri, @Danielxpj, @daviddimi, @demacrook, @DizaDesire, @dxrk666, @fransobral, @GOLDSTEALTH, @Hasher95, @Incognito391, @Istiak-ahamed, @lemon079, @lunar-me, @mirpri, @MMETehrani, @Normolo, @p4c1f1cu5, @pyrosensei.

More upstream 0.6.0 contributors: @RevKM, @rudycelekli, @saltlake002, @ssh-gaurav, @uqruu8, @vijaydotin, @vladimirdeynichenko, @VoolFI71, @webtools-dotcom, @X1nDi, @Xiasts, @yrCodem, @yuvrajsarvaiya505-lgtm, @damian5602, @melkor2193, and @brnmadalena.

Custom fork features preserved from 0.6.0 — see `docs/INTEGRATION_LOG.md` for full PR attribution. GNU GPL-3.0-only (`LICENSE`, MIT / Apache-2.0 for `motion`, `shapes`, and `compose`).

## 0.6.0

### New

- Slider value readouts (Settings → Appearance → Numbers on the sliders, `[look] numbers = true`) for volume, brightness, mixer, glass tint, and app icon size (#157).
- Per-app volume slider and mute on the Home music card (#582), and click the album cover or track title to focus or launch the player (#575).
- Optional seconds on the bar clock (#138), optional glass shadows toggle (#357), and per-page or full settings reset with confirmation (#437).
- AI plan limits: explicit "% left" / "% used" labels and named window tooltips (#281), local Claude desktop app usage history (#520), and optional Antigravity CLI limits (`[ai] antigravity = false`, #444).
- Hardware monitoring: optional GPU island with load, VRAM, temperature, engines, and top apps (#286), optional CPU clock readout (#594), selectable Disk drive and large-drive warning thresholds (#442, #251), grouped parent-app CPU and memory usage (#343), and optional Bluetooth audio battery ring (#530).
- Quick settings and productivity: one-click mute all microphones (#436), direct Windows Night light toggle (#230), Hibernate in the Power menu and Start search (#340), optional Show desktop island (#463), and Pomodoro focus breaks with configurable quick timers (#454).
- Clipboard, Start, and Alt+Tab: dedicated Colours tab with RGB/HSL CSS copy (#445), Clear button and inline Copy/Keep/Delete row actions (#554), secret and API-key skipping (#452), close (×) button on Alt+Tab window cards (#574), and "Show again" for hidden apps in Start (#307).
- Keyboard shortcuts: Ctrl+Esc opens Start (#588), Ctrl+Win+V opens the volume mixer (#556), and Win+N toggles Notifications (#531).
- Privacy and calm motion: hide pill pop-ups while presenting or in full screen (#453), and rest titles and music bars on inactive screens (#510).

### Better

- CPU usage reads Windows % Processor Utility to match Task Manager (#511).
- Search matches apps by executable name, skips noisy build folders, and handles single-character typos (#451, #180).
- The auto-updater targets `Nitish-sharma99/smooth` and rejects upstream `fursonek/smooth` URLs so customized builds are never overwritten.

### Fixed

- Fixed power overlay ABI and laptop AC/DC brightness policy (#532), Wi-Fi interface selection and WPA3/WPA2/WPA/Open profile creation (#539), and power/brightness refresh on wake or power changes (#560).
- Fixed Alt+Tab focus release for games (#543), Alt+Tab thumbnail flicker and edge glow spam (#598), and Start popup leaks on Win shortcuts and modifier releases (#546, #581).
- Fixed empty input overlay visibility (#550), false fullscreen detection from overlay width (#526), Explorer taskbar auto-hide recovery (#552), Settings staying open on focus loss (#522), Start shortcut deduplication (#157), and URL parsing edge cases (#515).

Thank you to @fursonek and the contributors whose work was integrated or adapted: @desmonub (#157, #281), @Sypho144iq (#451, #452, #453, #454), @BlackSoul1337 (#510, #520), @Istiak-ahamed (#515), @vijaydotin (#511, #522), @yanyuweiyang (#526).

More contributors: @dxrk666 (#532, #539, #550, #560), @C4LLZ (#543), @Incognito391 (#546, #598), @ssh-gaurav (#552, #556), @9050nasser (#581), @andrushikk (#574, #582), @pavelsiller (#575, #588, #594), @edeyow (#138), @ipadairm2 (#357).

Also: @daviddimi (#436, #437), @vaszuevvas-coder (#444), @Darriault (#577), @X1nDi (#230, #286), @feelvm (#343), @cremedebacuri (#442), @networkchannel (#251), @MMETehrani (#530, #531), @4i8 (#554), @Devilkil (#445), @VitorAf0nso (#180), @Ravindusasanka1 (#340), @damian5602 (#463), @uqruu8 (#307).

Built from `fursonek/smooth` under GNU GPL-3.0-only (`LICENSE`, with MIT / Apache-2.0 for `motion`, `shapes`, and `compose`). See `docs/INTEGRATION_LOG.md` for full details.

## 0.5.1

### New

- Sliders show their value at the right end: volume and brightness percentages in quick settings, glass tint percentage, and app icon size in pixels.
- Numbers on the sliders (including per-app volume percentages in the volume mixer) can be toggled under Settings → Appearance → Numbers on the sliders (`[look] numbers = true`).

## 0.5.0

### New

- Icons of programs in the background can be pinned to the bar. Choose "Pin icons" in quick settings, or go to Settings → Bar → Tray
  icons.
- With a bar on every screen, each can show only the apps that have a window there. It is "Open apps" under Settings → Bar.
- Panels can float beside the bar, so nothing on it moves when they open. Turn on "Floating panels" under Settings → Bar.
- The preview of a player has buttons for previous, pause and next, and they reach that player and no other.
- The volume of each app is one click away: the arrow next to the volume in quick settings.
- The size of the app icons on the bar can be chosen, from 16 to 32 pixels.
- A middle click can close an app instead of opening a new window. There is a switch for it under Settings → Bar.
- The disk island can show how busy the disk is instead of the free space.
- The accent can be the one of Windows. That also follows programs with moving wallpapers when they set it.
- The brightness of a screen that shows HDR can be changed.

### Better

- Search finds files on all disks when Windows is set to index them.
- New programs show up in Start within seconds, and uninstalled ones leave it.
- A click on a notification opens what it is about when the program says where that is.
- The bar steps aside for more games, not only those from Steam.
- Another tab or another page of the settings changes only what is new, and the rest no longer blinks. Changing a colour or a size no
  longer takes you back to the top of the page.
- Icons in the notification area are sharp.
- A picture of the wallpaper stands in for the glass on Windows 10, and the icons there are no longer empty boxes. Smooth is still made
  for Windows 11.

### Fixed

- SourceTree and other programs that show their progress on the taskbar no longer crash at their start.
- Menus of icons in the background stay open, and the bar no longer covers their last entries.
- Pinned profiles of Chrome and Brave have their own icon, open, and keep their windows to themselves.
- The bar comes back over maximized windows that draw their own title bar.
- Programs that dim the screen or draw on it no longer make the bar go away.
- Alt+Tab goes to the previous window even when the pointer lies over another one.
- Turning off the bar on other screens no longer crashes Smooth when the settings are open on one of them.
- A laptop beside a bigger screen has its brightness back, and a screen that cannot be dimmed no longer dims another one.
- Events made in other time zones show at the right time. Events on weekdays stay away from the weekend, and those that give their length
  have one.
- "timer 1.5h" runs for an hour and a half, not for fifteen hours.
- A screenshot flies into the pill once, not twice.
- The preview of a colour stays in sight while you pick it.

Most of this was made by people who joined in since the last version. Thank you @yanexx01, @W4L0KI, @marotherwise, @ardakrt, @till-tus,
@AetherLapse, @usopp-sama, @VitorAf0nso, @desmonub, @juminai, @MihCWats, @samu-el, @Kukzze, @yrCodem, @uqruu8, @arex6240,
@Jnyananjan, @dlndaii, @n3vzery, @electr0x0 and everyone who wrote down what went wrong!

## 0.4.1

### Fixed

- Maximized windows end where the bar begins. The space for the bar was not kept before, so it covered their edge.
- Pinned programs like Steam and Proton VPN have their icon back, and open with a click.
- Icons of programs in the background stay in the list. Some of them, Proton VPN for one, were gone after a moment.
- Windows of programs that run as administrator come back when you click them on the bar.
- Pins keep the order they have on the Windows taskbar, also when some of the programs are open already.
- Smooth no longer closes right after its start on some versions of Windows when there are a few notifications.
- The bar no longer waits for the Windows taskbar to answer. That could make it hang, most of all on older versions of Windows 11.
- Events that repeat every month show all their dates, and "the second Tuesday" or "the last working day" are understood.

### Better

- Win+B goes to the icons of programs in the background. The arrow keys move between them, and Shift+F10 or the menu key opens their
  menu.

Most of this comes from people who found the cause or sent the fix. Thank you @sakazux, @sh-ayu, @pyrosensei, @pabloescobar-reborn,
@sivasaiboggu and @MortezaFp!

## 0.4.0

### New

- Win+V opens what you copied: texts, links, colours, files, and pictures large enough to see. Type to search, and Enter puts it
  right where you were typing. What you need often can be kept for good.
- A screenshot flies into the pill and waits there for a few seconds. Drag it into a chat or a folder, or point at it for a closer
  look and draw on it. It goes away by itself and stays in the list. If you would rather not see it, there is a switch under
  *Settings → Notifications*.
- Everything in the list can be dragged out into any program.

### Better

- The bar no longer comes out over a game or a video in full screen when the pointer gets to the edge of the screen.

## 0.3.1

### Better

- A program started from Start, from search or from the bar has the keyboard at once. Before, you often had to click into it first,
  most of all with browsers.

## 0.3.0

### New

- The menu of an app in Start and in search opens the location of its file, and uninstalls it after a question. Apps from the Store
  also have a way to their settings there.
- The menu of an app on the bar opens the location of its file too.

### Better

- Menus over a panel are frosted, so that the text under them no longer shines through.

## 0.2.0

The first version to download, and the first that can replace itself with the next one.

### New

- Smooth looks for new versions. The pill says when there is one, a click shows what is new, and one more click brings it. If the
  new version does not start, the old one takes its place again.
- Windows can be moved by dragging their preview out of the bar, also to another screen.
- The agents of T3 Code can speak up in the pill when they need an answer. It is off until you switch it on under Notifications.
- Apps found by searching can be pinned to Start.

### Better

- Alt+Tab lays windows out wider than tall, so two or three of them are next to each other.
- A bar that hides comes back faster, and spreads out from where the pointer is.
- AI limits take less room: small rings on the bar, everything else after a click.
