### Introduction

1. Star Birbs at Brown slide
2. Our art direction was inspired by the game Star Birds. We wanted to procedurally generate different fun asteroids and structures.

### Procedural Generation

3. Asteroid body
    - The body starts as one icosphere. Every point on the sphere is pushed outward by a different amount to shape the rock.
    - A few lobe spheres are joined with a smooth max function, so they meet in soft creases.
    - The lobes are then stretched across the long axis.
    - Some seeds also get a flat-cut shelf, crust, or lava.
    - A small amount of noise is also added.
4. Terrain 
    - Craters
    - Painted dark spots
    - Knobs, the half buried spheres
    - Terrace steps
5. Structures
    - Each seed rolls a theme. This one is an outpost. 
    - Props are placed in layers. There are hero props (large launchpad), then resources patches, then hub clusters, solar grids, and plants.
    - Each prop is a lathe, or a 2D profile spun around an axis.
    - Pipes connect buildings with a minimum spanning tree.

### Scene-pass features

6. Toon shading
    - N dot L is snapped into flat bands. By default there is one shadow band and one lit band, and you can add more lit bands.
    - Band edges are antialiased over one pixel
    - A hard-edged rim light and a glow from emissive surfaces are added on top
    - Flat bands match the flat shapes and clean colors in Star Birds.
7. Shadows
    - Shadow map rendered from the sun 
    - Shadows go through the same ramp, so they become one more flat band.
8. Shadow map view
    - Depth texture rendered from the sun

### Post-processing

9. Depth view 
    - Linearized and then displayed on log scale
    - The depth buffer also tells us where the background is, so stars are only drawn there.
10. Normal view
    - View space normals
    - These feed the outline
11. Outline view
    - Sobel filter run on the normal buffer
    - Creases are lightened toward white instead of darkened, since the references have no dark lines.
12. HDR and bloom
    - Bloom keeps bright elements and blurs it. 
    - Only emissive things glow, like lava and lights.
13. Color grading 
    - Lift, gamma, gain, contrast, saturation
    - Vignette
14. Stars and sun 
