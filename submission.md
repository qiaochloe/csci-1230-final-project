## Project 6: Final Project Gear Up

The project handout can be found [here](https://cs1230.graphics/projects/final/gear-up).

### Test Cases

Each image was saved with the "Save Image" button. Two scenes are used.

- `scenefiles/realtime/optional/primitive_salad_1.json` has many overlapping shapes
- `scenes/station.json` has emissive props brighter than 1

Unless a row says otherwise, the settings are param1 25, param2 25, near 0.1, far 100, Color view, and all effects off.

#### Depth Buffers

The Depth view shows depth on a log scale, so close shapes are darker.

| Input | Output | Expected |
| :---: | :----: | :------: |
| Salad | ![](submission/depth/salad_color.png) | Reference |
| Salad, Depth view | ![](submission/depth/salad_depth.png) | Overlaps match the color image |
| Salad, Depth view, far 14 | ![](submission/depth/far14.png) | Shapes past far are white |
| Salad, Depth view, near 2 | ![](submission/depth/salad_depth_near2.png) | Darker overall |
| Station, Depth view | ![](submission/depth/station_depth.png) | Background is white |

#### Post-Processing Pipeline

| Input | Output | Expected |
| :---: | :----: | :------: |
| Station | ![](submission/pipeline/none.png) | Reference |
| Station, outlines | ![](submission/pipeline/outline.png) | Outlines only |
| Station, outlines, bloom | ![](submission/pipeline/outline_bloom.png) | Outlines drawn over the glow |
| Station, outlines, bloom, tonemap, gamma | ![](submission/pipeline/outline_bloom_tonemap.png) | Glow compressed and outlines stay dark |
| Station, outlines, bloom, tonemap, gamma, color-grading | ![](submission/pipeline/all.png) | All five effects |

#### Stylized Filters

| Input | Output | Expected |
| :---: | :----: | :------: |
| Outlines off | ![](submission/outline/off.png) | Reference |
| Outlines on | ![](submission/outline/default.png) | Thin edges on silhouettes and creases |
| Edges view | ![](submission/outline/edges.png) | Edge mask only |
| Thickness 3 | ![](submission/outline/thick.png) | Wider edges |
| Darken 0 | ![](submission/outline/darken0.png) | Black edges |
| Darken 1 | ![](submission/outline/darken1.png) | No visible edges |

#### Color Grading

| Input | Output | Expected |
| :---: | :----: | :------: |
| Grading off | ![](submission/grade/off.png) | Reference |
| Star Birbs color grading | ![](submission/grade/star_birbs.png) | Purple shadows, stronger color |
| Lift B 0.3 | ![](submission/grade/lift_blue.png) | Blue background, bright cubes unchanged |
| Gain R 1.3, B 0.8 | ![](submission/grade/gain_warm.png) | Warm highlights |
| Gamma 0.5 | ![](submission/grade/gamma_low.png) | Darker midtones |
| Saturation 0 | ![](submission/grade/sat0.png) | Grayscale |
| Saturation 2 | ![](submission/grade/sat2.png) | Stronger color |
| Contrast 2 | ![](submission/grade/contrast2.png) | Darker darks and brighter brights |

#### Screen Space Bloom

| Input | Output | Expected |
| :---: | :----: | :------: |
| Bloom off | ![](submission/bloom/off.png) | Reference |
| Bloom on | ![](submission/bloom/default.png) | Glow around emissive props |
| Bloom view | ![](submission/bloom/glow_only.png) | Glow only |
| Bloom view, threshold 0.3 | ![](submission/bloom/threshold_low.png) | Lit sphere also glows |
| Bloom view, threshold 4 | ![](submission/bloom/threshold_high.png) | Only the brightest props glow |
| Intensity 2 | ![](submission/bloom/intensity2.png) | Stronger glow |

### Design Choices

The scene renders into one framebuffer with three textures. 
1. Color (`RGBA16F`) at `COLOR_ATTACHMENT0`
2. View-space normals (`RGBA16F`) at `COLOR_ATTACHMENT1`
3. Depth (`DEPTH_COMPONENT24`) at `DEPTH_ATTACHMENT`

The post-processing pipeline consists of `bloom.frag` followed by `final.frag`. Bloom runs in its own passes because blurring reads neighboring pixels. Everything else runs in one shader in this order:

1. Bloom adds the glow
2. Tonemapping squeezes HDR into the 0 to 1 display range
3. Gamma encodes linear values for the monitor
4. Outlines darken edges
5. Color grading sets the mood on the final display values
6. The view mode picks what to show, which may be a debug view

For outlines, we run Sobel convolution on linear depth and on normals. The linear depth catches silhouettes and the normals catch creases. Furthermore, the depth gradient is divided by the center depth so we can use the same threshold at any distance. Edges are set to a darker shade of the surface to match our reference art.

For bloom, we alternate between horizontal and vertical Gaussian blurs 5 times. The threshold scales color down. Scene files also take a new `emissive` material field that is added after lighting.

For color grading, we apply `gain * (c + lift * (1 - c))`, then per-channel gamma, then contrast around middle gray, then saturation. The Star Birbs color grading preset aims for the purple shadows in our reference art.

### Collaboration/References

References:
- [Bufferless rendering in OpenGL](https://trass3r.github.io/coding/2019/09/11/bufferless-rendering.html) for `fullscreen.vert`
- [LearnOpenGL: Depth testing](https://learnopengl.com/Advanced-OpenGL/Depth-testing) for linear depth
- [Wikipedia: Sobel operator](https://en.wikipedia.org/wiki/Sobel_operator) for edge detection, which I apply to depth and normals instead of intensity
- [Roystan: Outline Shader](https://roystan.net/articles/outline-shader/) for edges on depth and normals, with Sobel in place of Roberts cross
- [LearnOpenGL: Bloom](https://learnopengl.com/Advanced-Lighting/Bloom) for the two-pass Gaussian blur
- [LearnOpenGL: HDR](https://learnopengl.com/Advanced-Lighting/HDR) for Reinhard tonemapping
- [Minimal Color Grading Tools](https://filmicworlds.com/blog/minimal-color-grading-tools/) for lift, gamma, and gain

I used AI to plan the order of the post-processing pipeline and to figure out the equations around edge detection and Gaussian blur. I also used it to help refactor the codebase. 

### Known Bugs

N/A

### Extra Credit

This project implements:
1. Depth buffers (⭐)
2. Post-processing pipeline (⭐⭐)
3. Stylized Filters (⭐⭐)
4. Color grading (⭐⭐)
5. Screen Space Bloom (⭐⭐)

All of the features are described above.
