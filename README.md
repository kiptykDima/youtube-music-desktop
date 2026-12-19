<p align="center">
  <img src="icons/128x128@2x.png" width="128" alt="">
</p>

<h1 align="center">Youtube Music Desktop</h1>

<p align="center">
  Unofficial, lightweight desktop client for YouTube Music — Windows, macOS and Linux.<br>
  Built with Rust + <a href="https://tauri.app">Tauri</a> on the system WebView instead of a bundled Chrome.
</p>

> **Disclaimer:** this is an independent open-source project. It is not affiliated with,
> endorsed by, or sponsored by Google LLC or YouTube. "YouTube" and "YouTube Music" are
> trademarks of Google LLC. The app simply opens `music.youtube.com` in a native window;
> it does not download, modify or redistribute any content.

## Features

- **Small and light**: ~3 MB app, ~1 MB installer, no bundled browser. Uses WebView2 on Windows, WKWebView on macOS, WebKitGTK on Linux.
- **Full YouTube Music**: sign in with your Google account; Premium, playlists, lyrics and recommendations all work as on the website.
- **Tray / menu bar**: closing the window hides it and the music keeps playing. Tray menu has play/pause, next and previous.
- **Media keys**: play/pause, next, previous.
- **Uses less memory while hidden** (Windows): the WebView is asked to release memory when the window is in the tray.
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

## Releasing

Push a version tag and GitHub Actions builds installers for all platforms into a draft release:

```sh
git tag v1.0.1
git push origin v1.0.1
```

Then review the draft on the Releases page and publish it.

## License

[MIT](LICENSE)
