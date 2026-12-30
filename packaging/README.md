# Packaging

- `icons/apple2-rust*`: renders of `assets/ui/app-icon.svg`, the program's icon.
- `make_icons.py <AppleWin/resource>`: regenerates `icons/disk*` (PNG 16..512, `.ico`, `.icns`) from AppleWin's `DISK.ICO`. The original only has 16/32 px frames, so larger sizes are nearest-neighbour upscales.
- `package.sh <linux|windows|macos> <version> <bindir>`: builds `dist/apple2-rust-<ver>-<platform>.{tar.gz,zip}`; used by `.github/workflows/release.yml`, GitLab CI and `instalar.sh`. Set `DIST` to write somewhere other than `dist/`. The archive carries `LICENSE`, both READMEs and the disks of `assets/disks`.
- `windows/apple2-rust.manifest`: PerMonitorV2 DPI awareness, long paths; embedded by `crates/apple2-rust/build.rs` together with the icon and version info.
- `linux/`: `.desktop`, shared-mime-info XML, `install.sh` (user-level install, shipped inside the Linux archive).
- [`../instalar.sh`](../instalar.sh): builds from the source tree (or takes a ready archive with `--pacote`) and installs for the current user through `package.sh` and `install.sh`, with menu and desktop icons; `--atualizar` pulls first, `--remover` uninstalls.
- No AppImage: the binary dlopens Vulkan/Wayland/X11/ALSA, which AppImage bundling handles badly.
- `macos/Info.plist.in`: bundle `io.github.chicofigueiredo.appleii-rust` with disk-image document types. `CFBundleVersion` and `CFBundleShortVersionString` get the numeric part of the version (`0.2.0` for `0.2.0-rc.1`; Apple accepts only 1 to 3 integers); the full version is in `AppleIIRustFullVersion`. The app is ad-hoc signed (`codesign -s -`), not notarized: first launch needs right-click > Open.

Windows release builds of `apple2-rust.exe` use the GUI subsystem (no console window). The zip also carries `apple2-rust.com` (the `apple2-rust-console` binary, console subsystem): typed in cmd/PowerShell it is found first, so output can be redirected and the shell waits for it.

Cutting a release: bump `[workspace.package] version` in the root `Cargo.toml`, open a PR to `main` titled with `[release]` (by the repo owner) and merge it; the workflow tags `v<version>` on the merge commit and publishes. Dry run: Actions > Release > Run workflow (artifacts only, no GitHub release).
