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
| Outlines | No dark lines. Convex creases like step lips catch a light edge | Sobel on normals, lighten where the normal divergence is positive | Depth buffers, stylized filters | Chloe |
| Crisp paint | Craters, spots and crust edges are solid shapes with hard edges | Per vertex paint color and mask, thresholded in the fragment shader | Proj7 | Chloe |
| Starfield | Scattered pinpoints, teal dust discs and blue sparkles | Hashed screen grid in the final pass where depth is 1 | Stylized filters | Chloe |
| Saturated palette | Purple, pink, mint, orange, deep blue space | LUT or lift, gamma, gain | Color grading | Chloe |
| Rocket trails and puffs | Blue trails and dust clouds | Emissive particles | Particle systems | Jason |
| Blobby asteroid | Smooth body made of 2 to 4 merged lobes with a few deep tube craters and stepped ledges | Smooth max of sphere radii on an icosphere | Proj7 | Chloe |
| Dense props | Domes, rings, tanks, pipes covering the surface | Procedural meshes, placement, instanced rendering | Proj7 | Chloe |
| Toon shading | 2 or 3 flat bands with crisp edges | Quantize N dot L | Proj7 | Jason |
| Bloom on emissives | Cyan and green rings and windows glow | HDR target plus an emissive attribute | HDR rendering, screen space bloom | Chloe |
| Colored shadows | Shadows are purple or blue, never black | Shadow band picks a cool hue instead of darkening | Proj7 | Jason |
| Rim light | Thin bright edge on the lit side of props | Fresnel term in a neon accent color | Proj7 | Jason |
| Contact darkening | Crevices and prop bases are darker | Darken vertex colors near prop bases and in craters during generation | Proj7 | Jason |

## Asteroid look

Breakdown of the images in `reference/`. Numbers below refer to `asteroid-N.jpg`.

- 1 to 4 came with the repo.
- 5 to 14 are Steam store screenshots.
- 15 to 17 are from the official press kit.
- 18 to 42 are from the game's Steam news posts. 30 to 42 are first frames of GIFs.
- `buildings-1.jpg` and `buildings-2.jpg` are building concept sketches.

### Shape

- The body is smooth and soft, like clay. There is no high frequency noise and no faceting.
- Each asteroid is 2 to 4 round lobes merged together. Silhouettes read as a bean, peanut, heart, egg, or skull. See 5, 8, 9, 13, 40.
- Lobes meet in soft creases, not sharp seams.
- The long axis is about 1.5 times the short axis. Never a perfect sphere.
- Some asteroids are wrapped in a crust layer. See the Crust section.
- Bare asteroids can have round knobs, like half buried spheres, spread over the surface. See 32.
- A few asteroids have large flat cut faces or slab extrusions with hard edges. These mix with the soft lobes. See 18.

### Crust and core

- Many asteroids have a thin outer crust over an inner core. Holes are cut through the crust and the core shows through. See 6, 14, 19, 30, 33.
- The cut edge is a hard step with a visible thickness, like a cracked eggshell or a hat brim.
- The crust outline is wavy and blobby, not a clean circle.
- The core is a different material. It can be darker rock, a different hue, or glowing lava. See 8, 30, 33.
- Sometimes the crust sticks out past the body as a flat brim around the equator. See 6, 14, 34.
- To build it, use two radial functions. The core is the lobe shape. The crust is the core plus a small offset, masked by a noise threshold.

### Craters

- Craters are few and big. Usually 1 to 3, but up to 5 on some asteroids. See 20.
- They are deep round tubes, not shallow bowls. The wall is almost vertical and the floor is dark.
- Each has a thick raised rim that catches light as a bright crescent. The rim color is the rim light color, such as salmon on slate or yellow on magenta. See 5, 18, 20.
- Tube axes point roughly along the surface normal, but often tilt to come out the side of a lobe.
- They often come in pairs of different sizes. See 14, 18.
- In the game, an explosive makes artificial craters for placing buildings. Docks often sit inside a crater rim. See 20, 30.
- Small craters are just darker painted circles on the surface, not geometry. See 5, 19, 27.

### Rock color

- One saturated main hue per asteroid. Seen so far are orange, terracotta, salmon, magenta, pink, lavender, olive, mint, slate, and dark brown.
- Two tones only, with a hard edge between them.
- The shadow tone is often a different hue, not just darker. Pink to teal in 27, orange to teal in 40, pale blue to navy in 22, salmon to brown in 19.
- A thin bright rim light runs along the lit silhouette. It is warmer than the body. Salmon on slate, hot pink on salmon, yellow on magenta. See 18, 19, 20.
- Faint darker blotches, like painted spots, break up flat areas. See 5, 19, 27.
- The background is a dark version of a contrasting hue. Indigo behind orange, teal behind slate, maroon behind magenta.

### Resource patches

- Round or blobby decals in a darker or contrasting tone of the rock, about 1/6 of a lobe wide.
- Filled with many small scattered pieces. Blue pebbles, gold hexagon tiles, green shards, lavender gems, purple cubes, or orange flakes. See 5, 8, 10, 11, 18, 19.
- One patch type per patch. Pieces are denser at the center and thin out at the edge.
- Gem pieces like the purple cubes glow softly. See 19, 27.
- Lava is the large version. A whole lobe or a core region shows through the crust with mottled orange and yellow blobs. See 8, 30, 33.

### Plants and alien life

- Some asteroids have soft rounded bushes in green, olive, or ochre. They sit in clumps of 2 to 4 overlapping blobs. See 9, 18, 19.
- Plant colors change per asteroid. Green with red berries in 9, ochre caps with salmon spots in 18, slate blue with pale grass in 27, lime in 19.
- Shapes vary too. Tall leaning eggs in 9 and 19, round bushes with berries and a flower in 9, flat spotted caps in 18.
- Small spiky grass tufts and crystal sprigs grow in scattered groups. See 19, 27.
- Big curved tentacles or horns can stick out of craters. They curl tighter at the tip and have suckers in 9 or spots and a glowing tip in 17.
- A large glowing eye can sit inside a crater. See 9, 17.

### Glowing elements

- Cyan or mint light strips on the rims of round platforms.
- Dashed white or yellow lights in rings around hubs and docks.
- Yellow windows on towers and rockets.
- Blue glass lenses inside orange torus rings on extractors.
- Hexagon solar panels in pale cyan with white spokes.
- Rocket exhaust and puff clouds in bright cyan to blue.
- Small white or pink dots along pipes like fairy lights. See 34.
- Lava as a large emissive surface.

### Structures

- Buildings are cream, white, or mint with red, orange, or teal accent bands. They contrast with the rock hue.
- Everything is made of stacked cylinders, discs, domes, tori, and glass jars with rounded edges. The concept sketches look like kitchen appliances, lava lamps, and gumball machines. See `buildings-1.jpg` and `buildings-2.jpg`.
- Most buildings sit on a wide round base with a row of small windows around it.
- Archetypes seen
  - Dock. A large flat disc with concentric rings and rim lights. A rocket launches from it.
  - Hub. A round platform with ring lights and a dome or tower in the middle. See 5, 13.
  - Extractor. A short cylinder topped with a lens ring. Sits on a resource patch.
  - Solar panel. A flat hexagon on a short stem.
  - Silo. Stacked cylinders with bands.
  - Thruster. A funnel or bottle shape pointing outward. See 3, 13, 16.
  - Jar. A glass cylinder or dome holding a glowing object. See 22, `buildings-1.jpg`.
  - Big hatch. A thick disc with knobs around the edge set flat into the ground. See 14, 20.
  - Pipe. A tube that hugs the surface, with collar bands every short distance.
- Pipes are blue, purple, teal, or red and curve along the ground between buildings.

### Placement

- Every building points along the surface normal.
- The largest structures sit at the tips of lobes and point outward along the lobe axis. Docks and thrusters go here so they stick out of the silhouette.
- Docks and hatches often sit inside a crater rim.
- Medium buildings form clusters of 2 to 5 that nearly touch.
- Identical extractors pack into a tight hexagonal grid on one resource patch. See 2, 40.
- Solar panels chain together edge to edge into rows or small honeycombs. See 2, 6, 14, 33.
- Pipes link each building to its nearest neighbor and form a tree back to the hub.
- Many pipes can run side by side in parallel bundles from a cluster to a dock. See 33, 40.
- Thrusters and docks spread evenly around the body when the asteroid is full, so the silhouette looks like a spiky ball. See 3, 16.
- Coverage ranges from bare rock to fully covered. See 32 versus 3. A density slider maps well to this.
- Small white smoke puffs float near building bases.

## Project 6

### Chloe

| Feature | Stars |
| --- | --- |
| Depth buffers | 1 |
| Post-processing pipeline | 2 |
| Stylized filters, Sobel outlines on depth and normals | 2 |
| Color grading | 2 |
| HDR rendering | 3 |

Total 10 stars.

### Jason

| Feature | Stars |
| --- | --- |
| Shadow mapping | 3 |
| Particle systems | 3 |
| Screen space bloom | 2 |


Total 8 stars.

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
- Radius is a smooth max over 2 to 4 lobe spheres. For a sphere with center c and radius r the hit distance along dir d is `d·c + sqrt(r² - |c|² + (d·c)²)`.
- Optional terrace step on one lobe for the shelf look.
- 1 to 3 tube craters with steep walls, a flat dark floor, and a raised rim, blended with smooth min and max.
- Very little noise, only enough to break perfect symmetry.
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
