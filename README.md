
<div align="center">

# ◈ L U M A K E Y

### ADVANCED KEYBOARD CONTROL SUITE

**A next-generation keyboard configuration utility built with Rust.**

[![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows-0078D4?style=for-the-badge&logo=windows&logoColor=white)](https://www.microsoft.com/windows)
[![Status](https://img.shields.io/badge/Status-In%20Development-orange?style=for-the-badge)](#roadmap)

</div>

---

## Overview

Lumakey is an ambitious native Windows application designed to provide advanced control over compatible mechanical keyboards.

Built with **Rust**, Lumakey aims to bring key remapping, RGB customization, encoder configuration and persistent keyboard profiles into one unified interface.

No browser dependency. No unnecessary complexity. Just direct keyboard control.

## Core Features

- **Key Remapping** — customize individual keys and keyboard layers.
- **RGB Engine** — configure lighting effects, colors and brightness.
- **Encoder Control** — assign custom actions to rotary encoders.
- **Profile Management** — create, save and restore configurations.
- **USB HID Communication** — communicate directly with supported keyboard hardware.
- **Persistent Configuration** — designed to retain settings across connection modes.

*Features are under active development. Hardware compatibility and persistent storage are being verified.*

## Technology Stack

| Component | Technology |
|---|---|
| Core Language | Rust |
| User Interface | egui |
| Device Communication | USB HID |
| Keyboard Protocol | VIA / QMK |
| Configuration | JSON |
| Target Platform | Windows 10 / 11 |

## Architecture

```text
              L U M A K E Y
                    |
          +---------+---------+
          |                   |
       GUI Layer          Core Engine
          |                   |
          +---------+---------+
                    |
              Device Layer
                    |
                USB HID
                    |
             VIA / QMK Protocol
                    |
              KEYBOARD EEPROM
```

## Project Structure

```text
lumakey/
├── src/
│   ├── main.rs
│   ├── app/
│   ├── device/
│   ├── protocol/
│   └── config/
├── assets/
├── profiles/
├── .github/
│   └── workflows/
├── Cargo.toml
└── README.md
```

## Development

### Prerequisites

- Rust toolchain
- Cargo package manager
- Windows 10 / 11

### Build from source

```bash
# Clone repository
git clone https://github.com/vreysi/Lumakey.git

# Enter project directory
cd Lumakey

# Build optimized release
cargo build --release

# Run application
cargo run --release
```

## Roadmap

- [x] Initial repository setup
- [x] Rust project foundation
- [ ] Native Windows interface
- [ ] USB HID device detection
- [ ] CIDOO QK75 hardware support
- [ ] VIA/QMK protocol implementation
- [ ] Key remapping and layer editor
- [ ] RGB lighting customization
- [ ] Rotary encoder configuration
- [ ] Persistent profile storage
- [ ] Automatic Windows builds
- [ ] Multi-device support

## Vision

Lumakey aims to make keyboard customization independent, accessible and powerful.

One application. Full control. Your keyboard, your configuration.

---

<div align="center">

**L U M A K E Y**

*Engineered for control. Built with Rust.*

</div>
