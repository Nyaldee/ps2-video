# ps2-video

[English](README.md) · [Français](README.fr.md) · 日本語 · [简体中文](README.zh-CN.md)

PlayStation 2 のムービーをデコードする、依存ライブラリなしの純粋な Rust 製ライブラリです。PS2 ゲームの PC 移植のために作られました。

## 対応範囲

- **コンテナ**：PSS（ソニーの音声ヘッダー `SShd` / `SSbd` を含む）。
- **映像**：MPEG-2 Main Profile 4:2:0（プログレッシブ、インターレース）と MPEG-1（D ピクチャを除く）。
- **音声**：16 ビット PCM と PS2 の ADPCM。
- **出力**：YCbCr 4:2:0 のフレームを表示順に、タイムスタンプ付きで返します。`rgba` は実機と同じ変換、`rgba_smooth` は色の境界がより滑らかな変換です。
- **アスペクト比**：PS2 の画素は正方形ではありません。表示する比率は `Sequence::display_aspect` で得られます（640×448 は 4:3 で表示）。
- **破損したファイル**：映像が乱れることはあっても、クラッシュはしません。

インターレースのフレームは、2 つのフィールドを組み合わせた 1 枚の画像として出力されます。インターレース解除はゲーム側で行います（`Frame::progressive`、`Frame::top_field_first`）。

## 使い方

```toml
[dependencies]
ps2-video = { git = "https://github.com/Nyaldee/ps2-video" }
```

```rust
let file = std::io::BufReader::new(std::fs::File::open("OP.PSS")?);
let mut movie = ps2_video::Movie::new(file);
while let Some(frame) = movie.frame()? {
    let rgba = frame.rgba();            // frame.width × frame.height
    let samples = movie.take_samples(); // i16、チャンネルは交互
}
```

`Demuxer`、`Decoder`、`AudioDecoder` は単独でも使えます。

ムービーの内容とデコード速度を調べるには：

```
cargo run --release --example pss_info FILE.PSS
```

## 正確さ

映像は FFmpeg（`-idct simple`）とバイト単位で一致します。*Game ni Natta yo! Dokuro-chan* の全 16 本（20,133 フレーム）で確認済みです。ADPCM 音声は実機の音源チップに合わせているため、FFmpeg とわずかに異なることがあります。

`cargo test` は FFmpeg（変数 `FFMPEG`、なければ PATH の `ffmpeg`）でテスト用ムービーを作り、映像を比較します。FFmpeg がない場合、これらのテストは何も検証しません。手持ちのムービーも比較するには：

```
$env:PS2_VIDEO_PSS = "A.PSS;B.PSS"; cargo test --release   # Windows (PowerShell)
PS2_VIDEO_PSS=A.PSS:B.PSS cargo test --release             # Linux, macOS
```

フィールドピクチャには対応していますが、FFmpeg ではエンコードできないため、テストはしていません。

## ライセンス

Copyright (C) 2026 Nyaldee, [GNU GPL v3.0](LICENSE)。コードの作成には Anthropic の AI [Claude](https://claude.com) が協力しました。
