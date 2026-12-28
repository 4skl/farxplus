# FARxPlus

A modern tool to manage The Maxis FAR 1a Format Structure, built with Rust and GTK4.

## Requirements to build

Before building the project with Cargo, you must have the native GTK4 development libraries and `pkg-config` installed on your system.

### Windows

Use [MSYS2](https://www.msys2.org/) to install the required **UCRT64** packages. Open the **MSYS2 UCRT64** terminal and run:

```bash
pacman -S --needed mingw-w64-ucrt-x86_64-gtk4 mingw-w64-ucrt-x86_64-rust mingw-w64-ucrt-x86_64-gcc mingw-w64-ucrt-x86_64-pkgconf
```
*Note:* Build natively inside the UCRT64 shell using MSYS2's `cargo` / `rustc` (do not pass `--target x86_64-pc-windows-gnu` or `x86_64-pc-windows-gnullvm`, and keep `/ucrt64/bin` ahead of Windows `rustup` shims on `PATH` so Cargo does not invoke MSVC `link.exe`).

> **Runtime DLLs & GSettings schemas:** GTK4 requires its UCRT64 runtime DLLs and compiled GSettings schemas alongside the executable when running outside MSYS2. Release zips bundle them automatically (including `share/glib-2.0/schemas/gschemas.compiled`). When running a dev build directly on Windows and you see `GLib-GIO-ERROR: No GSettings schemas are installed on the system`, copy the schemas from your MSYS2 sysroot next to the executable:

```powershell
# from a UCRT64 shell, run once next to target\release\FARxPlus.exe

Copy-Item C:\msys64\ucrt64\share\glib-2.0\schemas -Destination target\release\share\glib-2.0 -Recurse
```

### Linux

Depending on your distribution, install the GTK4 development headers and build tools:

- Ubuntu / Debian / Pop!_OS / Linux Mint:
    ```bash
    sudo apt update
    sudo apt install libgtk-4-dev build-essential pkg-config
    ```

- Fedora:
    ```bash
    sudo dnf install gtk4-devel gcc pkgconf-pkg-config
    ```

- Arch Linux / Manjaro:
    ```bash
    sudo pacman -S gtk4 pkgconf base-devel
    ```

### MacOS

Use [Homebrew](https://brew.sh/) to install GTK4 and the `pkg-config` tool:

```bash
brew install gtk4 pkg-config
```

## Building and Running

Once the native dependencies are installed for your OS, you can build and run the application using standard Cargo commands:

```bash
# To run directly in debug mode
cargo run

# To compile a finalized release build
cargo build --release
```