# CrateTune — native desktop YouTube Music client

A lightweight Rust desktop client (macOS, Windows, Linux) in the spirit of the
Android app ArchiveTune: a UI-agnostic core (`crates/music-core`) and a GPUI
app (`crates/music-gpui`, see [music-gpui](#music-gpui-gpui--gpui-component)).

**License:** GPL-3.0 (see `LICENSE`), because features are ported from
ArchiveTune (GPL-3.0, © Rukamori and contributors). Code ported from
Hummingbird is Apache-2.0 and listed in `crates/music-core/THIRD_PARTY.md`.
This is an independent project: it is not ArchiveTune and uses none of its
name or branding.

## Install / build

**Users:** download the DMG (macOS), the AppImage / tarball (Linux) or the installer / zip
(Windows) from the [releases](https://github.com/Moiz-SMHcoders/CrateTune/releases), or use a
package manager (below); see [docs/USER_GUIDE.md](docs/USER_GUIDE.md) (features,
shortcuts, settings, sign-in, limitations) and [CHANGELOG.md](CHANGELOG.md). What the app
connects to and stores: [PRIVACY.md](PRIVACY.md) (no telemetry).

| Package manager | Install | Update |
|---|---|---|
| Homebrew (macOS) | `brew install --cask moiz-smhcoders/tap/cratetune` | `brew upgrade --cask cratetune` |
| Scoop (Windows) | `scoop bucket add cratetune https://github.com/Moiz-SMHcoders/scoop-bucket`, then `scoop install cratetune` | `scoop update cratetune` |
| AUR (Arch) | `yay -S cratetune-bin` (release binary) or `yay -S cratetune` (built from source) | `yay -Syu` |
| Flatpak (Linux) | `flatpak install flathub io.github.moiz_smhcoders.cratetune` | `flatpak update` |

The tap, bucket, AUR packages and Flathub entry are being set up (manifests in `packaging/`,
steps in [docs/RELEASING.md](docs/RELEASING.md#package-managers)); until they are live,
use the release downloads. A copy installed by a package manager doesn't update itself:
Settings → About says "Updates come from Homebrew" (or Scoop, AUR, Flatpak), and the package
manager updates it. The DMG, installer, zip, AppImage and tarball update themselves
([Self-update](#self-update)). The Homebrew cask removes macOS's quarantine flag after
checking the download, because the app isn't notarized yet. Testers: see
[docs/TESTING.md](docs/TESTING.md) (Windows build, .exe / installer, manual checklist).
Open bugs, unverified areas and missing features: [docs/BACKLOG.md](docs/BACKLOG.md).

**From source** (Rust 1.99 via `rust-toolchain.toml`; no Xcode needed on macOS — the
Command Line Tools suffice, GPUI's shaders are compiled at runtime):

```sh
cargo build --release -p music-gpui      # → target/release/music-gpui
cargo run --release -p music-gpui
```

Linux needs the development packages GPUI and the audio stack link against (Debian /
Ubuntu names): `build-essential pkg-config clang libasound2-dev libfontconfig-dev
libfreetype-dev libwayland-dev libxkbcommon-dev libxkbcommon-x11-dev libx11-xcb-dev
libxcb1-dev libvulkan-dev libdbus-1-dev` (the list CI installs, `.github/workflows/ci.yml`).
For PoTokens on Linux (optional, untested) add `libwebkit2gtk-4.1-dev` and build with
`--features music-core/webkitgtk-potoken`. The relay server is `cargo build --release -p
music-relay` ([Relay server](#relay-server-music-relay)).

**Packages** (`target/bundle/`):

| Platform | Command | Output |
|---|---|---|
| macOS | `scripts/bundle-macos.sh [--no-build] [--no-dmg]` | `CrateTune.app` (Info.plist with bundle id, version from Cargo, `LSMinimumSystemVersion` 11.0, `NSMicrophoneUsageDescription`, high-res, music category; ad-hoc signed, or Developer ID + hardened runtime with `MACOS_SIGN_IDENTITY`), `cratetune-<ver>-macos-<arch>.dmg` (first installs) and `cratetune-<ver>-macos-<arch>.app.zip` (the updater's package, `ditto -c -k --keepParent`) |
| Linux | `scripts/bundle-linux.sh [--no-build] [--appimage]` | `.tar.gz` with `bin/`, `.desktop`, hicolor icons, AppStream metainfo, `install.sh`; AppImage via `appimagetool` |
| Package managers | `scripts/update-packages.sh [--version X.Y.Z] [--in-place]` | Homebrew cask, Scoop manifest, AUR `PKGBUILD` + `.SRCINFO` (`-bin` and source), Flatpak manifest + metainfo + desktop file, from a release's `SHA256SUMS.txt` (`target/packages/`, or `packaging/` with `--in-place`) |
| Windows | `pwsh scripts/bundle-windows.ps1` | `.zip` and an Inno Setup 6 per-user installer (`packaging/windows/installer.iss`); the `.exe` gets its icon + version resource from `build.rs` (`embed-resource`, native Windows builds). An MSI could be made with `cargo-wix` instead. |

CI (`.github/workflows/ci.yml`) runs fmt, clippy (also with `--features screenshot`) and
tests on macOS, Ubuntu and Windows, and on macOS and Windows a frame-time check (step
"perf: frame-time", `scripts/perf-frames.sh`: Home from recorded responses, offline; a
frame must not get more expensive down a long feed). `scripts/perf-macos.sh` and
`scripts/perf-windows.ps1` measure CPU, memory and frame rate of a release build on a real
desktop ([docs/TESTING.md](docs/TESTING.md), "Performance"); `release.yml` builds every package on a `v*` tag and
attaches them to a draft release with `SHA256SUMS.txt`. How to cut a release:
[docs/RELEASING.md](docs/RELEASING.md). The app updates itself from those releases
([Self-update](#self-update)).

**App identity.** The app is **CrateTune** (app id `cratetune`; the bundle id
`io.github.moiz-smhcoders.cratetune` is a placeholder). Name and ids live in **one file, `packaging/app.env`** (`APP_NAME`, `APP_ID`,
`BUNDLE_ID`, `APP_SUMMARY`, `UPDATE_REPO`), read by `crates/music-gpui/build.rs`
(→ `identity.rs`: window title, menus, tray, About, media-controls / MPRIS name, settings
directory and keychain service) and by the packaging scripts. Renaming `APP_ID` moves the
settings directory and keychain entries (move them by hand to keep them). The app icon is
original artwork: `packaging/icons/app-icon.svg`, rendered by `scripts/make-icons.sh`
(rsvg-convert, iconutil, ImageMagick) into the committed `packaging/macos/AppIcon.icns`,
`packaging/windows/app.ico` and `packaging/linux/icons/*.png`.

## Decision: GPUI + gpui-component

The UI framework was picked by building the same spikes in three stacks. `main`
now carries the winner; the other branches are kept for reference.

| Branch | UI stack | Outcome |
|---|---|---|
| `main` (= `ui/gpui-component`) | GPUI (`gpui-pre` 0.3.10) + gpui-component 0.8.1 | **Chosen** |
| `ui/slint` | Slint 1.18 (FemtoVG) | Built everything incl. karaoke lyrics, but word layout relies on Slint's internal text engine (Parley) and the accessibility tree is rebuilt every animated frame |
| `ui/hummingbird` | Fork of Hummingbird (GPUI, `gpui-unofficial`) | Works by converting YouTube tracks to tagged local files; 38.5 MB binary, fork upkeep. Used as a donor instead (EQ, media controls, scrobbling ported into music-core) |

Deciding test — Now Playing with word-by-word karaoke lyrics (release, macOS arm64, 60 Hz):

| | Slint | GPUI |
|---|---|---|
| CPU while lyrics animate | 79 % avg (19 % with accessibility compiled out) | 17 % avg |
| Frame rate | 53–61 fps (steady 60 without accessibility) | ~61 fps, worst gap 17.8 ms |
| RSS while animating | ~139 MB | ~104 MB |
| Idle, screen closed | 0 % | ~0 % |
| Binary | 17.7 MB | 21.8 MB |

Accepted risks of GPUI: a pinned pre-release snapshot (Zed deprioritises
non-Zed users), thin accessibility, no transforms/blur/masks on arbitrary
elements (worked around with custom painting and `anim.rs`). The core stays
UI-agnostic so the UI could be swapped again.

## Shared core (`crates/music-core`)

Blocking, thread-safe, no async runtime, so every UI toolkit can drive it from
its own executor.

* `InnerTube` — YouTube Music (`WEB_REMIX`) metadata: home (+ mood chips, continuation),
  explore, charts (per country), moods & genres, new releases, album / artist / playlist
  pages (long albums: `album_tracks` / `album_complete` load past the page's 200 tracks
  through the album playlist; `playlist_complete`), podcasts (`podcast` show pages with
  `Episode`s, `podcast_continuation`, `episode` pages), search (summary, per-category
  filters, suggestions, continuations, spelling `correction` + `search_summary_exact`),
  play queues (`next`, `RDAMVM<id>` radio), related and lyrics tabs; locale via `hl`/`gl`.
  Every parsed `Track` carries `music_video_type` (`MusicVideoType::{Atv, Omv, Ugc,
  PodcastEpisode, Uploaded, Other}`; `Track::is_video` = OMV or UGC). A cookie-based
  account layer (`innertube::Auth`, SAPISIDHASH) adds account info, library (incl.
  podcasts), history, likes, subscriptions, playlist editing and custom playlist covers
  (`upload_playlist_cover`; request bodies unit-tested; not yet verified live). Ported from
  ArchiveTune, see `THIRD_PARTY.md`.
* `http::configure(HttpConfig { proxy, user_agent, timeout, doh })` — process-wide HTTP agent
  (http/https/socks4/socks5 proxies) with optional DNS-over-HTTPS (`doh` module: RFC 8484
  wire format over ureq's resolver hook, `DohProvider::{Cloudflare, Google, Quad9,
  Custom(url)}` reached through bootstrap IPs, A + AAAA in parallel, TTL cache 30 s – 1 h,
  `fallback_to_system`); `http::lookup(host)` reports how a name resolves. The modules'
  agent shares the resolver. ureq speaks HTTP/1.1 only, so Quad9 uses its port-5053 endpoint.
* `StreamResolver` trait + `IosClientResolver` — video id → audio URL; `Quality`
  (`Low`/`Normal`/`High`) picks among the itags it returns (AAC 139/140, Opus 249/250/251).
* `Player` — audio thread with a pollable `PlaybackState`, `pause`/`resume`/`toggle_pause`/`seek`.
  Decoding is Symphonia 0.6 plus the pure-Rust `opus-decoder` (`TrackDecoder`, a seekable
  `rodio::Source`): MP4/M4A (AAC, ALAC), MP3, FLAC, Ogg Vorbis/Opus, WAV, AIFF, WebM/MKV.
  `opus-decoder` 0.1.1 is vendored (`vendor/opus-decoder/VENDORED.md`): its inverse MDCT
  ran a direct O(N²) DFT with a `sin_cos` per term — 66 s of CPU to decode a 4.7-min song,
  ~23 % of a core while an Opus stream (High quality) played — now a cached `rustfft` plan
  (0.66 s, 100× faster; output within 6e-5 of the original, 90 dB SNR); and it no longer
  tries to open its developer's debug log file on decode paths. WebM durations come from
  the Segment Info (`webm_duration.rs`; Symphonia leaves them unset).
  rodio/cpal only mix and output. Gapless details the libraries leave out:
  * AAC in MP4 (files, YouTube's fragmented DASH `.m4a`): the encoder delay ("priming",
    ~1–2k frames) and the last frame's padding are trimmed from the edit list
    (`moov/trak/edts/elst`; iTunes' `iTunSMPB` when there is none) by a small box parser
    (`mp4_gapless`), since Symphonia ignores edit lists. Durations, positions and seeks
    use the trimmed timeline; AAC seeks pre-roll two frames, so audio after a seek is
    identical to sequential decoding. Two halves of one signal play back without a gap
    (`player::tests::gapless_aac_tracks_join_without_priming_or_padding`).
  * Opus: mono / stereo (mapping family 0, everything YouTube serves) and multichannel
    (family 1 up to 7.1, family 255): multistream packets are split per RFC 6716 App. B
    (`opus-decoder` 0.1's own multistream splitter misreads them) and mixed down to
    stereo (ITU-style matrix normalized like opusfile's; family 255 keeps its first two
    channels). Ambisonics (families 2 / 3) are rejected.

  Engine features:
  * plays `Track::local_path` files (ReplayGain / R128 track gain from tags) or streams
    YouTube progressively (`StreamBuffer`: playback starts with the first bytes, seeks
    into the undownloaded part wait up to 10 s). Expiring URLs (googlevideo's `expire`,
    a module's `expiresAt` → `ResolvedStream::valid_until`) are re-resolved through
    `StreamResolver::refresh_track` 30 s before they expire (also before first use, e.g.
    a preloaded next track) and when rejected (401/403/410), and the download resumes at
    the same byte — only if it is provably the same file (format, size, module + variant;
    a server-reported size change fails instead of splicing two files); up to 3 times per
    download, each after progress. Downloads do the same (`download_refreshing`);
    loudness normalization from YouTube's `loudnessDb` (`set_normalization(false)` turns
    it off, ReplayGain included);
  * `set_next` → preload ~30 s ahead, gapless switch, optional crossfade
    (`set_crossfade`, ≤ 12 s, also before a preview's early end); engine-initiated
    switches bump `PlaybackState::advance_count`;
  * `set_skip_silence`, `set_speed` (0.5–2×) and `set_pitch` (±12 semitones, Sonic),
    `set_sleep_timer` (duration or end of track), `set_auto_skip` (errors →
    `error_count`/`failed_track_id`), `output_devices` / `set_output_device` (falls back
    to the default and back when a device disappears/reappears);
  * `set_quality` applies to tracks loaded from then on; `reload_stream` switches the
    playing one too: another voice resolves the track again, seeked to the current
    position, while the old one plays on; once it is open (and not the very same
    format) the deck hands over as soon as it has audio where the old one is — earlier
    audio is dropped, a 40 ms linear cross-fade joins them at the same track time (paused:
    at once). `PlaybackState::switching_stream` meanwhile; seeks are mirrored, a new
    track / advance / failure drops it; local files are left alone;
  * `Player::headless` renders without a device (tests use it end to end).
* `equalizer` — parametric EQ (port of Hummingbird's), applied live:
  `player.set_equalizer(EqPreset::Bass.settings())`, `player.clear_equalizer()`.
* `spectrum` — real-time spectrum for visualizers. The deck taps its final mix (after EQ,
  normalization, crossfades and the pause ramp; *before* the volume, so muted playback still
  moves) into a fixed lock-free ring of mono samples (relaxed atomic stores, no allocation or
  lock in the audio callback; skipped entirely while off). On demand — from the UI thread at
  ≤ 60 Hz — `player.spectrum(bands)` / `spectrum_into(bands, &mut Spectrum)` (no per-frame
  allocation) runs a Hann-windowed 2048-point FFT (`rustfft`) over the newest samples and
  returns `Spectrum { bands, peaks, level }`, all 0..1: log-spaced bands (1–256, default
  range 40 Hz–16 kHz, `SpectrumConfig::band_edges`), dB mapped from −70..−12 dBFS with a
  +3 dB/octave tilt around 1 kHz, fast attack (15 ms) / slower decay (300 ms), peak hold
  (600 ms, then 1.2/s), and the RMS level (−60..0 dBFS). Paused, stopped, silent or not
  pulled for 150 ms, it decays to exact zeros (`Spectrum::is_silent` → stop redrawing).
  `set_spectrum_enabled(true)` while a visualizer is visible; `spectrum_analyzer()` gives
  each view its own band count and smoothing (`set_config`). Cost ≈ 11 µs per call (64 bands) in
  release on an M-series Mac (`spectrum::tests::analyze_is_cheap`). Low bands narrower than
  the 23 Hz bin spacing (below ~200 Hz with 32+ bands) share the window's main lobe and
  read alike.
* `waveform` — a track's loudness envelope for the Waveform progress style:
  `Waveform { peaks: Vec<u8> }`, 256 buckets (RMS per bucket, dB below the loudest bucket
  over a 30 dB range, one byte each). `Player::set_waveform_enabled(true)` makes the engine
  compute it for every track that becomes current, on one utility-QoS (`nice` 19 on Linux)
  thread per track: first the cache (`Player::set_waveform_cache(dir)`, `<key>.wf`, 263
  bytes; key = video id, or for `local:` tracks md5 of path + mtime + size; the oldest go
  beyond 5000 files), else its own reader over the same bytes — the local file, or the
  `StreamBuffer` that is already downloading (reads wait for the download; no extra
  request) — started once 0.5 s have played or the download is complete, so it never
  competes with the first audio, and cancelled when the track changes. Memory: one `f32`
  per 50 ms window while it runs (~22 kB for 4.7 min). `Player::waveform()` returns a
  `WaveformStatus` (`Off` / `Pending` / `Ready(Arc<Waveform>)` / `Unavailable(why)` for
  previews, streams of unknown length, failed downloads; plus `from_cache` and the
  `WaveformCost`). **Opus is not decoded** for this: `opus_energy` range-decodes only
  each CELT frame's header and coarse band energies (RFC 6716 / libopus `quant_bands.c`),
  weights them with the inverse pre-emphasis and a 0.9 exponent (calibrated against the
  AAC decode of the same songs: correlation 0.97–0.985, 0.8–2.8 dB mean difference per
  bucket) — 6–22 ms per song. SILK / hybrid-heavy files (> 10 % of the frames) and other
  codecs are decoded with Symphonia (AAC 4.7 min: ~0.15 s on a performance core,
  ~0.3 s at utility QoS). `cargo run --release -p music-core --example waveform -- ID|FILE`
  prints the cost and a sparkline (`MUSIC_COMPARE=1`: against a full decode).
* `media_controls` — macOS Now Playing / media keys, Windows SMTC, Linux MPRIS
  (feature `media-controls`, default on).
* `scrobble` — Last.fm + ListenBrainz (`ScrobbleTracker` applies `ScrobbleRules` — by
  default Last.fm's 50 % / 4 min / > 30 s — to `PlaybackState` snapshots; `Scrobbler`
  sends on a worker thread; `set_rules` changes them live).
* `discord` — Discord Rich Presence (feature `discord`, default on). `DiscordConfig`
  customizes the activity: type (listening / playing / watching / competing), name,
  details / state / image-text templates with `{title}` `{artist}` `{album}`, large and
  small image (artwork, asset key / URL, none), up to two buttons (the song on YouTube
  Music or a custom URL), show while paused; `DiscordPresence::set_config` applies it live.
* `lyrics` — lyrics stack ported from ArchiveTune (details below); `fetch_lyrics` stays the
  simple LRCLIB-only call.
* `library` — SQLite library (`rusqlite`, bundled): likes, library, artists/albums, playlists
  (local + YouTube mirrors), play history, listening stats and "year in music", search
  history, lyrics cache, saved queue, zip backup/restore. `Library` is `Clone + Send + Sync`.
* `downloads` — `DownloadManager`: user downloads (never evicted) and an LRU play cache, two
  workers on the `StreamResolver`, pollable `states()`.
* `modules` — `.arch` provider modules (details [below](#provider-modules-arch)): JavaScript
  providers (QuickJS via `rquickjs`, sandboxed) that supply alternative audio for a song;
  `ModuleResolver` (a `StreamResolver`) tries the enabled modules before YouTube. Module streams
  download progressively with their request headers (any size, no 1 MiB range chunks), also
  for downloads. `StreamResolver::resolve_track` resolves a whole `Track` (default: its video id);
  `PlaybackState::source` says where the audio comes from and what it is ("FLAC 16/44.1").
* `local_files` — scans music folders with `lofty` (tags, cover art, lyrics, ReplayGain) into
  the library as `local:<hash>` tracks, incrementally (`scan_with_progress` reports
  `(done, total)` per file).
* `sponsorblock` — SponsorBlock segments through the privacy-preserving hash-prefix API
  (`/api/skipSegments/<first 4 hex of sha256(id)>`), category filter + merge, per-video LRU,
  configurable server, `SkipTracker` (skip each segment once per pass).
* `playlist_import` — Exportify CSV / our CSV, M3U, JSON readers and writers; `matcher`
  (ArchiveTune's FuzzyMatcher: Jaro–Winkler title / artist, recording markers, duration)
  and a threaded `resolve` (direct video ids, up to two InnerTube searches per song, progress,
  cancel).
* `spotify` — Spotify Web API with the user's own Client ID: Authorization Code + PKCE with
  a loopback redirect, playlists, liked songs, playlist items (read-only scopes).
* `together` — Music Together on the LAN or through a relay: ArchiveTune's JSON
  protocol over WebSockets (`tungstenite` on std threads, `wss://` via rustls),
  `TogetherServer` (`start` on a port, `start_relay` through a `music-relay` server) /
  `TogetherClient`, heartbeat clock sync, `GuestSync` (drift / play-state planner), join
  links, host transfer (`transfer_host`: the guest starts its own server with the room's
  state, everyone reconnects); `online`: room codes (`register_code` / `resolve_code`), the
  relay's health probe, which relay to use (setting → `packaging/relay.txt` → built-in) and
  the 6 h cache of `relay.txt`. See [Relay server](#relay-server-music-relay) and
  [Together online](#together-online-room-codes-and-the-default-relay). `sync::leave_plan`:
  what a guest does when it leaves ("keep playing here").
* `handoff` — device hand-off between paired installations (iroh 1.4 QUIC on its own thread
  with a single-threaded tokio runtime): `HandoffNode` (bind without n0's relays / DNS, mDNS
  via `iroh-mdns-address-lookup`, accept only paired device ids, requests on demand),
  `messages` (versioned length-prefixed JSON frames: what are you playing, pause, take over,
  play this here), `pairing` (8-character codes, SPAKE2 + HMAC key confirmation, pairing links).
  See [Continue on another device](#continue-on-another-device-device-hand-off).
* `cast` — Chromecast / Google Cast: mDNS discovery (`discover`, `_googlecast._tcp`),
  `CastSession` (CASTV2 over TLS: Default Media Receiver, LOAD / PLAY / PAUSE / SEEK /
  STOP / volume, status), `MediaProxy` (serves a `ResolvedStream` or a local file to the
  receiver over HTTP with ranges).
* `ai_filter` — AI content filter: classifies songs / albums into categories the user
  hides with any OpenAI-compatible chat-completions API (user-supplied endpoint / key /
  model), verdicts cached per id (memory + JSON file), cache-only `hidden(id)`.
* `recognition` — Shazam-compatible song recognition ported from ArchiveTune's `shazamkit`:
  `capture::record_microphone(len, &cancel, |progress| ..)` (cpal input, any rate → 16 kHz
  mono, cancellable, level callback), `audio::decode_file` / `to_signature_pcm`,
  `signature_from_pcm` / `SignatureGenerator` (2048-point FFT every 128 samples, spread
  peaks in four bands, Shazam's binary format as a `data:` URI; bit-identical to the
  Kotlin generator on a fixture, see `tests/fixtures/recognition/ReferenceSignature.java`),
  `ShazamClient::recognize` → `Recognition` (title, artist, album, art, genre, label, release,
  ISRC, Shazam / Apple Music / Spotify links, YouTube id), and the history on `Library`
  (`recognition_history`, `add_recognition`, `remove_recognition`,
  `clear_recognition_history`; JSON in the key/value table, 50 entries).

```sh
cargo run --release -p music-core --example library -- ~/Music   # scan a folder, print stats
```

Media controls, scrobbling and Discord all hang off the poll the UI already does:

```rust
// once, on the UI thread after the event loop/main window exists
// (macOS: main thread; Windows: set `config.hwnd` to the main window's HWND)
let mut controls = MediaControls::for_player(
    MediaControlsConfig::new("cratetune", "CrateTune"),
    player.clone(),
    |event| { /* MediaControlEvent::Next / Previous → UI queue */ },
)?;
let mut scrobbler = Scrobbler::new(vec![
    Box::new(LastFm::new(api_key, api_secret).with_session(session_key)),
    Box::new(ListenBrainz::new(user_token)),
]);
let mut discord = DiscordPresence::new(DiscordConfig::new(discord_app_id));

// every ~250 ms tick
let state = player.state();
controls.update(&state);   // only talks to the OS when something changed
scrobbler.update(&state);  // never blocks; requests run on a worker thread
discord.update(&state);
```

Credentials are always supplied at runtime; `examples/scrobble.rs` runs the Last.fm
auth flow (`get_token` → `auth_url` → `get_session`). Threading details are in the
`media_controls` module docs. Ported code is listed in
[`crates/music-core/THIRD_PARTY.md`](crates/music-core/THIRD_PARTY.md) (Apache-2.0).

```sh
cargo run --release -p music-core --example resolve -- "daft punk"  # headless: search → resolve → stream + decode → seek to 30 s (MUSIC_QUALITY=high: Opus)
cargo run --release -p music-core --example devices                 # list output devices (+ a file path: muted real-device playback check)
cargo run --release -p music-core --example cli -- "daft punk"      # plays ~8 s through the speakers (seeks, Bass EQ)
cargo run --release -p music-core --example browse -- "daft punk"   # every anonymous InnerTube endpoint, live
cargo run -p music-core --example recognize -- --youtube "a-ha take on me"  # decode 12 s of a stream → signature → Shazam
cargo run -p music-core --example recognize -- song.flac 30         # a local file from 30 s (`--mic 8`: the microphone)
```

### Lyrics (`music_core::lyrics`)

Providers (ported from ArchiveTune, default priority order): BetterLyrics (Apple Music TTML,
word-synced with background vocals; uncached songs need an `X-API-Key`), BetterLyrics Portato
(QQ Music QRC), YouLyPlus, Binimum (lrc.red TTML), LRCLIB, KuGou, Megalobiz, SimpMusic (by
video id), Unison, Paxsenix Apple Music / Spotify / Musixmatch (API key required, skipped
without one) and YouTube Music's own plain-text lyrics (InnerTube `next` → lyrics `browse`).

```rust
use music_core::lyrics::{LyricsQuery, LyricsService, LyricsServiceConfig, MemoryLyricsCache};
use music_core::lyrics::romanize::{Script, romanize_result};
use music_core::lyrics::translate::{GoogleTranslator, LyricsTranslator};

let service = LyricsService::new(LyricsServiceConfig::default())   // order, disabled, preferred,
    .with_cache(std::sync::Arc::new(MemoryLyricsCache::new()));     // timeouts, keys, …
if let Some(result) = service.fetch(&LyricsQuery::from_track(&track))? {
    let lyrics = result.synced.as_ref();          // Option<Lyrics>: what the renderer draws
    let extras = &result.extras;                  // per line: agent, background vocals, translation, romanization
    let romaji = romanize_result(&result, Script::Auto);
    let english = GoogleTranslator::default().translate_lyrics(lyrics.unwrap(), "en")?;
}
```

* `LyricsResult` keeps the raw payload (`to_raw()` / `RawLyrics::parse`) so a library database
  can implement `LyricsCache` and store what was fetched.
* Credit lines (`lyrics/credits.rs`, one heuristic for TTML, QRC, LRC and plain text): the
  leading (and a short trailing) block is checked for credit labels in English, Romance
  languages, Chinese, Japanese and Korean (`Written by:`, `Keyboard by：`, `作词 :`, `작곡 :`,
  `Letra:` …), "Written by X" lines, songwriter lists that name one of the track's artists
  (`Julian Casablancas/Thomas Bangalter/…`), a `Title - Artist` header, copyright notices.
  Weak signals (an ambiguous `Music:` label, a plain list of names, a lone Chinese name) only
  count with support: the line spans 0 s, its words are evenly timed (synthesized by the
  provider), or the line next to it is a credit. Names are compared transliterated
  (`ROSALÍA` = `Rosalia`, `周杰倫` = `周杰伦`). `parse` uses the payload's own `[ti:]`/`[ar:]`;
  `LyricsResult::without_credits(&query)` adds the track's title and artists (the service
  applies it to every result and cache hit). Lines in the middle of a song are never touched.
* "Instrumental" answers (`纯音乐，请欣赏`, `Instrumental`, `♪`) are not lyrics
  (`LyricsResult::is_instrumental`); one such answer vetoes line-synced / plain results from
  other providers (for an instrumental they are another song or a fan-written poem), while
  word-synced lyrics still win.
* **Waves** (after Zuno): providers are asked in waves (`ProviderId::default_wave`, timed on
  real tracks). Wave 1 is BetterLyrics, BetterLyrics Portato, LRCLIB and SimpMusic (usually
  answer in 0.1–0.9 s), plus whichever provider is first in the user's order; wave 2 is
  Binimum, KuGou, Unison, YouTube Music and the Paxsenix sources; wave 3 is YouLyPlus and
  Megalobiz (often 10–20 s, or never anything). The next wave starts only when the current one
  has no *good* result (synced, not another cut, the right names), or once it has run for
  `wave_timeout` (2.5 s). At most `max_concurrent` (6) requests run at once. Once a good result
  is in, the search waits `priority_grace` (300 ms, best possible quality) or `quality_grace`
  (800 ms) for a better one, then cancels what is still running: a per-thread flag makes the
  provider's remaining HTTP requests fail at once. `waves: false` asks everyone at once.
* **Ranking** (length first, after Limusic's `best_by_duration`): a pinned provider, then synced
  over plain, then `DurationFit` — `Exact` (the matched recording is within ±2 s of the track,
  or the lyrics were looked up by video id) over `Unknown` over `Different` (a radio edit,
  extended mix or live cut whose timings drift) —, then whether the matched title / artist
  resemble the track's (asides like "(feat. …)" or "- Remastered" ignored), then word over
  line timing (`prefer_word_synced`), then the configured order. Providers report what they
  matched in `LyricsResult::matched` (`MatchInfo`: LRCLIB's record, KuGou's candidate, Binimum's
  lookup hit, video-id lookups); payloads fill the gaps (Apple TTML `<body dur="3:53.713">`,
  LRC `[length:]`). Binimum's own candidates are ranked the same way. `match_duration: false`
  ranks as before. LRC `[offset:±ms]` tags are applied.
* `LyricsService::search(&query, &SearchOptions { refresh, pinned })` returns a `LyricsSearch`:
  the pick, the other usable lyrics that arrived (`alternates`, to switch to), and
  `attempts` — every provider in the order asked with its `AttemptStatus` (found with sync kind
  and length fit, not found, unusable, instrumental, error, timed out, stopped because slower,
  not asked) and time. `pinned` names a provider picked for the track: it joins wave 1, its
  lyrics win, and a cache entry from another provider is skipped. `fetch_from(&query, name)`
  asks one provider. `fetch` / `refresh` are `search` without options.
* Translation: `GoogleTranslator` (free endpoint, batched; requests of one translation are
  spaced 400 ms and capped at 12) or `AiTranslator` (any OpenAI-compatible chat-completions
  endpoint; key, model and custom prompt from the caller). A 429 / 503 blocks that endpoint
  for its `Retry-After`, else 2 min doubling up to 30 min; calls meanwhile fail at once with
  "… rate-limited this connection; try again in N min" (`translate::is_rate_limited`,
  `LyricsTranslator::retry_after`); a `Retry-After` ≤ 10 s is waited out once. Google answers
  a burst with a redirect to its "sorry" page (a 429 without `Retry-After`).
  `CachedTranslator` + `TranslationCache` (`MemoryTranslationCache`, or `Library`: rows in the
  lyrics table) keep finished translations per translator settings, language and lyrics text.
* Romanization: Japanese (kana table; kanji readings with lindera + IPADIC), Korean (Revised
  Romanization), Chinese (pinyin with tones), Hindi/Devanagari, Cyrillic, other scripts via
  `deunicode`. Kanji: `romanize::dictionary` downloads lindera's prebuilt IPADIC on demand
  (`DictionarySource::ipadic()`: 10.5 MB zip from lindera's v6.2.0 release, SHA-256 pinned,
  45 MB unpacked — UniDic would be 46 MB zipped), unpacks it into a cache directory and
  `load`s it memory-mapped (~9 ms); without it only kana are romanized. The off-by-default
  `japanese-dict` feature embeds the same dictionary instead (+~48 MB binary, downloaded at
  build time). lindera without a dictionary adds ~0.23 MB to the release binary. The pinned
  zip must match the lindera version in `Cargo.toml` (its dictionary format); update both
  together.

```rust
use music_core::lyrics::romanize::dictionary::{self, DictionarySource};
let source = DictionarySource::ipadic();
let path = match dictionary::installed(&source, &cache_dir) {
    Some(path) => path,
    None => dictionary::install(&source, &cache_dir, &cancel, |done, total| { /* progress */ })?,
};
dictionary::load(&path)?;   // romanize_line / romanize_result read kanji from now on
```

```sh
cargo run -p music-core --example lyrics -- "daft punk instant crush"     # every provider, then the service pick
cargo run -p music-core --example lyrics -- --translate en "yoasobi idol" # + romanization and translation
cargo run -p music-core --example lyrics -- --ja-dict /tmp/ja "yoasobi idol" # download IPADIC: kanji readings
cargo run -p music-core --example lyrics -- --raw /tmp/raw "rosalia malamente" # + every provider's raw payload
cargo run --release -p music-core --example lyrics_bench -- --service-only --attempts # search times on 12 songs
```

### Full-length YouTube streams (`youtube` module)

`youtube::WebResolver` gets complete streams; `IosClientResolver` (the first 1 MiB only,
`PlaybackState::preview_only`) is kept as the last fallback. It tries the clients fastest
first (`WebClient::automatic`), each behind a circuit breaker. What googlevideo requires
(verified Oct 2026, with controls for each point):

* **visionOS client** (`WebClient::VisionOs`, `VISIONOS` 1.02, after refryt): one `player`
  request with a visitor id returns **direct URLs**: no `n`/signature challenge, no PoToken, no
  pre-roll ad wait. Without a visitor id it answers `LOGIN_REQUIRED` ("not a bot") and issues
  one in `responseContext.visitorData`. That one is adopted, kept in
  `<config>/cache/youtube/visionos-visitor.txt`, and earned during `prewarm`. The URLs are
  served at full speed in ranges (a 10 MiB range: the whole song in ~0.4 s), but one plain GET
  is throttled (~100 s for 3 MB). The **last** byte is probed before the URL is handed out, so
  a refusal moves on to the next client: googlevideo sometimes refuses a fresh URL, and since
  10 Dec 2026 it cuts the visionOS URLs of **songs** (not music videos) off after ~66 s
  (~1.07 MB; byte 0 still works, the whole-song range answers 403).
* **TV client** (`WebClient::Tv`, Samsung Tizen `TVHTML5`): the player request carries the
  visitor id from a watch page (`X-Goog-Visitor-Id`) and the player script's
  `signatureTimestamp`; the URL's `n` parameter and signature are transformed with that
  player's own functions. No PoToken.
* **TV Simply** (`WebClient::TvSimply`, `TVHTML5_SIMPLY`, after Limusic): like TV, plus
  PoTokens. The request carries one bound to the **visitor id** and the URL one bound to the
  **video id**. With the video's token in the request, or with its own Cobalt user agent for the
  download, googlevideo answers 403.
* **Mobile web client** (`WebClient::MobileWeb`): like TV, plus a **PoToken bound to the
  video id**, both in the player request (`serviceIntegrityDimensions.poToken`) and as
  `pot=` on the stream URL. Without it: 403.
* **All but visionOS:** googlevideo answers 403 until the pre-roll ad could have been skipped (5–15 s,
  from `adPlacements` / `adSlots`). `ResolvedStream::not_before` carries that time and the
  downloader waits; meanwhile it plays the head of the file from the iOS client's URL when
  that is provably the same file (`ResolvedStream::prefix`: same itag, size and `lmt`), so
  playback starts long before that (see first audio below). A seek past those first
  bytes before the wait is over is deferred by the voice (`Voice::seek_needs_download`:
  the target's byte offset, estimated linearly from the length and size plus 256 KiB,
  hasn't downloaded yet): the current audio keeps playing, `PlaybackState` shows the
  target with `buffering`, and the seek runs once the bytes are in — instead of the deck
  falling silent and the seek being rejected after 10 s.

Robustness (`youtube::breaker`, `fixes`, `prefetch`):

* **Circuit breaker** (ported from refryt): a client that fails 3 times in a row is skipped for
  10 min, then tried once more ("half-open"). Video-specific failures (unavailable, private,
  age / Premium / country gates) and network outages don't count, and the last enabled client
  is never skipped. `WebResolver::status()` / `set_status_hook` report the last winner, the
  failing clients and the player fixes in use (Settings → Playback → *Stream route*).
  `MUSIC_TRACE=1` prints `music-core: youtube <id>: visionOS in 412 ms` (or `… skipped` /
  `… failed after …`) for every resolve.
* **A refused stream moves that song to the next client** (as ArchiveTune does): when the
  downloader re-resolves a URL googlevideo refused (403/410 from the first byte, or mid-song
  long before its `expire`), `WebResolver::refresh_track` skips that URL's client for that
  video for 10 min and counts it against the client's breaker. A URL renewed because it is
  about to expire isn't counted.
* **Self-heal on a failed solve** (after Limusic): a solver error, a missing or unchanged `n`,
  or the solver's `enhanced_except_…` marker drops the player from the solver's cache (memory
  and disk) and the session's (`sts`). The watch page and `player.js` are then fetched and
  solved again, once, before the next client.
* **Signed player fixes** (`packaging/player-fixes.json` + `.minisig`, `youtube::fixes`): data
  only (client identities, order, disabled clients, known `sts`, broken / pinned player ids).
  They are fetched from this repository's `main` branch (and the relay's mirror), and checked
  against the Ed25519 key compiled into the app (minisign format). A file is used only if it
  verifies and its `serial` is higher; the bundled copy is the minimum. Checked every 6 h, or
  sooner when every route fails; cached and verified again on each start. How to edit and
  sign it: [docs/RELEASING.md](docs/RELEASING.md#player-fixes-packagingplayer-fixesjson).
* **The next track's URL is resolved ahead** (`StreamResolver::prefetch_track`, called by
  `Player::set_next`; `ModuleResolver` passes it on for songs no module takes). A resolved
  URL is kept at most **1 h** and never used within 10 min of its `expire`; anything older is
  resolved again. One still in its ad wait is not used yet. It is handed out once, and
  `refresh_track` (after a rejected URL) never takes it. The downloader still renews any URL 30 s
  before its `expire` (`Downloader::renew_if_expiring`), including a preloaded track's before its
  first byte.

Pieces:

* `youtube::jsc` — the JavaScript challenges solved by yt-dlp's solver
  ([yt-dlp/ejs](https://github.com/yt-dlp/ejs) 0.9.0, public domain; bundles meriyah (ISC)
  and astring (MIT); vendored in `crates/music-core/js/ejs/`) in the embedded QuickJS, loaded
  as ejs's own QuickJS harness does (a `require` shim for the two libraries, a
  `structuredClone` polyfill, `jsc.default(...)`). The
  player script is preprocessed once (a few seconds) and cached per player id in
  `<config>/cache/youtube/`.
* `youtube::potoken` — BotGuard attestation, ported from ArchiveTune: the challenge from
  youtube.com's page, the interpreter, `GenerateIT`, then a minter that makes per-video
  tokens (cached; the integrity token lasts ~12 h). The browser part is the `BotGuardVm`
  trait: `WebKitBotGuard` runs `assets/po_token.html` in a hidden WKWebView on macOS (work
  is dispatched to the main thread, so never call the resolver from it). On **Windows** a
  hidden WebView2 on its own thread (feature `webview2-potoken`, default; the WebView2
  runtime ships with Windows 10/11, the loader is linked statically with MSVC), on
  **Linux** WebKitGTK on its own GTK thread (feature `webkitgtk-potoken`, **off by
  default**: build with `--features music-core/webkitgtk-potoken` and
  `libwebkit2gtk-4.1-dev` ≥ 2.40). Both run the same page and calls (`webview_host.rs`) and
  fetch the challenge with their engine's User-Agent (`BotGuardVm::user_agent`). **They are
  untested**: written and type-checked / clippy-clean for `x86_64-pc-windows-gnu` and
  `x86_64-unknown-linux-gnu` from macOS only. Without a provider the TV client is used.
* `WebResolver::prewarm()` does the slow one-time work at launch; the app calls it.
* **First audio** (time from `play` to audible output) after `prewarm`: one player request
  plus ~70 ms. The iOS client's head starts downloading as soon as that client answers
  (`PrefetchedHead`, in parallel with the web client's player request), so the decoder
  opens on bytes that are already there once the web URL confirms the same file; the
  solver loads the ~4 MB preprocessed player while the player request is in flight
  (`ChallengeSolver::prepare`), so solving `n` takes ~15 ms instead of 200–500 ms; a
  session older than 40 min (TTL 45) is renewed on a background thread. Measured with
  `youtube_play --first-audio` (muted real device, Oct 2026, other builds running):

  | | before | after |
  |---|---|---|
  | TV, 4 songs × 2 searches | 1478 1358 2286 1464 / 1573 1158 2005 1161 ms (mean 1.56 s) | 729 841 841 835 / 626 532 528 526 ms (mean 0.68 s) |
  | Web + PoToken, 3 songs | 2806 2170 1055 ms | 726 728 636 ms |
  | TV, cold (no prewarm), first / second song | 3329 / 1439 ms | 2604 / 838 ms |

* **visionOS first** (Oct 31 2026, same machine and searches, muted, `youtube_play
  --first-audio`; before = Automatic as it was, TV then web, after = `auto`):

  | | before (TV first) | after (visionOS first) |
  |---|---|---|
  | warm, "daft punk" × 8 | 1238 1244 1349 835 830 1035 835 937 ms (mean 1.04 s) | 423 420 419 416 425 521 1147 424 ms (mean 0.52 s) |
  | warm, "taylor swift" × 6 | 1030 1356 1141 930 1331 1040 ms (mean 1.14 s) | 416 523 627 419 1142 1038 ms (mean 0.69 s) |
  | cold (empty cache, no prewarm), "radiohead" × 3 | 29280 2070 2368 ms | 733 416 420 ms |

  A cold start no longer waits for the player script to be preprocessed (~25 s in QuickJS):
  visionOS needs none, and `prewarm` still prepares it in the background for the TV fallback.
  Live checks the same day (`youtube` example, full download plus decode): visionOS 6/6 songs
  (resolve 0.39–1.37 s, no ad wait); TV Simply + PoToken 5/5; Web + PoToken 4/4 (two more
  songs had no audio format for MWEB; TV and visionOS played them); TV 3/3. The iOS preview URL
  answered 403 on 4 of 7 songs, so it is only a weak last resort now. Self-heal, live: with the
  cached preprocessed player replaced by one that returns `n` unchanged, the TV resolve detected
  it, dropped the player, fetched and preprocessed `player.js` again (8.3 s), and played the
  whole song.
* The PoToken attestation is renewed when its integrity token runs out (~12 h, minus
  10 min): `PoTokenProvider::expire_attestation` forces that (unit test without network;
  `youtube_play --first-audio 3 --expire-potoken web` live: ~1 s BotGuard renewal, then
  full streams again). Age-restricted and unavailable videos fail with a clean error after
  the client chain and the fallback (~0.4 s warm), and the player auto-skips them.
* Settings → Playback → **YouTube streams**: Automatic (visionOS, TV, TV Simply + PoToken,
  Web + PoToken, then the preview), visionOS client, TV client, Web + PoToken, Previews only.
  **Player fixes** (on by default) turns the manifest download off.

```sh
cargo run --release -p music-core --example youtube -- tv  "daft punk instant crush"  # resolve + full download + decode
cargo run --release -p music-core --example youtube -- web khnokW3Mw24                # same with a PoToken (macOS)
cargo run --release -p music-core --example youtube -- vision khnokW3Mw24             # visionOS (tvsimply, auto: the app's chain)
cargo run --release -p music-core --example youtube_play -- tv "daft punk"            # muted real-device playback
cargo run --release -p music-core --example youtube_play -- --first-audio 4 tv "daft punk"  # time to first audio, 4 songs (MUSIC_LOG=debug: timings)
```

This uses YouTube in ways its terms of service don't allow, as ArchiveTune and yt-dlp do,
and can break whenever YouTube changes something (then the preview fallback takes over).

## Spike spec (identical in every UI branch)

1. Window ~1100×720, dark theme.
2. Search field → `InnerTube::search_songs` on a background thread.
3. Virtualized results list: artwork (`Track::artwork_url(120)`), title,
   artists · album, duration. Click a row to play it.
4. Now-playing bar: artwork, title/artists, play/pause, progress bar with
   elapsed/total time and click-to-seek, "preview" badge when `preview_only`.
5. UI polls `Player::state()` every ~250 ms; no other cross-thread plumbing.

## How to compare

Build each branch with `cargo build --release` and record:

* Release binary size (and bundled app size where applicable).
* Idle RSS after launch, RSS with 20 results and artwork loaded, RSS while playing
  (`ps -o rss= -p <pid>` or Activity Monitor "Memory").
* CPU while playing with the window visible vs. hidden.
* Cold start to first frame, clean build time, scroll smoothness.

## music-gpui (GPUI + gpui-component)

The GPUI client (`crates/music-gpui`), picked over Slint after the benchmark rounds below.

```sh
cargo run --release -p music-gpui
# no audio device / sandbox: fake playback from 20 s that "ends" at 80 s like a preview
MUSIC_DEMO_CLOCK=1 cargo run --release -p music-gpui
# dev-only offscreen screenshots (GPUI test-support; separate, slower build)
MUSIC_QUERY="daft punk" MUSIC_GPUI_SCREENSHOT="9:/tmp/search.png,9.5:@settings=eq,11:/tmp/eq.png" \
  cargo run --release -p music-gpui --features screenshot
```

| ![Home](docs/screenshots/shell-home.png) | ![Search](docs/screenshots/shell-search.png) |
|---|---|
| ![Queue panel](docs/screenshots/shell-queue.png) | ![Settings](docs/screenshots/shell-settings.png) |
| ![Dynamic accent](docs/screenshots/shell-dynamic-accent.png) | ![Pure black](docs/screenshots/shell-pure-black.png) |
| ![Equalizer section](docs/screenshots/shell-settings-eq.png) | ![Mini player](docs/screenshots/shell-mini-player.png) |

Browse & search (live YouTube Music data, `screenshot` build, 1180 pt wide window):

| ![Home feed](docs/screenshots/browse-home.png) | ![Search suggestions](docs/screenshots/browse-suggestions.png) |
|---|---|
| ![Search: all](docs/screenshots/browse-search.png) | ![Search: songs tab](docs/screenshots/browse-search-songs.png) |
| ![Artist](docs/screenshots/browse-artist.png) | ![Artist shelves](docs/screenshots/browse-artist-shelves.png) |
| ![Artist items](docs/screenshots/browse-artist-items.png) | ![Album](docs/screenshots/browse-album.png) |
| ![Playlist](docs/screenshots/browse-playlist.png) | ![Radio queue](docs/screenshots/browse-radio-queue.png) |
| ![Explore](docs/screenshots/browse-explore.png) | ![Charts](docs/screenshots/browse-charts.png) |
| ![Moods & genres](docs/screenshots/browse-moods.png) | ![Mood category](docs/screenshots/browse-category.png) |
| ![New releases](docs/screenshots/browse-new-releases.png) | ![Error with retry](docs/screenshots/browse-proxy-error.png) |
| ![Content & region](docs/screenshots/browse-settings-content.png) | ![Network](docs/screenshots/browse-settings-network.png) |

### Structure

```
src/
  main.rs            app init, window (restored frame), mod list
  app.rs             MusicApp: root layout (sidebar | header + page | queue panel, bar,
                     Now Playing overlay), navigation, search field, settings/theme glue,
                     update_app / read_app (how pages + components reach the app)
  playback.rs        play / queue edits / transport / volume / 250 ms poll / media keys
  actions.rs         shortcuts + macOS menu bar (global action handlers)
  router.rs          Route enum + Router (back/forward history, per-entry scroll offsets)
  pages/             one file per page; mod.rs: PageView, NAV (sidebar), build()
  components/        track_row (hover actions + context menu), card, shelf/grid/section
                     header/empty state (mod.rs), items (InnerTube items: card / row /
                     menu / shelf / quick picks / chips / header / loading + retry),
                     artwork (shared cache), sidebar, player_bar (+ progress.rs: the
                     progress / volume track element, bar_fx.rs: its animation state and
                     the play / pause background, np_visualizer.rs), queue_panel
  browse.rs          online pages: Load state, fetch (worker thread, app's InnerTube),
                     PageCache, Paging (infinite scroll), content filters, locale
  search_box.rs      header search: suggestions + recent searches dropdown;
                     search_history.rs: ordered, flushable history writes
  playlist_cover.rs  "Change cover…": image → square JPEG ≤ 2 MiB → upload
  radio.rs           radio / autoplay / play-an-album-or-playlist (InnerTube `next`)
  settings/          file.rs (settings.json model), panel.rs (SettingsPanel entity: state,
                     persistence, secrets, section list), one file per section, mod.rs
                     (SectionId + SECTIONS registry), widgets.rs
  queue.rs           queue model (pure, tested)
  theme.rs           dark / pure black / dynamic, Customize-theme tokens (Look → Resolved →
                     gpui-component Theme + AppColors / AppPalette), radius / density metrics;
                     palette.rs (Oklab, tones, quantizer, scorer, schemes), theme_state.rs
                     (applied look, artwork colours, 400 ms cross-fade), theme_script.rs
  settings/theme_prefs.rs, theme_ui.rs   Customize theme model + group
  settings/portable.rs, portable_ui.rs   settings / theme export-import, presets, Backup & sync
  settings/profiles.rs, profiles_ui.rs   appearance / behaviour profiles
  components/download_header.rs          "Download all" header (HeaderDownloadState)
  mini_player.rs     always-on-top mini player window
  tray.rs            menu-bar item (macOS)
  now_playing.rs     Now Playing: screen, header, backgrounds, transport, the first three
                     designs, lyrics pane; np_designs.rs (the other five designs),
                     np_fullscreen.rs (full screen button / shortcut / setting, who
                     entered it),
                     np_lyrics.rs (synced lyrics list: own layout, frame pacing, card
                     selection), np_region.rs / snapshot.rs (cached sub-views)
  card_render.rs     lyrics card image (tiny-skia + resvg, pure Rust); lyrics_card.rs its
                     dialog (preview, options, save / copy)
  lyrics.rs          LyricsService wrapper: fetch, prepare (duets, background vocals,
                     romanization), translation cache, cache hook
  karaoke.rs, anim.rs, backdrop.rs (blur, palette, glow lights), clock.rs (engine +
                     demo clock + smooth position)
  settings/prefs.rs  audio / lyrics / Now Playing / Discord activity / scrobble-rule
                     model; settings/prefs_ui.rs: their panel widgets + methods
  module_service.rs  provider modules: the shared `Modules` store, the module-first resolver
                     (player + downloads), keychain hook for secret module settings;
                     settings/modules.rs: the Modules section
  integrations/      SponsorBlock, Music Together (+ relay, host transfer), import / export,
                     AI content filter (ai_filter.rs), Chromecast (cast.rs: Engine::Cast),
                     device hand-off (devices.rs; settings/devices_ui.rs, qr.rs)
                     state + script actions (config.rs: their settings;
                     settings/integrations_ui.rs: sections; pages/together.rs, pages/import.rs)
  services.rs, secrets.rs, script.rs, util.rs, icons.rs
  recognize.rs       recognition session (Recognizer global entity: permission → capture →
                     signature → request → history → YouTube Music search);
                     pages/recognition.rs renders it; mic_permission.rs (macOS AVFoundation)
  settings/onboarding.rs  first-run guide overlay (reuses the settings sections)
  update_check.rs    update check + self-update flow (status, notifications, install on
                     quit) over music_core::updater; update_script.rs (@update-* actions);
                     identity.rs (name / ids from packaging/app.env via build.rs);
                     release_script.rs (script actions)
  i18n/              translations: t! / tp! / k! (mod.rs), CLDR plurals (plural.rs),
                     numbers / dates / relative times (format.rs), system language
                     (system.rs), live input placeholders (inputs.rs), catalog tests and
                     the English-literal lint (tests.rs); settings/language.rs: the picker
locales/<locale>/*.lang  the catalogs (English = source), embedded by build.rs via
                     i18n_parse.rs
```

### Extension points

* **Add a page:** add a `Route` variant (`router.rs`: `title`, `parse`), create
  `pages/<name>.rs` with a struct implementing `Render` and a `build(..) -> PageView`
  (pass the page's main `ScrollHandle` so back/forward restores the scroll position),
  add one arm to `pages::build`, and optionally one `NavItem` line to `pages::NAV`.
  Pages call into the app with `update_app(cx, |app, cx| app.play_list(..))`,
  `app.navigate(route, window, cx)`, `app.queue_add(..)`, and read shared state with
  `read_app(cx, |app, _| ..)`. Build UI from `components::{TrackRow, Card, shelf, grid,
  section_header, empty_state, page_scroll}`; images go through `components::artwork`.
  Online pages fetch with `browse::fetch(cx, |client, filter| .., |page, result, cx| ..)`
  (blocking InnerTube call on a worker thread with the configured locale), keep a
  `browse::Load<T>`, store their data in `browse::PageCache` (so back/forward and revisits
  don't refetch) and render `components::items::{shelf_view, item_card, ItemRow,
  load_state, more_footer}`.
* **Add a settings section:** add a `SectionId` variant (+ `key`), create
  `settings/<name>.rs` with `pub(super) fn render(panel, window, cx) -> AnyElement`, and
  register it in `settings::SECTIONS`. Persisted values go into `settings/file.rs`
  (every field has a default); change them through a `SettingsPanel` method that calls
  `changed()` and emits a `SettingsEvent` if the app must react.
* **Search history:** `MusicApp::record_search(query)` is called for every submitted
  search (in-memory list of 30 feeding the "Recent searches" dropdown) and also saves it in
  the library (`Library::add_search_query`, unless Privacy → "Pause search history");
  `set_recent_searches(..)` is seeded from the library at launch, `remove_recent_search`
  deletes one from both. Database writes go through one ordered worker
  (`search_history.rs`), flushed on quit, before reloading and before clearing; entries
  differing only in letter case are one entry in both lists. `Track::artist_refs` / `album_id` drive "Go to artist / album".
* **Persistent lyrics cache:** `MusicApp::set_lyrics_cache(Arc<dyn LyricsCache>)` swaps
  the in-memory cache (e.g. for the library database's lyrics table); the service is
  rebuilt around it and every later fetch reads / writes it.
* **What the engine plays:** `MusicApp::engine_track(track)` is applied both to `play`
  and to the preloaded next track (`sync_engine_next`); it swaps in a downloaded copy's
  `local_path` (`MusicApp::playable`, `store.rs`).
* **Library services** (`store.rs`, see [Library, account, downloads](#library-account-downloads-local-files)):
  `app.library()` (the SQLite `Library`, `None` if it couldn't open), `app.store.downloads`,
  `app.account_client()` / `app.youtube_auth()` (signing in also puts the account on
  `app.innertube` and the pages' `BrowseClient`, so browse pages are fetched signed-in),
  `toggle_like` / `set_liked`, `add_tracks_to_playlist` (dialog) / `append_to_playlist` /
  `create_playlist`, `download_tracks` / `delete_download`, `set_subscribed` (artist page
  button). Pages load library data with `pages::loader::Loaded` (re-queried when
  `store.revision` moves) and list songs with `pages::song_list::SongList` (virtualized,
  multi-select + action bar). The library database also backs the lyrics cache.

* **Recognition:** `crate::recognize::Recognizer::global(cx)` is the session (`listen`,
  `recognize_file(path)`, `cancel`, `show(entry)`, `phase`, `history`); `app.recognize_song`
  is the ⇧⌘R entry point.
* **Onboarding:** add a `Step` to `settings/onboarding.rs` (`STEPS`, `title`, `subtitle`,
  `icon`, a body arm — any `settings/<section>::render` can be reused via the panel).
  `app.open_onboarding(step, ..)` / `close_onboarding` (sets `settings.onboarded`).
* **Add a Now Playing design:** add a `NowPlayingLayout` variant (`settings/prefs.rs`:
  `ALL`, `title`, `key`, and `own_background` if it brings its colours), a
  `render_<design>` in `np_designs.rs` (reuse `artwork_shaped`, `progress_bar`,
  `times_row`, `transport_view`, `lyric_snippet`, `like_icon_button`), one arm in
  `render_now_playing_screen` (and `design_backdrop` for its own background), and a
  schematic preview in `settings/appearance.rs`. Keep it free of continuous frames: ask
  for timed renders with `Frame::wake_at` / `wake_in` (the time label already wakes once
  a second); a part that has to change at display rate belongs in a cached region
  (`np_region.rs`) or must be cheap.
* **Theme tokens:** colour our views with `cx.theme()` (gpui-component tokens, all
  derived from the look) or `theme::AppColors::get(cx)` / `theme::AppPalette::get(cx)`
  (accent, on-accent, secondary, tertiary, surface tint, scrim, text on artwork) — never
  literal colours outside artwork-coloured Now Playing designs. Corner radii go through
  `theme::radius(px)`, paddings through `theme::space(px)`, track rows are
  `theme::row_height()` tall. A new look option belongs in `CustomTheme`
  (`settings/theme_prefs.rs`, with a default that changes nothing) and `themed_colors`.
* **Profiles / theme files:** profiles carry whole top-level sections
  (`settings/profiles.rs::PROFILE_SECTIONS`), theme files `custom_theme`, `now_playing`
  and `appearance.theme` / `font_scale`; both also carry the player bar's sections listed
  in `settings/portable.rs::BAR_STYLE_KEYS`. A new field in one of these structs is picked
  up automatically; a new *section* is one entry in those lists. Minimal / Fast values:
  `profiles::minimal_settings`.
* **Player bar** (see [Player bar](#player-bar-redesign-progress-styles-backgrounds)):
  a progress style is a `ProgressStyle` variant (`settings/bar_prefs.rs`: `ALL`, `title`,
  `key`) plus an arm in `components/progress.rs::paint_track` (quads / one path per
  frame; positions in, nothing stored); a background is a `BarBackground` variant plus
  an arm in `bar_fx::BackgroundFx::layers`. Static by default: anything that moves on
  its own must ask for frames with `Frame::wake_in` at a capped interval only while
  playing, and say so in `PlayerBarConfig::animates` (and `least_resources` for the
  Minimal / Fast profile). A new bar control goes into `bar_layout` with a priority.
  Never request frames from the zones (`AppRegion`s): they are cached while the bar
  animates.
* **Renaming the app:** edit `packaging/app.env` only (see Install / build).
* **UI text** (see [Translations](#translations-ui-languages)): add the English string to
  `locales/en/<area>.lang` and use `t!("key")` / `t!("key", name = value)` /
  `tp!("key", count)`; an unknown key is a compile error. Never hard-code the app's name
  (`{app}` in the catalog). **Add a language:** create `locales/<code>/` with the English
  file names, translate, check with `cargo test -p music-gpui i18n::` (keys,
  placeholders, plural forms) and add its plural rule to `i18n/plural.rs` if the
  language isn't listed there.

### Features

* **Languages:** 18 UI languages, live switching, system default; see
  [Translations](#translations-ui-languages).
* **Shell:** sidebar (Home, Explore, Charts, Moods & genres, New releases, Library,
  History, Stats, Downloads, Local files, Import & export, Listen together, Settings), header with back/forward and the
  search field, routed content, player bar, queue panel, Now Playing overlay. Window
  title follows the page. Back/forward keep up to 64 entries; the 8 nearest keep
  their page alive (state + scroll), older ones are rebuilt and get their scroll offset
  back. Typing in the search field replaces the current search entry (no history spam).
* **Search field:** typing shows YouTube Music suggestions (`search_suggestions`,
  220 ms debounce, cached per query): completed queries plus direct hits (artists,
  songs, albums with artwork); with an empty field it lists recent searches (× removes
  one). ↑ / ↓ move through the list, Enter picks the highlighted entry or searches the
  text, Esc closes it. Picking a song suggestion starts its radio, an artist / album /
  playlist opens its page.
* **Search** page: **All** (top result card with Play / Shuffle / Radio and its songs,
  then one block per category with "See all") and tabs for Songs, Videos, Albums,
  Artists, Community playlists, Featured playlists, Podcasts and Episodes (fetched when
  first opened; virtualized rows; more results load as you scroll). Each query is its
  own history entry (replaced while you stay on search). A spelling correction shows as
  "Showing results for *X* · Search instead for *Y*" (the latter reloads All without
  correction) or "Did you mean *X*?"; the history keeps the typed query.
  Song rows: click plays the list from that row; hover shows play next / add to queue /
  more; right click (or "…") opens play, play next, add to queue, start radio, add to
  playlist, like, go to artist (one entry per artist with an id), go to album.
  Album / playlist / artist / podcast rows and cards open their page; their menu has
  Open, Play, Shuffle, Play next, Add to queue, Start radio and Go to artist.
* **Home:** personal sections from your listening above the YouTube Music feed, as in
  ArchiveTune (see [Home](#home) below): quick picks, community playlists, speed dial,
  keep listening, your YouTube playlists, forgotten favourites, "Similar to …" rows, then
  the feed with its mood chips, quick-picks grids, cards, "See all" and infinite scroll.
* **Sideways rows** (`components/hrow.rs`; every shelf, quick picks, chips, the Explore
  moods carousel): **‹ ›** next to the title (a page per click, snapped to a card, gliding
  per Motion), Shift + wheel / horizontal wheel / trackpad swipe over the row (smooth on
  Windows and Linux; the plain wheel stays with the page), click-and-drag with a 6 px
  threshold (the click on the card under the pointer is then dropped), a thin scrollbar on
  hover, and edge arrows on rows without a title.
* **Explore** (new releases / charts / moods shortcuts, a two-row moods carousel, the
  explore shelves), **Charts** (country picker with search; song and video charts as
  numbered lists of 20, artists as cards), **Moods & genres** (tiles per category →
  category page of playlists), **New releases** (album / single grid).
* **Artist page:** round art, name, monthly audience / subscribers, subscribed state,
  Play (top songs), Shuffle and Radio, description, top songs as a track list, albums /
  singles / videos / playlists / related artists as cards; "See all" opens the artist's
  items page (discography grid or song list, more as you scroll) or the playlist.
  **Album page:** art, type · year, linked artists, track count, Play / Shuffle / Radio /
  Add to queue, numbered tracks (albums over 200 tracks load the rest right away, with a
  Retry footer), other versions. **Playlist page**: author, track count, description,
  Play / Shuffle / Radio / Add to queue (/ Change cover… for your own playlists when
  signed in), tracks in a virtualized list that loads more rows as you scroll.
  **Podcast page** (`Route::Podcast`, `MPSP…`): art, publisher, episode count,
  description, Play / Shuffle / Add to queue / Save to library (signed in), episodes
  (art, title, date · length, two lines of description) virtualized with infinite scroll;
  click plays from that episode, the menu adds "Open episode page" (`Route::Episode`:
  Play, Add to queue, Go to podcast, full description). Episodes are videos and play
  through the normal resolver; "Go to podcast" replaces "Go to artist" in their menus.
* **Radio:** "Start radio" (track menus, song suggestions, top result, header buttons of
  artists / albums / playlists) replaces the queue with the radio mix (`InnerTube::next`
  with `RDAMVM…` / `RDAMPL…` / the artist's radio); while it plays, the next batch loads
  when three songs are left. **Autoplay similar songs** (Content & region, on by
  default): when an ordinary queue's last song starts, songs from its radio are added.
* **Loading, empty and error states** on every online page (spinner; error with Retry;
  "Load more" / Retry footer if a continuation fails). Fetched page data is cached for
  20 minutes (48 pages), so back/forward and revisits don't refetch; changing the
  content language / country, filters or the proxy clears it and reloads the page.
* **Content & region** settings: content language (41) and country (50) as searchable
  pickers (InnerTube `hl` / `gl`, applied live: pages reload, suggestions too), hide
  explicit (songs, albums, tracks, radio), hide music videos (OMV / UGC by video type:
  shelves, search, the Videos tab, playlists, albums — unless every track of the album is
  a video —, radio, queues, card actions), autoplay similar songs.
* **Network** settings: proxy Off / HTTP / HTTPS / SOCKS4 / SOCKS5 / SOCKS5h, host, port,
  user name, password (masked; kept in the keychain). Apply validates (host without
  scheme, port 1–65535, no credentials for SOCKS4), rebuilds music-core's HTTP agent
  (`http::configure`; an invalid proxy keeps the previous one) and reloads pages; "Test
  connection" fetches `youtube.com/generate_204` through it. Applied at launch before the
  first request (again with the password once the keychain has been read). **DNS**:
  System / Cloudflare / Google / Quad9 / Custom (https URL), "fall back to the system
  resolver", Apply, **Test DNS** (addresses of music.youtube.com and whether DoH, its cache
  or the system answered); `network.dns` in settings.json.
* **Queue** (`queue.rs`): play next, add to queue, remove, move (up/down buttons or drag
  and drop in the panel), clear, shuffle (current track first; turning it off restores
  the original order including tracks added meanwhile), repeat off / all / one (repeat-one
  replays on end, "next" still skips), history of played tracks. Shuffle and repeat are
  saved. "Previous" restarts past 3 s; the end of a track (including a ~60 s preview)
  plays the next one. Queue panel: now playing, up next, history (click to play again).
* **Settings page** with sections: Appearance (theme, text size, Now Playing layout +
  background + full screen on open, mini player layout + style), Playback (queue modes, quality, normalization, skip
  silence, auto-skip, crossfade, speed + pitch, output device, sleep timer), Equalizer (+ reverb, sound presets),
  Modules (provider modules, playback source), Lyrics (look, providers, translation,
  romanization), Content & region, Network, Privacy,
  Storage (file locations), Account (YouTube sign-in, planned), Scrobbling & Discord,
  SponsorBlock, Music Together, Spotify import, Backup & sync (settings / theme export and import), About (version, GPL-3.0 notice, ArchiveTune and Hummingbird credits). The old sheet
  is gone; the Now Playing gear opens the page.
* **Themes** (`theme.rs`, see [Theming round](#theming-round-customize-theme-dynamic-colours-profiles-downloads)):
  dark (gpui-component's), pure black, dynamic (Material-style scheme from the artwork),
  Customize theme (accent, darkness, surface tint, contrast, corners, density, font), six
  presets, theme files, profiles, text size 88–138 %. Applied to gpui-component's `Theme`
  and our `AppColors` / `AppPalette`.
* **Artwork cache** (`components/artwork.rs`): one cache for every view and both windows,
  LRU over the *decoded* size (width × height × 4 from the image header; 48 MiB, Settings
  → Storage → "Artwork in memory", 16 MiB in Minimal / Fast); evicting drops GPUI's
  decoded copy and its sprite-atlas tiles; images drawn in the last 3 s or held by Now
  Playing are never evicted. 4 dedicated fetch threads taking the newest request first,
  failed URLs retried after 30 s. Now Playing's 544 px art comes from it too (blur +
  accent for the last 8 tracks).
* **Mini player** (⇧⌘M, View menu, bar button): floating window in five layouts (bar
  400×124, compact, artwork card, lyrics, turntable — see [Now Playing extras](#now-playing-extras-round-sound-effects-mini-player-layouts-turntable)),
  artwork, title, previous / play / next, progress, the wheel for the volume; stays visible over other apps (macOS panel with
  `hidesOnDeactivate` off; Windows: made topmost with `SetWindowPos(HWND_TOPMOST)`, and
  as GPUI draws no title bar there, the top strip has a close button and is the drag area
  — `WindowControlArea::Drag` on Windows, `start_window_move` on Linux); position saved.
* **Menu-bar item** (macOS) / **notification-area icon** (Windows), `tray-icon`: current
  track, play/pause, next, previous, mini player, show window, quit. It coexists with
  GPUI's event loop (the status item is just AppKit; on Windows `tray-icon`'s hidden
  window is served by GPUI's message loop); menu events are drained by the poll. Windows
  shows the app logo (from `packaging/icons/app-logo-256.png`), the menu on a right click,
  the window on a left click. Not built on Linux (GTK / appindicator).
* **No menu bar outside macOS:** the header's **⋯** button (`actions::app_menu`) has
  Settings, Keyboard shortcuts, Check for Updates, About and Quit.
* **Windows shell** (`win.rs`): release builds are `windows_subsystem = "windows"` (no
  console; `MUSIC_CONSOLE=1` attaches to the parent console or opens one, and points
  stdout / stderr at it); a named mutex per settings folder keeps one instance — a second
  launch finds the first one's message-only window, gets its main HWND back and brings it
  to the front, waiting up to 5 s for a copy that is starting or quitting (update
  relaunch); "Animation effects" (`SPI_GETCLIENTAREAANIMATION`) feeds Motion → System.
* **Smooth wheel scrolling** (`smooth_scroll.rs`, Windows / Linux): one capture-phase
  listener, painted last in the main window, stops `ScrollDelta::Lines` events and replays
  them as pixel deltas from `on_next_frame` (36 px per line, ease-out cubic over 140 ms,
  90 ms with Reduced motion, at once with Off; notches add up, a reversal drops the rest;
  "one screen per notch" = 87.5 % of the window). Pixel deltas (trackpads), Ctrl / ⌘ +
  wheel and controls that `claim_wheel` first (progress tracks, the bar's volume) pass
  through. Frames only while a glide runs. `MUSIC_SMOOTH_WHEEL=0|1`; off on macOS.
* **Window frame** saved (content size, position, maximized) and restored if on screen
  (not while in full screen).
* **Full screen** (`np_fullscreen.rs`): Now Playing's header button, the "Toggle full
  screen" action (⌃⌘F on macOS, F11 elsewhere; View menu; editable) and "Full screen
  when Now Playing opens" (Settings → Appearance, off by default). A small tracker
  remembers whether the app entered full screen *for Now Playing*; only then does
  closing Now Playing leave it. `Window::toggle_fullscreen` only toggles and macOS
  animates the transition, so requests set a target and toggles are sent once nothing
  of ours is in flight (bounds observer + re-check timer, give-up after 3 s); a change
  nobody asked for (green button) drops target and ownership, so the user is never
  fought. Scripts: `@np-fullscreen[=on|off]`, `@np-fullscreen-auto`, `@fullscreen-status`.
* **Engine wiring** (`playback.rs`): the engine's `set_next` follows the queue on every
  poll and after `play` (shuffle, repeat-all wrap, repeat-one = the same track again,
  edits); when `PlaybackState::advance_count` grows (gapless / crossfade switch,
  auto-skip after a load error) the queue moves to the track the engine now plays
  without calling `play` (catching up if the queue changed after the preload). The bar
  shows "Buffering…" and "Couldn't play “…”, skipped". The demo clock mimics this
  (next track, advance count, speed, sleep timer), so it is testable without audio.
* **Playback options** (Settings → Playback, persisted, applied live): quality
  (low / normal / high), loudness normalization, skip silence, skip failing songs,
  crossfade 0–12 s (0 = gapless), speed 0.5–2× and pitch ±12 st with reset, output
  device (listed off-thread, saved by id, "not connected" when missing).
* **Sleep timer**: 5 / 15 / 30 / 45 / 60 min, end of track, a custom length (slider), off —
  in the bar (moon icon, remaining time as its label), the Now Playing header and the
  Playback section. "End of track" moves on to the next song and waits there paused.
* **Now Playing**: nine designs — split (artwork + controls | lyrics), big artwork
  (centered, the current and next lyric line below the controls), lyrics first (lyrics
  across the screen, artwork / title / progress / transport in a bottom strip), and,
  after ArchiveTune's player designs (`np_designs.rs`): **immersive** (full-bleed artwork
  fading into black, large type, the current lyric line, icon-only transport), **card**
  (a floating card: "playing from", square art, round shuffle / like buttons, flat
  progress with the audio format between the times, volume), **minimal** (type only:
  huge title and time, the window fills with colour from the left as the song plays),
  **editorial** (two tones from the artwork, a round cut-out cover, serif headline, a
  "bento" of PLAY / PAUSE pill, next / previous circles, progress, toggles) and **with
  queue** (artwork and controls beside the next eight songs, click to jump), **turntable**
  (a record with the artwork as its label and a tonearm that follows the song) — and four
  backgrounds: blurred artwork, gradient between two artwork colours, solid colour,
  animated glow (three soft lights in the artwork's colours that drift only while
  playing; pre-rendered images, since GPUI has no radial gradients). Immersive, minimal
  and editorial bring their own colours. Colours cross-fade between tracks. Design and
  background are also in the header's menu. Mini player style: theme or blurred artwork.
* **Music videos and theater mode** (`video.rs`, `theater.rs`, `music_core::video`; after
  Limusic): the song's music video, muted and following the audio clock, in Now Playing's
  artwork slot (Appearance → Music videos, off by default), and a chrome-free theater view
  (video or artwork filling the window, lyric line, fading controls; ⌘⇧T). See [Music
  videos and theater mode](#music-videos-and-theater-mode).
* **Lyrics cards** (`card_render.rs`, `lyrics_card.rs`; after ArchiveTune's
  `LyricsImageCard` / `LyricsShareDialog`): the share button in the lyrics toolbar
  switches the synced lyrics to selection (click up to six lines, the toolbar shows the
  count, Cancel / Create card…); the dialog previews the card and offers background
  (blurred artwork, album colour, dark, light), text alignment, size, shape (square
  1080², portrait 1080×1350, story 1080×1920) and the cover on / off, then **Save
  image…** (PNG through the system save dialog) or **Copy image** (PNG on the
  clipboard). The image is drawn offscreen in pure Rust on a worker thread: tiny-skia for
  the background (blurred / gradient), the glass panel and the rounded cover; the text
  laid out by the card renderer (word wrapping, characters of CJK text break anywhere,
  auto-fit from a length-based size down to a minimum, a gap between selected lines) and
  drawn by resvg/usvg, which shapes it with rustybuzz and falls back across the system
  fonts (kana / hanzi / hangul come from the system's CJK font). Both crates were already
  linked through GPUI.
* **Lyrics** (`lyrics.rs`): `LyricsService` with the provider order, switches and
  Paxsenix / BetterLyrics keys from Settings → Lyrics (also *Match the track's exact
  length* and *Ask sources in waves*); results cached in memory; the pane shows
  "Lyrics from LrcLib · Line-synced", a translate toggle and a reload button (searches
  again, skipping the cache). The label opens **Sources tried**: every provider in the
  order asked, with what it did (sync kind and "same length" / "different length", not
  found, error, timed out, "slower · stopped", not asked) and how long it took; a source
  whose lyrics arrived switches at once, any other is asked on click, *Automatic* forgets
  the choice. The choice is remembered per track (`lyrics-tracks.json` in the settings
  folder; the picked provider joins the first wave of later searches) and stored in the
  lyrics cache. Synced lyrics get **− / +** buttons that nudge their timing by 0.1 s for
  this track (remembered, up to ±10 s; the value between them resets it); clicking a line
  seeks with the nudge taken into account. Real word timings drive the per-word
  fill; line-synced lyrics light the whole line. Background vocals (smaller, italic,
  their own word timings) and duet singers (other side) when the provider has them.
  Romanization line per script (Japanese — kanji readings once the dictionary is
  downloaded: Settings → Lyrics → Romanization shows its size, a progress bar with Cancel,
  Remove; turning Japanese on fetches it the first time; it lives in the platform cache dir,
  `$MUSIC_CONFIG_DIR/cache/ja-dict` with that variable —, Korean, Chinese pinyin, Devanagari,
  Cyrillic, others). Translation (Google or any OpenAI-compatible endpoint, target
  language, off by default) is requested once per song and translator settings and kept in
  the library database (`CachedTranslator`), so reopening a song or restarting doesn't ask
  again; failures show with a Retry button, and a rate-limited one ("rate-limited this
  connection; try again in 2 min") retries by itself after the back-off. Text size, line spacing, left / center /
  right alignment, and six animation styles (None, Fade, Glow, Slide, Karaoke — the
  original renderer —, Apple) as variants of `KaraokeLine` (sweep vs. per-word fade,
  feather width, lift, scale, glyph halo). Click a line to seek; unsynced lyrics show as
  a plain scrollable list.
* **Scrobbling & Discord**: scrobble rules (percent, at most N minutes, ignore songs
  under N s); Discord activity type, name, details/state templates, large/small image,
  two buttons, show while paused (applied to the running presence without reconnecting).
* **Player bar**: three zones, five progress styles (Standard, Thick, Simple, Wavy,
  Equalizer), a background that reacts to play / pause (artwork glow, dynamic gradient,
  pulse), elapsed / remaining time, hover thumb + time bubble, volume with mute, scroll
  and a percentage bubble, lyrics button; static by default — see
  [Player bar](#player-bar-redesign-progress-styles-backgrounds).
* **OS media controls**, **Equalizer**, **volume**: unchanged (history below); the
  equalizer gained Warm and Night presets, a reverb and sound presets (Now Playing extras round),
  then reverb fine controls, convolution rooms, night mode, your own presets, a response curve
  and a perceptual volume curve ([Sound round](#sound-round-reverb-controls-convolution-rooms-night-mode-presets-eq-curve-volume-curve)).

### Home

Home is ported from ArchiveTune's (`HomeViewModel`, `HomeUseCases`, `HomeRepository`,
`HomeScreen`): personal sections built from the library database and recommendations made
from them, above YouTube Music's own feed. In order:

| Section | Made from |
|---|---|
| Category chips | YouTube's mood / genre chips (Energize, Relax, …). Picking one reloads the feed and YouTube's quick picks for it; the personal sections stay. |
| Quick picks | *From your favourites* (default): up to 4 seeds — the most played songs of all time, one per artist (the most recent songs before any play counts; signed in with too few, songs of the artists you hear most in the account's YouTube history) — and each seed's radio (`next`). Songs related to several seeds rank first, then by seed rank, position and a shared artist; seeds and songs saved to the library are left out; 20 are drawn from the best 60 not shown last time, so a refresh brings new ones. *From your last song*: the radio of the last song played (recent songs while it loads or fails). Before there is history: YouTube's own quick picks shelf, taken out of the feed. |
| Community playlists | The feed's community playlists shelf, moved up (title match in the content or UI language, else the one playlists-only shelf without "See all"). |
| Speed dial | Songs, albums, artists and playlists pinned with **Pin to speed dial** in their context menu (24, newest first; kept in the library database); **Shuffle** plays the pinned songs. |
| Keep listening | The most played songs of the last two weeks after the top five (those seed the quick picks), albums 3–10 and the artists you heard most (with artwork), mixed: up to 10 + 5 + 5. |
| Your YouTube playlists | Signed in: the account's library playlists, titled with the account name. |
| Forgotten favourites | Songs with at least 3 plays before the last 30 days whose listening time since is under 20 % of the time before (none at all counts), most listened first; 20 at random, as a quick-picks grid. |
| Similar to … | Two of the artists you heard most in the last two weeks (their artist page's last two shelves: fans also like, featured on) and one song (its "Related" tab: 8 songs, 4 albums, 4 artists, 4 playlists); **Open** goes to the artist or the song's album. |
| YouTube Music feed | `FEmusic_home` in the content language and country, signed in when you are, with infinite scroll. Headed **From YouTube Music · <country>** with **Change region** (Settings → Content & region, the country row) and **Hide**; YouTube's own quick picks and the community shelf carry the same label. |

**Loading.** The library sections are read on a worker thread first (a few ms) and drawn
at once; the feed and the recommendations follow as they arrive. A refresh makes at most
about 8 recommendation requests (4 radios, 2 artist pages, 1 `next` + 1 `related`, plus one
history request when signed in with too few seeds), at most 3 at a time, plus the feed and,
signed in, the playlists. Everything is cached for 20 minutes per account (the same
`PageCache` as the other pages); **Refresh** (next to the title) reloads it, opening Home
after the cache expired reloads it, and so do signing in or out, switching account or
channel, and changing the content language, country or filters. Hide explicit, Hide music
videos and the AI filter apply to every section, and disliked songs never show (not as
seeds, quick picks, "Similar to" items, keep listening, forgotten favourites or in the
feed; a song disliked from Home leaves its shelves at once).

**Why the feed looked unrelated.** Two things made the feed generic: Home was fetched at
startup before the keychain had returned the YouTube cookie, so even signed in the feed was
the anonymous one and stayed cached (nothing reloaded Home when the account arrived), and
the anonymous `visitorData` YouTube assigns was kept only for the running process, so every
launch started as a brand-new visitor and its first request (Home) carried none. Home now
follows the account (it reloads, with its own cache, when the account or channel changes)
and the anonymous visitor is kept in the library database across launches. The content
language / country were sent correctly (`context.client.hl` / `gl` from Content & region;
a first run takes them from the UI language and the system region).

**Where unfamiliar shelves come from.** With no listening history the personal sections
are empty, so the feed starts right after quick picks. It is YouTube Music's home for the
content country and language: a first run takes the country from the system region
(`i18n::system_region`, e.g. en-AE → `AE`, the UAE feed with shelves such as "Old School
Romance"), as ArchiveTune takes `gl` from the phone's locale. The header above the feed
says so; on a first run with a detected country Home also shows "Showing YouTube Music
for <country>, from your system's region" with **Change** (that session only,
`SettingsPanel::region_nudge`). Changing the country clears the page cache and refetches
Home; the feed's cache key also includes `gl` / `hl`. YouTube also weighs the request's
IP and the remembered anonymous `visitorData`, so an anonymous feed can stay close to the
local one after switching countries; signed in, the feed is the account's own.

**Options** (Settings → Content & region → Home, `home` in `settings.json`; all in the
settings search): **Quick picks** — From your favourites / From your last song / Don't
show; **Quick picks layout** — Cards (song cards with artwork) / List (compact rows, four
per column); **Category chips**; **Tonal backdrop** — a soft accent-coloured wash behind the
top of Home, not drawn while the app-wide artwork look (Appearance) colours the window; and
**Sections** — buttons that show or hide speed dial, keep listening, your YouTube
playlists, forgotten favourites, "Similar to …", community playlists and the YouTube feed.

| | |
|---|---|
| ![Home for a new user](docs/screenshots/home-new-user.png) | ![Home with history](docs/screenshots/home-history.png) |
| ![Home with history, further down](docs/screenshots/home-history-2.png) | ![Home options](docs/screenshots/home-settings.png) |
| ![Shelf ‹ › buttons](docs/screenshots/shelf-arrows.png) | ![A row scrolled to the middle](docs/screenshots/shelf-scrolled.png) |
| ![From YouTube Music header](docs/screenshots/home-from-youtube.png) | |

Differences from ArchiveTune: 4 quick-pick seeds instead of 6 and related songs from each
seed's radio only (ArchiveTune also asks `related`, then search, then a local cache), 2 + 1
"Similar to" rows instead of 3 + 2 — fewer requests per refresh; the community section
without its three-song previews per playlist; a refresh button and a 20-minute cache
instead of pull-to-refresh; and forgotten favourites also include songs not played at all
lately (ArchiveTune's query needs a recent play) with a minimum of 3 earlier plays. Shelves,
cards, grids and menus are this app's own (hover effects and play buttons included).

### Library, account, downloads, local files

| ![Library songs](docs/screenshots/library-songs.png) | ![Multi-select](docs/screenshots/library-select.png) |
|---|---|
| ![Playlist](docs/screenshots/library-playlist.png) | ![Add to playlist](docs/screenshots/library-add-to-playlist.png) |
| ![History](docs/screenshots/library-history.png) | ![Stats](docs/screenshots/library-stats.png) |
| ![Year in Music](docs/screenshots/library-year.png) | ![Year in Music, bars](docs/screenshots/library-year-bars.png) |
| ![Downloads](docs/screenshots/library-downloads.png) | ![Local files](docs/screenshots/library-local-files.png) |
| ![Account](docs/screenshots/library-account.png) | ![Paste cookie](docs/screenshots/library-cookie-dialog.png) |
| ![Storage](docs/screenshots/library-storage.png) | |

* **Services** (`store.rs`): `library.sqlite` and the download store (`media/downloads`,
  `media/cache`) are opened at startup in the settings directory (`MUSIC_CONFIG_DIR`
  respected); without them the app still works, library entries are disabled.
* **Play history**: the 250 ms poll counts wall time while a track plays; leaving it (next,
  end, another track, quit) records it with `record_play` once it played ≥ 30 s
  (ArchiveTune's default), unless Privacy → "Pause listen history". Downloaded copies are
  recorded under their YouTube id.
* **Saved queue**: tracks, current index, play order while shuffled, repeat mode and position
  are saved on every queue change, every 10 s while playing and on quit
  (`Library::save_queue`). On launch the queue comes back paused, showing its track in the
  bar; Play starts it and seeks to the saved position.
* **Likes**: heart on track rows (on hover, always once liked), the player bar and Now
  Playing; "Like / Remove from liked songs" in menus. Local DB, plus `rate_song` on YouTube
  Music when signed in.
* **Library page** (tabs replace the route): Songs (library = added, liked or local), Liked,
  Albums, Artists, Playlists (local and YouTube mirrors), Podcasts (the account's saved
  shows, fetched from YouTube Music when signed in), Downloaded, Local files. Song tabs:
  virtualized list, filter, sort (date added, title, artist, plays, listening time, last
  played; picking the current sort flips the direction), Play / Shuffle, and **Select**:
  checkboxes + action bar (play, play next, add to queue, add to playlist, like, download,
  remove from library / unlike / delete downloads). Albums / Artists: card grids with sort
  and "Saved / Subscribed only"; they open **library views** (`Route::LibraryAlbum` /
  `LibraryArtist`: the collection's songs, save / subscribe, "Open on YouTube Music" for
  real ids).
* **Playlists**: "New playlist" and "Add to playlist…" (dialog: pick an editable playlist or
  create one, optionally also on YouTube Music); `Route::LocalPlaylist` page with rename,
  delete (confirmation), per-row move up / down / remove, multi-select remove, and "Refresh"
  for YouTube mirrors. Edits to the account's own playlists go to YouTube Music as well
  (`edit_playlist` actions with `setVideoId`s); deleting a saved playlist removes it from
  the account's library.
* **History**: grouped by day (Today / Yesterday / date), play time per entry, remove an entry,
  clear (confirmation), "Show more" in pages of 300.
* **Stats**: 7 / 30 / 90 days, this year, all time — listening time, plays, unique songs /
  artists / albums, top songs / artists / albums, listening by hour and weekday; **Year in
  Music** (`Route::YearInMusic`) per year with history: totals, top song / artist, favourite
  hour, busiest day, month-by-month and hourly bars.
* **Download all** (`components/download_header.rs`): Liked / library songs, local
  playlists, YouTube playlists (loading their remaining pages first) and albums; state
  none / partial / downloading ("N of M", Cancel) / all ("Remove downloads"); batches
  go through `DownloadManager::download_many` (one lock, two workers). Storage →
  Downloads: **Download liked songs** and **Remove download when unliked** (both off).
* **Downloads**: "Download" / "Remove download" in every song menu and the selection bar;
  the page polls `DownloadManager::states()` (queued / downloading / done / preview only /
  failed, cancel and retry), lists downloads with size and delete, shows download and cache
  usage. Playback prefers the stored file (`local_file`: downloads always, cached copies when
  complete). Downloads are full files; one made while only previews were available is
  marked "preview".
* **Local files**: music folders and skipped folders (folder picker), Rescan with progress
  (`local_files::scan_with_progress`, new in music-core), the scanned tracks (filter,
  select); local cover art (`file://`) goes through the artwork cache.
* **Account** (Settings → Account, `login_webview/`): on macOS **"Sign in with Google…"** opens a window with a
  WKWebView child (wry `build_as_child` on the GPUI window's NSView, a persistent data
  store of its own, Safari user agent) on Google's sign-in page continuing to music.youtube.com; once
  there with a SAPISID cookie, the `.youtube.com` cookies are read from WebKit's cookie store
  (`getAllCookies` + a channel polled by a GPUI timer — wry's `cookies()` spins the run loop
  and would re-enter GPUI) and the window closes. On Windows the same flow runs in a plain
  Win32 window with a WebView2 on a thread of its own (`login_webview/webview2.rs`): a
  child of a GPUI window would be covered by GPUI's topmost DirectComposition target, and
  creating WebView2 waits by pumping messages, which would re-enter GPUI. Persistent
  profile, user data in `<local data>\SignIn`; once a second the address is checked
  and on music.youtube.com `ICoreWebView2CookieManager::GetCookies` is asked
  (asynchronously); GPUI awaits a oneshot with the result. No WebView2 runtime → a
  notification and the cookie dialog. Everywhere: **"Paste cookie…"** with
  step-by-step instructions (copy the `cookie` request header from the browser's dev tools).
  The cookie goes to the keychain (`Secret::YouTubeCookie`); the account card shows avatar,
  name, handle / e-mail; channels (brand accounts, `account_channels` → `data_sync_id`) and
  the Google account of a multi-account login (`auth_user`, `X-Goog-AuthUser`) can be
  switched. Which Google accounts the login holds is found by probing `account/account_menu`
  for index 0, 1, … without a channel until one fails or repeats (`InnerTube::google_accounts`;
  at sign-in, at startup and on every sync, in the background). Only those are offered,
  by name / e-mail / avatar; with one, a note explains how to add more. Google's
  `ListAccounts` would need `.google.com` cookies (CrateTune keeps only the `.youtube.com`
  ones), and `accounts_list` lists channels, not Google accounts, so probing the call
  switching itself relies on is the one that needs nothing new. A switch is saved only
  after the new account answered (failure: previous account kept, "That Google account
  isn't signed in in this session"); a saved index that left the login is reset to 0 at
  startup. Sign out forgets cookie and account
  (synced data stays) and clears the sign-in web view's profile.
  **Keeping the session alive** (`innertube/session.rs`, `innertube/cookies.rs`,
  `session_keeper.rs`): every `Auth` handed out shares one `Session`, so the browse client,
  the account client and the playback resolver sign with the same current cookie.
  Signed-in responses' `Set-Cookie` lines (Google rotates `__Secure-1PSIDTS`,
  `__Secure-3PSIDTS`, `SIDCC`, `__Secure-1PSIDCC`, `__Secure-3PSIDCC`) are merged into it
  like a browser does (replace by name, `Max-Age=0` / past `Expires` deletes, only from
  `https://` YouTube / Google hosts, only youtube.com cookies) and written back to the
  keychain at most once a minute and on quit, only when the value changed. Requests are
  signed `SAPISIDHASH … SAPISID1PHASH … SAPISID3PHASH …` like the web client (the 1P / 3P
  parts from `__Secure-1PAPISID` / `__Secure-3PAPISID` when present). A request YouTube
  rejects as signed out (401, or a 403 / error body saying so) triggers one **silent
  renewal** at most every 10 minutes: the sign-in web view, never shown (macOS: a
  WKWebView outside any window; Windows: a hidden WebView2 window), loads
  music.youtube.com on the persistent profile, waits for the page's `LOGGED_IN` flag and
  reads the cookies like the sign-in does; the request is then retried once. Pages that
  may be signed in fall back to anonymous meanwhile. If the renewal fails (always on
  Linux, which has no sign-in web view), one notification says "Your YouTube Music sign-in
  expired" with **Sign in again** (Settings → Account shows it too), likes wait in the
  rating queue without using up their attempts, syncs stop at the first rejected request,
  and the queue is sent once the session works again. Profile locations: Windows
  `%LOCALAPPDATA%\cratetune\data\SignIn` (deleted on sign-out; if WebView2 still holds
  it, a `SignIn.clear` marker gets it deleted before its next use); macOS 14+ a
  `WKWebsiteDataStore` with its own identifier under `~/Library/WebKit/<bundle id>/`,
  macOS 11–13 the app's default WebKit store (emptied on sign-out). **Unverified against
  Google:** whether YouTube's InnerTube responses actually carry rotating `Set-Cookie`
  lines, and whether a background page load renews an expired session. **Sync now** (also right after signing in / switching) mirrors liked
  songs, library songs, saved albums, subscriptions and playlists (with entries and
  `setVideoId`s) into the database; YouTube wins for likes / saved albums / subscriptions /
  playlist mirrors, local-only items are untouched. The artist page's Subscribe button and the library artist views subscribe /
  unsubscribe (`set_subscribed`).
* **Account sync, likes and dislikes** (`youtube_sync.rs`, `account.rs`,
  `music_core::library::ratings`). ArchiveTune runs `SyncUtils.performFullSync` when the
  app starts signed in, after sign-in and on an account switch (authoritative there), and
  `syncLikedSongs` when the Liked page opens, all gated by `YtmSyncKey` (default on); it
  has no dislike and never reads YouTube's `likeStatus`. CrateTune does exactly the same
  (no timers, no focus syncs, no per-song like checks): start / sign-in / **Sync now** run
  a full sync, an account switch a full *authoritative* one, the Liked tab (opened, or its
  **Sync now**) the liked songs. Likes are only added (timed between their neighbours,
  `reconcileLikedSongTimestamps`); local likes `LM` doesn't list go only on an
  authoritative sync. Library songs (`FEmusic_liked_videos`, leaving the library keeps a
  like), albums, subscriptions and playlists follow YouTube's lists except when a list is
  empty (then only an authoritative sync removes); a playlist answered empty keeps its
  songs. The playlists' names are saved before any songs, so they show at once. One sync
  at a time (`SyncSchedule`): a request made meanwhile waits and runs after, unless the
  finished one covered it. Settings → Account → **Sync with YouTube Music automatically**
  (`library.auto_sync`, default on; ArchiveTune's `YtmSyncKey`) turns off all but **Sync
  now**. Local files and ratings still queued keep their state. A library browse YouTube
  answers as signed out is an error, never an empty library.
  **Dislike** (track menus, Now Playing's Split layout beside the heart, an
  optional player-bar item off by default): `like/dislike`, `song.disliked_at` (schema
  v2, additive), unlikes, skips the playing song ("Skip songs you dislike", default on,
  as YouTube Music does), and disliked songs are left out of radio / autoplay batches;
  taking it back sends `like/removelike`. **Offline**: a like / dislike YouTube didn't
  take is saved locally and queued (`pending_rating`, latest wish per song, dropped after
  20 failures); it is sent every 5 min and before each sync, cleared on sign-out /
  account switch. The Liked tab shows "Synced with YouTube Music 5 min ago" and a
  **Sync now** button (liked songs only). **Not verified against a real account**: all of
  this ran against fixtures and loopback fakes only.
* **Privacy**: pause / clear listen history, pause / clear search history (submitted searches
  are stored via `record_search`). **Storage**: file locations, play-cache limit (128 MB–8 GB),
  usage and clear, optional "cache played songs", artwork kept in memory (16–192 MB), download folder + usage, **backup export /
  restore** (library database + settings JSON without secrets, window frames or account;
  restoring keeps the current sign-in) followed by a "Restart now" prompt (`cx.restart()`).

### Several accounts, browser sign-in, YouTube history

* **Several accounts** (`account_list.rs`, after Zuno and Limusic). `library.account` is the
  account in use, `library.saved_accounts` the other signed-in ones (name, avatar, e-mail,
  `auth_user`, `data_sync_id`, a local `id`, `login_key` = a hash of the cookie's `SAPISID`,
  the sign-in `profile`, `added_at`, ratings still owed to YouTube). The active cookie stays
  in `Secret::YouTubeCookie`; each saved one is the keychain entry `youtube-cookie@<id>`
  (`secrets::account_cookie_key`, settings-file fallback as for every secret). A sign-in
  while signed in is planned by `account::plan_sign_in`: the same identity (login + Google
  index, or e-mail + channel) renews the account in use, a saved one is signed in again and
  switched to, anything else is added and switched to. A switch (`activate_account`) reads
  the saved cookie off the UI thread, then at once: the outgoing account goes to the list
  with its *current* (rotated) cookie, the incoming one gets a new `Session` (hooks
  attached), the pending rating queue moves to the outgoing account's config and the
  incoming account's queued ratings go back into the queue, pages are rebuilt
  (`refresh_pages`: Home's cache is per account), `account_after_cookie` refreshes the
  profile and an authoritative `Trigger::AccountSwitch` sync replaces the YouTube-owned
  parts of the library. The keychain moves run in one background job in a safe order
  (outgoing saved first, then the active entry, then the incoming key deleted;
  `settings/account_secrets.rs`). **Per account vs shared:** one library database; liked
  songs, library songs, saved albums, subscriptions and YouTube playlist mirrors are
  YouTube's and re-synced on a switch; local files (and their likes), local playlists,
  history, stats, downloads and search history are shared and never touched by a switch.
  **Sign-in profiles** (`login_webview::plan_profile`): each account that signed in through
  the window has its own WebView2 folder (`SignIn` for the first, `SignIn-<id>`) or macOS 14+
  `WKWebsiteDataStore` identifier; macOS 11–13 have one store, emptied before another
  account signs in there. Silent renewals load the account in use's profile and are
  accepted only if the renewed cookie is the same login (`innertube::login_key`).
  Accounts saved before this have no `login_key` and keep the old profile
  (`AccountConfig::sign_in_profile`).
* **Sign in from your browser** (`music_core::browser_cookies`, `browser_import.rs`, after
  refryt). Discovery looks at file names only (per OS: Chrome, Edge, Brave, Arc, Vivaldi,
  Opera, Chromium profiles with `Network/Cookies`; Firefox profiles with `cookies.sqlite`;
  Safari's `Cookies.binarycookies`), newest first, with profile names from `Local State` /
  `profiles.ini`. The chosen store is copied to a private temp folder (deleted after) and
  only `host_key = 'youtube.com' OR LIKE '%.youtube.com'` rows are read. Chromium values:
  `v10`/`v11` AES-128-CBC with PBKDF2-HMAC-SHA1(`saltysalt`; 1003 rounds with the macOS
  Keychain's "<Browser> Safe Storage" password, 1 round with libsecret / KWallet /
  `peanuts` on Linux), `v10` AES-256-GCM on Windows with `Local State`'s DPAPI-sealed key,
  the SHA-256 host prefix of database version 24 dropped; `v20` (app-bound encryption) is
  reported, and Windows profiles whose `Local State` has `app_bound_encrypted_key` are
  listed as locked. The header is then signed in like a pasted cookie (`sign_in_from`), which
  checks the account. Tested with fixture databases encrypted with test keys only.
* **YouTube history** (`innertube/playback_report.rs`, `play_report.rs`, after ArchiveTune's
  `registerPlayback` and Zuno's play report). `library.report_plays` (default on; off while
  the listening history is paused, for local files and while the session is expired):
  5 s into a song a signed-in `player` request (with `playbackContext`) gives
  `playbackTracking`; `videostatsPlaybackUrl` is pinged (`ver=2`, `c=WEB_REMIX`, `cver`, a
  fresh 16-character `cpn`, `rtn=0`), then `videostatsWatchtimeUrl` every 30 s and at the
  end (`st`/`et` = the ranges actually heard, clamped to the wall time; `final=1` last).
  Pings are signed like InnerTube calls and only ever sent to `*.youtube.com`.
* **Home → "Jump back in"** (`continue_card.rs`): `history_items` (`FEmusic_history`, with
  `startTimeSeconds` / `playbackProgressPercentage` as a resume position) is read when Home
  is shown, at most every 3 minutes; the card offers the newest entry unless it is the last
  local play, playing now, dismissed (`library.continue_dismissed`) or a local file.
  **Resume** starts the song's radio and seeks to the saved position once it plays.
* **Unverified against Google / real browsers:** real multi-account switching, whether
  YouTube accepts and files the reported plays, whether history entries carry a position,
  and real browser imports (macOS Keychain prompt, Windows DPAPI and app-bound encryption,
  libsecret / KWallet, Safari's Full Disk Access).

### Provider modules (`.arch`)

| ![Modules section](docs/screenshots/modules-installed.png) | ![Install review](docs/screenshots/modules-review.png) |
|---|---|
| ![Settings form](docs/screenshots/modules-settings-form.png) | ![Diagnostics and log](docs/screenshots/modules-diagnostics.png) |
| ![Now Playing from a module](docs/screenshots/modules-now-playing.png) | ![Bar: module source badge](docs/screenshots/modules-bar.png) |
| ![Catalog](docs/screenshots/modules-catalog.png) | |

A module is a JavaScript provider in an `.arch` package (ZIP with `manifest.json`,
`provider.js`, optional `icon.png`) that implements `searchTracks(query, limit, context)` and
`getTrackStreamUrl(trackId, quality, context)`. The format and the JavaScript API v1 are
ArchiveTune's (`MODULES.md` in the ArchiveTune repository, ported in `music_core::modules`);
existing v1 packages install unchanged. The song keeps its identity (title, artists, library
entry, queue position): a module only supplies its audio. **No module, catalog or provider is
bundled or preconfigured.**

* **Playback** (`ModuleResolver`): for a YouTube song, each enabled module in priority order is
  searched with "title + primary artist"; the recording matcher (ArchiveTune's
  `ModuleTrackMatcher`: Jaro–Winkler ≥ 0.9 on normalized title and primary artist, matching
  live / remix / remaster / … markers, explicit flag, duration within max(5 s, 5 %)) picks the
  best acceptable result, and its stream URL plays. 15 s per module, 30 s for the sequence;
  results are cached until a minute before the URL expires (misses 30 s, failures 10 s). Then
  YouTube, unless the source is "Modules only". A module URL that expires (its declared
  `expiresAt`, or 401/403/410 mid-stream) is resolved again through the same module, past
  this cache (`ModuleResolver::refresh_track`), and the download resumes at the same byte.
  Local files never go through modules. Streams
  are any HTTP(S) URL with the module's headers, played while they download (FLAC, ALAC,
  MP3, AAC/M4A, Ogg Vorbis/Opus, WAV, AIFF); HLS / DASH results are rejected. Downloads use
  the same resolver, so a module source is downloaded as the full file.
* **Install**: from a file, a direct package URL, a descriptor (`{"download": …}`, followed up to
  4 deep, cycles rejected) or a catalog (`modules` / `category:*` / `external_sources`, an HTML
  page linking its `index.json`). Packages are validated before review (ZIP entries and sizes,
  4 MiB package / 128 KiB manifest / 3 MiB script / 256 KiB icon, nesting ≤ 32, `format` /
  versions, `sha256` and `iconSha256`, identity, capabilities, typed settings, quality options,
  runtime features, `minAppVersion`) and the script is run once to check that its exports match
  the declared capabilities. Updates revisit the import URL; catalog entries are checked against
  their `sha256`. Codes such as `ARCH_CHECKSUM` follow MODULES.md's diagnostics table.
* **Sandbox** (one QuickJS engine thread per module): ECMAScript built-ins plus the v1 host
  APIs — `fetch` (HTTP(S) only, app proxy, 8 MiB bodies, 10 / 15 / 20 s timeouts, 8 concurrent
  and 64 requests per call, redirects drop credentials across origins), `Headers`, `URL`,
  `URLSearchParams`, `TextEncoder` / `TextDecoder`, `atob` / `btoa`, `Blob`, `FormData`,
  `setTimeout` (≤ 128, ≤ 15 s), `AbortController`, `console` (to the module's log) — and the
  helpers `storage` (1 MiB per installation), `utils` (SHA-256/SHA-1/MD5, UUID, Base64) and
  `crypto.getRandomValues` / `randomUUID`. No files, no `require` / `import()`, no process
  access. 32 MiB heap, 1 MiB stack, interrupted at the deadline; a failed engine is discarded.
* **Settings → Modules**: playback source (YouTube only / modules first, then YouTube /
  modules only), install from file / URL / catalog URL with a review card (icon, identity,
  capabilities, required settings, checksum), installed modules in priority order (icon, name,
  version, author, capabilities, enable switch, move up / down, uninstall with confirmation),
  a settings form generated from the manifest (text, password with reveal, number / integer
  with bounds, toggle, select incl. `qualityOptions`) with Save, Check, Check for update, and
  diagnostics (last check, last song's outcome — resolved / no match + reason / failure code —,
  the module's log, copy diagnostics). Catalogs list their entries with Install / Update.
* **Where the audio comes from**: a badge in the bar and the Now Playing header —
  "YouTube · AAC 128 kbps", "Echo (test provider) · FLAC 16/44.1", "File · …" — from the decoder.
* **Storage**: `modules/registry.json` in the settings directory (0600) holds installed modules,
  order, switches and non-secret settings; secret settings (passwords, token-like keys) go to
  the keychain (`module.<installation>.<key>`; with `MUSIC_SECRET_STORE=file`:
  `modules/secrets.json`, 0600); script storage in `modules/storage/`. Backups do not include
  modules yet.

**Verified in the app** (release `screenshot` build, temporary `MUSIC_CONFIG_DIR`,
`MUSIC_SECRET_STORE=file`, real output device muted with `MUSIC_VOLUME=0.0`, screen locked):
the echo module served by `module_server` was added through a catalog URL, installed from its
URL (review card), configured (server URL, token as a secret), checked ("Ready"); with "Modules
first" the YouTube search hit "Instant Crush (feat. Julian Casablancas)" played as a 338 s
FLAC from the local server (badge "Echo (test provider) · FLAC 16/44.1", lyrics and artwork
from YouTube Music as usual), was seeked to 320 s and played to its real end — not a 60 s
preview —, then the engine advanced gaplessly to the next song, which the module didn't have:
it fell back to YouTube (badge "YouTube · AAC 128 kbps", "Preview"), and the diagnostics show
both outcomes ("Resolved · lossless:…", "No results"). **Not verified:** a real third-party
provider (none is bundled), the macOS file picker for "Install from file…" (the same import
path ran via `@module-install=PATH`), keychain storage of secret settings (the file store was
used), HLS / DASH sources (rejected by design), Windows / Linux.

Authoring: `cargo run -p music-core --example pack_module -- <dir> <out.arch>` packs and validates
a provider directory (adds `sha256` / `iconSha256`), `cargo run -p music-core --example
module_server -- <dir> [port]` serves files locally. `crates/music-core/tests/fixtures/modules/echo`
is a small test provider that serves the files listed in a server's `catalog.json`; the
`modules` integration tests use it against a local server (install validation, sandbox limits,
search → match → stream → full decode through the headless player, chaining / fallback, URL /
descriptor / catalog installs and updates, secrets, downloads).

### Integrations: SponsorBlock, Music Together, playlist import / export

(Relay, host transfer, Chromecast and the AI content filter:
[next section](#integrations-round-2-relay-host-transfer-chromecast-ai-filter-potoken).)

| ![SponsorBlock: Skip chip](docs/screenshots/integrations-sponsorblock-ask.png) | ![Settings: SponsorBlock](docs/screenshots/integrations-settings-sponsorblock.png) |
|---|---|
| ![Together: host](docs/screenshots/integrations-together-host.png) | ![Together: guest](docs/screenshots/integrations-together-guest.png) |
| ![Together: approval](docs/screenshots/integrations-together-approval.png) | ![Settings: Music Together](docs/screenshots/integrations-settings-together.png) |
| ![Import: matching](docs/screenshots/integrations-import-progress.png) | ![Import: results](docs/screenshots/integrations-import-results.png) |
| ![Settings: Spotify import](docs/screenshots/integrations-settings-spotify.png) | ![Import: saved](docs/screenshots/integrations-import-page.png) |
| ![Together: start or join](docs/screenshots/integrations-together-idle.png) | ![Together: waiting for approval](docs/screenshots/integrations-together-waiting.png) |

* **SponsorBlock** (Settings → SponsorBlock; on by default, `music_offtopic` only): when a
  song starts, its segments are looked up on a worker thread (`music_core::sponsorblock`,
  hash prefix only, cached per video / categories / server). While it plays, the poll skips
  a segment once per pass: *Skip automatically* seeks to its end and shows "Skipped:
  Non-music section (22 s)"; *Ask* puts a "Skip non-music section (19s)" chip next to the
  transport buttons until the segment is over. Categories: non-music section, sponsor,
  intro, outro, self-promotion, interaction, preview, filler, hook. Server URL (https only,
  validated), "Forget looked-up segments". Local files and guests of a Together session never
  skip on their own (a host's skip reaches guests through the room state).
* **Listen together** (sidebar; Settings → Music Together for name, port 42117, "guests can
  add songs", "guests can control playback", "approve guests"). **Host:** *Start session*
  listens on the port (all interfaces) and shows a `music-together://join?host=…&port=…&sid=…&key=…`
  link (random session id + key; "Copy code" gives `host|port|sid|key`). The room state —
  current track + up next (YouTube songs only), playing, position from the smooth clock,
  repeat / shuffle — goes out on every change and every 500 ms, stamped with the server
  clock. People list with *Let in* / *Decline* for waiting guests and *Remove* / *Ban*;
  room switches apply live. Guests' requests run through the normal player methods (play /
  pause / seek / next / previous / jump / repeat / shuffle; suggestions as *Play next* /
  *Add to queue* with a notification). **Guest:** *Join* with the link; the guest's queue
  becomes the room's, its player loads the host's track and seeks when it is more than
  0.7 s off (0.15 s while paused), using the host position + the message's age converted
  through the heartbeat clock offset; play / pause follow. Local shuffle is off while in a
  session. *Play next* / *Add to queue* anywhere in the app become suggestions to the host;
  previous / play / next on the page are requests (when the host allows). Kicks, bans,
  declined joins, a host that ends the session or goes silent for 15 s end the guest's
  session with a message. Across networks: a self-hosted relay and **Make host** (host
  transfer), see the next section. (Since then: modes, the guest's own controls instead of
  the page's buttons, reconnecting instead of ending: see [Listen together
  round](#listen-together-round-modes-your-own-controls-friend-groups-lasting-sessions).)
* **Import & export** (sidebar): *Choose a file…* (Exportify CSV of a Spotify playlist,
  M3U / M3U8, or our own CSV / JSON), or — after connecting Spotify — a playlist link, one
  of *Show my playlists*, or *Liked songs*. The job reads the source, then matches every
  song on YouTube Music (4 searches in flight, progress bar, Cancel; tracks that name a
  YouTube video are taken directly). Results: found / not found counts, *Save N songs as a
  playlist* (name from the source, editable) → a local library playlist, a "Not found"
  list with the best guess (*Use guess*) and a search button, and the found songs as normal
  track rows. The job keeps running when you leave the page. *Export a playlist*: every
  library playlist as CSV (video id, title, artists, album, duration, URL), M3U8 (EXTINF +
  YouTube Music links / local paths) or JSON (full metadata; re-imports without matching).
* **Spotify** (Settings → Spotify import): uses the official Web API with *your own* app
  (developer.spotify.com → create an app → add the shown redirect URI
  `http://127.0.0.1:43819/callback` → paste its Client ID → Connect). The browser opens
  Spotify's consent page; a one-shot loopback listener takes the code (PKCE, no client
  secret); the refresh token goes to the keychain, the display name to the settings.
  ArchiveTune's `sp_dc`-cookie login is **not** implemented: Spotify's web-player token
  endpoint needs a TOTP generated from a secret extracted from the web player (ArchiveTune
  fetches it from a third-party gist), which isn't a legitimate client flow. Without an
  account, export the playlist with Exportify and import the CSV.

**Verification** (screen locked; `screenshot` build; temporary `MUSIC_CONFIG_DIR`s with
`MUSIC_SECRET_STORE=file`; `MUSIC_VOLUME=0.0`):

* SponsorBlock, real device (muted), `@play-id=kJQP7kiw5Fk` (a music video with locked
  `music_offtopic` segments): the live lookup returned 0–21.8 s and 249.4–281.5 s; in *Ask*
  mode the chip appeared at 0:06, `@sb-skip` landed at 21.8 s; in *Auto* mode `@seek=2` was
  followed by a skip to 21.8 s 0.35 s later. `music-core` unit tests cover the hash prefix,
  response filtering / merging (fixture), URL validation and the skip tracker; an ignored
  test hits the live API.
* Together, three app instances on one machine (demo clock): host "Hana" started a session
  (port 42117, LAN address in the link), guest "Ann" joined from the link file; the guest
  took the room's 10-song queue, loaded the host's track and seeked to the host position:
  1 s later guest 31.9 s vs host 31.6 s (+ message age), clock offset 2288 ms, both
  playing. Ann's suggestion arrived as *Play next* on the host ("Ann suggested …"), her
  pause request was refused while control was off (server error → notification) and
  applied after `@together-allow=control:on` — the host paused at 50.4 s, both guests
  followed within 0.2 s. With approval on, "Bob" waited (redacted room state, "Waiting"
  tag), `@together-approve` let him in, and he synced (seek to 45.2 s). Bob quitting shows
  "Bob left (Connection lost)". Unit tests: wire format (camelCase / `type` like the Kotlin
  classes), queue hash, links, clock estimate and the offset sign, the guest sync planner,
  and an end-to-end localhost session (wrong key, join, room state, clock, suggestion,
  refused / allowed control, approval, ban + rejoin refused, leave, host ends session).
* Import: an Exportify CSV (6 songs, one made up) → 5 matched with score 1.00 (Instant Crush,
  Get Lucky radio edit, Hello Goodbye, Shape of You, Blinding Lights), the made-up one
  unmatched with a 45 % best guess; saved as "Spotify mix"; exported as M3U8 / CSV / JSON,
  and the JSON re-imported as 6 direct hits without searching. Unit tests: Exportify +
  own CSV, M3U, JSON round trips, YouTube links, the matcher (recording / cover / duration
  cases) and the resolver (direct / matched / unmatched / cancel).
* Spotify: PKCE (RFC 7636 vector), authorize URL, loopback redirect (code, state mismatch),
  playlist-id parsing and the playlist-items JSON (fixture) are unit-tested.

**Not verified:** the Spotify sign-in and API calls against Spotify (no developer Client
ID available here — they are implemented per the documented Web API; Spotify's 2026
development-mode changes renamed `/playlists/{id}/tracks` to `/items`, the client tries
`/items` first and falls back), Together between two different machines / through a
firewall prompt, Together with real audio on both sides (only demo clocks), drag of the
progress bar by a guest (it is overridden by the host's state), physical input.

### Integrations round 2: relay, host transfer, Chromecast, AI filter, PoToken

| ![Together: hosting via relay](docs/screenshots/integrations2-together-relay-host.png) | ![Together: after a host transfer](docs/screenshots/integrations2-together-transferred.png) |
|---|---|
| ![Settings: Music Together (relay)](docs/screenshots/integrations2-settings-together.png) | ![Settings: AI content filter](docs/screenshots/integrations2-settings-ai-filter.png) |
| ![Casting (player bar)](docs/screenshots/integrations2-casting.png) | ![Settings: Chromecast](docs/screenshots/integrations2-settings-cast.png) |
| ![AI filter: "christmas songs" with holiday music hidden](docs/screenshots/integrations2-ai-filter-search.png) | |

* **Host transfer** (Listen together → a guest's **Make host**): the host sends that guest
  `host_transfer` with the room (queue, position stamped with its clock, repeat, room
  settings), the client ids that may rejoin without approval (everyone admitted + the old
  host) and the banned ones. The guest's app starts its own server with the same session id
  and key (`TogetherServer::start_with` + `HostOptions`; LAN: its port, relay: the same
  relay with the room's secret), takes over the queue / position / repeat / settings and
  answers `host_transfer_ready` (its LAN address). The old host broadcasts
  `host_transferred`; every `TogetherClient` reconnects on its own (same client id and
  name, waits for the welcome, retries refusals for 15 s, resets its clock and the sync
  planner), the old host stops its server and joins as a guest. ArchiveTune's bare
  `host_transfer` / `host_transferred` messages still decode.
* **Relay** (now the default way to host, see [Together
  online](#together-online-room-codes-and-the-default-relay)): the
  host keeps one WebSocket to a [`music-relay`](#relay-server-music-relay) server and
  serves the guests it tunnels in; the link is `music-together://join?url=wss…&sid=…&key=…`
  and works from any network. Guests speak the normal protocol to the relay URL, so the
  session logic (key, approval, heartbeats, requests) is the same code as on the LAN (a
  `Link` trait over a direct connection or a tunnelled one). The relay re-routes on a
  transfer: the new host claims the room with its secret, new connections go to it,
  connections to the old host stay with it until it leaves.
* **Chromecast** (player bar Cast button, Settings → Chromecast): devices are found with
  mDNS when the menu / section opens (4 s); casting swaps the engine for `Engine::Cast`,
  which plays the queue on the device and reports its state back as `PlaybackState`, so the
  player bar ("Casting to Living Room"), Now Playing, the queue and auto-advance (on the
  receiver's `FINISHED`) work unchanged; play / pause / seek / next / previous / volume go
  to the device; the local engine waits paused (media keys that reach it are forwarded);
  Stop casting continues here at the device's position. Audio goes through the app's
  `MediaProxy` (googlevideo: see below; local files too); "Let the device fetch YouTube
  audio itself" sends plain YouTube URLs directly and falls back to the proxy on an error.
  The sleep timer, EQ and speed don't apply while casting.
* **AI content filter** (Settings → AI content filter; off by default): an
  OpenAI-compatible endpoint (OpenAI, OpenRouter, Ollama / LM Studio on this machine), model
  and optional key (keychain); categories explicit lyrics, AI-generated music, holiday,
  children's, sleep sounds / noise, sped-up / slowed edits, covers & karaoke, live
  recordings, plus up to 8 of the user's own. Applied next to "hide explicit" in
  `browse::ContentFilter`: pages classify unknown songs / albums in batches of 25 on their
  fetch worker before filtering; UI-thread callers (radio batches, search suggestions) read
  the cache and classify in the background. Verdicts are cached per video / album id in
  `<config>/cache/ai_filter.json` (re-asked when a new category is selected); unknown =
  shown. Only id, title, artists and album are sent, and nothing while it is off.
  (ArchiveTune's "AI content filter" is a different thing — channel blocklists of
  AI-generated music from a third-party list — and isn't used.)

**Verification** (`MUSIC_VOLUME=0.0`, demo clocks, temporary `MUSIC_CONFIG_DIR`s):

* Relay, three app instances + `music-relay` on localhost: Hana hosted via relay
  (`ws://127.0.0.1:42118`), Ann and Bob joined from the link; Hana handed the session to
  Ann at 24 s: Ann started hosting through the relay (room secret), Bob was re-routed
  ("Ann is the host now; reconnecting…" → "Reconnected to the new host"), Hana rejoined as
  a guest; 20 s later all three played the same track (status lines from each app's own
  timer, started up to 1 s apart: 34.9 / 36.3 / 36.5 s), the relay log showing the second
  host connection and the reconnects; `/health` answered.
* LAN, three instances with approval on: Hana let Ann and Bob in, transferred to Ann (port
  42119): Bob and Hana reconnected to Ann's address without approval (trusted ids), the
  positions were continuous (6.8 s at 22 s → 18.7 s at 34 s).
* Unit / integration tests: wire format (incl. ArchiveTune's bare transfer messages),
  relay envelopes, relay links / URLs; `host_transfer_on_the_lan` (state, trusted / banned
  lists, reconnect, clock); `crates/music-relay/tests/relay_e2e.rs` (relay + host + 2
  guests: wrong key, approval, full room, health, room state, clock through the relay,
  suggestions, a second host without the secret refused, transfer re-routed, end of
  session).
* Chromecast: `cargo run -p music-core --example cast -- list` found no device on this
  network (none available). `-- check khnokW3Mw24` resolved a TV-client stream and
  requested it like a receiver would: googlevideo accepted another User-Agent and no
  headers, but a GET without `Range` was throttled (6.1 MB in 173 s) while
  `Range: bytes=0-` took 5 s, after the pre-roll wait — hence the proxy by default. In the
  app against `examples/fake_cast_receiver.rs` (CASTV2 over TLS, downloads like a receiver):
  the current track was loaded at the current position (22 s), the receiver fetched the
  real stream through the proxy (2.2 MB, 206, 3.7 s), pause / play / seek 120 s reached it,
  the end of the track advanced the queue (next LOAD, 3.4 MB), Stop casting resumed here.
  Unit tests: protobuf framing, a fake TLS receiver (launch, load, controls, volume,
  refused load, stopped on the device), the proxy (ranges, 404 / 416, files).
* AI filter: request body / lenient parsing / a local stub server (batches, auth, cache,
  category change, persistence); in the app, a Python stub endpoint classified 17 search
  results for "christmas songs" (13 holiday) and the search page hid them.
* PoToken Windows / Linux: type-checked and clippy-clean for both targets in a temporary
  crate including the real files (stub `pkg-config` for the GTK sys crates; removed);
  `webview_host` tests run the shared call sequence against a fake engine. macOS unchanged
  (the default `user_agent` is the old constant).

**Not verified:** a real Chromecast / Google TV / Nest device (none here; the receiver's
real fetch behaviour, codec support for Opus-in-WebM and the TLS handshake with a real
device certificate are untested), PoToken on real Windows (WebView2) and Linux
(WebKitGTK) machines, the relay behind a real TLS reverse proxy and across the internet,
a host transfer between two different machines, a real LLM endpoint (only stubs).

### Together online: room codes and the default relay

Like ArchiveTune's online mode, but on our own relay and without accounts:

* **Which relay.** The user's *Relay server* setting; else the address in
  [`packaging/relay.txt`](packaging/relay.txt) on `main` of `UPDATE_REPO`
  (`https://raw.githubusercontent.com/<UPDATE_REPO>/main/packaging/relay.txt`, first non-comment
  line, `ws`/`wss`/`http`/`https` scheme and a host required), fetched when needed and cached for
  6 h in `relay.json` in the cache dir (`$MUSIC_CONFIG_DIR/cache/` when set); if the fetch fails,
  the last good address (no new fetch for 10 minutes); else the built-in `RELAY_URL` from
  [`packaging/app.env`](packaging/app.env) (`identity::RELAY_URL`, now
  `wss://relay.smhcoders.click`). Moving the relay is a one-line commit to `relay.txt`, no app update.
* **Hosting.** Listen together → **Host a session** offers *Over the internet (relay)*
  (default) and *Same network only (direct)* (also Settings → Music Together → *Host sessions*,
  `together.host_mode`). Over the internet: `GET /health` on the relay (4 s), then the session
  through it and a room code (`TogetherServer::register_code`). If the relay doesn't answer, the
  session starts on the LAN instead with "Relay unreachable, guests must be on the same network"
  (and the reason in the activity log). A relay without code endpoints still hosts; the link is
  then the only way in.
* **Codes.** 8 characters from `23456789ABCDEFGHJKLMNPQRSTUVWXYZ` (no 0 / O / 1 / I), shown as
  `ABCD-EFGH`. Guests type them in **Join with code** (or the link field, or `@together-join-code`);
  the app asks the relay (`POST …/resolve`) for the session id, guest key and WebSocket path, then
  joins normally. The host still approves guests if the room asks for it. Join links of relayed
  sessions carry the code (`…&sid=…&key=…&code=ABCDEFGH`, older versions ignore it), and
  `music-together://join?url=wss%3A…&code=…` (or `?code=…` alone: the app's relay) is a link with
  only the code.
* **Privacy.** Sessions through the relay pass song ids and titles, artists and display names via
  the relay server (one line on the page while hosting, a note in Settings → Music Together).
  Same-network sessions don't touch it.
* **Checked** (31 Oct 2026, two app instances on one Mac, demo clocks, temp config dirs): host
  through `ws://dev.home:42118` (code `XCPJ-SYL2`) and through the default
  `wss://relay.smhcoders.click` behind Caddy (code `YYBM-7ER6`), the guest joined by code each
  time and followed the song (room state, clock offset, the same position); with the relay set
  to a closed port the host started on the LAN with the note within a second. Tests:
  `together::online` (codes, `relay.txt` parsing, the cache and its fallbacks, the setting →
  directory → built-in order, an unreachable relay failing fast), `link` (links with codes),
  `integrations::together` (the LAN fallback), `music-relay` (`codes`: generation, normalization,
  rate limit, IPv6 /64, proxy addresses) and `relay_e2e.rs` (a guest joins by code, the code
  survives a host transfer and goes with the room, the host key never comes back, the limit).

### Continue on another device (device hand-off)

Spotify-style "continue on another device" between your own CrateTune installations, peer to
peer, without third-party servers (phase 2 of
[the plan](docs/plans/cross-device-resume.md); phase 3, "Keep playing here when I leave", is in
Music Together).

* **Device key and pairing.** Each installation makes an Ed25519 device key on first use
  (`Secret::DeviceKey`, the keychain; `MUSIC_SECRET_STORE=file` in tests); its public half is
  the device id. Settings → **Devices** → **Show code** shows 8 Crockford base32 characters
  (`ABCD-2345`, 10 minutes, at most 5 attempts), a QR code and a pairing link
  (`music-devices://pair?id=…&code=…&relay=…&addr=…`). The other device enters the code (it
  then looks for a device advertising "pairing" over mDNS) or the link (which says where the
  device is). Both run SPAKE2 with the code over the already-encrypted iroh connection, the two
  device ids as identities, and confirm the key with an HMAC each way: one guess per attempt,
  no offline search. Then each stores the other (name, id, relay, addresses) in `settings.json`
  → `devices.paired` (not in settings exports). **Forget** tells the other side too.
* **Connectivity.** iroh 1.4.1, `presets::Minimal`: no n0 relays, no DNS / pkarr lookup, no
  captive-portal check. On the LAN, mDNS (`iroh-mdns-address-lookup`, service name = the app
  id, query cadence 4 s); otherwise the stored relay and direct addresses (updated from every
  frame the devices exchange). The relay is ours: `IROH_RELAY_URL` in `packaging/app.env`
  (`https://relay.smhcoders.click`, path-routed next to music-relay: iroh only uses `/relay`,
  `/ping` and `/generate_204`), overridable or off in Settings → Devices. Deployment:
  [`deploy/iroh-relay/`](deploy/iroh-relay/README.md). UDP port 42119 (any if taken).
* **Security.** Only the paired ids are accepted on the `cratetune/devices/1` ALPN (anyone else
  is closed right after the handshake); `cratetune/pair/1` only while a code is shown.
* **Protocol** (`music_core::handoff::messages`): length-prefixed JSON frames
  `{"v":1,"from":{name, relayUrl, addrs},"msg":{"type":…}}` on a bidirectional QUIC stream per
  request: `what_are_you_playing` → `playing` (a `RoomState`-like snapshot: queue as
  `TogetherTrack`s, index, position, playing, repeat, shuffle, device name, last played),
  `pause`, `take_over` (answer with the snapshot, then pause), `play_this_here`, `unpaired`.
  Additions within version 1 are additive (unknown fields ignored, unknown types answered with
  `unsupported`); a breaking change gets a new ALPN.
* **App** (`integrations/devices.rs`). The node runs only while a device is paired or a code is
  shown / entered, on its own thread; the 250 ms poll reads its events and mirrors what plays
  here into it when the track, queue, play state or position (a seek) changes, so nothing
  redraws while idle. The bar's **Devices** button (bar item `devices`, shown once a device is
  paired) opens a popover: each device with "Song · 1:23", **Continue here**, **Play on …**.
  At launch, a paired device that played more than 5 s later than this one takes Home's
  continue card ("Continue 'Song' from MacBook at 1:23?", for 90 s after the node starts).
* **Script actions** (`integrations/script.rs`): `@devices-show-code=FILE`,
  `@devices-pair=CODE|LINK|file:PATH`, `@devices-status`, `@devices-continue=NAME`,
  `@devices-play-on=NAME`, `@devices-pause=NAME`, `@devices-forget=NAME`, `@devices-menu`,
  `@devices-relay=on|off`, `@devices-offer-dismiss`, `@together-keep-playing=on|off`;
  `@set=devices-name:…` / `devices-relay:…` / `devices-code:…`. `MUSIC_DEVICES_NO_MDNS=1` turns
  mDNS off.
* **Keep playing here when I leave** (Settings → Music Together, on by default;
  `together::sync::leave_plan`): when a guest leaves, is kicked, or the host ends the session,
  the app keeps the room's queue (current track first, in the room's order), seeks to the
  room's position extrapolated with the session clock if it drifted, starts the room's track if
  it wasn't loaded yet (or leaves it ready at that position if the room was paused) and takes
  the room's repeat mode. Off: playback stops. Nothing changes on the wire, so it works with
  ArchiveTune hosts.

| ![Devices popover](docs/screenshots/devices-menu.png) | ![Settings → Devices: pairing](docs/screenshots/devices-pairing.png) |
|---|---|
| ![Home: continue from another device](docs/screenshots/devices-continue-offer.png) | |

* **Checked** (31 Oct 2026): in-process tests on localhost with the relay off (`handoff::tests`:
  pairing by link with the right / a wrong / a used code and too many tries, take-over, play-on,
  pause, an unpaired device turned away, unpairing; `messages`: frames, versions, unknown
  types; `pairing`: codes, links, SPAKE2), against a local `iroh-relay` 1.4.1 with the
  deployment's config (`take_over_via_a_relay`: two nodes that only know each other's relay
  URL), `together::tests::a_guest_keeps_playing_when_the_host_ends_the_session` and
  `sync::leave_plan` tests; two app instances on one Mac (separate `MUSIC_CONFIG_DIR`s,
  `MUSIC_SECRET_STORE=file`, muted, demo clock): paired by typing the code (found over mDNS),
  the launch offer on Home, **Continue here** (the other paused, playback continued at its
  position), **Play on …**, the popover and Settings above. "Keep playing here": a LAN
  session between two instances, the host ended it at 32 s: the guest carried on with the
  room's song and queue (on), or paused (off).
* **Idle cost.** Two paired idle nodes (mDNS on) use 0.06 s of CPU per minute together
  (0.1 % of one core; 0.11 % with a relay connection), measured with
  `cargo test -p music-core --release -- --ignored idle_cost --nocapture`. Whole app, idle, on
  a busy Mac: 3.2–4.6 % with devices paired vs 3.3–4.3 % without, i.e. no measurable
  difference. Nothing redraws while idle (events only arrive when something happens); without
  a paired device the node isn't started at all.

### Sync between devices and friend groups

Two features on top of device hand-off's iroh endpoint (same device key, relay and mDNS; no new
server, no new dependency): **sync** of settings and library between your own paired devices
(BACKLOG M8 before) and **friend groups** with an activity feed (M9 before). Both are off by
default.

**Sync** (`music_core::sync`, `integrations/device_sync.rs`, Settings → Devices → **Sync**):

* **Document.** One key → value map of last-writer-wins registers, each stamped with a hybrid
  logical clock (48 bits of Unix ms, 16 of counter; a device that has seen a stamp stamps later)
  and the writing device's id: `s/<settings path>`, `r/<video id>` (like / dislike),
  `p/<playlist id>` and `e/<playlist id>/<video id>#<n>` (entries ordered by fractional
  positions, `sync::frac`), `d/<kind>:<id>` (speed-dial pins, newest stamp first), `q/<tab name>`
  (queue tabs), `h/<video id>/<played at>` (history, last 90 days, optional). `null` is a
  tombstone. Values carry descriptive metadata in `m` (title, artists, artwork) that doesn't
  count as a change. Stored in `sync.sqlite` next to the library (`entry`, per-category
  version vector `vv`, `meta`; `PRAGMA user_version` = format 1, sent in every request; a newer
  file or peer format is refused). Deleting the file resets sync.
* **Why not Automerge.** tono.fm keeps such data as Automerge documents (AGPL; idea only).
  The `automerge` crate (MIT) was considered: our data is independent registers plus one
  ordered list, which fractional positions cover, while Automerge keeps every operation forever
  (a like toggled 1 000 times is 1 000 ops), holds the document in memory while open and adds
  about 1.2 MB to a release binary on its own (a minimal program with and without
  `automerge` 0.6.1, same profile: 0.37 → 1.61 MB). The hand-rolled document needs no new
  crate (SQLite, serde, ring and SPAKE2 were already in), holds nothing in memory between
  rounds and keeps one register per key, however often it changed. The whole round (sync,
  friends, their UI and 2 × 18 translation files) grows the macOS release binary by
  1.48 MB (64.08 → 65.56 MB against main at b447871).
* **Local changes** aren't reported by each edit: before a round the library and the settings
  are *projected* and compared with the document (new value: new stamp; a key this device had
  and lost: tombstone; a key it never had, e.g. a setting only a newer version knows, is never
  removed). The library calls a change listener after writes (`Library::set_change_listener`;
  the saved queue and lyrics cache are quiet); the node waits 3 s, projects, and only if
  something was stamped syncs with devices heard from in the last 15 minutes. The settings are
  passed in after every save (`SettingsEvent::Saved`).
* **Rounds** (`SyncPull` → `SyncBatch`… on `cratetune/devices/1`, additive to protocol v1):
  the asker sends its categories and version vector, the answerer projects, sends what is
  newer in ~1 MB frames plus its vector; merging keeps the higher (stamp, device) per key, so it
  is commutative and idempotent. If the asker knew more, the answerer pulls back at once. A
  device with sync off answers `sync_off`; categories switched off on either side aren't sent,
  and their vectors don't advance, so they catch up when switched on. Rounds run when the
  node starts, after local changes, on **Sync now** and when a paired device asks.
* **Conflict rules**: the later change wins per setting / rating / pin / tab / playlist name;
  likes and playlist entries from both sides are a union (enabling sync never removes
  anything); a removal or move made later wins over an older add; a deleted playlist comes
  back only if renamed later; queue tabs are matched by name and the tab playing on a device
  keeps its live queue there; history is add-only with deletions as tombstones.
* **Defaults don't win.** A setting still at its default that was never synced isn't recorded,
  so switching sync on on a fresh install takes the other device's choices instead of
  resetting it to the defaults (found in the two-instance run: 170 settings would otherwise
  have come back as defaults).
* **Never in the document**: secrets, keychain markers, accounts, this device's name and
  pairing, window frames, volume, output device, folders, cache and memory sizes, proxy / DNS,
  shortcuts, update / log options, friends (`settings/sync_settings.rs::NOT_SYNCED` plus the
  export's `LOCAL_ONLY`; tested), local files (ids, paths) and their pins / entries.

**Friend groups** (`music_core::friends`, `handoff/friends_net.rs`, `integrations/friends.rs`,
Settings → **Friends**, the friends card on the Listen together page):

* **Identity.** A member key per installation (Ed25519 via ring, `Secret::FriendKey`); the
  member id is its public half. The **recovery phrase** is the 32-byte key plus a 2-byte
  SHA-256 checksum in Crockford base32 (55 characters, 11 groups); restoring it on a new
  computer gives the same member id, which then rejoins each group with an invitation (its
  record gains the new device; name and owner role stay).
* **Groups** are signed records every member keeps (`settings.json` → `friends`, not exported
  or synced): a header signed by the owner, per member a self-signed part (name, device ids,
  left) and an inviter-signed part (who let it in, when; valid only through a chain of inviters
  back to the owner, so nobody can add themselves), and owner-signed removals (permanent).
  Every signature covers the group id; copies merge per record (newest valid wins), forged
  or tampered records are dropped.
* **Invitations** reuse pairing: an 8-character code (10 min, one use, 5 tries), QR code and
  link `music-friends://join?id=…&code=…&relay=…&addr=…`, SPAKE2 with key confirmation on
  `cratetune/invite/1` (only answered while a code is shown; mDNS user data `inviting` for a
  code typed on the LAN), then the group, the newcomer's self-signed record (must list the
  device it joins from), and the group with it vouched for.
* **Between members** (`cratetune/friends/1`): `friend_hello` carries the sender's copies of
  the groups the receiver's member is in (or was removed from) and its activity, answered the
  same way; `listen_together` carries a Music Together link. A device only answers devices of
  current members of a group they share (`not_member` otherwise), never sends a member other
  groups, and doesn't send its device name. Friends' devices are dialled by id on their last
  relay (else ours), their last addresses and mDNS.
* **Activity** (`Activity`: video id, title, artist, start time, playing) is shared only with
  *Share what I'm listening to* on and no private session (until the app quits), never for
  local files. The app mirrors it into the node when the song or play / pause changes; the
  node pushes it to the members' devices after 1.5 s (no polling). Received activity is kept
  in memory only (the feed on the Listen together page).
* **Listen together** per group joins the group's running session or starts one only the
  group can join, in the group's mode; members get a notification with **Join** (see
  [Listen together round](#listen-together-round-modes-your-own-controls-friend-groups-lasting-sessions)).
* **Script actions**: `@device-sync=on|off`, `@device-sync-category=CAT:on|off`,
  `@device-sync-now`, `@device-sync-status`,
  `@friends=on|off`, `@friends-share=on|off`, `@friends-private=on|off`,
  `@friends-create=NAME`, `@friends-invite=GROUP[:FILE]`, `@friends-invite-cancel`,
  `@friends-join=CODE|LINK|file:PATH`, `@friends-leave=GROUP`, `@friends-listen=GROUP`,
  `@friends-join-session`, `@friends-phrase=on|off`, `@friends-status`; `@set=friends-name:…`
  / `friends-group:…` / `friends-code:…` / `friends-phrase:…`.

| ![Settings → Devices → Sync](docs/screenshots/devices-sync.png) | ![Listen together: the friends card](docs/screenshots/friends-feed.png) |
|---|---|
| ![Settings → Friends](docs/screenshots/friends-settings.png) | ![A group and its invitation](docs/screenshots/friends-groups.png) |
| ![Recovery phrase](docs/screenshots/friends-recovery.png) | |

* **Checked** (3 Nov 2026): in-process tests on localhost with the relay off
  (`sync::{store, engine, library, frac, clock}`: convergence in any order, per-category
  vectors, stale projections, likes union then last change, playlists merged from both
  sides with moves and removals, pins / tabs / history, defaults; `friends::{identity, group}`:
  signatures, recovery phrases, forged / tampered / self-added records dropped, permanent
  removals; `handoff::tests::sync_between_two_devices`: `sync_off`, a round, the pull-back,
  the change listener's debounced round; `friends_invite_activity_and_listen_together`: a wrong
  code, joining by link, activity, private session, listen together, a stranger with a
  same-id group refused; `sync_settings`: nothing private flattened, apply round trip). Two
  app instances on one Mac (separate `MUSIC_CONFIG_DIR`s, `MUSIC_SECRET_STORE=file`, muted,
  demo clock, fixtures): paired, sync on both, friends on, a group made on one and joined by
  link on the other; the other got the 2 likes and the 8-song playlist, saw the first one's
  song in its feed, got its "listen together" invitation; screenshots above from that run.
  Not checked: real machines, other networks, Windows / Linux (BACKLOG M8).
* **Idle cost.** Two paired idle nodes with mDNS, sync engines and a friend group each:
  0.026 s of CPU in 60 s together (0.04 % of one core; `idle_cost`). Nothing runs on a timer:
  rounds follow changes, hellos follow what is shared. Memory (RSS, same session): 151 MB for
  an instance with nothing on, 160–165 MB for the two paired instances with sync and friends
  on, which includes the hand-off node itself.

### Listen together round: modes, your own controls, friend groups, lasting sessions

| ![Start listening together: mode, who can join, connection](docs/screenshots/together-start-sheet.png) | ![A Friends session: the listeners chip, the shared queue with who added what](docs/screenshots/together-friends-session.png) |
|---|---|
| ![The session panel with the mode picker](docs/screenshots/together-mode-switch.png) | ![Reactions over the player bar](docs/screenshots/together-reaction.png) |
| ![A Host-mode guest: the transport disabled, saying why](docs/screenshots/together-guest-controls.png) | ![A guest of a Friends session: the same controls drive the session](docs/screenshots/together-guest-friends.png) |

**Modes** (`music_core::together::SessionMode`, on the wire as `RoomSettings.mode`, only when
not Host). *Host* is the old behaviour (guests follow, suggest songs, control playback if the
host allows it). *Friends*: everyone controls playback and the queue, equally. *DJ*: everyone
adds songs (with approval if "Suggestions need my approval"), the host controls playback.
`SessionMode::apply` sets the `allow_guests_*` an ArchiveTune guest acts on (Friends: control
and add, no approval; DJ: add, no control), so ArchiveTune guests join a Friends session as
guests that may control. `session::permissions` is the single source of who may do what;
the server enforces it per request, the guest's UI greys out what it can't do.

* **Starting.** "Start listening together" is a sheet (mode with one line each, who can join
  — anyone with the link / code, or one friend group — and the connection); the mode is
  remembered (`together.last_mode`; a group's in `friends.group_modes`, Friends by default).
  Code rooms default to Host, friend groups to Friends. Entry points: the page, the queue
  panel's people button, the ▾ next to a group's button. The mode is a badge on the page
  and in the session panel, the icon on the listeners chip, and a notification when joining;
  the host (or anyone in Friends mode) switches it with a confirmation. A Friends guest who
  picks Host or DJ becomes the host (a host transfer carrying the new mode).
* **Your own controls** (`integrations/together_route.rs`). Every control surface ends in a
  handful of `MusicApp` methods (`toggle_playback`, `set_playing`, `next_track`,
  `previous_track`, `seek_to`, `set_shuffle`, `set_repeat`, `play_list[_in]`, `play_now`,
  `queue_play_next`, `queue_add`, `queue_jump`, `queue_remove`, `queue_move_to`,
  `queue_nudge`, `queue_clear[_part]`, `start_radio[_target]`, `play_tracks[_in]`, queue
  tabs); each asks `together_route(Intent)` first; their `*_local` twins are what the session
  itself uses. Surfaces covered that way: the player bar, media keys and the OS's now-playing
  controls (in a session `Services::route_media_to_app` sends play / pause / seek to the app
  instead of straight to the player), the mini player, every Now Playing design and its
  elements, lyrics click-to-seek, keyboard shortcuts, the menu-bar / tray items, the queue
  panel (play, remove, reorder by drag and buttons, clear a part), song and collection menus,
  scripts. `route()` (unit-tested per mode) decides: here (not in a session, or hosting),
  a control request, a queue edit (Friends), a suggestion, or blocked (with a reason). Intents,
  not toggles: play / pause are explicit from the room's state; a skip carries the song (and
  slot) it skips, a seek its target, each with the sender's estimate of the host's clock
  (`IntentMeta`, an extra field of `control_request` that ArchiveTune ignores); the host's
  `Sequencer` drops a skip of a song that is already gone (two people skip once) and any
  seek / play / pause older than the last applied. Play / pause and seeks also apply on the
  guest at once (the sync holds its corrections 1.5 s). Not allowed: disabled buttons with the
  reason as tooltip (player bar, mini player, Now Playing's shared transports, queue panel);
  keys, menus and scripts show the reason at most once per 20 s per kind. Volume, mute,
  EQ / sound and lyrics never go through the session.
* **Shared queue.** The room's tracks carry their slot (`uid`), the part ("Next in queue" or
  the list) and who queued them (`addedBy`, `addedByKey` = a short hash of the queuer's client
  id); guests mirror the host's queue with the same slots (`Queue::mirror`), so their queue
  panel shows the same parts, context heading ("· started by Ana") and an initial per queued
  song (name on hover). "Next in queue" is one list in the order songs were added, not one
  per person: it is the order that will really play, and anyone who may reorder can make it
  fair by hand. Queue edits (`queue_request`, ours only): Friends anyone; DJ the host and each
  person for their own songs; Host the host, guests their own songs while they may add songs,
  anything while they may control playback (`session::may_edit_song`; the server passes a
  remove / move through when it could be the guest's own, the host app checks the owner key).
  Starting a list / song / radio for everyone needs Friends; elsewhere a clicked song is
  suggested to play next.
* **Presence.** The listeners chip (mode icon, up to three stacked initials, the count; a
  spinner and "Reconnecting…" / "Joining…" while that is so) opens the session panel (mode
  and picker, what you may do, who is here, reactions, invite / copy code, open the page,
  leave). Activity notes (`SessionNote`, sent by the host for what it applies) go through
  `NoteFeed`: the same person doing the same thing within 5 s is one note ("Sam added 3
  songs"), at most one new note per 1.5 s, each shown 4 s, only the newest three wait
  (setting *Activity notes*). "Left" notes wait 10 s (a dropped link usually comes back) and
  people back from a hand-over or a drop get no "joined". Reactions (six names, drawn as
  Lucide icons in fixed colours) go to the host, are rate-limited per person (4 at once,
  then one per 1.5 s) and passed on with the name to this app's other guests; shown 2.6 s,
  rising with `with_animation` (frames only while they move; Reduced: a 150 ms fade; Off:
  static), the page cached meanwhile.
* **Friends sessions outlive their device** (`session.rs`). One device still sequences
  everything (no conflicts to merge), invisibly: no host tag, "Make host" or "End session".
  It sends this app's guests a `session_roster`: successors in join order, each one's LAN
  standby address (its configured port), the trusted / banned lists and a relayed room's
  secret. **Leave** hands the session to the first successor (the existing host transfer;
  the next one if it refuses or doesn't answer in 15 s); the new device mirrors the room with
  its slots and owners, keeps its own playback (it was in step, so nothing jumps) and the
  others reconnect. If the device vanishes (quit: `stop_with("Host left")`; crash or network:
  the connection drops), every guest takes its place by the roster (`session::failover`): the
  first takes over at its standby address or by claiming the relay room with the secret, the
  others reconnect to it (each tries the ones before it for 6 s, then takes over itself).
  The session ends only when the last person leaves (or only ArchiveTune guests remain).
* **Dropped links** (the relay log's "host left (Connection lost)" after ~45 min on Windows):
  the host's relay connection reclaims its room with the secret, with backoff (½ s doubling
  to 5 s) for 60 s (4 s for a Friends session's device, whose guests hand over after 6 s);
  guests reconnect with the same backoff and client id (anyone let in once is trusted: no new
  approval) and keep playing meanwhile ("Reconnecting…"). This app's host sends
  `session_ended` before it really ends a session, so a relay's own "Session ended" for a
  host it lost is taken as a drop. Every drop is logged with the URL, the error and its kind,
  how long the link was up and when it last received a frame. *Keep the computer awake while
  playing* (`music_core::keep_awake`: IOKit `PreventUserIdleSystemSleep`,
  `SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED)`, `systemd-inhibit
  --what=idle`; on by default) holds while playing or in a session.
* **Friend groups.** "Listen together" on a group joins the group's running session (or, from
  the device running it, invites again) or starts one in the group's mode with no room code;
  the link (with `&mode=`) goes to the members' devices over the friends network; a member
  device that turns up later is told again (at most once a minute). Members get an in-app
  notification with **Join**, or join on their own (*Join automatically when a friend
  starts*, off by default). A new `listen_ended` message (older versions answer
  "unsupported") clears the session from the members' list when it ends; a session that moved
  (hand-over) is announced from its new device and recognized by its session id. System
  notifications are left for later (BACKLOG U29).
* **ArchiveTune compatibility.** Additions are optional fields (`mode`, `uid`, `addedBy`,
  `addedByKey`, `queued`, `contextName`, `features`, `intent`) or new message types
  (`member_hello`, `session_roster`, `queue_request`, `mode_request`, `kick_request`,
  `reaction`, `session_note`, `session_ended`) that ArchiveTune's decoder skips
  (`ignoreUnknownKeys`, `runCatching`); the new types only go to guests that sent
  `features` in their hello. ArchiveTune has no remove / reorder request to reuse.
  `together_route` never sends queue edits to a host without slots in its room (ArchiveTune);
  a slot is played there by position (`seek_to_index`).
* **Script actions**: `@together-start=MODE[:GROUP]`, `@together-sheet[=GROUP]`,
  `@together-mode=MODE`, `@together-confirm-mode=MODE`, `@together-react=EMOJI`,
  `@together-panel=on|off`, `@together-mode-picker`, `@together-notes=on|off`,
  `@together-auto-join=on|off`, `@together-network=relay|direct`, `@together-link=FILE`,
  `@keep-awake=on|off`, `@media=play|pause|toggle|next|prev|seek:SECS` (an OS media event);
  `@together-control` / `@together-suggest` now go through the same methods as the buttons;
  `@together-status` prints the mode, rights, locks, who queued each song, the note shown,
  reactions, reconnecting and keep-awake.
* **Checked** (8 Nov 2026, one Mac): `together::session` (doubled skips, newest seek and
  play / pause, permissions and queue edits per mode, the fail-over order, reactions' rate
  limit, notes merging, the reconnect backoff), `together::tests` on localhost with the relay
  off (a Friends hand-over with three members mid-song keeping queue, slots, owners, position
  and playing; a fail-over after the device vanishes; doubled skips and seeks over the wire
  with an unstamped older guest that still controls; the server's per-mode refusals; reactions
  and notes reaching only this app's guests; a late joiner's position within 120 ms),
  `messages` (wire shapes, an older peer's messages still decode), `relay_e2e.rs` (a Friends
  session through the relay outliving its device; the host's relay link cut at the TCP level
  coming back with the same guests, no "session ended"), `integrations::together_route`
  (routing per mode and surface intent, removals per mode), `keep_awake` (holds only while
  wanted, asks only on changes). Three app instances (LAN, demo clock, fixtures, muted): a
  Friends session where two guests pressed Next together (one skip), Ann left (Bob took over
  at 37 s on both, Cat followed, queue and owners intact), Bob's media-key pause reached Cat
  as a note; the same with `kill -9` of Ann's app (Bob took over on his standby port within a
  second, Cat followed); a DJ session where the guest removed his own song and couldn't remove
  the host's or skip. CPU (three instances, demo clock, `ps` over 30 s): a Friends session
  paused 0.3 / 0.2 / 0.2 %, playing 0.4 / 0.2 / 0.2 %; no session idle 0.3 / 0.4 / 0.4 %,
  each playing alone 0.9 / 0.9 / 1.0 %. No timers run without a session; in one, the poll is
  woken by the session's events instead of waiting for its next tick, and a guest wakes the
  app only when a room state changed. Not checked: BACKLOG U29.
* **Relay change** (to deploy): guests still bound to a host whose connection dropped are
  closed with "Host connection lost" (a host's own "Host left" passes through) instead of
  "Session ended". Older apps end their session on it, as they did on "Session ended"; this
  app reconnects or hands over. Until it is deployed, this app tells the relay's goodbye from
  a real end by the host's `session_ended`.

### Relay server (`music-relay`)

`crates/music-relay`: one small binary (std threads + tungstenite, ~0.9 MB release) for
Music Together sessions across networks. It never decides anything: it checks a guest's
first frame (session id + key against the room's key hash; same answer for unknown
session and wrong key), then forwards text frames between the host and its guests.

```sh
cargo build --release -p music-relay
./target/release/music-relay --listen 0.0.0.0:42118 -v
curl http://localhost:42118/health   # {"app":"CrateTune","connections":1,"guests":0,"rooms":0,"status":"ok"}
```

Options: `--max-rooms 100`, `--max-guests 20` (per room), `--max-connections 1000`,
`--max-message-kib 1024` (a guest's frame; hosts may send twice that), `--rate 20`
(messages / s per guest, burst 3×; over it a guest is disconnected, a host's excess frames
are dropped — room states repeat), `--idle-timeout 60`; `MUSIC_RELAY_LISTEN` sets the
address. Rooms live while their host is connected (a host transfer moves them).
`--resolve-per-minute 10` limits code look-ups per client address; `--trust-proxy IP`
(repeatable, or `MUSIC_RELAY_TRUST_PROXY=ip,ip`) names reverse proxies whose
`X-Forwarded-For` (its last entry) is the client.

Room codes (plain HTTP next to the WebSocket, any path prefix; JSON in and out; errors are
`{"ok":false,"error":"…","code":"…"}`):

| Request | Answer |
|---|---|
| `POST /v1/together/sessions` `{"sessionId","guestKey","hostKey"}` | `200 {"ok":true,"sessionId","code":"ABCDEFGH","wsUrl":"/"}`: the room's code, made on first ask, the same afterwards (also for a host that took the room over). Only for a live room whose `guestKey` / `hostKey` (the room secret) match the hashes it registered with; else `403 invalid_session`, `400 bad_request`. |
| `POST /v1/together/sessions/resolve` `{"code":"abcd-efgh"}` | `200 {"ok":true,"sessionId","guestKey","wsUrl":"/"}` (`wsUrl`: relative to the relay's address); `404 not_found`, `400 bad_code`, `429 rate_limited` with `Retry-After`. Never the host key. |
| `GET /health` | also `"codes"`: rooms with a code |

Codes: 8 characters from 32 symbols (32⁸ ≈ 1.1 × 10¹²), unique among live rooms, freed when the
room ends. At 10 look-ups a minute per address (an IPv6 /64 counts as one), hitting any room of
a full relay (100 rooms) takes about 2,000 years of guessing per address; and a code only gets
as far as the session key: approval in the room settings is still the gatekeeper. The relay
keeps the guest key for the code (it sees it in every guest's hello anyway) and only a hash of
the host key; it still decides nothing.

TLS is left to a reverse proxy; give the app the `wss://` URL. Caddy:

```
relay.example.com {
    reverse_proxy 127.0.0.1:42118
}
```

(With the proxy on another machine, start the relay with `--trust-proxy <proxy's IP>` so the
code look-up limit counts each client, not the proxy.)

nginx:

```nginx
location / {
    proxy_pass http://127.0.0.1:42118;
    proxy_http_version 1.1;
    proxy_set_header Upgrade $http_upgrade;
    proxy_set_header Connection "upgrade";
    proxy_read_timeout 120s;
}
```

The relay sees what the session sends (song ids and titles, display names, the session
key in each guest's hello), like any host would; run your own, or use the default one
(`wss://relay.smhcoders.click`).

### Content round: video types, podcasts, long albums, DNS-over-HTTPS, covers

| ![Podcast show](docs/screenshots/content-podcast.png) | ![Episode page](docs/screenshots/content-episode.png) |
|---|---|
| ![Album of 294 tracks, all loaded](docs/screenshots/content-album-long.png) | ![Hide videos: playlist without its music videos](docs/screenshots/content-playlist-hide-videos.png) |
| ![Spelling correction](docs/screenshots/content-search-corrected.png) | ![Settings: Network → DNS](docs/screenshots/content-settings-network-dns.png) |
| ![Settings: Content & region](docs/screenshots/content-settings-content.png) | ![Library → Podcasts (signed out)](docs/screenshots/content-library-podcasts.png) |

* **Video types.** Every InnerTube track keeps `musicVideoType` (`Track::music_video_type`),
  so **Hide music videos** works inside lists, not only on shelves: `ContentFilter::tracks`
  drops OMV / UGC tracks from playlists (online pages and card actions), radio batches,
  queues built from watch targets and search tabs; `ContentFilter::album_tracks` does the
  same for albums, except that an album YouTube only has as official-audio videos (all
  OMV, e.g. *Random Access Memories*) stays complete instead of turning up empty.
* **Podcasts**: show and episode pages, the library tab and routing (`MPSP…` →
  `Route::Podcast`, `MPED…` → `Route::Episode`, episode menus "Go to podcast"); see
  Features above.
* **Long albums**: album pages list at most 200 tracks (a 294-track box set had no
  continuation); the rest comes from the album's playlist (`VL<audioPlaylistId>`, whose first
  pages repeat the 200 and are deduplicated). Card actions use `album_complete`; playlist
  card actions follow up to 10 continuations.
* **DNS-over-HTTPS**: Settings → Network → DNS (see Features).
* **Playlist covers**: "Change cover…" on your own playlists (online page when editable,
  library mirror page) → `playlist_cover::prepare_cover` (ArchiveTune's crop / scale / JPEG
  steps) → `InnerTube::upload_playlist_cover` (resumable upload to
  `playlist_image_upload/playlist_custom_thumbnail`, then `ACTION_SET_CUSTOM_THUMBNAIL`).
* **Search history fix**: see Extension points → Search history; the corrected-query banner
  never rewrites history.

**Verified:** fixture tests on trimmed live responses (video types on search / album /
playlist / next / artist rows, podcast page with and without continuation, episode
continuation, episode page, 294-track album + its playlist pages, corrected search, a
synthetic library-podcasts page); the live `browse` example (48 calls ok, incl. a
podcast with continuation and episode page, `album_complete` → 294 of 294, correction and
exact search) also with `MUSIC_DOH=cloudflare`; DoH unit tests against a local RFC 8484
stub server (resolution, A + AAAA, TTL cache, IP literals / local names, fallback on/off,
unreachable server) and the live providers (`cargo test -p music-core doh -- --ignored`:
Cloudflare and Google answer, Quad9's port 5053 is unreachable from this network). In the
app (screenshot build, temporary config): the screens above; the 294-track album loaded
in 3 extra requests; `@dns=cloudflare` + `@dns-test` → "music.youtube.com → … via
DNS-over-HTTPS in 52 ms" and `network.dns` saved; with Hide videos on, *Indie Disco* starts
at "Last Nite" (its OMV opener "Feel Good Inc." gone); a JRE episode (2 h 43 min) played
through the normal resolver on the real device (muted): full 9821 s length, seek to 1 h.
Search history: `@submit` "justice genesis", "justice genisis" (YouTube shows results for
"justice genesis"), "Daft Punk", "daft punk", "queen", `@quit` 0.1 s later → the
database holds queen, daft punk, justice genisis, justice genesis and the next launch lists
them in that order; unit tests for the ordered writer and case-insensitive dedupe.
**Not verified:** anything signed in (library Podcasts tab, Save to library, cover
upload — the upload's requests are unit-tested only), Quad9 DoH, DoH through a proxy, the
original "vanished" report itself (not reproduced; the race above is the cause found in the
code, removed by design), physical clicks on the new buttons (script actions instead).

### Translations (UI languages)

| ![German: search](docs/screenshots/i18n-de-search.png) | ![German: Appearance with the language picker](docs/screenshots/i18n-de-appearance.png) |
|---|---|
| ![German: welcome guide](docs/screenshots/i18n-de-onboarding.png) | ![Russian: Playback settings](docs/screenshots/i18n-ru-playback.png) |
| ![Russian: Now Playing](docs/screenshots/i18n-ru-np.png) | ![Japanese: search](docs/screenshots/i18n-ja-search.png) |
| ![Japanese: Appearance](docs/screenshots/i18n-ja-appearance.png) | ![Chinese (Simplified): Now Playing](docs/screenshots/i18n-zh-CN-np.png) |
| ![Chinese (Simplified): library](docs/screenshots/i18n-zh-CN-library.png) | ![Hindi: library](docs/screenshots/i18n-hi-library.png) |
| ![Hindi: Content & region](docs/screenshots/i18n-hi-content.png) | ![RTL check: Arabic lyrics (not shipped as a UI language)](docs/screenshots/i18n-rtl-arabic-content.png) |

**18 UI languages**, each 100 % of the 1,522 English keys (1,481 plain + 41 plural
groups): en, de, es, fr, hi, id, it, ja, ko, nl, pl, pt-BR, ru, tr, uk, vi, zh-CN, zh-TW
(`cargo test -p music-gpui coverage -- --nocapture` prints the table). Translations are
partly from ArchiveTune's Weblate project (GPL-3.0, see `crates/music-gpui/THIRD_PARTY.md`;
a matching English string's translation was reused where the meaning was the same —
15–160 keys per locale, i.e. 1–10 %), the rest written for this project.

* **Layer** (`src/i18n/`, no new crates — `sys-locale` was already in GPUI's graph):
  catalogs `locales/<locale>/*.lang` (`key = value`, `{name}` placeholders, `key.one` /
  `key.other` … plural forms, `{app}` = the app's name, filled in at build time) are
  embedded by `build.rs` as sorted key tables and one text blob + offsets per locale.
  `t!("key")` resolves the key in a `const` (unknown key = compile error) and returns a
  `&'static str` — an atomic load, two array reads, a slice; no allocation, so it is used
  in render paths at 60 fps. `t!("key", name = value)` and `tp!("key", n)` (CLDR plural
  rules for every shipped language, `i18n/plural.rs`) allocate a `String`. Missing
  translations fall back to English. `rust-i18n` (already linked by gpui-component) was
  considered: runtime string-key hashing, `%{}` replacement and no plurals or compile-time
  key checks.
* **Formatting** (`i18n/format.rs`): digit grouping per language (CLDR symbols, Indian
  grouping for Hindi, no grouping of 4-digit numbers in es / pl), full dates with genitive
  month names where the language needs them, "5 min ago", listening time, file sizes;
  playback times stay `m:ss`.
* **Language setting**: `appearance.language` (`system` or a code). The system's
  preferred languages (`sys-locale`: macOS `preferredLanguages`, Windows UI languages,
  Linux `LANGUAGE` / `LC_*` / `LANG`) map to a catalog (`de-AT` → de, `zh-Hant-HK` →
  zh-TW, `pt-PT` → pt-BR). Settings → Appearance → Interface language and the welcome
  guide's first page list "System default (…)" and every language by its own name
  ("Deutsch — German"). Switching is live (`MusicApp::apply_language`): menus rebuilt with
  `cx.set_menus` (the windows menu re-registered when "Window" is translated), the
  menu-bar item relabelled, tracked input placeholders reset (`i18n::track_placeholder`),
  pickers rebuilt, every window refreshed (cached Now Playing views too). gpui-component's
  own few strings follow where it has them (it, pt-BR, zh). On a fresh install the YouTube
  Music content language starts from the UI language and the country from the system
  region; during the welcome guide the content language follows the picker.
* **Not translated, on purpose**: logs, script actions, env vars, ids; error details from
  music-core / servers (English, inside a translated sentence); the default Discord
  activity text and the Together display name / reasons (other people see them); YouTube
  Music content (its own language setting); module manifests; brand names.
* **Tests**: `every_locale_matches_english` (keys ⊆ English, placeholders match, every
  plural category the language uses exists, no hard-coded app name),
  `lookups_fall_back_and_fill` (every key resolves in every locale), and
  `english_literals_stay_out_of_ui_code` — a lint over `src/` that fails on string
  literals that read like English outside `t!` / logging / parsing calls (allowlist:
  `src/i18n/lint_allowlist_*.txt`, `// i18n-ignore`). Plural, grouping and system-tag
  mapping have unit tests.
* **Layout**: checked with screenshots in de, ru, ja, zh-CN, hi (and spot checks of the
  others): settings section list widened to 232 pt, settings rows wrap their label and
  keep the control, button rows `flex_wrap`, sidebar / queue / player-bar labels truncate.

**Right-to-left**: GPUI shapes Arabic correctly (joined, each line right to left — see the
last screenshot, Arabic lyrics), but text stays left-aligned, mixed-direction lines run
left to right and nothing mirrors; Arabic, Persian and Hebrew are therefore not shipped
(ArchiveTune has them; adding them is a catalog + `plural.rs` change once GPUI aligns and
mirrors RTL).

**Hindi caveat (GPUI)**: Devanagari shapes correctly (conjuncts, matras), but gpui-pre
0.3.10's `LineWrapper::is_word_char` lacks the Devanagari block (U+0900–U+097F), so a
wrapped Hindi paragraph may break inside a word, and wrapping / truncation sum unshaped
per-character widths, so a label in a box exactly as wide as its text can lose a final
mark (ं). Sidebar labels were fixed by giving them the row's width; gpui-component buttons
whose label ends in such a mark (e.g. "चुनें") can still show it cut. Upstream fix: add
`'\u{0900}'..='\u{097F}'` (and `'\u{A8E0}'..='\u{A8FF}'`) to `is_word_char`.

**Measured** (release, macOS arm64, display awake, `MUSIC_ON_TOP=1`, 1180×793, "Instant
Crush" seeked to 1:10, muted real device; three interleaved runs each, avg of
`ps -o %cpu=` over 12 s):

| | before (main + spectrum merge base) | i18n, English | i18n, German |
|---|---|---|---|
| Now Playing, word-synced lyrics | 8.9 / 9.2 / 10.2 % | 9.1 / 9.2 / 9.8 % | 10.1 / 10.2 / 10.7 % |
| Now Playing closed, playing | 1.1 / 2.4 / 6.1 % | 0.4 / 1.4 / 1.4 % | 1.1 / 1.2 / 1.3 % |
| UI cost per frame (`@bench=600`, lyrics) | 0.82 / 0.84 ms | 0.84 / 0.74 ms | 0.83 / 0.91 ms |

RSS 453–477 MiB in every variant. Release binary 42,907,472 → 44,592,592 B (+1.6 MiB:
~1.0 MiB of catalog text for 18 languages, 0.23 MiB of offset tables, the rest code incl.
the merged spectrum feed). **Verified** by script (`@lang`, `MUSIC_LANG`): live switch
en → hi with Now Playing open and on the settings page (menus, sidebar, cached header,
pickers), `appearance.language` saved; first run with `MUSIC_SYSTEM_LANG=de-DE` sets the
content language to de and the country to DE; `@theme` / `@lyrics-align` / `@layout` still
match under German (stable keys, saved values checked). **Not verified**: the macOS menu bar and the menu-bar
item after a switch on screen (built through the same calls; not looked at), Windows /
Linux system-language detection (only the macOS path ran), native-speaker review of the
translations, every screen in every language (five locales were looked at).

### Top bar (custom title bar)

![Top bar, macOS, signed out](docs/screenshots/titlebar-signed-out.png)

| | |
|---|---|
| ![Signed in (fake account for the screenshot)](docs/screenshots/titlebar-signed-in.png) | ![Account menu](docs/screenshots/titlebar-account-menu.png) |
| ![Account menu, signed out](docs/screenshots/titlebar-account-menu-signed-out.png) | ![⋯ menu](docs/screenshots/titlebar-app-menu.png) |
| ![880 pt](docs/screenshots/titlebar-narrow-880.png) | ![1600 pt](docs/screenshots/titlebar-wide-1600.png) |
| ![Windows-style controls (MUSIC_TITLEBAR_STYLE=windows)](docs/screenshots/titlebar-windows.png) | ![Linux-style controls (MUSIC_TITLEBAR_STYLE=linux)](docs/screenshots/titlebar-linux.png) |
| ![Now Playing below the bar](docs/screenshots/titlebar-now-playing.png) | ![Use the system title bar (MUSIC_TITLEBAR=system)](docs/screenshots/titlebar-system-mode.png) |
| ![Settings search → the Window row](docs/screenshots/titlebar-settings-search.png) | ![Switched: restart to apply](docs/screenshots/titlebar-settings-restart.png) |

![Windows caption buttons, close hovered](docs/screenshots/titlebar-windows-controls.png)
![Real on-screen run: the traffic lights centred in the bar](docs/screenshots/titlebar-macos-onscreen.png)

`titlebar.rs`. One 52 pt bar across the window, the same layout everywhere:

| OS | left → right |
|---|---|
| macOS | native traffic lights (in the bar, vertically centred; full screen: hidden, the bar shifts left) · ⋯ · ← → · Home + search (centred in the window) · account |
| Windows | ⋯ · ← → · Home + search · account · minimise, maximise / restore, close (46 × 32, red close hover) |
| Linux | as Windows, with round GNOME-style buttons; only with client-side decorations (server-side: the window manager's title bar, no buttons of ours) |

* **Window options** (`apply_window_options`): `TitlebarOptions { appears_transparent: true,
  traffic_light_position: (18, 19) }` (19 = (52 − 14) / 2 centres AppKit's 14 pt buttons),
  `app_owns_titlebar_drag: true` (macOS: AppKit neither drags nor delays titlebar clicks),
  `window_decorations: Client` (X11 / Wayland). The mini player, sign-in window and dialogs
  keep their chrome.
* **Windows hit-testing:** GPUI asks the app on every `WM_NCHITTEST` which
  `WindowControlArea` is under the pointer (`on_hit_test_window_control`, the first
  registered area whose hitbox is hovered). The bar's empty area is `Drag` (→ HTCAPTION:
  native drag, double-click maximise, Aero Snap, system menu), the caption buttons `Min` /
  `Max` / `Close` (→ HTMINBUTTON / HTMAXBUTTON / HTCLOSE: Windows runs them, and the maximise
  button gets the Windows 11 snap layouts). The buttons have no click handlers. Every
  interactive cluster (⋯ ← →, Home + search, account) and every caption button `occlude`s,
  so the drag area behind them isn't hit and they get ordinary clicks. The top resize band
  is GPUI's (not while maximised). Glyphs: Segoe Fluent Icons, else Segoe MDL2 Assets, else
  the SVG icons.
* **macOS / Linux drag:** a left press on the empty bar arms a move; the first move with the
  button down calls `start_window_move` (macOS: `performWindowDragWithEvent`); a double click
  runs `titlebar_double_click` (System Settings' choice: zoom, minimise, nothing) on macOS and
  `zoom_window` on Linux; right-click opens the Linux window menu. Linux CSD windows get 6 px
  resize bands (`start_window_resize`) unless maximised, tiled or full screen.
* **Now Playing** opens below the bar (window controls stay reachable; navigating from the
  bar closes it). In full screen it covers the whole window as before.
* **Old header:** gone in this mode (back, forward, search and ⋯ are in the bar); Home is in both the bar and the sidebar. Sheets and toasts start below the bar.
* **Cost:** the bar is a cached region (`np_region.rs`) keyed by a hash of what it shows
  (history, route, search text and dropdown, account, window state, theme colours, density,
  language); entities it reads (the search field, an open menu) re-render it themselves.
  Lyrics frames reuse it: `@bench=200` with Now Playing open, debug build, 1280 × 800:
  3.4 ms per draw with the bar vs 4.0 ms with the system title bar (noise; nothing added),
  25 ms vs 25 ms on the search page.
* **Setting:** Appearance → Window → **Use the system title bar** (`appearance.system_title_bar`,
  off) restores the system title bar and the old header. The title bar is fixed when the
  window opens, so it applies on the next launch; the row says so and shows **Restart now**
  while the running window differs. `MUSIC_TITLEBAR=system|custom` overrides it for a session.
* **Hooks:** `@titlebar-status` (mode, controls, window size / origin, full screen, maximised,
  decorations, traffic-light position, Now Playing's top, account, and the laid-out bounds of
  menu / back / forward / home / search / account / controls), `@app-menu` / `@account-menu`
  (click them; the latter prints the menu's items), `@titlebar-account=NAME|off` (debug /
  screenshot builds: a fake signed-in account in the bar only), `@system-title-bar[=off]`.
  `MUSIC_TITLEBAR_STYLE=windows|linux|mac` (debug / screenshot builds) draws another
  platform's controls, e.g. for the screenshots above.
* **Verified on macOS:** offscreen screenshots (they can't show the native traffic lights,
  which are AppKit views over the content) and a real on-screen run with `MUSIC_ON_TOP=1`
  (the crop above): the traffic lights sit at x = 18 pt, centred in the 52 pt bar, left of
  ⋯ with room to spare. Native full screen could not be entered on the test machine (a
  tiling window manager), so the shift there is untested. Windows and Linux: built and
  tested in CI only; see `docs/TESTING.md` 5.11 for the manual checks.

### Keyboard shortcuts and menus

| Keys | Action |
|---|---|
| Space | play / pause (not while typing) |
| ⌘→ / ⌘← | next / previous (restart past 3 s) |
| ⌘↑ / ⌘↓ | volume ±5 % |
| ⌘F | search field (on the settings page: the settings search; again: the music search) |
| ⌘, | settings |
| ⌘L | Now Playing |
| ⌥⌘Q | queue panel |
| ⇧⌘M | mini player |
| ⌘S / ⌘R | shuffle / cycle repeat |
| ⌘[ / ⌘] (also mouse back/forward buttons) | back / forward |
| ⌘1 / ⌘2 / ⌘3 / ⌘Y | Home / Explore / Library / History |
| ⇧⌘R | Recognize: open the page and listen (again: stop) |
| ⌘A (outside text fields) | select every song of the list under the pointer (multi-select) |
| Esc | close an open menu, popover or dialog; else drop a song selection, else Now Playing, else the queue panel, else back |
| ⌘H, ⌥⌘H, ⌘M, ⌘Q | hide, hide others, minimize, quit |
| ⌘/ (Help → Keyboard Shortcuts) | cheat sheet of the shortcuts in effect |

These are the defaults (Ctrl in place of ⌘ on Windows / Linux); every one can be changed.
The menu bar (Music, Edit, View, Controls, Window, Help) carries the same actions with their
shortcuts. All shell actions are global listeners that defer to the main window's app,
so keys, menus, the mini player and scripts share one path. Text inputs keep their own
bindings (Space, ⌘←/→, ⌘↑/↓ edit text while the search field is focused).

**Editable shortcuts** (Settings → Keyboard shortcuts, `settings/shortcuts_ui.rs`; model in
`shortcuts/`): 29 actions in four groups (Playback, Navigation, Windows & view, App; Zoom,
About and Show All start unbound). "Change" records the next combination through a GPUI
keystroke interceptor (it runs before bindings, so ⌘L while recording is recorded, not
executed); Esc cancels, Backspace / "Clear" removes the shortcut, per-row reset and "Reset
all". Shown the platform's way: ⇧⌘M on macOS (Apple's ⌃⌥⇧⌘ order), Ctrl+Shift+M elsewhere
(key names translated: Strg+Umschalt+M in German). Keys another action has open a "Replace /
Cancel" prompt (Replace leaves the other action unbound). Refused: a lone modifier; keys
needed for typing in the search field (letters, digits, Space, editing / cursor keys without
⌘ / Ctrl, and ⌥ + a character on a Mac), except the old Space (play / pause) and Esc;
⌘C / ⌘V / ⌘X / ⌘A / ⌘Z / ⇧⌘Z; system keys (⌘Tab, ⌘Space, ⌃Space, ⌥⌘Esc, ⇧⌘3/4/5, ⌘`;
⌘Q / ⌘H / ⌥⌘H / ⌘M only for Quit / Hide / Hide Others / Minimize; Alt+Tab, Alt+F4,
Ctrl+Alt+Del on Windows / Linux). One shortcut per action. **Applying** is live:
`shortcuts::apply` copies every binding of the keymap that isn't the app's (the app's carry
`KeyBindingMetaIndex(0)`, which GPUI also assumes for untagged bindings, so `NoAction`
precedence is unchanged), clears the keymap, re-adds those in their order — gpui-component's
input, list, menu, dialog, select … bindings survive — then the app's bindings with the
fixed context ones (Space = `NoAction` in `Input`; back / forward also in `Input`, whatever
they are bound to; Esc in `MusicApp`), and rebuilds the menu bar, whose key equivalents come
from the keymap (a stale one would keep firing through AppKit). `SettingsPanel::changed`
calls `shortcuts::sync`, so imports and restored backups apply too. Global media keys and
headphone buttons are the OS media controls (`services.rs`), not this keymap.

| | |
|---|---|
| ![Keyboard shortcuts](docs/screenshots/shortcuts-section.png) | ![Recording, refused key](docs/screenshots/shortcuts-recording.png) |
| ![Conflict prompt](docs/screenshots/shortcuts-conflict.png) | ![Cheat sheet](docs/screenshots/shortcuts-cheat.png) |
| ![Linux key names, German](docs/screenshots/shortcuts-section-linux-de.png) | |

**Verified** (release build, macOS, `@key=` through GPUI's key dispatch, temporary
`MUSIC_CONFIG_DIR`, `MUSIC_TRACE=1` route log): after `@shortcut=go_history:cmd-shift-k`, ⌘Y
did nothing and ⇧⌘K opened History; `k` was refused (typing), ⌘Q refused (system), ⌘S
opened the conflict prompt and Replace left Shuffle unbound; while recording, ⌘1 was recorded
and did not navigate, ⌘L was recorded (conflict prompt), not executed; the overrides were
saved and applied at the next launch; ⌘F + `h`, Space, `i`, Enter searched "h i" (Space is
text in the field), ⌘[ inside the field went back; after `@shortcut-reset=all`, ⌘1 / ⌘Y
worked again and ⇧⌘K did nothing; then ⌘A + Backspace in the search field (gpui-component's
bindings after the rebuild) cleared it; Esc with the cheat sheet open closed only the dialog,
the next Esc went back; `@shortcut-menu` showed the menu's key equivalents follow (Quit lost
⌘Q when cleared, Edit's ⌘C / ⌘V / ⌘A stayed). **Not verified**: a physical keyboard (only
synthetic keystrokes), the menu bar on screen, Windows / Linux (the Linux screenshot is
simulated with `MUSIC_SHORTCUTS_OS`), non-US keyboard layouts.

### Settings search

A search field at the top of the settings sidebar finds a setting by name, description or
synonym (`settings/search_ui.rs`, `search_match.rs`, `search_index.rs`, `reveal.rs`). ⌘F /
Ctrl+F on the settings page focuses it (the same editable *Search* shortcut; pressed again
in the field it goes to the music search). An empty field lists recently opened settings
(this session) and suggestions — Theme, Streaming quality, Equalizer, lyrics animation
style, Progress bar style, Keyboard shortcuts, Check for Updates, Profile. While typing it
shows up to eight ranked matches with the setting's title, its place (*Appearance › Player
bar*) and the description, matches underlined; ↑ / ↓ move, Enter (the best match is
preselected) or a click opens it, Esc clears the field, then closes the list. "No settings
match" comes with a hint. Choosing a result opens the section, scrolls the row into view
(a fifth of the viewport from the top, unless it is already visible), highlights it with
a soft accent wash for 1.5 s (a fade with full motion; shown and removed without a fade
with reduced motion or animations off) and moves the keyboard focus to the row's first
control (switch, button, slider or text field; the row itself if it has none).

**Index.** `search_index::ENTRIES` lists every setting row and group of the sections — 143
entries — as the same `k!` keys the rows render with (title, description, group) plus the
section, single-word English keywords / synonyms ("dark", "colour"/"color", "bitrate",
"eq", "hotkey", …) and an anchor id. `all()` adds one entry per section and one per keyboard
shortcut (from `shortcuts::ACTIONS`). Rows register their anchor through the existing
helpers: `row_at("playback.quality", …)`, `group_at`, `field_at`, `slider_row_at` or
`.anchor(id)` on any `Div` (`reveal.rs`). An anchor costs a string compare per row while no
reveal is pending; the target row gets an invisible `canvas` whose prepaint reads the row's
bounds against the content's `ScrollHandle` and sets the offset; the panel polls for it
(16 ms timer, so it works without display-link frames too), then starts the flash and moves
the focus. A row that isn't shown right now (it depends on another option) hands over to its
dotted parent (`appearance.bar.gradient_direction` → `appearance.bar`), then the section top.

**Matching** (`search_match.rs`): the title, keywords, group, section and description in the
UI language, and in English (keywords are always English), lowercased with accents folded
and split into words. Per query word the best of: the whole word (1.0), a prefix (0.8–0.95),
inside a word (3+ letters or CJK, 0.5), one typo from 4 letters with the first letter right,
two from 8 (swap / missing / extra / wrong letter, 0.45–0.62), times the field's weight
(title 1, keywords 0.9, English title 0.85, group 0.55, section 0.5, description 0.4).
Every word has to match; bonuses when all words are in the title (+15), the title starts
with the query (+25) and for the suggested settings (+6). The normalized index is built
once per UI language when the field is first used; a query is a scan of ~200 entries.
The field is its own entity, so typing only notifies it (GPUI still re-renders its ancestors,
the settings panel and the app shell, as for the header's search field).

**Tests**: ranking ("quality" → Streaming quality, "eq" → Equalizer, "theme", "bitrate",
"lyrics style", "check for updates", …), synonyms ("dark", "colour", "color", "volume",
"EQ", "shortcut", "update", "hotkey", "login"), typos ("equalzier", "shufle", "crosfade",
"langauge", "qualty", "normalisation"), German titles plus English keywords, highlight
ranges, snippets; every index key is translated in all 18 locales; every anchor is
registered by exactly one row (a scan of `src/settings/*.rs`) whose file uses the entry's
title and description keys, so a renamed row can't silently drift from the index; hidden rows
have a registered parent. Script hooks: `@settings-search=QUERY` (opens Settings, types,
prints the ranked list with anchors and scores), `@settings-search-pick=N`, and
`@settings-anchors` (shows every section and prints which index rows it draws; hidden rows
with their fallback).

| | |
|---|---|
| ![Results for "gradient"](docs/screenshots/settings-search-query.png) | ![Empty field: suggestions](docs/screenshots/settings-search-empty.png) |
| ![The picked row, highlighted](docs/screenshots/settings-search-picked.png) | ![No match](docs/screenshots/settings-search-none.png) |
| ![Suggestions for "eq"](docs/screenshots/settings-search-eq.png) | |

### Settings file and secrets

`settings.json` (volume, EQ, Last.fm API key + user name, ListenBrainz user name, Discord
switch + id + `activity`, theme + text size, shuffle + repeat, `audio`, `lyrics`,
`now_playing`, `scrobble_rules`, `content` (language / country / filters / autoplay),
`network` (proxy), `appearance.language` (UI language: a catalog code or `system`),
main window and mini player frames, and `library`: privacy switches,
play-cache limit, music folders, the signed-in YouTube account's name / avatar /
`auth_user` / channel, `library.downloads` (download liked songs), `sponsorblock`, `together`
(incl. `relay_url`), `spotify`, `ai_filter`, `cast`, `custom_theme`, `player_bar`, `shortcuts`) lives in the platform config dir — macOS
`~/Library/Application Support/cratetune/`, Linux `~/.config/cratetune/`, Windows
`%APPDATA%\cratetune\config\` — or `$MUSIC_CONFIG_DIR`. It is written 500 ms after the last
change and on quit, atomically (temp file + rename), mode 0600 in a 0700 directory. Missing
fields fall back to defaults, unknown ones are ignored, out-of-range values are clamped, and a
file that isn't valid JSON is moved to `settings.json.bad`; an unknown theme / repeat value
(from a newer version) falls back to the default instead. `shortcuts` holds only changed
shortcuts, action id → keys (`{"next_track": "secondary-shift-right", "go_history": ""}`;
`secondary-` = ⌘ on macOS / Ctrl elsewhere, so an export means the same keys on every
platform; `""` = no shortcut; unknown ids or unreadable keys are ignored). It is part of the
settings export / import, not of profiles (those carry the look and resource use only).

The Last.fm shared secret and session key, the ListenBrainz token, the Paxsenix /
BetterLyrics / AI-translation API keys, the proxy password, the YouTube Music sign-in
cookie, the Spotify refresh token and the AI-filter API key go to the OS keychain
(`keyring` 4: macOS Keychain, Windows Credential Manager, Secret Service), service
`cratetune`, one entry each. If the keychain fails (or `MUSIC_SECRET_STORE=file`), they are
stored in the `secrets` object of `settings.json` (still 0600) and moved back into the keychain
the next time it accepts a write; the Storage and Scrobbling sections show where secrets are kept. The keychain
is only read for accounts the settings say exist, on a worker thread (macOS may show an
"allow access" prompt — for unsigned dev builds it does so after every rebuild, because the
item's ACL is tied to the binary). Secrets are never logged.

### Environment hooks

| Variable | Effect |
|---|---|
| `MUSIC_QUERY=…` | pre-fill and run a search (`MUSIC_GPUI_QUERY` still works) |
| `MUSIC_AUTOOPEN=1` | play the first hit and open Now Playing (`MUSIC_GPUI_AUTOPLAY=1`: play only) |
| `MUSIC_ROUTE=library:albums` | open a page at startup (`home`, `explore`, `search:q`, `settings:eq`, `artist:ID`, `album:ID`, `playlist:ID`, `podcast:MPSP…`, `episode:MPED…`, `library:podcasts`, `browse:ID\|PARAMS`, `artist-items:ID\|PARAMS`, …) |
| `MUSIC_OPEN_SETTINGS=1\|<section>` | open the settings page (`eq`, `integrations`/`accounts`, `appearance`, `about`, …) |
| `MUSIC_DEMO_CLOCK=1` | demo clock instead of audio (also used automatically when `Player::new` fails) |
| `MUSIC_VOLUME=0.0` | volume for this session (muted real-device tests; ⌘↑/↓ and `@volume` still save) |
| `MUSIC_EQ_PRESET=Bass` | apply an EQ preset at startup (saved like a click) |
| `MUSIC_CONFIG_DIR=…` / `MUSIC_SECRET_STORE=file` | other settings dir / skip the keychain |
| `MUSIC_TRAY=0` | no menu-bar item / notification-area icon |
| `MUSIC_CONSOLE=1` | Windows release builds: log to the terminal that started the app (or a new console window) |
| `MUSIC_SMOOTH_WHEEL=0\|1` | wheel notches glide (default on Windows / Linux, off on macOS; `=1` with `@wheel` tests it on macOS) |
| `MUSIC_LANG=de` / `MUSIC_SYSTEM_LANG=ja-JP,en` | UI language for this session (not saved) / pretend the system prefers these languages |
| `MUSIC_ONBOARDING=1\|0` | force / suppress the first-run guide (it is skipped automatically for `MUSIC_SCRIPT` / screenshot runs) |
| `MUSIC_UPDATE_REPO=owner/name` | enable the update check against that repo (testing; the default comes from `packaging/app.env`) |
| `MUSIC_INNERTUBE_API=http://127.0.0.1:PORT` | a stand-in for music.youtube.com (`POST /youtubei/v1/<endpoint>`); loopback origins only, since the account cookie is sent along. Used with `MUSIC_CONFIG_DIR`, `MUSIC_SECRET_STORE=file` and `@cookie=…` / `@account-index-status` to drive the account flows against a fake server |
| `MUSIC_UPDATE_API=http://127.0.0.1:PORT` | a stand-in for the GitHub API (`GET /repos/<repo>/releases`; assets from the same origin are allowed) |
| `MUSIC_UPDATE_FAKE_VERSION=0.0.1` | pretend to run that version (update checks only) |
| `MUSIC_UPDATE_FAIL=copy\|swap\|verify\|launch` | make that install step fail (rollback tests) |
| `MUSIC_FIXTURES=crates/music-core/tests/fixtures/innertube` | offline fixture mode (`music_core::fixtures`): InnerTube answered from the recorded JSON files (Home + its continuation, Explore, Charts, moods, new releases, album / artist / playlist pages, search, next), every feed shelf filled to 12 cards, generated artwork, and the shared HTTP agent pointed at a closed local port; for perf checks and screenshots without network. `MUSIC_FIXTURE_PAGES=N`: feed pages after the first (default 20) |
| `MUSIC_NO_CULL=1` | build every page section on every frame, as before `components/cull.rs` (measuring what culling saves; `scripts/perf-frames.sh` must fail with it) |
| `MUSIC_NO_TRANSITIONS=1` | switch dynamic colours at once (no 400 ms cross-fade) |
| `MUSIC_REDUCE_MOTION=1\|0` | pretend the OS asks for reduced motion (or doesn't); Animations → System follows it |
| `MUSIC_ANIMATION_SCALE=10` | stretch every transition with full motion by that factor (like Android's "Animator duration scale"), to check motion frame by frame |
| `MUSIC_REDUCE_TRANSPARENCY=1\|0` | pretend the OS asks for reduced transparency (or doesn't): window backgrounds and the translucent sidebar go opaque |
| `MUSIC_BAR_SPECTRUM_DUMP=1` | print the player bar analyzer's band statistics once a second (tuning the Equalizer style) |
| `MUSIC_MALLOC=system` | keep macOS's default allocator behaviour (no re-exec with `MallocSpaceEfficient=1`, see `memory.rs`; for comparisons) |
| `MUSIC_TRACE=1` | log playback transitions, seeks, saves, route changes, artwork downloads; `MUSIC_TIMINGS=1`: renders/s and frame intervals (p50 / p95 / max) of the window (`app`), the player bar (`bar`) and the mini player (`mini`), once a second |
| `MUSIC_SCRIPT="5:@next,9:@seek=75,30:@quit"` | timed actions (any build) |
| `MUSIC_TITLEBAR=system\|custom` | this session: the system title bar + old header, or the custom top bar (overrides Appearance → Window) |
| `MUSIC_TITLEBAR_STYLE=windows\|linux\|mac` | debug / screenshot builds: draw that platform's window controls in the top bar |
| `MUSIC_ON_TOP=1` | keep the main window above other apps and on every Space (CPU sampling while the machine is in use: macOS sends an occluded or off-Space window no frames) |
| `MUSIC_SHORTCUTS_OS=linux\|windows\|mac` | screenshot builds only: shortcuts as on that platform (key names, Ctrl as the shortcut modifier) |
| `MUSIC_GPUI_SCREENSHOT="12:a.png,13:@settings,14:b.png,15:mini:m.png"` | offscreen shots + actions, quits after the last (feature `screenshot`; `mini:` shoots the mini player) |

Actions (`script.rs` has the table): input `@key=cmd-right` (a real keystroke through
GPUI's key dispatch), `@click=X;Y @rclick=X;Y @move=X;Y @mouse-back @mouse-forward`
(synthetic mouse events at window coordinates: hit-testing, hover, context menus);
playback `@play=N @next @prev @seek=S @toggle @open @close @volume=V`; navigation
`@nav=ROUTE @back @forward @search=Q`; queue `@play-next=N @enqueue=N @queue[=on|off]
@queue-move=A:B @queue-remove=N @queue-jump=N @queue-clear @shuffle=on|off
@repeat=off|all|one`; theming (`theme_script.rs`) `@custom-theme=FIELD:VALUE @theme-preset=ID
@theme-reset @theme-status @settings-export=PATH @settings-import=PATH @theme-export=PATH
@theme-import=PATH @import-confirm @profile=ID @profile-new=NAME @profile-duplicate
@profile-rename=NAME @profile-delete @profile-reset @profile-export=PATH @profile-import=PATH
@profile-status @auto-download-liked=on|off @remove-unliked=on|off
@download-all|download-cancel|download-remove=liked|library @download-status`;
windows/appearance `@mini[=on|off] @theme=dark|black|dynamic
@font-scale=1.125 @resize=W;H`; settings `@settings[=section] @close-settings
@settings-search=QUERY @settings-search-pick=N @settings-anchors
@eq=Preset|on|off @field=lastfm-key|lastfm-secret|lb-token|discord-id:VALUE
@lastfm-connect @lastfm-finish @lastfm-disconnect @lastfm-clear @lb-validate
@lb-disconnect @discord=on|off`; player `@layout=split|centered|lyrics|immersive|card|minimal|editorial|queue
@np-bg=blur|gradient|solid|glow @mini-style=theme|artwork
@lyrics-style=karaoke|apple|slide|glow|fade|none @lyrics-size=40 @lyrics-spacing=1.5
@lyrics-align=left|center|right @translate=on|off @romanize=SCRIPT:on|off @lyrics-reload
@lyrics-source=NAME|auto @lyrics-nudge=MS|reset @lyrics-sources
@kanji-dict[=remove|cancel]
@sleep=MIN|eot|off|5s @speed=1.25 @pitch=-2 @crossfade=6 @quality=low|normal|high
@normalize=on|off @skip-silence=on|off`; browse `@radio=N` (radio from search result N),
`@suggest` (print the search dropdown), `@proxy=KIND:HOST:PORT|off`, `@locale=de:DE`,
`@scroll=X;Y;DY`, `@wheel=X;Y;LINES`, `@dns=system|cloudflare|google|quad9|URL[;nofallback]`, `@dns-test`,
`@hide-videos[=off]`; modules `@modules=youtube|first|only`, `@module-install=PATH|URL`,
`@module-catalog=URL`, `@module-confirm`, `@module-cancel`, `@module-open=N|ID`,
`@module-field=KEY:VALUE`, `@module-save`, `@module-check=N`, `@module-update=N`,
`@module-enable=N:on|off`, `@module-remove=N`; integrations (`integrations/script.rs`) `@sb=on|off @sb-mode=auto|ask
@sb-category=CAT:on|off @sb-skip @sb-status @play-id=ID[:TITLE] @set=FIELD:VALUE
@together-host[=FILE] @together-join=LINK|file:PATH @together-leave @together-approve
@together-deny @together-kick=NAME @together-ban=NAME @together-allow=add|control|approval:on|off
@together-suggest=N @together-control=play|pause|next|prev|seek:S @together-status
@together-host-relay[=FILE] @together-join-code=CODE|file:PATH @together-transfer=NAME
@ai-filter=on|off @ai-category=KEY:on|off
@ai-filter-status @ai-filter-clear @cast-scan @cast=NAME|IP:PORT[:NAME] @cast-stop[=off]
@cast-status
@import-file=PATH @spotify-playlist=URL @spotify-liked @spotify-playlists @import-accept=N
@import-save[=NAME] @import-cancel @import-status @export=PLAYLIST:FORMAT:PATH`;
recognition `@recognize` (microphone), `@recognize-file=PATH`,
`@recognize-cancel`, `@recognize-history=N`; `@onboarding[=STEP|off]`, `@onboarding-next`,
`@onboarding-back` (`release_script.rs`); updates (`update_script.rs`) `@update-check`,
`@update-menu` (the "Check for Updates…" item), `@update-status`, `@update-download`,
`@update-cancel`, `@update-install[=norestart]` (alias `@update-apply`), `@update-retry`,
`@update-pref=auto-check|auto-install:on|off`, `@update-pref=prereleases:on|off|auto`; `@lang=CODE|system` (UI language,
saved); keyboard shortcuts (`shortcuts/script.rs`) `@shortcut=ACTION:KEYS` (as the Change
button: refused / conflict prompt; empty KEYS = none), `@shortcut-replace`,
`@shortcut-cancel`, `@shortcut-record=ACTION` (the next `@key=` is recorded),
`@shortcut-reset=ACTION|all`, `@shortcut-status`, `@shortcut-sheet`, `@shortcut-menu` (the
macOS menu items' key equivalents); lyrics cards (`lyrics_card.rs`)
`@card-select=3;4;5 @card-open @card-style=aspect:story|bg:blur|album|dark|light|align:left|size:large|art:off
@card-save=PATH @card-copy @card-close`; measurement player bar (`bar_script.rs`) `@bar-style=wavy @bar-bg=gradient @bar-gradient=dir:diagonal @bar-hover=0.4 @bar-status @waveform-status`,
app-wide look and Motion & effects (`look_script.rs`) `@app-look=off|tint|gradient|glow
@app-look-opt=follow|dim|tint|animate:on|off @app-look-opt=intensity:0.7|dir:diagonal
@motion=system|full|reduced|off @effects=transitions|hover|headers|shadow|translucent:on|off
@effects=corners:theme|square|rounded|round @effects=cards:small|regular|large
@bar-art=standard|edge @look-status`,
bar items (`bar_items_script.rs`) `@bar-item=KEY:on|off @bar-items=default|none|all @bar-items-status
@quality-menu @bar-menu @bar-customize @bar-add-to-playlist`, `@bench-bar=N[:MS]` (only the bar marked dirty), `@bench-backdrop=N[:MS]` (only the app-wide backdrop), `@bench=N[:MS]` (draws the main window N
times MS ms apart and prints the draw times: the UI's CPU per frame, also with the screen
locked); `@quit`.

Screenshot builds draw both windows every 200 ms and right before each shot: while the
screen is locked macOS delivers no display-link frames, so nothing would redraw (and
lazily started artwork downloads would never begin).

### Player bar redesign: progress styles, backgrounds

| Before | After |
|---|---|
| ![Before: playing, 1280 pt](docs/screenshots/bar-before-playing-1280.png) | ![After: playing, 1280 pt](docs/screenshots/bar-playing-1280.png) |
| ![Before: 880 pt](docs/screenshots/bar-before-playing-880.png) | ![After: 880 pt](docs/screenshots/bar-playing-880.png) |
| ![Before: casting, Together, SponsorBlock at 880 pt](docs/screenshots/bar-before-chips-cast-880.png) | ![After: casting, Together, SponsorBlock at 880 pt](docs/screenshots/bar-chips-cast-880.png) |
| ![Before: loading](docs/screenshots/bar-before-loading.png) | ![After: loading (status under the artist)](docs/screenshots/bar-loading-1280.png) |
| ![Before: idle](docs/screenshots/bar-before-idle-880.png) | ![After: idle](docs/screenshots/bar-idle-880.png) |

| | |
|---|---|
| ![Hover: thumb + time](docs/screenshots/bar-hover-1280.png) | ![Volume bubble](docs/screenshots/bar-volume-tooltip.png) |
| ![Thick](docs/screenshots/bar-style-thick.png) | ![Simple](docs/screenshots/bar-style-simple.png) |
| ![Wavy](docs/screenshots/bar-style-wavy.png) | ![Equalizer](docs/screenshots/bar-style-equalizer.png) |
| ![Waveform: Despacito, playing](docs/screenshots/bar-style-waveform.png) | ![Waveform: Bohemian Rhapsody](docs/screenshots/bar-waveform-song2.png) |
| ![Waveform, paused (same shape, only the play button and fill differ)](docs/screenshots/bar-waveform-paused.png) | ![Waveform, hover](docs/screenshots/bar-waveform-hover.png) |
| ![Waveform placeholder (shape not known yet)](docs/screenshots/bar-waveform-placeholder.png) | ![Mini player: waveform](docs/screenshots/bar-mini-waveform.png) |
| ![Artwork glow, playing](docs/screenshots/bar-bg-glow-playing.png) | ![Artwork glow, paused](docs/screenshots/bar-bg-glow-paused.png) |
| ![Dynamic gradient, playing](docs/screenshots/bar-bg-gradient-playing.png) | ![Dynamic gradient, paused (dimmed)](docs/screenshots/bar-bg-gradient-paused.png) |
| ![Gradient, dim theme, playing](docs/screenshots/bar-bg-gradient-dim-playing.png) | ![Gradient, dim theme, paused](docs/screenshots/bar-bg-gradient-dim-paused.png) |
| ![Gradient, black theme, playing](docs/screenshots/bar-bg-gradient-black-playing.png) | ![Gradient, black theme, paused](docs/screenshots/bar-bg-gradient-black-paused.png) |
| ![Gradient, diagonal, 90 %](docs/screenshots/bar-bg-gradient-diagonal-90.png) | ![Gradient, right to left](docs/screenshots/bar-bg-gradient-rtl.png) |
| ![Pulse](docs/screenshots/bar-bg-pulse.png) | ![Dynamic theme](docs/screenshots/bar-theme-dynamic.png) |
| ![Mini player: standard](docs/screenshots/bar-mini-standard.png) | ![Mini player: wavy + gradient](docs/screenshots/bar-mini-wavy-gradient.png) |
| ![Now Playing visualizer](docs/screenshots/bar-np-visualizer.png) | ![Settings → Appearance → Player bar](docs/screenshots/bar-settings.png) |

**Review of the old bar** (screenshots `bar-before-*`): the transport sat off-centre (the
chip area beside it was only on one side), the source tag and the Cast button floated in
the transport row, the progress and volume thumbs were large black discs with no
contrast on the dark surface and the volume thumb at 0 % covered the mute icon; icons
mixed 24 and 32 pt buttons (secondary ones below the 28 pt hit-target minimum); the time
showed only the length; status messages ("Loading…", errors) sat far from the track
they belong to; there was no lyrics button and the Now Playing chevron had no active
state; idle / loading artwork was an empty box; at 880 pt the progress bar shrank to
~220 pt and the right zone kept every control.

**Now** (`components/player_bar.rs`): three zones — track info (artwork with a
placeholder, title, artists, a status line in the warning / danger colour, like) ·
transport (32 / 36 / 40 pt buttons, toggles tinted in the accent, tags left and
SponsorBlock / Together chips right of it, both flanks equal so it stays centred) above
the progress row (elapsed, track, remaining / length — click toggles) · secondary
(lyrics, queue, sleep timer, Cast, mini player, Now Playing, mute + volume). The side
zones are equally wide (27 % of the window, 200–380 pt), so the transport is centred in
the window. `bar_layout` drops controls by priority instead of overlapping: Now
Playing, queue and mute always, then an active Cast session and an armed sleep timer,
the volume slider (92 / 80 / 64 pt), lyrics, Cast, sleep timer, mini player, the timer's
label (unit-tested 700–2400 pt). Progress and volume are one custom element
(`components/progress.rs`): hover reveals the thumb and a lighter "ghost" fill to the
pointer, a time bubble follows the pointer / scrub, click or drag seeks (`@bar-hover`
drives a real mouse move for tests); the volume shows a percentage bubble and changes
by scrolling over the slider or the mute button. Buttons keep gpui-component's keyboard
focus ring and tab order. The lyrics button opens Now Playing with lyrics in view
(designs without a lyrics pane show "Lyrics first" until it closes).

**Progress styles** (Settings → Appearance → Player bar; `player_bar.progress_style`):
Standard (4 pt, today's look), Thick (8 pt, pill thumb), Simple (2 pt hairline), Wavy
(the played part is a sine wave — 20 pt wavelength, half a wavelength per second, calm
when paused or dragging, gap and pill thumb, stop dot; after ArchiveTune's
`WavySliderExpressive`), Equalizer (one bar per 5 pt from the bar's own
`SpectrumAnalyzer`, played bars in the accent, peak caps optional, still seekable). The
analyzer mapping was tuned on real music with `MUSIC_BAR_SPECTRUM_DUMP=1` (band means
per group, % full / empty, level, once a second): with the defaults pop / rock averaged
0.35–0.7, never reached the top and the low bands sat ~0.25 above the mids; quiet piano
used only the middle octaves. Now floor −64 dB, ceiling −16 dB, +4 dB / octave
(`bar_fx::bar_spectrum_config`): 0.4–0.65 across all groups for the same songs.

**Waveform** (`progress_style: "waveform"`): the song's loudness shape, SoundCloud-style —
one 2 pt bar per 3 pt, mirrored around the centre line, height = the highest of the
`music_core::Waveform` buckets it covers; played bars (and the played part of the bar the
position is in) in the accent, the rest muted, the hover ghost and time bubble as for the
other styles, click / drag seeks. It is static: no frames of its own, no spectrum tap, the
fill follows the app's once-a-second update. Until the shape is known (track just started,
still computing, a preview, a live stream, a decode error, the demo clock or casting) a
flat row of low bars (16 %) stands in; when it arrives the bars grow into the shape in one
300 ms fade (`TrackFx::wave_step`); a cached shape shows at once. The app's poll tells the
player to compute waveforms only while this style is selected
(`PlayerBarConfig::wants_waveform`; the mini player uses the bar's style when "Same look in
the mini player" is on) and notifies only when the status changes. Settings shows a one-line
note under the styles while Waveform is selected.

![Settings → Appearance → Player bar with Waveform](docs/screenshots/bar-settings-waveform.png)

**Background reacting to play / pause** (`player_bar.background_effect`, off by
default): **Artwork glow** (the blurred artwork plus the artwork's main colour behind the
track info, fading towards the transport), **Dynamic gradient** (two colours of the
artwork; direction left → right / right → left / diagonal, intensity 30–90 %, optional
slow drift), **Pulse** (a band of the artwork's colour behind the transport, width and
strength follow the music's loudness). Colours come from the dynamic theme's artwork
analysis (`palette.rs` seeds as tonal colours, or `AppPalette` for grey art) — computed
once per track, also when only the bar needs them; nothing is extracted twice.
**Dim when paused** (default on) fades to a dimmed, desaturated version; otherwise the
colour stays. Glow and the static gradient change in one 350 ms transition (new track,
play / pause) and then draw nothing on their own.

**Mini player**: the same track (click / drag to seek) and background
(`player_bar.mini_follows_bar`); **Now Playing**: an optional spectrum strip along the
bottom edge (`player_bar.np_visualizer`).

**Static by default, animations opt-in.** Default settings never ask for frames: the
fill and times follow the app's once-a-second update. Wavy (~17 fps), Equalizer (~20 fps),
Pulse (~17 fps), the animated gradient (~13 fps) and the visualizer wake on timers
(`bar_fx::EQ_INTERVAL` 40 ms, `ANIM_INTERVAL` 50 ms, `GRADIENT_INTERVAL` 66 ms) only
while music plays; paused they finish their fade / let the bars fall and stop. A wake-up
is only re-armed by a render, so a hidden or occluded window (no frames) and a bar
covered by Now Playing stop by themselves. The spectrum tap (`Player::set_spectrum_enabled`)
is on only while a visible view asks for it (`MusicApp::want_spectrum`), and the poll
turns it off 2 s after the last request.

**Why a bar frame is cheap.** GPUI draws the whole window from the root on every frame
and re-renders every view that isn't cached; a full redraw of the shell with a search
page costs ~5.3 ms (`@bench=300`), far too much for 20 fps. The bar is its own view
(`PlayerBar`); its button zones and everything above it (`MusicApp::render_shell`) are
`AppRegion`s — rendered from the app, re-rendered whenever the app notifies — embedded as
*cached* views while the bar is "live" (animating, fading or under the pointer), and
inline otherwise (so the static path is exactly the old one). A bar frame then redraws
only the bar's tracks and background: `@bench-bar` 1.0–1.7 ms; the rest is GPUI replaying
the cached scene, mostly its tab-stop map (`TabStopMap::replay`, profiled with `sample`).

**CPU** (release, macOS arm64, 1180 × 793, `MUSIC_ON_TOP=1`, "Instant Crush" seeked to
1:10, muted real device, Now Playing closed; `ps -o %cpu=` once a second for 12 s, avg;
several runs where noted — other agents were building and measuring on the same machine,
single samples up to ~100 % from that were discarded and re-run):

| Scenario | CPU % avg | renders / s |
|---|---|---|
| Before (main) | 0.7 / 1.4 / 2.6 / 1.3 / 1.2 | ~1 |
| Static default (Standard, no effect) | 1.6 / 0.7 / 2.7 / 0.4 / 1.1 | ~1 |
| Minimal / Fast profile | 0.4 | ~1 |
| Thick / Simple | 1.2 – 1.1 / 1.2 – 0.4 – 0.9 | ~1 |
| Waveform (cached / just computed), same run conditions as Standard 1.0 † | 1.2 / 1.2 | 2–3 (as Standard in that run) |
| Artwork glow / dynamic gradient (static) | 0.9 – 1.4 / 1.2 – 1.2 | ~1 (+ one 350 ms fade) |
| Wavy | 5.9 / 6.5 / 4.8 | 16–18 |
| Equalizer | 6.6 / 6.9 / 4.3 | 18–22 |
| Pulse | 6.5 / 5.4 / 5.1 | 16–17 |
| Dynamic gradient, animated | 2.7 / 5.0 | 13–14 |
| Wavy / Equalizer / Pulse / animated gradient, paused | 0.0 / 0.2–0.4 / 0.3 / 0.0–0.3 | 0 |
| Mini player open: static / with Wavy (both animate) | 1.2 – 1.3 / 7.3 | 1 / 17 |
| Now Playing open (lyrics) without / with the visualizer | 8.5 – 9.6 – 7.7 / 10.4 – 10.8 | 46–50 |

† Waveform round (release, macOS arm64, a shared machine at load average 45–70, so only
same-session pairs are comparable): "Despacito" seeked to 1:10, 12 one-second `ps` samples
from 16 s: Standard 1.0, Waveform 1.2 (cache hit) and 1.2 (computed in that run); both
2–3 renders/s with the same startup / seek bursts (`MUSIC_TIMINGS=1`), no frames of the
Waveform style's own apart from the one 300 ms fade. One-time cost per song, in the app
(utility QoS, `@waveform-status`): AAC 4:41 decoded in 311 ms of CPU (1.1–4.3 s wall on
the loaded machine), Opus 4:22 / 5:59 read from the bitstream in 14 / 22 ms of CPU
(91 / 650 ms wall, the latter following the download); a replay reads the 263-byte file.
First audio (Loading → Playing, warm player cache, alternating runs): Standard 0.60 /
0.62 / 0.67 s, Waveform 0.61 / 0.61 / 0.60 s — unchanged (the decode waits for 0.5 s of
playback). RSS while playing: 273 / 272 MB (Standard / Waveform). With the "background"
QoS class instead of "utility" the job got no CPU for 15+ s on this machine.

Each animated frame costs ~3–4 ms of process CPU in total (draw ~1–1.7 ms plus presenting
the whole window), which is why the rates are capped at 13–22 fps rather than 30.

**Settings** (`player_bar` in settings.json, carried by profiles and theme files through
`portable::BAR_STYLE_KEYS`; the least-resource values are what the Minimal / Fast
profile sets, `PlayerBarConfig::least_resources`):

| Key | Default | Least resources |
|---|---|---|
| `progress_style` | `standard` | `simple` (`standard` / `thick` / `waveform` are static too, but `waveform` reads each new song once; `wavy`, `equalizer` animate) |
| `peak_caps` | `true` | `false` |
| `background_effect` | `false` | `false` |
| `background` | `glow` | any (unused while off; `pulse` animates) |
| `gradient_direction` | `left-to-right` | any |
| `gradient_intensity` | `0.5` | any (0.1–1) |
| `animate_gradient` | `false` | `false` |
| `dim_when_paused` | `true` | any |
| `show_remaining` | `false` | any |
| `scroll_volume` | `true` | any |
| `mini_follows_bar` | `true` | any |
| `np_visualizer` | `false` | `false` |
| `items.*` (see below) | today's bar; `add_to_playlist` off | unchanged (hidden buttons save nothing) |

**Script actions** (`bar_script.rs`): `@bar-style=standard|thick|simple|wavy|equalizer|waveform`,
`@bar-bg=glow|gradient|pulse|off`, `@bar-gradient=dir:…|intensity:0.7|animate:on|dim:off`,
`@bar-peaks`, `@bar-remaining`, `@bar-scroll-volume`, `@mini-follow`, `@np-viz` (`=on|off`),
`@bar-hover=F|off`, `@bar-volume-hover=F|off`, `@bar-status` (settings, `animates`, tap
state), `@waveform-status` (loaded / pending / unavailable, bucket count, cache hit or
method + CPU / wall time, a 64-character sparkline of the shape), `@bench-bar=N[:MS]`; env `MUSIC_BAR_SPECTRUM_DUMP=1`.

**Verified** (screenshot build, temporary `MUSIC_CONFIG_DIR`s, real device at
`MUSIC_VOLUME=0.0` or the demo clock): every style and background on screen (above),
playing / paused / loading / idle, 880 / 1280 / 1600 pt, dark / dim / black / dynamic,
SponsorBlock "Skip" chip, Together host chip and casting to `fake_cast_receiver` at 1280
and 880 pt (the Cast label clips, nothing overlaps), mini player in three looks, the Now
Playing strip; `@bar-status` showed the tap on while the Equalizer played, off within
2 s after Now Playing covered the bar and after the bars had fallen when paused;
hover / volume bubbles through real mouse-move dispatch; the profile and theme-file
tests carry `player_bar`; Minimal / Fast sets `least_resources()` (unit test).
**Not verified:** physical mouse dragging and trackpad scrolling over the volume (the same
handlers ran through dispatched events and scripts), keyboard-only operation beyond the
buttons' tab order (the tracks themselves aren't focusable), Windows / Linux, a 120 Hz
display, a light theme (there was none then; the [light-look round](#light-mode-and-layout-round)
added light tones for the bar's backgrounds).

### Player bar items and the quality menu

| | |
|---|---|
| ![Default bar, 1280 pt](docs/screenshots/bar-items-default-1280.png) | ![With "Add to playlist"](docs/screenshots/bar-items-add-to-playlist-1280.png) |
| ![Minimal bar, 1280 pt](docs/screenshots/bar-items-minimal-1280.png) | ![Minimal bar + mini player, 880 pt](docs/screenshots/bar-items-minimal-880.png) |
| ![Quality menu on the source tag](docs/screenshots/bar-quality-menu.png) | ![Right-click menu on the bar](docs/screenshots/bar-items-menu.png) |
| ![Settings → Appearance → Player bar → Show on the bar](docs/screenshots/bar-items-settings.png) | |

**Show or hide each item** (`player_bar.items`, `settings/bar_items.rs`): like, the
source / quality tag, shuffle, repeat, the SponsorBlock "Skip" chip, the Music Together
chip, lyrics, **Add to playlist** (new: a button beside the heart that opens the
existing playlist picker, `components/playlist_dialog.rs`, for the song on the bar — a
download is added as the song, not the file; disabled without a song or without the
library database), queue, sleep timer, Cast, mini player, the Now Playing chevron and
the volume slider (the mute button stays and still scrolls the volume). Play / pause,
previous / next, the progress row and mute can't be hidden; the times already have
"Show remaining time". Defaults are today's bar; "Add to playlist" is off. Toggles live
in Settings → Appearance → Player bar → *Show on the bar* (check boxes, *Reset*) and in a
right-click menu on the bar (check items + *Customize player bar…*, which opens that
group). Changes apply at once and are saved like every `player_bar` field, so profiles
and settings exports carry them; missing fields load as defaults.

**Layout**: `bar_layout(width, casting, sleep_armed, cast_available, items)` skips hidden
items entirely — they take no room and leave no gap — and gives the room to the next
controls in the usual priority (at 880 pt without lyrics and Cast the sleep timer fits;
at 1180 pt without shuffle / repeat the source tag does). A running Cast session and an
armed sleep timer still show even when hidden (they are how you stop them). "Add to
playlist" needs a track-info zone of 240 pt (windows from ~890 pt). The side zones keep
their width so the transport stays centred. Unit tests run 700–2400 pt with casting /
sleep on and off and every item hidden alone, shown alone, all and none: zones fit,
right-zone buttons fit beside the volume, hidden items never show, and hiding one item
never hides another.

**Mini player**: not affected — it only has previous / play / next and "back to the main
window", none of which are optional on the bar either.

**Quality menu**: the source tag ("YouTube · AAC 128 kbps", now with a caret) opens Low /
Normal / High (`Quality`, with what each means), the current choice ticked, what is
actually playing, and *Playback settings…*. Picking one calls the same
`SettingsPanel::set_quality` as Settings → Playback (saved, `audio.quality`), which now
also emits `SettingsEvent::Quality`; the app then calls `Player::reload_stream`, so the
**playing song switches immediately** — from anywhere the quality is changed (menu,
settings, `@quality=`). The old stream keeps playing while the new one resolves; the deck
hands over at the same track time with a 40 ms cross-fade, so there is no gap or
repeat. The tag shows a spinner meanwhile. If YouTube returns the same format the switch
is dropped. Files and downloads keep their format (the menu says the choice applies to
streamed songs); while casting, or on the demo clock, the menu says "Applies from the
next song". A preloaded next song is loaded again at the new quality (unless the current
one ends within 12 s).

**Measured** (release, real device at `MUSIC_VOLUME=0.0`, "Despacito" video
`kJQP7kiw5Fk` seeked to 1:10, `MUSIC_TRACE=1`): Normal → High at 76.49 s: tag
"Opus 160 kbps" after 6.7 s, position 83.28 s at 23.89 s wall vs 76.49 s at 17.14 s
(+6.79 s position for +6.75 s wall); High → Low at 85.37 s: "Opus 50 kbps" 6.8 s later,
+7.22 s position for +7.23 s wall; paused at 94.56 s → Normal, resumed 5 s later from
94.56 s, "AAC 128 kbps" 2.5 s into playback. No "Buffering" status, the position never
jumped, `settings.json` had the last choice. The switch takes as long as YouTube needs
to hand out the new stream (here ~7 s, because the position lies beyond the first MiB
that is fetched early; the old stream covers the wait). Engine tests
(`reload_stream_*`, `handoff_continues_at_the_same_track_time`) check sample-exact
continuity, monotonic positions, position advance equal to the audio pulled, no gap,
the paused case and that local files are left alone.

**Cost**: nothing new per frame (the tag's bounds are recorded in the prepaint that
already runs, for `@quality-menu`). First audio (play → Playing, 3 songs × 2 runs):
main 0.55–0.80 s, this branch 0.54–1.03 s (network noise). Static bar CPU with Now
Playing closed, 1180 pt, `MUSIC_ON_TOP=1`, 12 samples from 1:16: main 0.9 %, branch 0.6 % and
1.5 % (averages of runs where the window was drawn, 2–3 renders / s in both; other agents
were building on the machine; runs where the tiling window manager left the window
undrawn: 0.1–0.5 % for both).

**Script actions** (`bar_items_script.rs`): `@bar-item=lyrics:off` (any key below, `-`
or `_`), `@bar-items=default|none|all`, `@bar-items-status` (items shown, the layout,
quality saved / playing / switching, position), `@quality-menu` (a real click on the
tag), `@bar-menu` (a real right-click on the bar), `@bar-customize`,
`@bar-add-to-playlist`; `@quality=low|normal|high` (`script.rs`) switches now too.

| `player_bar.items.` key | Default |
|---|---|
| `like`, `quality_tag`, `shuffle`, `repeat`, `sponsorblock`, `together`, `lyrics`, `queue`, `sleep_timer`, `cast`, `mini_player`, `now_playing`, `volume_slider` | `true` |
| `add_to_playlist` | `false` |

### Theming round: Customize theme, dynamic colours, profiles, downloads

| ![Customize theme](docs/screenshots/theme-customize.png) | ![Accent and surfaces](docs/screenshots/theme-accent.png) |
|---|---|
| ![Dynamic colours from the artwork](docs/screenshots/theme-dynamic-np.png) | ![Rosé preset (tint, round corners)](docs/screenshots/theme-rose-home.png) |
| ![High contrast, sharp, compact](docs/screenshots/theme-high-contrast.png) | ![Profiles](docs/screenshots/theme-profiles.png) |
| ![Download all: downloading 2 of 5](docs/screenshots/theme-download-all.png) | ![Import preview](docs/screenshots/theme-import-preview.png) |
| ![Backup & sync](docs/screenshots/theme-backup.png) | ![German layout check](docs/screenshots/theme-de-customize.png) |

* **Colour pipeline** (`theme.rs`, pure up to `apply`): settings + the current artwork's
  colours form a `Look`; `resolve` turns it into a `Resolved` (accent, secondary,
  tertiary, surface tint); `themed_colors` derives every gpui-component token from the
  stock dark theme (surfaces re-lit for darkness and tinted in hue — lightness is kept,
  so contrast doesn't change —, foreground / border lifts for contrast, accent-derived
  primary / ring / slider / progress / selection / list-active / link / caret tokens);
  `apply` sets them in one `Theme::update` plus `AppColors` / `AppPalette` and the radius
  / density atomics. **Defaults override nothing** (test `defaults_override_nothing`), so
  the stock look is unchanged until an option is touched.
* **Contrast**: every accent (custom, preset or from artwork) is raised in tone, hue and
  chroma kept, until it reaches the level's WCAG ratio against the background (4.5 / 5.5
  / 7:1); text on it is black or white, whichever contrasts more.
* **Dynamic colours** (`palette.rs`, after Material Color Utilities as used by ArchiveTune
  through MaterialKolor): the 544 px artwork is reduced to 64 px, bucketed into a 15-bit
  histogram and clustered by weighted k-means in Oklab (16 clusters); Material's `Score`
  ranks them (hue share ± 14° × 0.7 + chroma) and picks up to four seeds with distinct
  hues. Tonal palettes use OkLCh hue / chroma and **CIE L\* as the tone** (`solve` finds
  the colour of a hue / chroma at an exact tone, clipping chroma to sRGB), so tone pairs
  have a known contrast. Styles: vibrant (seed hue, chroma ≥ 0.17), muted, monochrome,
  true to artwork (seed tone, tertiary from the second seed); strength scales chroma.
  Runs on the artwork worker thread once per artwork (LRU of 64 by URL), only while the
  Dynamic theme is selected (switching to it extracts the current artwork's colours on
  demand). Cost ≈ 1 ms per artwork in release; the 400 ms cross-fade between songs
  re-applies the theme ~12 times (33 ms steps) in Oklab, then stops
  (`MUSIC_NO_TRANSITIONS=1` or the switch turns it off).
* **Customize theme** (Appearance): presets (Standard, Midnight, Rosé, Forest, High
  contrast, Artwork), Reset to default, theme export / import, live preview, accent
  swatches + hex + hue / saturation sliders, darkness (dim / standard / deep / pure
  black), surface tint, contrast, corners (gpui-component radius + `theme::radius` in our
  views), density (row heights of every song list, sidebar and settings paddings), font
  (system font list, searchable), dynamic style / strength / transitions.
* **Hard-coded colours audit**: theme cards (Appearance, welcome guide) render from
  `theme::preview`, the onboarding scrim from `AppPalette::scrim`, all list / card /
  dialog / sidebar / queue radii from `theme::radius`. Left on purpose: Now Playing
  designs and the lyrics card draw white / artwork colours on the blurred artwork, the
  schematic Now Playing previews in Appearance. The player bar uses theme tokens
  (`slider_bar`, `secondary`, `popover`, `AppColors::accent`), its backgrounds the dynamic
  palette / `AppPalette`, the mini player `AppPalette::on_artwork` on the artwork.
* **Settings export / import** (Settings → Backup & sync, `settings/portable.rs`): a
  header (`format`, `schema` = `settings::file::VERSION`, `app_version`, `exported_at`)
  around every setting except `LOCAL_ONLY` (secrets, window frames, the account, the
  "key is stored" markers). Import parses into a plan — new settings plus a per-section
  diff and notes (older schema → defaults, newer schema / unknown fields → listed and
  ignored, sections with wrong types → skipped, plain `settings.json` accepted, secrets in
  the file ignored) — shown in a preview; nothing changes before **Import**. Applied live
  (theme, audio, lyrics, content, proxy, EQ, language), then a "Restart now / Later"
  prompt for the settings page's own fields. **Theme files** (`<name>.cratetune-theme.json`)
  carry only the look and replace only it.
* **Profiles** (`settings/profiles.rs`): see the user guide. Files `profiles/<id>.json`
  (settings-export format with a `profile` header, so they import as settings and any
  export imports as a profile) and `profiles/active.json`. Every settings save updates
  the active profile; built-ins ("Default", "Minimal / Fast") take edits too, show
  "modified" and have **Reset**, and can't be renamed or deleted (decision: no automatic
  "Custom" fork — one place to look, one reset). The first launch snapshots the current
  settings into Default, so nothing changes on screen. Switching applies live.
* **Downloads** (`components/download_header.rs`, ArchiveTune's `HeaderDownloadState`):
  state from the UI-thread download flags (cached per list and flag generation, so a
  5,000-song header costs nothing while scrolling); library pages now reload only when a
  download *finishes*, not on every progress step of a batch.

**Settings JSON** (new parts, defaults shown):

```json
"custom_theme": {
  "accent": "", "surface_tint": 0.0, "darkness": "standard", "contrast": "standard",
  "corners": "regular", "density": "regular", "font_family": "",
  "dynamic": { "style": "vibrant", "strength": 1.0, "transitions": true }
},
"library": { …, "downloads": { "auto_download_liked": false, "remove_when_unliked": false } }
```

`darkness`: dim | standard | deep | black; `contrast`: standard | medium | high;
`corners`: sharp | regular | round; `density`: compact | regular | comfortable;
`dynamic.style`: vibrant | muted | monochrome | content. Unknown values fall back to the
default. Profiles: `profiles/<id>.json` = `{"format": "cratetune-settings", "schema": 1,
"app_version", "exported_at", "profile": {"id", "name"}, "settings": {"appearance",
"custom_theme", "now_playing", "lyrics"}}`, `profiles/active.json` = `{"active": "<id>"}`.

**Verified** (release `screenshot` build, temporary `MUSIC_CONFIG_DIR`, muted, display
awake): presets, accent / tint / darkness / contrast / corners / density / font applied
live and saved; dynamic theme on "Instant Crush" (accent hue 218°, 9.2:1 against the
background, tint at 35 %); liking five songs, **Download all** on Liked songs →
"Downloading 0 of 5" → all five stored, two at a time; settings export → change the look
→ import preview listing the 4 changes in 2 sections → Import restored them; theme export
/ import; profiles switch / create / reset; German / Russian / Japanese layouts of the new
groups. **Not verified**: the macOS save / open panels (the same code paths ran through
`@settings-export` / `@settings-import` / `@theme-*` / `@profile-*`), the playlist page's
"load remaining pages, then download" on a > 100-song playlist, Windows / Linux, remove
when unliked with a song mid-download.

**Measured, Default vs Minimal / Fast profile** (release, macOS arm64, display awake,
`MUSIC_ON_TOP=1`, "Instant Crush" seeked to 1:10, muted real device, other builds running
on the machine; seven interleaved runs each, avg of `ps -o %cpu=` over 12 s, `footprint`):

| | Default | Minimal / Fast |
|---|---|---|
| CPU, Now Playing open (word-synced lyrics) | 7.1–9.9 %, median 9.2 % | 0.2–1.8 %, median 1.2 % |
| CPU, Now Playing closed, playing | 1.8–3.3 %, median 2.6 % | 0.2–2.8 %, median 1.3 % |
| Footprint, Now Playing open | 186–279 MB, median 204 MB | 142–342 MB, median 243 MB |
| Footprint, closed | 150–213 MB, median 206 MB | 142–268 MB, median 199 MB |

The CPU saving is the lyrics: Minimal shows the big-artwork design (current and next line,
no per-word animation) on a solid background. Memory does not differ measurably: the
spread between runs (stream buffers, artwork cache, PoToken web view) is far larger than
what the switched-off features hold (a 320 px blurred backdrop and three 64 px glow
images per recent track, the colour seeds); the artwork cache size (48 MiB) is not a
setting. One Default run without lyrics on screen measured 1.2 %.

### App-wide look & motion

| Song 1 (Despacito) | Song 2 (Billie Eilish, "ocean eyes" search) |
|---|---|
| ![Gradient wash, home](docs/screenshots/look-gradient-home-1.png) | ![Gradient wash, home](docs/screenshots/look-gradient-home-2.png) |
| ![Gradient wash, album page](docs/screenshots/look-gradient-album-1.png) | ![Gradient wash, album page](docs/screenshots/look-gradient-album-2.png) |
| ![Glow, home](docs/screenshots/look-glow-home-1.png) | ![Glow, home](docs/screenshots/look-glow-home-2.png) |
| ![Glow, album page](docs/screenshots/look-glow-album-1.png) | ![Glow, album page](docs/screenshots/look-glow-album-2.png) |
| ![Tint, home](docs/screenshots/look-tint-home-1.png) | ![Tint, home](docs/screenshots/look-tint-home-2.png) |
| ![Tint, album page](docs/screenshots/look-tint-album-1.png) | ![Tint, album page](docs/screenshots/look-tint-album-2.png) |
| ![Settings: App-wide look](docs/screenshots/look-settings-app-look.png) | ![Settings: Motion & effects](docs/screenshots/look-settings-motion.png) |
| ![Tile hover: highlight + play button](docs/screenshots/look-card-hover.png) | ![Artwork-coloured page header (look off)](docs/screenshots/look-header-album.png) |

Player bar, **Artwork → Edge to edge** (idle / playing at 1280 and 880 pt, dynamic gradient,
waveform):

![Edge artwork, idle, 1280 pt](docs/screenshots/bar-edge-idle-1280.png)
![Edge artwork, playing, 1280 pt](docs/screenshots/bar-edge-playing-1280.png)
![Edge artwork, idle, 880 pt](docs/screenshots/bar-edge-idle-880.png)
![Edge artwork, playing, 880 pt](docs/screenshots/bar-edge-playing-880.png)
![Edge artwork with the dynamic gradient](docs/screenshots/bar-edge-gradient-1280.png)
![Edge artwork with the waveform style](docs/screenshots/bar-edge-waveform-1280.png)

Two option groups in **Settings → Appearance** (`settings/look_prefs.rs`, `look_ui.rs`),
applied by `effects.rs`, `look_state.rs` and `components/app_backdrop.rs`. Everything is
in profiles and theme files (`portable::LOOK_KEYS`: the `app_look` and `effects` sections)
and in settings export; **Minimal / Fast** sets every option to its cheapest value
(`AppLookConfig::least_resources`, `EffectsConfig::least_resources`, tested in
`minimal_is_cheaper_than_default`).

**App-wide look** (off by default) — the whole window in the current track's artwork
colours, like the bar's background effect:

| Setting | Values (default **bold**) | What it does |
|---|---|---|
| Match the artwork | **Off**, Tint, Gradient wash, Glow | *Tint*: the artwork's hue on every surface token (sidebar, panels, menus, cards, inputs) — the dynamic theme's own pipeline (`Look::art_tint` → `Resolved::art_tint`, lightness kept, so contrast doesn't change) with its 400 ms Oklab cross-fade; the accent stays the theme's. *Gradient wash*: the artwork's two main colours along the direction, fading into the background. *Glow*: a band of the artwork's light tone along the top. |
| Follow the player bar's style | **off** | While the bar's background effect is on: its style (glow / pulse → Glow, gradient → Gradient wash), direction, intensity, dimming and animation. |
| Gradient direction | left to right, right to left, **diagonal** | As the bar's (diagonal = from the top-left). |
| Intensity | 30, 50, **70**, 90 % | Opacity of the backdrop / strength of the tint. |
| Dim when paused | **on** | One 350 ms fade to 55 % (and less saturation) on pause. |
| Tint menus and panels too | **off** | Gradient / Glow plus the Tint at 60 % strength. |
| Animate | **off** | Gradient only: a slow drift (one cycle per 16 s) at ~13 fps while playing. |

How it's drawn: the backdrop is its own view, like the player bar — a few quads with GPUI
`linear_gradient`s (no images, no blur) behind the shell. A new song's colours cross-fade
once (400 ms, `TRANSITION_MS`); play / pause dims once. While it fades or drifts, the app
embeds the shell **and the bar** as cached views, so a frame repaints the gradient and
composites the cached content; no page is rebuilt. Otherwise it asks for no frames and
no timers. The drift stops when paused, with reduced / no motion, when Now Playing covers
the window, and — like every frame in GPUI — when the window is hidden or occluded (no
display-link frames). The sidebar and queue panel draw at 60 % opacity over the backdrop.
**Readability**: each backdrop colour is darkened (hue and chroma kept) until the page's
muted text keeps ≥ 4.5:1 on the strongest spot at the chosen intensity
(`readable_wash`, tested for red, yellow, cyan, white and purple artwork at 30–100 %), so
no extra scrim is needed; with no artwork colours yet it uses the theme accent's tones.

**Motion & effects:**

| Setting | Values (default **bold**) | What it does |
|---|---|---|
| Animations | **System**, Full, Reduced, Off | *System* = Full, or Reduced when macOS "Reduce motion" is on (`NSWorkspace.accessibilityDisplayShouldReduceMotion`, re-read every ~4 s) or GNOME's `enable-animations` is false (read once). *Reduced*: every `Tween` capped at 150 ms, Now Playing fades instead of sliding, pages fade without the slide, no ambient motion (bar / app gradient drift, Wavy, Pulse, Now Playing glow, the artwork spring); Equalizer bars, the visualizer and karaoke keep going. *Off*: every transition instant (also theme cross-fades and GPUI's own animations via `App::set_reduce_motion`), Equalizer / Pulse / visualizer rest, lyrics light up line by line. |
| Page transitions | **on** | 180 ms fade + 10 pt slide on push / back / forward (not on search-as-you-type or settings sections), then static. |
| Hover effects on tiles | **on** | Raised background, a shadow under the art and a round accent play button (Spotify-style) on album / playlist / artist / song tiles; the button plays without opening the page. Plain hover styles: one render per hover change. |
| Artwork-coloured page headers | **on** | Album, playlist, artist and podcast headers get a gradient in the cover's main colour (`effects::header_colors`: extracted once per cover on a worker thread from the already downloaded image, shared quantizer cache; ≥ 4.5:1 for muted text). |
| Artwork corners | **Match theme**, Square, Rounded, Round | Covers in tiles, rows, headers, the queue and the bar (circles stay circles). |
| Artwork shadows | **off** | A shadow under covers ≥ 96 pt. |
| Tile size | Small, **Regular**, Large | 128 / 160 / 200 pt tile artwork. |
| Translucent sidebar | **off** (macOS; Windows / Linux since the light-look round) | GPUI's blurred window background (`NSVisualEffectView`); everything but the sidebar paints its own background. Since the look round the sidebar's opacity is raised until its text stays readable on a light desktop, and the whole window can be see-through instead (Appearance → Window). |

**Player bar → Artwork**: *Standard* (default) or *Edge to edge*: square at the bar's
height (87 pt), flush with the left edge, no outer rounding; the track info zone takes the
bar's left padding, so `bar_layout` and its 700–2400 pt tests are unchanged. Works with
every background (glow, gradient, pulse) and progress style. The mini player does **not**
follow it under "Same look in the mini player": its compact layout has no bar-height
cover slot (that switch is about the progress style and background).

**Settings JSON** (defaults):

```json
"app_look": { "style": "off", "follow_bar": false, "intensity": 0.7, "direction": "diagonal",
              "dim_when_paused": true, "tint_surfaces": false, "animate": false },
"effects": { "motion": "system", "page_transitions": true, "card_hover": true,
             "artwork_headers": true, "artwork_corners": "theme", "artwork_shadow": false,
             "card_size": "regular", "translucent_sidebar": false },
"player_bar": { …, "artwork_style": "standard" }
```

**Measured** (release, macOS arm64, `MUSIC_ON_TOP=1`, `caffeinate -u`, `MUSIC_TIMINGS=1`,
Despacito playing muted, Now Playing closed, home page; CPU from `ps -o cputime` deltas over
20 s windows; the machine was busy with other builds, so treat these as ranges):

| Setting | CPU | Renders / s | Notes |
|---|---|---|---|
| **Defaults** (look off, page transitions + hover on) | 2.8–2.9 % | 2 | main at `9d2429e`, same run conditions: 2.8–2.9 %, 2 / s — unchanged |
| Gradient wash, static | 2.8 % | 2 | |
| Glow, static | 2.7 % | 2 | |
| Tint, static | 2.9 % | 2 | |
| Gradient wash, **Animate on**, playing | 5.6 % | 13–15 | the drift; content and bar cached |
| … paused | 0.9 % | ≤ 1 | stops after the dim fade |
| Navigating every 2 s, page transitions on | 9.8 % | 14 (peaks 46) | main: 6.0–8.3 % (peaks 39–61); the difference is ~11 extra full frames per navigation |
| Hover changes twice a second, hover effects on | 2.0–5.1 % | 3–4 | main: 3.2–3.9 %, 3–4 / s: within the noise, one render per change |

Per frame (`@bench`, 150 draws, the same session; independent of display-link frames):
a full window frame on the home page costs 6.5 ms with the look off, 6.6 / 6.5 / 6.7 ms with
gradient / glow / tint (the backdrop adds ≈ 0.1 ms); **a backdrop frame** (`@bench-backdrop`,
what a fade or drift frame does) costs **1.1 ms p50** because the shell and bar are reused
from the cache. A page transition is ≈ 11 full frames ≈ 70 ms of CPU per navigation.
With Animations Reduced or Off nothing changes on a static screen (nothing animates there
by default); they matter with Now Playing, the bar's animated styles and transitions.
The rows for transitions / hover *off* and the Reduced / Off levels could not be sampled
live: the display stopped delivering frames during that run (CPU with the screen awake: [Performance round 3](#performance-round-3-memory-artwork-cpu)).

Memory: `footprint` stayed at 203 MB through every style (static and animated) in one
session; page navigation moved it by the loaded pages (210–267 MB), as on main.

### Look round: theme files, see-through window, music-reactive look, zoom, app icon

| ![Theme files in Customize theme (a file left out, a low-contrast warning)](docs/screenshots/themes-files.png) | ![Nord theme file, Home](docs/screenshots/themes-nord-home.png) |
|---|---|
| ![Catppuccin Mocha theme file, album page](docs/screenshots/themes-catppuccin-album.png) | ![Gruvbox Dark theme file, queue panel](docs/screenshots/themes-gruvbox-queue.png) |
| ![Dracula theme file, Appearance](docs/screenshots/themes-dracula-settings.png) | ![Window background and opacity (raised to 66 %)](docs/screenshots/look-window-settings.png) |
| ![Blurred window background, 60 % → 66 % (offscreen render over a sample wallpaper; the real blur is drawn by the system)](docs/screenshots/look-window-blur-home.png) | ![React to the music](docs/screenshots/look-react-settings.png) |
| ![Glow reacting to the music (demo clock: no audio, so at its resting 55 %)](docs/screenshots/look-react-glow.png) | ![Zoom 125 %](docs/screenshots/look-zoom-125.png) |
| ![App icon variants](docs/screenshots/look-app-icon.png) | |

After refryt (theme files, window translucency), Deviload (the music-reactive ambient look)
and Limusic (zoom, app icon); ported pieces in `crates/music-gpui/THIRD_PARTY.md`.

* **Theme files** (`settings/theme_files.rs`, `theme_library.rs`): `<config>/themes/*.toml`,
  listed under Customize theme → **Theme files** next to the presets, applied like a preset
  (`custom_theme` gets the file's options, its `[colors]` and `file: "<id>"`). TOML because
  it allows comments; the format (every key optional) is in the [user
  guide](docs/USER_GUIDE.md#themes-and-profiles) and the commented
  [`themes/example.toml`](crates/music-gpui/themes/example.toml). `[colors]` sets any of 69
  gpui-component tokens (`theme::TOKENS`), applied last in `themed_colors`, and the
  background a file sets is the one the accent's contrast is checked against. Loaded when
  the settings panel starts; the folder is watched with `notify` (FSEvents /
  inotify / ReadDirectoryChangesW, already in gpui-component's graph) and re-read 150 ms
  after the last event, so an editor's save (temp file + rename) is one reload; when the
  applied theme's file changes, it is applied again (a file that broke keeps the last good
  look). Files that don't parse are listed with the line and reason (TOML syntax, an
  unknown key, a value of the wrong kind, an unknown choice, a number out of range, an
  unknown colour name, an unreadable colour) and left out; files whose text is hard to
  read (foreground < 4.5:1 or muted < 3:1 on the background) get a warning. **Open themes
  folder**, **Export current theme as file** (writes `my-theme.toml`: the options, the
  file's own colours as values and every other token commented out with its colour on
  screen, and makes it the applied file). The folder is seeded once with the example and
  four starter themes (Nord, Catppuccin Mocha, Gruvbox Dark, Dracula; no warnings, tested);
  deleted ones stay deleted. Built-in presets clear a file's colours. The existing
  `.cratetune-theme.json` export / import carries the colours too.
* **Window background** (Appearance → Window; `effects.window_material`,
  `window_opacity`): Opaque (default), Blurred (GPUI's `Blurred`: macOS `NSVisualEffectView`
  blur, Windows acrylic, KDE's blur protocol on Wayland), See-through (`Transparent`), and
  Mica / Mica Alt (Windows 11 22H2+, `RtlGetVersion` build ≥ 22621, as GPUI requires);
  options the platform can't draw are hidden, and a note explains each platform. The root
  view paints the background at the opacity, the sidebar / top bar a light layer on top;
  the player bar, menus, dialogs and Now Playing stay opaque. gpui-component's `Root`
  painted an opaque background under the app (so the old macOS translucent sidebar showed
  nothing); it is transparent now and the app paints its own. **Readable**: the opacity
  (60–90 %) is raised until text keeps 4.5:1 and muted text 3:1 over a *white* desktop
  (a blur doesn't make a light desktop darker), with muted text moved towards the
  foreground as the window gets clearer (refryt's idea; `theme::readable_window_alpha`,
  `lifted_muted`, tested from 50 to 100 %). With the stock dark theme 70 % and above are
  used as chosen, 60 % becomes about 66 %; the settings say when it was raised. The same
  floor now applies to the translucent sidebar (45 % → about 74 % with the stock sidebar colour). The OS draws the blur:
  no app CPU, no frames. macOS "Reduce transparency" (Accessibility → Display, polled with
  "Reduce motion", `MUSIC_REDUCE_TRANSPARENCY=1|0` for tests) turns it and the
  translucent sidebar off, and the setting says why.
* **React to the music** (App-wide look, Gradient wash / Glow; `components/ambient.rs`):
  three bands from the player's spectrum tap (35 Hz–9 kHz) feed Deviload's envelope (bass
  onset over a 0.24 s baseline, attack 25 ms, release 260 ms); the energy scales the
  backdrop's opacity between 55 and 100 % of the look's own (so `readable_wash` still
  holds) and the glow's reach. **Frame cap**: one backdrop frame per 34 ms (≤ 30 fps), only
  while playing with ambient motion allowed, plus the release tail after a pause (< 1.5 s);
  nothing with Animations Reduced / Off, while Now Playing covers the window, or while the
  window is hidden (GPUI sends no frames). The shell and bar are cached while it runs, so a
  frame repaints only the backdrop (`@bench-backdrop`: ~1 ms). Off by default and in
  Minimal / Fast.
* **Zoom** (`zoom.rs`): ⌘= / ⌘+ / ⌘− / ⌘0 (Ctrl elsewhere; three new rows in the editable
  shortcuts, ⌘+ is an alias while zoom in has its default) and Ctrl / ⌘ + wheel step the
  existing text size (`appearance.font_scale`, GPUI's rem size) through 75–150 %; saved
  like the Appearance buttons; a replacing notification shows the level. The wheel goes
  through `smooth_scroll.rs`'s capture listener, now installed on every platform: Ctrl /
  ⌘ + wheel over a control that claims the wheel (volume, seek bars) stays that
  control's; nothing else in the app used Ctrl + wheel. A mouse notch is one step,
  trackpad pixels one step per 60 px.
* **App icon** (`app_icon.rs`, Appearance → Window): Midnight (the standard ク, default),
  Paper, Sunset, Mint, Mono (`packaging/icons/variants/*.png`, rendered by
  `scripts/make-icons.sh` from `app-icon.svg` with other colours), or **Choose an image…**
  (PNG / JPEG / WebP, fitted into a transparent 512 px square, kept as
  `<config>/app-icon.png`). macOS: `NSApplication setApplicationIconImage:` at runtime
  (the default restores the bundle's icon); Windows: `WM_SETICON` big + small on the main
  window; X11: GPUI's `WindowOptions::icon` at the next start; Wayland: the `.desktop`
  icon. Not in profiles (`PROFILE_EXCLUDE`).

**Settings JSON** (new parts, defaults shown):

```json
"appearance": { …, "font_scale": 1.0, "app_icon": "default" },
"custom_theme": { …, "colors": { "background": "#2E3440" }, "file": "nord" },
"app_look": { …, "react": false },
"effects": { …, "window_material": "off", "window_opacity": 0.8 }
```

`font_scale`: 0.75, 0.875, 1, 1.125, 1.25, 1.375, 1.5 (others snap); `app_icon`: default |
light | sunset | mint | mono | custom; `window_material`: off | blur | transparent | mica |
mica-alt (one the platform can't draw means off); `window_opacity` 0.5–1; `colors` and
`file` are written only when set. Scripts: `@theme-file=ID`, `@theme-files`,
`@theme-files-export`, `@theme-files-reload`, `@window-material=…`, `@window-opacity=0.7`,
`@zoom=in|out|reset|1.25`, `@app-icon=sunset|PATH`, `@app-look-opt=react:on`
(`appearance_script.rs`, `look_script.rs`); `@look-status` prints the window material,
the opacity used and the reactive frame count / energy.

Ideas from the same survey that were left out, with the reason: [BACKLOG
M6](docs/BACKLOG.md#4-missing-features-vs-archivetune) (several were built in the [light-look
round](#light-mode-and-layout-round)). Windows / Linux checks: BACKLOG U20.

**F4 (marquee titles)**: CrateTune has no marquee or auto-scrolling title anywhere (rows,
cards, the bar, the mini player and Now Playing truncate with an ellipsis; the only
auto-scroll is the synced lyrics, measured in the Now Playing round). Measured: a song
playing on Home with Now Playing closed renders the window and the bar once a second (the
time and progress: 14 renders each in 14 s), the same as main at `cd4c6ec`, and nothing
while paused. Closed (no marquee to fix).

**Measured** (release, macOS 26.6 on an Apple M4, display awake, `MUSIC_ON_TOP=1`; the
machine ran other agents' builds the whole time, load average ~90, so CPU is noisy).
`scripts/perf-macos.sh`, three interleaved runs each, branch at `f20940a` vs main at
`cd4c6ec`, default settings (best / median of three):

| | main | branch |
|---|---|---|
| Idle on Home, CPU | 0.8 / 8.9 % | 0.7 / 0.8 % |
| Playing (Equalizer bar), Home, CPU | 5.2 / 5.2 % | 4.9 / 8.5 % |
| Now Playing open while playing, CPU / fps | 2.4 / 2.5 %, 9 fps | 2.4 / 6.5 %, 9 fps |
| Full window draw, top of Home (p50) | 4.01–4.10 ms | 4.11–4.65 ms |

The medians' outliers (main 8.9 % idle, 28.7 % playing, 411 MB; branch 20.3 % with Now
Playing, 402 MB) came one per build in runs that overlapped other builds; the best runs and
the draw times match. Per option (`MUSIC_FIXTURES`, demo clock, a song "playing" on Home
for 14 s, then paused for 10 s; CPU from `ps` deltas; renders from `MUSIC_TIMINGS`;
backdrop frames from `@look-status`):

| Settings | CPU playing | CPU paused | Window renders / s playing | Backdrop frames / s |
|---|---|---|---|---|
| main, defaults | 1.1 % | 0.6 % | 1 | – |
| main, Glow | 1.2 % | 0.5 % | 1 | – |
| Defaults | 1.4 % | 0.4 % | 1 | 0 |
| Glow | 1.3 % | 0.7 % | 1 | 0 |
| Glow + React to the music | 4.8 % | 0.6 % | 21 | 20.5 (0 after the 1.4 s tail) |
| Gradient wash + React | 4.4 % | 0.5 % | 20 | 18.9 (0 after the tail) |
| React, Animations Reduced | 1.4 % | 0.5 % | 1 | 0 |
| Window background Blurred, 80 % | 1.2 % | 0.6 % | 1 | 0 |

With real audio (network, muted, "Daft Punk" search): Glow + React 4.8 %, Gradient + React
4.1 % while playing at 20–27 backdrop frames a second (the cap is 29.4; the machine's load
took the rest), energy 0.83–0.93 on the chorus, 0 frames from ~2 s after the pause. Runs
where the window stopped getting display frames (it was covered) analyzed nothing and drew
nothing for that time, as intended. The theme-folder watcher costs nothing between saves.

**Verified** (macOS): unit tests for theme-file parsing / validation / seeding / export round
trip, the token table, overrides and contrast, the readable opacity floor (50–100 %, white
and black desktops), reactive envelope / frame cap / stop conditions, zoom steps and wheel
deltas, the shortcut table with the ⌘+ alias, app icon variants and the custom-image
fitting, the new settings' defaults and lenient parsing; a scripted session (seeded folder,
`@theme-file=nord`, `@window-material=blur` at 60 % → used 75 % with Nord's lighter
background, `@zoom=in`, `@app-icon=sunset`, `@theme-files-export` → `my-theme.toml` applied,
the watcher's reloads); window captures (`screencapture -l`, not committed: they show the
desktop) of the blurred see-through window and of the translucent sidebar before / after
the readable floor; offscreen screenshots above. **Not verified**: Windows and Linux (U20:
materials on real desktops, the Windows window icon, the X11 icon, file watching there),
the Dock icon by eye (set through the same AppKit call as the existing unbundled Dock icon),
the macOS file picker for "Choose an image…" (the same path ran through `@app-icon=PATH`).

### Light mode and layout round

| ![Light mode, Home](docs/screenshots/lightlook-light-home.png) | ![Light mode, Now Playing (split, blurred artwork)](docs/screenshots/lightlook-light-np-split.png) |
|---|---|
| ![Immersive design, light](docs/screenshots/lightlook-light-np-immersive.png) | ![Editorial design, light](docs/screenshots/lightlook-light-np-editorial.png) |
| ![Card design, light](docs/screenshots/lightlook-light-np-card.png) | ![Turntable design, light](docs/screenshots/lightlook-light-np-turntable.png) |
| ![Centered design, light](docs/screenshots/lightlook-light-np-centered.png) | ![Minimal design, light](docs/screenshots/lightlook-light-np-minimal.png) |
| ![Appearance → Theme → Mode](docs/screenshots/lightlook-light-settings.png) | ![The top bar's theme switcher](docs/screenshots/lightlook-light-switcher.png) |
| ![Song list columns: Added and Plays](docs/screenshots/lightlook-light-columns.png) | ![Sidebar: icons only](docs/screenshots/lightlook-sidebar-rail.png) |
| ![Sidebar: expand on hover](docs/screenshots/lightlook-sidebar-hover.png) | ![Card outlines, window edge line, queue panel (light)](docs/screenshots/lightlook-light-outlines-queue.png) |
| ![The same, dark](docs/screenshots/lightlook-dark-outlines-queue.png) | |

BACKLOG M1 (a light theme) and the cheap half of M6 (ideas from refryt, Limusic, Zuno and
Deviload): everything here costs no continuous frames and no memory unless a file is added
(fonts). Offscreen `screenshot` build with `MUSIC_FIXTURES` and the demo clock (no audio,
so the lyrics service failed offline in the shots).

* **Light mode** (`theme.rs`, `settings/theme_prefs.rs::ColorMode`, Appearance → Theme →
  **Mode**: Dark default, Light, System). gpui-component's light theme is captured next to the
  dark one (`Stock { colors, light }`) and every override works on either: darkness runs the
  other way (Soft / Standard / Bright / Pure white; "Pure black" becomes `pure_white`), the
  contrast option darkens text and lines, a surface tint keeps tinted whites just below white
  so the hue shows, `ensure_contrast` *lowers* an accent's tone on a light background (hue and
  chroma kept) to the WCAG level, and the dynamic scheme takes tone 40 for the accent and 36
  for its companions. Whether the theme on screen is light is decided by the final background
  (`is_light_color`), stored in an atomic (`theme::is_light`) that views without `cx` read.
  `Theme::change(mode)` runs first and our tokens after it (one `Theme::update` with a mode
  change would reload gpui-component's file over them).
* **System** follows the main window's appearance (`window.appearance()` +
  `observe_window_appearance`: NSAppearance on macOS, `AppsUseLightTheme` / `WM_SETTINGCHANGE`
  on Windows, the XDG portal's `color-scheme` on Linux), re-applying the theme only when it
  flips. `MUSIC_SYSTEM_APPEARANCE=light|dark` and `@system-appearance=` stand in for the OS.
* **Views that drew white on dark on purpose** now take `theme::ink` (white / near-black),
  `paper` (its opposite, glyphs on ink buttons), `shade` (an artwork colour as a dark wash, or
  the matching pale one: `1 − 0.55 l`) and `veil` (the scrim: black / white): Now Playing (base
  `#F2F2F5`, a white veil 62 → 78 % over the blurred artwork, 10 → 30 % over the pale washes),
  all nine designs (Editorial's cream becomes a warm near-black, Immersive is black on white,
  the turntable's arm darker), the lyrics (no white glow in light mode), the lyric status
  tones, the visualizer strip, the mini player (artwork lightened instead of darkened), the
  bar's backgrounds (`ArtTones` L\* 88 / 82 / 72 instead of 32 / 24 / 58; the artwork glow at
  45 %), the app-wide look (`readable_wash` lightens under dark text), artwork-coloured page
  headers (tone 86), the schematic Now Playing / theme previews in Appearance, onboarding and
  Customize theme (in the mode on screen). **Theater mode stays dark** (it shows video):
  `theme::on_dark` renders it with the dark-mode colours, its ghost buttons white, its
  progress white. The lyrics card *image* keeps its own backgrounds (it has a Light one).
* **Readability**: the see-through window's opacity floor (`readable_window_alpha`) now checks
  a black desktop as well as a white one (a light theme's worst case); the translucent
  sidebar uses the same floor. Tests: light defaults override nothing, accents / dynamic
  colours reach 4.5 / 5.5 / 7:1 on white, darkness and contrast move the right way, `ink` keeps
  ≥ 4.5:1 (and 60 % ink ≥ 3:1) on every `shade` the designs use and under the veil over black,
  white and yellow artwork, light washes keep muted text at 4.5:1, the bar's light tones keep
  its text at 4.5:1.
* **Theme files** (`settings/theme_files.rs`): `[colors]` is for the file's `mode` (default
  dark; without `mode` a light background makes it the light set), `[colors.light]` /
  `[colors.dark]` the other; `custom_theme.colors_light` holds the light set. A file with one
  set uses it in both modes and the stock theme under it follows that set's background
  (`theme::token_set`), so files made before light mode look as they did. Both sets are
  checked for readable text (the warning names light mode). Export writes both. The four
  starters gained light sets (Nord Snow Storm, Catppuccin Latte, Gruvbox Light, Dracula's
  Alucard; no warnings, tested). `heading_font` is a new key.
* **Quick theme switcher** (`theme_switcher.rs`, after Deviload): a palette button in the top
  bar; its popover (built only while open) has Light / Dark / System and a swatch per preset
  and theme file previewed in the current mode.
* **One-run theme** (`theme_library.rs`): `MUSIC_THEME=nord:light` or `--theme nord` —
  a preset, base theme, theme file and / or mode. The settings panel shows it but saves the
  file's own look (`SavedLook`) until a theme is picked in the app.
* **Card outlines** and **a line along the window's edge** (Motion & effects): a 1 px border
  inside the tile's width, the root's `window_border`.
* **Fonts from files** (`font_files.rs`): `.ttf` / `.otf` / `.ttc` in `<config>/fonts`
  (≤ 32 files, ≤ 24 MiB each) go to `TextSystem::add_fonts` at launch; their family names come
  from the files (resvg's fontdb) since CoreText's family list doesn't include them.
  **Heading font** (Customize theme) for page titles, album / playlist headers and Now
  Playing's titles.
* **Matugen template** (`crates/music-gpui/themes/matugen/cratetune.toml`, after Limusic's
  wallpaper sync): dark and light sets from Material You roles; setup in the user guide; the
  themes-folder watcher applies each run. Tested by rendering it with the baseline palette.
* **KDE animation speed**: under Animations → System, `[KDE] AnimationDurationFactor` from
  `kdeglobals` (read once) scales every transition (0.25–2×); 0 counts as reduced motion.
* **Translucent sidebar on Windows and Linux** (`look_state::sidebar_material`): Mica on
  Windows 11, acrylic on Windows 10, the compositor's blur on Linux, through the existing
  see-through window code and readable floor.
* **Layout** group: sidebar *Full* (drag its edge, 176–360 px) / *Icons only* (68 px rail,
  tooltips) / *Expand on hover* (the full sidebar `deferred` over the page while hovered, one
  render per hover change); the queue panel drags too (280–560 px); a drag renders per mouse
  move and saves once on release. **Song list columns** (album, Added, Plays, duration; Added
  / Plays from `LibrarySong` in library lists). **Top-bar buttons** to hide. **Window
  buttons**: the macOS look (drawn circles, click handlers; occluding the Windows caption's
  drag area) or the Windows look (caption boxes with click handlers; macOS hides its traffic
  lights through `standardWindowButton:`) on any system, from the next launch.
* **Smooth wheel scrolling** already existed (`smooth_scroll.rs`: pixel deltas replayed over
  ~140 ms, so virtual lists scroll as with a trackpad); it is now a setting (System / On /
  Off; System = all but macOS) and steps again with Animations Reduced / Off.

**Settings JSON** (new parts, defaults shown):

```json
"appearance": { …, "mode": "dark", "window_controls": "system", "hidden_bar_buttons": [] },
"custom_theme": { …, "heading_font": "", "colors_light": { "background": "#ECEFF4" } },
"effects": { …, "card_outlines": false, "window_hairline": false, "smooth_wheel": "system",
             "sidebar": "full", "sidebar_width": 216, "queue_width": 340,
             "columns": { "album": true, "added": false, "plays": false, "duration": true } }
```

`mode`: dark | light | system; `window_controls`: system | mac | windows (not in profiles:
read at launch); `hidden_bar_buttons`: menu, back, forward, home, themes, account;
`heading_font`, `colors_light` (and `hidden_bar_buttons`) are written only when set. Scripts
(`look_script.rs`): `@ui-style=cratetune|material`, `@theme-mode=`, `@system-appearance=`, `@theme-switcher[=off]`,
`@sidebar=full|rail|hover`, `@sidebar-width=`, `@queue-width=`, `@sidebar-hover[=off]`,
`@columns=added:on`, `@bar-button=home:off`, `@window-controls=`, `@effects=outlines:on|hairline:on|wheel:on`,
`@custom-theme=heading:FAMILY`.

**Measured** (release, macOS 26.6 on an Apple M4, display awake, `scripts/perf-macos.sh`,
two interleaved runs each: main at `4f0972f`, the branch with Mode Dark and Light; the
machine ran other agents' builds throughout, so CPU is noisy):

| | main | branch, dark | branch, light |
|---|---|---|---|
| Idle on Home, CPU | 0.9 / 0.7 % | 0.7 / 0.7 % | 1.0 / 1.0 % |
| Idle on Home, footprint | 145 / 139 MB | 147 / 152 MB | 142 / 146 MB |
| Full window draw, top of Home (p50) | 2.53 / 2.31 ms | 2.53 / 2.46 ms | 2.46 / 2.28 ms |
| Full window draw, scrolled down (p50) | 2.99 / 3.09 ms | 3.63 / 3.06 ms | 3.08 / 3.09 ms |
| Scrolling Home (wheel glide) | 60 / 60 fps | 60 / 60 fps | 61 / 60 fps |
| Playing, Equalizer bar: CPU | 6.1 / 4.9 % | 5.0 / 5.9 % | 5.9 / 6.5 % |
| Now Playing open while playing | 9 fps, 1.6 / 2.1 % | 9 fps, 2.5 / 2.9 % | 9 / 8 fps, 3.0 / 3.0 % |

Light mode draws the same frames at the same cost (its colours are computed once per
theme change; `ink` / `shade` are an atomic load). The Now Playing row's spread (1.6–3.0 %
at the same 9 fps) is within this machine's noise for that session (the README's earlier
rounds measured 2.4–6.5 % for it). **Smooth wheel** (`MUSIC_TIMINGS`, offline fixtures, 20
notches in 2 s on Home): 61 + 57 window renders while gliding, then 0 per second when idle;
with Animations Reduced the same notches made 27 + 12 renders (steps, no glide). Hover
sidebar, the switcher and drags render once per change; nothing new runs between changes.

**Verified** (macOS): the unit tests above plus theme-file sets / `mode` / sub-table errors /
export round trip, the Matugen template, KDE's file parsing, panel width clamping, the
layout settings' defaults and lenient parsing, the search index (every new row registered,
every key in all 18 languages); the screenshots above (light Home, all designs in light,
settings, switcher, columns with liked songs and seeded plays, rail and hover sidebar,
outlines in both modes); a one-run `MUSIC_THEME=nord:light` session left `settings.json`
dark. **Not verified**: BACKLOG U23 (Windows / Linux, a live OS switch with a real window,
the window-button styles elsewhere, KDE, Matugen, fonts through DirectWrite / fontconfig).
Left out, with the reasons and numbers: [BACKLOG M6](docs/BACKLOG.md#4-missing-features-vs-archivetune).

### Sidebar and translucency round

| ![Sidebar with playlists (signed-in fixture account)](docs/screenshots/sidebar-playlists-full.png) | ![The icon rail: covers with tooltips](docs/screenshots/sidebar-playlists-rail.png) |
|---|---|
| ![Expand on hover with the playlists](docs/screenshots/sidebar-playlists-hover.png) | ![A playlist's right-click menu](docs/screenshots/sidebar-playlists-menu.png) |
| ![Appearance → Layout: Sidebar items and Sidebar playlists](docs/screenshots/sidebar-items-editor.png) | ![A customized sidebar: fewer entries, pins, A–Z](docs/screenshots/sidebar-custom.png) |
| ![Appearance → Window: presets, surfaces, tint](docs/screenshots/glass-settings.png) | ![Glass preset (offscreen render over a made-up, pre-blurred wallpaper; the real blur is drawn by the system)](docs/screenshots/glass-preset-glass.png) |
| ![Frosted preset over a made-up wallpaper (offscreen render)](docs/screenshots/glass-preset-frosted.png) | ![Frosted, light mode, over a made-up wallpaper (offscreen render)](docs/screenshots/glass-preset-frosted-light.png) |
| ![Sidebar playlists options](docs/screenshots/sidebar-playlists-options.png) | |

The user asked for "navbar options, and maybe playlists from the YouTube account on there,
like refryt and YouTube Music do it", and "more blur options like refryt". Surveyed refryt
(`crates/refryt/src/ui/sidebar.rs`, `blur.rs`, `theme.rs`, `settings.rs`), Zuno
(`src/ui/components/Sidebar.tsx`, `sidebarLibrary.ts`) and YouTube Music's web sidebar;
ported ideas in `crates/music-gpui/THIRD_PARTY.md`.

| | YouTube Music (web) | refryt | Zuno | CrateTune now |
|---|---|---|---|---|
| Nav entries | fixed (Home, Explore, Library) | fixed (Home, Explore, Library) | fixed | any of 13 entries + the Library heading, shown / hidden and reordered (arrows or drag); Reset |
| Playlists under the nav | library playlists, *Liked music* first, "New playlist" | library playlists with covers, "+", drag to reorder, right-click menu | library rail: filter, Recent / Name / Custom, drag in Custom | Liked, YouTube playlists (signed in), local ones; pins; Recent / A–Z / Custom (drag); 5 / 10 / 20 / all before *Show all*; covers or initials; right-click play / shuffle / next / queue / pin; "+" |
| Collapsed sidebar | icons only, no playlists | covers only, tooltips | covers only | covers only with tooltips, same row heights as the full sidebar (no jump at the end of the slide) |
| Transparency | – | one slider (window and cards solved to two composite levels), faint text lifted | – | window opacity 60–90 % (as before) + per surface: sidebar, top bar, player bar, queue (Auto / Solid / 90–50 %) |
| Blur | – | on / off: macOS `CGSSetWindowBackgroundBlurRadius` (radius 30), Windows 11 acrylic, KDE / ext-background-effect | – | Blurred (system), on macOS Light / Medium / Strong radii (8 / 24 / 60) through the same call; macOS **Vibrant** materials; Windows 11 **Acrylic**; Mica / Mica Alt; KDE blur |
| Tint, presets | – | – | – | tint (accent, frost, smoke, ice, rose, amber; 8–35 %); Subtle / Glass / Frosted |
| Readability | – | faint text lifted | – | every surface's opacity raised until text keeps 4.5:1 (muted 3:1) over a white and a black desktop, tint included, light and dark; the settings list what was raised |

* **Sidebar items** (`settings/sidebar_prefs.rs`, `sidebar_ui.rs`; `sidebar.order` /
  `sidebar.hidden` in `settings.json`): `NavItem` has a stable key now; the stored order
  keeps known keys, adds an entry a newer version brings at its default place and drops
  unknown ones, so an older file gets today's sidebar. A heading with nothing under it
  isn't drawn. The editor is a check box per entry with up / down buttons; rows can also be
  dragged onto each other (GPUI's `on_drag` / `on_drop`, as the queue panel's).
* **Playlists in the sidebar** (`components/sidebar_playlists.rs`): read from the library
  database (`Library::playlists`, newest change first) on a worker thread once per library
  revision (a sync, an edit, a recorded play) and kept as shared rows; a render filters
  (YouTube mirrors only while signed in), sorts (`sidebar_prefs::arrange`: pins first,
  then Recent with Liked first, A–Z numeric and accent-folded, or the custom order with new
  playlists after it) and builds only the shown rows: the limit, or after *Show all* at
  most 100, then one row to Library → Playlists. Covers come from the artwork cache at 28 pt
  (inside the memory budget), else a tile with the initial. Rows have one fixed height in
  the full sidebar, the rail and the hover panel; the cover's centre is where the nav icons
  sit, so the slide moves nothing up or down. Right-click (here and on Library's playlist
  cards): Open, Play, Shuffle, Play next, Add to queue (`play_library_playlist`: the
  library's entries, or the YouTube playlist online if a mirror has none yet), Pin / Unpin.
  Dragging a row onto another switches to the custom order. A sync now stores the
  account's playlists last to first, so *Recent* matches YouTube Music's own order.
* **The rail's header** shows the expand button in the logo's place on hover; it used to
  take a row of its own, which (with rail rows 4 pt shorter than full ones) made the
  entries jump at the end of every slide. Rows without a title now keep the title's line
  height.
* **Translucency** (`settings/glass_prefs.rs`, `glass_ui.rs`, `glass.rs`;
  `effects.glass`): over a window material the root paints nothing; the content gets its
  own layer (following the sidebar's sliding edge), and the sidebar, top bar, player bar and
  queue panel paint their own colour at their own opacity straight over the desktop
  (before, they were layers over the window's own colour, so none could be clearer than
  the content). *Auto* keeps the earlier look exactly (a 35 % layer over the window: 87 %
  at 80 %; the player bar solid; the translucent sidebar's 45 % floor). Each surface goes
  through `theme::readable_window_alpha` with its own colours and the tint mixed in.
  **macOS**: *Blurred* with a strength sets GPUI's background to transparent and asks the
  window server for the radius (`CGSSetWindowBackgroundBlurRadius`, private but stable;
  refryt, iTerm2, Alacritty use it); *Vibrant* adds an `NSVisualEffectView` with the
  material and the app's light / dark appearance below GPUI's view (GPUI's own blur view
  strips the material's tint and saturation, so its materials would all look alike).
  **Windows 11**: *Acrylic* sets `DWMSBT_TRANSIENTWINDOW` right after GPUI's Mica. Each is
  applied once per change. **Presets**: Subtle (blurred, 90 %, Auto surfaces), Glass
  (80 %, sidebar / top bar 60 %, bar 80 %, queue 70 %, accent tint 8 %, medium blur), Frosted
  (70 % everywhere, frost tint 15 %, strong blur).
* **Signed-in offline fixtures** (`music-core/src/fixtures.rs`): `account/account_menu`,
  `accounts_list`, the library tabs, `VLLM` and history are answered from
  `tests/fixtures/innertube/authed/` (plus a new `library_playlists.json` with 13
  playlists), library continuations end the list, so `@cookie=SAPISID=fixture` signs in and
  syncs offline: the screenshots above are the real sign-in and sync paths.

**Settings JSON** (new parts, defaults shown):

```json
"sidebar": {
  "order": ["home", "explore", "charts", "moods", "new_releases", "recognize", "library_group",
            "library", "history", "stats", "downloads", "local_files", "import", "together"],
  "hidden": [],
  "playlists": { "show": true, "youtube": true, "local": true, "liked": true, "sort": "recent",
                 "limit": 10, "artwork": true, "pinned": [], "custom": [] }
},
"effects": { …, "window_material": "off", "glass": { "sidebar": null, "top_bar": null,
  "player_bar": null, "queue": null, "tint": "off", "tint_strength": 0.15,
  "blur": "system", "vibrancy": "sidebar" } }
```

`window_material` also takes `vibrant` (macOS) and `acrylic` (Windows 11 22H2+); a surface
opacity is `null` (Auto) or 0.3–1; `sort`: recent | name | custom; `limit`: 5 | 10 | 20 | 0
(all); `pinned` / `custom` hold library playlist ids or `liked`. `sidebar` is in settings
exports, not in profiles; `effects.glass` is in profiles and theme files like the rest of
`effects`. Scripts: `@sidebar-items=charts:off|explore:up|reset`,
`@sidebar-playlists=show:on|youtube:off|sort:name|limit:5|artwork:off|pin:NAME|unpin:NAME|expand:on`,
`@glass-preset=frosted`, `@surface-opacity=sidebar:0.6|auto`, `@glass-tint=ice:0.25`,
`@glass-blur=strong`, `@glass-vibrancy=hud`.

**Measured** (release, macOS 26.6.2 on an Apple M4, display kept awake; other agents'
builds kept the load average at 45–95, so CPU is noisy). Branch vs main at `f58b532`, offline
fixtures, two interleaved runs each (CPU from `ps` deltas, renders from `MUSIC_TIMINGS`); the
branch signed in to the fixture account with all 16 sidebar rows (`limit:0`):

| | main | branch |
|---|---|---|
| Idle on Home, CPU / renders in 10 s | 0.9 / 1.4 %, 0–1 | 0.9 / 0.9 %, 0 |
| 20 wheel notches over the sidebar, CPU (glide) | 20.8 / 22.5 % | 22.9 / 23.0 % |
| Idle after, renders | 0–2 | 0–1 |
| Blurred background idle (main) / Glass preset idle (branch), CPU | 0.9 / 0.7 % | 1.1 / 0.9 % |
| Frosted preset idle, CPU / renders | – | 0.5 / 1.0 %, 0 |
| Vibrant (HUD) idle, CPU / renders | – | 0.4 / 0.8 %, 0 |
| Memory (footprint) | 112–177 MB | 109–167 MB |

Nothing redraws at rest with any preset: a preset change is 3–6 renders, then none; the
materials are drawn by the window server. Full window draw (`@bench=150`, three interleaved
runs, signed out): top of Home p50 3.3–4.3 ms (main 4.1–4.4), scrolled down 5.9–6.0 ms (main
5.9–6.9). Signed in, the playlists section with 16 rows and covers costs ~0.2–0.3 ms per full
draw (p50 4.4 vs 4.1–4.2 ms with the section off), which only happens when something
changes. `scripts/perf-macos.sh` (network, a song played muted): idle 0.9 % (main 2.1 %),
playing 6.5 % (6.8 %), Now Playing 9 fps at 2.6 % (11.4 %), wheel scrolling 61 fps (60);
its draw p50s (branch 4.80 / 6.16 ms, main 4.43 / 4.73 ms) came from runs during other
builds, and the interleaved offline runs above didn't repeat the gap.

**Verified** (macOS): unit tests (sidebar order / hide / reset and lenient parsing, the
playlist sort with pins, Liked and the custom order, row routes, the glass resolution's
Auto values, readability of every surface for every tint at 30–100 % in light and dark,
presets, platform materials, the signed-in fixtures); the screenshots above (real sign-in
and sync through the fixtures; rail, hover, right-click menu, settings); the window server's
blur call returned success; `scripts/smoke-pages.sh` (33 pages); scripted runs of every new
script action. **Not verified**: [BACKLOG U25](docs/BACKLOG.md#2-unverified--needs-real-world-testing)
(Windows' acrylic, Linux, a real account, the blur strengths and vibrancy by eye on a real
desktop, which was not captured).

Not built, with the reasons and numbers: [BACKLOG M12](docs/BACKLOG.md#4-missing-features-vs-archivetune)
(a blur radius on Windows / Linux, translucent menus and Now Playing, blurred artwork behind
pages, scroll fades, a sidebar filter). Not verified: [BACKLOG U25](docs/BACKLOG.md#2-unverified--needs-real-world-testing).

### Self-update

| ![Update available](docs/screenshots/update-available.png) | ![Downloading](docs/screenshots/update-downloading.png) |
|---|---|
| ![Ready: restart to finish](docs/screenshots/update-ready.png) | ![Bad checksum refused](docs/screenshots/update-failed.png) |
| ![Up to date](docs/screenshots/update-up-to-date.png) | ![Built from source: link only](docs/screenshots/update-manual-only.png) |

The app updates itself from the GitHub releases of `UPDATE_REPO`. User-facing behaviour is
in [docs/USER_GUIDE.md → Updates](docs/USER_GUIDE.md#updates); cutting a release is in
[docs/RELEASING.md](docs/RELEASING.md).

* **Core** (`music_core::updater`, blocking):
  * `Updater::check` lists the releases (`/releases?per_page=30`; `releases/latest`
    skips pre-releases) and picks the newest one above the running version. Versions
    compare by SemVer (`version.rs`). Drafts are never offered. Pre-releases (marked on
    GitHub, or `-beta`-style tags) are offered only with "Include pre-releases", whose
    default is on for pre-release and `0.x` builds.
  * `Updater::download` fetches the asset for the install kind (`kind.rs`), with
    progress and cancel, into `<cache>/updates/<ver>/`. It goes through the app's proxy /
    DNS settings, follows redirects by hand, and allows only
    `https://github.com/<repo>/releases/download/…` plus GitHub's download hosts.
  * The download is then hashed and compared with `SHA256SUMS.txt` (`sums.rs`: GNU and BSD
    formats). If the sums file is missing, doesn't list the asset or has a different
    hash, the file is deleted and the download fails.
  * `Updater::install` hashes the staged file once more and installs it per kind
    (`install.rs`, below). Everything is logged to `<cache>/updates/update.log`.
* **Per platform:**
  * **macOS:** `ditto -x -k` next to the bundle, then `codesign --verify --strict`, the
    same `CFBundleIdentifier` and the promised `CFBundleShortVersionString`. The old
    bundle is renamed aside and the new one renamed in (rolled back if that fails), then
    the old one is deleted. A detached `sh` waits for the pid and runs `open -n [--env
    MUSIC_*=…] <bundle>`.
  * **Link only on macOS** for `cargo run` (no bundle), App Translocation, or a folder
    that isn't writable (probed before downloading). The app never asks for admin rights
    and never adds a quarantine attribute.
  * **Windows installer** (`unins000.exe` next to the exe): the new setup runs detached
    with `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /NOCANCEL /LOG=… /RELAUNCH=1`,
    and the app quits. `installer.iss` sets `CloseApplications=yes` and
    `RestartApplications=no`, and has a `[Run]` entry checked by `WizardSilent` +
    `{param:RELAUNCH}`.
  * **Windows portable:** the zip is unpacked in the cache (zip-slip checked) and its exe
    is started as `--apply-update <staging> <target> <pid> <log> <1|0>` (`apply.rs`,
    handled first thing in `main`). It waits until the old exe can be opened for writing,
    then replaces the files all-or-nothing: copies go next to the targets first, then each
    target is renamed to `.update-old` and the copy renamed in, undone in reverse on any
    failure. Then it starts the app.
  * **AppImage** (`$APPIMAGE`): copied next to the old one, re-hashed, `chmod 755`, then
    renamed over it.
  * **Tarball** (`<prefix>/bin/cratetune` + `share/applications/cratetune.desktop`):
    `tar -xzf`, then `bin/` + `share/` are replaced all-or-nothing as on Windows. A
    read-only or `/usr` prefix gets the link only.
  * **Package managers** (`ManualReason::PackageManager`): `CRATETUNE_PACKAGED=<name>`
    (`<APP_ID>_PACKAGED`), the Flatpak / Snap sandbox (`FLATPAK_ID`, `SNAP`), a one-word
    `packaged` marker (`<prefix>/share/<id>/packaged`, next to the Windows exe, or in the
    bundle's `Contents/Resources`), or the path (`/opt/homebrew/Caskroom/<id>` or
    `/usr/local/Caskroom/<id>` for a bundle; `…\scoop\apps\<id>\…`). Such a copy never
    checks (no request to GitHub); About shows "Updates come from <manager>" and the
    "Check for Updates…" menu items are hidden (`update_check::checks_enabled`).
* **UI** (`update_check.rs`, `settings/about.rs`):
  * The status line has a step button: Update to X.Y.Z → progress + Cancel → Restart to
    finish (or Try again / Download manually). The button sits next to **Check now**,
    which is the primary button when there's nothing else to do.
  * Three switches in `settings.json` → `updates`: `auto_check` (true),
    `auto_install` (false: when on, the app downloads in the background, asks to restart
    and installs on quit), and `include_prereleases` (null = automatic).
  * Notifications carry the same actions. The menu item **Check for Updates…**
    (`CheckForUpdates`, shortcut id `check_for_updates`, unbound) opens About and checks.
* **macOS keychain / TCC:**
  * Secrets are legacy login-keychain items (keyring's `apple-native` store, one item per
    secret, service `cratetune`).
  * Ad-hoc signing gives every build a new code identity, so after an update macOS asks
    once per stored item. The app reads only the items whose account is set up. The
    microphone permission may be asked again.
  * Not done as a "mitigation": an explicit designated requirement (`codesign -s - -r
    'designated => identifier "io.github.moiz-smhcoders.cratetune"'`). It would keep the microphone grant
    across versions, but any binary calling itself `io.github.moiz-smhcoders.cratetune` would inherit it.
    It would likely not stop the keychain prompts either, because legacy keychain items
    also check the signer's partition (the cdhash for code without a Team ID).
  * The real fix is Developer ID signing (`MACOS_SIGN_IDENTITY`).

**Verified (macOS arm64, release build):**

* Unit tests (`cargo test -p music-core updater`, 35): SemVer order (the spec's chain),
  the pre-release policy, release / asset parsing and selection, sums parsing
  (GNU / `*binary` / BSD, conflicts), the URL allowlist, and install-kind detection with
  fake paths for every platform.
* The all-or-nothing file replacement on temp dirs: success, failed copy, failed swap
  with rollback, unsafe paths, and the helper mode end to end.
* The AppImage swap, zip extraction (zip-slip refused), the macOS bundle swap +
  rollback, and check → download → verify → install against a local fake API: bad hash,
  missing sums, unlisted asset, a tampered file after verification, unwritable folders,
  cancel and foreign URLs.
* **End to end in the app**, against a Python stand-in for the API serving a copy of the
  bundle with `Info.plist` set to 0.2.0 and re-signed ad hoc, installed in a temp folder:
  * a wrong `SHA256SUMS.txt` → "doesn't match", the download deleted;
  * `MUSIC_UPDATE_FAIL=swap` / `verify` → the old bundle byte-identical (tree hash),
    signature valid, no leftovers;
  * a bundle with a broken signature but a matching hash → refused by `codesign`;
  * success → bundle 0.2.0 with the marker file and a valid signature. The old process
    exited about 1 s after "installing"; a new one started under launchd with the
    `MUSIC_*` env passed on and no `MUSIC_SCRIPT`;
  * a read-only folder → link only; install on quit → swapped, no restart;
  * auto-check off → no check, but the menu item / `@update-menu` checks; the
    unbundled binary → link only; the menu item is present in the AppKit menu, and a
    bound shortcut fires it.
* The updater's sources pass `clippy -D warnings` for `x86_64-pc-windows-gnu` and
  `x86_64-unknown-linux-gnu` in a scratch crate with the HTTP layer stubbed: the whole
  app can't be cross-compiled here because of C dependencies.

**Not verified:**

* Windows and Linux installs on real systems (the Inno flags and the `[Run]` relaunch,
  the helper waiting for a locked exe, AppImage / tarball relaunch).
* `/Applications` with App Management (macOS 13+) and the actual keychain / microphone
  prompts after an update: the test must not touch the real keychain or TCC.
* Downloads from real GitHub (redirect to `release-assets.githubusercontent.com`): no
  release with `SHA256SUMS.txt` from the workflow exists yet.

### Release round: recognition, onboarding, packaging

| ![Recognition result](docs/screenshots/release-recognition-result.png) | ![From the history](docs/screenshots/release-recognition-history.png) |
|---|---|
| ![Listening page](docs/screenshots/release-recognition-idle.png) | ![Identifying](docs/screenshots/release-recognition-identifying.png) |
| ![Onboarding: welcome](docs/screenshots/release-onboarding-welcome.png) | ![Onboarding: language & region](docs/screenshots/release-onboarding-content.png) |
| ![Onboarding: theme](docs/screenshots/release-onboarding-theme.png) | ![Onboarding: account](docs/screenshots/release-onboarding-account.png) |
| ![Onboarding: music folders](docs/screenshots/release-onboarding-local-files.png) | ![Onboarding: privacy & previews](docs/screenshots/release-onboarding-privacy.png) |
| ![About with update check](docs/screenshots/release-about-update.png) | ![App icon](docs/screenshots/release-app-icon.png) |

* **Recognition** (sidebar "Recognize", ⇧⌘R, View → Recognize Song): big listen button
  (stop while busy), level ring + progress while recording 10 s, "Identifying…", then the
  result (art, title, artist, album · year · genre · label, Play / Add to queue / Radio /
  Search, Shazam / Apple Music / Spotify / YouTube links — Android deep links converted to
  web URLs) and the top five YouTube Music matches as track rows; history below (click
  to show again, × to remove, Clear with confirmation). Permission: AVFoundation status /
  prompt before recording on macOS; denied, restricted or pure-silence input shows "Open
  privacy settings". The session survives leaving the page (global entity).
* **Onboarding**: 6 steps over a scrim (Esc / "Skip setup" closes it for good, `onboarded`
  in settings.json; files from older versions count as onboarded). Reopen: Settings →
  About → "Show welcome guide".
* **Update check**: only with `UPDATE_REPO` (or `MUSIC_UPDATE_REPO`); once per launch +
  "Check now"; a newer tag shows a notification and a "Download…" link to the release
  page. (Superseded by [Self-update](#self-update).)

**Verified:** signature generation is bit-identical to a Java transliteration of
ArchiveTune's Kotlin generator on a synthetic fixture (golden file, unit test), plus
encode/decode round trip, request building and response parsing against a fixture.
**Live** (`examples/recognize.rs`, decoding YouTube streams, nothing played): "Get Lucky"
and "Take On Me" were recognized correctly by the live endpoint. In the app (screenshot
build, demo clock): `@recognize-file` with 12 s WAV clips → result, YouTube Music matches,
history of two entries, `@recognize-history=1`; clicking Play on the result played the
match. Onboarding all six steps + finish (`onboarded: true` written). Update check against
`zed-industries/zed` → "Version 1.25.3 is available". **Bundle:** `scripts/bundle-macos.sh`
→ `CrateTune.app` (34 MB, ad-hoc signed, `codesign --verify --strict` passes, Info.plist
linted) + 15 MB DMG; launched with `open --env …` (temp config, `MUSIC_VOLUME=0.0`):
menu-bar item created, media controls started without error, search → play (real device,
muted) → next → pause/resume → mini player on/off → Recognition page → quit.

**Not verified:** a real microphone recording and the macOS permission prompt (not
triggered on purpose — the screen was locked; the capture code path is the example's
`--mic`, untested), the Windows resource embedding and installer, the Linux tarball /
AppImage and `.desktop` integration, the CI workflows (YAML parsed only), notarization,
clicking the menu-bar item / media keys from the bundle (no input injection possible).

### Queue round: queue parts and tabs, multi-select, devices, logs, suggestions

Ideas from **Zuno** (Apache-2.0) and **Limusic** (GPL-3.0); what was ported is listed in
[`crates/music-core/THIRD_PARTY.md`](crates/music-core/THIRD_PARTY.md#zuno-and-limusic-featqueue-ux).

| ![Queue parts](docs/screenshots/queue-sections.png) | ![Now Playing: with queue](docs/screenshots/queue-sections-np.png) |
|---|---|
| ![Queue tabs](docs/screenshots/queue-tabs.png) | ![Selection bar](docs/screenshots/selection-bar.png) |
| ![Logs](docs/screenshots/settings-logs.png) | ![Suggestions: host](docs/screenshots/together-suggestions-host.png) |
| ![Suggestions: guest](docs/screenshots/together-suggestions-guest.png) | |

* **Your queue and the context** (`queue.rs`). Every queue item has a `Source`: `User`
  ("Play next", "Add to queue", a Together guest's approved song) or `Context` (the list a
  click started, an album / playlist / artist from a card, a radio, autoplay). Invariant:
  after the current track the user items come first. "Add to queue" inserts at the end of
  the user part; `play_context` (every list click, `play_list`) keeps pending user items
  and puts them after the new current track, while `replace` (Music Together's mirror of
  the host) drops them; a forward `jump` into the context moves the skipped user items
  behind the target; a user item that was played turns into context (history), so going
  back can't split the parts; a moved item takes the part of the place it was dropped in;
  shuffle shuffles only the context; `clear_part` empties one part. The context carries a
  name (`QueueContext`: the page title, the album / playlist / artist name for card
  actions, "<song> radio" for radio and autoplay). The queue panel shows *Next in queue* /
  *Next from …* with a **Clear** each; Now Playing's *With queue* design shows the same
  headings once you queued something. Saved queues gain `user_queued`, `context_name`,
  `context_radio` (`SavedQueue`, all `serde(default)` and skipped when empty: old saves
  load as all-context, old builds ignore the fields).
* **Queue tabs** (`queue_tabs.rs`, UI in `components/queue_panel.rs`). Zuno's tabs each
  own a player *and* a page stack; here only the queue is per tab, because one engine
  plays, and a second router / page cache per tab would cost memory and touch every page
  for little gain (BACKLOG M10). One tab is *playing* (its queue is the live `Queue`, saved
  as before); the others hold a `SavedQueue` (songs, index, position, shuffle order,
  repeat, parts). Clicking a tab previews it (where it was left, its two parts, read-only);
  **Continue this queue** stores the live queue with its position in its tab, loads the
  other and plays its track from the saved position (`play_at`: play + seek, from the
  start when barely begun or nearly over); the radio's refill state is dropped. **+** adds
  an empty tab and switches to it; right click renames / removes (not the playing tab, never
  the last). Up to 8 tabs, stored under `gpui.queue_tabs` in the library database; a
  library without it has one "Main" tab. Not while a Together guest (the host owns the
  queue).
* **Multi-select** (`selection.rs`, `components/selection_bar.rs`). One app-wide selection
  in a thread-local, for one list at a time, keyed by the rows' id prefix
  (`TrackRow::new`'s first argument) and matched by index *and* video id (pages that rebuild
  their `Rc<Vec<Track>>` each frame keep it; a list whose songs changed doesn't show a stale
  one). `TrackRow`'s click reads the modifiers: ⌘ (macOS) / Ctrl toggles, Shift selects from
  the anchor (the last row touched in that list), a plain click clears and plays as before.
  ⌘A (`select_all_rows`, Navigation group, bound in the `MusicApp` context so text fields
  keep their own ⌘A) selects the list with a selection, else the list last hovered; Esc
  clears first; navigating clears. The bar floats above the player bar (root view, outside
  the cached shell); `BatchAction::offered` picks the actions (download / dislike only with
  YouTube songs, Remove where the page registered one: library songs, liked songs,
  downloads, local playlists — `SongList::register_remove`). The library lists' **Select**
  button now only shows checkboxes bound to the same selection.
* **Output devices** (`music_core::tidy_output_devices`, `output.rs`): ALSA noise types
  dropped, one entry per card by rank (sysdefault > hdmi > dmix > front > plughw > hw;
  Zuno drops `hw` / `plughw` outright, which hides cards that only have raw entries),
  friendly names for bare PCMs, de-duplicated ids, numbered identical names, the default
  first; *Show all devices* (`audio.show_all_devices`) lists everything, the picked device
  is always kept, and a note says how many are hidden.
* **Logs** (`logs.rs`, Settings → About → Logs). `logs::install` (early in `main`) puts a
  pipe behind fd 2 (`dup2` on Unix, `SetStdHandle` on Windows: Rust's stderr looks the
  handle up on each write) and installs a `log` logger (music-core's `log::info!` lines,
  which went nowhere before, and other crates' warnings). A thread reads the pipe, redacts
  each line, passes it on to the real stderr, keeps it in a 2000-line ring and appends it to
  `logs/app.log` (cache folder, or `MUSIC_CONFIG_DIR/logs`; rotated at 1 MB to `app.log.1`;
  *Write a log file*, on by default). Levels are guessed from the text (`classify`). The
  viewer redraws from the 250 ms poll only while Settings → About is shown and the ring
  changed. **Redaction** (`logs::redact`, unit-tested): values of secret keys (`key`,
  `token`, `*_token`, `*_key`, `secret`, `password`, `sessionKey`, `visitorData`, `pot`,
  `sig`, `lsig`, cookie names ending in `SID` / `PSID` / `APISID`, `sk`, `relay_secret`, …,
  as `k=v`, `k: v` or JSON), whole `Cookie:` / `Authorization:` values, `Bearer …` and
  `SAPISIDHASH …` credentials, `AIza…` and `sk-…` keys anywhere, and a stream URL's `ip=`.
  The audit of the existing log calls found none printing a cookie, token or key directly;
  the risk is error strings that quote request URLs (API key, PoToken, signatures), which
  the redaction covers.
* **Music Together: suggestions need approval** (after Limusic's suggestion flow).
  `RoomSettings::require_approval_for_suggestions` (sent only when on). With it on,
  `add_track_request` goes into the server's waiting list (`TogetherServer::suggestions`,
  `ServerEvent::SuggestionPending`, at most 20 per guest) and the guest gets a new
  `suggestion_status` message (`PENDING`, then `APPROVED` / `REJECTED` from
  `decide_suggestion`); with it off, songs are added at once and the guest hears
  `APPROVED`. No protocol version bump: a peer that doesn't know the type can't decode it
  and skips it (ours and ArchiveTune's), and a guest that never hears a status keeps showing
  *Sent*. The host page shows **Suggestions waiting** with Approve / Reject (approved songs
  are queued as the guest asked: play next or add to queue); the guest page lists **Your
  suggestions** with their state.
* **Scripts** (`script.rs`, `integrations/script.rs`): `@cmd-click=X;Y`, `@shift-click=X;Y`,
  `@select-all`, `@select-clear`, `@select-status`, `@batch=play|next|queue|playlist|like|dislike|download`,
  `@queue-clear-mine`, `@queue-clear-context`, `@queue-tab=N`, `@queue-tab-new`,
  `@queue-tab-continue=N`, `@queue-tab-rename=N:NAME`, `@queue-tab-remove=N`,
  `@queue-status`, `@log-sample`, `@log-status`, `@together-allow=suggestions:on|off`,
  `@together-approve-suggestion[=N]`, `@together-reject-suggestion[=N]`,
  `@together-suggestions`. Entity routes take a display name: `album:ID|Name`.

**Verified** (macOS, release `screenshot` build, `MUSIC_FIXTURES` offline data, demo clock,
temporary `MUSIC_CONFIG_DIR`, `MUSIC_SECRET_STORE=file`, `MUSIC_VOLUME=0.0`): ⌘-click,
Shift-click, ⌘A, Esc, a plain click playing, the bar's *Add to queue*; queue parts after
*Play next* / *Add to queue* on a playing album; a new tab, its preview and *Continue* back
to the first tab's position; the Logs section with a redacted cookie / API key line; a host
and a guest on localhost with approval on (two suggestions pending, one approved: the guest
shows *Added* / *Waiting for the host*). **CPU** (`scripts/perf-macos.sh`, two interleaved
runs each against the 0.2.6 build): idle on Home 1.1 % of a core (0.2.6: 0.8–1.5 %), playing
5.8–6.9 % (0.2.6: 5.3 % and an outlier of 29.6 % while other builds ran), Now Playing open
1.9 % (2.8 %); draw times within run-to-run noise. Not verified: see BACKLOG U18.

### Page tabs (browser-style tabs for browsing)

Idea from **Zuno** (Apache-2.0; listed in
[`crates/music-core/THIRD_PARTY.md`](crates/music-core/THIRD_PARTY.md#zuno-featui-tabs-page-tabs)).
BACKLOG M10, skipped in the queue round because a second page stack would double the
cached pages.

| ![Page tabs](docs/screenshots/page-tabs.png) | ![A tab's menu](docs/screenshots/page-tabs-menu.png) |
|---|---|
| ![Settings → Appearance → Page tabs](docs/screenshots/settings-page-tabs.png) | ![Page tabs with the system title bar](docs/screenshots/page-tabs-system-titlebar.png) |

* **What is per tab** (`page_tabs.rs`): the page stack only — back / forward history,
  the current page, each entry's scroll offset. One audio engine, one queue, one player
  bar, one Now Playing: switching a tab never changes what plays. **Page tabs** and **queue
  tabs** (`queue_tabs.rs`, the queue panel's row of saved queues) are separate features
  and stay unlinked: a page tab owning a queue would make switching tabs change (or stop)
  the music, and only one queue can play anyway; Zuno can link them because each of its
  tabs has its own player. The names in the UI keep them apart ("New tab" / "Close tab" in
  the strip, "New queue tab" in the queue panel).
* **The strip** sits under the top bar (and under the old header with the system title
  bar), over the page column: the bar's centre is the search field and its sides are full,
  and a row of its own keeps the bar's height (traffic lights, Now Playing's top, sheets)
  unchanged. Each tab shows its page's icon and title (the full title as a tooltip), a ×
  (on hover for background tabs), and a right-click menu (*New tab*, *Duplicate tab*,
  *Close tab*, *Close other tabs*; *Duplicate* copies the tab's history, not its pages);
  **+** opens a tab on Home. Click shows a tab,
  middle-click closes it, drag reorders (dropped on a tab further right it lands after it,
  further left before it). Closing the shown tab shows its left neighbour (the right one
  for the first tab); the last tab can't be closed. Up to **12** tabs (a toast says so);
  the strip scrolls sideways when they don't fit.
* **Opening in a tab:** ⌘-click / Ctrl+click a card (album, artist, playlist, podcast),
  an artist or album link, a "See all", a sidebar entry or a Library / Stats card opens
  it in a background tab right after the current one (several in a row keep their order);
  ⌘⇧-click / Ctrl+Shift+click opens and shows it. Cards' right-click menus have **Open in
  new tab**.
* **Keys** (Settings → Keyboard shortcuts → *Page tabs*, all editable): ⌘T / Ctrl+T new
  tab, ⌘W / Ctrl+W close, Ctrl+Tab / Ctrl+Shift+Tab next / previous, ⌘1…⌘8 / Ctrl+1…8
  that tab, ⌘9 / Ctrl+9 the last tab. ⌘1–⌘3 were already Home / Explore / Library: the tab
  numbers *share* those keys (`ShortcutAction::shared`) and only act while the strip shows;
  with one tab (or tabs off) the handler propagates and GPUI runs the next binding of the
  same keys, so ⌘1 is still Home for everyone who never opens a tab. The shortcut editor
  doesn't call that a conflict (two tab numbers on one key still are). ⌘T / ⌘W / Ctrl+Tab
  were unbound. The Window menu lists New / Close / Next / Previous tab while tabs are on;
  the cheat sheet gets a third column.
* **Defaults** (Settings → Appearance → **Page tabs**): **Show tabs** is on — the strip
  only appears once a second tab is open, so nothing changes on screen, in memory or under
  the keys until someone opens a tab (the feature was asked for; hiding it behind a switch
  would make ⌘T and ⌘-click silently do nothing). Off: no strip, the tab keys pass through,
  "Open in new tab" is hidden, ⌘-click opens in place, and the other tabs are closed.
  **Restore tabs at start** is off: the app starts on Home as before; on, the tabs (up to
  16 history entries each, as `Route::spec` strings with scroll offsets) are saved in the
  library database (`gpui.page_tabs`) when the app quits and reopened at launch, none of
  their pages built until shown.
* **Memory policy.** The shown tab's stack *is* the app's `Router` (unchanged: up to 9
  live pages around the current entry). A tab going to the background keeps only its
  current page, and only the **2** most recently shown background tabs keep even that
  (`BACKGROUND_PAGES`); every other background tab is routes + scroll offsets. Showing a
  tab whose page was dropped rebuilds it (`ensure_page`; the data comes from
  `browse::PageCache`, so nothing is refetched within its lifetime) and re-applies the
  scroll offset. A tab opened in the background builds nothing until it is shown, and
  background tabs are never rendered (only the shown tab's page is in the tree). Content
  language / network changes drop every tab's pages, as before for the one stack.
* **Script hooks** (`script.rs`): `@tab-new[=ROUTE]`, `@tab-open=ROUTE` (background, as
  ⌘-click), `@tab-duplicate`, `@tab-close[=N]`, `@tab=N|next|prev` (1-based, like
  ⌘1…⌘9), `@tab-move=FROM:TO`, `@tabs=on|off`, `@tabs-restore=on|off`, `@tab-status`
  (every tab's route, history position, live pages, scroll). `Route::spec` is the inverse
  of `Route::parse` (also `browse:ID|PARAMS|NAME` now, so a restored "See all" keeps its
  title).
* **Smoke test:** `scripts/smoke-pages.sh` also opens, duplicates, switches (by script and
  by ⌘ / Ctrl keys), moves and closes tabs, and fails unless ⌘2 / Ctrl+2 goes on to
  Explore and ⌘W / Ctrl+W keeps the window once one tab is left.

**Verified** (macOS, release builds, `MUSIC_FIXTURES`, temporary `MUSIC_CONFIG_DIR`,
`MUSIC_SECRET_STORE=file`, `MUSIC_VOLUME=0.0`): opening (⌘T, background tabs as ⌘-click),
switching by script, ⌘1 / ⌘9 / Ctrl+Tab through GPUI's key dispatch, ⌘2 going on to
Explore and ⌘W keeping the window with one tab, moving, duplicating, closing, the
right-click menu, the strip with the system title bar, the settings rows and their search
entries (offscreen screenshots above), save / restore and the budget in unit tests. Not
verified: BACKLOG U24.

**Measured** (macOS 26.6, Apple M4, release builds, `MUSIC_FIXTURES` offline data, fresh
`MUSIC_CONFIG_DIR`, `MUSIC_VOLUME=0.0`; the same 10 pages — Home, Explore, Charts, Moods,
New releases, a search, an album, an artist, a playlist, History — visited in one stack or
spread over the tabs, every tab shown once, then `@mem` after 10–20 s; other builds were
compiling on the machine, so run-to-run spread is ±15 MB):

| Session | Footprint, settled | Peak during the run | Live pages | Idle CPU (20 s) |
|---|---|---|---|---|
| main (80df7c9), one stack | 153–180 MB (median 171, 5 runs) | 213–236 MB | 5 | 0.4 / 0.9 % |
| this branch, 1 tab | 150–189 MB (median 174, 5 runs) | 217–235 MB | 5 | 0.7 / 1.5 % |
| 5 tabs, 2 pages each | 183 / 185 MB | 242 MB | 3 | 1.4 % |
| 10 tabs, 1 page each | 174 / 180 MB | 246–251 MB | 3 | 2.2 / 0.9 / 0.8 % |
| 10 tabs, 3 pages each | 147 MB | 277 MB (peak of the process) | 3 | — |

With the budget, 5 or 10 tabs hold fewer live pages than one long stack (the shown tab's
current page plus two background ones, against the router's window of up to 9), so the
settled footprint stays within the noise of main's. The peak is 10–20 MB higher with many
tabs: switching through all of them rebuilds the dropped pages one after another
(transient; it settles back). Idle CPU stays at the level of main: nothing renders for a
background tab and the strip doesn't animate. Scripts: `@tab-new` / `@tab=N` / `@mem` /
`@tab-status` in `MUSIC_SCRIPT`.


### Player UI round: verification

| ![Split, karaoke](docs/screenshots/player-np-split-karaoke.png) | ![Big artwork](docs/screenshots/player-np-big-artwork.png) |
|---|---|
| ![Lyrics first](docs/screenshots/player-np-lyrics-first.png) | ![Glow background](docs/screenshots/player-np-glow-background.png) |
| ![Romanization, fade, centered](docs/screenshots/player-np-romanization-fade-center.png) | ![Line-synced, paused by the sleep timer](docs/screenshots/player-np-line-synced-sleep-paused.png) |
| ![Gradient background](docs/screenshots/player-np-gradient.png) | ![Bar: sleep timer, queue after a gapless advance](docs/screenshots/player-bar-sleep-gapless.png) |
| ![Settings: Playback](docs/screenshots/player-settings-playback.png) | ![Settings: Lyrics](docs/screenshots/player-settings-lyrics.png) |
| ![Settings: Appearance](docs/screenshots/player-settings-appearance.png) | ![Settings: Scrobbling & Discord](docs/screenshots/player-settings-integrations.png) |
| ![Mini player, artwork style](docs/screenshots/player-mini-artwork.png) | |

All through `MUSIC_GPUI_SCREENSHOT` / `MUSIC_SCRIPT` with a temporary `MUSIC_CONFIG_DIR`
(screen locked the whole session). **Real device, muted** (`MUSIC_VOLUME=0.0`): a ~60 s
preview ran out and the engine switched by itself (`Playing → Playing`, no `Loading`
or `Ended`); the UI logged `engine advanced to l4Gb0ViuJGw (advance #1); queue next was
l4Gb0ViuJGw` and Now Playing / up next / lyrics followed; crossfade 4 s, speed 1.5×
(position advanced 5 s per ~3.3 s), normalization off and quality high applied while
playing without errors; `@sleep=5s` paused 5 s later. **Demo clock:** gapless advance
to the next queue item, sleep timer countdown in the bar, "end of track" stopping paused
at the start of the next song, all six lyric styles, the three layouts, four
backgrounds, alignment, romanization (YOASOBI, word-synced TTML), mini player artwork
style. Lyrics came from BetterLyrics (Portato) and Binimum, a handful of tracks only.

**Not verified:** a successful translation (Google's free endpoint answered with an
error from this IP — the failure / Retry path is what the screenshots show; the AI path
had no key), Paxsenix / BetterLyrics keys against the live APIs, a provider result with
background vocals or duets on screen (covered by a unit test on a TTML fixture), the
output-device menu with a second device, Discord activity in a running Discord,
scrobbles with custom rules against the real services (tracker unit-tested), auto-skip
after a real load error, physical input. **CPU not measured:** with the screen locked
macOS delivers no display-link frames (`MUSIC_TIMINGS` prints nothing; 0 % CPU sampled).
Frames are still only requested while Now Playing is visible and something moves; the
glow background adds no frames while paused, the mini player none at all. Backdrop blur
+ palette + glow lights: ~9.5 ms per track on a worker thread.

### Lyrics round: verification

`examples/lyrics.rs` against the live providers (no API keys; Paxsenix skipped), after the
fixes. Cells: sync kind, format, lines; "credits" = credit lines the filter removed.

| Provider | Instant Crush (EN) | Hype Boy (KR) | アイドル (JP) | MALAMENTE (ES) | Time (instrumental) | 晴天 (ZH) | Double Talk (obscure) |
|---|---|---|---|---|---|---|---|
| BetterLyrics | Line TTML 82 | Word TTML 66, 1 bg | Line LRC 75 | Word TTML 57, 25 bg | Line LRC 20 (a fan poem) | Line LRC 50 | — |
| BetterLyrics Portato | Word QRC 76 (credits) | Word QRC 68 (title + credits) | Word QRC 75 | Word QRC 60 (title line was a "singer") | "纯音乐" → instrumental | Word QRC 50 | — |
| YouLyPlus | Word TTML 76 (songwriter line) | Word LRC 66 | Word TTML 76 | Word LRC 57 | — | — | — (11.5 s → stops at the 404) |
| Binimum | Word TTML 84 | Word TTML 66, 1 bg | Word TTML 74 | Word TTML 57, 25 bg | — | — | Line TTML 12 |
| LRCLIB | Line 80 | Line 49 | Line 76 | Line 57 (≈ 7 s early) | — | Line 50 (header + 词/曲) | Line 12 |
| KuGou | Line 76 (credits) | Line 68 | Line 75 | Line 60 (title line, with the query) | "纯音乐" → instrumental | Line 50 | — |
| Megalobiz | — | — | — | — | — | — | — (site rebuilt: search 301 → 404/410) |
| SimpMusic | Word LRC 82 | Word LRC 66 | Word LRC 76 | Word LRC 57 | Line 42: another song | Word LRC 56 → 50 (producer names, with the query) | — |
| Unison | Word TTML 78 | — | Word TTML 74 | — | — | Word TTML 49 | — |
| YouTube Music | Plain 100 | Plain 68 | Plain 88 | Plain 65 | — | Plain 48 | Plain 15 |
| **Service pick** | Portato (Word) | BetterLyrics (Word) | Portato / YouLyPlus (Word) | BetterLyrics (Word) | **no lyrics** (was the poem) | Portato (Word) | Binimum (Line) |

Google Translate (one live request, spaced): still refused for this IP — a 302 to
`google.com/sorry` that answers 429 without `Retry-After`; the translator now reports
"Google Translate rate-limited this connection; try again in 2 min" and sends nothing until
then. In the app (release build, temp `MUSIC_CONFIG_DIR`, demo clock — no audio): an
OpenAI-compatible fake server got one request for アイドル's 74 lines; after a restart the
translation came from the library (still one request in total). `@kanji-dict` downloaded
and verified the real IPADIC in ~1.6 s and loaded it; at the next start it was mapped in
0.45 s after launch; `@kanji-dict=remove` deleted it. Release binary 40,020,928 B
(+236,192 B for lindera without a dictionary and this round's code). **Not verified:** the
Settings → Lyrics dictionary row and progress bar on screen (rendered, not looked at),
in-app cancel of a running download (unit-tested; the real download finished first), a
successful Google translation, Paxsenix / BetterLyrics keys.

### Lyrics sources round: waves, length match, sources tried

| ![Lyrics from SimpMusic · Word-synced, nudged +0.3 s](docs/screenshots/np-lyrics-source.png) | ![Sources tried](docs/screenshots/np-lyrics-sources-tried.png) |
|---|---|

Ideas from Zuno (waves, attempt log, per-track nudge) and Limusic (closest-length matching,
cancel on hit, pinned per-song choice); see `THIRD_PARTY.md`. Limusic does not correct
offsets for slightly different lengths (it only rejects other cuts), so neither do we; LRC
`[offset:]` tags are applied and the nudge is manual.

**Fetch times** (`examples/lyrics_bench.rs --service-only`, 12 popular songs, no cache, before =
main `4c06d54`, the two binaries run alternately twice): median 386 / 160 ms before, 135 /
140 ms after; the before service started 6 providers at once on every song, the after one 4
(wave 1 only — no song needed wave 2). Per song in the first pass: Instant Crush 819 → 1080 ms
(before: Portato's QQ lyrics of unknown length; after: SimpMusic, word-synced, same video),
Shape of You 211 → 129, アイドル 843 → 489, MALAMENTE 461 → 122, Bohemian Rhapsody 140 → 133,
BIRDS OF A FEATHER 201 → 149, Blinding Lights 368 → 123, Dynamite 386 → 143, Anti-Hero 419 → 122,
Tití Me Preguntó 438 → 135, Weird Fishes 136 → 121, Alors on danse (Radio Edit) 141 → 162 ms.
In the app (`MUSIC_TRACE=1`) a search takes 0.4–1.1 s; tracks without a length (search cards)
first look it up through `next` (~0.4 s), without which the length match cannot work.

**CPU with lyrics open** (release, Now Playing split · blur · Karaoke, real audio at
`MUSIC_VOLUME=0.0`, window kept visible with `MUSIC_ON_TOP=1`, CPU time / wall time over 40 s
starting 5 s after playback began, 3 runs each, before and after alternating; the machine was
shared with other builds, load average 40–120):

| Song (lyrics before → after) | before | after |
|---|---|---|
| Shape of You (BetterLyrics, 97 word-synced lines, both) | 8.4 / 9.7 / 8.4 % | 8.8 / 7.7 / 7.5 % |
| Instant Crush (Binimum 84 → SimpMusic 82 lines) | 5.5 / 5.4 / 6.0 % | 5.6 / 5.8 / 5.6 % |
| アイドル (YouLyPlus 74 → SimpMusic 76 lines) | 8.8 / 6.9 / 6.7 % | 9.4 / 10.2 / 8.8 % |

Same lyrics, same cost; アイドル differs because the new pick (SimpMusic, same video) has denser
word timings, so more frames sweep. Per-frame draw cost (`@bench=600`) 0.63–0.72 ms before,
0.63–0.76 ms after; physical footprint 159–186 MB in both. The toolbar's sources menu is built
once per change (not per frame) and compared by pointer; prepared lyrics are kept for the last
12 tracks instead of every track of the session.

**Verified:** the label, menu and nudge on screen (screenshots above, `@click` on the label);
`@lyrics-source=LrcLib` + `@lyrics-nudge=-200` wrote `lyrics-tracks.json`, and the next launch
showed LrcLib from the cache, a reload asked wave 1 again with LrcLib pinned and stopped the
rest; unit tests for duration scoring, waves, cancellation, the request cap, pinned sources
and the per-track store. **Not verified:** Paxsenix providers (no key), a song where wave 2
was needed in the app (the bench's 12 songs never needed it; covered by unit tests).

### Now Playing round: CPU, designs, lyrics cards

| ![Split (default)](docs/screenshots/np-split.png) | ![Immersive](docs/screenshots/np-immersive.png) |
|---|---|
| ![Card](docs/screenshots/np-card.png) | ![Minimal](docs/screenshots/np-minimal.png) |
| ![Editorial](docs/screenshots/np-editorial.png) | ![With queue](docs/screenshots/np-queue.png) |
| ![Big artwork](docs/screenshots/np-centered.png) | ![Lyrics first](docs/screenshots/np-lyrics.png) |
| ![Split, glow background, Apple style](docs/screenshots/np-split-glow-apple.png) | ![Appearance: eight designs](docs/screenshots/np-settings-appearance.png) |
| ![Selecting lines for a card](docs/screenshots/np-lyrics-select.png) | ![Card dialog](docs/screenshots/np-card-dialog.png) |
| ![Saved card, square](docs/screenshots/np-card-square.png) | ![Saved card, story, light, left](docs/screenshots/np-card-story-light.png) |
| ![Bar at 880 pt: casting + Together](docs/screenshots/np-bar-narrow-cast.png) | |

**CPU while lyrics animate.** Profiled first (`sample` on a release build with line
tables): of ~2 ms per frame, the lyrics list's per-line layout (every line of the song a
flex row with a measured text element and its own hitbox, re-shaped twice), per-glyph
bounds-tree inserts when painting (sweep slices and glow halos paint a glyph up to 12×),
and the gpui-component buttons of the header / toolbar / like button dominated; frames
were requested continuously while playing even when nothing moved. Changes:

* the synced list does its own layout (`np_lyrics.rs`): row heights measured once per
  width / size / spacing, only rows on screen are built, at fixed sizes, one hitbox for
  the list; `KaraokeLine` paints each line in one layer and reuses its layout-pass shaping;
* frames only while a word is being swept or a tween runs; otherwise `Frame::wake_at`
  re-renders at the next word / line boundary, the next second of the time label, at 30
  fps for the glow background, or per pixel of the Minimal fill;
* the header and lyrics toolbar are cached `Snapshot` views, the player column / strip
  cached regions (`np_region.rs`) — rebuilt only when what they show changes.

Real CPU, `ps -o %cpu=` once a second for 12 s, seeked to 1:10 of "Instant Crush"
(word-synced, singing), release, real audio muted, window 1180×793 kept visible with
`MUSIC_ON_TOP=1`, before = main at `faca533` + the measurement hooks, measured back to
back (min / avg / max):

| Design · background · style | before | after |
|---|---|---|
| Split · blur · Karaoke (default) | 14.9 / 21.9 / 25.5 | 2.3 / 11.6 / 14.4 (second run 12.3) |
| Split · glow · Karaoke | 14.7 / 24.0 / 29.6 | 7.5 / 13.8 / 17.0 ¹ |
| Split · blur · Apple | 22.8 / 27.7 / 31.7 | 7.5 / 13.5 / 19.7 ¹ |
| Split · blur · Glow | 18.2 / 24.3 / 28.7 | 4.9 / 12.8 / 16.4 ¹ |
| Lyrics first · glow · Apple (heaviest) | 14.9 / 24.4 / 30.2 | 6.9 / 13.0 / 15.7 |
| Big artwork | 11.7 / 12.7 / 14.0 at 61 r/s | 1.2 / 1.6 / 2.6 at 6 r/s |
| Immersive / Card / Minimal / Editorial / With queue | — | 1.8 / 1.5 / 0.4 / 4.5 / 12.3 ² |
| Now Playing closed, playing (browse page, bar) | 3.9 / 5.2 / 7.0 | 3.7 / 5.8 / 9.0 |

¹ measured before the cached player column (a further ~1–2 points off). ² the With queue
run included loading the queue's artwork; its frames are as rare as the other designs'
(16 renders/s in that window, ~6 when settled). Renders while words are swept: 55–60/s,
worst gap 17.7 ms (unchanged); between words and lines the screen idles. The same
scenarios measured earlier in the day under heavy machine load gave 26–28 % before.
Casting to `examples/fake_cast_receiver.rs` with Now Playing closed: 5 renders/s
(poll-driven), 2–8 % CPU including the stream proxy — the bar doesn't animate.

UI cost per frame without presenting (`@bench=600`, display-independent), before → after:
split · blur · Karaoke 2.28 → 0.91 ms, split · glow 3.11 → 0.90, Apple 3.20 → 1.07, Glow
style 3.60 → 1.44, lyrics first · glow · Apple 3.41 → 1.43, big artwork 1.47 → 0.97; the
new designs 0.88–1.35 ms (drawn only on wake-ups). Physical footprint (`footprint`) was the same in both builds (200–240 MB in these runs).

**Verified** (temporary `MUSIC_CONFIG_DIR`, `MUSIC_VOLUME=0.0`): every design and the
appearance cards via `@layout` / screenshots; lyrics cards end to end by script —
`@card-select=10;11;12` selected the expected three lines, the dialog previewed them,
`@card-style` changed shape / background / alignment, `@card-save` wrote 1080×1080 and
1080×1920 PNGs, `@card-copy` put a 292 KB PNG on the macOS clipboard
(`osascript -e 'clipboard info'`); renderer unit tests (sizes per aspect, ink in the text
band, PNG signature, wrapping keeps every word, auto-fit at all sizes, CJK breaks between
characters and kana drawn through font fallback, dark text on the light style). Esc via
`@key=escape`: with the design menu open it closed only the menu (Now Playing stayed),
the next Esc closed Now Playing; a track row's context menu (`@rclick`) closed on Esc
without navigating back, the next Esc went back. Player bar at 880 pt while casting and
hosting Together: title truncated, chips collapsed, Cast icon kept, no overlap.

**Not verified:** "Save image…" through the real file dialog (the same write path ran
via `@card-save`), pasting the copied card into another app, physical mouse / keyboard,
Linux / Windows fonts for cards (fallback depends on installed fonts), the cached regions
under a 120 Hz display, CPU of the final build with the screen awake (the screen locked
before the last run; the final code equals the measured one plus the bar and Esc
changes). Not measured: the Lyrics-first strip region separately.

### Now Playing extras round: sound effects, mini player layouts, turntable

| ![Turntable design, paused (arm lifted), sound menu button lit](docs/screenshots/npx-np-turntable-paused.png) | ![Sound menu in the Now Playing header](docs/screenshots/npx-np-sound-menu.png) |
|---|---|
| ![Settings: reverb under the equalizer (Warm preset)](docs/screenshots/npx-settings-reverb.png) | ![Settings: mini player layout](docs/screenshots/npx-settings-mini-layout.png) |
| ![Ambient lights visualizer (live song, muted)](docs/screenshots/npx-np-lights.png) | ![Mini player: lyrics (live lyrics)](docs/screenshots/npx-mini-lyrics.png) |
| ![Mini player: bar](docs/screenshots/npx-mini-bar.png) ![Mini player: compact](docs/screenshots/npx-mini-compact.png) | ![Mini player: artwork card](docs/screenshots/npx-mini-card.png) ![Mini player: turntable](docs/screenshots/npx-mini-turntable.png) |

Ideas from four other desktop clients — Zuno (Apache-2.0), Limusic (GPL-3.0), refryt (GPL-3.0)
and Deviload (MIT) — surveyed for Now Playing, the mini player and the sound; what was built
is below, what was left out and why is BACKLOG M11. Sources per file: `THIRD_PARTY.md` of
both crates.

* **Reverb** (`music_core::reverb`, `Player::set_reverb`): a Freeverb-style room (eight
  lowpass-feedback combs and four allpasses per channel, the right channel's lines 23
  samples longer) with a pre-delay, on the deck's mix — after the per-track equalizer, the
  crossfade and the pause ramp, before the spectrum tap and the volume — so a crossfade
  shares one room and the visualizers show what is heard. Four rooms (room size / damping /
  width / pre-delay): **Small room** 0.42 / 0.62 / 0.65 / 4 ms, **Hall** 0.80 / 0.42 / 1 /
  22 ms, **Plate** 0.70 / 0.12 / 1 / 0 ms, **Cathedral** 0.95 / 0.30 / 1 / 45 ms, and a
  **wet mix** 0–100 % (the song is lowered by up to half as the mix rises). Delay lengths
  follow the output rate; wet / dry gains glide (~10 ms at 48 kHz). **Off costs nothing**:
  the deck holds no reverb at all (`Option<Box<Reverb>>`); turning it off lets the wet part
  fade, then drops it. The delay lines are allocated on the engine thread, not in the audio
  callback. Paused, the tail rings out (the callback keeps feeding it silence until its
  output stays under −120 dB once the input has been silent longer than the delay lines,
  then clears it and stops). Values below 1e-20 are flushed to zero so the tail never
  decays into subnormal floats. Settings → Equalizer → *Reverb*; `audio.reverb` /
  `audio.reverb_mix` in settings.json. Unit tests (offline buffers, nothing played):
  silence in → exact silence out for every room, 20 s of full-scale noise stays finite and
  bounded, a Cathedral tail decays to exact zeros without a subnormal in any line and then
  stops ringing, Small room < Hall < Cathedral in decay time, the pre-delay holds the first
  echo back by 45 ms + the shortest comb, lengths double at twice the rate, off glides back
  to the dry signal and finishes, and in the deck: off = untouched output and no reverb
  allocated, on → audible, off again → dropped and bit-exact, the tail after a pause.
* **Sound presets** (after Limusic's effect presets): *Original*, *Slowed + reverb* (0.85×,
  −3 st, Hall 40 %), *Nightcore* (1.2×, +3 st, Plate 15 %), *Practice* (0.75×) and *Concert
  hall* (Hall 25 %) set speed, pitch and reverb in one click; anything else shows *Custom*.
* **EQ presets** *Warm* (Zuno) and *Night* (Deviload's six-band curve on our ten bands).
* **Sound menu** (`components/sound_menu.rs`): Equalizer / Reverb / Sound presets submenus
  and *Sound settings…*, in the player bar's quality menu (the source tag) and behind a new
  sliders button in the Now Playing header, highlighted while the EQ is not flat, a reverb
  is on, or the speed / pitch differ (Limusic lights its effects button the same way).
* **Mini player layouts** (`MiniPlayerSkin`, Settings → Appearance → Mini player → *Layout*,
  `now_playing.mini_skin`): **Bar** 400×124 (as before), **Compact** 320×84 (40 px art, title,
  play / next, a 2 px progress line along the bottom edge), **Artwork card** 240×352 (the 544 px
  art at 176 px, centred type, progress, transport), **Lyrics** 440×176 (the bar plus the
  line being sung and the next one; it wakes at line starts like Now Playing's snippet) and
  **Turntable** 264×376 (`turntable.rs`: a record with grooves and the artwork as its label;
  the tonearm's needle travels from the outer groove to the label as the song plays, about
  4° → 28°, and glides off the record while paused). A layout change reopens the window at
  the same spot (size and title-bar placement are fixed at creation). The wheel over the
  mini player changes the volume as over the bar's volume control.
* **Turntable** Now Playing design: the same deck large on the left, the title, artists, the
  line being sung, progress and transport beside it. The record does not spin (GPUI cannot
  rotate images, and spinning would mean frames all the time); the arm wakes the screen once
  per pixel of its travel, like the Minimal fill.
* **Ambient lights** visualizer (`NpVisualizerStyle::Lights`, after Deviload): three of the
  pre-rendered glow images in the artwork's colours behind the content (bottom left / right /
  centre for the lows / mids / highs of the analyzer's 16 bands), opacity 0.17 + level × 0.76,
  up to 28 % larger with the level; 20 fps while playing, still once the levels fall.
* Scripts: `@reverb=off|small-room|hall|plate|cathedral`, `@reverb-mix=0.4`,
  `@sound=original|slowed-reverb|nightcore|practice|concert-hall`,
  `@mini-skin=bar|compact|card|lyrics|turntable`, `@np-viz-style=bars|lights`; settings
  search finds *Reverb*, *Wet mix*, *Sound presets*, the mini player *Layout* and the
  visualizer style.

**Verified** (macOS, `MUSIC_SECRET_STORE=file`, temporary `MUSIC_CONFIG_DIR`, `MUSIC_VOLUME=0.0`
everywhere): the DSP unit tests above (`cargo test -p music-core reverb deck`); every new
script action changing and saving its setting (`settings.json`: `audio.reverb = "plate"`,
`reverb_mix`, speed / pitch from `@sound=nightcore`, `now_playing.mini_skin`,
`player_bar.np_visualizer_style`, the Warm gains); the screenshots above (release
`screenshot` build; `MUSIC_FIXTURES` + demo clock, except the lights and the lyrics mini
player, which used a live song played muted and live lyrics); the mini player reopening in
each layout at the same spot; the turntable arm on the record while playing and off it while
paused; settings search for *reverb* and *mini player layout*. Reverb cost offline (60 s of
48 kHz stereo noise, release, `reverb_cost`): Small room 0.36 %, Hall 0.28 %, Plate 0.28 %,
Cathedral 0.46 % of one core (the shared machine was busy; an idle Mac should be lower).

**CPU / renders** (release builds of this branch and of main at `cd4c6ec`, real audio muted,
`MUSIC_ON_TOP=1`, "daft punk" song 0, CPU over seconds 24–36, renders/s of the main window
from `MUSIC_TIMINGS`; a second round of main and branch back to back — the machine had a load
average of ~60 on 10 cores from other builds, so single runs varied by up to 15 points and
some runs lost display frames; the second round was the quiet one):

| Scenario | main | branch |
|---|---|---|
| Idle on Home | 1.1 % | 0.8 % |
| Playing, Home | 1.9 %, 1 r/s | 1.4 %, 1 r/s |
| Playing, Home, reverb Hall | — | 2.1–2.2 %, 1 r/s |
| Now Playing (split) open | 3.0 %, 8–9 r/s | 2.5 %, 8–9 r/s |
| Now Playing, visualizer bars | 2.0–3.3 %, 26–27 r/s | 0.7–7.0 %, 26–27 r/s |
| Now Playing, ambient lights | — | 26–30 r/s while playing (CPU runs too noisy to quote) |
| Now Playing, Turntable, playing / paused | — | 1.1–1.9 %, 5 r/s / 0.8 %, 0 r/s after the pause |
| Mini player bar (main window) | 2.3 %, 1 r/s | 2.3 %, 1 r/s |
| Mini player compact / card / lyrics / turntable | — | 0.8–2.5 % each, main window 1–2 r/s |
| Mini player turntable, paused | — | 0.7 % |

Nothing redraws continuously when paused or idle (demo clock, `MUSIC_TIMINGS`, which now also
counts the mini player's renders as `mini N renders/s`): the turntable mini player renders
once a second while playing, 7–9 frames for the arm's lift after a pause and then nothing;
the lyrics layout 1–2 a second while playing (line changes, the poll), nothing paused; the
Turntable design 5 a second while playing (the time label and one wake-up per pixel of arm
travel), ~30 for the lift, nothing paused. The mini player still re-renders whenever the app
notifies (as before this round), so it follows Now Playing's rate while that is open.

**Not verified:** how the rooms sound (no audio was listened to; BACKLOG U19), the wet level
on loud masters at a high mix (no limiter), the mini player layouts on Windows and Linux, a
real mouse wheel over the mini player (the handler is the bar's), the lights on a 120 Hz
display.

### Sound round: reverb controls, convolution rooms, night mode, presets, EQ curve, volume curve

| ![Settings: the EQ curve with draggable bands, band names, the clipping warning (pre-gain off) and a saved curve](docs/screenshots/sound-eq-graph.png) | ![Settings: reverb fine controls (Custom from the Hall) and the convolution rooms](docs/screenshots/sound-reverb-controls.png) |
|---|---|
| ![Settings: night mode on with its controls](docs/screenshots/sound-night-mode.png) | ![Settings: sound presets with one of your own](docs/screenshots/sound-presets.png) |

The sound items of BACKLOG M11 (ideas from Limusic, Zuno and Deviload; sources per file in
both crates' `THIRD_PARTY.md`). The chain is unchanged in order: per-track EQ → deck mix
(crossfade, pause ramp) → **reverb** → **night mode** → spectrum tap → **volume**. Every
new stage follows the reverb's rules: the deck holds nothing while it is off
(`Option<Box<…>>`), it glides out and is dropped when turned off, everything is allocated
on the engine thread, and the audio callback never allocates.

* **Reverb fine controls** (`music_core::ReverbParams`): *Length* (−60 dB decay time,
  0.1–10 s, turned into the combs' feedback `10^(−3 · 31.2 ms / T)`, capped at Freeverb's
  0.98), *Pre-delay* (0–200 ms; a change moves the read point one frame per frame, so it
  bends the wet pitch briefly instead of clicking), *Brightness* (1 − damping), *Early
  reflections* (eight taps per side, 4–41 ms after the pre-delay, read from the pre-delay
  line), *Width* and *Dry level* (on top of the mix's own dry curve). The four rooms are
  presets of these and keep their old feedback exactly (tested); moving a control makes the
  reverb **Custom** (`audio.reverb = "custom"`, `audio.reverb_params`).
* **Convolution rooms** (`music_core::convolver`): uniformly partitioned overlap-save FFT
  convolution on `rustfft` (already a dependency, so **no new crates**): 512-frame
  partitions (1024 / 2048 for impulses over 2.5 / 4.5 s), both output channels from one
  complex FFT (left impulse in the real part, right in the imaginary part), all-zero input
  blocks skipped, so a finished tail costs nothing. The wet part is one partition late
  (~11 ms). **Studio** (0.6 s), **Chamber** (1.6 s) and **Church** (2.0 s) are generated
  in code at the output rate from a fixed seed — decaying noise whose highs die faster than
  its lows, a smooth build-up and a few early reflections — so **no impulse files are
  bundled** (0 bytes; written for this project, the project's licence). **Load your own
  (WAV)…** decodes any file Symphonia reads (WAV, FLAC, AIFF; mono or stereo), drops
  leading silence, cuts at 6 s with a fade, normalizes to unit energy and resamples to the
  output rate (cubic) on the engine thread; the path is saved (`audio.reverb_impulse`) and
  re-read at launch. Convolution rooms are calibrated to the Hall's wet level (±4 dB,
  tested) and use the pre-delay, width and dry level.
* **Night mode** (`music_core::compressor`, `audio.compressor`): feed-forward, stereo-linked
  peak detector, 6 dB soft knee, attack / release smoothing of the reduction in dB, makeup
  gain; defaults after Deviload's "volume smoothing": threshold −24 dB, ratio 3, attack 3
  ms, release 250 ms (the Web Audio node's defaults it inherits), makeup +6 dB. A switch in
  the Sound menu, sliders and *Reset values* in Settings. Tests: silence in → exact
  silence out, the static curve and a steady tone settle at the ratio, a higher ratio
  reduces more and the makeup lifts quiet parts, attack faster than release, finite and
  without a subnormal state after 10 s of silence at extreme settings, off glides back to
  the input and finishes; in the deck: off = untouched and not allocated, on = the expected
  level, off again = dropped and bit-exact.
* **Your own presets**: *Save as preset…* / rename / delete for **sound presets** (speed,
  pitch, reverb with its fine values or impulse file, equalizer; `audio.sound_presets`) and
  **EQ curves** (`equalizer.saved`), names unique ignoring case, at most 50 each; listed with
  the built-ins in Settings and in the Sound menu's submenus.
* **EQ curve** (`settings/eq_graph.rs`): the composite response from the DSP's own biquads
  (`config_response_db`) at 160 log-spaced points over 20 Hz–20 kHz on a ±15 dB plot,
  recomputed only when a gain changes; the ten bands as points — press a column to set its
  band, drag to move it (0.5 dB steps, the slider follows). Band names under the Hz labels:
  *Sub, Bass, Punch, Warmth, Low mids, Mids, Upper mids, Presence, Brilliance, Air*.
  **Automatic pre-gain** (the existing volume compensation) is now a switch
  (`equalizer.pre_gain`, on by default); the line under the curve shows the peak boost
  (`equalizer::peak_boost_db`, which counts stacked neighbours) and, with pre-gain off and
  more than +0.5 dB, warns that it can clip and draws the curve above 0 dB in red.
* **Perceptual volume curve** (`music_core::volume`): gain = position². Chosen over
  Limusic's `10^(−(1−p)^1.5)` because that curve ends at −20 dB just above the bottom
  (a jump to silence and no quiet settings below −20 dB); the square is continuous,
  reaches exact silence and unity, puts the middle at −12 dB (about half as loud) and
  −40 dB at a tenth. Applied in one place, where the slider's value reaches the player
  (`Engine::set_volume`), so the bar, mini player, wheel, media keys / MPRIS and scripts all
  go through it; a Chromecast still gets the position (its receiver has its own curve);
  Music Together and device hand-off carry no volume. **Migration**: `settings.json`
  version 2; a file of version 1 (or without a version) has its volume converted to
  `√gain` when read, as are settings exports of schema 1 and plain `settings.json` imports
  (tested: the same gain before and after, converted once).
* Scripts: `@reverb=custom|studio|chamber|church|own-impulse`, `@reverb-length`,
  `@reverb-pre-delay`, `@reverb-brightness`, `@reverb-early`, `@reverb-dry`,
  `@reverb-width`, `@reverb-ir=PATH`, `@night=on|off`, `@night-threshold|ratio|attack|
  release|makeup`, `@eq=NAME`, `@eq-save=NAME`, `@eq-pre-gain=on|off`, `@sound=NAME`,
  `@sound-save=NAME`, `@sound-status`. Settings search finds the curve, pre-gain /
  clipping, your EQ presets, each reverb control, the convolution rooms and night mode.

**Verified** (macOS, `MUSIC_SECRET_STORE=file`, temporary `MUSIC_CONFIG_DIR`, `MUSIC_VOLUME=0.0`
everywhere; nothing was listened to): the unit tests above and in `reverb/tests.rs`,
`convolver.rs` (FFT result = direct convolution per channel, also with the long
partitions; silence in → silence out and every buffer back to exact zeros after the tail;
rooms ≤ 2 s, unit energy, stereo; files trimmed, capped and refused when silent; a WAV
written by hand read back), `compressor.rs`, `volume.rs`, the settings migration
(`file.rs`, `portable.rs`) and presets (`prefs.rs`); `scripts/smoke-pages.sh` (33 pages);
the script actions changing and saving their settings (`@sound-status`, `settings.json`);
the screenshots above (release `screenshot` build, `MUSIC_FIXTURES`); at rest on Settings →
Equalizer with the curve, a convolution room and night mode on, `MUSIC_TIMINGS` shows no
renders once the page has settled.

**Cost offline** (60 s of 48 kHz stereo noise, release, `cargo test --release -p music-core
-- --ignored _cost --nocapture`, a shared machine with a load average of 40–50):
algorithmic rooms 0.37–0.44 % of one core, Custom with early reflections and 120 ms
pre-delay 0.58 %, Studio / Chamber / Church 0.77 / 1.9 / 2.4 % (the convolver alone 0.33 /
0.77 / 0.94 %), a 6 s impulse file 0.72 % (2048-frame partitions; 12.8 % before the longer
partitions), night mode 0.09 %.

**CPU in the app** (`scripts/perf-macos.sh --no-checks`, release builds of this branch and
of main at `80df7c9`, the "daft punk" song 0 played muted, `--settings` for each stage on;
one run each, the machine shared, so differences under ~1 point are noise):

| Scenario | Idle on Home | Playing, Home | Now Playing open while playing |
|---|---|---|---|
| main, everything off | 0.7 % | 6.4 % | 12.4 % (outlier), 9 fps |
| branch, everything off | 0.9 % | 6.5 % | 2.7 %, 9 fps |
| branch, Custom reverb (3 s, 120 ms, early 60 %) | 1.3 % | 7.2 % | 3.4 %, 9 fps |
| branch, Church (convolution) | 0.7 % | 8.6 % | 5.0 %, 9 fps |
| branch, night mode | 0.9 % | 6.1 % | 3.3 %, 9 fps |
| branch, Church + night mode + EQ Bass | 0.9 % | 10.7 % | 8.2 %, 9 fps |

Binary size: 64,299,184 bytes against 64,099,072 for main at `80df7c9` (+200 KB, which
also includes main's commits merged since; no new dependencies).

**Not verified:** how any of it sounds (BACKLOG M11: by ear), impulse files from real
rooms and at other rates than 48 kHz in the app (only generated rooms and a test WAV),
dragging the curve with a real mouse (a synthetic `@click` on the 4 kHz column set that
band to +12 dB; a drag was not injected), Windows and Linux (CI builds and tests
only).

### Music videos and theater mode

| ![A music video in the artwork slot](docs/screenshots/video-np-split.png) | ![Theater mode with the video](docs/screenshots/video-theater.png) |
|---|---|
| ![Theater mode with the artwork](docs/screenshots/video-theater-artwork.png) | ![Appearance → Music videos](docs/screenshots/video-settings.png) |

Idea from Limusic (GPL-3.0): the playing song's music video in place of the artwork, and a
theater view. The audio stays on the app's own engine (and so keeps the EQ, crossfade,
speed, normalization, casting); the picture is a second, muted stream that follows it.

**Which video** (`video.rs`, per track). A track that *is* a video (OMV / UGC) shows its
own picture. A song (ATV) shows the music video YouTube Music pairs it with: signed-in
`next` responses wrap the row in `playlistPanelVideoWrapperRenderer` with a `counterpart`
arm and a `segmentMap` (the stretches both play: start in the song, start in the video,
length) — `pages.rs` keeps them as `WatchQueue::counterparts`, `Counterpart::video_for`
picks the side, and `video::TimeMap` maps the song's position into the video (gaps under
1.5 s bridged; outside the stretches, e.g. a video's intro, the artwork shows). Anonymous
`next` responses never carry the pair (checked live with WEB_REMIX and ANDROID_MUSIC on
"Instant Crush"), so signed out a song makes no request and keeps its artwork; a track of
unknown type (`@play-id`, library rows) is asked about once, the answer says if it's a
video.

**Fetching** (`WebResolver::resolve_video`). The same client chain as the audio (visionOS,
TV, TV Simply, web, with their PoTokens, `n` / signature solving and ad waits), asking for a
video-only format instead: H.264 (`avc1`) in fragmented MP4, the tallest at or under the
quality cap (360p / 480p / 720p; the shorter side counts for portrait videos), 30 fps
preferred over 60, the lower bitrate, and only formats with `initRange` / `indexRange`. A
video resolve honours the circuit breakers but never trips them, never changes the stream
status and has no preview fallback: a client without a fitting video format says nothing
about its songs. visionOS served every video tried (itag 135, 854×480, 24 fps, ~0.5 Mbit/s
for "Instant Crush"). The player fetches `ftyp` + `moov` and the `sidx` index by byte
range, then one fragment (≈ 5 s, starting with a keyframe) per range request, the next
fragment while the current one decodes; a seek fetches the fragment holding the target.
URLs are renewed 30 s before `expire` and re-resolved once on a 403 / 410
(`video/fetch.rs`), as for the audio.

**Decoding** (`video/decode/`). H.264 is the format every platform decodes without extra
libraries: VideoToolbox on macOS (hardware on every Mac; temporal processing for display
order, output straight into IOSurface-backed `420f` buffers that GPUI's `surface` element
draws through its Metal `CVMetalTextureCache` path, no copy, no sprite atlas); Media
Foundation's H.264 decoder on Windows (`CLSID_MSH264DecoderMFT`, synchronous, NV12 → BGRA
on the CPU into a `RenderImage`, the replaced one dropped from the atlas on the next render);
OpenH264 on Linux (the `openh264` crate, BSD-2-Clause, compiled from Cisco's source: I420 →
BGRA). VP9 / AV1 were left out: VideoToolbox decodes VP9 only through
`VTRegisterSupplementalVideoDecoderIfAvailable` on Macs whose hardware has it and AV1 only on
M3 and later, Media Foundation's VP9 / AV1 decoders are Store extensions, and on Linux they
would mean libvpx / dav1d (C, NASM, meson) builds; YouTube offers H.264 for every music
video up to 1080p. Where a system has no
decoder (Windows N without the Media Feature Pack) the setting hides itself; music-core's
`video` cargo feature (default) leaves all of it out.

**Sync** (`video/sync.rs`, `video/player.rs`). A worker decodes up to 8 frames ahead (16 MB
budget) and sleeps when the queue is full (so a paused video costs nothing). Each render
asks `VideoPlayer::present` for the frame of the audio clock's position (the same
`SmoothClock` the lyrics use, through the `TimeMap`): the newest frame not later than the
clock is shown, the ones it passed are dropped (never shown late), nothing is shown early.
Decoded frames more than 0.6 s ahead of the clock (a seek back) or the newest more than
0.9 s behind (a seek forward, a stall) reposition the decoder at the clock: fetch the
fragment, decode from its keyframe, skip what's before the target; meanwhile the old frame
stays. Paused or buffering, the clock stands and so does the picture. The next render is
asked for when the next frame is due (at most ~30 fps); with no video the setting costs
nothing (no player, no requests): the player only exists while Now Playing or theater
mode is on screen and the window visible, and is dropped when they close (the resolved
URL stays for a reopen; another track or quality drops it).

**Theater mode** (`theater.rs`): over the whole window, no top bar, sidebar or player bar;
the video (contained) or the artwork on its blurred backdrop, the current and next lyric
line over the lower third, and controls (leave, title, video / artwork, progress,
previous / play / next) that fade after 3 s without pointer movement while playing (not
while paused). ⌘⇧T / Ctrl+Shift+T (`toggle_theater`, editable), View → Theater mode, Now
Playing's header button; Esc or ✕ leaves. While it's open neither the shell nor Now
Playing is built.

**Settings.** Appearance → Music videos: *Show music videos in the artwork* (off by
default: a video costs 3–10× the audio's data and keeps a decoder running in an app that is
otherwise light on both), *Video quality* (480p by default: sharp at the artwork's ≤ 400 pt,
half of 720p's bitrate). In profiles (the Minimal / Fast profile turns it off) and the
settings search; Now Playing's camera button switches to the artwork for the session.
Script actions: `@video=on|off`, `@video-session=on|off`, `@video-quality=480p`,
`@video-play=ID` (plays an id as a music video), `@video-status`, `@theater[=on|off]`,
`@theater-move`, `@theater-status`. `scripts/perf-macos.sh --video` measures it.

**Live check** (`cargo run --release -p music-core --example video -- auto "daft punk
instant crush official video"`: resolve, then fetch, decode and present against a
simulated clock with two seeks; nothing shown): visionOS answered in 0.59 s with itag 135
(854×480, 24 fps, `avc1.4D401E`, 10.7 MB for 5:38, 0.52 Mbit/s); the first frame was on
screen 1.07 s after the resolve started (index, one fragment, decode from its keyframe);
then frames landed 2–5 ms after their time, the seek to 1:30 showed its first frame 24 ms
late and the paused seek back to 0:05 the right frame; 365 frames in 17.1 s, 23 dropped
(the catch-up after starting and seeking), 1.5 % of one core for fetching and decoding.

**Measurements** (M4 MacBook Air, 60 Hz, macOS 26.6; release builds of this branch and of
`main` at `cd4c6ec`, both thin LTO; "Instant Crush" official video played muted with
`@play-id`, `MUSIC_ON_TOP=1`, the display kept awake; CPU = process CPU time over seconds
35–50, once the stream, Home and the radio had loaded, two runs each; memory =
`footprint`; the machine was shared with other builds, load average 60–100):

| Session | main | this branch |
|---|---|---|
| Playing, Now Playing closed (setting on) | 2.0 / 1.9 % | 1.7 / 1.7 % |
| Now Playing open, setting off | 3.4 / 3.1 %, 8 renders/s | 3.3 / 3.2 %, 8 renders/s |
| Now Playing open, video (480p) | — | 10.4 / 9.7 %, 31–32 renders/s, ~958 frames shown in 41 s, 11–13 dropped |
| Now Playing open, video at 720p | — | 10.3 / 10.6 %, 942–960 shown, 10–28 dropped |
| Now Playing open, video paused | — | 1.0 / 0.9 % |
| Theater mode, video | — | 4.9 / 5.1 %, 27 renders/s, 961 shown, 9–10 dropped |
| Theater mode, artwork (setting off) | — | 1.6 / 1.7 %, 4 renders/s |

Footprint was 131–193 MB in every session, with no difference between the builds beyond
run-to-run noise (the decoded frames ahead are ≤ 8 IOSurfaces of 0.6 MB at 480p). With the
setting off, or on with Now Playing closed, the branch costs nothing: no lookup, no stream,
no player. The video's cost is mostly drawing, not decoding (hardware decode plus fetching
is ~1.5 % in the example above): each new frame re-renders the window's root view, and Now
Playing's player column with it; theater mode builds far less per frame. Binary size
(macOS arm64 release, stripped): 51,156,400 bytes against main's 50,987,344 (+165 KB,
+0.3 %); VideoToolbox and Media Foundation are system frameworks, OpenH264 adds to the Linux
build only (see the release dry run in the round's report). `scripts/perf-macos.sh --video`
gives the same table (run here too; its default sessions measured the two builds alike
within the load noise).

**Verified** (macOS 26.6, M4, temporary `MUSIC_CONFIG_DIR`, `MUSIC_VOLUME=0.0`,
release builds): the example above; in the app "Instant Crush" (official video) in the split
design's artwork slot at its 16:9 shape and in theater mode with and without the controls
(screenshots, `screenshot` build: GPUI's offscreen renderer draws the `surface` too);
`@video-status` after seeks (repositions counted, frames on time), `@video-session=off`
dropping the player, the setting off creating no player at all; theater mode with the
artwork (a song without a video); `@theater-move` bringing the controls back, Esc leaving.
Unit tests without network: MP4 init / `sidx` / fragment parsing on a fixture clip (B-frames,
3 fragments), every platform decoder on that clip, the player against a local range server
(start, seek forward and back, paused frame, next-frame timing, failure), format selection
on a trimmed player response, the resolver chain for videos (breakers untouched, no preview),
counterpart parsing on a hand-built signed-in `next` response and through a fake server,
the time maps, the A/V sync decisions, URL renewal and re-resolution, theater state, the
setting's defaults. The Media Foundation decoder is clippy-clean for
`x86_64-pc-windows-gnu`; Windows and Linux CI run the decoder and player tests.

**Not verified** songs paired with their video by a real signed-in account (the pair's
parsing is fixture-tested only; anonymous responses have none), a `segmentMap` with an intro
or a break on a real song, Windows and Linux in the app (decoders tested in CI only; BACKLOG
P8), DXVA on Windows (not used), 60 fps-only videos, URL expiry during a video longer than
its URL (~6 h), TV / web clients serving a video (visionOS served every one), theater mode
with a physical pointer, a second display or full screen.

### Player UI round: mini player, gestures, podcasts, spinning record

| ![Mini player: Up next under the bar, ∞ on autoplay songs](docs/screenshots/m11-mini-bar-queue.png) | ![Mini player: Up next on the artwork card's flip side](docs/screenshots/m11-mini-card-flip.png) |
|---|---|
| ![Mini player turntable: tools row, grooves turning](docs/screenshots/m11-mini-turntable-tools.png) | ![Turntable design: ring of bars, the whole record turning](docs/screenshots/m11-np-turntable-ring-spin.png) |
| ![Scroll over the artwork: the volume pill](docs/screenshots/m11-np-volume-pill.png) | ![Lyrics: arrow-key focus and Follow the lyrics](docs/screenshots/m11-np-lyrics-follow.png) |
| ![Lyrics: glow on the line being sung](docs/screenshots/m11-np-line-glow.png) | ![Lyrics loading: the still outline](docs/screenshots/m11-np-lyrics-skeleton.png) |
| ![Split design stacked: cover above the lyrics](docs/screenshots/m11-np-stacked.png) | ![Podcast episode: 15-second skips and speed](docs/screenshots/m11-bar-episode.png) |
| ![Narrow window: the compact bar](docs/screenshots/m11-bar-compact.png) | ![Narrow window: More controls](docs/screenshots/m11-bar-expanded.png) |

BACKLOG M11's player items, after Limusic (GPL-3.0), Zuno (Apache-2.0), refryt (GPL-3.0) and
Deviload (MIT); sources per file in `crates/music-gpui/THIRD_PARTY.md`. Nothing here asks for
frames at rest; every animation follows Animations (Reduced / Off).

* **Mini player** (`mini_player.rs`): a row under the transport with **shuffle, repeat, the
  heart and the volume** (mute button + slider); in the top strip **Up next** and the **pin**.
  Up next is the artwork card's and turntable's flip side (the same window), and a list under
  the bar, compact and lyrics layouts, whose windows grow by 236 pt for it (rows click to
  play, "∞" on autoplay songs). The pin keeps it above other windows (macOS: a floating
  `NSPanel`; Windows: topmost) or opens it as an ordinary window. **Anchored to its corner**:
  any size change (layout, Up next) reopens the window where its nearest screen corner stays
  put — per axis, a window whose centre is in the far half of its display keeps its far edge
  (Limusic's `anchored`; unit-tested). Settings: `now_playing.mini_queue`, `mini_on_top`
  (default on).
* **Now Playing gestures** (`np_extras.rs`): a click on the artwork (the Turntable's record)
  plays / pauses; the wheel over it changes the volume (4 % a notch) with a pill showing the
  level for a second (the cached regions' key carries it, so they redraw only then); the heart
  **pops** after a like (a 340 ms one-shot tween, 1 → 1.32 → 1; capped at 150 ms with
  Reduced, none with Off). **Click the empty space to close** (opt-in): a layer under the
  content closes Now Playing; the header, artwork and titles, controls, lyrics and queue
  `occlude` it (Limusic's `data-np-keep`). **Open Now Playing when playback starts**
  (opt-in, `player_extras.rs`): from nothing playing, another song paused, or a queue that
  ended over 2 s ago — not on a resume or when the queue moves on (unit-tested).
* **Podcasts** (`player_extras.rs`, `components/bar_compact.rs`): an episode gets **−15 s /
  +15 s** beside play (icons drawn for this) and a **speed** menu (0.5–2×, the app's speed) in
  shuffle's place; the skips come before the toggles when the bar is tight. `seek_back` /
  `seek_forward` (⇧⌘← / ⇧⌘→, Ctrl+Shift+← / → elsewhere; editable) jump 15 s in any song.
  **"∞"** marks queue items autoplay appended (the queue panel, the With queue design, the mini
  player's Up next): radio items after the seed of an autoplay run (`RadioState`); a radio you
  start yourself has none.
* **Cover above the lyrics** (`np_extras.rs`): the Split design stacks the artwork, titles,
  progress and transport in a row above the lyrics when Now Playing is about as tall as wide or
  taller (`height ≥ 0.9 × width`; 860 × ~870 on a laptop counts), or always / never
  (`now_playing.portrait`, also in the design menu).
* **Compact bar** (`components/bar_compact.rs`): under 1000 pt the bar collapses (after
  refryt): the song takes the room, previous / play / next sit beside queue, Now Playing,
  mute (an armed sleep timer and a Cast session stay) and **⋯ More controls**; the progress is
  a line along the top (time on hover). More controls shows the full bar (what fits, as
  before) until *Fewer controls* (this session).
* **Lyrics** (`np_lyrics.rs`): after a wheel scroll the list now waits **8 s** (was 3 s,
  Deviload's hold) with a **Follow the lyrics** pill that returns at once; **↑ / ↓** move a
  focus frame over the lines and **Enter** plays from it (`lyrics_line_previous` / `_next` /
  `_play`, bound in the `NowPlaying` context only — no text field there, so plain keys are
  allowed — and editable); a **still outline** of 16 lines while lyrics load (refryt's widths,
  no shimmer); **Glow on the line being sung** (opt-in, `lyrics.line_glow`): eight offset glyph
  copies in the artwork's vivid colour (the accent for grey artwork), lighter in light mode.
* **Ring of bars** (`components/np_visualizer.rs`): with the Now Playing visualizer on (bars),
  the Turntable design draws the 16-band spectrum as 32 bars around the record, mirrored with
  the bass at the top, opacity 0.22 + level × 0.78 (Zuno's site), as GPUI paths (one per
  opacity step) behind the deck; ~20 fps while playing, a still dial once the levels fall.
* **Spin the record** (`turntable.rs`, `now_playing.turntable_spin`: off / grooves / record;
  off by default): 33⅓ rpm while playing, eased over 1.1 s on play / pause, a frame every 50 ms
  at most. *Grooves only* turns an SVG reflection over the grooves (GPUI rotates SVGs at paint
  time: one sprite); *The whole record* also turns the label: the 544 px artwork is
  pre-rendered once per track on a worker thread into 36 round labels 10° apart at the size
  drawn (≤ 320 px; 36 × 320² × 4 B = 14.7 MB, ~0.1 s for the mini player's 142 px, ~0.4 s for
  320 px), swapped as it turns. Frames go when the track or size changes, the design or mini
  layout changes, Now Playing closes or the look is turned off (and are dropped from the
  windows' atlases). Nothing turns while paused, hidden, or with Animations Reduced / Off.
* Scripts (`player_extras_script.rs`): `@np-open-on-play`, `@np-click-empty`,
  `@np-portrait=auto|always|never`, `@lyrics-glow`, `@turntable-spin=off|grooves|record`,
  `@mini-queue`, `@mini-pin`, `@seek-by=SECS`, `@lyrics-line=up|down|play`,
  `@bar-compact=on|off`, `@play-episode=ID[:TITLE]`, `@extras-status`. Settings search finds
  every new row; all strings in the 18 languages (`np_extras.lang`).
  `scripts/smoke-pages.sh` now also opens Now Playing in every design (stacked split, the ring)
  and the mini player with Up next; `scripts/perf-macos.sh --extras` measures the turntables.

**Measured** (release builds, M4 MacBook Air, 60 Hz; this branch and main at `80df7c9`;
offline fixtures and the demo clock, `MUSIC_ON_TOP=1`, CPU over seconds 14–26 while playing,
two interleaved runs; footprint from `@mem` — it varies by ±40 MB between runs here, so the
frames' cost is from their size; the machine ran other agents' builds, load average 45–100):

| Session | main | branch |
|---|---|---|
| Idle on Home, 60–85 s after launch | 0.4 %, no renders | 0.3 %, no renders |
| Now Playing Turntable, spin off | 0.1 / 1.3 %, 5 renders/s | 1.6 / 1.8 %, 5 renders/s |
| … grooves only | — | 4.2 / 4.2 %, 18–19 renders/s |
| … the whole record | — | 4.6 / 2.8 %, 19 renders/s, footprint +28–31 MB over grooves |
| Mini player turntable, spin off | 1.4 / 1.3 %, mini 1 render/s | 1.6 / 1.6 %, mini 1 render/s |
| … grooves only | — | 4.2 / 4.7 %, mini 16–17 renders/s |
| … the whole record | — | 4.2 / 4.5 %, mini 16 renders/s (frames 2.9 MB) |
| Now Playing Split (demo clock) | 2.3 / 2.2 %, 9–10 renders/s | 2.1 / 2.2 %, 9 renders/s |
| Now Playing Split stacked (cover above the lyrics) | — | 2.2 / 1.2 %, 10 renders/s |
| Turntable with the visualizer: ring of bars (live song, muted) | — | 4.1 / 4.2 %, 18 renders/s |
| Big artwork with the visualizer strip (live song, muted) | 7.7 / 5.8 %, 22–23 renders/s | 12.2 / 4.9 %, 60 / 24 renders/s (the first run's stream took long to load: the bar's spinner) |
| Mini player bar (main) / bar with Up next (branch) | 1.3 / 1.2 %, mini 1 render/s | 1.6 / 1.9 %, mini 1–2 renders/s |

Live songs make CPU figures noisy (resolving the stream runs JavaScript for several seconds:
one live "whole record" run read 19–52 % while it did, and a `sample` of that session a few
seconds later found the main thread busy 4 % of the time), so the spin's cost is from the demo
clock. After a pause the spinning record slows down within one second of renders and then nothing
renders (every session above: 0–1 busy second in the 8 s after the pause). The spin's cost is
the window redrawing ~19 times a second (the turned frame itself is one image); the whole
record adds memory, not CPU. That is why both looks are opt-in and the setting says so.

**Verified** (macOS, `MUSIC_SECRET_STORE=file`, temporary `MUSIC_CONFIG_DIR`, `MUSIC_VOLUME=0.0`):
the screenshots above (`screenshot` build; live songs muted for the lyrics, glow, ring and
volume pill — scrolled with `@wheel` over the artwork, 0 → 12 %; fixtures and the demo clock
for the rest; narrow windows by floating the window in the tiling window manager); `@extras-status`
for the arrow keys (focus line 2, Enter cleared it and seeked), the 8 s hold (released at 10 s),
"Open Now Playing when playback starts" (opened on the first play and on another song after a
pause, not on resume or *next*), autoplay marks (5 of 5 radio songs after an episode), the
compact / expanded bar; every design and the mini player's layouts, Up next and pin rendering
without a panic; unit tests: anchoring, `OnPlay`, stacked threshold, compact / episode
layouts, speed labels, label frames (a half-red, half-blue art turned a quarter and half turn),
the spin's ease and stop. **Not verified**: BACKLOG U26.

### Artist and album links

| ![An artist link in the player bar](docs/screenshots/player-bar-artist-link.png) | ![Now Playing's song menu](docs/screenshots/now-playing-song-menu.png) |
|---|---|

* **Where** (`components/entity_links.rs`, `artist_line`): the player bar, every Now
  Playing design (and its queue design's rows), theater mode, the mini player (its
  layouts and "Up next"), the queue panel, song rows everywhere (`TrackRow`: search,
  history, library, playlists, albums, downloads, stats; the album name too while the
  *Album* column is on), quick picks and an album page's artists. "A, B & C" is drawn as
  one link per artist (`music_core::innertube::artist_segments` maps the artist refs onto
  the display string; a row without refs splits it at ", " / " & " / " feat. "), with
  the separators as plain text; links underline on hover. A click goes through
  `navigate_click_with` (page tabs: ⌘ / Ctrl opens a background tab, ⌘⇧ / Ctrl+Shift a
  shown one) and closes Now Playing like any navigation; in the mini player it is
  deferred until that window's event is over and navigates (and raises) the main window.
  Local files link to the library's artist page (`LA:` id). Rows and the bar's info stop
  the click from also playing / opening Now Playing.
* **Menus** (`entity_links::menu_items`, also inside the shared song menu): *Go to
  artist* (one entry per artist, "Go to NAME" when there are several, *Go to podcast*
  for an `MPSP…` show) and *Go to album* (not for episodes). They're in song rows, the
  queue panel, Now Playing's new **⋯** header button and its queue design's rows, the
  player bar's song info (right-click; the rest of the bar keeps the "customize" menu)
  and the mini player (right-click; links only). An entry is enabled when it has an id,
  or can still be looked up (`menu_links`): once a lookup found nothing, it greys out.
* **Missing ids** (`music_core::innertube::links`, `InnerTube::resolve_links`): looked
  up only when a name or entry without one is clicked, on a worker thread. First a
  `next` request for the video alone (its row has the artists' channels and, for a song,
  the album; if YouTube answers with another id, the selected row counts only with the
  same title), then for each artist still missing (up to 4) an artist search whose top
  result must have the same name (case, spacing and " - Topic" ignored), and for an album
  with a name but no id an album search ("album artist"; same title, same artist). The
  names dim meanwhile; the page opens when the answer comes (or a toast says it wasn't
  found). Answers are cached per video id for the session (failures retried after 30 s),
  which is what every surface draws from — nothing reads the app entity while rendering —
  and written into the queue's copies (saved with it) and the library's copy of the song
  (`upsert_track`, only when the library has it), so history and library rows have them
  next time.
* **Script actions** (`links_script.rs`): `@play-bare=N` plays search result N without
  its ids, `@go-artist[=N]` / `@go-album` act as the bar's links, `@links-status` prints
  the playing song's links and the shown page. `scripts/smoke-pages.sh` opens an artist
  and an album page that way (ids looked up through the fixtures: `next_song.json` for
  `khnokW3Mw24`, the Artists / Albums search filters answer `search_artists.json` /
  `search_albums.json`).
* **Checked** (macOS, offline fixtures, `@click`): a real click on a bar artist without an
  id looked it up and opened the page; Now Playing's ⋯ → *Go to Daft Punk* opened it and
  closed Now Playing; the smoke script's lookups (above). The mini player's links and menu
  were only built, not clicked (scripts can't click into the mini window); see BACKLOG U27.
* **Tests:** `links.rs` (segments, the split, merging, applying), `fixture_tests.rs`
  (`next` rows, the search picks, `resolve_links` against a fake server: requests made,
  local files never asking, all-failed is an error), `entity_links.rs` (menu entries'
  enabled states, the cache filling links, id → page).

### Now Playing and mini player elements

| ![Customize this view: the Turntable design's switches](docs/screenshots/npel-customize-turntable.png) | ![Turntable with a heart, shuffle, repeat and volume added](docs/screenshots/npel-turntable-like.png) |
|---|---|
| ![Mini player card, customized: no shuffle / repeat, thumbs down and download added](docs/screenshots/npel-mini-card.png) | ![Settings → Appearance → Now Playing → Elements](docs/screenshots/npel-settings.png) |

"There should be an option to toggle stuff in each of the Now Playing views, like a like
button in the Turntable view." Every Now Playing design and every mini player layout now
has its own set of **elements** to show or hide (`settings/np_elements.rs`), following the
player bar's item switches (`settings/bar_items.rs`).

**Elements** (`NpElement`, key in `settings.json` / scripts): `artist_album` (one element
for the artist and album line, so the clickable names of `feat/entity-links` stay one
switch), `source_line` ("PLAYING FROM …"), `quality_tag` (the header's source tag; also
Immersive's label and Card's format chip), `like`, `dislike`, `shuffle`, `repeat`,
`previous_next`, `seek_bar`, `times`, `volume`, `lyric_line`, `up_next`,
`add_to_playlist`, `download`, and in Now Playing's header `lyrics` and `queue` (new
buttons: the lyrics-first or With queue design until Now Playing closes or the button is
pressed again), `sleep_timer`, `sound`, `cast` (Cast and, once a device is paired, the
devices button), `close`, `song_menu` (the ⋯ song menu: go to artist / album, queue,
playlists); `visualizer` (when "Visualizer in Now Playing" is on). Play /
pause, the title and the artwork are always there; so are the design menu (where Customize
lives), video, theater, full screen and settings in the header, and the mini player's pin.

| View | Default (= what it showed before) | Can be added |
|---|---|---|
| Header, every design | close, quality tag, sleep timer, sound, ⋯ song menu, visualizer | Cast & devices |
| Split (also stacked) | artist, dislike, like, seek bar, times, previous / next, up next | shuffle, repeat, add to playlist, download, volume, playing from, queue button |
| Big artwork | artist, seek bar, times, previous / next, lyric line | like, dislike, shuffle, repeat, add, download, volume, playing from, up next, lyrics / queue buttons |
| Lyrics first | artist, seek bar, times, previous / next | like, dislike, shuffle, repeat, add, download, volume, queue button |
| Immersive | quality label, artist, like, lyric line, seek bar, times, shuffle, previous / next, repeat | dislike, add, download, volume, playing from, up next, lyrics / queue buttons |
| Card | playing from, artist, shuffle, like, seek bar, times + format, previous / next, volume | dislike, repeat, add, download, up next, lyrics / queue buttons |
| Minimal | artist, seek bar (the window's fill), times, previous / next, like | dislike, shuffle, repeat, add, download, volume, playing from, lyrics / queue buttons |
| Editorial | playing from (its album header), artist, previous / next, seek bar, times, like, shuffle, repeat | dislike, add, download, volume, up next, lyrics / queue buttons |
| With queue | artist, like, seek bar, times, previous / next | dislike, shuffle, repeat, add, download, volume, playing from, lyrics button |
| Turntable | artist, lyric line, seek bar, times, previous / next | like, dislike, shuffle, repeat, add, download, volume, playing from, up next, lyrics / queue buttons |
| Mini: bar, card, lyrics, turntable | artist, seek bar, times, previous / next, shuffle, repeat, like, volume, up next, close / main window | dislike, add to playlist, download |
| Mini: compact | the same without times (its progress is the hairline) | the same |

Lines only exist where the design has a spot for them (the sung line in Big artwork,
Immersive and Turntable; "Up next" not in With queue or the lyrics strip); the lyrics button
only where there is no lyrics pane, the queue button everywhere but With queue.

**Defaults = today's look.** `ElementView::defaults` is tested against a table read off the
render code at 2ebf437 (`defaults_are_todays_look`), and the render functions draw each part
only when its element is on, so an untouched design takes the same branches as before.
Checked by pixels: every design (and the stacked split) paused at 0:41 and every mini
player layout, at 1280 × 800 and 860 × 540, rendered offscreen by main (41f669f, and again
after merging main at 2ebf437) and by this branch: identical except the Card's artwork edge
(its pause spring, ~3 k pixels), a hover highlight under the pointer, a pixel column of
Minimal's fill and a few pixels of the tonearm (the frame a second later), and at 1280 × 800
against 2ebf437 the outermost pixel ring of the blurred backdrop (sampling at the image's
edge; the area inside it is identical).

**Layout rule per design** (`np_custom.rs`): a button the design has a spot for goes there
— the heart and thumbs down beside the title in Split, Card, With queue and Turntable (and
before the heart in Immersive and Minimal), Card's shuffle beside the title, Immersive's
shuffle / repeat at the ends of its transport (a hidden one leaves its room, so the
transport stays centred), Editorial's toggles row. The other added buttons line up in **one
extras row**, in the order like, dislike, shuffle, repeat, add to playlist, download, volume
(mute + slider): under the transport in Split, stacked Split, Big artwork, Card, With queue
and Turntable; after the transport in the lyrics strip (in what it leaves beside a 160 pt
progress line); between the titles and the heart in Immersive; before the heart in
Minimal's button row; after the toggles in Editorial. The row never wraps: what doesn't
fit its width goes into a **⋯ More** menu at its end (`fit`, tested from 60 to 720 pt).
"Playing from" goes above the title, "Up next" under the extras row. A customized design on
a short window lets its **artwork give way** (down to 40 pt; the column keeps its width) and
Card also tightens its spacing, so nothing overlaps or leaves the window; untouched designs
keep their usual sizes (several overflowed slightly at 860 × 540 before and still do with
defaults — see BACKLOG B3). The mini player's buttons go in its tools row (after shuffle,
repeat, like; the rest into ⋯), and with the whole tools row hidden its window is 30 pt
shorter (it reopens in place, as for a layout change).

**Where to change it**: Now Playing's design menu → **Customize this view…** opens a panel
under the header with a switch per element of the design picked and *Reset to default*
(Esc, × or a click beside it closes it); the mini player's new **right-click menu** has a
check item per element, *Reset to default* and *Customize in Settings…*; Settings →
Appearance → Now Playing → **Elements** and Mini player → **Elements** have a design /
layout picker (the one in use first) and check boxes. Changes apply at once. Saved per view
as changes from its defaults only (`now_playing.elements.turntable.like = true`;
`now_playing.mini_elements.card`), so older files load as defaults and unknown keys are
dropped; part of profiles and the settings export (tested). Settings search finds both rows
("elements", "customize", "heart", …). 18 locales.

**Cost**: hidden elements aren't built (no element, no listener; the lyric line's wake-ups
only run with it shown; a hidden visualizer drops its view and analyzer); nothing animates
continuously. Cached regions (split column, stacked top, lyrics strip) also key on the
elements and the state of the added buttons, so they redraw when shuffle or the volume
change only when those are shown. **Measured** (`MUSIC_TIMINGS=1`, main window renders / s while playing on the demo clock at
1280 × 800, `MUSIC_ON_TOP=1`, ~10 s per design after 2 s settling; release builds with
`screenshot`; other builds ran on the machine meanwhile):

| Design | main (41f669f) | this branch, defaults | this branch, every element on |
|---|---|---|---|
| Split | 13.4 | 13.8 | 13.3 |
| Big artwork | 9.8 | 9.3 | 9.6 |
| Lyrics first | 14.2 | 13.8 | 13.8 |
| Immersive | 9.3 | 9.6 | 9.4 |
| Card | 12.9 | 12.2 | 12.7 |
| Minimal | 14.6 | 14.4 | 14.6 |
| Editorial | 9.8 | 9.4 | 9.4 |
| With queue | 9.5 | 9.4 | 9.3 |
| Turntable | 9.0 | 9.6 | 9.5 |

Within run-to-run noise (±0.7) everywhere: no new frames, with defaults or with everything
shown.

**Verified**: `@np-bounds` (a probe: the parts of the design on screen record their bounds
while it is on) with every element of every design on at 860 × 540 (the smallest window)
and of every mini player layout: no part overlaps another or leaves its area (the header's
56 pt, the design under it, the mini window); `scripts/smoke-pages.sh` runs this for all
designs (all on, then like / seek bar / times / volume off), the customize panel and the
mini player's menu, and fails on any problem or panic. Unit tests for the defaults, offers,
persistence, the extras row's fit and the probe.

**Script actions** (`np_elements_script.rs`): `@np-elements=DESIGN:like=on;shuffle=off`
(`;` between changes because `,` separates script items; also `all`, `none`, `default`;
`current` for the design in use), `@np-elements-reset=DESIGN|all`,
`@mini-elements=LAYOUT:…`, `@mini-elements-reset=LAYOUT|all`, `@np-elements-status`,
`@np-customize[=off]`, `@mini-menu`, `@np-bounds`.

### Performance round 3: memory, artwork, CPU

Measured first, changed only what helped (BACKLOG F1–F3). Base = `main` at `4f0972f` plus
the measurement hooks below, branch = this round, run interleaved on the same machine.

**New measurement hooks.** `@mem` prints the process's memory (`memory::usage`: footprint
on macOS, private bytes / working set on Windows, resident set / `VmHWM` / anonymous on
Linux) and the artwork cache's decoded size; `scripts/perf-frames.sh` logs it after both
benches, and `--page-art` (`MUSIC_FIXTURE_ART=page`) gives every feed page its own artwork
(~700 images, past the 48 MB budget). The fixtures had shared 17 images, not ~60: the app's
size rewrite (`items::sized_art`) cut the tag off the URLs; tags now go before the size and
fixture tiles come at the size asked for. CI runs both checks on all three OSes (Linux
under Xvfb with Mesa's lavapipe) and also after a failed test step. `@atlas-trim` empties
the sprite atlases (below).

**Where the memory goes (F1, macOS).** Fixture Home at 1200 × 768 pt on a 2x display,
~176 MB footprint (`footprint`, `vmmap`): three window drawables of 14 MB each
(`CAMetalLayer`, GPUI keeps `maximumDrawableCount` 3), a path texture as large as the
window (14 MB, while paths draw), the sprite atlas in 4 MB textures (1024² BGRA; ~30 MB for
60 card images), GPUI's decoded CPU copy of every image drawn (as large as its tile), the
rest malloc and code. Renderers: Metal on macOS, DirectX 11 on Windows (WARP on the CI
runner, so textures count as private bytes there), wgpu (Vulkan, else GL) on Linux. All
three use etagere's `BucketedAtlasAllocator`, which reuses a freed tile's space only once
every tile in its bucket is gone.

**Findings and changes.**

* **The atlas grew with every song while Now Playing was open**: +94 to +106 MB of
  `IOAccelerator (graphics)` over 30 songs (`@next` every 2.5 s, real network, muted), the
  footprint 186 → 301–318 MB. Part was ours (a dropped track's blurred backdrop and glows,
  `RenderImage`s, were never dropped from the atlas: ~12 MB of it), most the allocator: the
  544 px art, 320 px backdrop and small thumbnails of each song took fresh space while freed
  tiles stayed unusable. Now `ArtworkCache::trim_atlas` drops every image the app knows
  (cached artwork it handed out, backdrops and glows) from every window's atlas after 16 MB
  of new uploads, at most every 10 s, and redraws the windows without reusing cached views,
  so what is on screen is uploaded again (decoded copies stay; a draw right after a trim
  costs ~2–3 ms more on an M4). Same test: atlas 26.7 → 19.0 MB, footprint 127 → 131 MB.
  Requesting the hi-res art at 512 px (four fit in a texture instead of one) alone changed
  nothing measurable and was dropped.
* **Fast scrolls through more artwork than the budget** (F3): images looked up within
  `KEEP_RECENT` are never evicted, and at 3 s a fast scroll kept ~700 images (270 MB
  decoded). Now 1 s. Fixture Home with per-page artwork, M4 (load 2–3): peak footprint
  574 / 613 → 367 / 365 MB, after the end bench 229 / 231 → 152 / 153 MB, draws unchanged
  (1.8–3.5 ms). The 1.8x slower end-of-feed draw on Windows no longer reproduces on any
  runner (0.97x Windows and macOS, 0.74x Linux before this round), so the per-page run is
  now a CI gate too.
* **Artwork fetched at the size it is shown**: YouTube's image servers scale to any size, so
  `artwork()` asks for at most the shown size at the main window's scale (sizes 64–768 in
  steps, never more than the caller asked): a 160 pt card fetches 160 px at 1x instead of
  320, a 44 pt row 96 px at 2x instead of 120. Nothing changes for cards on a 2x Mac.
* **Linux keeps freed memory** (glibc): after the per-page scroll the runner's process kept
  427 MB anonymous with 48 MB of artwork cached. `malloc_trim` now runs 2 s after a burst
  of evictions.
* A replaced lyrics-card preview is dropped from the atlas (same mechanism as the
  backdrops; not measured: the scripted card run drew no preview).

**CI** (fixture Home; near the top → end of the feed; memory after each bench):

One app run per runner and check, before (`aa33c46`, run 41237119579) → after (run
41243537213). The runners draw at 1x, so the cards' artwork is fetched at 160 px: the cache
holds the 60 default images in 5.9 MiB instead of 23.4, and 491 instead of 122 of the
per-page images in the 48 MB budget.

| Runner | Default artwork: draw p50 | memory near the top / at the end | Per-page artwork: draw p50 | memory at the end (peak) |
|---|---|---|---|---|
| `windows-2022` (WARP), private bytes | 10.0 → 8.2 ms ⇒ 7.4 → 6.2 ms | 104 / 113 ⇒ 68 / 73 MiB | 7.1 → 6.9 ms ⇒ 7.0 → 6.1 ms | 184 (working set peak 736) ⇒ 129 (205) MiB |
| `macos-15` (VM), footprint | 5.8 → 5.8 ms ⇒ 7.2 → 5.5 ms | 82 / 88 ⇒ 49 / 51 MiB | 6.6 → 6.4 ms ⇒ 7.3 → 5.9 ms | 120 (549) ⇒ 68 (118) MiB |
| `ubuntu-24.04` (Xvfb, lavapipe), resident | 4.8 → 3.3 ms ⇒ 5.1 → 3.4 ms | 299 / 310 ⇒ 250 / 262 MiB | 4.4 → 3.2 ms ⇒ 4.8 → 3.4 ms | 713 (936), anonymous 427 ⇒ 352 (415), anonymous 136 MiB |

(⇒ separates before and after; → is near the top → end of the feed.) Draw times stay within
the runners' noise; all ratios 0.67–0.97x. Linux keeps the lavapipe textures in the
process's own memory, Windows' WARP too, so their figures include what a GPU would hold.

**Not done** (BACKLOG F1, F4–F6): two drawables instead of three (14 MB per window; could
make frames uneven at 120 Hz), dropping GPUI's decoded copy once uploaded (needs GPUI),
decoding `i.ytimg.com` thumbnails and local covers at the shown size (they can't be resized
by the server: 0.9–1.2 MB decoded each), skipping queued downloads that scrolled out of
view (can't be measured offline), backing off the 250 ms poll while idle. Raising the budget
with system memory wasn't tried: memory was the cost, not frame time. Evicting by distance
from the viewport is what the LRU already does here (sections far off screen aren't built,
so their images aren't looked up); the shorter `KEEP_RECENT` is the part that mattered.

**CPU with the screen awake (F2).** The display was on and unlocked (`pmset -g
assertions`: user active; no `CGSSessionScreenIsLocked`), all runs under `caffeinate -d`,
window on top (`MUSIC_ON_TOP=1`). Frames still stopped whenever the user's own full-screen
apps covered it, so every run counted renders (`MUSIC_TIMINGS`) and runs with fewer than 12
of 15 seconds with frames were thrown away. M4 MacBook Air, 60 Hz, release, "Instant Crush"
(word-synced) seeked to 1:10, muted, CPU over seconds 20–35 (`ps`), load average 2–70:

| Scenario | % of one core | renders/s |
|---|---|---|
| Idle on Home | 0.8–0.9 | none (nothing changes) |
| Playing, Home (default bar) | 1.8–2.0 | ~1 |
| Now Playing · Split · blur · Karaoke | 7.5–11.9 | 61 (words swept) |
| Lyrics first (strip region included) | 7.2–11.1 | 60–61 |
| Lyrics first · glow · Apple | 9.8–9.9 | 61 |
| Big artwork / Immersive / Editorial | 2.3–2.6 | 5 |
| Card / Minimal / With queue / Turntable | 1.3 / 2.0 / 2.3 / 2.3 | 5 / 8 / 5 / 6 |
| Mini player (Now Playing closed): bar / compact / card / lyrics / turntable | 1.6 / 1.9 / 2.1–2.3 / 2.1 / 2.2 | main window ~1 |

Base and branch fall in the same ranges (this round changes nothing on these paths). Against
the Now Playing round (split 11.6, lyrics first · glow · Apple 13.0, big artwork 1.6 at 6
renders/s) the lyrics designs are the same or lower; that round's measurement had the screen
locked for the final build. The Lyrics-first strip is a cached region: its cost is in the
design's row, not separable from the lyrics' own frames. `scripts/perf-macos.sh` (base):
idle 0.7 %, scrolling 61 fps at 60 Hz, Home draw p50 3.0 / 3.3 ms, Now Playing 9 renders/s
at 3.0 %.

### Performance round 4: idle poll, thumbnails, off-screen downloads

BACKLOG F4–F6, measured first, kept what helped. Base = `main` at `80df7c9` plus the
measurement hooks below (`9d20b36`), branch = this round; runs interleaved on an M4
MacBook Air shared with other builds (load average 140–290 throughout, so CPU figures are
noise; counts and memory are not).

**New measurement hooks.** Fixture artwork for `i.ytimg.com` comes at the sizes those
servers send (`hq720.jpg` 1280 × 720, `hqdefault.jpg` 480 × 360, a playlist's
`studio_square_thumbnail.jpg` 544 px; before, every fixture image was 226 px), so video and
playlist thumbnails can be measured offline. `MUSIC_FIXTURE_ART_MS` (`perf-frames.sh
--art-ms`) delays every fixture image as a network would, and CI runs the per-page check
that way too (**perf: frame-time, artwork past the budget arriving late**). `@mem` also
prints the artwork downloads done and skipped; `@hide` hides the app.

**Thumbnails at the size shown (F4).** YouTube's image servers scale album and artist art
to any size (round 3 asks for the shown size), but `i.ytimg.com` serves video and playlist
thumbnails at fixed sizes, and local files' covers are whatever the file holds. These are
now decoded on the fetch threads with the shorter side at the shown size (the window's
scale, the same size steps; cache key `<url>#fit=N`) and cached as the decoded pixels
(`ImageSource::Render`, `Art::Pixels`), with no encoded copy and nothing left for GPUI to
decode; smaller ones (within an eighth) stay files. Per image, decoded:

| Image | Before | After |
|---|---|---|
| `hq720.jpg` (1280 × 720) in a 44 pt row at 2x | 3.5 MiB | 64 KiB (171 × 96) |
| `hqdefault.jpg` / `sddefault.jpg` in a row | 675 KiB / 1.2 MiB | 48 KiB |
| the same in a 160 pt card at 2x | 3.5 MiB (hq720) | 711 KiB (569 × 320) |
| playlist square (544 px) in a card at 2x / 1x | 1.1 MiB | 400 / 100 KiB |
| local cover (1400 px JPEG) in a row | 7.5 MiB | 36 KiB |

Offline run (fixtures; the artist page and Explore with their video shelves, then the
local-files page of 40 songs with 1400 px covers, scrolled; two runs each): the 20 video
thumbnails took 53.7 → 1.2 MiB, the 26 covers 202 → 0.9 MiB. On the local page the cache
held 8–11 covers in 60–82 MiB (over the 48 MiB budget: images on screen are never evicted)
→ 161 images in 46 MiB; footprint peak 404–429 → 207–252 MB, at the end 255–271 → 127–191
MB. Re-encoding the small copy (PNG / JPEG) and letting GPUI decode it was the other option:
it keeps an encoded copy and decodes twice, so it wasn't built.

**The poll backs off while idle (F5).** The app's 250 ms poll (`app.rs`: player state,
media keys, the menu-bar item, scrobbling, Discord, Music Together, hand-off, download
flags) ran four times a second also with nothing playing and the window hidden. Now
(`poll.rs`) it runs every 2 s unless something needs it (playing or loading, a scrub, a
sleep timer, casting, a Music Together session, a queued or running download, the log on
screen, start-up) or the app changed in the last 3 s (any notify of the app, e.g. a click
that starts something). What arrives from outside wakes it at once: media keys (also play /
pause / seek, which go straight to the player), menu-bar clicks (tray-icon's event handlers
instead of its channels) and the hand-off node's events (`handoff::node::set_event_hook`).
The OS reduce-motion check (every 16 polls) is every 4 s. Nothing that is timed while
playing changes: scrobbling, Together sync, the sleep timer and download progress all run
at the full pace.

| Idle on Home, 30 s (`proc_pid_rusage`) | Before | After |
|---|---|---|
| poll runs per second | 4 | 0.5 (+ one per wake: 1–2 in 30 s) |
| interrupt wake-ups per second, hidden (6–7 runs each) | 13.3–15.4, median 13.8 (one 47) | 10.2–13.9, median 11.9 (one 24, one 71) |
| the same, window visible (3 runs each) | 31.6–74.3 | 70.4–71.7 |

`top`'s and `powermetrics`' idle wake-ups need an idle CPU (this machine never had one
during the measurements) and `powermetrics` needs root, so the process's interrupt
wake-ups are reported. A visible window is dominated by GPUI's display link, which runs at
the display's rate whenever the window is visible and not covered, also when nothing is
drawn (60–74 wake-ups a second either way; new BACKLOG F7); the outliers among the hidden
runs look like the same (`@hide` not taking while another app was in front). The process
count is noisy on a loaded machine and the poll is a small part of it; the poll's own
fires are the exact figure. Idle CPU: 0.3–1.1 % of one core either way (load average
150–250, not measurable here).

**Off-screen downloads skipped, cached views pinned (F6).** Downloads run newest first, so a
fast scroll leaves a backlog of images that already went by. A queued download is now
skipped when its turn comes if the image wasn't looked up within 500 ms of the latest
page lookup (relative, so nothing counts as gone while the window sits still; looked up
again, it is queued again). Per-page artwork, fast scroll to the end of Home (two runs
each):

| | Before | After |
|---|---|---|
| images arriving 150 ms late: downloads by the end of the run | 501–545, still downloading ~10 s after the scroll | 174–176 (625–628 skipped), done within 2 s |
| footprint at the end (peak) | 184–186 (255–260) MB | 141–165 (252–261) MB |
| fixtures answering at once: downloads | 744 | 598–637 (109–146 skipped) |
| footprint at the end (peak) | 138 (345–352) MB | 151–152 (314–318) MB |

The mini player, the player bar, Now Playing and the top bar are cached views or other
windows, not looked up with every frame while a page scrolls, so an LRU past the budget can
evict their image (seen as a short reload). Five offline scenarios (paused / playing,
YouTube and Google artwork, mini player open, an animated app-wide look) didn't reproduce
it: the mini player redraws with every finished download, and Now Playing's hi-res copy is
held by the app (never evicted). They now pin the image they show (`Pin`, one each): never
evicted and never skipped, and their lookups don't count as page lookups.

**CI** (fixture Home; memory after each bench). One app run per runner and check, before
(hooks only, `9d20b36`, run 41316233953) ⇒ after (run 41317696596). The new step,
per-page artwork arriving 150 ms late, at the end of the feed:

| Runner | Downloads by the end bench | Memory at the end (peak) | Draw p50 near the top → end |
|---|---|---|---|
| `windows-2022` (WARP), private bytes | 695 ⇒ 136 (664 skipped) | 90.3 (working set peak 118.2) ⇒ 81.5 (101.8) MiB | 5.8 → 5.2 ⇒ 5.0 → 4.7 ms |
| `macos-15` (VM), footprint | 413 ⇒ 150 (645 skipped) | 72.2 (72.4) ⇒ 65.5 (65.5) MiB | 7.1 → 6.3 ⇒ 4.1 → 3.8 ms |
| `ubuntu-24.04` (Xvfb, lavapipe), resident | 588 ⇒ 143 (645 skipped) | 267.0 (277.5) ⇒ 266.0 (266.4) MiB | 6.6 → 4.5 ⇒ 7.8 → 4.6 ms |

With the fixtures answering at once the two existing checks skip nothing on the runners
(all 744 images arrive in time) and stay the same: end of the per-page feed 130.2 ⇒ 129.5 MiB
private (Windows), 68.5 (119.8) ⇒ 68.2 (120.7) MiB footprint (macOS), 347.5 (400.8) ⇒
334.3 (382.3) MiB resident (Linux); draw times within the runners' noise. Home has no
video thumbnails or local covers, so F4 shows in the macOS runs above (the decoded sizes
are the same on every platform: the fetch threads decode with the `image` crate).

### Measurements (app shell round)

macOS arm64, release (thin LTO), demo clock unless noted, sampled 10 s after launch
(`vmmap --summary` physical footprint = Activity Monitor "Memory", plus `ps` RSS);
"before" is the previous commit built from the same tree state, measured back to back:

| Scenario | Footprint before → after | RSS before → after |
|---|---|---|
| Idle, Home, nothing playing | 43.0 → 47.2 MiB (46.6 with `MUSIC_TRAY=0`) | 76 → 103 MiB |
| Search results + playing, bar updating | 50.2 → 54.3 MiB | 87 → 114 MiB |
| Same with real audio (muted) | — | 93 → 120 MiB |

The private memory cost of the shell is ~4 MiB (menu-bar item ~0.6 MiB); the larger RSS
step is mostly shared, clean pages (more of the 23.8 MiB binary, AppKit menus / status
item). Release binary 24,952,976 B (23.8 MiB, +1.2 MiB). Incremental release rebuild of
the crate: ~1.5 min; the `screenshot` build is separate (~3 min incremental).

**Not measured this round: CPU.** The machine's screen was locked for the whole session
(`CGSSessionScreenIsLocked`), so macOS delivered no display-link frames: `MUSIC_TIMINGS`
printed no renders, and every scenario sampled 0.0 % CPU (with audio too, i.e. the
process was throttled). Animation CPU therefore can't be compared to the previous
17–20 % from here. The Now Playing render path is unchanged (the shell isn't built while
the screen covers the window, frames are only requested while something moves), and the
browse UI renders only on the 250 ms poll or input; re-run the scenarios below with an
unlocked screen to confirm.

**Verified (synthetic input through GPUI's normal dispatch, `@key` / `@click` / `@rclick`):**
Space play/pause (and Space typed into the focused search field is text, not a toggle),
⌘→/⌘← next/previous-restart, ⌘↑/⌘↓ volume, ⌘L/Esc Now Playing, ⌘[ back, mouse back /
forward buttons, ⌥⌘Q queue panel, ⇧⌘M mini player open/close (repeatedly), ⌘1 Home,
⌘F + typing → search page, ⌘S/⌘R saved to settings, sidebar click, track-row click plays,
right click opens the context menu (per-artist "Go to …" entries). Queue move/remove/
clear, shuffle off restoring the order, repeat persisted, window frame restored without
drift. **Real device (muted):** search → autoplay, EQ preset changes while playing, seek
0→30→0 s, previous restarts, Discord switch + id saved, Last.fm key/secret flow, preview
end (`Ended` at 59.9 s) → next track loads and plays.

**Not verified:** physical mouse/keyboard and drag-and-drop in the queue panel (no
synthetic drag), clicking the menu-bar item (it is created; its commands go through the
same methods as the bar), the macOS menu bar itself (same actions as the shortcuts),
⌘, via script (a comma can't be written in `MUSIC_SCRIPT`), the mini player staying above
other apps (`setHidesOnDeactivate:` is called; not observable with a locked screen),
Linux/Windows.

### Measurements (previous round: queue, media controls, EQ, scrobbling)

macOS arm64, 60 Hz, release (thin LTO), `ps -o %cpu=,rss=` once a second for 20 s after an 8 s
warm-up, `MUSIC_QUERY="daft punk instant crush"`:

| Scenario | CPU % min / avg / max | RSS MiB min / avg / max |
|---|---|---|
| Now Playing animating, demo clock (`MUSIC_AUTOOPEN=1 MUSIC_DEMO_CLOCK=1`) | 11.2 / 17.7 / 23.1 | 110.9 / 112.4 / 113.4 |
| same, second run | 11.1 / 19.0 / 23.2 | 110.5 / 111.4 / 112.2 |
| Now Playing animating, **real audio, muted** (`MUSIC_VOLUME=0.0`) | 14.6 / 19.8 / 22.9 | 115.4 / 115.5 / 115.5 |
| Browse UI, real audio playing (muted), bar updating | 0.7 / 2.0 / 3.4 | 111.2 |
| Idle, nothing playing, window focused (caret blinking) | 0.2 / 0.7 / 1.5 | 87.5 / 87.6 / 87.6 |

61–62 renders/s with a worst frame gap of 17.7 ms while animating — unchanged from the lyrics
round (17.3 % / 16.8 % CPU then). RSS while playing is ~6–10 MiB higher than that round's
~102–106 MiB (media controls with artwork, scrobble/Discord/settings code); idle is lower
(88 vs 99 MiB). Release binary 23,661,248 B (22.6 MiB, +0.8 MiB). Incremental release rebuild
after touching the crate: 32–42 s here. The dependency graph grew by 17 crates (keyring + its
stores, `directories`).

**Real-device check** (`Player::new` works on this machine; always `MUSIC_VOLUME=0.0`, nothing
audible): position advances, seek 0→30 s and back works, rapid EQ changes (Bass → Treble → off
→ Loudness) during playback cause no errors, "previous" at 5 s restarts, and when a ~60 s
preview reaches its end (`Ended` at 59.9 s) the next result loads and plays. Seeking *past* a
preview's downloaded data snaps back to ~0 s (music-core decoder behaviour; not handled in the UI).

**Not verified:** real mouse/keyboard input (all interaction went through the script actions,
which call the same handlers as the buttons), OS media keys / Control Center (code path compiles
and registers; no key events could be injected), a complete Last.fm auth or actual scrobbles /
ListenBrainz listens (only the error paths with bogus credentials hit the real APIs), Discord
Rich Presence against a running Discord, Linux and Windows (including the HWND and keychain
backends).

### History: benchmark rounds (condensed)

**Round 1 — search spike.** Search, virtual list, artwork, bar with progress slider, built from
gpui-component almost without custom drawing (one ~800-line file, two trivial compile errors).
Crates: `gpui-component =0.8.1`, `gpui-kit-assets =0.8.1` and the GPUI snapshot it pins,
`gpui-pre =0.3.10` + `gpui-pre-platform =0.3.10` (aliased `gpui` / `gpui_platform`; features
`font-kit` — needed for glyphs on macOS —, `runtime_shaders` — no full Xcode —, `wayland`,
`x11`). Measured: 20.9 MiB binary, ≈10–11 min clean build (427 crates), idle RSS ≈88 MiB,
≈102 MiB with 20 results, 0.3–1 % CPU idle. Hard: confusing crate topology (the platform crate
and `runtime_shaders` only show up in `gpui-base`'s manifest), no examples in the tarballs,
build cost, `Slider` exposes no dragging state, `render_to_image` needs `test-support`.

**Round 2 — Now Playing & lyrics.** Slide-up screen with blurred backdrop (CPU blur, 4.5–14 ms
per track, cross-fade), artwork scaled with GPUI's `with_spring`, play/pause icon morph via
`svg().with_transformation`, LRCLIB lyrics as a custom `KaraokeLine` element (`shape_text` +
`paint_glyph` + `with_content_mask`: partial-word sweep with a 10-slice soft edge that survives
wrapping, sung words lift, inactive lines painted at 0.9 scale), Apple-Music-style staggered
scrolling from `ScrollHandle` child bounds, `SmoothClock` extrapolating the 250 ms polls, frames
requested only while something moves, `inactive_frame_interval: None` to avoid GPUI's 30 fps
throttle for unfocused windows. Measured 17.3 / 16.8 % avg CPU at 61.6 renders/s (worst gap
17.8 ms), ~102–106 MiB, 0–1 % idle. Learned: blocking work on GPUI's background executor
starves (artwork downloads delayed LRCLIB by >15 s → dedicated threads); value tweens readable
from state need a helper (`anim.rs`). Missing for an ArchiveTune-grade port: transforms on any
subtree, layer opacity, blur/backdrop filters, alpha/gradient masks, gradient text, shared
element transitions, a pausable animation clock, a documented non-blocking HTTP/image pipeline.
Screenshots: [karaoke sweep](docs/screenshots/gpui-karaoke-sweep-zoom.png),
[backdrop](docs/screenshots/gpui-now-playing-backdrop.png),
[open transition](docs/screenshots/gpui-now-playing-transition.png),
[pause/close](docs/screenshots/gpui-now-playing-pause-close.png).

**Round 3 — this one** (queue, media controls, EQ, scrobbling, Discord, persistence, volume).
Easy: `Sheet`, `Switch`, vertical `Slider`, masked `Input` with a reveal toggle and `Button`
selected states covered the settings UI; `Window` implements `raw-window-handle`; extra Lucide
icons can be embedded one by one with `icon_assets!`. Gotchas: `InputState::set_value` doesn't
emit `InputEvent::Change` (programmatic edits must be synced by hand), a vertical `Slider` must be
sized itself (`.h_full()` inside a sized box), not just its parent, and gpui-component's sheet leaves a title-bar gap
unless `Theme::sheet.margin_top` is zeroed. No changes to `music-core`.
