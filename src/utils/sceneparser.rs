use glam::Mat4;

use super::scenedata::{SceneCameraData, SceneGlobalData, SceneLightData, ScenePrimitive};
use super::scenefilereader::ScenefileReader;

// Struct which contains data for a single primitive, to be used for rendering
#[derive(Clone, Debug, Default)]
pub struct RenderShapeData {
    pub primitive: ScenePrimitive,
    pub ctm: Mat4, // the cumulative transformation matrix
}

// Struct which contains all the data needed to render a scene
#[derive(Clone, Debug, Default)]
pub struct RenderData {
    pub global_data: SceneGlobalData,
    pub camera_data: SceneCameraData,

    pub lights: Vec<SceneLightData>,
    pub shapes: Vec<RenderShapeData>,
}

pub struct SceneParser;

impl SceneParser {
    // Parse the scene and store the results in render_data.
    // @param filepath     The path of the scene file to load.
    // @param render_data  On return, this will contain the metadata of the loaded scene.
    // @return             A boolean value indicating whether the parse was successful.
    pub fn parse(filepath: &str, render_data: &mut RenderData) -> bool {
        let mut file_reader = ScenefileReader::new(filepath.to_string());
        if !file_reader.read_json() {
            return false;
        }

        // TODO: Use your Lab 5 code here
        let _ = render_data;
        let _ = &file_reader;

        true
    }
}
