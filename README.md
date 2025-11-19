# passwordgen_gui

A small cross-platform GUI password generator built with Rust and `iced`.

This program provides a simple GUI for generating secure passwords with a conservative set of special characters and a handy "Copy" button which copies the generated password to the OS clipboard.

---

## Features

- GUI built with `iced` (Rust) for a clean, cross-platform interface.
- Slider to choose password length between 8 and 128.
- Checkboxes to include/exclude:
  - Lowercase (a-z)
  - Uppercase (A-Z)
  - Numbers (0-9)
  - Special characters (conservative, widely compatible)
- Conservative set of special characters by default: `!@#$%&*()-_=+[]{};:,.?/|~^`.
- "Generate" button to create a random password that guarantees at least one character from each selected class.
- "Copy" button to copy the generated password into the system clipboard.
- Green text input appearance for generated password (visual confirmation when a password exists).

---

## Cross-platform clipboard behaviour

The `try_copy_to_clipboard` function in `src/main.rs` attempts to copy to the system clipboard using a prioritized approach so users don't need to install anything on many platforms. Short summary:

- Windows

  - Primary: `arboard` crate (native API). This usually just works and requires no external tools.
  - Fallback: `clip` (built-in Windows command) — no install needed on modern Windows.

- macOS

  - Fallback: `pbcopy` (system-provided) — no install needed.

- Linux
  - Wayland: tries `wl-copy` (package `wl-clipboard`).
  - X11: tries `xclip` then `xsel`.
  - If your desktop is Wayland or X11 and no clipboard utilities are installed, you might see an error — the README includes a short install section below.

Where to find code: `src/main.rs` contains the function `try_copy_to_clipboard(text: &str)` which implements the logic and fallbacks.

---

## Building and running

You need Rust + Cargo installed. Recommended: Install from https://rustup.rs (common on Windows/macOS/Linux).

Minimum steps (development build):

```powershell
# on Windows Powershell
cargo build
cargo run
```

or just:

```powershell
cargo run
```

Release build (optimized):

```powershell
cargo run --release
```

Notes:

- Building will fetch dependencies listed in `Cargo.toml`: `iced`, `rand`, and `arboard`.
- Tested locally with `cargo build` / `cargo run` on Windows.

---

## Installing clipboard helpers (Linux)

If the Copy button says "No clipboard helper found" or copy fails, install one of the clipboard helpers:

- Debian / Ubuntu (X11):

```bash
sudo apt install xclip xsel
```

- For Wayland users (wl-copy):

```bash
# Ubuntu (flavor and version- dependent) or most distros
sudo apt install wl-clipboard
# OR use your distro package manager, e.g. yum/dnf/pacman
```

If using Wayland and you have `xclip`/`xsel` only, they may not work with Wayland's native clipboard. `wl-copy` is recommended if on Wayland.

macOS: `pbcopy` is provided by the system and should work out-of-the-box.

Windows: no extra steps are usually required — `arboard` will try the native APIs and fall back to `clip` if needed.

---

## How password generation works

- The length is chosen by the user via a slider; it is clamped between 8 and 128.
- For each selected character class a character is guaranteed to appear at least once (this ensures password complexity when boxes are selected).
- Remaining characters are chosen randomly from the union of the selected classes.
- Result is shuffled and presented in the output field.

This logic lives inside `PasswordGenerator::generate_password` in `src/main.rs`.

---

## UI behavior

- Slider shows numeric value of selected length.
- Checkboxes toggle which character classes are included.
- When a password is generated, the output field is styled with a green background to make it obvious that a password exists.
- Messages (e.g., "Copied to clipboard!", or copy errors) display below the output.

---

## Troubleshooting & debugging

- Copy fails on Linux: ensure the appropriate helper is installed — `wl-copy`, `xclip`, or `xsel` depending on your environment.
- Windows clipboard failing: `arboard` will show reasons on failure; check console output for errors.
- Nothing was generated: Check that at least one character class is selected. The program returns an error if none are chosen.

If you want to log the clipboard error in the GUI rather than console, you can show the error string returned from `try_copy_to_clipboard` in the UI (the app already displays returned error messages in the message area).

---

## Contribution & improvements

- If you prefer not to depend on external helper programs on Linux, we can switch to using `arboard` on Linux/macOS too — it uses native APIs when possible and removes some tooling needs. However, some distributions require additional native libs to access the system clipboard; test on your target Linux distribution.
- Consider adding a setting to automatically copy to clipboard on generation.
- Add unit tests for `generate_password`.

---

## License

This project is MIT licensed — see `Cargo.toml` for the declared license.

---

### Developer notes

- Interesting symbols and functions to review:
  - `try_copy_to_clipboard` in `src/main.rs` (clipboard logic)
  - `PasswordGenerator::generate_password` in `src/main.rs` (password creation)
  - GUI elements and styling using `iced` in `src/main.rs`

If you'd like, I can add cross-platform tests for the clipboard or integrate `arboard` for all platforms to remove reliance on `xclip`/`wl-copy`/`xsel`.
