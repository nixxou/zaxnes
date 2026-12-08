//! The robot's 3D model (lot ROB): Robert's meshes (github.com/Aluminite/Robert, GPL-3.0, by
//! Aluminite) as `rust/tools/rob/convert_robert.py` baked them into `assets/rob/`. Embedded in
//! the binary, so every platform has it; replacing the look means replacing those files.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

/// A rigid transform: three rows of a 3x4 matrix (rotation and scale, then the translation in
/// the last column), as Godot writes `Transform3D` (the basis by rows, then the origin).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Affine(pub [[f32; 4]; 3]);

impl Affine {
    pub const IDENTITY: Self = Self([
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ]);

    /// A translation.
    #[must_use]
    pub const fn translation(x: f32, y: f32, z: f32) -> Self {
        Self([[1.0, 0.0, 0.0, x], [0.0, 1.0, 0.0, y], [0.0, 0.0, 1.0, z]])
    }

    /// A turn of `radians` about the vertical axis, Godot's way (`Vector3.Rotated(Up, ...)`).
    #[must_use]
    pub fn rotation_y(radians: f32) -> Self {
        let (s, c) = radians.sin_cos();
        Self([[c, 0.0, s, 0.0], [0.0, 1.0, 0.0, 0.0], [-s, 0.0, c, 0.0]])
    }

    /// A turn of `radians` about the X axis.
    #[must_use]
    pub fn rotation_x(radians: f32) -> Self {
        let (s, c) = radians.sin_cos();
        Self([[1.0, 0.0, 0.0, 0.0], [0.0, c, -s, 0.0], [0.0, s, c, 0.0]])
    }

    /// `self` then `inner`: the transform of a child whose local transform is `inner`.
    #[must_use]
    pub fn then(&self, inner: &Self) -> Self {
        let (a, b) = (&self.0, &inner.0);
        let mut out = [[0.0; 4]; 3];
        for (row, out_row) in out.iter_mut().enumerate() {
            for column in 0..4 {
                let mut value = (0..3).map(|k| a[row][k] * b[k][column]).sum::<f32>();
                if column == 3 {
                    value += a[row][3];
                }
                out_row[column] = value;
            }
        }
        Self(out)
    }

    /// The same transform with its translation replaced by `position`'s.
    #[must_use]
    pub const fn with_translation(mut self, position: [f32; 3]) -> Self {
        self.0[0][3] = position[0];
        self.0[1][3] = position[1];
        self.0[2][3] = position[2];
        self
    }

    /// Where `point` goes.
    #[must_use]
    pub fn point(&self, point: [f32; 3]) -> [f32; 3] {
        let m = &self.0;
        std::array::from_fn(|row| {
            m[row][0] * point[0] + m[row][1] * point[1] + m[row][2] * point[2] + m[row][3]
        })
    }

    /// Where the direction `vector` goes (no translation).
    #[must_use]
    pub fn vector(&self, vector: [f32; 3]) -> [f32; 3] {
        let m = &self.0;
        std::array::from_fn(|row| {
            m[row][0] * vector[0] + m[row][1] * vector[1] + m[row][2] * vector[2]
        })
    }

    /// The translation.
    #[must_use]
    pub const fn origin(&self) -> [f32; 3] {
        [self.0[0][3], self.0[1][3], self.0[2][3]]
    }

    fn from_godot(values: &[f32]) -> Self {
        if values.len() != 12 {
            return Self::IDENTITY;
        }
        Self([
            [values[0], values[1], values[2], values[9]],
            [values[3], values[4], values[5], values[10]],
            [values[6], values[7], values[8], values[11]],
        ])
    }
}

/// The pictures a surface is painted with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Texture {
    /// Plain colour.
    White,
    /// The head's face and the base's labels.
    Head,
    /// The markings of the Stack-Up blocks.
    Block,
    /// The stripes of the gyros.
    Gyro,
}

impl Texture {
    /// Every texture, in the order of their interface ids.
    pub const ALL: [Self; 4] = [Self::White, Self::Head, Self::Block, Self::Gyro];

    fn named(name: Option<&str>) -> Self {
        match name {
            Some("head") => Self::Head,
            Some("block") => Self::Block,
            Some("gyro") => Self::Gyro,
            _ => Self::White,
        }
    }

    /// The PNG file of the texture (none for plain colour).
    #[must_use]
    pub const fn file(self) -> Option<&'static [u8]> {
        match self {
            Self::White => None,
            Self::Head => Some(include_bytes!("../../assets/rob/head.png")),
            Self::Block => Some(include_bytes!("../../assets/rob/block.png")),
            Self::Gyro => Some(include_bytes!("../../assets/rob/gyro.png")),
        }
    }
}

/// How a surface looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub color: [f32; 4],
    pub texture: Texture,
    /// A second, transparent picture drawn over the first (the blocks' markings).
    pub overlay: Option<Texture>,
    /// Light of its own (the LED), when lit.
    pub emission: Option<[f32; 3]>,
    /// Seen from both sides (the gyros' open shapes, and the shapes without normals).
    pub two_sided: bool,
}

/// One triangle of a surface, in its mesh's space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Triangle {
    pub corners: [[f32; 3]; 3],
    pub uvs: [[f32; 2]; 3],
    /// The mean of its corners' vertex colours (white without them).
    pub tint: [f32; 4],
    /// The mean of its corners' normals, which says which side is the front.
    pub normal: Option<[f32; 3]>,
}

/// The triangles of one look.
#[derive(Debug, Clone, PartialEq)]
pub struct Surface {
    pub look: Look,
    pub triangles: Vec<Triangle>,
}

/// One node of the robot's scene: its transform relative to its parent, its shape.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub local: Affine,
    pub mesh: Option<String>,
}

/// The whole model.
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    /// By path: `Robot/Rotation/Height/Arms/LeftArm` and so on.
    pub nodes: HashMap<String, Node>,
    pub meshes: HashMap<String, Vec<Surface>>,
}

#[derive(Deserialize)]
struct Document {
    nodes: Vec<NodeData>,
    meshes: HashMap<String, Vec<SurfaceData>>,
}

#[derive(Deserialize)]
struct NodeData {
    path: String,
    transform: Vec<f32>,
    mesh: Option<String>,
}

#[derive(Deserialize)]
struct SurfaceData {
    color: Vec<f32>,
    texture: Option<String>,
    overlay: Option<String>,
    vertex_colors: bool,
    emission: Option<Vec<f32>>,
    positions: Vec<f32>,
    normals: Vec<f32>,
    uvs: Vec<f32>,
    colors: Vec<f32>,
    indices: Vec<u32>,
}

impl SurfaceData {
    fn surface(&self, two_sided_texture: Texture) -> Surface {
        let texture = Texture::named(self.texture.as_deref());
        let look = Look {
            color: std::array::from_fn(|k| self.color.get(k).copied().unwrap_or(1.0)),
            texture,
            overlay: self
                .overlay
                .as_deref()
                .map(|name| Texture::named(Some(name))),
            emission: self
                .emission
                .as_ref()
                .map(|e| std::array::from_fn(|k| e.get(k).copied().unwrap_or(0.0))),
            two_sided: self.normals.is_empty() || texture == two_sided_texture,
        };
        let at = |values: &[f32], index: usize, width: usize| -> Vec<f32> {
            values
                .get(index * width..index * width + width)
                .map_or_else(|| vec![0.0; width], <[f32]>::to_vec)
        };
        let triangles = self
            .indices
            .chunks_exact(3)
            .map(|corner| {
                let index = |k: usize| usize::try_from(corner[k]).unwrap_or(0);
                let position = |k| {
                    let p = at(&self.positions, index(k), 3);
                    [p[0], p[1], p[2]]
                };
                let uv = |k| {
                    let p = at(&self.uvs, index(k), 2);
                    [p[0], p[1]]
                };
                let tint = if self.vertex_colors && !self.colors.is_empty() {
                    let mut sum = [0.0; 4];
                    for k in 0..3 {
                        let c = at(&self.colors, index(k), 4);
                        for (total, value) in sum.iter_mut().zip(c) {
                            *total += value / 3.0;
                        }
                    }
                    sum
                } else {
                    [1.0; 4]
                };
                let normal = (!self.normals.is_empty()).then(|| {
                    let mut sum = [0.0; 3];
                    for k in 0..3 {
                        let n = at(&self.normals, index(k), 3);
                        for (total, value) in sum.iter_mut().zip(n) {
                            *total += value;
                        }
                    }
                    sum
                });
                Triangle {
                    corners: [position(0), position(1), position(2)],
                    uvs: [uv(0), uv(1), uv(2)],
                    tint,
                    normal,
                }
            })
            .collect::<Vec<_>>();
        let mut split = Vec::with_capacity(triangles.len());
        for triangle in triangles {
            subdivide(triangle, &mut split);
        }
        Surface {
            look,
            triangles: split,
        }
    }
}

/// The longest edge a drawn triangle keeps, in metres: longer ones are split, so that sorting
/// the triangles by their middle's depth draws a large face behind what stands on it.
const LONGEST_EDGE: f32 = 0.04;

/// Pushes `triangle` into `out`, cut in two across its longest edge until every edge is short.
fn subdivide(triangle: Triangle, out: &mut Vec<Triangle>) {
    let length = |a: [f32; 3], b: [f32; 3]| {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    };
    let corners = triangle.corners;
    let edges = [
        length(corners[0], corners[1]),
        length(corners[1], corners[2]),
        length(corners[2], corners[0]),
    ];
    let (longest, edge) =
        edges.iter().enumerate().fold(
            (0, 0.0_f32),
            |best, (index, &e)| if e > best.1 { (index, e) } else { best },
        );
    if edge <= LONGEST_EDGE || out.len() > 200_000 {
        out.push(triangle);
        return;
    }
    let (i, j, k) = (longest, (longest + 1) % 3, (longest + 2) % 3);
    let cut: [f32; 3] =
        std::array::from_fn(|axis| f32::midpoint(corners[i][axis], corners[j][axis]));
    let uvs = triangle.uvs;
    let cut_uv: [f32; 2] = std::array::from_fn(|axis| f32::midpoint(uvs[i][axis], uvs[j][axis]));
    let mut first = triangle;
    first.corners = [corners[i], cut, corners[k]];
    first.uvs = [uvs[i], cut_uv, uvs[k]];
    let mut second = triangle;
    second.corners = [cut, corners[j], corners[k]];
    second.uvs = [cut_uv, uvs[j], uvs[k]];
    subdivide(first, out);
    subdivide(second, out);
}

impl Model {
    /// The embedded model, read once.
    ///
    /// # Panics
    /// Never with the files of the repository: `robot.json` is checked by a test.
    #[must_use]
    pub fn get() -> &'static Self {
        static MODEL: OnceLock<Model> = OnceLock::new();
        MODEL.get_or_init(|| {
            Self::parse(include_str!("../../assets/rob/robot.json")).unwrap_or_else(|_| Self {
                nodes: HashMap::new(),
                meshes: HashMap::new(),
            })
        })
    }

    /// The model to compare the embedded one with, side by side (lot ROB, a check for whoever
    /// changes the model): the file `ZAXNES_ROB_COMPARE` names, read once; none without it.
    #[must_use]
    pub fn compared() -> Option<&'static Self> {
        static MODEL: OnceLock<Option<Model>> = OnceLock::new();
        MODEL
            .get_or_init(|| {
                let path = std::env::var_os("ZAXNES_ROB_COMPARE")?;
                let text = std::fs::read_to_string(path).ok()?;
                Self::parse(&text).ok()
            })
            .as_ref()
    }

    /// Reads a model baked by `convert_robert.py`.
    ///
    /// # Errors
    /// The text is not such a model.
    pub fn parse(text: &str) -> Result<Self, serde_json::Error> {
        let document: Document = serde_json::from_str(text)?;
        let nodes = document
            .nodes
            .into_iter()
            .map(|node| {
                (
                    node.path,
                    Node {
                        local: Affine::from_godot(&node.transform),
                        mesh: node.mesh,
                    },
                )
            })
            .collect();
        let meshes = document
            .meshes
            .into_iter()
            .map(|(id, surfaces)| {
                (
                    id,
                    surfaces
                        .iter()
                        .map(|surface| surface.surface(Texture::Gyro))
                        .collect(),
                )
            })
            .collect();
        Ok(Self { nodes, meshes })
    }

    /// The surfaces of the node at `path`, if it has a shape.
    #[must_use]
    pub fn surfaces(&self, path: &str) -> Option<&[Surface]> {
        let mesh = self.nodes.get(path)?.mesh.as_ref()?;
        self.meshes.get(mesh).map(Vec::as_slice)
    }

    /// The local transform of the node at `path` (identity for an unknown node).
    #[must_use]
    pub fn local(&self, path: &str) -> Affine {
        self.nodes
            .get(path)
            .map_or(Affine::IDENTITY, |node| node.local)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_embedded_model_holds_every_part_the_view_draws() {
        let model = Model::parse(include_str!("../../assets/rob/robot.json")).unwrap();
        for path in [
            "Robot/BaseAndHead",
            "Robot/BaseAndHead/LED",
            "Robot/Rotation/Spine",
            "Robot/Rotation/Height/Shoulders",
            "Robot/Rotation/Height/Arms/LeftArm",
            "Robot/Rotation/Height/Arms/RightArm",
            "Robot/GyroHolders/Spinner/Top",
            "Robot/GyroHolders/Spinner/Cube",
            "Robot/GyroHolders/AButton",
            "Robot/GyroHolders/BButton",
            "Robot/GyroHolders/Right1",
            "Robot/Gyros/Gyro1",
            "Robot/BlockHolders/Center",
            "Robot/Blocks/Red",
            "Robot/Blocks/Green",
        ] {
            let surfaces = model.surfaces(path).unwrap_or_else(|| panic!("{path}"));
            assert!(surfaces.iter().all(|s| !s.triangles.is_empty()), "{path}");
        }
        assert!(model
            .nodes
            .contains_key("Robot/Rotation/Height/Arms/HeldObject"));
    }

    /// Every triangle is four vertices of the interface's draw list (eight with an overlay), and
    /// a draw list holds 65 536 with the GL renderer: each game's scene must stay well under it,
    /// room left for a bezel.
    #[test]
    fn each_scene_fits_in_one_draw_list() {
        let model = Model::parse(include_str!("../../assets/rob/robot.json")).unwrap();
        let vertices = |paths: &[&str]| -> usize {
            paths
                .iter()
                .filter_map(|path| model.surfaces(path))
                .flatten()
                .map(|surface| {
                    surface.triangles.len() * if surface.look.overlay.is_some() { 8 } else { 4 }
                })
                .sum()
        };
        let robot = vertices(&[
            "Robot/BaseAndHead",
            "Robot/BaseAndHead/LED",
            "Robot/Rotation/Spine",
            "Robot/Rotation/Height/Shoulders",
            "Robot/Rotation/Height/Arms/LeftArm",
            "Robot/Rotation/Height/Arms/RightArm",
        ]);
        let gyromite = robot
            + vertices(&[
                "Robot/GyroHolders/Spinner/Top",
                "Robot/GyroHolders/Spinner/Cube",
                "Robot/GyroHolders/AButton",
                "Robot/GyroHolders/BButton",
                "Robot/GyroHolders/Right1",
                "Robot/GyroHolders/Right2",
                "Robot/Gyros/Gyro1",
                "Robot/Gyros/Gyro2",
            ]);
        let stack_up = robot
            + vertices(&[
                "Robot/BlockHolders/Right2",
                "Robot/BlockHolders/Right1",
                "Robot/BlockHolders/Center",
                "Robot/BlockHolders/Left1",
                "Robot/BlockHolders/Left2",
                "Robot/Blocks/Red",
                "Robot/Blocks/White",
                "Robot/Blocks/Blue",
                "Robot/Blocks/Yellow",
                "Robot/Blocks/Green",
            ]);
        eprintln!("vertices: robot {robot}, Gyromite {gyromite}, Stack-Up {stack_up}");
        assert!(gyromite < 45_000 && stack_up < 45_000);
    }

    #[test]
    fn the_textures_decode() {
        for texture in Texture::ALL {
            if let Some(file) = texture.file() {
                let image = zax_render::assets::png_image::decode(file).unwrap();
                assert_eq!((512, 512), (image.width, image.height));
            }
        }
    }

    #[test]
    fn transforms_compose_like_godot() {
        let turn = Affine::rotation_y(-std::f32::consts::FRAC_PI_3);
        let column_three = turn.point([0.13, 0.0, 0.0]);
        // Column 3 of the scene: Robert's right-hand holder.
        assert!((column_three[0] - 0.065).abs() < 1e-3 && (column_three[2] - 0.11258).abs() < 1e-3);
        let moved = Affine::translation(1.0, 2.0, 3.0).then(&turn);
        assert_eq!([1.0, 2.0, 3.0], moved.origin());
    }
}
