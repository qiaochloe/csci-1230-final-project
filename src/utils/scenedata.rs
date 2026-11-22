use std::cell::RefCell;
use std::rc::Rc;

use glam::{Mat4, Vec3, Vec4};

/// Enum of the types of virtual lights that might be in the scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightType {
    Point,
    Directional,
    Spot,
}

/// Enum of the types of primitives that might be in the scene.
#[derive(Clone, Debug)]
pub enum PrimitiveType {
    Cube,
    Cone,
    Cylinder,
    Sphere,
    Mesh(String), // Path to the mesh file
}

/// Type which can be used to store an RGBA color in floats [0,1].
pub type SceneColor = Vec4;

/// Contains the global color coefficients of a scene.
/// These are multiplied with the object-specific materials in the lighting equation.
#[derive(Clone, Copy, Debug, Default)]
pub struct SceneGlobalData {
    pub ka: f32, // Ambient term
    pub kd: f32, // Diffuse term
    pub ks: f32, // Specular term
    pub kt: f32, // Transparency; used for extra credit (refraction)
}

/// Contains raw parsed data for a single light (pre-CTM).
#[derive(Clone, Copy, Debug)]
pub struct SceneLight {
    pub id: i32,
    pub light_type: LightType,

    pub color: SceneColor,
    pub function: Vec3, // Attenuation function
    pub dir: Vec4,      // Not applicable to point lights

    pub penumbra: f32, // Only applicable to spot lights, in RADIANS
    pub angle: f32,    // Only applicable to spot lights, in RADIANS

    pub width: f32,
    pub height: f32, // No longer supported (area lights)
}

/// Contains data for a single light with the CTM applied.
#[derive(Clone, Copy, Debug)]
pub struct SceneLightData {
    pub id: i32,
    pub color: SceneColor,
    pub kind: SceneLightKind,
}

/// Type-specific data for a light, with the CTM applied.
#[derive(Clone, Copy, Debug)]
pub enum SceneLightKind {
    Point {
        pos: Vec3,
        function: Vec3, // Attenuation function
    },
    Directional {
        dir: Vec3,
    },
    Spot {
        pos: Vec3,
        dir: Vec3,
        function: Vec3, // Attenuation function
        penumbra: f32,  // In RADIANS
        angle: f32,     // In RADIANS
    },
}

/// Contains data for the camera of a scene.
#[derive(Clone, Copy, Debug, Default)]
pub struct SceneCameraData {
    pub pos: Vec4,
    pub look: Vec4,
    pub up: Vec4,

    pub height_angle: f32, // The height angle of the camera in RADIANS

    pub aperture: f32,     // Only applicable for depth of field
    pub focal_length: f32, // Only applicable for depth of field
}

/// Names an image file used for texture or bump mapping, and how often it tiles across the surface.
#[derive(Clone, Debug)]
pub struct SceneFileMap {
    pub filename: String,
    pub repeat_u: f32,
    pub repeat_v: f32,
}

/// Contains data for a material (e.g. one which might be assigned to an object).
#[derive(Clone, Debug, Default)]
pub struct SceneMaterial {
    pub c_ambient: SceneColor,  // Ambient term
    pub c_diffuse: SceneColor,  // Diffuse term
    pub c_specular: SceneColor, // Specular term
    pub shininess: f32,         // Specular exponent

    pub c_reflective: SceneColor, // Used to weight contribution of reflected ray lighting

    pub c_transparent: SceneColor, // Transparency;        used for extra credit (refraction)
    pub ior: f32,                  // Index of refraction; used for extra credit (refraction)

    pub texture_map: Option<SceneFileMap>, // Used for texture mapping
    pub blend: f32,                        // Used for texture mapping

    pub c_emissive: SceneColor,         // Added on top of lighting, may exceed 1
    pub bump_map: Option<SceneFileMap>, // Not used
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

        self.texture_map = None;
        self.blend = 0.0;

        self.c_emissive = Vec4::ZERO;
        self.bump_map = None;
    }
}

/// Contains data for a single primitive in a scene.
#[derive(Clone, Debug)]
pub struct ScenePrimitive {
    pub primitive_type: PrimitiveType,
    pub material: SceneMaterial,
}

/// Contains data for a transformation.
#[derive(Clone, Copy, Debug)]
pub enum SceneTransformation {
    Translate(Vec3),
    Scale(Vec3),
    /// `angle` is in RADIANS, following the right-hand rule.
    Rotate {
        axis: Vec3,
        angle: f32,
    },
    Matrix(Mat4),
}

// A shared, mutable reference to a SceneNode. Nodes can be shared between
// multiple parents (template groups referenced from several places in the
// scene graph), which is why this isn't a plain owned Vec<SceneNode>.
pub type SceneNodeRef = Rc<RefCell<SceneNode>>;

/// Represents a node in the scene graph, to be parsed by the student's `SceneParser`.
#[derive(Clone, Debug, Default)]
pub struct SceneNode {
    /// Note the order of transformations described in lab 5.
    pub transformations: Vec<SceneTransformation>,
    pub primitives: Vec<ScenePrimitive>,
    pub lights: Vec<SceneLight>,
    pub children: Vec<SceneNodeRef>,
}
