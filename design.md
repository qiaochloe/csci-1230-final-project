# Star Birbs at Brown

Real-time procedural asteroid generator in the style of Kurzgesagt's Star Birds. Rust, glow, egui. Base code is proj5-qiaochloe-rust.

## Program flow

1. User clicks Generate with an optional seed.
2. CPU builds the asteroid mesh, prop meshes, and per-prop transforms.
3. Results are uploaded to GPU buffers. Regenerating rebuilds buffers.
4. Each frame runs these passes in order.
   1. Shadow pass renders sun depth.
   2. Scene pass draws the asteroid, props, and particles into an FBO with HDR color, normals, and depth.
   3. Post passes run outlines, bloom, and color grading.
   4. Composite applies tonemap and gamma, then draws to screen.
5. User orbits the asteroid or switches to a first-person camera.

## Art direction

Reference images are in `reference/`. This table maps what we see in them to how we build it.

| Effect | What you see in the references | How to do it | Feature | Owner |
| --- | --- | --- | --- | --- |
| Hard shadows | Props cast crisp shapes onto the rock | Shadow map with a hard test fed into the toon bands | Shadow mapping | Jason |
| Outlines | Thin and subtle, tinted darker than the surface, not black | Sobel on depth and normals, edge multiplied by a darker surface color | Depth buffers, stylized filters | Chloe |
| Saturated palette | Purple, pink, mint, orange, deep blue space | LUT or lift, gamma, gain | Color grading | Chloe |
| Rocket trails and puffs | Blue trails and dust clouds | Emissive particles | Particle systems | Jason |
| Lumpy asteroid | Faceted rock with deep round craters | Displaced icosphere | Proj7 | Chloe |
| Dense props | Domes, rings, tanks, pipes covering the surface | Procedural meshes, placement, instanced rendering | Proj7 | Chloe |
| Toon shading | 2 or 3 flat bands with crisp edges | Quantize N dot L | Proj7 | Jason |
| Bloom on emissives | Cyan and green rings and windows glow | HDR target plus an emissive attribute | HDR rendering, screen space bloom | Chloe |
| Colored shadows | Shadows are purple or blue, never black | Shadow band picks a cool hue instead of darkening | Proj7 | Jason |
| Rim light | Thin bright edge on the lit side of props | Fresnel term in a neon accent color | Proj7 | Jason |
| Contact darkening | Crevices and prop bases are darker | Darken vertex colors near prop bases and in craters during generation | Proj7 | Jason |

## Project 6

### Chloe

| Feature | Stars |
| --- | --- |
| Depth buffers | 1 |
| Post-processing pipeline | 2 |
| Stylized filters, Sobel outlines on depth and normals | 2 |
| Color grading | 2 |
| HDR rendering | 3 |
| Screen space bloom | 2 |

Total 12 stars.

### Jason

| Feature | Stars |
| --- | --- |
| Shadow mapping | 3 |
| Particle systems | 3 |

Total 6 stars.

## Project 7

### New features

| Feature | Stars | Owner |
| --- | --- | --- |
| Instanced rendering | 1 | Chloe |
| Procedural asteroid, props, and placement | N/A | Chloe |
| Toon shading | N/A | Jason |
| Orbit and first-person cameras | N/A | Jason |
| UI with Generate, seed, sliders, pass toggles | N/A | Chloe |

### Shared interfaces

- `Mesh` has positions, normals, colors, an emissive float, and indices.
- `Instances` is one `Vec<Mat4>` per prop archetype. Each mat4 is uploaded as 4 vec4 attributes with divisor 1.
- `radius(dir: Vec3, seed) -> f32` gives the asteroid surface. Placement and first-person gravity both use it.
- `SceneTargets` holds the HDR color, normal, and depth textures. Shadow and toon shading write into it. Post passes read from it.
- `ShadowMap` exposes a depth texture and a light-space matrix. The scene shader samples it.
- `ParticleSystem` has `spawn`, `update(dt)`, and `draw`. Particles carry an emissive color so they bloom.

## Repository plan

1. Use `qiaochloe/csci-1230-final-project` repo for Project 7.
2. Seed it from Chloe's proj6 repo, which already contains proj5-rust history.
3. Jason adds his proj6 repo as a remote and merges or ports his passes into it.
4. If Jason's proj5 is C++, he ports his shaders and FBO code to Rust during the merge. Shaders port directly, but the GL setup will have to change.

For Chloe's proj6, add proj5-rust as a remote and merge it so history is kept.

```sh
git remote add proj5 ../proj5-qiaochloe-rust
git fetch proj5
git merge proj5/main --allow-unrelated-histories
```

## Schedule

Demo video is due 12/9 at 9pm. Presentation is 12/10. No late days.

| Week | Chloe | Jason |
| --- | --- | --- |
| Now to proj6 due | Depth buffer, post pipeline, outlines, color grading, HDR, bloom | Shadow map, particles |
| 11/30 | Merge repos, asteroid mesh, one instanced prop | Merge repos, toon shading |
| 12/3 | Craters, prop meshes, placement | Orbit camera |
| 12/6 | Placement polish, UI | Rocket trails and dust, first-person camera, art pass |
| 12/8 | Demo seeds, video | Bug fixes, writeup |

## Must have

Procedural asteroid, instanced props, toon shading, orbit camera, Generate button.

Fallbacks are primitive buildings, inverted-hull outlines, and a darker toon band instead of shadows.

## Implementation notes

### Asteroid
- Subdivided icosphere with 10k to 40k vertices.
- Radius is low-frequency noise plus domain warp plus ridged noise plus craters.
- Random per-axis stretch.
- Craters have a cavity and raised rim, blended with smooth min and max.
- Normals recomputed after displacement.
- Vertex colors from a per-seed palette by height, slope, and crater mask.

### Props
- Built from boxes, cylinders, cones, and domes with random proportions. Reuse proj5 shape generators.
- Tiers of base, body, and roof detail.
- Archetypes are towers, domes, antennas, silos, and greenhouses.
- Emissive attribute marks windows and beacons for bloom.

### Placement
- Fibonacci or Poisson-disk points on the sphere, projected with `radius`.
- Reject steep points and crater interiors.
- Noise district mask clusters buildings.
- Up is the surface normal. Add random yaw, scale, and tint.
- Flatten ground under settlements.

### Instancing
- One `glDrawElementsInstanced` per archetype in both shadow and scene passes.

### Toon shading
- Quantize N dot L into 2 to 4 bands.
- Shadow factor feeds the same bands.
- Neon rim light.
- Emissive added after banding.

### Outlines
- Sobel on depth and normals.
- Sliders for thickness and threshold.

### Color grading
- 3D LUT or lift, gamma, gain applied after tonemapping.

### HDR
- RGBA16F scene target.
- Exposure, then ACES or Reinhard, then gamma.

### Bloom
- Soft-threshold bright pass.
- Downsample and upsample blur chain. Fallback is ping-pong Gaussian.
- Added before tonemapping.

### Shadows
- Directional sun with an orthographic projection fit to the asteroid bounding sphere.
- Depth pass includes instanced props.
- Hard shadow test fed into the toon bands. Small PCF only to hide aliasing.
- Slope-scaled bias and front-face culling.
- Shadow color is a cool hue, not black.

### Particles
- CPU particle pool with position, velocity, age, size, and color.
- Instanced camera-facing quads, sorted back to front or additive blended.
- Emitters for rocket trails, smoke puffs at prop bases, and drifting space dust.
- Per-particle emissive so trails glow under bloom.

### Camera
- Orbit uses quaternion arcball and scroll zoom.
- First-person uses WASD and mouse look. Stretch goal is gravity toward the surface.
