# Star Birbs at Brown

This is a real-time procedural generator for asteroids. It is inspired by the Kurzgesagt game Star Birds. It is written in Rust with glow, winit and egui.

![The app with seed 10](images/app.gif)

## Build and run

You need a recent stable Rust toolchain with edition 2024 support and a GPU with OpenGL support.

```
cargo run --release
```

## Controls

| Input | Action |
| --- | --- |
| Left drag | Orbit the asteroid, or look around in first person |
| Scroll | Zoom |
| Right drag | Move the sun |
| Arrow keys | Move the sun in steps of 5 degrees, hold Shift for 1 degree |
| C | Switch between the orbit and first person cameras |
| W A S D | Move in first person |
| Space and Ctrl | Move up and down in first person |
| 0 to 5 | Debug view for color, depth, normals, edges, bloom and shadow map |
| Cmd W | Quit |

## Snapshot

This renders a grid of asteroids for a range of seeds into one image.

```
cargo run --release --bin snapshot -- [out folder] [first seed] [count] [theme]
```

Pass a theme name like Nature to draw only seeds of that theme. Set `NO_OPEN` to skip opening the image.

For example, this draws seeds 1 to 5 into `out/asteroid-grid.png`.

```
cargo run --release --bin snapshot -- out 1 5
```

![Snapshot of seeds 1 to 5](images/snapshot-example.png)
