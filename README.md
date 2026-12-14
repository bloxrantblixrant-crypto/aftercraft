# Aftercraft

A motion-graphics editor written in Rust, built toward After Effects parity in stages.

## Crates
- `aftercraft-core` – project model, keyframes, interpolation
- `aftercraft-jsx` – ExtendScript-style `.jsx` runner (Boa JS engine + AE object model shim)
- `aftercraft` – egui desktop app (project, viewer, timeline, properties, script console, virtual mouse)

## Run
```
cargo run -p aftercraft --release
```

## Roadmap
1. [x] Core model, JSX runner, basic UI, virtual mouse, CI
2. [ ] Layer types: shape, text, null, camera, footage
3. [ ] Graph editor, bezier easing, expressions
4. [ ] wgpu compositor, blend modes, masks, mattes
5. [ ] Effects library (blur, glow, levels, curves, ...)
6. [ ] Video import/export via ffmpeg, audio
7. [ ] Wider AE scripting API coverage
