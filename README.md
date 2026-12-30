# TorBox Desktop

An unofficial Windows 11 desktop client for TorBox. Manage torrents, WebDL and Usenet tasks, check caches, monitor transfer activity, copy download links and open files with a configured player or aria2.

## Windows x64 Beta

[Download 0.3.0 Beta](https://github.com/KevinTang520/torbox-desktop/releases/tag/v0.3.0-beta)

- **Portable** — Open the executable directly on a Windows 11 PC with WebView2.
- **Setup** — Install for the current Windows user and add a Start menu shortcut.

## Updates

Open **Settings → Check for Updates** to look for newer stable or Beta versions on GitHub. **Update & Restart** downloads the matching Windows x64 package and verifies the release signature and SHA-256 before applying it. Save pending preference edits first. Portable updates require write access to the executable folder. Installed updates use the per-user NSIS installer.

The updater trusts the ECDSA P-256 public key in `src-tauri/update.pub`. The signed `update.json` binds the release tag and the hashes of both Windows downloads. The files do not carry Windows Authenticode signatures. These are separate checks.

The portable app adds a desktop shortcut on first launch. The installer creates one during installation. To recreate a removed shortcut, open **Settings → Create Desktop Shortcut**.

## Run

Download the portable executable or the current-user NSIS installer from the release. Microsoft Edge WebView2 Runtime is required. Open Settings, enter your own TorBox API key, select Verify & Save Key. The app verifies the key with TorBox before replacing an existing binding. Test Connection rechecks the saved key and retrieves usage statistics.

The credential is stored in Windows Credential Manager for the current Windows user on the local machine. This client binds the saved credential to the executable instance. An in-app update authorizes one handoff to the verified replacement at the same path for 30 minutes. Manual replacement, a fresh download or reinstall can require a new binding. Version 0.2.1 predates the update checker. Install 0.3.0 once to enable future in-app updates. Normal restarts of the same copy retain the binding. Disconnect deletes the local credential. To revoke the token on the server, use your TorBox account. Programs running under your Windows account are within the local trust boundary. Signed download links on the clipboard and links passed to external tools should be treated as sensitive.

## Build on Windows x64

Install Node.js LTS, stable Rust with the x86_64-pc-windows-msvc target, Visual Studio C++ Build Tools, a Windows SDK and WebView2. From the repository root:

```powershell
npm ci
npm run tauri dev
```

Quit the running app from the tray before building. Run `npm run tauri build` to create the NSIS installer under `src-tauri/target/release/bundle/nsis/` and update `TorBox Desktop.exe` in the repository root. The root executable is replaced only after the release build succeeds. For a portable-only release use `npm run tauri build -- --no-bundle`.

For API development, save the official https://api.torbox.app/openapi.json as openapi.json in the repository root. This specification identifies its license as Proprietary and is excluded from Git. The desktop client can build and run without the specification file. Run `node scripts/inspect-api.mjs` for the relevant endpoint summaries.

The NSIS installer template is adapted from Tauri CLI 2.13.1. Its upstream MIT license is included in src-tauri/windows/LICENSE-tauri-MIT.txt.

## Publishing a signed Beta

On the signing machine, quit the local app and run the following in PowerShell. The release key stays in the current user’s Windows CNG key store. Only the maintainer with the matching private key can produce updates accepted by this build.

```powershell
$env:TORBOX_SIGN_RELEASE = '1'
try { npm run tauri build } finally { Remove-Item Env:TORBOX_SIGN_RELEASE }
```

Use tag `vX.Y.Z-beta` and upload `update.json` from the release directory, `TorBox-Desktop-X.Y.Z-x64-portable.exe` and `TorBox-Desktop-X.Y.Z-x64-setup.exe` as release assets. Increment the numeric version for each release. For a fork, replace the repository identifier, application identifier, credential namespace, signing key and pinned public key before distribution.

## License

MIT. See [LICENSE](LICENSE). TorBox Desktop is a community client and is not affiliated with TorBox.
