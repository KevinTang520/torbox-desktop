# TorBox Desktop

An unofficial Windows 11 desktop client for TorBox. Manage torrents, WebDL and Usenet tasks, check caches, monitor transfer activity, copy download links and open files with a configured player or aria2.

## Windows x64 Beta

[Download 0.2.1 Beta](https://github.com/KevinTang520/torbox-desktop/releases/tag/v0.2.1-beta)

- **Portable** — Open the executable directly on a Windows 11 PC with WebView2.
- **Setup** — Install for the current Windows user and add a Start menu shortcut.

These builds are unsigned. SHA-256 checksums are listed in the release notes.

## Run

Download the portable executable or the current-user NSIS installer from the release. Microsoft Edge WebView2 Runtime is required. Open Settings, enter your own TorBox API key, select Verify & Save Key. The app verifies the key with TorBox before replacing an existing binding. Test Connection rechecks the saved key and retrieves usage statistics.

The credential is stored in Windows Credential Manager for the current Windows user on the local machine. This client binds the saved credential to the executable instance. Copying or replacing the portable executable, reinstalling, or switching to a different build can require binding again. Normal restarts of the same copy retain the binding. Disconnect deletes the local credential. To revoke the token on the server, use your TorBox account. Programs running under your Windows account are within the local trust boundary. Signed download links on the clipboard and links passed to external tools should be treated as sensitive.

## Build on Windows x64

Install Node.js LTS, stable Rust with the x86_64-pc-windows-msvc target, Visual Studio C++ Build Tools, a Windows SDK and WebView2. From the repository root:

```powershell
npm ci
npm run tauri dev
```

Quit the running app from the tray before building. Run `npm run tauri build` to create the NSIS installer under `src-tauri/target/release/bundle/nsis/` and update `TorBox Desktop.exe` in the repository root. The root executable is replaced only after the release build succeeds. For a portable-only release use `npm run tauri build -- --no-bundle`.

For API development, save the official https://api.torbox.app/openapi.json as openapi.json in the repository root. This specification identifies its license as Proprietary and is excluded from Git. The desktop client can build and run without the specification file. Run `node scripts/inspect-api.mjs` for the relevant endpoint summaries.

The NSIS installer template is adapted from Tauri CLI 2.13.1. Its upstream MIT license is included in src-tauri/windows/LICENSE-tauri-MIT.txt.

## License

MIT. See [LICENSE](LICENSE). TorBox Desktop is a community client and is not affiliated with TorBox.
