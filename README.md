# The Valley of Seven Flowers 3D

> [!IMPORTANT]
> **Not distributed in Vietnam.** This game is not offered to people in Vietnam. Please do not download, play or share it there. The browser version is closed for Vietnamese addresses.
>
> **Không phát hành tại Việt Nam.** Trò chơi này không dành cho người chơi ở Việt Nam. Vui lòng không tải về, không chơi và không chia sẻ tại Việt Nam.

*Thung Lũng Bảy Bông Hoa 3D.* A quiet 3D picture book for people who are always busy. Free, no ads, no internet needed. English and Vietnamese.

**[Play in the browser](https://pureeye.art/games/seven-flowers-3d)** · **[Download](https://github.com/PureEye108/seven-flowers-3d/releases/latest)**

![An sits beside the red flower](docs/cover.webp)

Walk through seven painted lands and help people who never have time. When your head is full, the world turns grey and the words get mixed up. Then sit down in the grass for a few seconds. Stay longer, and you see more. There are seven flowers inside us, too: each flower that opens in the valley opens inside the child. Each land has a friend who was there all the time. Nobody loses, there are no points and no clock.

| The dry meadow | The floating market |
|---|---|
| ![Sitting in the meadow](docs/sitting.webp) | ![Sitting in a boat](docs/market.webp) |
| **The lantern town** | **The hanging bridge** |
| ![Sitting in the lantern town](docs/lanterns.webp) | ![Crossing the bridge](docs/bridge.webp) |
| **The Garden Inside** | **On a phone** |
| ![A bow of light around the seven flowers](docs/garden.webp) | ![The first page on a phone](docs/phone.webp) |

## Play

| | Computer | Phone (upright or sideways) |
|---|---|---|
| Walk | arrow keys or W A D; X or arrow down comes towards you | left thumb |
| Do something, sit, jump | E, S, Space, or the round buttons | round buttons |
| Turn the view | right mouse button, or Q and R | draw on the right half |
| Hints on or off | H, or the lamp button | the lamp button |

Hints show the next step: a few words, little lights on the ground, and a ring round the right button. In Settings you can also change the loudness of music, effects and nature, and choose another raga or other nature sounds.

The music is a bamboo flute with a tanpura in eight ragas (`src/raga.rs`), played by code. After the seven places a last one opens, The Garden Inside: raise the inner water to the seven flowers, then draw a bow of light around them.

## Downloads

| For | File |
|---|---|
| Windows 10 and 11 | [Seven-Flowers-3D-Windows.zip](https://github.com/PureEye108/seven-flowers-3d/releases/latest/download/Seven-Flowers-3D-Windows.zip). Unpack, double-click. If a blue warning appears: More info, Run anyway. |
| Mac, Intel and Apple chip | [Seven-Flowers-3D-Mac.zip](https://github.com/PureEye108/seven-flowers-3d/releases/latest/download/Seven-Flowers-3D-Mac.zip). Not signed: the first time, open System Settings, Privacy & Security, and press Open Anyway. |
| Linux | [x64](https://github.com/PureEye108/seven-flowers-3d/releases/latest/download/Seven-Flowers-3D-Linux-x64.tar.gz), [ARM64](https://github.com/PureEye108/seven-flowers-3d/releases/latest/download/Seven-Flowers-3D-Linux-arm64.tar.gz) |
| iPhone, iPad, Android | No file needed. Open the [game page](https://pureeye.art/games/seven-flowers-3d), then "Add to Home Screen". Open it once with internet; after that it also works offline. |

## How it is made

Rust with [macroquad](https://github.com/not-fl3/macroquad), plus its own painting code for OpenGL 3 / WebGL 2. The people, plants and houses are made by code (`tools/bake.py` writes `data/models.bin`). All music and all sounds are computed (`src/music.rs`, `src/raga.rs`, `src/synth.rs`); there are no recordings.

- Run: `cargo run --release --bin SevenFlowers3D`. With `--features all` every map is open.
- Test: `cargo test --release --lib`. A computer player finishes every map.
- Web page: build for `wasm32-unknown-unknown` with `RUSTFLAGS="-C link-arg=--allow-undefined"`, then `python3 web/make.py target/wasm32-unknown-unknown/release/SevenFlowers3D.wasm site seven-flowers-3d`.

Made by Phùng Quang Hưng with the help of AI (Claude). Code: MIT. Fonts: SIL Open Font License 1.1. See `CREDITS.txt`.
