# ps2-video

[English](README.md) · Français · [日本語](README.jp.md) · [简体中文](README.zh-CN.md)

Décodeur des vidéos de la PlayStation 2 en Rust pur, sans dépendance, écrit pour des portages PC de jeux PS2.

## Pris en charge

- **Conteneur** : PSS, avec les en-têtes de son de Sony (`SShd` / `SSbd`).
- **Vidéo** : MPEG-2 Main Profile 4:2:0, progressif ou entrelacé, et MPEG-1 (sauf les images D).
- **Son** : PCM 16 bits et ADPCM de la PS2.
- **Sortie** : images YCbCr 4:2:0 dans l'ordre d'affichage, avec leur horodatage. `rgba` les convertit comme la console, `rgba_smooth` avec des bords de couleur plus doux.
- **Proportions** : les pixels de la PS2 ne sont pas carrés ; `Sequence::display_aspect` donne les proportions à afficher (640×448 s'affiche en 4:3).
- **Fichiers abîmés** : des images fausses, jamais de plantage.

Les images entrelacées sortent entières, leurs deux trames mêlées : le désentrelacement revient au jeu (`Frame::progressive`, `Frame::top_field_first`).

## Utilisation

```toml
[dependencies]
ps2-video = { git = "https://github.com/Nyaldee/ps2-video" }
```

```rust
let file = std::io::BufReader::new(std::fs::File::open("OP.PSS")?);
let mut movie = ps2_video::Movie::new(file);
while let Some(frame) = movie.frame()? {
    let rgba = frame.rgba();            // frame.width × frame.height
    let samples = movie.take_samples(); // i16, voies entrelacées
}
```

`Demuxer`, `Decoder` et `AudioDecoder` s'emploient aussi séparément.

Pour voir ce que contient une vidéo et à quelle vitesse elle se décode :

```
cargo run --release --example pss_info FILE.PSS
```

## Exactitude

Les images sont celles de FFmpeg (`-idct simple`), à l'octet près : vérifié sur les 16 vidéos de *Game ni Natta yo! Dokuro-chan* (20 133 images). Le son ADPCM suit plutôt la puce sonore de la console, et peut donc s'écarter un peu de FFmpeg.

`cargo test` fabrique des vidéos avec FFmpeg (la variable `FFMPEG`, sinon `ffmpeg` dans le PATH) et compare les images ; sans FFmpeg, ces tests ne vérifient rien. Pour comparer aussi vos propres vidéos :

```
$env:PS2_VIDEO_PSS = "A.PSS;B.PSS"; cargo test --release   # Windows (PowerShell)
PS2_VIDEO_PSS=A.PSS:B.PSS cargo test --release             # Linux, macOS
```

Les images codées trame par trame sont prises en charge mais pas testées : FFmpeg ne sait pas en encoder.

## Licence

Copyright (C) 2026 Nyaldee, [GNU GPL v3.0](LICENSE). [Claude](https://claude.com), l'IA d'Anthropic, a contribué au code.
