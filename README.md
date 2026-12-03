# GearHop

> **Status:** Work in Progress — actively under development. This README documents the current state of the project and will be updated as new features and gameplay systems are added.

A 2D steampunk-themed game built with **Rust** and **[macroquad](https://crates.io/crates/macroquad)**.

## Screenshot

![GearHop Main Menu](screenshot/main_screen.png)

## Current Features

- **Application & Game Loop (`src/main.rs`, `src/game.rs`)**
  - Fixed `540x960` portrait window titled `GearHop`.
  - Async game loop managing `GameState` transitions (`MainMenu`, `Playing`, `Paused`).
- **Main Menu (`src/screen/mainmenu.rs`)**
  - Scales and centers the menu background (`assets/background/bg_menu.png`) to fill the screen.
  - Displays the current version label (`v1.0.0`) in the top-left corner.
  - Interactive **Play** button that transitions the game state to `Playing`.
- **UI Button Component (`src/ui/button.rs`)**
  - Reusable `Button` struct supporting separate normal and pressed textures.
  - Left-click press state and release-based click detection.
  - Configurable scaling and 9-anchor `SelfAlign` positioning (`TopLeft`, `TopCenter`, `TopRight`, `MiddleLeft`, `MiddleCenter`, `MiddleRight`, `BottomLeft`, `BottomCenter`, `BottomRight`).
- **Prepared Assets (`assets/`)**
  - **Backgrounds:** Menu, base, and seasonal backgrounds (`spring`, `summer`, `autumn`, `winter`).
  - **UI Buttons:** Normal and pressed states for `play`, `pause`, `home`, `refresh`, `jump`, `arrow`, `power`, `speaker`, and `muted`.
  - **Platforms:** Solid platform (`platform_solid.png`) and fragile platform frames/spritesheet (`platform_fragile_0.png`–`platform_fragile_3.png`, `platform_fragile_sheet.png`).

## Project Structure

```text
GearHop/
├── assets/
│   ├── background/     # Menu, base, and seasonal backgrounds
│   ├── buttons/        # Normal & pressed UI button sprites
│   ├── characters/     # Character assets (in progress)
│   └── platforms/      # Solid & fragile platform sprites
├── raw_assets/         # Source/raw asset files
├── screenshot/         # Game screenshots
│   └── main_screen.png
├── src/
│   ├── screen/
│   │   ├── mod.rs
│   │   └── mainmenu.rs # Main menu screen
│   ├── ui/
│   │   ├── mod.rs
│   │   └── button.rs   # Reusable UI button & alignment
│   ├── game.rs         # Core Game struct & state machine
│   ├── lib.rs          # Library exports (ui module)
│   └── main.rs         # Entry point & window configuration
└── Cargo.toml
```

## Getting Started

### Prerequisites

- [Rust & Cargo](https://www.rust-lang.org/tools/install) (2021 edition)

### Run the Game

```bash
cargo run
```

## Tech Stack

- **Language:** Rust (2021 edition)
- **Framework:** `macroquad` `0.4.16`
