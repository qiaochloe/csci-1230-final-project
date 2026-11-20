## Project 5: Realtime

The project handout can be found [here](https://cs1230.graphics/projects/realtime/1).

### Output Comparison

Run the program, open the specified `.json` file and follow the instructions to set the parameters.

If the output you are generating is an image, save the image with the specified file name using the "Save Image" button in the UI. Be sure to follow the instructions in the left column to set the file name. Once you save the images, they will appear in the table below.

If the output you are generating is a video, reference the [Screen Recording Guide](https://cs1230.graphics/docs/screen-recording) to capture a video of the specified interaction. Once you've recorded everything, navigate to this template file in Github, click edit, and either select or drag-and-drop each of your videos into the correct location. This will upload them to GitHub (but not include them in the repo) and automatically embed them into this Markdown file by providing a link. Make sure to double-check that they all show up properly in the preview.

We're **not** looking for your video to **exactly** match the expected output (i.e. draw the exact same shape). Just make sure to follow the instructions and verify that the recording fully demonstrates the functionality of that part of your project.

> [!NOTE]
> There may be issues with the image saving functionality, and the images may not save the exact same way as the expected outputs. This is acceptable, as long as your output demonstrates correct functionality.

|                                           File/Method To Produce Output                                            |                                                     Expected Output                                                     |                                                                     Your Output                                                                     |
| :----------------------------------------------------------------------------------------------------------------: | :---------------------------------------------------------------------------------------------------------------------: | :-------------------------------------------------------------------------------------------------------------------------------------------------: |
|                Input: `unit_cone.json`<br/>Output: `unit_cone.png`<br/>Parameters: (5, 5, 0.1, 100)                |      ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/unit_cone.png)      |            ![Place unit_cone.png in student_outputs/realtime/required folder](student_outputs/realtime/required/unit_cone.png)            |
|            Input: `unit_cone_cap.json`<br/>Output: `unit_cone_cap.png`<br/>Parameters: (5, 5, 0.1, 100)            |    ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/unit_cone_cap.png)    |        ![Place unit_cone_cap.png in student_outputs/realtime/required folder](student_outputs/realtime/required/unit_cone_cap.png)        |
|               Input: `unit_cube.json`<br/>Output: `unit_cube.png`<br/> Parameters: (5, 5, 0.1, 100)                |      ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/unit_cube.png)      |            ![Place unit_cube.png in student_outputs/realtime/required folder](student_outputs/realtime/required/unit_cube.png)            |
|            Input: `unit_cylinder.json`<br/>Output: `unit_cylinder.png`<br/>Parameters: (5, 5, 0.1, 100)            |    ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/unit_cylinder.png)    |        ![Place unit_cylinder.png in student_outputs/realtime/required folder](student_outputs/realtime/required/unit_cylinder.png)        |
|              Input: `unit_sphere.json`<br/>Output: `unit_sphere.png`<br/>Parameters: (5, 5, 0.1, 100)              |     ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/unit_sphere.png)     |          ![Place unit_sphere.png in student_outputs/realtime/required folder](student_outputs/realtime/required/unit_sphere.png)          |
|          Input: `unit_cone.json`<br/>Output: `unit_cone_min.png`<br/>Parameters: (**1**, **3**, 0.1, 100)          |      ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/unit_cone_min.png)      |        ![Place unit_cone_min.png in student_outputs/realtime/required folder](student_outputs/realtime/required/unit_cone_min.png)        |
|      Input: `unit_cone_cap.json`<br/>Output: `unit_cone_cap_min.png`<br/>Parameters: (**1**, **3**, 0.1, 100)      |    ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/unit_cone_cap_min.png)    |    ![Place unit_cone_cap_min.png in student_outputs/realtime/required folder](student_outputs/realtime/required/unit_cone_cap_min.png)    |
|          Input: `unit_cube.json`<br/>Output: `unit_cube_min.png`<br/>Parameters: (**1**, **1**, 0.1, 100)          |      ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/unit_cube_min.png)      |        ![Place unit_cube_min.png in student_outputs/realtime/required folder](student_outputs/realtime/required/unit_cube_min.png)        |
|      Input: `unit_cylinder.json`<br/>Output: `unit_cylinder_min.png`<br/>Parameters: (**1**, **3**, 0.1, 100)      |    ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/unit_cylinder_min.png)    |    ![Place unit_cylinder_min.png in student_outputs/realtime/required folder](student_outputs/realtime/required/unit_cylinder_min.png)    |
|        Input: `unit_sphere.json`<br/>Output: `unit_sphere_min.png`<br/>Parameters: (**2**, **3**, 0.1, 100)        |     ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/unit_sphere_min.png)     |      ![Place unit_sphere_min.png in student_outputs/realtime/required folder](student_outputs/realtime/required/unit_sphere_min.png)      |
|           Input: `parse_matrix.json`<br/>Output: `parse_matrix.png`<br/>Parameters: (**3**, 5, 0.1, 100)           |    ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/parse_matrix.png)     |         ![Place parse_matrix.png in student_outputs/realtime/required folder](student_outputs/realtime/required/parse_matrix.png)         |
|            Input: `ambient_total.json`<br/>Output: `ambient_total.png`<br/>Parameters: (5, 5, 0.1, 100)            |    ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/ambient_total.png)    |        ![Place ambient_total.png in student_outputs/realtime/required folder](student_outputs/realtime/required/ambient_total.png)        |
|            Input: `diffuse_total.json`<br/>Output: `diffuse_total.png`<br/>Parameters: (5, 5, 0.1, 100)            |    ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/diffuse_total.png)    |        ![Place diffuse_total.png in student_outputs/realtime/required folder](student_outputs/realtime/required/diffuse_total.png)        |
|           Input: `specular_total.json`<br/>Output: `specular_total.png`<br/>Parameters: (5, 5, 0.1, 100)           |   ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/specular_total.png)    |       ![Place specular_total.png in student_outputs/realtime/required folder](student_outputs/realtime/required/specular_total.png)       |
|              Input: `phong_total.json`<br/>Output: `phong_total.png`<br/>Parameters: (5, 5, 0.1, 100)              |     ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/phong_total.png)     |          ![Place phong_total.png in student_outputs/realtime/required folder](student_outputs/realtime/required/phong_total.png)          |
|      Input: `directional_light_1.json`<br/>Output: `directional_light_1.png`<br/>Parameters: (5, 5, 0.1, 100)      | ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/directional_light_1.png) |  ![Place directional_light_1.png in student_outputs/realtime/required folder](student_outputs/realtime/required/directional_light_1.png)  |
| Input: `directional_light_2.json`<br/>Output: `directional_light_2.png`<br/>Parameters: (**10**, **10**, 0.1, 100) | ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/directional_light_2.png) |  ![Place directional_light_2.png in student_outputs/realtime/required folder](student_outputs/realtime/required/directional_light_2.png)  |
|      Input: `phong_total.json`<br/>Output: `phong_total_near_far.png`<br/>Parameters: (5, 5, **9.5**, **12**)      | ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/phong_total_near_far.png) | ![Place phong_total_near_far.png in student_outputs/realtime/required folder](student_outputs/realtime/required/phong_total_near_far.png) |
|      Input: `directional_light_1.json`<br/>Output: `directional_light_1_near_far.png`<br/>Parameters: (**25**, **25**, **8**, **10**)      | ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/directional_light_1_near_far.png) | ![Place directional_light_1_near_far.png in student_outputs/realtime/required folder](student_outputs/realtime/required/directional_light_1_near_far.png) |
| Input: `point_light_1.json`<br/>Output: `point_light_1.png`<br/>Parameters: (5, 5, 0.1, 100) | ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/point_light_1.png) | ![Place point_light_1.png in student_outputs/realtime/required folder](student_outputs/realtime/required/point_light_1.png) |
| Input: `point_light_2.json`<br/>Output: `point_light_2.png`<br/>Parameters: (5, 5, 0.1, 100) | ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/point_light_2.png) | ![Place point_light_2.png in student_outputs/realtime/required folder](student_outputs/realtime/required/point_light_2.png) |
| Input: `spot_light_1.json`<br/>Output: `spot_light_1.png`<br/> Parameters: (5, 5, 0.1, 100)  | ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/spot_light_1.png)  |  ![Place spot_light_1.png in student_outputs/realtime/required folder](student_outputs/realtime/required/spot_light_1.png)  |
|  Input: `spot_light_2.json`<br/>Output: `spot_light_2.png`<br/>Parameters: (5, 5, 0.1, 100)  | ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/required_outputs/spot_light_2.png)  |  ![Place spot_light_2.png in student_outputs/realtime/required folder](student_outputs/realtime/required/spot_light_2.png)  |

#### Camera Translation

_Instructions:_ Load `chess.json`. For about 1 second each in this order, press:

- <kbd>W</kbd>, <kbd>A</kbd>, <kbd>S</kbd>, <kbd>D</kbd> to move in each direction by itself
- <kbd>W+A</kbd> to move diagonally forward and to the left
- <kbd>S+D</kbd> to move diagonally backward and to the right
- <kbd>Space</kbd> to move up
- <kbd>Cmd/Ctrl</kbd> to move down

##### Expected Output

https://github.com/BrownCSCI1230/projects_realtime_template/assets/45575415/710ff8b4-6db4-445b-811d-f6c838741e67

##### Your Output

https://github.com/user-attachments/assets/75ddb2d8-0dad-426c-90b7-2be5154ababf

<!---
Paste your output on top of this comment!
-->

#### Camera Rotation

_Instructions:_ Load `chess.json`. Take a look around!

##### Expected Output

https://github.com/BrownCSCI1230/projects_realtime_template/assets/45575415/a14f4d32-88ee-4f5f-9843-74dd5c89b9dd

##### Your Output

https://github.com/user-attachments/assets/9a1b98ec-b4f3-4031-8512-409464390e1c

<!---
Paste your output on top of this comment!
-->

### Design Choices

I replaced the C++ and Qt stencil code with an equivalent Rust stencil. Here is a list of Rust crates that replaced Qt, GLM, and GLEW.

| Purpose                                      | Original                                 | Rust Equivalent                          |
| -------------------------------------------- | ---------------------------------------- | ---------------------------------------- |
| Math (vectors/matrices)                      | GLM                                      | glam                                     |
| OpenGL bindings and function loading         | GLEW                                     | glow                                     |
| Window creation, keyboard and mouse events   | QApplication, QMainWindow, QWidget       | winit                                    |
| OpenGL context and drawing surface           | QOpenGLWidget, QSurfaceFormat            | glutin, glutin-winit, raw-window-handle  |
| GUI widgets (sliders, spin boxes, checkboxes) | Qt Widgets                              | egui, egui-winit, egui_glow              |
| JSON scene-file parsing                      | QJsonDocument, QJsonObject, QJsonArray   | serde_json                               |
| Image encoding for saved screenshots         | QImage                                   | image                                    |
| File open/save dialogs                       | QFileDialog                              | rfd                                      |
| Vertex data to bytes | reinterpret_cast                         | bytemuck                                 |
| Frame timing                                 | QElapsedTimer, QTimer                    | std::time::Instant                       |
| Shader source loading                        | Qt resource system, QFile                | std::fs                                  |

The Qt stencil letterboxes the viewport with an `AspectRatioWidget`. egui has no equivalent widget, so `utils/aspect_ratio.rs` keeps the same math and `main.rs` uses the result to center the GL viewport next to the sidebar.

Unlike the C++ reference, the rust gui framework `egui` also modifies the OpenGL context. `egui_glow::Painter::prepare_painting` runs `disable(CULL_FACE)`, `disable(DEPTH_TEST)`, `enable(BLEND)`, and `viewport(0, 0, full window)` in every frame, so I have to restore the state in `paint_gl` on every frame (instead of only in `init_gl`).

Each shape has a VAO and VBO which is regenerated each time param1 and param2 changes. To better organize the shapes, I created a `Builder` trait. Shapes implement the `build` function, which is passed into `Shape::new` to create a shape object with the vertex data.

### Collaboration/References

I used AI to translate the C++ stencil to Rust (commit e76d7a6). I also used it to refactor the lights and matrix transformations into enums, as in my raytracer code. 

I also used AI to help me figure out the GUI code for the Raytracer extra credit. I wanted to be able to display the raytraced output in another window with a progress bar.

### Known Bugs

N/A

### Extra Credit

#### Raytracer

The raytracer is added as a git submodule at `vendor/ray`. There is a Cargo feature named `raytracer` whcih gates the feature. The raytracer feature is enabled by default when you run `cargo run`, but can be disabled with `cargo run --no-default-features`.

The sidebar has a "Render" button that renders the loaded scene from wherever the camera is using the raytracer. The sidebar also contains controls for resolution, shadows, reflections, refraction, textures, supersampling, and recursion depth, which is turned into an in-memory `Ini` that is passed to the raytracer's `Config::from_ini` function.

The raytracer reads the scene file with its own parser, so it will draw textures that the rasterizer skips. It also reads the live `Camera` data from the realtime renderer and converts it into its own `Camera` object using `raytrace::camera_data`.

A full render could take a long time, so `raytrace::job` runs it on a background thread and sends the finished image back over a channel. I had to rewrite `RayTracer::render` because the original does not allow you to watch or stop a render in-progress, and I did not want to edit the original submodule. This `render` function adds an atomic pixel counter and an atomic cancel flag, which are needed for the progress bar and the Cancel button. 

Here are a few scenes at an arbitrary camera angle:

| Scene | Realtime | Raytraced |
| :---: | :------: | :-------: |
| `scenefiles/realtime/optional/recursive_sphere_4.json` | ![](student_outputs/realtime/extra_credit/arbitrary_recursive_sphere_4_realtime.png) | ![](student_outputs/realtime/extra_credit/arbitrary_recursive_sphere_4_raytraced.png) |
| `scenefiles/antialias/optional/mirror_primitives.json` | ![](student_outputs/realtime/extra_credit/arbitrary_mirror_primitives_realtime.png) | ![](student_outputs/realtime/extra_credit/arbitrary_mirror_primitives_raytraced.png) |

#### Mesh Rendering

The mesh renderer in `geometry/mesh.rs` loads a `.obj` file into a list of interleaved `[pos, normal]` vertices. The mesh then becomes a `Shape` with its own VAO and VBO.

The loader reads `v` and `f` lines, handles the `v/vt/vn` face format with 1-based and negative indices, and fan-triangulates faces with more than three corners. Each corner of a triangle gets the triangle's face normal.

Meshes do not depend on param1 and param2, so they are built once per scene in `Realtime::build_meshes` rather than rebuilt with the primitives. They are cached by file path.

| Input | Expected Output | Your Output |
| :---: | :-------------: | :---------: |
| `mesh.json` | ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/extra_credit_outputs/mesh.png) | ![](student_outputs/realtime/extra_credit/mesh.png) |
| `bunny_mesh.json` | ![](https://raw.githubusercontent.com/BrownCSCI1230/scenefiles/main/realtime/extra_credit_outputs/bunny_mesh.png) | ![](student_outputs/realtime/extra_credit/bunny_mesh.png) |
