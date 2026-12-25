use super::*;
use glam::DMat4 as M;

impl Binary {
    fn floats(&mut self, data: &[f32], width: usize) -> Result<usize> {
        let start = self.bin.len();
        for x in data {
            if !x.is_finite() {
                return Err("INVALID_CLIP nonfinite GLB sample".into());
            }
            self.bin.extend(x.to_le_bytes());
        }
        let a = self.accessor(
            start,
            data.len() / width,
            match width {
                1 => "SCALAR",
                3 => "VEC3",
                _ => "VEC4",
            },
        );
        self.views[a].as_object_mut().unwrap().remove("target");
        self.accessors[a]["componentType"] = json!(5126);
        if width == 1 {
            self.accessors[a]["min"] = json!([data[0]]);
            self.accessors[a]["max"] = json!([data[data.len() - 1]]);
        }
        Ok(a)
    }
}
fn push_rot(values: &mut Vec<f32>, q: DQuat) {
    let mut a = q.normalize().as_quat();
    if let Some(prev) = values.chunks_exact(4).next_back() {
        if glam::Quat::from_slice(prev).dot(a) < 0. {
            a = -a;
        }
    }
    values.extend(a.to_array());
}
pub(super) fn bake(
    buf: &mut Binary,
    nodes: &Nodes,
    ids: &[u64],
    joints: &BTreeMap<u64, usize>,
) -> Result<Option<V>> {
    let q = DQuat::from_rotation_x(-std::f64::consts::FRAC_PI_2);
    let mut channels = vec![];
    let mut samplers = vec![];
    let mut work = 0;
    for (root, &id) in ids.iter().enumerate() {
        let mut n = (*nodes[&id]).clone();
        let Some(c) = n.clip.clone().filter(|c| !c.tracks.is_empty()) else {
            continue;
        };
        let mut rig = if c.posed() {
            Some(
                n.geo
                    .as_ref()
                    .and_then(|g| g.rig.as_ref())
                    .ok_or("Missing rig")?
                    .data
                    .clone(),
            )
        } else {
            None
        };
        let bones = rig.as_ref().map_or(0, |r| r.bones.len());
        work += c.end as usize * (1 + bones);
        if work > 200000 || channels.len() + 3 + bones * 2 > 4096 {
            return Err("EXPORT_LIMIT select fewer clips or shorten their duration".into());
        }
        let times: Vec<_> = (0..c.end).map(|i| i as f32 / c.fps as f32).collect();
        let input = buf.floats(&times, 1)?;
        let mut rows = vec![vec![]; 3 + bones * 2];
        let mut matrices = Vec::with_capacity(bones);
        for frame in 1..=c.end {
            c.sample(frame as f64, &mut n, rig.as_mut())?;
            rows[0].extend(basis(n.origin()).map(|x| x as f32));
            push_rot(
                &mut rows[1],
                if n.kind == "camera" {
                    q * n.rot
                } else {
                    q * n.rot * q.conjugate()
                },
            );
            let s = n.scale * n.geo.as_ref().map_or(DVec3::ONE, |g| g.size);
            rows[2].extend([s.x as f32, s.z as f32, s.y as f32]);
            if let Some(r) = &rig {
                matrices.clear();
                for (i, j) in r.joints()?.iter().enumerate() {
                    let b = &r.bones[i];
                    let axis = DVec3::from_array(basis((b.tail_m - b.head_m).normalize()));
                    let rest = DQuat::from_rotation_arc(DVec3::Y, axis).normalize();
                    let m = M::from_rotation_translation(
                        (q * j.rotation * q.inverse() * rest).normalize(),
                        DVec3::from_array(basis(j.head)),
                    );
                    matrices.push(m);
                    let local = b.parent.map_or(m, |p| matrices[p].inverse() * m);
                    let (_, rot, pos) = local.to_scale_rotation_translation();
                    rows[3 + 2 * i].extend(pos.as_vec3().to_array());
                    push_rot(&mut rows[4 + 2 * i], rot);
                }
            }
        }
        let interpolation = if c.strips.is_empty()
            && c.all().all(|t| {
                t.keys
                    .iter()
                    .rev()
                    .skip(1)
                    .all(|k| k.ease == crate::animation::Ease::Hold)
            }) {
            "STEP"
        } else {
            "LINEAR"
        };
        for (i, v) in rows.into_iter().enumerate() {
            let (node, path) = match i {
                0 => (root, "translation"),
                1 => (root, "rotation"),
                2 => (root, "scale"),
                _ => (
                    joints[&id] + (i - 3) / 2,
                    if i % 2 == 1 {
                        "translation"
                    } else {
                        "rotation"
                    },
                ),
            };
            let output = buf.floats(&v, if path == "rotation" { 4 } else { 3 })?;
            channels.push(json!({"sampler":samplers.len(),"target":{"node":node,"path":path}}));
            samplers.push(json!({"input":input,"output":output,"interpolation":interpolation}));
        }
    }
    Ok((!channels.is_empty())
        .then(|| json!({"name":"Vela","channels":channels,"samplers":samplers})))
}
