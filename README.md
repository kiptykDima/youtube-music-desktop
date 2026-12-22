<p align="center">
  <img src="icons/128x128@2x.png" width="128" alt="">
</p>

<h1 align="center">Youtube Music Desktop</h1>

<h3 align="center">Your music shouldn't need a whole browser.</h3>

<p align="center">
  On a computer, YouTube Music runs inside a web browser, whether that's Chrome, Edge, Firefox or Opera,
  and the browser can easily take <b>1.5–2 GB of RAM</b> just to play songs in the background. <b>Youtube Music Desktop</b> is a native app of about 3 MB that gives you
  the same YouTube Music, with your account, Premium, playlists and lyrics, without keeping a browser open.
</p>

<p align="center">
  ⚡ <b>3× less RAM</b> than the Chrome PWA &nbsp;·&nbsp;
  📦 <b>2 MB</b> installer &nbsp;·&nbsp;
  🚀 window opens in <b>0.3 s</b> &nbsp;·&nbsp;
  🎧 keeps playing from the tray &nbsp;·&nbsp;
  ⌨️ media keys
</p>

<p align="center">
  <a href="../../releases/latest"><img src="https://img.shields.io/github/v/release/kiptykDima/youtube-music-desktop?label=Download&style=for-the-badge&color=e53935" alt="Download"></a>
  <img src="https://img.shields.io/badge/Windows%20%7C%20macOS%20%7C%20Linux-555?style=for-the-badge" alt="Windows | macOS | Linux">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/kiptykDima/youtube-music-desktop?style=for-the-badge" alt="MIT license"></a>
</p>

<p align="center">
  <sub>Unofficial open-source client, built with Rust + <a href="https://tauri.app">Tauri</a> on the system WebView instead of a bundled Chrome.</sub>
</p>

> **Disclaimer:** this is an independent open-source project. It is not affiliated with,
> endorsed by, or sponsored by Google LLC or YouTube. "YouTube" and "YouTube Music" are
> trademarks of Google LLC. The app simply opens `music.youtube.com` in a native window;
> it does not download, modify or redistribute any content.

## Performance

Compared with the official YouTube Music PWA (installed from Chrome) and [Pear Desktop](https://github.com/pear-devs/pear-desktop) (Electron), on the same PC at the same time.

**Idle**: each app started from a closed state, left on the home page for 45 s, then sampled for 30 s.

| | **Youtube Music Desktop** | YouTube Music PWA (Chrome) | Pear Desktop 3.12.1 |
|---|---|---|---|
| Time until the window appears | **0.3 s** | 1.4 s | 31 s ¹ |
| Memory (private) | **411 MB** | 1409 MB ² | 1188 MB |
| CPU | **0.3 %** | 1.6 % | 10.7 % |
| Processes | 9 | 17 | 6 |

**Playing music**: the same track playing in all three apps at once, sampled for 2 minutes.

| | **Youtube Music Desktop** | YouTube Music PWA (Chrome) | Pear Desktop 3.12.1 |
|---|---|---|---|
| Memory (private) | **489 MB** | 1494 MB ² | 783 MB |
| CPU | 0.71 % | **0.47 %** | 7.47 % |
| Processes | 10 | 20 | 7 |

**Size on disk**

| | **Youtube Music Desktop** | YouTube Music PWA (Chrome) | Pear Desktop 3.12.1 |
|---|---|---|---|
| Download | **1.9 MB** | needs Chrome | 227 MB (portable) |
| Installed | **3.3 MB** ³ | 532 MB (Chrome) | 399 MB (unpacked) |

¹ The portable build of Pear unpacks itself on every launch; the installed version starts faster.
² Includes the Chrome extensions installed in the test profile: 549 MB idle and 436 MB while playing. Without extensions the PWA uses about 860 MB idle and 1060 MB while playing.
³ The browser engine is not counted: WebView2 is already part of Windows 10/11, macOS has WKWebView built in.

Test PC: Intel Core i5-4460, 16 GB RAM, Windows 10 Pro 22H2, WebView2 159, Chrome 159. Memory is the sum of private bytes of every process in the app's process tree; CPU is the share of all CPU cores. The PWA plays music slightly more efficiently than WebView2; the clear difference is memory and size. Results depend on the PC, account and page state. The scripts are in [`bench/`](bench/), so you can run them yourself.

## Features

- **Small and light**: ~3 MB app, ~2 MB installer, no bundled browser. Uses WebView2 on Windows, WKWebView on macOS, WebKitGTK on Linux.
- **Full YouTube Music**: sign in with your Google account; Premium, playlists, lyrics and recommendations all work as on the website.
- **Tray / menu bar**: closing the window sends it to the tray and the music keeps playing. Tray menu has play/pause, next and previous.
- **Media keys**: play/pause, next, previous.
- **Frees memory when you're not looking** (Windows): in the tray, when minimized, and once ~30 s after launch, the WebView releases data it doesn't need right now. In our tests: 325 → 120 MB after minimizing.
- **Automatic updates**: checks GitHub Releases at launch and every 6 hours, asks before installing, and restarts in a few seconds. Updates are signed, so the app installs only official builds. You can also check from the tray menu. Works on Windows, macOS and Linux (AppImage and `.deb`; the `.deb` update asks for your administrator password).
- **Single instance** and **remembers** window size and position.

## Download

Get the installer for your system from [**Releases**](../../releases/latest):

| System | File |
|---|---|
| Windows 10/11 | `Youtube.Music.Desktop_x.y.z_x64-setup.exe` |
| macOS, Apple Silicon (M1–M4) | `Youtube.Music.Desktop_x.y.z_aarch64.dmg` |
| macOS, Intel | `Youtube.Music.Desktop_x.y.z_x64.dmg` |
| Linux | `.AppImage` or `.deb` |

### First launch on macOS

The app is not notarized by Apple (that needs a paid developer account), so macOS will block the first launch:

1. Open the `.dmg` and drag **Youtube Music Desktop** into **Applications**.
2. Open the app. When macOS refuses, go to **System Settings → Privacy & Security** and click **Open Anyway**.
3. If macOS says the app "is damaged", run this in Terminal, then open it again:
   ```sh
   xattr -cr "/Applications/Youtube Music Desktop.app"
   ```

### First launch on Windows

SmartScreen may show "Windows protected your PC". Click **More info → Run anyway**.

## Building from source

Requirements: [Rust](https://rustup.rs) (stable) and [Node.js](https://nodejs.org) 18+, plus the platform tools:

- **Windows**: Visual Studio Build Tools with "Desktop development with C++"
- **macOS**: Xcode Command Line Tools (`xcode-select --install`)
- **Linux**: `libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev patchelf`

```sh
npm install
npm run dev      # run in development mode
npm run build    # build an installer into target/release/bundle/
```

On macOS, `npm run build -- --bundles app,dmg` builds the `.app` and `.dmg`.

Release builds also sign the update files, which needs the project's private key. Without it, build with update files turned off:

```sh
npm run build -- --config "{\"bundle\":{\"createUpdaterArtifacts\":false}}"
```

## Releasing

1. Bump `version` in `Cargo.toml`, `tauri.conf.json` and `package.json`.
2. Push a version tag. GitHub Actions builds and signs installers for all platforms into a draft release, together with the `latest.json` the app reads for updates:
   ```sh
   git tag v1.1.1
   git push origin v1.1.1
   ```
3. Review the draft on the Releases page and publish it. Installed apps pick the update up within 6 hours, or right away from the tray menu.

The signing key lives in the repository secret `TAURI_SIGNING_PRIVATE_KEY`; the matching public key is in `tauri.conf.json`. If the key is lost, installed apps can no longer be updated automatically.

## License

[MIT](LICENSE)
