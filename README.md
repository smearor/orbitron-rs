# orbitron-rs

[![Version](https://img.shields.io/badge/version-0.1.0-f5b700.svg)](https://github.com/smearor/orbitron-rs)
[![Rust Edition](https://img.shields.io/badge/rust-2024-00a1e4.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![License](https://img.shields.io/badge/license-MIT-04e762.svg)](LICENSE)
[![Font](https://img.shields.io/badge/font-OFL-dc0073.svg)](crates/orbitron/assets/FONT-LICENSE.txt)

The [Orbitron](https://github.com/theleagueof/orbitron) typeface as embedded font assets for the
Smearor ecosystem — compiled into the binary, ready for fontconfig
registration via `smearor-commons-font`.

## Usage

```toml
[dependencies]
orbitron = { git = "https://github.com/smearor/orbitron-rs", features = ["all"] }
```

```rust
orbitron::ORBITRON.install_app("my-app");
```

Or a hand-picked set:

```rust
orbitron::ORBITRON_MEDIUM.install(&dir);
```

## Variants

| Feature | Constant | File |
|---|---|---|
| `black` | `ORBITRON_BLACK` | `Orbitron-Black.otf` |
| `bold` | `ORBITRON_BOLD` | `Orbitron-Bold.otf` |
| `light` | `ORBITRON_LIGHT` | `Orbitron-Light.otf` |
| `medium` | `ORBITRON_MEDIUM` | `Orbitron-Medium.otf` |
| `all` | `ORBITRON` (`EmbeddedFonts`) | the whole set |

## License

- Crate source: [MIT](LICENSE)
- Orbitron font files: [SIL Open Font License 1.1](crates/orbitron/assets/FONT-LICENSE.txt),
  upstream at <https://github.com/theleagueof/orbitron>
