# Backlog

Known bugs, unverified areas, platform work, features ArchiveTune has that CrateTune lacks,
performance ideas and technical debt, all in one list so items can be picked up later.
Details stay in the linked sections. Keep this file current: remove an item once it is
fixed or verified, and add new ones here instead of only in a README round section.

Each item lists its **size** (small: about a day or less · medium: a few days ·
large: a week or more, or it depends on upstream) and its **priority**.

Last reviewed: 2026-10-31, against `main` at `bdb3625`.

## 1. Bugs

**B2. Windows: the Chromecast connection polls with socket read timeouts**
`crates/music-core/src/cast/session.rs` polls its TLS connection every 50 ms through
`SO_RCVTIMEO`. On Windows such a read can fail with error 997, lose bytes or crash the process
(see `crates/music-net`). Listen Together and the relay moved to `music_net::TimedTcp`; Cast
should too. · Size: small · Priority: medium

**B3. Three Now Playing designs don't fit the smallest window with their defaults**
At 860 × 540 (Now Playing 860 × 488) `@np-bounds` finds, with each design's default elements
and before any change: Split's artwork reaching ~28 pt into the header and "Up next" ~20 pt
below the window; Big artwork's artwork under the header and its transport cut off at the
bottom; Card reaching under the header and its volume row below the window (the With queue
list also runs past the bottom; it isn't probed). The per-view elements leave untouched
designs exactly as they were (`feat/np-elements`); a customized design already lets its
artwork give way (`MusicApp::np_fit_art`) — the same could apply to the defaults, at the cost
of changing how they look on short windows. · Size: small · Priority: low

## 2. Unverified / needs real-world testing

The code below works in unit tests, fixtures, scripts or fake servers, but nobody has run it
against the real service or device yet.

**U1. Google sign-in and the signed-in features**
Cookie sign-in, library (including the Podcasts tab), history, likes, subscriptions, playlist
editing, Save to library and playlist cover upload were checked against fixtures only.
Picking a Google account of a multi-account login (Settings → Account; probing
`account/account_menu` per `X-Goog-AuthUser`) was checked against a fake server only: still
to confirm what Google answers for an index the login doesn't hold (expected: an error;
a fallback to account 0 is handled too) and that a two-account browser cookie switches. These
are the features users will notice first. Details: [README: Library, account, downloads, local
files](../README.md#library-account-downloads-local-files), [Content
round](../README.md#content-round-video-types-podcasts-long-albums-dns-over-https-covers),
[TESTING.md 5.7](TESTING.md#57-playlist-covers-signed-in-untested-so-far),
`crates/music-core/src/innertube/account.rs`. · Size: medium · Priority: high

**U1a. Keeping the YouTube session alive**
`Set-Cookie` rotation, the silent renewal through the sign-in web view and the "sign-in
expired" flow were checked against fake servers and unit tests only. Still to confirm with a
real account: that InnerTube responses carry rotating `Set-Cookie` lines at all (Google may
rotate only through `accounts.google.com/RotateCookies`, which the page's script calls), and
that loading music.youtube.com hidden on the persistent profile renews an expired session
(`LOGGED_IN` flag, cookies). Deferred: calling `RotateCookies` ourselves on a schedule (an
undocumented endpoint, and it rotates `.google.com` cookies the app doesn't keep); a
background renewal on Linux (no sign-in web view there). [TESTING.md
5.8a](TESTING.md#58a-staying-signed-in-windows-first-also-macos),
`crates/music-core/src/innertube/session.rs`, `crates/music-gpui/src/session_keeper.rs`.
· Size: small · Priority: high

**U1b. Player fixes: publishing a real fix**
The signed manifest's fetch, verification, cache and rollback rules are unit-tested against
in-memory sources, and the relay's `--player-fixes` route has an end-to-end test. Both
published paths are live (2026-10-31): `raw.githubusercontent.com/<UPDATE_REPO>/main/packaging/`
and the mirror at `relay.smhcoders.click/player-fixes.json` (byte-identical, refreshed by
`~/cratetune-relay/fetch-player-fixes.sh` on dev.home, hourly by cron). Still to do: publish a real fix (serial 2) and watch a running
app pick it up from each path. Details:
[RELEASING.md](RELEASING.md#player-fixes-packagingplayer-fixesjson). · Size: small ·
Priority: medium

**U1c. visionOS and TV Simply over time and on other networks**
Both were verified on one network in Oct 2026 (visionOS 6/6 songs and TV Simply 5/5, full
length). refryt and Limusic report that networks and regions differ in which anonymous clients
YouTube refuses. The breaker covers a refusal, but whether visionOS URLs keep serving
whole files in 10 MiB ranges, and how often its visitor id needs renewing, has only been seen
over hours, not weeks. · Size: small · Priority: medium

**U2. Physical input: mouse, trackpad, keyboard and media keys**
Every interaction test used synthetic events (`@key`, `@click`, scripts). Still untested by
hand: drag and drop in the queue, volume drag and trackpad scrolling, OS media keys and Control
Center, clicks on the macOS menu bar and the menu-bar item. Details: [README: Measurements (app
shell round)](../README.md#measurements-app-shell-round), [Player bar
redesign](../README.md#player-bar-redesign-progress-styles-backgrounds), [Keyboard shortcuts
and menus](../README.md#keyboard-shortcuts-and-menus). · Size: small · Priority: high

**U3. Non-US keyboard layouts**
Shortcuts and the shortcut editor were only tested with a US layout. Details: [README: Keyboard
shortcuts and menus](../README.md#keyboard-shortcuts-and-menus). · Size: small · Priority: medium

**U4. Last.fm and ListenBrainz scrobbling**
Only the error paths with bogus credentials reached the real APIs. A full Last.fm auth, real
scrobbles and listens, and custom scrobble rules are untested. Details: [README: Measurements
(previous round)](../README.md#measurements-previous-round-queue-media-controls-eq-scrobbling),
[Player UI round](../README.md#player-ui-round-verification). · Size: small · Priority: medium

**U5. Discord Rich Presence**
Never run against a real Discord client. Details: [README: Player UI
round](../README.md#player-ui-round-verification). · Size: small · Priority: low

**U6. Spotify sign-in and playlist import**
There was no developer Client ID to test with. The code follows the documented Web API,
including the 2026 `/playlists/{id}/items` rename with a fallback to `/tracks`. Details:
[README: Integrations](../README.md#integrations-sponsorblock-music-together-playlist-import--export),
`crates/music-core/src/spotify.rs`. · Size: small · Priority: medium

**U7. Lyrics keys and translation: Paxsenix, BetterLyrics, AI translation, Google Translate**
API keys were never used against the live services. AI translation was only tested against a
local fake server. Google's free endpoint rate-limited the test IP, so a successful Google
translation was never seen. Details: [README: Lyrics round](../README.md#lyrics-round-verification),
[Player UI round](../README.md#player-ui-round-verification). · Size: small · Priority: low

**U8. Chromecast on real devices**
Only `examples/fake_cast_receiver.rs` was used. Still unknown: how a real receiver fetches the
stream, whether it plays Opus-in-WebM, and the TLS handshake with a real device certificate.
Details: [README: Integrations round 2](../README.md#integrations-round-2-relay-host-transfer-chromecast-ai-filter-potoken).
· Size: medium · Priority: medium

**U9. Song recognition from the microphone**
Recognition from WAV clips and the live Shazam endpoint work. A real microphone recording and
the macOS permission prompt were never triggered (the capture path is the example's `--mic`).
Details: [README: Release round](../README.md#release-round-recognition-onboarding-packaging).
· Size: small · Priority: medium

**U10. Listen Together across real machines and networks**
All tests ran on one machine with demo clocks. The relay behind a TLS reverse proxy now works
(two instances on one Mac through `wss://relay.smhcoders.click` with Caddy, joining by room
code), but both ran on the same home network. Untested: two machines, guests on a different
network (e.g. a phone hotspot), a firewall prompt, real audio on both sides, a host transfer
between machines. Room codes exist only for relayed sessions (a LAN session has a link only). Details: [README: Integrations
round 2](../README.md#integrations-round-2-relay-host-transfer-chromecast-ai-filter-potoken),
[Relay server](../README.md#relay-server-music-relay). · Size: medium · Priority: medium

**U11. 120 Hz displays**
Animation pacing and the cached Now Playing regions were only seen at 60 Hz. Details: [README:
Now Playing round](../README.md#now-playing-round-cpu-designs-lyrics-cards). · Size: small ·
Priority: low

**U12. AI content filter with a real LLM endpoint**
Only stub servers were used. Details: [README: Integrations
round 2](../README.md#integrations-round-2-relay-host-transfer-chromecast-ai-filter-potoken).
· Size: small · Priority: low

**U13. Provider modules: a real third-party provider and keychain secrets**
Only the bundled test module (`echo`) was used, with the file secret store. The "Install from
file…" picker was also never used on screen. Details: [README: Provider
modules](../README.md#provider-modules-arch). · Size: small · Priority: low

**U14. macOS file dialogs and window behaviour**
Not tested through the real panels: settings, theme and profile export and import, and lyrics
card "Save image…". Also untested: pasting a copied card into another app, and the mini player
staying above other apps. The same code paths ran through script actions. Details: [README:
Theming round](../README.md#theming-round-customize-theme-dynamic-colours-profiles-downloads),
[Now Playing round](../README.md#now-playing-round-cpu-designs-lyrics-cards). · Size: small ·
Priority: low

**U15. Smaller edge paths**
Not yet tested:
- Quad9 DNS-over-HTTPS, and DoH through a proxy.
- Downloading a playlist of more than 100 songs (load all pages, then download).
- Removing a song from downloads when it is unliked mid-download.
- The output-device menu with a second device.
- Auto-skip after a real load error.
- Duets and background vocals on screen (covered only by a unit test).

Details: the "Not verified" paragraphs of the [Content
round](../README.md#content-round-video-types-podcasts-long-albums-dns-over-https-covers),
[Theming round](../README.md#theming-round-customize-theme-dynamic-colours-profiles-downloads)
and [Player UI round](../README.md#player-ui-round-verification). · Size: small · Priority: low

**U16. Automatic sync and per-song likes against a real account**
The sync triggers, throttle and guard (`youtube_sync.rs`), the liked-songs rules, the
offline rating queue and `like/dislike` were checked with unit tests, fixtures and loopback
fakes only. To confirm with a real account: (1) a song liked on the phone turns liked here
on play (`next` → `playerOverlays…likeButtonRenderer.likeStatus` = `LIKE` when signed in);
(2) whether WEB_REMIX `next` carries `responseContext…GFEEDBACK logged_in` (without it,
"neither" is ignored and un-likes made elsewhere wait for the next sync); (3) whether
queue rows of a signed-in radio carry `menu…likeButtonRenderer` (saves requests); (4)
`like/dislike` shows the dislike on YouTube Music and the song stays out of the account's
radio there; (5) a like made offline arrives after reconnecting; (6) a sync of a few
thousand liked songs (60-page cap) and its unlike guard. `authed/next_liked.json` is
hand-built from the recorded anonymous `next.json`. Details: [README: Account sync, likes
and dislikes](../README.md#library-account-downloads-local-files). · Size: small ·
Priority: high

**U17. Several accounts, browser sign-in and YouTube history against real services**
Built in `feat/accounts-plus` and tested with fake cookies, a loopback server and fixture
cookie databases only. To confirm: (1) adding a second Google login through the sign-in
window (its own profile) and switching back and forth: sessions, Home and the library follow,
and each account's background renewal uses its own profile; (2) "Sign in from your browser"
with real Chrome / Edge / Brave / Arc / Vivaldi / Opera / Chromium profiles on macOS
(Keychain prompt), Firefox everywhere, Safari with Full Disk Access, Linux with GNOME
Keyring and KWallet, and Windows Chrome with app-bound encryption (`v20`, expected to be
refused with the explanation); (3) that YouTube files the reported plays
(`videostatsPlaybackUrl` / `videostatsWatchtimeUrl`) into the account's history and they
appear on the phone, and whether the `player` request needs the player's
`signatureTimestamp` to return `playbackTracking` (none is sent today); (4) whether
`FEmusic_history` entries of episodes carry `startTimeSeconds` / a progress percentage for
the "Jump back in" card. Details: [README: Several accounts, browser sign-in, YouTube
history](../README.md#several-accounts-browser-sign-in-youtube-history). · Size: small ·
Priority: high

**U20. Look round on Windows, Linux and real hardware**
Checked on macOS only (unit tests, scripts, offscreen screenshots, window captures of the
blur): (1) the window materials on real desktops — Windows 10 (acrylic only; Mica hidden
below build 22621) and Windows 11 (acrylic, Mica, Mica Alt, with DirectComposition and
with `disable_direct_composition`), KDE Plasma on Wayland (blur), GNOME / Sway / X11 with a
compositor (see-through) and without one; (2) the Windows window icon (`WM_SETICON` from
PNG data through `CreateIconFromResourceEx`) on the title bar, Alt+Tab and the taskbar
button, and the X11 icon at the next start; (3) theme-file watching on Windows
(`ReadDirectoryChangesW`) and Linux (inotify) with editors that save through a temp file
and rename; (4) Ctrl + wheel zoom with real mice and touchpads on Windows / Linux (scripts
dispatch synthetic events); (5) React to the music by ear and eye on real music (only
the envelope's tests and frame counts were checked). Details: [README: Look
round](../README.md#look-round-theme-files-see-through-window-music-reactive-look-zoom-app-icon).
· Size: small · Priority: medium

**U24. Page tabs (`feat/ui-tabs`) on real systems**
Checked with unit tests, scripts (`@tab…`, synthetic ⌘ / Ctrl keys through GPUI's key
dispatch), `scripts/smoke-pages.sh`, offscreen screenshots and `@mem` on macOS only: (1) a
real mouse: ⌘-click / Ctrl+click on cards, middle-click on a tab, dragging tabs (GPUI's drag
threshold vs a click), the hover-only × of background tabs; (2) Ctrl+Tab / Ctrl+Shift+Tab on
macOS with a real keyboard (AppKit may take Ctrl+Tab for focus movement in some setups) and
⌘W / Ctrl+W with a menu or dialog open; (3) Windows and Linux: Ctrl+1…9 passing on to Home /
Explore / Library with one tab, Ctrl+W not closing the window, the strip under the old header
with the system title bar; (4) the macOS menu bar's key equivalents (⌘T / ⌘W) with one tab
(GPUI handles the key first; the menu item then runs an action that passes); (5) restoring
tabs after a crash (they are only saved when the app quits); (6) many tabs on a narrow
window (the strip scrolls sideways; the tabs shrink to 96 px first). · Size: small ·
Priority: medium

**U23. Light mode and layout round (`feat/light-look`) on Windows, Linux and real hardware**
Checked on macOS only (unit tests, scripts, offscreen screenshots): (1) *Follow system* on
Windows (`AppsUseLightTheme`, live switch through `WM_SETTINGCHANGE`) and Linux (the XDG
desktop portal's `color-scheme` on GNOME / KDE; desktops without the portal stay dark),
and a live macOS switch with a real window (scripts flip it through
`@system-appearance`); (2) the translucent sidebar on Windows 11 (Mica), Windows 10
(acrylic) and KDE Plasma on Wayland, with the readable floor on light and dark desktops;
(3) the macOS / Windows window-button styles on the other systems: the drawn circles
occluding the Windows caption's drag area, double-click / snap still working, hiding the
traffic lights on macOS; (4) KDE's `AnimationDurationFactor` on a real Plasma session;
(5) the smooth-wheel setting with real mice on each system; (6) a real Matugen run
writing into the themes folder; (7) fonts from files through DirectWrite / fontconfig
(only CoreText was used). Details: [README: Light mode and
layout](../README.md#light-mode-and-layout-round). · Size: small · Priority: medium

**U26. Player UI round (`feat/np-mini-plus`) on Windows, Linux and with real input**
Checked on macOS with scripts, synthetic events and offscreen screenshots: (1) the mini
player's pin on Windows (topmost on / off by reopening) and Linux (GPUI's floating window
kind under X11 / Wayland compositors), and the corner anchoring there (Wayland ignores
positions; Windows' and X11's frame offsets untested); (2) the gestures with a real mouse
and trackpad (artwork click / wheel, the empty-space click beside every design, the heart's
pop), and the arrow keys with a real keyboard while menus or the lyrics card are open; (3)
"Open Now Playing when playback starts" with Cast, Music Together and media keys starting
playback; (4) the "∞" after a restart (queue item ids are per session, the marks go) and with
shuffle; (5) the compact bar on Windows / Linux title-bar setups and at zoom levels; (6) the
ring and the spinning record on a 120 Hz display, on Intel Macs and integrated GPUs
(cost measured on an M4 only), and the turned labels' sharpness at 3× scale; (7) podcast
episodes from real searches (the bar's skips were shown with an id played as an episode).
Details: [README: Player UI round](../README.md#player-ui-round-mini-player-gestures-podcasts-spinning-record).
· Size: small · Priority: medium

**U22. Music videos against real accounts and long sessions**
Songs show their music video only through the pairs YouTube Music sends signed in
(`next`'s `counterpart` rows). That path is tested on a hand-built response shaped like the
recorded one Limusic keeps, never against a real signed-in account; neither is the
`segmentMap` timing on a real song (a video's intro, a break in the middle). Also unverified:
URL renewal after a video has played for more than its URL's ~6 h, the TV / web clients for
video (visionOS served every video so far), 60 fps-only videos, and theater mode with a
physical pointer and on a second display. Details: [README: Music videos and theater
mode](../README.md#music-videos-and-theater-mode). · Size: small · Priority: medium

**U18. Queue / selection round (`feat/queue-ux`) on real systems**
Checked with unit tests, scripts and offscreen screenshots on macOS only: (1) the in-app
log's stderr capture on Windows (`SetStdHandle` to a pipe; release builds without a
console, and with `MUSIC_CONSOLE=1`) and on Linux; (2) the ALSA device filter against real
Linux machines (PipeWire, PulseAudio-only, plain ALSA, USB DACs, HDMI) and the device list
on Windows (WASAPI names); (3) "Suggestions need my approval" with an ArchiveTune guest or
host (the new `suggestion_status` message must be skipped there, as our decoder does);
(4) ⌘-click / Shift-click and ⌘A with a real mouse and keyboard on each system (scripts
dispatch synthetic events), Ctrl-click on Windows / Linux; (5) continuing a queue tab while
casting (the seek to the saved position isn't sent to a Cast session). Details: [README:
Queue round](../README.md#queue-round-queue-parts-and-tabs-multi-select-devices-logs-suggestions).
· Size: small · Priority: medium

**U19. Now Playing extras on real systems**
Checked on macOS with unit tests, scripts and offscreen screenshots only: (1) the reverb by
ear (it was only measured on buffers: silence, stability, decay order, pre-delay, no
subnormals) — whether the rooms sound right, and the level at a high wet mix (it can
exceed 0 dBFS on loud masters; there is no limiter); (2) the mini player layouts on Windows
(topmost, own close strip) and Linux, the turntable arm's position on a Retina vs a 1×
screen, reopening on a layout change with a real mouse; (3) the ambient lights on a 120 Hz
display. · Size: small · Priority: low

**U21. Device hand-off (`feat/device-handoff`) across real machines and networks**
Checked with in-process tests (pairing, take-over, unknown peer refused, all on localhost
without a relay), a local `iroh-relay` (two nodes that only know each other's relay URL), and
two app instances on one Mac (mDNS pairing by code, Devices menu, Continue here, Play on, the
launch offer). Not yet: (1) two real computers on one Wi-Fi (mDNS through a real access point;
macOS's "allow incoming connections" / local-network prompt on a signed build); (2) two
computers on different networks through `https://relay.smhcoders.click` once the coordinator
has deployed `deploy/iroh-relay/` and Caddy routes `/relay`, `/ping`, `/generate_204`
(direct paths via hole punching without QUIC address discovery; UPnP/NAT-PMP mappings);
(3) Windows and Linux: mDNS (`swarm-discovery`) next to the Windows firewall and on Linux with
avahi running, the UDP port 42119 fallback, and the keychain for the device key; (4) laptops
sleeping / switching networks mid-session (iroh re-reports its addresses; peers learn them on
the next request); (5) "Keep playing here when I leave" with a real ArchiveTune host on the
phone (host ends the session, guest leaves, kicked). A relay "mailbox" so a device that is
off can still be continued from is not built (both apps must run). · Size: medium ·
Priority: medium

**U25. Sidebar and translucency round (`feat/sidebar-plus`) on Windows, Linux and real accounts**
Checked on macOS with offline fixtures (a signed-in fixture account whose sync brings 13
playlists), unit tests and offscreen renders. Not yet: (1) the sidebar's playlists with a
real YouTube Music account (the sync's new last-to-first order and *Recent* matching YouTube
Music's own order; a library with hundreds of playlists, past the 100-row cap); (2) Windows
11's **Acrylic** (`DWMSBT_TRANSIENTWINDOW` set right after GPUI's Mica) and the tint over
acrylic / Mica on a real desktop, and how DWM greys the backdrop while the window is inactive
(refryt re-sends `WM_NCACTIVATE` for that; not done here); (3) Linux: per-surface opacities
over KDE's blur and over a plain compositor; (4) macOS: the blur strengths by eye (the window
server's `CGSSetWindowBackgroundBlurRadius` returned success on macOS 26.6; the real desktop
wasn't captured, by policy) and the **Vibrant** materials in light and dark mode, on an
older macOS (13–15) too; (5) the drag-and-drop of sidebar entries and playlists with a
trackpad (the scripts and the up / down buttons were used). · Size: small · Priority: medium

**U27. Artist and album links (`feat/entity-links`) against the real service**
The id lookup (`InnerTube::resolve_links`) was checked against recorded responses, a fake
server and the offline fixtures; one live `next` request (anonymous, `hl=en`) was recorded
for `next_song.json`. Not yet: (1) how often radio / history rows really lack ids and how
often `next` fills them (signed in and anonymous; other languages, where the search
fallback's name match may fail on localized names); (2) songs whose `next` answer has no
album (singles, "official audio" videos) and albums whose search top result is a
deluxe / remastered edition (refused unless the title matches exactly); (3) the mini
player's links and right-click menu clicked at all (scripts can't click into the mini
window), and on Windows (topmost window) and Linux (focus moving to the main window);
(4) ⌘-click from the mini player opening a background tab. · Size: small · Priority: medium

**U28. Per-view elements (`feat/np-elements`) with real input and on Windows / Linux**
Checked on macOS with offline fixtures, the demo clock, unit tests, scripted switches
(`@np-elements`, `@mini-elements`), the layout probe (`@np-bounds`: every design with all its
elements at 860 × 540 and the five mini player layouts, no part overlapping or leaving the
window) and offscreen renders. Not yet: (1) a real pointer on the customize panel's
switches, the ⋯ "More" menus and the mini player's right-click menu (the scripts click
through GPUI's dispatch); (2) the mini player's right-click menu and its window reopening
when the tools row goes away, on Windows and Linux (CI only runs the smoke script there);
(3) the header with Cast and devices while really casting / with a paired device (long
"Casting to …" labels clip at 160 pt); (4) the 17 translations of the new strings, written
without native-speaker review. · Size: small · Priority: low

**U29. Listen together modes, native controls and lasting sessions (`feat/together-friends`) on real machines**
Checked on one Mac: unit and localhost tests (intents, doubled skips, newest seek, modes and
their permissions, queue edits per mode, hand-over and fail-over with three members, a late
joiner's position, an older protocol guest, reactions' rate limit, a host's relay link cut at
the TCP level coming back with its guests), three app instances (demo clock, fixtures,
muted, LAN) in Friends and DJ sessions with scripted controls, media-key events, a leave
(hand-over) and a `kill -9` (fail-over), and offscreen renders. Not yet: (1) two or three
real machines, guests on another network, the relay behind TLS with the new reconnect, a
real Wi-Fi drop or sleep / wake; (2) the OS media controls with real hardware keys (the
routing was driven by `@media` events) and the disabled-button tooltips with a real pointer;
(3) the keep-awake on Windows (`SetThreadExecutionState`) and Linux (`systemd-inhibit
--what=idle`, only where it exists), and whether macOS shows the assertion in `pmset -g
assertions` with a signed build; (4) an ArchiveTune phone as a guest of a Friends session
(it should control and add songs, and skip `session_*` messages) and following a hand-over
on the LAN; (5) the friend-group flow (invite with Join, auto-join, live sessions,
`listen_ended`) between two machines with real iroh connectivity; (6) the relay change
(guests of a dropped host hear "Host connection lost") once deployed (until then the app's
own `session_ended` tells a relay's goodbye from a real end); (7) system notifications for a
friend's session (macOS `UNUserNotification` needs a bundled, signed app and the user's
permission; Windows toasts need an AppUserModelID shortcut; Linux could use
`org.freedesktop.Notifications` over D-Bus): in-app notifications only for now; (8) "Continue
on my other device" while staying in a session (hand-off and the session's identity would
need to move together); (9) the new strings in 17 languages, written without native-speaker
review. · Size: medium · Priority: high

## 3. Platform & distribution

**P1. Builds are unsigned**
There is no Apple Developer ID or notarization and no Windows Authenticode signature, so
Gatekeeper and SmartScreen warn on first open. `scripts/bundle-macos.sh` already signs with
hardened runtime when `MACOS_SIGN_IDENTITY` is set. What's missing is a certificate,
notarization in `release.yml`, and Authenticode for the `.exe` and the installer. Details:
[README: Install / build](../README.md#install--build), [USER_GUIDE: Install](USER_GUIDE.md#install).
· Size: medium · Priority: high

**P2. Linux and Windows builds are untested on real desktops**
CI builds them and runs the tests, and nothing more. Untested by hand:
- Windows: media keys (SMTC), Credential Manager, the window handle, Ctrl shortcuts, fonts,
  the folder picker, the resource embedding and the Inno Setup installer. New with the
  Windows polish (built and tested in CI only): the WebView2 sign-in window, the
  notification-area icon, smooth wheel scrolling, the single-instance handoff, the
  mini player's topmost style / drag strip, `MUSIC_CONSOLE`, local-time dates and the
  "Animation effects" setting. Checklist: [TESTING.md 5.10](TESTING.md#510-windows-checklist-for-the-user-after-updating-to-the-windows-polish-build).
- Linux: the tarball, the AppImage and `.desktop` integration.

Details: [TESTING.md 5.8](TESTING.md#58-windows-specific-untested), [README: Release
round](../README.md#release-round-recognition-onboarding-packaging). · Size: medium ·
Priority: high

**P3. PoToken on Windows (WebView2) and Linux (WebKitGTK)**
This code is type-checked only and has never run on those systems. On Linux it is also off by
default (feature `webkitgtk-potoken`). Without it the visionOS and TV clients are used, so full
streams still work, but with two fewer fallbacks (TV Simply and web need a PoToken). Details: [README: Full-length YouTube
streams](../README.md#full-length-youtube-streams-youtube-module),
`crates/music-core/src/youtube/webview2.rs`, `webkitgtk.rs`. · Size: medium · Priority: medium

**P4. The bundle ID is a placeholder (`io.github.moiz-smhcoders.cratetune`)**
Changing the identity in `packaging/app.env` moves the settings folder and keychain entries,
so pick the final ID before many users exist. Details: [README: Install /
build](../README.md#install--build) ("App identity"). · Size: small · Priority: high

**P5. No tray item on Linux**
macOS has the menu-bar item and Windows the notification-area icon (`tray-icon`). Linux would
need GTK or appindicator (`tray-icon`'s Linux backend runs a GTK loop). Details:
`crates/music-gpui/src/tray.rs`. · Size: medium · Priority: low

**P5b. "Sign in with Google…" on Linux**
macOS (WKWebView) and Windows (WebView2) have the sign-in window; Linux has only "Paste
cookie…". A WebKitGTK window would need a GTK main loop on its own thread (as the
WebKitGTK PoToken provider does, behind `webkitgtk-potoken`) plus `libwebkit2gtk-4.1` at
build and run time, which the default Linux build avoids. Details:
`crates/music-gpui/src/login_webview/`. · Size: medium · Priority: low

**P5c. Windows: smaller gaps found in the Windows polish**
* The mini player has its own taskbar button (GPUI's `Floating` kind is a normal app
  window on Windows; a tool window would hide it but also from Alt+Tab).
* Window chrome is the native title bar (light / dark follows Windows, not the app theme);
  a custom title bar like the mini player's strip would match the theme.
* High-DPI and per-monitor scaling are GPUI's (manifest `PerMonitorV2`); not looked at on a
  real 125 % / 150 % screen.
* Smooth wheel scrolling uses GPUI's line deltas; free-spinning wheels and the "one screen
  at a time" setting are handled, but not tried on hardware.
· Size: small · Priority: low

**P6. Self-update: Windows and Linux paths not run on a real system**
Self-update is implemented. On macOS it was tested end to end against a fake release
server: download, SHA-256 check, bundle swap, relaunch and rollback. The Windows paths
(the silent Inno Setup update with `/RELAUNCH=1`, the portable `--apply-update` helper)
and the Linux paths (the AppImage swap, the tarball `bin/` + `share/` swap, the relaunch)
are only unit-tested and type-checked. Also unverified:
* the keychain and microphone prompts after an ad-hoc-signed macOS update;
* App Management on `/Applications` (macOS 13+);
* a download from a real GitHub release with `SHA256SUMS.txt` (the first one will be the
  release after 0.1.0).

0.1.0 users must install the next version by hand once. Details: [README:
Self-update](../README.md#self-update), [RELEASING.md](RELEASING.md). · Size: small ·
Priority: high

**P7. Publish to the package managers (accounts and first submissions)**
The manifests are generated and validated by every release (`packages` and `flatpak` jobs),
but nothing is published yet. Once each, by the maintainer: create the public
`Moiz-SMHcoders/homebrew-tap` repo with `Casks/cratetune.rb`; create
`Moiz-SMHcoders/scoop-bucket` from ScoopInstaller's BucketTemplate with
`bucket/cratetune.json` (keep its Excavator workflow); make an AUR account with an SSH key and
push `cratetune-bin` (and optionally `cratetune`) after `makepkg -si` and namcap, fixing the
`# Maintainer:` line; fork `flathub/flathub`, branch from `new-pr` and open the submission
pull request with the three files from `packaging/flatpak/` (consider the 26.08 runtime the
linter suggests first). After that, each release's `package-manifests` asset is copied into
each channel. Steps: [RELEASING.md](RELEASING.md#package-managers). · Size: small ·
Priority: very low

**P8. Music videos on Windows and Linux machines**
The video decoders for Windows (Media Foundation's H.264 decoder, `video/decode/media_foundation.rs`)
and Linux (OpenH264 built from source, `openh264.rs`) decode the test clip in CI
(`video::decode::tests::decodes_the_clip`, `video::player::tests`) but never ran in the app
on a real desktop: frame pacing, colours (BT.601 / 709 limited range converted on the CPU),
CPU use and the sprite-atlas churn of one `RenderImage` per frame are unmeasured there.
Windows decodes on the CPU: giving the decoder a D3D11 device manager (DXVA) would move it to
the GPU and the colour conversion to a shader. OpenH264 is compiled from source, which Cisco's
patent licence for its binaries doesn't cover; a distribution that cares can build music-core
without its `video` feature (no decoder: the setting hides itself). Details: [README: Music
videos and theater mode](../README.md#music-videos-and-theater-mode). · Size: medium ·
Priority: medium

## 4. Missing features vs ArchiveTune

The README has no full feature-by-feature comparison. These are the gaps it and the code
mention explicitly.

**M2. Screen-reader accessibility and keyboard focus for track rows**
Screen reader support is limited by GPUI. Track rows can't take keyboard focus, so keyboard-only
use stops at the buttons. Details: [USER_GUIDE: Known limitations](USER_GUIDE.md#known-limitations),
[README: Player bar redesign](../README.md#player-bar-redesign-progress-styles-backgrounds).
· Size: large · Priority: medium

**M3. Module extension-compatibility runtime**
`.arch` packages that ship `index.js` (the extension runtime) are refused with
`ARCH_UNSUPPORTED_runtime`. Only the `provider.js` API v1 is supported. Details:
`crates/music-core/src/modules/package.rs`, [README: Provider modules](../README.md#provider-modules-arch).
· Size: large · Priority: low

**M4. Spotify `sp_dc` cookie login (by design, won't do)**
ArchiveTune's cookie login needs a TOTP made from a secret extracted from Spotify's web player,
which isn't a legitimate client flow. CrateTune uses the official Web API with the user's own
Client ID, or an Exportify CSV. Listed so nobody ports it by accident. Details: [README:
Integrations](../README.md#integrations-sponsorblock-music-together-playlist-import--export).
· Size: n/a · Priority: low

**M5. ArchiveTune's blocklist-based AI-music filter (by design, not used)**
ArchiveTune hides AI-generated music using channel blocklists from a third-party list.
CrateTune's AI content filter asks an LLM endpoint instead. Details: [README: Integrations
round 2](../README.md#integrations-round-2-relay-host-transfer-chromecast-ai-filter-potoken).
· Size: medium · Priority: low

Right-to-left UI languages, which ArchiveTune also has, are under [Translations](#7-translations-low-priority).

**M6. Look & motion ideas considered but not built**
Looked at Spotify, Apple Music, YouTube Music, Plexamp and ArchiveTune (app-look round),
then refryt, Limusic, Zuno and Deviload (look round). The light-look round built light mode,
the theme switcher, one-run themes, outlines, fonts from files, the Matugen template, KDE's
animation speed, the translucent sidebar on Windows / Linux, window button styles, top-bar
buttons, song list columns, sidebar modes and the smooth-wheel setting ([README: Light mode
and layout](../README.md#light-mode-and-layout-round)). Left out, with the reason:
* *Card "lift" by moving or scaling tiles on hover, and rows that smoothly expand.* GPUI
  has no transforms on arbitrary subtrees (T3); an offset would be clipped by the shelves'
  horizontal scroll areas, and animating it means frames per hover. Tiles get a raised
  background, a shadow under the art and the play button instead (one render per hover
  change). · Size: small after T3 · Priority: low
* *Blur-based looks* (frosted cards, blurred artwork behind every page, Apple Music's
  animated artwork background app-wide). No backdrop filters in GPUI (T3); a CPU-blurred
  image behind cached content would cost memory per window size. · Size: large ·
  Priority: low
* *Marquee (scrolling) long titles* in rows and the bar. Even hover-only and capped at 30
  fps, a scrolling title redraws its row (or the bar, ~1 ms a frame with the shell cached)
  30 times a second for as long as the pointer rests on it — the bar alone renders once a
  second while playing today (README F4). Not worth that for a title the tooltip / Now
  Playing already shows in full. · Size: small · Priority: low
* *A separate compact list mode.* Customize theme → Density → Compact already gives 50 pt
  rows and tighter paddings everywhere. · Won't do unless asked
* *Scroll fades at list edges* (refryt, recommended with transparency). Needs alpha masks
  (T3). · Size: small after T3 · Priority: low
* *Shortcuts that follow the key position on non-Latin layouts* (Limusic). · Size: medium ·
  Priority: low
* *Fonts added while the app runs*: the fonts folder is read at launch (GPUI can't drop a
  registered font, so a watcher could only add). · Size: small · Priority: low
* *Fake liquid glass* (Deviload's WebGL refraction over a wallpaper). No shaders or
  backdrop filters in GPUI (T3). · Won't do

**M7. Translucent sidebar: the rest of the real-desktop check**
Checked on a macOS desktop in the look round (window captures with `screencapture -l`):
it showed nothing before, because gpui-component's `Root` painted an opaque background
under the whole app; the root is transparent now, the sidebar shows the blurred desktop,
the content area and bar stay opaque, and its opacity is raised until the sidebar's text
stays readable on a light desktop (45 % → about 74 %). Still to do: sample live CPU with
page transitions / hover off and Animations Reduced / Off (that run lost its display
frames), and check Now Playing / dialogs covering it. Details: `look_state.rs`, [README:
App-wide look & motion](../README.md#app-wide-look--motion). · Size: small · Priority: low

**M12. Translucency ideas not built (sidebar-plus round)**
Compared with refryt (one transparency slider, card fills solved to composite at a second
level, a blur switch, scroll-edge fades) and macOS / Windows materials; what was built is in
[README: Sidebar and translucency](../README.md#sidebar-and-translucency-round). Left out:
* *A blur radius on Windows and Linux.* DWM's acrylic / Mica and KWin's blur have fixed
  radii and no API to change them; only macOS's window server takes one. · Won't do
* *Translucent menus, popovers and dialogs.* They are drawn inside the window, over the
  page: with no backdrop filter in GPUI (T3) the page's text would show through them sharp,
  and no opacity keeps that readable. · Size: small after T3 · Priority: low
* *A translucent Now Playing.* Its background is the artwork (a CPU-blurred image or a
  gradient); letting the desktop through puts lyrics over two unrelated pictures. ·
  Won't do
* *Blurred artwork behind pages* (refryt-style frosted cards over a picture). Needs a CPU
  blur per window size and track: at 1440 × 900 pt on a 2× display one RGBA buffer is
  2880 × 1800 × 4 = 20.7 MB, a 40 px blur of it ~60–120 ms on one core per track change or
  resize, held while shown; the GPU path needs backdrop filters (T3). · Size: large ·
  Priority: low
* *Blur strength on "Vibrant".* `NSVisualEffectView`'s materials have a fixed blur; the
  strength applies to "Blurred". · Won't do
* *Scroll-edge fades* (refryt, with transparency). Need alpha masks (T3). · Size: small
  after T3 · Priority: low
* *A sidebar filter field and albums in the sidebar* (Zuno). The section is short (pins,
  a limit, *Show all*, Library for the rest); a filter needs a text input in the rail too.
  · Size: small · Priority: low
* *Virtualized sidebar rows.* The section draws at most 100 rows (the rest is one row that
  opens Library → Playlists) inside the sidebar's one scroll area; a uniform list there
  would need the entries above it in the same list. · Size: small · Priority: low

**M8. Device sync and friend groups: what is left to check, and what was left out**
Built ([README: Sync and friend groups](../README.md#sync-between-devices-and-friend-groups)):
sync of settings, sound settings, likes, local playlists, pins, queue tabs and (optionally)
history between paired devices (`music_core::sync`), and friend groups with invitations, a
recovery phrase, the activity feed and "listen together" (`music_core::friends`). Verified in
process on localhost (relay off) and with app instances on one Mac. Still to do:
* *Real machines and networks:* two Macs on one Wi-Fi, a Mac and a Windows / Linux PC, two
  networks through the relay (sync and friends), a large library (10 000 likes, long
  playlists) through the relay, two computers syncing after days apart. · Size: small ·
  Priority: medium
* *Windows and Linux:* the Friends section, the Together page's friends card, sync applying
  settings (theme, EQ) live. CI builds and tests them; nobody has looked. · Size: small ·
  Priority: medium
* *A mailbox:* sync and friends only work while both apps are open; a relay-side mailbox for
  encrypted changes would let a laptop that was closed catch up from one that is now off. ·
  Size: medium · Priority: low
* *Left out:* per-group sharing (sharing is one switch for all groups), renaming a group in
  the UI (the owner can, in code: `Group::rename`), a history of friends' plays (memory only,
  by design), syncing downloads or local files, syncing the playing queue itself (that is
  hand-off's "Continue here"), Automerge (see `music_core::sync`'s docs for why). · Size:
  small each · Priority: low

**M9. Friend groups with ArchiveTune**
ArchiveTune has no friend groups; a group member on a phone would need ArchiveTune to speak
the `cratetune/friends/1` protocol over iroh. Not ours to change. · Won't do (here)

**M10. Page tabs: what was left out**
Page tabs are built (README: [Page
tabs](../README.md#page-tabs-browser-style-tabs-for-browsing)): a page stack per tab, one
engine and one queue. Not built: *reopen a closed tab* (⌘⇧T is theater mode), *middle-click
on a card opens it in a tab* (⌘-click does), *pinned tabs*, *tabs dragged out into their
own window*, *a tab per queue tab* (deliberately unlinked: one queue plays), *a playing
indicator on the tab showing the playing album / playlist*, and an *Open in new tab* item in
the song menu's *Go to artist / album* (⌘-click on those works). · Size: small · Priority: low

**M11. Now Playing / mini player / sound ideas from Zuno, Limusic, refryt and Deviload not built**
Surveyed for the Now Playing extras round (README: [Now Playing
extras](../README.md#now-playing-extras-round-sound-effects-mini-player-layouts-turntable)); what
was built is listed there. Left out, with the reason:
* *Built in the sound round* (README: [Sound round](../README.md#sound-round-reverb-controls-convolution-rooms-night-mode-presets-eq-curve-volume-curve)):
  reverb fine controls, convolution rooms and your own impulse files, named sound and EQ
  presets, the EQ curve with draggable bands, headroom warning and band names, night mode,
  the perceptual volume curve with its migration. Left from it:
  * *How it all sounds by ear* — the rooms, the fine controls' ranges, the generated
    convolution rooms, night mode's defaults and the curve's feel were checked on buffers
    and numbers only, never listened to (app runs were muted). · Size: small · Priority:
    medium
  * *Bundled recorded impulse responses* (real rooms): only generated ones ship, as no
    CC0 / public-domain recordings of suitable size were vetted; your own file covers it.
    · Size: small · Priority: low
  * *A limiter after night mode / the reverb*: a high wet mix or makeup gain on a loud master
    can still clip (no limiter on the output). · Size: small · Priority: low
  * *Cross-fading between reverb tails* when switching between an algorithmic and a
    convolution room (the old tail stops at once). · Size: small · Priority: low
  * *Moving EQ frequencies / Q on the graph* (it moves gains only; the bands are a fixed
    10-band layout). · Size: medium · Priority: low
  * *Anti-aliased resampling of impulse files* at another rate than the output (cubic
    interpolation now). · Size: small · Priority: low
* *Mini player skins that need shaped or transparent windows or constant motion*: Zuno's
  Classic capsule (grows on hover, clicks pass through), Cassette (turning spools), Y2K
  (gel shape, LCD meter). (Deviload's spinning picture disc is built: "Spin the record",
  README: Player UI round.) · Size: medium · Priority: low
* *Not ours / won't do*: theater mode, auto-hiding controls, cinema, the ambient light around
  music videos and the song / video switch (the music-video work); a translucent blurred
  window (refryt; the look-themes work); a slow drift of the lyrics backdrop and an app-wide
  wash that pulses with the audio (continuous frames); a gapless switch (always gapless
  without a crossfade); volume above 100 % (clips); a phone remote with a QR code and a
  sidebar "now playing" flip card (Deviload; outside Now Playing).

**M13. Next round, picked from the competitor audit (2026-11-04)**
Compared with YouTube Music, Spotify, Apple Music and ArchiveTune; chosen to build next:
* *Copy link / Share* for songs, albums, playlists and artists (YouTube Music URLs). · Size:
  small · Priority: high
* *Open pasted or dropped YouTube / YouTube Music links* (search box, window drop; the
  `youtube_video_id` parser exists, only import uses it). · Size: small · Priority: high
* *"Already in this playlist" warning* on Add to playlist. · Size: small · Priority: medium
* *Smart playlists*: rules over the local library (most played, recently added, liked and
  not played lately…), updated live. · Size: medium · Priority: medium
* *Song credits and a song-details dialog* (writers, producers, label where InnerTube has
  them; format, bitrate, source). · Size: small · Priority: medium
* *Smart downloads and an explicit offline mode* (keep recent likes / favourites
  downloaded; browse only what is on disk). · Size: small–medium · Priority: medium
Also in the audit, not picked yet: a `cratetune://` URL scheme, system notifications on
track change, global hotkeys, launch at login, a playlist privacy / description dialog,
podcast resume markers, playlist folders, AI prompt playlists, keyboard focus for track rows.

**M14. Material 3 style: steps 2 and 3 (player screens, motion)**
Step 1 (`feat/material-style`, `m3.rs`) gives the main window ArchiveTune's colours, shapes,
type, navigation, chips, buttons and switches. Still CrateTune-styled in Material 3:
**Now Playing and the mini player** (ArchiveTune: mini player 70 high on
`surfaceContainerHigh`, 32 corners, a 52 px wavy circular progress ring round a 42 px round
cover, transport buttons 48 with the primary one on `primary`; full player hero with a
filled 56-high pill Play and 52 px tonal round Shuffle; its **wavy progress bar**: a 6 px
wave while playing, flat 3 px when paused, no thumb, inactive track 22 % of the active
colour), the player bar as a floating 28–32 px rounded bar, the settings rows' grouped
corners (28 outer / 6 inner, 2 px gaps), menus as bottom-sheet-like 24-corner panels,
Material sliders (gpui-component's slider is only recoloured) and a bundled Material font
(ArchiveTune ships Poppins, OFL, 158 KB). **Motion** (step 3): M3 emphasized easing
`cubic-bezier(0.2, 0, 0, 1)` and durations (short 100–200 ms, medium 250–400, long 450–600)
for the sidebar slide, page transitions and the colour cross-fade; the rail's pill growing
from its centre; the switch thumb growing 16 → 24 → 28 px when pressed. Rail ↔ full sidebar
currently jumps vertically at the end of the slide in Material 3, since the rail's entries
are taller. · Size: large · Priority: medium

## 5. Performance ideas

**F1. What is left of the footprint: window drawables and the decoded copies**
Round 3 found where the graphics memory goes (macOS, fixture Home at 1200 × 768 pt on a 2x
display, ~176 MB footprint): three window drawables of 14 MB each (GPUI's Metal layer keeps
`maximumDrawableCount` 3), a path texture of the window's size (14 MB, while paths are
drawn), the sprite atlas (4 MB textures; ~30 MB for 60 cards) and GPUI's decoded CPU copy
of every image drawn (as large as its atlas tile). Fixed in that round: the atlas kept
growing with Now Playing open (+95–106 MB over 30 songs; etagere's bucketed allocator,
used by GPUI on every platform, reuses a freed tile only once its whole bucket is free), so
the app now empties and refills the atlases (`ArtworkCache::trim_atlas`); a dropped track's
backdrop and glows, and replaced lyrics-card previews, were never freed from the atlas.
Left: two drawables instead of three would save 14 MB per window (a GPUI setting; risks
uneven frames on 120 Hz displays, not tried); the decoded copy could go once uploaded
(needs GPUI support). Details: [README: Performance round
3](../README.md#performance-round-3-memory-artwork-cpu), `components/artwork.rs`,
`crates/music-gpui/src/memory.rs`. · Size: medium · Priority: low

**F7. An idle window still wakes the app 60 times a second**
GPUI runs its display link (macOS `CVDisplayLink`) at the display's rate whenever the main
window is visible and not covered, also when nothing changes and no frame is drawn: an idle,
visible window measured 60–74 interrupt wake-ups per second against 11–15 hidden (M4,
round 4; the app's own 250 ms poll now backs off to 2 s while idle, which is most of what is
left when hidden). Pausing the link after a few idle frames and restarting it on the next
`request_frame` / input would need GPUI (or a patch to its `MacWindow`). Details: [README:
Performance round 4](../README.md#performance-round-4-idle-poll-thumbnails-off-screen-downloads).
· Size: medium (upstream) · Priority: low

## 6. Technical debt

**T1. Vendored `opus-decoder`**
`vendor/opus-decoder` is a copy of 0.1.1 with two patches: an FFT-based inverse MDCT, and the
removal of debug-log file opens. Drop it once upstream releases both fixes. Also, dev builds
turn off overflow checks for this crate because its CELT shifts overflow on real streams. That
belongs upstream too. Details: `vendor/opus-decoder/VENDORED.md`, workspace `Cargo.toml`.
· Size: small · Priority: low

**T2. GPUI version pinning**
`gpui-component =0.8.1` pins the `gpui-pre =0.3.10` snapshot, so GPUI fixes only arrive with a
gpui-component upgrade. The Hindi wrapping fix (L2) and RTL support (L3) depend on this, and
patching it locally would mean vendoring GPUI. Details: `crates/music-gpui/Cargo.toml`,
[README: History](../README.md#history-benchmark-rounds-condensed). · Size: large · Priority: medium

**T3. Work-arounds for missing GPUI rendering features**
GPUI has no transforms on arbitrary subtrees, layer opacity, blur or backdrop filters,
alpha or gradient masks, or radial gradients. The app works around this with CPU pre-rendering
(blurred backdrops, glow images) and custom elements. Revisit after a GPUI upgrade. Details:
[README: History](../README.md#history-benchmark-rounds-condensed), [Now Playing
round](../README.md#now-playing-round-cpu-designs-lyrics-cards). · Size: large · Priority: low

**T4. YouTube stream access is fragile**
Full streams depend on YouTube's current client behaviour (visionOS, TV, TV Simply + PoToken,
web + PoToken, and the `n`/signature solver from yt-dlp/ejs 0.8.0). Now a broken
route costs at most three songs before the circuit breaker skips it. A failed solve refetches
`player.js` once, and the signed player fixes (`packaging/player-fixes.json`) can change client
versions, order and player pins without a release. A change that needs code (a new request
shape, a solver update) still needs an app update, and the preview is the last resort. Keep the
vendored solver current, run the live examples (`youtube -- auto`), and publish player fixes
([RELEASING.md](RELEASING.md#player-fixes-packagingplayer-fixesjson)) when a client version
rotates. Details: [README: Full-length YouTube
streams](../README.md#full-length-youtube-streams-youtube-module). · Size: medium (ongoing) ·
Priority: medium

## 7. Translations (low priority)

> **Not a priority.** The owner finds English good enough for personal use. Pick these up
> only when everything above that matters is done, or when a native speaker volunteers.

**L1. Native-speaker review of the 17 non-English locales**
The catalogs were never reviewed by native speakers, and screenshots covered only five locales
(de, ru, ja, zh-CN, hi) plus spot checks. Details: [README: Translations (UI
languages)](../README.md#translations-ui-languages). · Size: medium · Priority: low

**L2. Hindi (Devanagari) line wrapping in GPUI**
GPUI's `LineWrapper::is_word_char` lacks the Devanagari block, so wrapped Hindi can break
inside a word. Width sums can also cut a final mark (ं) on a few gpui-component buttons. The
upstream fix is one range in `is_word_char`, but applying it here means vendoring or patching
GPUI (see T2). Details: [README: Translations](../README.md#translations-ui-languages) ("Hindi
caveat"). · Size: medium · Priority: low

**L3. Right-to-left languages (Arabic, Persian, Hebrew)**
ArchiveTune ships them. GPUI shapes RTL text but can't right-align it or mirror the layout, so
they're left out. Once GPUI supports this, adding them is a catalog and `plural.rs` change.
Details: [README: Translations](../README.md#translations-ui-languages). · Size: large ·
Priority: low

**L4. Texts that stay in English**
Some texts stay English in every language: messages from the engine or servers, the default
Discord activity text, the input fields' right-click menu (in most languages), and module
names and settings. Details: [USER_GUIDE: Known limitations](USER_GUIDE.md#known-limitations).
· Size: medium · Priority: low

**L5. Language detection and the menu bar after a switch**
System-language detection on Windows and Linux never ran; only the macOS path was tested. The
macOS menu bar was also never checked on screen after a live language switch. Details: [README:
Translations](../README.md#translations-ui-languages). · Size: small · Priority: low
