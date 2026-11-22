use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::PI;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use glam::{Mat4, Vec3, Vec4};
use serde_json::Value;

use super::scenedata::{
    LightType, PrimitiveType, SceneCameraData, SceneFileMap, SceneGlobalData, SceneLight,
    SceneMaterial, SceneNode, SceneNodeRef, ScenePrimitive, SceneTransformation,
};

// This struct parses the scene graph specified by the CS123 Xml (now JSON) file format.
// Students, please ignore this file.
pub struct ScenefileReader {
    // The filename should be contained within this parser implementation.
    // If you want to parse a new file, instantiate a different parser.
    file_name: String,
    templates: HashMap<String, SceneNodeRef>,
    global_data: SceneGlobalData,
    camera_data: SceneCameraData,
    root: SceneNodeRef,
    nodes: Vec<SceneNodeRef>,
}

impl ScenefileReader {
    // Create a ScenefileReader, passing it the scene file.
    pub fn new(filename: String) -> Self {
        let root: SceneNodeRef = Rc::new(RefCell::new(SceneNode::default()));
        ScenefileReader {
            file_name: filename,
            templates: HashMap::new(),
            global_data: SceneGlobalData::default(),
            camera_data: SceneCameraData::default(),
            root: root.clone(),
            nodes: vec![root],
        }
    }

    pub fn get_global_data(&self) -> SceneGlobalData {
        self.global_data
    }

    pub fn get_camera_data(&self) -> SceneCameraData {
        self.camera_data
    }

    pub fn get_root_node(&self) -> SceneNodeRef {
        self.root.clone()
    }

    // This is where it all goes down...
    pub fn read_json(&mut self) -> bool {
        // Read the file
        let contents = match std::fs::read_to_string(&self.file_name) {
            Ok(contents) => contents,
            Err(_) => {
                println!("could not open {}", self.file_name);
                return false;
            }
        };

        // Load the JSON document
        let doc: Value = match serde_json::from_str(&contents) {
            Ok(doc) => doc,
            Err(e) => {
                println!("could not parse {}", self.file_name);
                println!("parse error: {}", e);
                return false;
            }
        };

        let scenefile = match doc.as_object() {
            Some(obj) => obj,
            None => {
                println!("document is not an object");
                return false;
            }
        };

        if !scenefile.contains_key("globalData") {
            println!("missing required field \"globalData\" on root object");
            return false;
        }
        if !scenefile.contains_key("cameraData") {
            println!("missing required field \"cameraData\" on root object");
            return false;
        }

        let required_fields = ["globalData", "cameraData"];
        let optional_fields = ["name", "groups", "templateGroups"];
        // If other fields are present, raise an error
        for field in scenefile.keys() {
            if !required_fields.contains(&field.as_str())
                && !optional_fields.contains(&field.as_str())
            {
                println!("unknown field \"{}\" on root object", field);
                return false;
            }
        }

        // Parse the global data
        if !self.parse_global_data(&scenefile["globalData"]) {
            println!("could not parse \"globalData\"");
            return false;
        }

        // Parse the camera data
        if !self.parse_camera_data(&scenefile["cameraData"]) {
            println!("could not parse \"cameraData\"");
            return false;
        }

        // Parse the template groups
        if let Some(template_groups) = scenefile.get("templateGroups") {
            if !self.parse_template_groups(template_groups) {
                return false;
            }
        }

        // Parse the groups
        if let Some(groups) = scenefile.get("groups") {
            let root = self.root.clone();
            if !self.parse_groups(groups, &root) {
                return false;
            }
        }

        println!("Finished reading {}", self.file_name);
        true
    }

    /// Parse a globalData field and fill in self.global_data.
    fn parse_global_data(&mut self, global_data: &Value) -> bool {
        let Some(global_data) = global_data.as_object() else {
            println!("globalData must be an object");
            return false;
        };

        let required_fields = ["ambientCoeff", "diffuseCoeff", "specularCoeff"];
        let optional_fields = ["transparentCoeff"];
        for field in global_data.keys() {
            if !required_fields.contains(&field.as_str())
                && !optional_fields.contains(&field.as_str())
            {
                println!("unknown field \"{}\" on globalData object", field);
                return false;
            }
        }
        for field in required_fields {
            if !global_data.contains_key(field) {
                println!("missing required field \"{}\" on globalData object", field);
                return false;
            }
        }

        // Parse the global data
        match global_data["ambientCoeff"].as_f64() {
            Some(v) => self.global_data.ka = v as f32,
            None => {
                println!("globalData ambientCoeff must be a floating-point value");
                return false;
            }
        }
        match global_data["diffuseCoeff"].as_f64() {
            Some(v) => self.global_data.kd = v as f32,
            None => {
                println!("globalData diffuseCoeff must be a floating-point value");
                return false;
            }
        }
        match global_data["specularCoeff"].as_f64() {
            Some(v) => self.global_data.ks = v as f32,
            None => {
                println!("globalData specularCoeff must be a floating-point value");
                return false;
            }
        }
        if let Some(transparent) = global_data.get("transparentCoeff") {
            match transparent.as_f64() {
                Some(v) => self.global_data.kt = v as f32,
                None => {
                    println!("globalData transparentCoeff must be a floating-point value");
                    return false;
                }
            }
        }

        true
    }

    /// Parse a Light and add a new SceneLight to node.lights.
    fn parse_light_data(&mut self, light_data: &Value, node: &SceneNodeRef) -> bool {
        let Some(light_data) = light_data.as_object() else {
            println!("light object must be an object");
            return false;
        };

        let required_fields = ["type", "color"];
        let optional_fields = ["name", "attenuationCoeff", "direction", "penumbra", "angle"];
        for field in light_data.keys() {
            if !required_fields.contains(&field.as_str())
                && !optional_fields.contains(&field.as_str())
            {
                println!("unknown field \"{}\" on light object", field);
                return false;
            }
        }
        for field in required_fields {
            if !light_data.contains_key(field) {
                println!("missing required field \"{}\" on light object", field);
                return false;
            }
        }

        // Create a default light
        let mut light = SceneLight {
            id: 0,
            light_type: LightType::Point,
            color: Vec4::ZERO,
            function: Vec3::new(1.0, 0.0, 0.0),
            dir: Vec4::new(0.0, 0.0, 0.0, 0.0),
            penumbra: 0.0,
            angle: 0.0,
            width: 0.0,
            height: 0.0,
        };

        // parse the color
        let Some(color_array) = light_data["color"].as_array() else {
            println!("light color must be of type array");
            return false;
        };
        if color_array.len() != 3 {
            println!("light color must be of size 3");
            return false;
        }
        let (Some(r), Some(g), Some(b)) = (
            color_array[0].as_f64(),
            color_array[1].as_f64(),
            color_array[2].as_f64(),
        ) else {
            println!("light color must contain floating-point values");
            return false;
        };
        light.color.x = r as f32;
        light.color.y = g as f32;
        light.color.z = b as f32;

        // parse the type
        let Some(light_type) = light_data["type"].as_str() else {
            println!("light type must be of type string");
            return false;
        };

        // parse directional light
        if light_type == "directional" {
            light.light_type = LightType::Directional;

            // parse direction
            let Some(direction) = light_data.get("direction") else {
                println!("directional light must contain field \"direction\"");
                return false;
            };
            let Some(direction_array) = direction.as_array() else {
                println!("directional light direction must be of type array");
                return false;
            };
            if direction_array.len() != 3 {
                println!("directional light direction must be of size 3");
                return false;
            }
            let (Some(x), Some(y), Some(z)) = (
                direction_array[0].as_f64(),
                direction_array[1].as_f64(),
                direction_array[2].as_f64(),
            ) else {
                println!("directional light direction must contain floating-point values");
                return false;
            };
            light.dir.x = x as f32;
            light.dir.y = y as f32;
            light.dir.z = z as f32;
        } else if light_type == "point" {
            light.light_type = LightType::Point;

            // parse the attenuation coefficient
            let Some(attenuation) = light_data.get("attenuationCoeff") else {
                println!("point light must contain field \"attenuationCoeff\"");
                return false;
            };
            let Some(attenuation_array) = attenuation.as_array() else {
                println!("point light attenuationCoeff must be of type array");
                return false;
            };
            if attenuation_array.len() != 3 {
                println!("point light attenuationCoeff must be of size 3");
                return false;
            }
            let (Some(x), Some(y), Some(z)) = (
                attenuation_array[0].as_f64(),
                attenuation_array[1].as_f64(),
                attenuation_array[2].as_f64(),
            ) else {
                println!("point light attenuationCoeff must contain floating-point values");
                return false;
            };
            light.function.x = x as f32;
            light.function.y = y as f32;
            light.function.z = z as f32;
        } else if light_type == "spot" {
            let point_required_fields = ["direction", "penumbra", "angle", "attenuationCoeff"];
            for field in point_required_fields {
                if !light_data.contains_key(field) {
                    println!("missing required field \"{}\" on spotlight object", field);
                    return false;
                }
            }
            light.light_type = LightType::Spot;

            // parse direction
            let Some(direction_array) = light_data["direction"].as_array() else {
                println!("spotlight direction must be of type array");
                return false;
            };
            if direction_array.len() != 3 {
                println!("spotlight direction must be of size 3");
                return false;
            }
            let (Some(x), Some(y), Some(z)) = (
                direction_array[0].as_f64(),
                direction_array[1].as_f64(),
                direction_array[2].as_f64(),
            ) else {
                println!("spotlight direction must contain floating-point values");
                return false;
            };
            light.dir.x = x as f32;
            light.dir.y = y as f32;
            light.dir.z = z as f32;

            // parse attenuation coefficient
            let Some(attenuation_array) = light_data["attenuationCoeff"].as_array() else {
                println!("spotlight attenuationCoeff must be of type array");
                return false;
            };
            if attenuation_array.len() != 3 {
                println!("spotlight attenuationCoeff must be of size 3");
                return false;
            }
            let (Some(x), Some(y), Some(z)) = (
                attenuation_array[0].as_f64(),
                attenuation_array[1].as_f64(),
                attenuation_array[2].as_f64(),
            ) else {
                println!("spotlight direction must contain floating-point values");
                return false;
            };
            light.function.x = x as f32;
            light.function.y = y as f32;
            light.function.z = z as f32;

            // parse penumbra
            let Some(penumbra) = light_data["penumbra"].as_f64() else {
                println!("spotlight penumbra must be of type float");
                return false;
            };
            light.penumbra = (penumbra as f32) * PI / 180.0;

            // parse angle
            let Some(angle) = light_data["angle"].as_f64() else {
                println!("spotlight angle must be of type float");
                return false;
            };
            light.angle = (angle as f32) * PI / 180.0;
        } else {
            println!("unknown light type \"{}\"", light_type);
            return false;
        }

        node.borrow_mut().lights.push(light);

        true
    }

    /// Parse cameraData and fill in self.camera_data.
    fn parse_camera_data(&mut self, cameradata: &Value) -> bool {
        let Some(cameradata) = cameradata.as_object() else {
            println!("cameraData must be an object");
            return false;
        };

        let required_fields = ["position", "up", "heightAngle"];
        let optional_fields = ["aperture", "focalLength", "look", "focus"];
        for field in cameradata.keys() {
            if !required_fields.contains(&field.as_str())
                && !optional_fields.contains(&field.as_str())
            {
                println!("unknown field \"{}\" on cameraData object", field);
                return false;
            }
        }
        for field in required_fields {
            if !cameradata.contains_key(field) {
                println!("missing required field \"{}\" on cameraData object", field);
                return false;
            }
        }

        // Must have either look or focus, but not both
        if cameradata.contains_key("look") && cameradata.contains_key("focus") {
            println!("cameraData cannot contain both \"look\" and \"focus\"");
            return false;
        }

        // Parse the camera data
        let Some(position) = cameradata["position"].as_array() else {
            println!("cameraData position must be an array");
            return false;
        };
        if position.len() != 3 {
            println!("cameraData position must have 3 elements");
            return false;
        }
        let (Some(x), Some(y), Some(z)) = (
            position[0].as_f64(),
            position[1].as_f64(),
            position[2].as_f64(),
        ) else {
            println!("cameraData position must be a floating-point value");
            return false;
        };
        self.camera_data.pos.x = x as f32;
        self.camera_data.pos.y = y as f32;
        self.camera_data.pos.z = z as f32;
        self.camera_data.pos.w = 1.0;

        let Some(up) = cameradata["up"].as_array() else {
            println!("cameraData up must be an array");
            return false;
        };
        if up.len() != 3 {
            println!("cameraData up must have 3 elements");
            return false;
        }
        let (Some(x), Some(y), Some(z)) = (up[0].as_f64(), up[1].as_f64(), up[2].as_f64()) else {
            println!("cameraData up must be a floating-point value");
            return false;
        };
        self.camera_data.up.x = x as f32;
        self.camera_data.up.y = y as f32;
        self.camera_data.up.z = z as f32;
        self.camera_data.up.w = 0.0;

        let Some(height_angle) = cameradata["heightAngle"].as_f64() else {
            println!("cameraData heightAngle must be a floating-point value");
            return false;
        };
        self.camera_data.height_angle = (height_angle as f32) * PI / 180.0;

        if let Some(aperture) = cameradata.get("aperture") {
            match aperture.as_f64() {
                Some(v) => self.camera_data.aperture = v as f32,
                None => {
                    println!("cameraData aperture must be a floating-point value");
                    return false;
                }
            }
        }

        if let Some(focal_length) = cameradata.get("focalLength") {
            match focal_length.as_f64() {
                Some(v) => self.camera_data.focal_length = v as f32,
                None => {
                    println!("cameraData focalLength must be a floating-point value");
                    return false;
                }
            }
        }

        // Parse the look or focus
        // if the focus is specified, we will convert it to a look vector later
        if let Some(look) = cameradata.get("look") {
            let Some(look_array) = look.as_array() else {
                println!("cameraData look must be an array");
                return false;
            };
            if look_array.len() != 3 {
                println!("cameraData look must have 3 elements");
                return false;
            }
            let (Some(x), Some(y), Some(z)) = (
                look_array[0].as_f64(),
                look_array[1].as_f64(),
                look_array[2].as_f64(),
            ) else {
                println!("cameraData look must be a floating-point value");
                return false;
            };
            self.camera_data.look.x = x as f32;
            self.camera_data.look.y = y as f32;
            self.camera_data.look.z = z as f32;
            self.camera_data.look.w = 0.0;
        } else if let Some(focus) = cameradata.get("focus") {
            let Some(focus_array) = focus.as_array() else {
                println!("cameraData focus must be an array");
                return false;
            };
            if focus_array.len() != 3 {
                println!("cameraData focus must have 3 elements");
                return false;
            }
            let (Some(x), Some(y), Some(z)) = (
                focus_array[0].as_f64(),
                focus_array[1].as_f64(),
                focus_array[2].as_f64(),
            ) else {
                println!("cameraData focus must be a floating-point value");
                return false;
            };
            self.camera_data.look.x = x as f32;
            self.camera_data.look.y = y as f32;
            self.camera_data.look.z = z as f32;
            self.camera_data.look.w = 1.0;
        }

        // Convert the focus point (stored in the look vector) into a
        // look vector from the camera position to that focus point.
        if cameradata.contains_key("focus") {
            self.camera_data.look -= self.camera_data.pos;
        }

        true
    }

    fn parse_template_groups(&mut self, template_groups: &Value) -> bool {
        let Some(template_groups_array) = template_groups.as_array() else {
            println!("templateGroups must be an array");
            return false;
        };

        for template_group in template_groups_array {
            let Some(template_group) = template_group.as_object() else {
                println!("templateGroup items must be of type object");
                return false;
            };

            if !self.parse_template_group_data(template_group) {
                return false;
            }
        }

        true
    }

    fn parse_template_group_data(
        &mut self,
        template_group: &serde_json::Map<String, Value>,
    ) -> bool {
        let required_fields = ["name"];
        let optional_fields = [
            "translate",
            "rotate",
            "scale",
            "matrix",
            "lights",
            "primitives",
            "groups",
        ];
        for field in template_group.keys() {
            if !required_fields.contains(&field.as_str())
                && !optional_fields.contains(&field.as_str())
            {
                println!("unknown field \"{}\" on templateGroup object", field);
                return false;
            }
        }
        for field in required_fields {
            if !template_group.contains_key(field) {
                println!(
                    "missing required field \"{}\" on templateGroup object",
                    field
                );
                return false;
            }
        }

        let Some(name) = template_group["name"].as_str() else {
            println!("templateGroup name must be a string");
            return false;
        };
        if self.templates.contains_key(name) {
            println!("templateGroups cannot have the same name");
        }

        let template_node: SceneNodeRef = Rc::new(RefCell::new(SceneNode::default()));
        self.nodes.push(template_node.clone());
        self.templates
            .insert(name.to_string(), template_node.clone());

        self.parse_group_data(template_group, &template_node)
    }

    /// Parse a group object and create a new SceneNode in self.nodes.
    /// NAME OF NODE CANNOT REFERENCE TEMPLATE NODE
    fn parse_group_data(
        &mut self,
        object: &serde_json::Map<String, Value>,
        node: &SceneNodeRef,
    ) -> bool {
        let optional_fields = [
            "name",
            "translate",
            "rotate",
            "scale",
            "matrix",
            "lights",
            "primitives",
            "groups",
        ];
        for field in object.keys() {
            if !optional_fields.contains(&field.as_str()) {
                println!("unknown field \"{}\" on group object", field);
                return false;
            }
        }

        // parse translation if defined
        if let Some(translate) = object.get("translate") {
            let Some(translate_array) = translate.as_array() else {
                println!("group translate must be of type array");
                return false;
            };
            if translate_array.len() != 3 {
                println!("group translate must have 3 elements");
                return false;
            }
            let (Some(x), Some(y), Some(z)) = (
                translate_array[0].as_f64(),
                translate_array[1].as_f64(),
                translate_array[2].as_f64(),
            ) else {
                println!("group translate must contain floating-point values");
                return false;
            };

            let translation =
                SceneTransformation::Translate(Vec3::new(x as f32, y as f32, z as f32));

            node.borrow_mut().transformations.push(translation);
        }

        // parse rotation if defined
        if let Some(rotate) = object.get("rotate") {
            let Some(rotate_array) = rotate.as_array() else {
                println!("group rotate must be of type array");
                return false;
            };
            if rotate_array.len() != 4 {
                println!("group rotate must have 4 elements");
                return false;
            }
            let (Some(x), Some(y), Some(z), Some(angle)) = (
                rotate_array[0].as_f64(),
                rotate_array[1].as_f64(),
                rotate_array[2].as_f64(),
                rotate_array[3].as_f64(),
            ) else {
                println!("group rotate must contain floating-point values");
                return false;
            };

            let rotation = SceneTransformation::Rotate {
                axis: Vec3::new(x as f32, y as f32, z as f32),
                angle: (angle as f32) * PI / 180.0,
            };

            node.borrow_mut().transformations.push(rotation);
        }

        // parse scale if defined
        if let Some(scale) = object.get("scale") {
            let Some(scale_array) = scale.as_array() else {
                println!("group scale must be of type array");
                return false;
            };
            if scale_array.len() != 3 {
                println!("group scale must have 3 elements");
                return false;
            }
            let (Some(x), Some(y), Some(z)) = (
                scale_array[0].as_f64(),
                scale_array[1].as_f64(),
                scale_array[2].as_f64(),
            ) else {
                println!("group scale must contain floating-point values");
                return false;
            };

            let scale_transform =
                SceneTransformation::Scale(Vec3::new(x as f32, y as f32, z as f32));

            node.borrow_mut().transformations.push(scale_transform);
        }

        // parse matrix if defined
        if let Some(matrix) = object.get("matrix") {
            let Some(matrix_array) = matrix.as_array() else {
                println!("group matrix must be of type array of array");
                return false;
            };
            if matrix_array.len() != 4 {
                println!("group matrix must be 4x4");
                return false;
            }

            let mut cols = [[0.0f32; 4]; 4];
            for (row_index, row) in matrix_array.iter().enumerate() {
                let Some(row_array) = row.as_array() else {
                    println!("group matrix must be of type array of array");
                    return false;
                };
                if row_array.len() != 4 {
                    println!("group matrix must be 4x4");
                    return false;
                }

                for (col_index, val) in row_array.iter().enumerate() {
                    let Some(val) = val.as_f64() else {
                        println!("group matrix must contain all floating-point values");
                        return false;
                    };
                    // fill in column-wise
                    cols[col_index][row_index] = val as f32;
                }
            }
            let matrix_transformation = SceneTransformation::Matrix(Mat4::from_cols_array(&[
                cols[0][0], cols[0][1], cols[0][2], cols[0][3], cols[1][0], cols[1][1], cols[1][2],
                cols[1][3], cols[2][0], cols[2][1], cols[2][2], cols[2][3], cols[3][0], cols[3][1],
                cols[3][2], cols[3][3],
            ]));

            node.borrow_mut()
                .transformations
                .push(matrix_transformation);
        }

        // parse lights if any
        if let Some(lights) = object.get("lights") {
            let Some(lights_array) = lights.as_array() else {
                println!("group lights must be of type array");
                return false;
            };
            for light in lights_array {
                if !light.is_object() {
                    println!("light must be of type object");
                    return false;
                }

                if !self.parse_light_data(light, node) {
                    return false;
                }
            }
        }

        // parse primitives if any
        if let Some(primitives) = object.get("primitives") {
            let Some(primitives_array) = primitives.as_array() else {
                println!("group primitives must be of type array");
                return false;
            };
            for primitive in primitives_array {
                let Some(primitive) = primitive.as_object() else {
                    println!("primitive must be of type object");
                    return false;
                };

                if !self.parse_primitive(primitive, node) {
                    return false;
                }
            }
        }

        // parse children groups if any
        if let Some(groups) = object.get("groups") {
            if !self.parse_groups(groups, node) {
                return false;
            }
        }

        true
    }

    fn parse_groups(&mut self, groups: &Value, parent: &SceneNodeRef) -> bool {
        let Some(groups_array) = groups.as_array() else {
            println!("groups must be of type array");
            return false;
        };

        for group in groups_array {
            let Some(group_data) = group.as_object() else {
                println!("group items must be of type object");
                return false;
            };

            if let Some(name) = group_data.get("name") {
                let Some(name) = name.as_str() else {
                    println!("group name must be of type string");
                    return false;
                };

                // if its a reference to a template group append it
                if let Some(template) = self.templates.get(name) {
                    parent.borrow_mut().children.push(template.clone());
                    continue;
                }
            }

            let node: SceneNodeRef = Rc::new(RefCell::new(SceneNode::default()));
            self.nodes.push(node.clone());
            parent.borrow_mut().children.push(node.clone());

            if !self.parse_group_data(group_data, &node) {
                return false;
            }
        }

        true
    }

    /// Parse a primitive object into node.
    fn parse_primitive(
        &mut self,
        prim: &serde_json::Map<String, Value>,
        node: &SceneNodeRef,
    ) -> bool {
        let required_fields = ["type"];
        let optional_fields = [
            "meshFile",
            "ambient",
            "diffuse",
            "specular",
            "emissive",
            "reflective",
            "transparent",
            "shininess",
            "ior",
            "blend",
            "textureFile",
            "textureU",
            "textureV",
            "bumpMapFile",
            "bumpMapU",
            "bumpMapV",
        ];
        for field in prim.keys() {
            if !required_fields.contains(&field.as_str())
                && !optional_fields.contains(&field.as_str())
            {
                println!("unknown field \"{}\" on primitive object", field);
                return false;
            }
        }
        for field in required_fields {
            if !prim.contains_key(field) {
                println!("missing required field \"{}\" on primitive object", field);
                return false;
            }
        }

        let Some(prim_type) = prim["type"].as_str() else {
            println!("primitive type must be of type string");
            return false;
        };

        let basepath: PathBuf = Path::new(&self.file_name)
            .parent()
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .unwrap_or_default();

        let primitive_type = match prim_type {
            "sphere" => PrimitiveType::Sphere,
            "cube" => PrimitiveType::Cube,
            "cylinder" => PrimitiveType::Cylinder,
            "cone" => PrimitiveType::Cone,
            "mesh" => {
                let Some(mesh_file) = prim.get("meshFile") else {
                    println!("primitive type mesh must contain field meshFile");
                    return false;
                };
                let Some(mesh_file) = mesh_file.as_str() else {
                    println!("primitive meshFile must be of type string");
                    return false;
                };

                PrimitiveType::Mesh(basepath.join(mesh_file).to_string_lossy().into_owned())
            }
            other => {
                println!("unknown primitive type \"{}\"", other);
                return false;
            }
        };

        // Default material
        let mut material = SceneMaterial::default();
        material.c_diffuse.x = 1.0;
        material.c_diffuse.y = 1.0;
        material.c_diffuse.z = 1.0;

        let mut primitive = ScenePrimitive {
            primitive_type,
            material,
        };

        if let Some(ambient) = prim.get("ambient") {
            let Some(ambient_array) = ambient.as_array() else {
                println!("primitive ambient must be of type array");
                return false;
            };
            if ambient_array.len() != 3 {
                println!("primitive ambient array must be of size 3");
                return false;
            }
            for i in 0..3 {
                let Some(v) = ambient_array[i].as_f64() else {
                    println!("primitive ambient must contain floating-point values");
                    return false;
                };
                primitive.material.c_ambient[i] = v as f32;
            }
        }

        if let Some(diffuse) = prim.get("diffuse") {
            let Some(diffuse_array) = diffuse.as_array() else {
                println!("primitive diffuse must be of type array");
                return false;
            };
            if diffuse_array.len() != 3 {
                println!("primitive diffuse array must be of size 3");
                return false;
            }
            for i in 0..3 {
                let Some(v) = diffuse_array[i].as_f64() else {
                    println!("primitive diffuse must contain floating-point values");
                    return false;
                };
                primitive.material.c_diffuse[i] = v as f32;
            }
        }

        if let Some(specular) = prim.get("specular") {
            let Some(specular_array) = specular.as_array() else {
                println!("primitive specular must be of type array");
                return false;
            };
            if specular_array.len() != 3 {
                println!("primitive specular array must be of size 3");
                return false;
            }
            for i in 0..3 {
                let Some(v) = specular_array[i].as_f64() else {
                    println!("primitive specular must contain floating-point values");
                    return false;
                };
                primitive.material.c_specular[i] = v as f32;
            }
        }

        if let Some(emissive) = prim.get("emissive") {
            let Some(emissive_array) = emissive.as_array() else {
                println!("primitive emissive must be of type array");
                return false;
            };
            if emissive_array.len() != 3 {
                println!("primitive emissive array must be of size 3");
                return false;
            }
            for i in 0..3 {
                let Some(v) = emissive_array[i].as_f64() else {
                    println!("primitive emissive must contain floating-point values");
                    return false;
                };
                primitive.material.c_emissive[i] = v as f32;
            }
        }

        if let Some(reflective) = prim.get("reflective") {
            let Some(reflective_array) = reflective.as_array() else {
                println!("primitive reflective must be of type array");
                return false;
            };
            if reflective_array.len() != 3 {
                println!("primitive reflective array must be of size 3");
                return false;
            }
            for i in 0..3 {
                let Some(v) = reflective_array[i].as_f64() else {
                    println!("primitive reflective must contain floating-point values");
                    return false;
                };
                primitive.material.c_reflective[i] = v as f32;
            }
        }

        if let Some(transparent) = prim.get("transparent") {
            let Some(transparent_array) = transparent.as_array() else {
                println!("primitive transparent must be of type array");
                return false;
            };
            if transparent_array.len() != 3 {
                println!("primitive transparent array must be of size 3");
                return false;
            }
            for i in 0..3 {
                let Some(v) = transparent_array[i].as_f64() else {
                    println!("primitive transparent must contain floating-point values");
                    return false;
                };
                primitive.material.c_transparent[i] = v as f32;
            }
        }

        if let Some(shininess) = prim.get("shininess") {
            let Some(shininess) = shininess.as_f64() else {
                println!("primitive shininess must be of type float");
                return false;
            };
            primitive.material.shininess = shininess as f32;
        }

        if let Some(ior) = prim.get("ior") {
            let Some(ior) = ior.as_f64() else {
                println!("primitive ior must be of type float");
                return false;
            };
            primitive.material.ior = ior as f32;
        }

        if let Some(blend) = prim.get("blend") {
            let Some(blend) = blend.as_f64() else {
                println!("primitive blend must be of type float");
                return false;
            };
            primitive.material.blend = blend as f32;
        }

        if let Some(texture_file) = prim.get("textureFile") {
            let Some(texture_file) = texture_file.as_str() else {
                println!("primitive textureFile must be of type string");
                return false;
            };

            primitive.material.texture_map = Some(SceneFileMap {
                filename: basepath.join(texture_file).to_string_lossy().into_owned(),
                repeat_u: prim.get("textureU").and_then(Value::as_f64).unwrap_or(1.0) as f32,
                repeat_v: prim.get("textureV").and_then(Value::as_f64).unwrap_or(1.0) as f32,
            });
        }

        if let Some(bump_map_file) = prim.get("bumpMapFile") {
            let Some(bump_map_file) = bump_map_file.as_str() else {
                println!("primitive bumpMapFile must be of type string");
                return false;
            };

            primitive.material.bump_map = Some(SceneFileMap {
                filename: basepath.join(bump_map_file).to_string_lossy().into_owned(),
                repeat_u: prim.get("bumpMapU").and_then(Value::as_f64).unwrap_or(1.0) as f32,
                repeat_v: prim.get("bumpMapV").and_then(Value::as_f64).unwrap_or(1.0) as f32,
            });
        }

        node.borrow_mut().primitives.push(primitive);

        true
    }
}
