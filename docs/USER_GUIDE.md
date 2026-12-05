# User guide

CrateTune is a native desktop player for YouTube Music on
macOS, Windows and Linux. It is free software (GPL-3.0) and not affiliated with YouTube,
Google or Shazam.

* [Install](#install)
* [First start](#first-start)
* [Finding music](#finding-music)
* [Playing](#playing)
* [Now Playing and lyrics](#now-playing-and-lyrics)
* [Recognize music](#recognize-music)
* [Library](#library)
* [Your own music files](#your-own-music-files)
* [Signing in](#signing-in)
* [Settings](#settings)
* [Themes and profiles](#themes-and-profiles)
* [Keyboard shortcuts](#keyboard-shortcuts)
* [Modules](#modules)
* [Listen together](#listen-together)
* [Continue on another device](#continue-on-another-device)
* [Friend groups](#friend-groups)
* [Cast to a TV or speaker](#cast-to-a-tv-or-speaker)
* [AI content filter](#ai-content-filter)
* [Updates](#updates)
* [Privacy](#privacy)
* [Known limitations](#known-limitations)
* [Troubleshooting](#troubleshooting)

## Install

**macOS (11 Big Sur or later).** Open the `.dmg` and drag the app to Applications.
Builds that aren't signed with a Developer ID (the default, including the GitHub
releases for now) are refused by Gatekeeper on first open ("Apple could not verify…"):
click **Done**, then System Settings → Privacy & Security → **Open Anyway** (on macOS 14
and earlier, right-click the app → **Open** also works). Or, in Terminal:
`xattr -dr com.apple.quarantine /Applications/CrateTune.app`. The first time you
recognize a song, macOS asks for microphone access.

**Windows 10/11 (x64).** Run the `…-setup.exe` (installs for the current user, no admin
rights) or unpack the `.zip` anywhere and start the `.exe`. SmartScreen may warn about an
unsigned download: **More info → Run anyway**.

**Linux (x86_64).** Either the AppImage (`chmod +x …AppImage` and run it) or the
`.tar.gz`: unpack it and run `./install.sh` (installs into `~/.local`; `PREFIX=/usr/local
sudo ./install.sh` for everyone). The app needs a Vulkan driver, Wayland or X11,
fontconfig, ALSA and D-Bus (all standard on desktop distributions).

**From source:** see "Install / build" in the [README](../README.md#install--build).

## First start

A short guide opens on the first start: the app's language, content language and
country, theme, optional
YouTube Music sign-in, optional music folders, and a note about privacy and previews.
Everything can be skipped (**Skip setup**, or Esc) and changed later in Settings. Open
the guide again from **Settings → About → Show welcome guide**.

## Language

The app is translated into English, Deutsch, Español, Français, Italiano, Nederlands,
Polski, Português (Brasil), Русский, Українська, Türkçe, Bahasa Indonesia, Tiếng Việt,
日本語, 한국어, 简体中文, 繁體中文 and हिन्दी. By default it follows your system's
preferred languages (macOS: System Settings → General → Language & Region; Windows: the
display language; Linux: `LANGUAGE` / `LANG`), falling back to English. Pick another one
in **Settings → Appearance → Interface language** (or on the guide's first page); the
switch is immediate, menus included. Dates, counts ("1 song" / "5 songs") and number
grouping follow the language; playback times stay `m:ss`.

The language of titles, shelves and search results comes from YouTube Music and is a
separate setting (**Content & region → Content language**). On a fresh install it starts
in the app's language and your system's region.

## The top bar

![The top bar](screenshots/titlebar-signed-in.png)

Across the top of the window, left to right:

* **⋯** — Settings, Keyboard shortcuts, Check for Updates, About and Quit (on a Mac also
  in the menu bar).
* **← →** — back and forward (⌘[ / ⌘], or the mouse's back / forward buttons).
* **Home** and the **search field** in the middle (⌘F jumps to it).
* **Your account** on the right: your name, **Account settings**, **Sync now** and **Sign
  out**; when you aren't signed in, **Sign in** (it opens Settings → Account).
* **Window buttons.** On a Mac the usual red / yellow / green buttons sit at the left of
  the bar (in full screen they hide). On Windows: minimise, maximise / restore and close at
  the right; hover maximise for the Windows 11 snap layouts. On Linux: round buttons at the
  right when your desktop lets apps draw their own title bar.

Drag the empty part of the bar to move the window; double-click it to maximise (on a Mac,
what System Settings → Desktop & Dock says for a title bar double-click). The bar stays
above Now Playing, so the window buttons are always there (in full screen Now Playing fills
the whole window).

Prefer the system's title bar? **Settings → Appearance → Window → Use the system title
bar** brings back the operating system's title bar with back, forward and search above the
page. It takes effect the next time the app starts; **Restart now** does it right away.

## Tabs

![Page tabs under the top bar](screenshots/page-tabs.png)

Browse several pages side by side, like in a web browser. Each tab keeps its own back /
forward history and where you scrolled; the music is the same in every tab (one player,
one queue — switching tabs never changes what plays).

* **Open a tab:** **⌘T** (Windows / Linux: **Ctrl+T**) opens Home in a new tab. **⌘-click**
  (Ctrl+click) an album, artist, playlist or podcast card, an artist or album link, a
  "See all" or a sidebar entry to open it in a tab in the background; **⌘⇧-click**
  (Ctrl+Shift+click) opens it and shows it. A card's right-click menu has **Open in new
  tab**.
* **The tab bar** appears under the top bar as soon as a second tab is open. Click a tab
  to show it, **×** or a **middle-click** closes it, drag a tab to move it. Right-click a
  tab for **New tab**, **Duplicate tab**, **Close tab** and **Close other tabs**. Up to 12
  tabs can be open.
* **Keys:** ⌘W / Ctrl+W closes the tab, **Ctrl+Tab** / **Ctrl+Shift+Tab** go to the next /
  previous one, **⌘1…⌘8** (Ctrl+1…8) to that tab and **⌘9** (Ctrl+9) to the last. While
  only one tab is open, ⌘1 / ⌘2 / ⌘3 still go to Home / Explore / Library.
* **Settings → Appearance → Page tabs:** **Show tabs** (on) turns the feature off
  entirely; **Restore tabs at start** (off) reopens your tabs, with their history, the
  next time you start the app.

Tabs only hold pages you browse. Not to be confused with **queue tabs** in the queue panel,
which keep separate queues (see [Playing](#playing)).

## Finding music

* **Search** (⌘F, the field in the top bar): type to get suggestions (songs, artists, albums) and recent searches;
  ↑/↓ and Enter pick one. The search page has an **All** overview and tabs for songs,
  videos, albums, artists, playlists, podcasts and episodes; more results load as you
  scroll. When YouTube corrects a typo, the page says **Showing results for …** with a
  **Search instead for …** link (or **Did you mean …?**); recent searches keep what you
  typed.
* **Home** is made for you, like ArchiveTune's: **Quick picks** (songs related to the
  ones you play most), **Speed dial** (what you pinned with **Pin to speed dial** in a
  right-click menu), **Keep listening**, **Your YouTube playlists** (signed in),
  **Forgotten favourites** (songs you loved and haven't played for a month), **Similar
  to …** rows for artists and songs you play a lot, then YouTube Music's feed with its mood
  chips. Before you have listened to anything, Home shows YouTube Music's quick picks and
  feed for your content language and country. **Refresh** (next to the title) brings new
  picks; Home also refreshes by itself when you open it after 20 minutes. Choose what
  quick picks are based on, their layout, the chips, the tonal backdrop and which sections
  show in **Settings → Content & region → Home**.
  Below your own sections, **From YouTube Music · <country>** marks where YouTube Music's
  feed starts: those shelves (and YouTube's quick picks before you have history) are what
  YouTube Music shows in your **content country and language**. A first run takes the
  country from your system's region (e.g. a Mac set to English (UAE) gets the UAE feed);
  **Change region** opens Settings → Content & region, **Hide** hides the feed (show it
  again under Settings → Content & region → Home → Sections).
* **Rows that scroll sideways** (shelves, quick picks, chips): use the **‹ ›** buttons
  next to a shelf's title, **Shift + mouse wheel** or a sideways trackpad swipe / tilt
  wheel over the row, **drag** the row with the mouse (a click without moving still opens
  or plays the card), or the thin scrollbar that appears under a hovered row. The plain
  wheel scrolls the page.

  ![Quick picks scrolled with ›: both buttons active, the scrollbar under the hovered row](screenshots/shelf-scrolled.png)

  ![Where YouTube Music's feed starts on Home](screenshots/home-from-youtube.png)

* **Explore**, **Charts** (pick a country), **Moods & genres** and **New releases** show
  the rest.
* Artist, album and playlist pages have Play, Shuffle, Radio and Add to queue. Long
  albums (over 200 tracks) load the rest of their tracks automatically.
* **Podcasts**: a show's page (from search, Home or Explore) has its description, Play /
  Shuffle / Add to queue, **Save to library** (signed in) and the episodes with date,
  length and description — more load as you scroll. Click an episode to play it;
  right-click → **Open episode page** for its full description. Saved shows are in
  Library → **Podcasts** (signed in).
* Right-click any song (or use "…") for play next, add to queue, start radio, add to
  playlist, like, download, go to artist / album.

## Playing

* The player bar at the bottom: artwork, title and artist (click to open Now Playing),
  like; shuffle / previous / play / next / repeat with the progress bar below (click or
  drag to seek; hovering shows the time under the pointer; click the time on the right
  to switch between the remaining time and the song's length); lyrics, queue, sleep
  timer, Cast, mini player, Now Playing and the volume on the right (click the speaker
  to mute; scroll over it or the slider to change the volume). In a narrow window the
  less important buttons hide first. Messages such as "Loading…" or a skipped song
  appear under the artist.
* **Artist and album names are links**: click an artist in the player bar, Now Playing,
  the mini player, the queue or any song row (or the album name in a row) to open their
  page; ⌘-click (Ctrl+click on Windows and Linux) opens it in a background tab. With
  several artists, each name is its own link. Right-click the song in the player bar, a
  queue row or the mini player — or use **⋯** at the top of Now Playing — for **Go to
  artist** (one entry per artist) and **Go to album**. Some songs (radio, history) come
  without the page's address: the name dims for a moment while the app looks it up, then
  the page opens; if nothing is found, a message says so.
* **Narrow windows** (under 1000 points wide): the bar collapses — the song gets the
  room, previous / play / next sit beside the queue, Now Playing and mute buttons, and the
  progress is a thin line along the bar's top (hover it for the time, click or drag to
  seek). **⋯ More controls** brings back the full bar until you press it again (**Fewer
  controls**) or quit the app.
* **Podcast episodes** get **15 seconds back** and **15 seconds forward** buttons on
  either side of play, and a **speed** button (0.5× to 2×) in shuffle's place. The keys
  ⇧⌘← / ⇧⌘→ (Ctrl+Shift+← / → on Windows and Linux; changeable) jump 15 seconds in any
  song. The speed is the app's playback speed (Settings → Playback).
* **Player bar look** (Settings → Appearance → Player bar): progress bar style —
  Standard, Thick, Simple, **Wavy** (an animated wave), **Equalizer** (bars that move
  with the music) or **Waveform** (the song's loudness shape as bars, like SoundCloud:
  quiet intros are low, choruses tall; it doesn't move, only the played part fills in;
  until the shape is known — the first seconds of a new song — a flat row of low bars
  stands in, then the shape fades in once) — and **Background reacts to playback**: *Artwork glow*, *Dynamic
  gradient* (direction, intensity, optional slow animation) or *Pulse* (follows the
  loudness), dimmed while paused unless you turn that off. Also: show the remaining
  time, scroll to change the volume, the same look in the mini player, and a visualizer
  strip in Now Playing. The bar is static by default; the moving styles use a few
  percent of CPU while music plays and stop when it pauses. Waveform is static too: each
  song is read once in the background (a fraction of a second of CPU) and its shape is
  kept (a few hundred bytes per song), so playing it again costs nothing. The
  **Minimal / Fast** profile switches all of it to the cheapest look.
* **Choose what the bar shows**: right-click the bar (or Settings → Appearance → Player
  bar → *Show on the bar*) and tick or untick like, the source / quality tag, shuffle,
  repeat, the SponsorBlock prompt, the Music Together status, lyrics, **Add to playlist**
  (off at first; a button beside the heart that opens the playlist picker for the
  playing song), queue, sleep timer, Cast, mini player, Now Playing and the volume
  slider. Hidden buttons leave no gap, and the room goes to the next buttons when the
  window is narrow. A Cast session in progress and an armed sleep timer stay visible so
  you can stop them. *Reset* brings back the usual bar. The mini player is not affected:
  it has its own fixed buttons.
* **Change the quality from the bar**: click the tag beside the transport ("YouTube ·
  AAC 128 kbps") and pick Low, Normal or High. The playing song switches at once, from
  the same moment, without a pause (the tag shows a spinner meanwhile); the choice is
  saved just like Settings → Playback → Streaming quality. Your own files and downloads
  keep their format (the menu says so); while casting, it applies from the next song.
* **Queue** (⌥⌘Q): now playing, then **Next in queue** — the songs you added with *Play
  next* or *Add to queue* — and **Next from …** — the rest of the album, playlist, page or
  radio you started — then the history. Your songs always play first: *Add to queue* puts a
  song at the end of *your* part, starting another album keeps them, and clicking a song
  further down doesn't skip them. **Clear** next to a heading empties just that part. Drag
  to reorder (dropped among your songs a song becomes yours), remove with ×. Shuffle (⌘S)
  only mixes the "Next from" part; it and repeat off / all / one (⌘R) are remembered.
* **Queue tabs**: the row of tabs under the queue's header keeps several queues side by
  side ("Main", "Workout", …). **+** starts a new, empty queue; the one that was playing is
  put away, paused where it was. Click another tab to see what's in it and where you left
  it, then **Continue this queue** to play on from there (only one tab plays at a time).
  Right-click a tab to rename or remove it. Tabs are kept when you quit.
* **Radio** plays an endless mix based on a song, artist, album or playlist.
  **Autoplay similar songs** (Settings → Content & region) keeps playing related songs
  when the queue ends; those songs carry a small **∞** in the queue.
* **Mini player** (⇧⌘M): a small window that stays on top; click or drag its progress
  bar to seek, scroll over it to change the volume. On Windows and Linux, drag its top
  strip to move it; × closes it. Five layouts (Settings → Appearance → Mini player →
  **Layout**): **Bar** (artwork, title, controls and progress in a row), **Compact** (a slim
  strip with a hairline of progress at the bottom), **Artwork card** (big square artwork
  with the controls under it), **Lyrics** (the bar plus the line being sung and the next
  one) and **Turntable** (a record with the artwork as its label; the tonearm moves across
  the record as the song plays and lifts off while paused). Each layout has its own window
  size; an open mini player switches at once and stays where it was. Under the controls:
  **shuffle**, **repeat**, the **heart** and the **volume** (the speaker mutes). In its top
  strip: **Up next** (the list button) shows the next songs — on the back of the artwork
  card and the turntable, under the controls in the other layouts (the window grows for
  it; click a song to play it) — and the **pin** keeps the window above other windows or
  lets it behave like an ordinary one (both are also in Settings → Appearance → Mini
  player). When the window changes size it keeps to the screen corner it is nearest to,
  so a mini player parked at the bottom right grows upwards and to the left.
* **Sound effects**: the sliders button in the Now Playing header, or the source / quality
  tag in the bar (its menu), has quick submenus for the **equalizer** presets, the
  **reverb** rooms and the **sound presets**; the button is highlighted while the sound is
  changed. Reverb (Settings → Equalizer): **Small room**, **Hall**, **Plate** or
  **Cathedral**, with a **Wet mix** slider for how much of the room you hear; off by default.
  When you pause, the echo rings out instead of stopping dead. Under the rooms are the
  reverb's **fine controls**: *Length* (0.1–10 s), *Pre-delay* (the gap before the echo,
  0–200 ms), *Brightness*, *Early reflections*, *Width* and *Dry level* (how loud the song
  itself stays). The rooms are presets of these; move one and the reverb shows as *Custom*.
  **Convolution rooms** (*Studio*, *Chamber*, *Church*) put the music in a modelled room
  instead; **Load your own (WAV)…** uses an impulse response file of yours (WAV, FLAC or
  AIFF; mono or stereo; up to 6 s are used) — it is remembered and listed as *Own: name*.
  Convolution rooms use the pre-delay, width and dry level. **Sound presets** set speed,
  pitch, reverb and the equalizer in one click: *Original*, *Slowed + reverb*, *Nightcore*,
  *Practice* (slower, same pitch) and *Concert hall*, plus your own: **Save as preset…**
  keeps the current sound under a name (saving under a name that exists updates it);
  rename or delete the selected one. They are in the Sound menu too. Change anything
  afterwards and the preset shows as *Custom*.
* **Night mode** (Sound menu, or Settings → Equalizer → *Night mode*): a compressor that
  turns loud passages down and raises everything by a makeup gain, so you can listen
  quietly without the loud parts jumping out. Defaults: threshold −24 dB, ratio 3 : 1,
  attack 3 ms, release 250 ms, makeup +6 dB; each has a slider, and *Reset values* puts
  them back. Off by default; off costs nothing.
* **Equalizer extras** (Settings → Equalizer): a **curve** above the sliders shows what the
  ten bands really do together (neighbouring boosts add up); drag a point, or click a
  column, to set that band. Each band has a plain name under its frequency (*Sub*, *Bass*,
  *Punch*, *Warmth*, *Low mids*, *Mids*, *Upper mids*, *Presence*, *Brilliance*, *Air*).
  **Automatic pre-gain** (on by default) lowers the output by the curve's highest boost so
  it can't clip; turn it off for the full level and the line under the curve warns, and the
  part of the curve above 0 dB turns red, when the boosts could clip. **Save as preset…**
  names the current curve; your curves sit beside the built-in presets and in the Sound
  menu.
* **Volume**: the slider follows your ears — its middle is about half as loud (−12 dB), and
  the bottom part gives fine control of quiet levels. A volume saved by an older version
  sounds the same after the update (the slider just sits further right).
* **Sleep timer**: the moon button in the bar — 5 to 60 minutes, end of the song, or a
  custom length.
* **Media keys** and the system's now-playing controls work on all three systems; on
  macOS there is also a menu-bar item, on Windows an icon in the notification area (right
  click: the menu; left click: show the window).
* **Windows / Linux:** the **⋯** button at the right of the header has Settings, Keyboard
  shortcuts, Check for Updates, About and Quit (on macOS they are in the menu bar).
  Starting CrateTune on Windows while it runs brings its window to the front.
* **Mouse wheel** (Windows, Linux): each notch scrolls smoothly (about 3 lines); with
  Motion set to Off it jumps at once. Trackpads scroll as before.

## Now Playing and lyrics

Open with ⌘L or by clicking the bar's title. Nine designs, from the design menu in its
header or Settings → Appearance:

* **Split** — artwork and controls beside the lyrics; **Big artwork** — centered, with the
  current lyric line; **Lyrics first** — lyrics across the screen, controls in a strip;
* **Immersive** — the artwork across the top fading into black, big title, icon controls;
* **Card** — a floating card with the artwork, the audio format and a volume slider;
* **Minimal** — just the title and the time; the window fills with colour as the song plays;
* **Editorial** — two colours from the artwork, a round cover, a large PLAY / PAUSE button;
* **With queue** — artwork and controls beside the next songs (click one to play it);
* **Turntable** — a record with the artwork as its label and a tonearm that follows the
  song (it lifts off while paused), with the title, the line being sung and the controls.

Four backgrounds (blurred artwork, gradient, solid, glow) apply to the designs that don't
bring their own colours (Immersive, Minimal and Editorial do).

**Choose what each design shows**: open the design menu (the layout button in Now
Playing's header) → **Customize this view…**. A panel lists what that design can show, each
with a switch: the artist & album line, "Playing from", the source / quality tag, like,
dislike, shuffle, repeat, previous / next, the seek bar, the times, the volume, the current
lyric line, "Up next", add to playlist, download, and in the header the close button, the
sleep timer, the sound menu, the **⋯** song menu, Cast and devices, a **lyrics** button and a **queue** button
(they show the lyrics or the queue in Now Playing until you close it or press them again),
and the visualizer (when it's on in Settings → Appearance → Player bar). Each design only
lists what fits it and remembers its own choice — a heart on the Turntable doesn't put one on
Big artwork. Changes show at once; **Reset to default** brings back the design's usual look,
which is what every design shows until you change it. Added buttons sit beside the title
where the design has room for them, otherwise in one row under the controls; when the row
runs out of room the rest go into a **⋯** menu at its end, and on a short window the artwork
gets smaller so nothing overlaps. The same switches are in Settings → Appearance → Now
Playing → **Elements** (pick the design first). For the mini player, right-click it (or
Settings → Appearance → Mini player → **Elements**): each layout can show or hide the
artist, the seek bar, the times, previous / next, shuffle, repeat, like, the volume, "Up
next", the close / main-window buttons, and add dislike, add to playlist and download; with
nothing left in the row under the controls, the window gets shorter.

**Gestures**: click the artwork (or the Turntable's record) to play or pause; scroll over
it to change the volume (the level shows over the artwork for a second). The heart pops
when you like a song. Settings → Appearance → Now Playing also has **Open Now Playing when
playback starts** (when you start a song with nothing playing or another one paused — not
when you resume, or when the queue moves on) and **Click the empty space to close Now
Playing** (a click beside the artwork, the controls and the lyrics closes it); both are off
at first.

**Spin the record** (Settings → Appearance → Now Playing; off at first) turns the record of
the Turntable design and of the mini player's turntable while music plays, at 33⅓ rpm,
speeding up on play and slowing down on pause. *Grooves only* turns a light reflection over
the grooves (the label stays still); *The whole record* turns the artwork label too. It isn't
free — the window redraws 20 times a second while it turns: about 3 % more of one CPU core on an M4
Mac with either look — and the whole record keeps up to about 30 MB of turned artwork in
memory while the turntable is on screen. Paused, hidden, or with Animations Reduced or Off,
nothing turns.

**Tall windows**: the Split design puts the artwork, title and controls in a row *above*
the lyrics when the window is about as tall as it is wide, or taller. **Cover above the lyrics** (the
design menu in the header, or Settings → Appearance → Now Playing) chooses *On tall
windows*, *Always* or *Never*.

**Visualizer** (Settings → Appearance → Player bar → *Visualizer in Now Playing*): spectrum
**Bars** along the bottom edge, or **Ambient lights** — three soft lights in the artwork's
colours behind the screen that brighten with the bass, the mids and the highs. In the
**Turntable** design the bars are a **ring around the record** (the bass at the top). They
move only while music plays; at rest the ring is a faint, still dial.

**Full screen**: the full-screen button in the header (four corners, top right) (or ⌃⌘F on macOS, F11 on Windows and Linux)
puts the window in full screen and back; on a Mac that is native full screen, in its own
Space. To have it every time, turn on Settings → Appearance → Now Playing → **Full screen
when Now Playing opens** (also for the lyrics view). Closing Now Playing (Esc, the close
button, ⌘L or going to another page) leaves full screen again, but only when the app
entered it for Now Playing: if the window was already in full screen, it stays. With the
button, the first Esc leaves full screen and the second closes Now Playing; with the
setting, one Esc does both. If you leave full screen yourself (the green button), the app
doesn't put it back. The mini player keeps working on top of the full-screen window.

**Music videos**: turn on Settings → Appearance → Music videos → **Show music videos in the
artwork** and Now Playing shows the song's music video in place of the artwork, muted and in
step with the music (the sound stays the app's own). A video (a music video or an upload)
shows its own picture; a song shows the music video YouTube Music pairs it with, which it only
does for signed-in accounts, so signed out, songs keep their artwork. Where the video has a
scene without the song (an intro, a break) the artwork shows meanwhile. The video button in
the header (a camera) switches back to the artwork until you press it again or quit the app;
the setting is the lasting off switch. **Video quality** (360p, 480p, 720p) is the most that is
fetched: 480p (the default) is sharp at the artwork's size, 720p suits theater mode on a big
screen. A video uses more data than the song alone (about 0.5–2 Mbit/s against 0.13) and
some CPU while it's on screen; with Now Playing closed nothing is fetched or decoded. The
setting is missing where the system has no H.264 decoder (Windows "N" editions without the
Media Feature Pack). Round designs (Editorial) and the mini player keep the artwork.

**Theater mode**: the song filling the window, nothing else — the music video, or the
artwork on its blurred backdrop, with the current lyric line over it. Open it with the
theater button in Now Playing's header (a wide rectangle), View → Theater mode, or **⌘⇧T**
(**Ctrl+Shift+T** on Windows and Linux; changeable in Settings → Keyboard shortcuts). The
controls (leave, title, video, progress, play / pause, previous / next) fade out after three
seconds without moving the pointer while the music plays, and come back when you move it.
**Esc** or the ✕ leaves, back to where you were.

**Lyrics cards**: click the share button above the lyrics, click up to six lines, then
**Create card…**. Pick a background (blurred artwork, album colour, dark, light), the text
alignment and size, square / portrait / story shape and whether the cover shows, then
**Save image…** (PNG) or **Copy image** to paste it elsewhere. Cancel (or Esc) leaves the
selection.

Lyrics come from several providers (word-by-word where available). Click a line to jump
there. After you scroll the lyrics, they stay where you left them for 8 seconds; **Follow
the lyrics** at the bottom brings them back to the line being sung at once. **↑ / ↓** move a
frame over the lines and **Enter** plays from the framed one (changeable in Settings →
Keyboard shortcuts). While the lyrics load, a still outline of lines stands in. **Glow on
the line being sung** (Settings → Lyrics) adds a soft glow in the artwork's colour around
the current line. Songwriter / producer credits that some providers put above the lyrics are left out,
and songs the providers know as instrumentals show no lyrics. Translation (Google or your
own AI endpoint) and romanization (Japanese, Korean, Chinese, Hindi, Cyrillic, …) are in
Settings → Lyrics. A song is translated once per language and kept, so opening it again
doesn't wait for the translator.

**Which lyrics you get.** The fastest, most reliable sources are asked first, all at once
(BetterLyrics, LRCLIB, SimpMusic, …); the others only if those have no good synced lyrics.
Lyrics made for the same recording as the song — within 2 seconds of its length — are
preferred, so a radio edit, extended mix or live version doesn't drift out of step. The
label above the lyrics says where they come from ("Lyrics from LrcLib · Line-synced").
Click it to see **Sources tried**: every source in the order it was asked, what it had
("Word-synced · same length", "Not found", "Slower · stopped", "Not asked", …) and how long it
took. Click another source to use its lyrics for this song instead — the app remembers your
choice for the song; **Automatic (best match)** goes back to the app's pick, and **Search all
sources again** asks everyone again. Both behaviours can be switched off in Settings → Lyrics
→ Providers (*Match the track's exact length*, *Ask sources in waves*).

**Lyrics a little early or late?** For synced lyrics, the **−** and **+** buttons above them
move this song's lyrics 0.1 s earlier or later; the value between them (for example
"+0.3 s") resets it. The nudge is remembered for the song only.

**Kanji in Japanese romanization** need a dictionary: Settings → Lyrics → Romanization →
**Kanji readings** → Download (10.5 MB, about 45 MB on disk; it also starts when you turn
Japanese romanization on). Until it is there, only kana are romanized and kanji stay as
they are. Remove deletes it again.

## Recognize music

**Recognize** in the sidebar (or ⇧⌘R, or View → Recognize Song) listens through the
microphone for about 10 seconds and identifies the song. The result shows title, artist,
album, artwork and links (Shazam, Apple Music, Spotify, YouTube) and searches YouTube
Music for it: **Play**, **Add to queue**, **Radio** or **Search**. Click the button again
(or **Cancel**) to stop listening early.

Recognized songs are kept in a history below (newest first, up to 50); click one to see it
again, × removes it, **Clear** empties the list.

Only an audio fingerprint (frequency peaks, a few hundred bytes) is sent to Shazam's
service — never the recording. If access was denied, **Open privacy settings** jumps to
the system's microphone settings (macOS: System Settings → Privacy & Security →
Microphone).

## Library

Everything is stored locally (SQLite database in the settings folder):

* **Library** — songs you added, liked songs, albums, artists, playlists, downloads and
  local files, with filters, sorting and multi-select (**Select** shows checkboxes).
* **Selecting several songs** works in every song list (library, playlists, albums,
  artists, search results, history, downloads): ⌘-click (Ctrl-click on Windows / Linux) a
  row to add or remove it, Shift-click to select everything from the last row you clicked,
  ⌘A / Ctrl+A to select the whole list under the pointer, Esc to clear. A bar above the
  player bar then offers Play, Play next, Add to queue, Add to playlist, Like, Dislike,
  Download, and Remove where the list has it (library, liked songs, downloads, your
  playlists). A normal click still plays the song.
* **Playlists** — create local playlists (and, when signed in, YouTube Music playlists),
  rename, reorder, delete. Right-click a playlist to play it or pin it to the sidebar. Your own YouTube Music playlists get **Change cover…** (any
  JPEG / PNG / WebP; cropped to a square and uploaded).
* **History** — every song you listened to for at least 30 s, by day.
* **Stats** — listening time, top songs / artists / albums, by hour and weekday; **Year in
  Music** per year.
* **Downloads** — downloaded songs play from disk (see the limitation below).
* **Download all** — Liked songs, library songs, your playlists, YouTube playlists and
  albums have a **Download all** button in their header. While songs download it shows
  "Downloading N of M" with **Cancel**; when everything is downloaded it turns into
  **Remove downloads**. Songs download two at a time, so even long lists don't flood the
  network. Local files are never downloaded (they are already on your computer).
* **Download liked songs** — Settings → Storage → Downloads: with **Download liked
  songs** on, liking a song downloads it. **Remove download when unliked** (off by
  default) deletes the download again when you unlike the song.

## Your own music files

**Local files** in the sidebar (or the onboarding guide): add music folders, then
**Rescan**. MP3, M4A/AAC/ALAC, FLAC, Ogg Vorbis/Opus, WAV and AIFF are read with their
tags, cover art, embedded lyrics and ReplayGain. Local songs show up in the library and
play in full.

## Signing in

Optional — browsing, search and playback work without an account. Signing in adds your
likes, library, playlists, subscriptions and personalized recommendations.

* **macOS and Windows:** Settings → Account → **Sign in with Google…** opens Google's
  sign-in page in a window; when you reach YouTube Music the window closes. On Windows the
  window uses the Microsoft Edge WebView2 Runtime (part of Windows 10/11); if it is
  missing, the app says so and opens **Paste cookie…** instead. The window keeps its own
  browser profile with your Google session (like a browser would), so CrateTune can renew
  your YouTube Music sign-in in the background; **Sign out** deletes it.
* **Everywhere:** **Sign in from your browser…** takes the sign-in of a browser on this
  computer where you're signed in to YouTube Music (see
  [Sign in from your browser](#sign-in-from-your-browser)).
* **Everywhere (and on Linux):** **Paste cookie…** — copy the `Cookie` request header of
  music.youtube.com from your browser's developer tools (step-by-step instructions are in
  the dialog).

The sign-in cookie is stored in the system keychain and only sent to YouTube. **Sync now**
copies your YouTube Music library into the local one; **Sign out** forgets the cookie
and the sign-in window's Google session (the synced data stays).

**Staying signed in.** Google keeps renewing parts of the sign-in cookie while you use
YouTube Music; CrateTune takes those updates like a browser and saves them (at most once a
minute). If YouTube Music still rejects the sign-in, CrateTune first tries to renew it in
the background from the sign-in window's profile, without showing anything. Only if that
fails does it say **"Your YouTube Music sign-in expired"**, with a **Sign in again** button
(also in Settings → Account). Until then likes and dislikes are kept here and sent after you
sign in again; browsing keeps working, signed out. On Linux (paste-cookie sign-in) there is
no background renewal: paste a fresh cookie when asked.

**Several Google accounts in one login.** Like youtube.com, one browser login can hold
several Google accounts. If yours does, Settings → Account → Accounts lists them by name and
e-mail; pick the one CrateTune should use. If it holds just one, a note says so instead.
**Channels** (brand accounts) of the Google account in use are listed below it. If a switch
fails, CrateTune stays on the account you had and tells you why. To keep accounts of
*different* logins side by side, see [Several accounts](#several-accounts).

### Several accounts

You can stay signed in to several YouTube Music accounts and switch between them in one
click:

* **Add one:** Settings → Account → **Your accounts** → *Add an account*, or **Add
  account…** in the account menu of the top bar. Sign in with any of the usual ways
  (**Sign in with Google…**, **Sign in from your browser…**, **Paste cookie…**). The new
  account is added and becomes the one in use; the previous one stays in the list. Signing in
  again to an account that is already in the list just renews it.
* **Switch:** click another account in the top bar's account menu, or **Switch** next to it
  in Settings → Account. The switch is instant: Home, your library pages and recommendations
  reload for that account, and its liked songs, saved albums, subscriptions and playlists are
  synced from YouTube Music.
* **Remove:** the **×** next to an account in Settings → Account deletes its saved sign-in.
  **Sign out** removes the account in use and switches to the most recently added other one.

What belongs to which account: **liked songs, the library songs, saved albums,
subscriptions and your YouTube playlists** follow the account in use (YouTube Music keeps
them, and a switch syncs them again). **Local files, local playlists, play history and
statistics, downloads, search history and settings** are shared by all accounts, and a
switch never deletes them. Likes or dislikes that couldn't reach YouTube yet stay with the
account they were made with and are sent when you switch back to it.

Each account that signed in with **Sign in with Google…** keeps its own sign-in profile, so
its session can be renewed in the background without mixing up accounts (on macOS 11–13
there is one profile for the app: only the account that signed in through the window last
can be renewed there). Each account's sign-in is kept in the system keychain on its own.

### Sign in from your browser

If you're already signed in to music.youtube.com in a browser on this computer,
**Sign in from your browser…** (Settings → Account) signs you in with that browser's YouTube
sign-in: pick the browser and profile from the list, CrateTune reads only its youtube.com
cookies (on this computer, nothing is uploaded), checks the account with YouTube and keeps
the sign-in in the keychain.

| | macOS | Windows | Linux |
|---|---|---|---|
| Chrome, Edge, Brave, Vivaldi, Opera, Chromium | ✓ (asks for keychain access) | only browsers without app-bound encryption (see below) | ✓ |
| Arc | ✓ (asks for keychain access) | only without app-bound encryption | — |
| Firefox, Zen, LibreWolf, Floorp, Waterfox | ✓ | ✓ | ✓ |
| Safari | ✓ with Full Disk Access | — | — |

* **macOS** asks whether CrateTune may use "*Browser* Safe Storage" from your keychain. That
  is expected: it's the key the browser encrypts its cookies with. Choose **Allow**. Safari
  keeps its cookies where apps need **Full Disk Access** (System Settings → Privacy &
  Security → Full Disk Access).
* **Windows:** recent Chrome, Edge and Brave lock their cookies to themselves (*app-bound
  encryption*), so no other app can read them. Such profiles are listed as locked; use
  a Firefox-family browser (Firefox, Zen, LibreWolf, Floorp, Waterfox — these keep plain
  cookie files, so the import works on Windows too), **Sign in with Google…** or
  **Paste cookie…** instead. A Chromium browser that is
  running may keep its cookies locked: quit it and try again.
* **Linux:** the cookie key comes from the keyring (GNOME Keyring via `secret-tool`, or
  KWallet), else Chromium's built-in fallbacks.

This was tested with sample cookie files only, not yet with real browser profiles.

### Plays on your other devices

Signed in, **Add plays to my YouTube history** (Settings → Account → Library sync; on by
default) adds the songs you play in CrateTune to your YouTube Music history, as YouTube
Music and ArchiveTune do: they show up on your phone and in your recommendations. Nothing is
sent for local files or while your listening history is paused (Settings → Privacy).

The other way round, **Home** shows a small **"Jump back in"** card when the newest song in
your YouTube Music history was played somewhere else (your phone, another computer): it
says "played on another device", and **Resume** plays it with its radio as the queue.
Podcast episodes and long videos continue where YouTube says you stopped, when it says so;
songs start from the beginning (YouTube doesn't keep a position for them). Dismiss the card
with **×**. Both need the same Google account on both devices.

Not yet tried with a real account: whether YouTube files these plays, and whether its
history carries the saved positions.

### Likes and YouTube

Signed in, the heart and YouTube Music's thumbs up are the same thing, both ways:

* **Liking here** likes the song on YouTube Music (and adds it to your library). If
  YouTube Music can't be reached, the like is kept here and sent later (every few
  minutes, and before each sync) — the toast says so. If your sign-in expired, the toast
  says that instead and the like waits until you sign in again.
* **Liked elsewhere** (phone, browser, ArchiveTune) shows up here at the next sync. Syncs
  work exactly as in ArchiveTune: the whole library when CrateTune starts, after signing in
  and after switching account; your liked songs whenever you open the Liked tab; and
  **Sync now**.
* **Unliked elsewhere**: a sync only ever adds likes, so a song unliked on your phone
  stays liked here until you unlike it here too, or switch account (that sync makes your
  likes exactly YouTube Music's). Your local files keep their likes. Library songs, saved
  albums, subscribed artists and playlists do follow YouTube Music, unless YouTube sends
  back an empty list.
* **Dislike** (thumbs down): in a song's menu, beside the heart on Now Playing (Split
  design), and as an optional player-bar button (Settings → Player bar). It dislikes the
  song on YouTube Music, removes a like, skips the song if it is playing (turn off with
  **Skip songs you dislike**), and keeps it out of radio and autoplay. Choose **Remove
  dislike** to take it back. YouTube Music has no list of disliked songs, so dislikes made
  elsewhere don't arrive (YouTube Music has no list of them).
* The Liked tab shows when your likes were last synced, with a **Sync now** button.
  Settings → Account → **Sync with YouTube Music automatically** (on by default) turns
  the background syncs off; **Sync now**, signing in and switching account still sync.

This was built against YouTube Music's web API but not yet tried with a real account.

## Settings

⌘, or the sidebar.

**Finding a setting.** Type into **Search settings** at the top of the settings sidebar
(⌘F while Settings is open; press ⌘F again for the music search). With the field empty you
see the settings you opened recently and a few popular ones. As you type, matching settings
appear with where they are (*Appearance › Player bar*) and their description. Other words
work too — *dark*, *colour* or *color*, *volume*, *bitrate*, *EQ*, *shortcut*, *update* —
and a small typo is fine. ↑ / ↓ and Enter, or a click, open the setting: its section opens,
the row scrolls into view and lights up briefly (without the fade when motion is reduced),
and its switch or field gets the keyboard focus. Esc clears the field; Esc again closes the
list. Titles and descriptions are searched in your interface language, plus the English
names.

Sections:

| Section | What's there |
|---|---|
| Appearance | profiles, interface language, **Window** (use the system title bar instead of the top bar), theme (dark, pure black, dynamic colours from the artwork), **Customize theme** (presets, accent, darkness, surface tint, contrast, corners, density, font, dynamic colour style), text size, Now Playing design (nine) and background, mini player layout and style |
| Playback | shuffle / repeat, quality, loudness normalization, skip silence, skip failing songs, crossfade, speed and pitch, output device (the system default first; on Linux without ALSA's virtual and duplicate devices unless **Show all devices** is on), sleep timer |
| Modules | provider modules (alternative audio sources) and where songs play from |
| Equalizer | 10-band equalizer with presets (Flat, Bass, Vocal, Treble, Loudness, Warm, Night) and your own named curves, a response curve with draggable bands, automatic pre-gain and a clipping warning; reverb (four rooms, three convolution rooms, your own impulse file, wet mix and fine controls); night mode (compressor); sound presets (speed, pitch, reverb and EQ together; built-in and your own) |
| Lyrics | look, animation style, providers and their order, translation, romanization |
| Content & region | content language and country, hide explicit, hide videos (also inside playlists, albums, radio and queues), autoplay similar songs |
| Network | HTTP / HTTPS / SOCKS proxy with test; DNS-over-HTTPS (Cloudflare, Google, Quad9 or your own URL, with optional fallback to the system resolver) and **Test DNS** |
| Privacy | pause / clear listen and search history |
| Storage | file locations, play cache, downloads (download liked songs, remove when unliked), backup and restore of the library |
| Account | YouTube Music sign-in, channels, sync |
| Scrobbling & Discord | Last.fm, ListenBrainz, scrobble rules, Discord Rich Presence |
| SponsorBlock | skip non-music sections and other segments |
| Music Together | your name, keep playing when you leave, activity notes, join friends' sessions automatically, the mode for new sessions, how to host (over the internet / same network), port, guest permissions, relay server, relay privacy |
| Spotify import | your Spotify app's Client ID for importing playlists |
| AI content filter | endpoint, model, key, categories to hide |
| Chromecast | devices, stop casting, direct fetch |
| Backup & sync | export / import settings, export / import themes |
| About | version, updates (check, update, the automatic switches; see [Updates](#updates)), **Logs** (recent log lines by level, copy, save, log folder), license, credits, welcome guide |

Settings live in `~/Library/Application Support/cratetune/` (macOS),
`~/.config/cratetune/` (Linux) or `%APPDATA%\cratetune\config\` (Windows); passwords
and keys in the system keychain.

## Themes and profiles

![Customize theme](screenshots/theme-customize.png)

**Light or dark**: Settings → Appearance → Theme → **Mode** — *Dark* (the default),
*Light*, or *System*, which follows your computer's appearance (macOS, Windows and Linux
desktops that tell apps, such as GNOME and KDE Plasma) and switches the moment it does.
The **palette button** in the top bar opens the same choice plus a swatch of every theme
for a quick switch. Everything follows the mode: Now Playing and its designs take light,
artwork-coloured washes with dark text, the player bar's backgrounds and the app-wide look
use light tones, the mini player lightens its artwork instead of darkening it; theater
mode stays dark (it shows video). In light mode the darkness scale runs the other way
(*Soft*, Standard, *Bright*, *Pure white*), and "Pure black" becomes Pure white.

**Style**: Settings → Appearance → Theme → **Style** picks the app's whole look:
*CrateTune* (the default) or **Material 3**, the look of Material You apps on Android
such as ArchiveTune. It switches at once. In Material 3:

* **Colours** form a full Material scheme (surfaces and their containers, primary,
  secondary and tertiary colours, outlines). It is worked out from one *seed* colour: the
  **accent colour** of Customize theme, or with the **Dynamic** theme the artwork of the
  song that is playing. With neither, the seed is ArchiveTune's coral (`#ED5564`). Very
  grey seeds give a neutral or monochrome scheme. With the Dynamic theme, its **Style**
  picks the scheme: *vibrant* uses Android's default (Tonal Spot), *muted* a neutral
  scheme, *monochrome* greys and *true to the artwork* Material's content scheme.
  **Mode** (light / dark), **Pure black** (black background) and **contrast** (Material's
  medium and high contrast) apply as well. Theme files, surface tint, darkness and
  corners belong to the CrateTune style and are set aside while Material 3 is on.
* **Shapes** are rounder. Buttons, chips, the search field and the navigation
  highlights are pills. Covers have 10 px corners in lists and 12 px in tiles; settings
  cards have 24 px corners, dialogs 32 px.
* **Text** follows the Material type scale (headline page titles, title-size section
  headers, body-size rows), in your font.
* **Navigation**: the full sidebar has 48 px rows with a pill under the current page.
  *Icons only* becomes a Material navigation rail (80 px wide): a pill behind the
  current page's icon and every page's name under its icon.
* Song rows are 72 px tall with 56 px covers (the *density* setting still scales them).
  The playing song sits on a tinted pill. Cards are flat, with no shadows or divider
  lines. Switches are Material switches: the thumb grows when you press it and slides
  over when you flip it.
* **Font**: the text is in **Poppins**, ArchiveTune's font, which comes with the app.
  **Material font** (under Style, shown in Material 3) turns it off for the system font;
  a font picked in Customize theme wins either way.
* **Player bar**: it floats above the bottom of the window as a rounded bar (28 px
  corners) on a raised surface, with the play button filled in the primary colour.
  Its progress bar is Material's **wavy** one: the played part waves gently while the
  song plays and settles into a flat line when you pause; the rest of the line is a
  faint shade of the same colour, and there is no knob. Appearance → Now Playing →
  **Seek bar** (shown in Material 3) picks *Wavy*, *Thick* (a 12 px bar) or *Simple* (a
  thin line). A progress style chosen in Appearance → Player bar other than *Standard*
  (Equalizer, Waveform…) keeps its own look.
* **Mini player**: the bar, compact and lyrics layouts put the song in a rounded pill:
  a round cover inside a wavy ring that fills as the song plays (hide the seek bar to
  hide the ring), the title and artist in Material type, and round buttons with play /
  pause filled in the primary colour. The card and turntable layouts take the same
  colours, buttons and corners.
* **Now Playing**: every design keeps its layout and its elements. Its colours come from
  the cover, as on Android: the big play button is filled with the cover's primary
  colour (round when paused, a rounded square while playing), previous and next sit on
  tonal circles, the seek bar is the one picked above and the cover has rounder corners.
* **Album, playlist and artist pages** open with ArchiveTune's header: the cover fills
  it under a dark-to-background gradient, the title is large and bold in the middle,
  and under it a pill-shaped **Play** button and round buttons for shuffle, radio, the
  queue and downloads (their names show on hover).
* **Motion** uses Material's curves and timings: the sidebar slides on the emphasized
  curve (and the rail and the full sidebar cross-fade instead of jumping when the slide
  ends), the pill behind the current page grows from its centre when you pick another
  page (in the full sidebar it fades in), a new page fades in, colour changes take
  450 ms, and Now Playing grows out of the player bar when it opens. Everything follows
  Motion & effects → **Animations**: *Reduced* turns the movement into short fades (the
  sidebar cross-fades in place, the pill fades in, the switch's thumb jumps while its
  colours fade, the waves rest flat), *Off* makes every change instant.

To try a theme without changing your settings, start the app with `MUSIC_THEME=nord`
(or `--theme nord`): a preset (`midnight`), a base theme (`dark`, `black`, `dynamic`), a
theme file's name and / or a mode (`light`, `dark`, `system`), e.g. `MUSIC_THEME=nord:light`.
It lasts for that run; picking a theme in the app keeps what you picked.

**Settings → Appearance → Customize theme** changes the look; everything applies at once
and **Reset to default** brings back the standard look:

* **Presets** — Standard, Midnight, Rosé, Forest, High contrast and Artwork.
* **Accent colour** — a swatch, a hex value (`#5B8CFF`) or the hue and saturation
  sliders. An accent that would be too dark to read on the background is lightened
  automatically (WCAG contrast).
* **Darkness** (dim, standard, deep, pure black; in light mode soft, standard, bright,
  pure white), **surface tint** (backgrounds, cards and menus take the accent's hue),
  **contrast** (standard, medium, high: brighter text and borders, darker in light mode),
  **corners** (sharp, regular, round), **density** (row heights and spacing), **font** (any
  installed font) and a separate **heading font** for page titles, album and playlist
  headers and Now Playing's title. Font files (`.ttf`, `.otf`, `.ttc`) you put in the
  *fonts folder* (`fonts/` in the settings folder; **Open fonts folder**) are listed too,
  from the next start.
* **Dynamic colours** — with the Dynamic theme the colours come from the artwork of the
  song that is playing: accent, selection, sliders, Now Playing and, with a surface tint,
  the backgrounds. **Style**: vibrant, muted, monochrome or true to the artwork;
  **strength** tones the colours down; **smooth transitions** fades between songs.

**Theme files**: **Export theme…** saves the look (theme, Customize theme, Now Playing
design and background, mini player and player bar style, app-wide look, Motion & effects)
as a small
`.cratetune-theme.json` file; **Import theme…** shows what would change and replaces only
the look.

**Editable theme files.** Below the presets, **Theme files** lists the themes in the
*themes folder* (`themes/` in the settings folder; **Open themes folder** shows it). The
first time it is created it gets a commented `example.toml` and four starter themes (Nord,
Catppuccin Mocha, Gruvbox Dark, Dracula, each with a light version: Snow Storm, Latte,
Gruvbox Light, Alucard); delete the ones you don't want. Click a theme to
apply it. To make your own, use **Export current theme as file** (it writes
`my-theme.toml` with the current settings and every colour on screen, commented out), open
it in any text editor, change it and save: the app applies the change at once. A theme
file with a mistake is listed in red with the line and the reason (for example *line 4:
darkness = "pitch" is not one of dim, standard, deep, black*) and left out until it is
fixed; one whose text would be hard to read gets a warning.

```toml
name = "Nord"
base = "dark"            # dark | black | dynamic
accent = "#88C0D0"       # buttons, sliders, the playing row ("" = the theme's own)
surface_tint = 0.0       # 0.0–1.0: how much backgrounds take the accent's hue
darkness = "standard"    # dim | standard | deep | black
contrast = "standard"    # standard | medium | high
corners = "round"        # sharp | regular | round
# density = "regular"    # compact | regular | comfortable (yours stays when missing)
# font = "Inter"         # an installed font or one from the fonts folder ("" = the system font)
# heading_font = ""      # page titles and headers ("" = the font above)
# dynamic_style = "vibrant"  # vibrant | muted | monochrome | content
# mode = "dark"          # what [colors] is for: dark | light (default: by its background)

[colors]                 # dark mode: any of the colour tokens below, "#RRGGBB" or "#RRGGBBAA"
background = "#2E3440"
foreground = "#ECEFF4"
muted_foreground = "#AEB7C6"
sidebar = "#2A2F3A"

[colors.light]           # light mode (optional)
background = "#ECEFF4"
foreground = "#2E3440"
```

A file with only one set of colours uses it in both modes (files made before light mode
look as they did); with `[colors.light]` (or `[colors.dark]` for a light `[colors]`) it
switches with the mode. Light colours are checked for readable text too.

Every key is optional. The colour tokens are gpui-component's: `background`, `foreground`,
`muted`, `muted_foreground`, `border`, `input`, `ring`, `accent`, `accent_foreground`,
`primary` (+ `_hover`, `_active`, `_foreground`), `secondary` (+ `_hover`, `_active`,
`_foreground`), `popover`, `popover_foreground`, `sidebar` (+ `_foreground`, `_border`,
`_accent`, `_accent_foreground`, `_primary`, `_primary_foreground`), `title_bar`,
`title_bar_border`, `window_border`, `list` (+ `_hover`, `_even`, `_head`, `_active`,
`_active_border`), `table` (+ `_hover`, `_even`, `_head`, `_head_foreground`,
`_row_border`), `tab_bar`, `tab`, `tab_active`, `tab_foreground`, `tab_active_foreground`,
`scrollbar`, `scrollbar_thumb`, `scrollbar_thumb_hover`, `skeleton`, `selection`, `caret`,
`link` (+ `_hover`, `_active`), `slider_bar`, `slider_thumb`, `progress_bar`, `switch`,
`switch_thumb`, `danger`, `danger_foreground`, `success`, `success_foreground`, `warning`,
`warning_foreground`, `info`, `info_foreground`, `overlay`. Changing an option in the app
after applying a theme file keeps your change until the file is saved again; picking a
preset leaves the theme file.

**Wallpaper colours with Matugen.** [Matugen](https://github.com/InioX/matugen) turns a
wallpaper into a Material You palette and fills templates with it. The app comes with a
template that writes a theme file (dark and light colours):
[`crates/music-gpui/themes/matugen/cratetune.toml`](../crates/music-gpui/themes/matugen/cratetune.toml).
Copy it to `~/.config/matugen/templates/` and add to Matugen's `config.toml`:

```toml
[templates.cratetune]
input_path = "~/.config/matugen/templates/cratetune.toml"
# The themes folder in the app's settings folder (Linux; macOS:
# "~/Library/Application Support/cratetune/themes/matugen.toml").
output_path = "~/.config/cratetune/themes/matugen.toml"
```

Run `matugen image <wallpaper>`; **Wallpaper (Matugen)** appears under Theme files. Apply
it once — every later `matugen` run updates the colours on screen at once (the themes
folder is watched).

**Settings files** (Settings → Backup & sync): **Export settings…** saves every setting
except passwords, keys, cookies, the signed-in account and window positions as JSON;
**Import settings…** shows the changes section by section before anything is applied.
Files from older versions fill in defaults for what they lack; files from newer versions
are imported with their unknown settings ignored (the preview lists them).

**Profiles** (top of Appearance) are named looks you switch with one click — for
example a colourful one for the evening and a quiet one for work. A profile holds the
theme, Customize theme, Now Playing, lyrics display, player bar style, app-wide look and
Motion & effects (never accounts,
library, downloads or passwords). Whatever you change is saved to the active profile.
**New…** makes a profile from the current look; **Duplicate**, **Rename**, **Delete**,
**Import…** and **Export…** manage them (profile files are settings files, so they can
also be imported with Import settings). Two profiles are built in and can't be deleted:
**Default** and **Minimal / Fast**, which switches off everything that costs extra CPU or
memory (dynamic colours and their artwork analysis, colour transitions, blurred and
animated Now Playing backgrounds, lyrics animations, translation and romanization, the
app-wide look, animations, page transitions and hover effects). When
you change a built-in profile it shows a dot and **Reset** restores it.

## App-wide look and motion

![Gradient wash on an album page](screenshots/look-gradient-album-1.png)

**Settings → Appearance → App-wide look** lets the whole window match the song that is
playing, the way the player bar's background can. It is off until you pick a style:

* **Tint** — the sidebar, panels, menus and cards take the artwork's hue.
* **Gradient wash** — a large, soft gradient in the artwork's colours behind everything,
  fading into the normal background. **Gradient direction** picks where it starts.
* **Glow** — a soft light in the artwork's colour along the top of the window.

**Intensity** sets how strong the colour is, **Dim when paused** softens it while music is
paused, and **Tint menus and panels too** adds the Tint to the gradient or glow. With
**Follow the player bar's style** on, the window uses the bar's background style,
direction, intensity and animation whenever the bar's background effect is on. The colours
change once per song with a short fade; text always keeps its contrast. **Animate**
(gradient only) lets the gradient drift slowly while music plays; it stops when you pause
and uses a little CPU, so it is off by default.

**Motion & effects** (below it):

* **Animations** — *System* follows your computer's "Reduce motion" setting (macOS:
  System Settings → Accessibility → Display). *Reduced* keeps short fades but stops
  slides, zooms and moving backgrounds. *Off* makes every change instant; visualizers
  rest and lyrics light up line by line.
* **Page transitions** — a short fade when a new page opens.
* **Hover effects on tiles** — album, playlist and song tiles light up and show a play
  button; click it to play without opening the page.
* **Artwork-coloured page headers** — album, playlist and artist pages take the cover's
  colour.
* **Artwork corners**, **Artwork shadows** and **Tile size** — the shape of covers and
  how big the tiles in shelves and grids are. (For tighter lists use **Density** in
  Customize theme.)
* **Card outlines** and **Line along the window's edge** — a thin outline around tiles,
  a hairline around the window.
* **Smooth wheel scrolling** — a mouse wheel glides instead of jumping a step (trackpads
  keep the system's own scrolling). *System* turns it on everywhere but macOS, whose
  wheel already accelerates; with Animations Reduced or Off the wheel scrolls in steps.
* **Translucent sidebar** — the desktop shows through the sidebar, blurred (macOS; Windows
  11 uses Mica, Windows 10 acrylic; on Linux where the compositor blurs, such as KDE
  Plasma on Wayland).

On Linux, *System* animations also follow KDE Plasma's animation speed (System Settings →
General Behavior): faster or slower transitions, and "Instant" counts as reduced motion.

**Layout** (below Motion & effects):

* **Sidebar** — *Full* (icons and names; drag its right edge to make it wider or
  narrower), *Icons only* (a narrow rail; hover an icon for its name) or *Expand on hover*
  (the rail, with the full sidebar sliding over the page while the pointer is on it). The
  queue panel's left edge can be dragged too. In the rail, hover the logo for the expand
  button.
* **Sidebar items** — tick the entries the sidebar shows (Home, Explore, Charts, Moods &
  genres, New releases, Recognize, the *Library* heading, Library, History, Stats,
  Downloads, Local files, Import & export, Listen together) and put them in your order with
  the arrows or by dragging a row onto another. **Reset** brings back the usual sidebar.
  Settings is always at the bottom.
* **Playlists in the sidebar** — under the entries, like YouTube Music: *Liked*, your
  YouTube Music playlists (while you are signed in; they arrive with the library's sync)
  and the playlists you made in the app. Click one to open it; right-click (or Ctrl-click
  on a Mac trackpad) to **Play**, **Shuffle**, **Play next**, **Add to queue** or **Pin to
  sidebar** — pinned ones stay at the top (Library → Playlists has the same menu). The **+**
  next to *Playlists* makes a new one. Options: which kinds to show, the order (*Recent*:
  most recently changed first; *A–Z*; *Custom*: drag playlists in the sidebar into your
  order), how many show before **Show all** (5, 10, 20 or all; a very long list ends with a
  row that opens Library → Playlists) and small covers or initials. In the icon rail the
  covers show alone; hover one for its name.
* **Song list columns** — show or hide the album, *Added* (when the song came into your
  library), *Plays* and the duration. Added and Plays show in library lists (songs,
  liked, downloads, local files).
* **Top-bar buttons** — hide the ⋯ menu, back, forward, Home, the theme switcher or the
  account button (their actions stay in the menus and shortcuts).
* **Window buttons** — the macOS look (three circles on the left) or the Windows look
  (boxes on the right) on any system, from the next start.

**Player bar → Artwork**: *Edge to edge* makes the cover fill the bar's full height at
its left edge, like a mini player; *Standard* is the padded thumbnail.

**React to the music** (Gradient wash and Glow): the colour breathes with the music while
it plays — stronger on loud passages and kicks, softer in quiet ones (it never gets
stronger than the Intensity you picked, so text keeps its contrast). It redraws up to 30
times a second while playing, stops when you pause, hide the window or open Now Playing,
and is off with Animations set to Reduced or Off.

**Window** (Settings → Appearance → Window):

* **Window background** — *Opaque* (default), *Blurred* (the desktop behind the window,
  blurred: macOS's window blur, acrylic on Windows, KDE Plasma on Wayland), *See-through*,
  and on Windows 11 *Mica* / *Mica Alt*. Options your system can't draw aren't shown.
  **Opacity** (60–90 %) sets how much of the desktop shows; where light desktops would
  make text hard to read it is raised automatically (the setting says so). Menus,
  dialogs and Now Playing stay opaque. On Linux it needs a compositing window manager.
  macOS also has *Vibrant* (its own glass in the colours of your desktop; pick the
  **Material**: Sidebar, Window, Menu, Popover, HUD or Full screen) and Windows 11
  *Acrylic*. With *Blurred* on a Mac, **Blur strength** makes the blur lighter or stronger
  than the system's.
* **Presets** — *Subtle*, *Glass* and *Frosted* set the blurred background, the opacities,
  the tint and the blur in one click; change anything afterwards.
* **Surfaces** — how much the sidebar, the top bar, the player bar and the queue panel let
  through, each on its own (*Auto*, *Solid*, 90–50 %). *Auto* keeps the sidebar, top bar
  and queue a little more solid than the rest and the player bar solid. Each is raised when
  its text would get hard to read on a light or dark desktop; the settings list what was
  raised.
* **Tint** — mixes a colour into the translucent parts: your accent, *Frost* (lighter),
  *Smoke* (darker), *Ice*, *Rose* or *Amber*, at 8–35 %.
* **App icon** — *Midnight* (the standard icon), *Paper*, *Sunset*, *Mint*, *Mono*, or
  **Choose an image…** (PNG, JPEG or WebP; it is fitted into a square and kept in the
  settings folder). macOS shows it in the Dock and the app switcher while the app runs
  (the Dock shows the standard icon again after quitting); Windows on the window and its
  taskbar button; Linux on X11 from the next start (Wayland desktops use the installed
  icon).

**Zoom**: ⌘= (or ⌘+) / ⌘− / ⌘0 — Ctrl on Windows and Linux — or ⌘ / Ctrl and the mouse
wheel make the interface's text and controls bigger or smaller (75–150 %; artwork and row
heights keep their size), also from the View menu. It is the same setting as **Text
size**, so it is remembered. Over the volume and seek bars the
wheel keeps controlling them.

The **Minimal / Fast** profile turns the app-wide look, React to the music, Motion &
effects and the window background off (the icon and zoom stay).

## Keyboard shortcuts

macOS keys shown. On Windows and Linux use **Ctrl** in place of ⌘ and Alt for ⌥.

| Keys | Action |
|---|---|
| Space | play / pause |
| ⌘→ / ⌘← | next / previous |
| ⌘↑ / ⌘↓ | volume up / down |
| ⌘F | search (in Settings: search the settings; again: the music search) |
| ⌘, | settings |
| ⌘L | Now Playing |
| ⌥⌘Q | queue |
| ⇧⌘M | mini player |
| ⌃⌘F (Windows / Linux: F11) | full screen (also the full-screen button in Now Playing) |
| ⇧⌘R | recognize a song |
| ⌘S / ⌘R | shuffle / repeat |
| ⌘[ / ⌘] | back / forward (also the mouse's back / forward buttons) |
| ⌘1 / ⌘2 / ⌘3 / ⌘Y | Home / Explore / Library / History |
| ⌘T / ⌘W | new tab / close tab ([Tabs](#tabs)) |
| ⌃Tab / ⌃⇧Tab | next / previous tab |
| ⌘1…⌘8 / ⌘9 | with two tabs or more: that tab / the last tab (with one tab ⌘1–⌘3 stay Home / Explore / Library) |
| ⌘= (or ⌘+) / ⌘− / ⌘0 | zoom in / out / actual size (also ⌘ + mouse wheel) |
| ⌘A | select every song of the list under the pointer (not in text fields) |
| Esc | close an open menu or dialog first; else clear a song selection, the welcome guide, the full screen entered with Now Playing's button, Now Playing or the queue; else back |
| ⌘Q | quit |
| ⌘/ | show all shortcuts (also Help → Keyboard Shortcuts) |

**Changing shortcuts.** Settings → **Keyboard shortcuts** lists every action with its keys.
Click **Change** and press the new combination; Esc cancels, Backspace (or **Clear**) leaves
the action without a shortcut. If another action already uses the keys, you're asked
whether to **Replace** it (that action then has no shortcut). Keys you need for typing in
the search field (letters, digits, Space, arrows… without ⌘ / Ctrl), copy / paste / undo and
keys the system keeps (⌘Tab, ⌘Space, ⌘Q…) can't be used. The ↺ button puts one shortcut
back, **Reset all** all of them. Changes work at once, also in the menu bar, and are part of
a settings export (not of profiles). The media keys of your keyboard and headphones are
handled by the system and work even when the app is in the background; they aren't set here.

## Modules

A **module** is a small add-on (an `.arch` file) that can supply the audio for the songs you
play from another source you have access to, for example a service that offers lossless
files. The song stays the same song — title, artists, lyrics, your likes and playlists don't
change; only the audio comes from elsewhere. **The app ships with no modules** and doesn't
recommend any: you get them from their authors. Install only modules you trust, like any
other software; they run in a sandbox (no access to your files, network only through the
app, the same proxy).

**Installing.** Settings → Modules → *Add a module*:

* **Install from file…** — pick an `.arch` file;
* **Install from URL** — paste the link to an `.arch` file (or to a small "descriptor" that
  points to the current version);
* **Add catalog** — paste a catalog link; its modules are listed under *Catalogs* with an
  **Install** (or **Update**) button.

Every package is checked first (format, checksum, settings, what it provides). A review card
shows the name, version, author, what it can do and which settings it needs; press
**Install**. If it needs settings (an account token, a server, a quality), its settings form
opens: fill it in and press **Save**. Passwords and tokens are kept in the system keychain.

**Using modules.** Choose under *Playback source*:

* **YouTube only** — modules are not used (the default);
* **Modules first, then YouTube** — each song is looked up in your enabled modules, top to
  bottom; the first module with the same recording plays it, otherwise YouTube does;
* **Modules only** — songs no module has fail (and are skipped when "Skip failing songs" is
  on).

The bar and Now Playing show where the audio comes from and its quality, e.g. "YouTube · AAC
128 kbps" or "*Module name* · FLAC 16/44.1". Songs from a module play in full (the YouTube
one-minute preview limit doesn't apply to them) and downloads use the same order. A module
only plays a song when title, artist and length agree closely, so a live version or a remix
is not swapped in for the studio recording. Your own music files never go through modules.

**Managing.** Each installed module has an on/off switch, arrows to change the order,
**Settings**, **Check** (does it load and is it configured), **Check for update** (for
modules installed from a link; re-import the file otherwise) and **Uninstall** (removes its
settings too). Under *Settings* → *Diagnostics* you see the last check, what happened with
the last song (played, no match, or an error code) and the module's own log; **Copy
diagnostics** copies a report without your settings or tokens, for the module's author.

**For module authors:** the format is ArchiveTune's `.arch` module format, API v1; see
"Provider modules" in the [README](../README.md#provider-modules-arch) for the APIs and limits
of this app and the packaging tool.

## Listen together

Hear the same music at the same moment as your friends, in the next room or on the other
side of the world (sidebar → **Listen together**).

### Start a session

Press **Start listening together…** (on the Listen together page, the queue panel's
people button, or ▾ next to a friend group's button). The sheet asks three things:

* **Who controls the music**
  * **Friends**: everyone plays, pauses, skips and edits the queue, as equals.
  * **Host**: you control playback; the others listen along and suggest songs.
  * **DJ**: everyone adds songs; you control playback.

  Your last choice is remembered (Settings → Music Together → *Mode for new sessions*).
* **Who can join**: anyone with the link or code, or only one of your friend groups (then
  there is no code and no link to copy: the group's members get an invitation).
* **Connection**: *Over the internet* (through a relay, people on any network can join; you
  get a room code like `ABCD-EFGH`) or *Same network only* (people connect straight to your
  computer; allow incoming connections if the firewall asks). If the relay can't be reached,
  the session starts on your network and says so.

Then **Start**. Share the **room code** (big letters, **Copy code**) or the **link**.

### Join a session

Type the room code or paste the link under **Join a session** and press **Join** (capitals,
spaces and dashes don't matter). A notification tells you the session's mode. If the host
approves guests, you wait until they let you in.

### Listening together

* **Your own controls work.** If the session lets you control playback (Friends mode, or a
  host who allows it), the player bar, media keys and Control Center / your desktop's media
  controls, the mini player, Now Playing, keyboard shortcuts, the menu bar icon, the queue
  panel and every song menu (*Play now*, *Play next*, *Add to queue*, *Play album*, *Start
  radio*) act for everyone. Two people pressing Next at the same moment skip one song;
  the latest seek wins.
* **When you can't**, the buttons are greyed out and their tooltip says why ("Hana
  controls playback in this session"). In Host and DJ sessions, *Play next* / *Add to
  queue* (and clicking a song) suggest the song to the host instead.
* **Your volume, sound settings and lyrics stay yours**, as does your queue of tabs.
* **The listeners chip** on the player bar shows who is listening (initials, the count and
  the mode's icon) and quiet notes like "Ana skipped" or "Sam added 3 songs" (turn them
  off in Settings → Music Together → *Activity notes*). Click it for the **session panel**:
  the mode (and **Change mode**), what you may do, who is here, **reactions**, the invite
  and **Leave**.
* **Reactions** (♥, fire, haha, rock on, party, star) float up over the player bar for
  everyone for a couple of seconds.
* **The shared queue** shows who added each song (an initial; the name when you point at
  it) and who started the list after it. *Remove from queue* (right-click a song, or ×)
  and dragging songs: anyone in Friends mode; in DJ mode the host, and everyone for the
  songs they added; in Host mode the host, and guests for their own songs while guests may
  add songs (all songs if guests may control playback).
* **Changing the mode**: the host (or anyone in a Friends session) picks another mode in
  the session panel or on the page and confirms. Someone in a Friends session who picks
  Host or DJ becomes the host.
* **Room settings** on the page (the host): approve new guests; in Host mode also
  *Guests can add songs* and *Guests can control playback*; in Host and DJ modes
  *Suggestions need my approval* (guests' songs then wait under **Suggestions waiting**
  for **Approve** / **Reject**; guests see *Waiting for the host*, *Added* or *Turned
  down*).
* **People**: the host can let people in, remove or ban them, or **Make host** (that guest
  takes over with your queue and position; everyone follows). In a Friends session anyone
  can remove someone.

### Leaving, and sessions that last

* **Leave** (or **End session** for the host of a Host or DJ session, which ends it for
  everyone). **Keep playing here when I leave** (Settings → Music Together, on by default):
  the music carries on here with the session's queue from where it was; turn it off to
  stop instead.
* **A Friends session doesn't depend on who started it.** When the person whose computer
  runs it leaves, it moves to someone else's without a break in the music; if that
  computer is switched off or loses its network, the others carry on by themselves. It
  ends when the last person leaves.
* **Dropped connections come back.** If the network blips (Wi-Fi going to sleep, a laptop
  lid, a proxy), the chip says **Reconnecting…** while the music keeps playing; everyone
  comes back to the same session, at the same place, without being approved again. Only
  after a minute without a connection does the session end.
* **Keep the computer awake while playing** (Settings → Playback, on by default) keeps your
  computer from falling asleep while music plays or a session runs, which would drop it.

### Friend groups

With friend groups (see [Friend groups](#friend-groups)), **Listen together: Friday** on the
Listen together page joins the group's session if one is running, or starts one in the
group's mode (Friends unless you change it in Settings → Friends or with ▾) that only the
group can join. Members get a notification with **Join** (or join on their own with
Settings → Music Together → *Join automatically when a friend starts*), and the page lists
each group's live sessions.

### The relay and privacy

* By default the app uses the project's relay (`wss://relay.smhcoders.click`; the address
  can move without an app update). To use your own, run the small `music-relay` program
  (see the README, "Relay server") and enter its address in Settings → Music Together →
  *Relay server*. Codes only work with the relay that made them.
* Through the relay, the songs (titles, artists, video ids), the queue with who added each
  song, everyone's names, reactions and activity notes pass via the relay server. It stores
  nothing and never sees your account. Same-network sessions don't use it. Codes stop
  working when the session ends; to be sure who joins, turn on approval in the room
  settings, or start the session for a friend group only.
* People with another app that speaks the same protocol (ArchiveTune) can join as guests:
  they follow and, if allowed, control playback and suggest songs, but they see no modes,
  notes or reactions and can't take a Friends session over.

## Continue on another device

Start a song on one computer and carry on with it on another, like Spotify's devices list:
your own computers only, with no account and no one else's servers.

* **Pair once** (Settings → **Devices**): on one computer press **Show code**. It shows a
  code like `ABCD-2345` (valid for 10 minutes), a QR code and **Copy link**. On the other,
  type the code under **Enter a code** and press **Pair**. That finds the first computer on
  the same network. If it is on another network, enter the link instead (send it to
  yourself, or scan the QR code with your phone and copy it over). Both now list each other
  under **Paired devices**.
* **The Devices button** appears on the player bar once a device is paired (it can be hidden
  in Settings → Player bar → *Show on the bar*). It lists your devices with what each is
  playing ("Song · 1:23"; "Not reachable" when the app isn't open there):
  * **Continue here** takes the other device's queue, song and position (and repeat mode);
    the other device pauses.
  * **Play on …** sends what plays here to that device; this one pauses.
* **When you start the app**, if another paired device played more recently, Home offers
  **"Continue 'Song' from MacBook at 1:23?"** in the card at the top. **Continue here** does
  the above; **×** dismisses it.
* **Names.** Each device shows your computer's name until you set one in Settings → Devices →
  *Name*.
* **Other networks.** Devices on the same network talk directly. Across networks they connect
  directly when they can and otherwise through a relay (*Use a relay*, on by default; the
  project runs one, or enter your own iroh relay's `https://` address). Everything between
  your devices is end-to-end encrypted; the relay can't read it.
* **Forget** removes a device (and tells it to forget this one, if it is open).
* Both computers need the app open: there is no server keeping your state while one is off.

### Sync between your devices

Keep your paired computers alike: settings, likes and dislikes, your playlists, speed-dial
pins, queue tabs and, if you want, your listen history.

* **Switch it on** in Settings → Devices → **Sync** → *Sync with my devices*, **on each
  device**. The first time, both libraries are put together: nothing is removed. Each kind of
  data has its own switch (turn *Sound* off if each computer has its own speakers to tune the
  EQ for; *Listen history* is off unless you turn it on, and covers the last 90 days).
* **When it syncs:** when a device starts, a few seconds after you change something (with the
  devices that are around), and when you press **Sync now**. Each paired device shows when it
  last synced ("Synced 5 min ago").
* **Changes made apart** merge when the devices meet. If both changed the same setting,
  rating, pin or tab, the later change wins. Likes and songs added to a playlist on either side
  are all kept; removing a song or unliking on one side removes it on the other.
* **Queue tabs** are matched by name. The tab playing on a computer keeps its own queue there
  (use *Continue here* to take over what plays).
* **Never synced:** passwords and keys, sign-ins, this computer's name, window positions,
  the output device, music folders, proxy, keyboard shortcuts, volume, and songs from your own
  files.
* Sync goes straight between your devices, end-to-end encrypted; no server keeps a copy.

## Friend groups

Keep a group of friends instead of starting a new Listen together room each time: see what
they are listening to, and start a session for the whole group in one click. Everything is off
until you switch it on.

* **Switch it on** in Settings → **Friends** → *Use friend groups*, set the **Name** your
  friends see, and decide whether to **Share what I'm listening to** (off by default). A
  **Private session** pauses sharing until you quit the app.
* **Make a group:** type its name under *Create a group* and press **Create**. Press
  **Invite** next to it: a code like `ABCD-2345` (valid for 10 minutes, once), a QR code and
  **Copy link**. Your friend types the code under *Join a group* (same network) or pastes the
  link (any network) and presses **Join**. Anyone in a group can invite; the group's owner (who
  made it) can **Remove** members; **Leave** takes you out.
* **The feed** is on the **Listen together** page: each friend with the song they are playing
  ("Playing now", or "Paused · 5 min ago"). It fills as friends play something while both apps
  are open; nothing is kept once you quit.
* **Listen together: Friday** (a button per group on that page) joins the group's session or
  starts one only the group can join, in the group's mode (see [Listen
  together](#friend-groups-1)): they get a notification with **Join**.
* **Your recovery phrase** (Settings → Friends → *Show recovery phrase*): 11 groups of
  characters that move your friend identity to a new computer (*Restore from a recovery
  phrase*). Then ask a friend (or your old computer) for an invitation to each group; you come
  back with your name and, for groups you made, as their owner. Keep the phrase private.
* Your friends' computers and yours talk end-to-end encrypted, directly or through the relay
  (which can't read it). No server keeps your groups or what you play.

## Cast to a TV or speaker

* The **Cast** button in the player bar lists Chromecasts, Google TVs and Nest speakers on
  your network (it looks for them when you open it; "Search again" if yours is missing).
  Pick one: the current song continues there. Play / pause, seeking, next / previous and
  the volume slider now control the device; the bar says "Casting to …".
* **Stop casting** (in the same menu or Settings → Chromecast) continues the song on this
  computer.
* The audio is streamed from this app to the device, so keep the app running and both on
  the same network; if the system asks whether to accept incoming connections, allow it. The sleep timer, equalizer, reverb and speed don't apply while casting.
* Not yet tested with real devices; please report problems.

## AI content filter

Optional and off by default (Settings → **AI content filter**). It hides songs and albums
that a language model puts into categories you pick — explicit lyrics, AI-generated music,
holiday songs, children's music, sleep sounds and noise, sped-up / slowed edits, covers and
karaoke, live recordings — plus your own ("songs about cars"), like "Hide explicit content".

* You need an OpenAI-compatible service: OpenAI, OpenRouter, or a model on your own
  computer (Ollama: endpoint `http://localhost:11434/v1`, LM Studio, llama.cpp server).
  Enter the endpoint, the model name and, if the service needs one, an API key.
* Each song is asked about once; the answers are remembered on your computer ("Forget
  classifications" clears them). Songs the model hasn't judged yet stay visible.

## Updates

CrateTune updates itself from its GitHub releases. You don't need to download a new
installer.

**Where:** Settings → About → **Updates**, or the menu item **Check for Updates…**: in
the CrateTune menu under About on macOS, in the header's **⋯** menu on Windows and Linux. It has no
shortcut by default; you can give it one in Settings → Keyboard shortcuts.

**How it goes:**

1. **Check now** (or the automatic check) shows "Checking…". Then it shows "You have the
   latest version (X.Y.Z)", or "Version X.Y.Z is available" with **Update to X.Y.Z**. A
   notification with an **Update** button appears too.
2. **Update to X.Y.Z** downloads the package for your system, with a progress bar
   ("12.3 MB of 31.0 MB") and **Cancel**.
3. The download is checked against the release's checksum file. Then the button says
   **Restart to finish**.
4. **Restart to finish** installs the new version, quits, and starts the new version.

**Switches:**

| Switch | Default | What it does |
|---|---|---|
| Check for updates automatically | on | checks at launch and every 24 hours while the app runs. **Check now** works even when this is off. |
| Install updates automatically | off | downloads a found update in the background and asks you to restart. If you quit instead, the update is installed then (without starting the app again). |
| Include pre-releases | on for 0.x versions | also offers test versions. It is on by default while you run a pre-release, which every 0.x version is. It is off by default from 1.0. |

These switches are part of settings export and import, not of profiles.

**What happens per system:**

| You installed… | The update… |
|---|---|
| macOS: the `.app` (from the DMG) | unpacks the new app next to the old one and checks its signature. Then it swaps the new app in and starts it. |
| Windows: the installer (`…-setup.exe`) | runs the new installer silently (no admin rights), which then starts the app again. |
| Windows: the portable `.zip` | unpacks the new version, waits for the app to quit, replaces the files, and starts the app again. |
| Linux: the AppImage | puts the new AppImage in place of the old one (same file name) and starts it. |
| Linux: the `.tar.gz` (`install.sh`) | replaces `bin/` and `share/` in the install folder, then starts the app again. |
| Homebrew, Scoop, the AUR, Flatpak (or Snap) | doesn't happen in the app. Settings → About says "Updates come from Homebrew" (or the package manager you used), and the app never checks. Update with the package manager: `brew upgrade --cask cratetune`, `scoop update cratetune`, `yay -Syu`, `flatpak update`. |

**Safety:**

* Downloads come only from this app's GitHub releases.
* Every package is checked against the release's `SHA256SUMS.txt`. If the file is
  missing, doesn't list the package, or the checksum doesn't match, nothing is
  installed, and the download is deleted.
* If anything goes wrong while installing, the old version is put back and keeps
  working.
* What the updater did is written to `update.log` in the app's cache folder:
  * macOS: `~/Library/Caches/cratetune/updates/`
  * Linux: `~/.cache/cratetune/updates/`
  * Windows: `%LOCALAPPDATA%\cratetune\cache\updates\`

**When it can only show "Download manually":** in these cases the app tells you why, and
the button opens the release page instead.

* The app can't write to its own folder. For example, `/Applications` belongs to an
  administrator and you use a standard account, or the app was installed system-wide on
  Linux.
* macOS runs the app from a temporary read-only location. This happens when you open it
  straight from Downloads. Move it to Applications first.
* It was built from source.
* It came from a package manager, Flatpak or Snap.

**Upgrading from 0.1.0:** version 0.1.0 can only show "update available". Install the
next version by hand once; it updates itself after that.

**macOS: keychain and microphone after an update.** Release builds are not signed with an
Apple Developer ID yet. Each version is "ad-hoc" signed, so macOS treats it as a
different app.

* **Keychain:** your sign-ins and keys (YouTube Music, Last.fm, ListenBrainz, Spotify, the
  proxy password, API keys) are separate entries in your login keychain, under
  "cratetune". After an update, macOS asks once per stored entry whether CrateTune may use
  it ("CrateTune wants to use your confidential information stored in 'cratetune' in your
  keychain"). This happens at the first launch, which only reads the entries for accounts
  you have set up. Click **Always Allow**; macOS may ask for your login password. If you
  click **Deny**, that account looks signed out until the next launch, but nothing is
  deleted.
* **Microphone:** macOS may ask again the next time you recognize a song.

Builds signed with a Developer ID keep the same identity, and neither prompt comes back.

## Privacy

* Your library, history, stats and settings stay on your computer; nothing is sent to the
  developers.
* YouTube receives your searches and what you play (with your account cookie when signed
  in). Lyrics providers receive song titles and artists; translators receive the lyrics.
  The kanji dictionary is downloaded from lindera's GitHub releases. Recognition sends an audio
  fingerprint to Shazam. Last.fm / ListenBrainz / Discord only get data if you set them up.
* The app asks GitHub for its releases at launch and every 24 hours (turn this off in
  Settings → About → Updates). An update is downloaded only when you click **Update**,
  or in the background if you turned on **Install updates automatically**.
* The **AI content filter** (off by default) sends the titles, artists and albums of the
  songs on the pages you open to the service you configured, and nothing while it is off.
* A **relay server** forwards your Listen together sessions over the internet (the default
  way to host; the project's relay unless you set your own): song titles, artists, names in the
  session, who added which song, reactions and activity notes, the session key and room code. Same-network sessions don't use it. To find the relay,
  the app reads one line (`packaging/relay.txt`) from the project's GitHub repository, at most
  every 6 hours, when you host or join with a code.
* **Continue on another device**, once a device is paired: the app announces itself on your
  network (mDNS) and your paired devices exchange their names and what they play, end-to-end
  encrypted, directly or through the hand-off relay (which can't read it). Nothing runs until
  you pair a device. **Sync** (off by default) sends your settings, likes, playlists, pins and
  queue tabs to your paired devices the same way; never passwords, sign-ins or paths.
* **Friend groups** (off by default): your group name and, only while sharing is on, the title,
  artist and YouTube id of the song you play go to your friends' computers, end-to-end
  encrypted. Nothing is stored on a server; what friends play is kept in memory only.
* **Casting** looks for devices on your network only when you open the Cast menu or the
  Chromecast settings.
* Signed in, **Add plays to my YouTube history** (on by default; off while your listening
  history is paused) tells YouTube which songs you play and how long, like YouTube Music's
  own apps; Home's "Jump back in" card reads your YouTube Music history.
* **Sign in from your browser** reads the youtube.com cookies of the browser profile you
  pick, only when you click it, on this computer; they are stored in the keychain like any
  sign-in and sent only to YouTube. Other accounts you keep signed in are stored the same way.

## Known limitations

* **How YouTube songs are streamed.** Full songs come from YouTube's visionOS client (direct
  links, the fastest), its TV client, or its TV Simply and web clients with a PoToken (an
  anti-abuse token the app makes in a hidden browser view on macOS and Windows). Automatic
  tries them fastest first and skips a route that fails 3 times in a row for 10 minutes.
  Settings → Playback → **Stream route** shows which one played the last song. Songs usually
  start within a second. The TV and web routes make each new stream wait a few seconds, so the
  app plays the start of the song from a preview meanwhile. Choose the route in Settings →
  Playback → **YouTube streams** (Automatic is best). Windows makes the PoToken with the
  built-in WebView2 (new, untested); Linux builds can opt in with WebKitGTK; otherwise they use
  the visionOS and TV clients. When YouTube changes something, the app downloads signed fixes
  (data only) from its GitHub repository every few hours (Settings → Playback → **Player
  fixes**), so most breakages are fixed without an update. If every route fails, songs fall
  back to ~1-minute previews (marked "preview"). This isn't allowed by YouTube's terms of
  service.
* The YouTube Music account features are new and not yet tested against many accounts
  (playlist cover upload has not been tried against a real account at all).
* Quad9's DNS-over-HTTPS is reached on port 5053 (its port-443 server only speaks
  HTTP/2); some networks block that port.
* Recognition uses Shazam's public endpoint, which may rate-limit ("Too many requests —
  try again in a minute") or change without notice.
* Google Translate's free endpoint rate-limits busy connections ("rate-limited this
  connection; try again in N min"); the app then leaves it alone for a while and retries by
  itself. An AI endpoint of your own avoids this.
* Accessibility (screen readers) is limited by the UI toolkit.
* Right-to-left languages (Arabic, Persian, Hebrew) are not offered: the UI toolkit
  shapes their text but can't right-align or mirror the layout.
* Hindi: the toolkit can break a wrapped line in the middle of a word and may cut a final
  vowel sign or nasal mark (ं) from a few short button labels.
* A few texts stay English in every language: messages that come from the music engine
  or a server (shown inside a translated sentence), the default Discord activity text
  (other people see it), the input fields' right-click menu in most languages, and
  third-party module names and settings.
* Builds are not signed with a Developer ID / Authenticode certificate yet (see Install).
* Continue on another device needs the app open on both computers, and has been tried on one
  network only (two copies on one Mac); across networks it relies on the relay (see the
  README). The same goes for sync and friend groups: they sync and share only while the apps
  are open, and have been tried with copies on one Mac, not yet between real computers,
  networks or on Windows / Linux.

## Troubleshooting

* **No sound:** check the output device in Settings → Playback and the volume in the bar.
* **"Couldn't play … skipped":** the song could not be loaded (region, removed video);
  turn off "Skip failing songs" in Settings → Playback to stop on errors instead.
* **Recognition hears only silence:** allow microphone access (see above); check that the
  right input device is selected in the system's sound settings.
* **Nothing loads:** check Settings → Network (proxy) → **Test connection**; with
  DNS-over-HTTPS on, **Test DNS** shows whether names resolve (turn on the fallback, or
  pick another provider, if the DoH server is blocked on your network).
* **See what the app logged:** Settings → About → **Logs** shows the recent lines (pick
  Errors, Warnings, Info or Everything), with **Copy**, **Save logs…** and **Open log
  folder** for a bug report. Cookies, tokens, keys and passwords are removed from every
  line first. The log file (Settings → About → *Write a log file*, on by default) is in
  the `logs` folder of the app's cache folder; start with `MUSIC_TRACE=1` for detailed
  lines.
* **Windows: see the log in a terminal.** Start the app from a terminal with `MUSIC_CONSOLE=1` (in
  PowerShell: `$env:MUSIC_CONSOLE=1; & "$env:LOCALAPPDATA\Programs\CrateTune\cratetune.exe"`);
  the log appears in that terminal (closing it then also closes the app). Started from the
  Start menu with `MUSIC_CONSOLE=1` set, a console window opens for it.
* **Start over:** quit and remove (or rename) the settings folder listed under Settings.
