// Private, narrow window intents. Only the core owns scene state and paths.
use super::*;
use std::time::{SystemTime, UNIX_EPOCH};
impl Server {
    pub(super) fn pump(&mut self) -> Result<()> {
        if let Some((epoch, q)) = self.view.poll() {
            let result = self
                .intent(epoch, &q)
                .unwrap_or_else(|e| json!({"error":e}));
            self.view.feedback(&self.scene, result)?;
        }
        Ok(())
    }
    fn intent(&mut self, epoch: u64, q: &V) -> Result<V> {
        let s = &mut self.scene;
        if q["epoch"] != epoch || q["revision"] != s.revision {
            return Err("Scene changed. Select the object again.".into());
        }
        let action = scene::string(q, "ui")?;
        let mut args = json!({"project":s.project,"expected_revision":s.revision});
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        if action == "export_motion" {
            let name = format!("VelaMotion-{}.glb", time.as_millis());
            glb::export(
                s,
                &json!({"project":s.project,"revision":s.revision,"filename":name}),
            )?;
            return Ok(json!({"message":format!("Exported {name}"),"exported":true}));
        }
        if action == "save" {
            let name = format!("VelaEdit-{}.vela", time.as_millis());
            args["action"] = json!("save_copy");
            args["filename"] = json!(name);
            project::project(s, &args)?;
            self.since_copy = 0;
            return Ok(json!({"message":format!("Saved {name}"),"saved":true}));
        }
        let id = q["id"].as_u64();
        let mut result = json!({"id":id,"action":action});
        args["request_id"] = json!(format!("viewport-{}-{}", s.revision, time.as_nanos()));
        match action {
            "timeline" => {
                result["row"] = q["row"].clone();
                result["simulate"] = q["simulate"].clone();
            }
            "set_physics" | "bake_physics" => {
                let op = if action == "set_physics" {
                    let k = id.ok_or("Select a primitive")?;
                    json!({"op":action,"id":format!("n{k}"),"physics":q.get("physics").ok_or("Missing settings")?})
                } else {
                    json!({"op":action,"frame":q["frame"],"motion":q["motion"]})
                };
                args["operations"] = json!([op]);
                s.edit(&args, false)?;
                result["message"] = json!(if action == "set_physics" {
                    "Physics updated"
                } else {
                    "Baked. Save a copy or undo to restore simulation."
                });
            }
            "apply_all" => {
                let t = q["seconds"]
                    .as_f64()
                    .filter(|t| *t >= 0.)
                    .ok_or("Missing time")?;
                let ops:Vec<_>=s.nodes.iter().filter_map(|(id,n)|n.clip.as_ref().filter(|c|!c.tracks.is_empty()).map(|c|json!({"op":"apply_frame","frame":c.at_seconds(t),"id":format!("n{id}")}))).collect();
                if ops.is_empty() {
                    return Err("Insert keys first".into());
                }
                args["operations"] = json!(ops);
                s.edit(&args, false)?;
            }
            "save_pose" | "key_pose" | "delete_pose" | "retarget" => {
                let k = id.ok_or("Select an object")?;
                let mut op = json!({"op":action,"id":format!("n{k}")});
                for field in vela_mcp::schema::keys(action).unwrap().iter().skip(2) {
                    if let Some(x) = q.get(*field) {
                        op[field] = x.clone();
                    }
                }
                args["operations"] = json!([op]);
                s.edit(&args, false)?;
            }
            "set_clip" | "apply_frame" => {
                let k = id.ok_or("Select object")?;
                let mut op = json!({"op":action,"id":format!("n{k}")});
                let field = if action == "set_clip" {
                    "clip"
                } else {
                    "frame"
                };
                op[field] = q.get(field).ok_or("Missing clip or frame")?.clone();
                args["operations"] = json!([op]);
                s.edit(&args, false)?;
            }
            "select" => {}
            "armature" | "weight_paint" | "auto_weights" | "ik" | "pose_bone" | "clear_ik"
            | "reset_pose" | "unbind" => {
                let k = id.ok_or("Select geometry")?;
                let mut op = json!({"op":action,"id":format!("n{k}")});
                for field in vela_mcp::schema::keys(action).unwrap().iter().skip(2) {
                    if let Some(x) = q.get(*field) {
                        op[field] = x.clone();
                    }
                }
                args["operations"] = json!([op]);
                s.edit(&args, false)?;
            }
            "export_normal" | "export_texture" => {
                let k = id.ok_or("Select a mesh")?;
                let (stem, format) = if action == "export_normal" {
                    ("VelaNormal", "normal")
                } else {
                    ("VelaPaint", "texture")
                };
                let filename = format!("{stem}-{}.png", time.as_millis());
                vela_mcp::paint::export(
                    s,
                    &json!({"format":format,"ids":[format!("n{k}")],"project":s.project,"revision":s.revision,"filename":filename}),
                )?;
                return Ok(json!({"message":format!("Exported {filename}"),"exported":true}));
            }
            "layer" => {
                let k = id.ok_or("Select a mesh")?;
                let mut op = json!({"op":"paint_layer","id":format!("n{k}")});
                for name in [
                    "action",
                    "layer",
                    "name",
                    "visible",
                    "opacity",
                    "blend",
                    "to_index",
                    "resolution",
                ] {
                    if let Some(x) = q.get(name) {
                        op[name] = x.clone()
                    }
                }
                args["operations"] = json!([op]);
                s.edit(&args, false)?;
            }
            "paint" => {
                let k = id.ok_or("Select a mesh")?;
                let mut op = json!({"op":"paint_texture","id":format!("n{k}"),"paths":q["paths"],"color":q["color"],"radius_px":q["radius_px"],"hardness":q["hardness"],"opacity":q["opacity"],"clip_islands":q["clip_islands"]});
                if let Some(v) = q.get("erase") {
                    op["erase"] = v.clone()
                }
                if let Some(v) = q.get("resolution") {
                    op["resolution"] = v.clone()
                }
                args["operations"] = json!([op]);
                s.edit(&args, false)?;
            }
            "undo" | "redo" => {
                args["action"] = json!(action);
                s.edit(&args, true)?;
            }
            "bake_normals" | "retopology" | "quad_remesh" | "optimize_mesh" | "multires"
            | "apply_multires" | "mask" | "voxel_remesh" | "decimate" | "sculpt" | "move"
            | "extrude" | "inset" | "delete" | "knife" | "loop_cut" | "snap" | "unwrap"
            | "seams" | "unfold" | "uv_edit" | "uv_pack" => {
                let k = id.ok_or("Select a mesh")?;
                let n = s.nodes.get(&k).ok_or("Object missing")?;
                if n.geo.is_none() {
                    return Err("Select geometry".into());
                }
                let mut ops = vec![];
                let node = format!("n{k}");
                if s.nodes.values().filter(|m| m.gid == n.gid).nth(1).is_some() {
                    ops.push(json!({"op":"make_unique","id":node}));
                    result["message"] = json!("Edited a unique copy");
                }
                if action == "bake_normals" {
                    if q["unwrap"] == true {
                        ops.push(json!({"op":"modify_mesh","id":node,"steps":[{"op":"unwrap","padding":0.11}]}));
                    }
                    let mut op = json!({"op":"bake_normals","id":node,"resolution":q["resolution"],"replace":q["replace"]});
                    if let Some(i) = q["source"].as_u64().filter(|i| *i != 0) {
                        op["source"] = json!(format!("n{i}"))
                    }
                    ops.push(op);
                } else {
                    let step = match action {
                        "retopology" => json!({"op":action,"target_faces":q["target_faces"]}),
                        "quad_remesh" => json!({"op":action,"edge_m":q["edge_m"]}),
                        "optimize_mesh" => json!({"op":action}),
                        "multires" => json!({"op":action,"level":q["level"]}),
                        "apply_multires" => json!({"op":action}),
                        "mask" => json!({"op":action,"action":q["action"]}),
                        "voxel_remesh" => {
                            json!({"op":action,"voxel_m":q["voxel_m"],"smoothing":q["smoothing"]})
                        }
                        "decimate" => json!({"op":action,"ratio":q["ratio"]}),
                        "sculpt" => {
                            let mut stroke = q["stroke"].clone();
                            if !stroke.is_object() {
                                return Err("Invalid brush".into());
                            }
                            stroke["op"] = json!("sculpt");
                            stroke
                        }
                        "seams" => json!({"op":"seams","edges":q["edges"],"clear":q["clear"]}),
                        "unfold" => {
                            json!({"op":"unfold","padding":q["padding"],"replace_uv":q["replace_uv"]})
                        }
                        "uv_pack" => json!({"op":"uv_pack","padding":q["padding"]}),
                        "uv_edit" => {
                            json!({"op":"uv_edit","faces":q["faces"],"corners":q["corners"],"offset":q["offset"],"degrees":q["degrees"],"scale_uv":q["scale_uv"]})
                        }
                        "unwrap" => {
                            json!({"op":"unwrap","padding":q["padding"],"replace_uv":q["replace_uv"]})
                        }
                        "loop_cut" => {
                            json!({"op":action,"edge":q["edge"],"cuts":q["cuts"],"factor":q["factor"]})
                        }
                        "knife" => {
                            json!({"op":action,"face":q["face"],"from":q["from"],"to":q["to"],"factors":q["factors"]})
                        }
                        "snap" => {
                            json!({"op":action,"vertices":q["vertices"],"step_m":q["step_m"],"axis":q["axis"],"delta_m":q["delta"]})
                        }
                        "move" => {
                            json!({"op":"move","vertices":q["vertices"],"delta_m":q["delta"]})
                        }
                        "extrude" => {
                            json!({"op":"extrude","face":q["face"],"distance_m":q["value"]})
                        }
                        "inset" => json!({"op":"inset","face":q["face"],"factor":q["value"]}),
                        _ => json!({"op":"delete","face":q["face"]}),
                    };
                    ops.push(json!({"op":"modify_mesh","id":node,"steps":[step]}));
                }
                args["operations"] = V::Array(ops);
                s.edit(&args, false)?;
            }
            _ => return Err("Unknown editor action".into()),
        }
        if !matches!(action, "select" | "timeline") && self.every > 0 {
            self.since_copy += 1;
            if self.since_copy >= self.every {
                self.since_copy = 0;
                if let Err(e) = project::checkpoint(s) {
                    result["message"] = json!(format!("Recovery warning • {e}"))
                }
            }
        }
        if matches!(
            action,
            "set_physics"
                | "bake_physics"
                | "paint"
                | "set_clip"
                | "save_pose"
                | "key_pose"
                | "delete_pose"
        ) {
            return Ok(result);
        }
        if matches!(action, "timeline" | "apply_all" | "apply_frame") || q["timeline"] == true {
            let mut ensemble = vec![];
            let mut total = 0;
            for (&key, n) in &s.nodes {
                if Some(key) != id && n.clip.as_ref().is_some_and(|c| c.posed()) {
                    if let Some(b) = n.geo.as_ref().and_then(|g| g.rig.as_ref()) {
                        total += b.data.weights.len();
                        if total > 262144 {
                            result["message"] = json!("Other rig previews exceed vertex limit");
                            break;
                        }
                        ensemble.push(json!({"id":key,"rig":b.data,"rest":b.positions()}));
                    }
                }
            }
            result["ensemble"] = json!(ensemble);
        }
        if let Some(k) = id {
            if let Some(b) = s
                .nodes
                .get(&k)
                .and_then(|n| n.geo.as_ref())
                .and_then(|g| g.rig.as_ref())
            {
                if matches!(action, "pose_bone" | "ik" | "clear_ik" | "reset_pose") {
                    result["pose"] = json!({"rotations":b.data.rotations,"goals":b.data.goals});
                } else {
                    result["rig"] = json!(b.data);
                    result["rest"] = json!(b.positions());
                }
                return Ok(result);
            }
            if matches!(
                action,
                "timeline" | "apply_frame" | "apply_all" | "retarget"
            ) {
                return Ok(result);
            }
            result["layers"] = s
                .nodes
                .get(&k)
                .and_then(|n| n.mat)
                .and_then(|i| s.nodes[&i].surface.as_ref())
                .and_then(|m| m.layers.as_ref())
                .map_or(V::Null, |l| l.summary());
            if action == "layer" {
                return Ok(result);
            }
            let cage = s
                .nodes
                .get(&k)
                .and_then(|n| n.geo.as_ref())
                .ok_or_else(|| "Select a mesh".to_string())
                .and_then(|g| vela_mcp::modifiers::edit_cage(g));
            match cage {
                Ok(c) => result["cage"] = c,
                Err(e) => {
                    result["message"] = json!(if action == "select" {
                        e
                    } else {
                        format!("Applied • {e}")
                    })
                }
            }
        }
        Ok(result)
    }
}
