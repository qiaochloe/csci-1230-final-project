use crate::utils::scenedata::{
    LightType, SceneCameraData, SceneGlobalData, SceneLightData, SceneLightKind, SceneNode,
    ScenePrimitive, SceneTransformation,
};
use crate::utils::scenefilereader::ScenefileReader;

use glam::{Mat4, Vec4};
use std::cell::RefCell;
use std::rc::Rc;

// Struct which contains all the data needed to render a scene
#[derive(Clone, Debug, Default)]
pub struct RenderData {
    pub global_data: SceneGlobalData,
    pub camera_data: SceneCameraData,
    pub lights: Vec<SceneLightData>,
    pub shapes: Vec<RenderShapeData>,
}

// Struct which contains data for a single primitive, to be used for rendering
#[derive(Clone, Debug)]
pub struct RenderShapeData {
    pub primitive: ScenePrimitive,
    pub ctm: Mat4, // the cumulative transformation matrix
}

pub struct SceneParser;

impl SceneParser {
    // Parse the scene and store the results in render_data.
    /// Returns whether the parse was successful.
    pub fn parse(filepath: &str, render_data: &mut RenderData) -> bool {
        let mut file_reader = ScenefileReader::new(filepath.to_string());
        if !file_reader.read_json() {
            return false;
        }

        render_data.global_data = file_reader.get_global_data();
        render_data.camera_data = file_reader.get_camera_data();
        SceneParser::parse_helper(&file_reader.get_root_node(), render_data, Mat4::IDENTITY);

        true
    }

    fn parse_helper(curr: &Rc<RefCell<SceneNode>>, render_data: &mut RenderData, parent_ctm: Mat4) {
        let mut ctm = parent_ctm;
        for transform in &curr.borrow().transformations {
            match transform {
                SceneTransformation::Translate(vec) => {
                    ctm *= glam::Mat4::from_translation(*vec);
                }
                SceneTransformation::Scale(vec) => {
                    ctm *= glam::Mat4::from_scale(*vec);
                }
                SceneTransformation::Rotate { axis, angle } => {
                    ctm *= glam::Mat4::from_axis_angle((*axis).normalize(), *angle)
                }
                SceneTransformation::Matrix(mat) => ctm *= mat,
            }
        }

        for primitive in &curr.borrow().primitives {
            render_data.shapes.push(RenderShapeData {
                primitive: primitive.clone(),
                ctm,
            });
        }

        for light in &curr.borrow().lights {
            let pos = (ctm * Vec4::new(0.0, 0.0, 0.0, 1.0)).truncate();
            let dir = (ctm * light.dir).truncate();
            let kind = match light.light_type {
                LightType::Point => SceneLightKind::Point {
                    pos,
                    function: light.function,
                },
                LightType::Directional => SceneLightKind::Directional { dir },
                LightType::Spot => SceneLightKind::Spot {
                    pos,
                    dir,
                    function: light.function,
                    penumbra: light.penumbra,
                    angle: light.angle,
                },
            };
            render_data.lights.push(SceneLightData {
                id: light.id,
                color: light.color,
                kind,
            })
        }

        for child in &curr.borrow().children {
            SceneParser::parse_helper(child, render_data, ctm);
        }
    }
}
