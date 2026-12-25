#![recursion_limit = "256"]
pub mod animation;
pub mod geometry;
pub mod glb;
pub mod layers;
pub mod lighting;
pub mod modifiers;
pub mod paint;
pub mod physics;
pub mod profile;
pub mod project;
pub mod rig;
pub mod scene;
pub mod schema;
pub mod surface;
mod transfer;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Frame {
    pub revision: u64,
    pub reset: bool,
    pub options: serde_json::Value,
    pub changed: scene::Nodes,
    pub reuse_maps: std::collections::BTreeMap<u64, u8>,
    pub removed: Vec<u64>,
    #[serde(serialize_with = "draw_buffers")]
    pub geometry: std::collections::BTreeMap<u64, std::sync::Arc<geometry::Geometry>>,
}

// A preview consumes evaluated buffers only. Omit authoring data without
// cloning indexed arrays, including when a resource is shared by many nodes.
fn draw_buffers<S: serde::Serializer>(
    geos: &std::collections::BTreeMap<u64, std::sync::Arc<geometry::Geometry>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    use serde::ser::SerializeMap;
    #[derive(serde::Serialize)]
    struct Evaluated<'a> {
        kind: &'a str,
        size: glam::DVec3,
        segments: u32,
        rings: u32,
        vertices: &'a [glam::DVec3],
        indices: &'a [u32],
        uvs: &'a [[f32; 2]],
    }
    let mut map = serializer.serialize_map(Some(geos.len()))?;
    for (id, g) in geos {
        if g.recipe.is_some() {
            map.serialize_entry(
                id,
                &Evaluated {
                    kind: &g.kind,
                    size: g.size,
                    segments: g.segments,
                    rings: g.rings,
                    vertices: &g.vertices,
                    indices: &g.indices,
                    uvs: &g.uvs,
                },
            )?;
        } else {
            map.serialize_entry(id, g)?
        }
    }
    map.end()
}
