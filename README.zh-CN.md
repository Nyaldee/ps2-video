# ps2-video

[English](README.md) · [Français](README.fr.md) · [日本語](README.jp.md) · 简体中文

用纯 Rust 编写、无任何依赖的 PlayStation 2 视频解码库，为 PS2 游戏的 PC 移植而作。

## 支持范围

- **容器**：PSS，包括索尼的音频头（`SShd` / `SSbd`）。
- **视频**：MPEG-2 Main Profile 4:2:0（逐行或隔行），以及 MPEG-1（D 图像除外）。
- **音频**：16 位 PCM 与 PS2 ADPCM。
- **输出**：按显示顺序给出 YCbCr 4:2:0 图像及其时间戳。`rgba` 的转换方式与主机相同，`rgba_smooth` 的颜色边缘更平滑。
- **宽高比**：PS2 的像素不是正方形，`Sequence::display_aspect` 给出应显示的比例（640×448 按 4:3 显示）。
- **损坏的文件**：画面可能出错，但绝不会崩溃。

隔行图像完整输出，两个场交织在一起；去隔行由游戏负责（`Frame::progressive`、`Frame::top_field_first`）。

## 用法

```toml
[dependencies]
ps2-video = { git = "https://github.com/Nyaldee/ps2-video" }
```

```rust
let file = std::io::BufReader::new(std::fs::File::open("OP.PSS")?);
let mut movie = ps2_video::Movie::new(file);
while let Some(frame) = movie.frame()? {
    let rgba = frame.rgba();            // frame.width × frame.height
    let samples = movie.take_samples(); // i16，各声道交错
}
```

`Demuxer`、`Decoder` 和 `AudioDecoder` 也可以单独使用。

查看视频的内容与解码速度：

```
cargo run --release --example pss_info FILE.PSS
```

## 精确度

图像与 FFmpeg（`-idct simple`）逐字节相同，已用 *Game ni Natta yo! Dokuro-chan* 的全部 16 段视频（20,133 帧）验证。ADPCM 音频则以主机的声音芯片为准，因此可能与 FFmpeg 略有差异。

`cargo test` 用 FFmpeg（`FFMPEG` 变量，否则为 PATH 中的 `ffmpeg`）生成测试视频并比较图像；没有 FFmpeg 时，这些测试不做任何检查。如需同时比较自己的视频：

```
$env:PS2_VIDEO_PSS = "A.PSS;B.PSS"; cargo test --release   # Windows (PowerShell)
PS2_VIDEO_PSS=A.PSS:B.PSS cargo test --release             # Linux, macOS
```

支持场图像，但未经测试：FFmpeg 无法编码这种图像。

## 许可

Copyright (C) 2026 Nyaldee, [GNU GPL v3.0](LICENSE)。Anthropic 的 AI [Claude](https://claude.com) 参与了代码编写。
