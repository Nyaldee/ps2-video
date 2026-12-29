# ps2-video

English · [Français](README.fr.md) · [日本語](README.jp.md) · [简体中文](README.zh-CN.md)

PlayStation 2 movie decoder in pure Rust, with no dependencies, written for PC ports of PS2 games.

## Supported

- **Container**: PSS, with Sony's audio headers (`SShd` / `SSbd`).
- **Video**: MPEG-2 Main Profile 4:2:0, progressive or interlaced, and MPEG-1 (except D pictures).
- **Audio**: 16-bit PCM and PS2 ADPCM.
- **Output**: YCbCr 4:2:0 frames in display order, with their timestamps. `rgba` converts them like the console, `rgba_smooth` with smoother colour edges.
- **Aspect ratio**: PS2 pixels are not square; `Sequence::display_aspect` gives the ratio to display (640×448 is shown in 4:3).
- **Damaged files** give wrong pictures, never a crash.

Interlaced frames come out whole, both fields woven together: deinterlacing is up to the game (`Frame::progressive`, `Frame::top_field_first`).

## Usage

```toml
[dependencies]
ps2-video = { git = "https://github.com/Nyaldee/ps2-video" }
```

```rust
let file = std::io::BufReader::new(std::fs::File::open("OP.PSS")?);
let mut movie = ps2_video::Movie::new(file);
while let Some(frame) = movie.frame()? {
    let rgba = frame.rgba();            // frame.width × frame.height
    let samples = movie.take_samples(); // i16, interleaved channels
}
```

`Demuxer`, `Decoder` and `AudioDecoder` also work on their own.

To see what a movie contains and how fast it decodes:

```
cargo run --release --example pss_info FILE.PSS
```

## Accuracy

The pictures are the same as FFmpeg's (`-idct simple`), byte for byte: checked on the 16 movies of *Game ni Natta yo! Dokuro-chan* (20,133 frames). ADPCM audio follows the console's sound chip instead, so it can differ slightly from FFmpeg.

`cargo test` makes test movies with FFmpeg (the `FFMPEG` variable, or `ffmpeg` on the PATH) and compares the pictures; without FFmpeg, these tests check nothing. To compare your own movies too:

```
$env:PS2_VIDEO_PSS = "A.PSS;B.PSS"; cargo test --release   # Windows (PowerShell)
PS2_VIDEO_PSS=A.PSS:B.PSS cargo test --release             # Linux, macOS
```

Field pictures are supported but not tested: FFmpeg cannot encode them.

## License

Copyright (C) 2026 Nyaldee, [GNU GPL v3.0](LICENSE). [Claude](https://claude.com), Anthropic's AI, contributed to the code.
