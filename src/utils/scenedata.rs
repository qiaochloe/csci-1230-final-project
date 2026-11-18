use std::cell::RefCell;
use std::rc::Rc;

use glam::{Mat4, Vec3, Vec4};

// Enum of the types of virtual lights that might be in the scene
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LightType {
    #[default]
    LightPoint,
    LightDirectional,
    LightSpot,
}

// Enum of the types of primitives that might be in the scene
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PrimitiveType {
    #[default]
    PrimitiveCube,
    PrimitiveCone,
    PrimitiveCylinder,
    PrimitiveSphere,
    PrimitiveMesh,
}

// Enum of the types of transformations that can be applied
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TransformationType {
    #[default]
    TransformationTranslate,
    TransformationScale,
    TransformationRotate,
    TransformationMatrix,
}

// Type which can be used to store an RGBA color in floats [0,1]
pub type SceneColor = Vec4;

// Struct which contains the global color coefficients of a scene.
// These are multiplied with the object-specific materials in the lighting equation.
#[derive(Clone, Copy, Debug, Default)]
pub struct SceneGlobalData {
    pub ka: f32, // Ambient term
    pub kd: f32, // Diffuse term
    pub ks: f32, // Specular term
    pub kt: f32, // Transparency; used for extra credit (refraction)
}

// Struct which contains raw parsed data for a single light
#[derive(Clone, Debug, Default)]
pub struct SceneLight {
    pub id: i32,
    pub light_type: LightType,

    pub color: SceneColor,
    pub function: Vec3, // Attenuation function
    pub dir: Vec4,       // Not applicable to point lights

    pub penumbra: f32, // Only applicable to spot lights, in RADIANS
    pub angle: f32,    // Only applicable to spot lights, in RADIANS

    pub width: f32,
    pub height: f32, // No longer supported (area lights)
}

// Struct which contains data for a single light with CTM applied
#[derive(Clone, Debug, Default)]
pub struct SceneLightData {
    pub id: i32,
    pub light_type: LightType,

    pub color: SceneColor,
    pub function: Vec3, // Attenuation function

    pub pos: Vec4, // Position with CTM applied (Not applicable to directional lights)
    pub dir: Vec4, // Direction with CTM applied (Not applicable to point lights)

    pub penumbra: f32, // Only applicable to spot lights, in RADIANS
    pub angle: f32,    // Only applicable to spot lights, in RADIANS

    pub width: f32,
    pub height: f32, // No longer supported (area lights)
}

// Struct which contains data for the camera of a scene
#[derive(Clone, Copy, Debug, Default)]
pub struct SceneCameraData {
    pub pos: Vec4,
    pub look: Vec4,
    pub up: Vec4,

    pub height_angle: f32, // The height angle of the camera in RADIANS

    pub aperture: f32,     // Only applicable for depth of field
    pub focal_length: f32, // Only applicable for depth of field
}

// Struct which contains data for texture mapping files
#[derive(Clone, Debug, Default)]
pub struct SceneFileMap {
    pub is_used: bool,
    pub filename: String,

    pub repeat_u: f32,
    pub repeat_v: f32,
}

impl SceneFileMap {
    pub fn clear(&mut self) {
        self.is_used = false;
        self.repeat_u = 0.0;
        self.repeat_v = 0.0;
        self.filename = String::new();
    }
}

// Struct which contains data for a material (e.g. one which might be assigned to an object)
#[derive(Clone, Debug, Default)]
pub struct SceneMaterial {
    pub c_ambient: SceneColor,  // Ambient term
    pub c_diffuse: SceneColor,  // Diffuse term
    pub c_specular: SceneColor, // Specular term
    pub shininess: f32,         // Specular exponent

    pub c_reflective: SceneColor, // Used to weight contribution of reflected ray lighting (via multiplication)

    pub c_transparent: SceneColor, // Transparency;        used for extra credit (refraction)
    pub ior: f32,                  // Index of refraction; used for extra credit (refraction)

    pub texture_map: SceneFileMap, // Used for texture mapping
    pub blend: f32,                // Used for texture mapping

    pub c_emissive: SceneColor, // Not used
    pub bump_map: SceneFileMap, // Not used
}

impl SceneMaterial {
    pub fn clear(&mut self) {
        self.c_ambient = Vec4::ZERO;
        self.c_diffuse = Vec4::ZERO;
        self.c_specular = Vec4::ZERO;
        self.shininess = 0.0;

        self.c_reflective = Vec4::ZERO;

        self.c_transparent = Vec4::ZERO;
        self.ior = 0.0;

        self.texture_map.clear();
        self.blend = 0.0;

        self.c_emissive = Vec4::ZERO;
        self.bump_map.clear();
    }
}

// Struct which contains data for a single primitive in a scene
#[derive(Clone, Debug, Default)]
pub struct ScenePrimitive {
    pub primitive_type: PrimitiveType,
    pub material: SceneMaterial,
    pub meshfile: String, // Used for triangle meshes
}

// Struct which contains data for a transformation.
#[derive(Clone, Debug)]
pub struct SceneTransformation {
    pub transformation_type: TransformationType,

    pub translate: Vec3, // Only applicable when translating. Defines t_x, t_y, and t_z, the amounts to translate by, along each axis.
    pub scale: Vec3,     // Only applicable when scaling.     Defines s_x, s_y, and s_z, the amounts to scale by, along each axis.
    pub rotate: Vec3,    // Only applicable when rotating.    Defines the axis of rotation; should be a unit vector.
    pub angle: f32,      // Only applicable when rotating.    Defines the angle to rotate by in RADIANS, following the right-hand rule.
    pub matrix: Mat4,    // Only applicable when transforming by a custom matrix. This is that custom matrix.
}

impl Default for SceneTransformation {
    fn default() -> Self {
        SceneTransformation {
            transformation_type: TransformationType::default(),
            translate: Vec3::ZERO,
            scale: Vec3::ZERO,
            rotate: Vec3::ZERO,
            angle: 0.0,
            matrix: Mat4::IDENTITY,
        }
    }
}

// A shared, mutable reference to a SceneNode. Nodes can be shared between
// multiple parents (template groups referenced from several places in the
// scene graph), which is why this isn't a plain owned Vec<SceneNode>.
pub type SceneNodeRef = Rc<RefCell<SceneNode>>;

// Struct which represents a node in the scene graph/tree, to be parsed by the student's `SceneParser`.
#[derive(Clone, Debug, Default)]
pub struct SceneNode {
    pub transformations: Vec<SceneTransformation>, // Note the order of transformations described in lab 5
    pub primitives: Vec<ScenePrimitive>,
    pub lights: Vec<SceneLight>,
    pub children: Vec<SceneNodeRef>,
}
