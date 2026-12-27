<div align="center">

<!-- decor:top -->
<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/sky-banner-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/sky-banner-light.svg" width="100%" alt="night sky"></picture>

<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/divider-dots-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/divider-dots-light.svg" width="100%" alt=""></picture>
<!-- /decor:top -->

<img src="uprun-icon.png" width="160" height="160" style="display: block; margin: 0 auto"/>
<h1>UpRun</h1>
<p>Uptime, battery, CPU and RAM, always a glance away.</p>
<p>A tiny Windows widget with live uptime, battery health, CPU and RAM usage, wrapped in Material 3 Expressive.</p>
</div>
<p align="center">
  <a href="https://github.com/rynekryz/uprun/stargazers"><img src="assets/badges/stars.svg" alt="GitHub stars" height="30"/></a>
  <a href="https://github.com/rynekryz/uprun/tags"><img src="assets/badges/release.svg" alt="Latest release" height="30"/></a>
  <a href="LICENSE"><img src="assets/badges/licencegplv3.svg" alt="Licence GPLv3"/></a>
  <img src="assets/badges/rust.svg" alt="Rust"/>
</p>

<p align="center">
  <a href="https://github.com/rynekryz/uprun/releases"><img src="assets/badges/getgithub.svg" alt="Get it on GitHub" height="56"/></a>
</p>

<div align="center">
<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/divider-sparkles-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/divider-sparkles-light.svg" width="100%" alt=""></picture>
</div>

## Screenshots

<div align="center">
<table width="100%">
<tr>
<td align="center" width="33%">
<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/uprun/main/Screenshots/default-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/uprun/main/Screenshots/default-light.svg" width="100%" alt="UpRun palette: The Void"/></picture>
</td>
<td align="center" width="33%">
<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/uprun/main/Screenshots/strawberry-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/uprun/main/Screenshots/strawberry-light.svg" width="100%" alt="UpRun palette: Strawberry Cupcake"/></picture>
</td>
<td align="center" width="33%">
<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/uprun/main/Screenshots/tomato-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/uprun/main/Screenshots/tomato-light.svg" width="100%" alt="UpRun palette: Tomato Jelly"/></picture>
</td>
</tr>
<tr>
<td align="center" width="33%">
<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/uprun/main/Screenshots/honey-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/uprun/main/Screenshots/honey-light.svg" width="100%" alt="UpRun palette: Honey Amber"/></picture>
</td>
<td align="center" width="33%">
<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/uprun/main/Screenshots/mint-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/uprun/main/Screenshots/mint-light.svg" width="100%" alt="UpRun palette: Mint Breeze"/></picture>
</td>
<td align="center" width="33%">
<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/uprun/main/Screenshots/android-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/uprun/main/Screenshots/android-light.svg" width="100%" alt="UpRun palette: Android Green"/></picture>
</td>
</tr>
<tr>
<td align="center" width="33%">
<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/uprun/main/Screenshots/blueberry-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/uprun/main/Screenshots/blueberry-light.svg" width="100%" alt="UpRun palette: Blueberry Muffin"/></picture>
</td>
<td align="center" width="33%">
<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/uprun/main/Screenshots/amethyst-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/uprun/main/Screenshots/amethyst-light.svg" width="100%" alt="UpRun palette: Amethyst Shard"/></picture>
</td>
<td align="center" width="33%">
<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/uprun/main/Screenshots/coco-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/uprun/main/Screenshots/coco-light.svg" width="100%" alt="UpRun palette: Coco Cream"/></picture>
</td>
</tr>
</table>
</div>

<div align="center">
<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/divider-wave-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/divider-wave-light.svg" width="100%" alt=""></picture>
</div>

## Features

- Live uptime with days, hours, minutes and seconds, zeroes included from the start
- Rolling digits on every tick, clock style
- Nine Material 3 Expressive palettes, all generated from one seed
- Click a palette to switch, click it again to flip between light and dark, over and over
- Battery percent, health, charging state, and time to full or remaining
- Wavy progress bar while charging, straight when on battery
- Battery info straight from Windows SetupAPI, with `GetSystemPowerStatus` as a fallback
- Live CPU and RAM usage with clean little progress bars
- Fluid bottom-up slide-in when it opens
- Compact floating card with rounded corners and a soft shadow
- Drag it anywhere on the card, close it with the X or Esc
- Remembers your last palette and light/dark mode between launches
- Google Sans Flex included, no font install needed
- Native GPUI window, no Electron and no browser underneath
- Single standalone exe with the C runtime linked in, no installer
- etc.

<div align="center">
<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/divider-dots-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/divider-dots-light.svg" width="100%" alt=""></picture>
</div>

## Technical Stack

- **UI:** GPUI and gpui-material 0.7.1 (Material 3 Expressive)
- **Language:** Rust
- **Windows APIs:** SetupAPI battery IOCTLs, `GetSystemPowerStatus`, `GetSystemTimes`, `GlobalMemoryStatusEx` and `GetTickCount64`
- **Font:** Google Sans Flex
- **Build:** Cargo, with cargo-xwin for cross-compiling and bundled D3D11 shaders

<div align="center">
<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/divider-sparkles-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/divider-sparkles-light.svg" width="100%" alt=""></picture>
</div>

## Building

You'll need Rust 1.85 or newer. Release builds target Windows 10 and 11 on x64 and ARM64.

On Windows with the MSVC toolchain and Windows SDK:

```bash
git clone https://github.com/rynekryz/uprun.git
cd uprun
cargo build --release --target x86_64-pc-windows-msvc
cargo build --release --target aarch64-pc-windows-msvc
```

The exe lands in `target/<target>/release/uprun.exe`.

To cross-compile from Linux, install `cargo-xwin` and LLVM, then point the build at the bundled shaders:

```bash
rustup target add x86_64-pc-windows-msvc aarch64-pc-windows-msvc
cargo install cargo-xwin
GPUI_SHADERS_DIR="$PWD/shaders" cargo xwin build --release --target x86_64-pc-windows-msvc
GPUI_SHADERS_DIR="$PWD/shaders" cargo xwin build --release --target aarch64-pc-windows-msvc
```

The static C runtime is set for both targets in `.cargo/config.toml`, so the exe doesn't need a Visual C++ redistributable. `build.rs` embeds the app icon and Windows version metadata, using `rc.exe` on Windows or `llvm-rc` from LLVM when cross-compiling.

<div align="center">
<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/divider-wave-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/divider-wave-light.svg" width="100%" alt=""></picture>
</div>

## Project Structure

```
UpRun/
├── .cargo/
│   └── config.toml
├── assets/
│   ├── badges/
│   ├── GoogleSansFlex.ttf
│   └── OFL-GoogleSansFlex.txt
├── Screenshots/
├── shaders/
├── src/
│   ├── main.rs
│   └── sys.rs
├── build.rs
├── Cargo.toml
├── Cargo.lock
├── LICENSE
├── README.md
├── uprun-icon.ico
├── uprun-icon.png
└── uprun-icon.svg
```

<div align="center">
<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/divider-dots-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/divider-dots-light.svg" width="100%" alt=""></picture>
</div>

## Credits

Icons and shapes come from Material Symbols and Material 3 Expressive via [gpui-material](https://github.com/wangdiandao/gpui-material). Google Sans Flex is included under the SIL Open Font License 1.1, see [assets/OFL-GoogleSansFlex.txt](assets/OFL-GoogleSansFlex.txt).

## License

Licensed under GPL-3.0. See [LICENSE](LICENSE).

<!-- decor:bottom -->
<div align="center">

<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/divider-wave-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/divider-wave-light.svg" width="100%" alt=""></picture>

<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/sticker-heart-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/sticker-heart-light.svg" width="60" alt="heart"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/sticker-sparkle-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/sticker-sparkle-light.svg" width="60" alt="sparkle"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/sticker-moon-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/sticker-moon-light.svg" width="60" alt="moon"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/sticker-flower-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/sticker-flower-light.svg" width="60" alt="flower"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/sticker-cat-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/sticker-cat-light.svg" width="60" alt="cat"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/sticker-ghost-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/sticker-ghost-light.svg" width="60" alt="ghost"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/sticker-lock-dark.svg"><img src="https://raw.githubusercontent.com/rynekryz/rynekryz/main/pixel-art/sticker-lock-light.svg" width="60" alt="lock"></picture>

</div>
<!-- /decor:bottom -->

<div align="center">
<strong>Made with ♥︎ by Ryne</strong>
</div>
<div align="center">
  <a href="https://discord.gg/YKhWXXhKmC"><img src="assets/badges/discord.svg" alt="Discord"/></a>
  <a href="https://tiktok.com/@rynekryz"><img src="assets/badges/tiktok.svg" alt="TikTok"/></a>
</div>
