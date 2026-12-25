use serde_json::{json, Value as V};
pub const OPS: &[&str] = &[
    "group",
    "box",
    "plane",
    "sphere",
    "cylinder",
    "mesh",
    "material",
    "camera",
    "light",
    "instance",
    "profile",
    "set_physics",
    "bake_physics",
    "set_clip",
    "save_pose",
    "key_pose",
    "delete_pose",
    "retarget",
    "apply_frame",
    "armature",
    "auto_weights",
    "weight_paint",
    "pose_bone",
    "ik",
    "clear_ik",
    "reset_pose",
    "unbind",
    "modify_mesh",
    "bake_normals",
    "paint_texture",
    "paint_layer",
    "set_profile",
    "set_material",
    "transform",
    "parent",
    "bind_material",
    "make_unique",
    "replace_linked",
    "resize",
    "array",
    "align",
    "snap",
    "rename",
    "tag",
    "remove",
];
pub fn creation(op: &str) -> bool {
    OPS[..11].contains(&op)
}
pub fn keys(op: &str) -> Option<Vec<&'static str>> {
    let trs = ["position_m", "rotation_deg", "scale", "pivot_m"];
    let mut k = if creation(op) {
        let mut a = vec!["op", "ref", "name", "tags", "parent"];
        a.extend(trs);
        a
    } else {
        vec!["op", "id"]
    };
    if matches!(
        op,
        "box" | "plane" | "sphere" | "cylinder" | "mesh" | "profile"
    ) {
        k.extend(["color", "material"])
    }
    if matches!(op, "material" | "set_material") {
        k.extend(crate::surface::FIELDS)
    }
    match op {
        "bake_normals" => k.extend(["source", "resolution", "max_distance_m", "replace"]),
        "save_pose" => k.extend(["name", "frame"]),
        "key_pose" => k.extend(["name", "frame", "weight"]),
        "delete_pose" => k.push("name"),
        "retarget" => k.extend(["source", "bone_map", "replace"]),
        "set_physics" => k.push("physics"),
        "bake_physics" => {
            k = vec!["op", "frame", "motion"];
        }
        "set_clip" => k.push("clip"),
        "apply_frame" => k.push("frame"),
        "armature" => k.extend(["bones", "smooth", "replace"]),
        "auto_weights" => k.push("smooth"),
        "weight_paint" => k.extend(["bone", "vertices", "weight", "strength"]),
        "pose_bone" => k.extend(["bone", "rotation_deg"]),
        "ik" => k.extend(["bone", "length", "target_m", "pole_m"]),
        "clear_ik" => k.push("bone"),
        "reset_pose" | "unbind" => {}
        "paint_layer" => k.extend([
            "action",
            "layer",
            "name",
            "opacity",
            "blend",
            "visible",
            "to_index",
            "resolution",
        ]),
        "paint_texture" => k.extend([
            "erase",
            "layer",
            "color",
            "paths",
            "radius_px",
            "opacity",
            "hardness",
            "resolution",
            "clip_islands",
        ]),
        "modify_mesh" => k.extend(["index", "remove", "steps", "reproject"]),
        "profile" | "set_profile" => k.extend(crate::profile::KEYS),
        "set_material" => k.extend(["color", "metallic", "roughness", "tags"]),
        "group" | "make_unique" => {}
        "box" | "plane" | "resize" => k.push("size_m"),
        "sphere" => k.extend(["radius_m", "segments", "rings"]),
        "cylinder" => k.extend(["radius_m", "height_m", "segments"]),
        "mesh" => k.extend(["vertices_m", "indices", "uvs"]),
        "replace_linked" => k.push("source"),
        "instance" => k.extend(["source", "material"]),
        "material" => k.extend(["color", "metallic", "roughness"]),
        "camera" => k.push("fov_deg"),
        "light" => k.extend(["intensity", "color"]),
        "transform" => k.extend(trs),
        "parent" => k.push("parent"),
        "rename" => k.push("name"),
        "tag" => k.push("tags"),
        "align" => k.extend(["target", "axis"]),
        "snap" => k.push("step_m"),
        "array" => k.extend(["count", "step_m"]),
        "bind_material" => k.push("material"),
        "remove" => k.push("cascade"),
        _ => return None,
    }
    Some(k)
}
fn object(properties: V, required: &[&str]) -> V {
    json!({"type":"object","properties":properties,"required":required,"additionalProperties":false})
}
pub fn tools() -> V {
    let s = json!({"type":"string","minLength":1,"maxLength":128});
    let int = json!({"type":"integer","minimum":0});
    let vec = json!({"type":"array","minItems":3,"maxItems":3,"items":{"type":"number"}});
    let strings = json!({"type":"array","items":s,"maxItems":100});
    let mut variants = vec![];
    for &op in OPS {
        let mut props = json!({});
        for key in keys(op).unwrap() {
            props[key] = match key {
                "physics" => {
                    let unit = json!({"type":"number","minimum":0,"maximum":1});
                    let rigid = object(
                        json!({"kind":{"const":"rigid"},"mass":{"type":"number","minimum":0,"maximum":10000},"velocity":vec,"spin":vec,"bounce":unit,"friction":unit}),
                        &["kind", "mass", "velocity", "spin", "bounce", "friction"],
                    );
                    let dim = json!({"type":"integer","minimum":2,"maximum":40});
                    let cloth = object(
                        json!({"kind":{"const":"cloth"},"cols":dim,"rows":dim,"stiffness":{"type":"number","minimum":0.01,"maximum":1},"pins":{"type":"array","maxItems":128,"items":int},"wind":vec}),
                        &["kind", "cols", "rows", "stiffness", "pins", "wind"],
                    );
                    let particles = object(
                        json!({"kind":{"const":"particles"},"velocity":vec,"spread":{"type":"number","minimum":0,"maximum":30},"rate":{"type":"number","minimum":1,"maximum":2000},"capacity":{"type":"integer","minimum":1,"maximum":2048},"life":{"type":"number","minimum":0.05,"maximum":10},"radius":{"type":"number","minimum":0.002,"maximum":1},"seed":{"type":"integer","minimum":0,"maximum":4294967295u64}}),
                        &[
                            "kind", "velocity", "spread", "rate", "seed", "capacity", "life",
                            "radius",
                        ],
                    );
                    json!({"oneOf":[rigid,cloth,particles,{"type":"null"}]})
                }
                "motion" => json!({"type":"boolean"}),
                "frame" if op == "bake_physics" => {
                    json!({"type":"integer","minimum":1,"maximum":300})
                }
                "bone_map" => {
                    json!({"type":"array","items":{"type":["integer","null"],"minimum":0,"maximum":63},"maxItems":64})
                }
                "frame" if op != "apply_frame" => {
                    json!({"type":"integer","minimum":1,"maximum":10000})
                }
                "frame" => json!({"type":"number","minimum":1,"maximum":10000}),
                "clip" => {
                    let key = object(
                        json!({"frame":{"type":"integer","minimum":1,"maximum":10000},"value":vec,"incoming":vec,"outgoing":vec,"ease":{"enum":["hold","linear","smooth","bezier"]}}),
                        &["frame", "value", "ease"],
                    );
                    let tracks = json!({"type":"array","maxItems":32,"items":{"type":"object","required":["channel","keys"],"additionalProperties":false,"properties":{"channel":{"enum":["position","rotation","scale","bone","target"]},"bone":{"type":"integer","minimum":0,"maximum":63},"keys":{"type":"array","minItems":1,"maxItems":1024,"items":key}}}});
                    let layer = object(
                        json!({"name":s,"weight":{"type":"number","minimum":0,"maximum":1},"mute":{"type":"boolean"},"additive":{"type":"boolean"},"tracks":tracks}),
                        &["name", "weight", "mute", "additive", "tracks"],
                    );
                    let slot = object(
                        json!({"channel":{"enum":["position","rotation","scale","bone","target"]},"bone":{"type":"integer","minimum":0,"maximum":63}}),
                        &["channel"],
                    );
                    let boolty = json!({"type":"boolean"});
                    let weight = json!({"type":"number","minimum":0,"maximum":1});
                    let strip = object(
                        json!({"name":s,"source":int,"start":int,"end":int,"from":int,"to":int,"repeat":int,"reverse":boolty,"weight":weight,"fade_in":int,"fade_out":int,"additive":boolty,"mute":boolty}),
                        &[
                            "name", "source", "start", "end", "from", "to", "repeat", "reverse",
                            "weight", "fade_in", "fade_out", "additive", "mute",
                        ],
                    );
                    let limit = object(json!({"min":vec,"max":vec}), &["min", "max"]);
                    let copy = object(
                        json!({"source":slot,"factor":vec,"offset":vec}),
                        &["source", "factor", "offset"],
                    );
                    let rule = json!({"oneOf":[object(json!({"limit":limit}),&["limit"]),object(json!({"offset":vec}),&["offset"]),object(json!({"copy":copy}),&["copy"])]});
                    let constraint = object(
                        json!({"target":slot,"rule":rule,"weight":weight,"mute":boolty}),
                        &["target", "rule", "weight", "mute"],
                    );
                    let pose = object(
                        json!({"name":s,"values":{"type":"array","minItems":1,"maxItems":32,"items":{"type":"array","prefixItems":[slot,vec],"minItems":2,"maxItems":2}}}),
                        &["name", "values"],
                    );
                    json!({"type":["object","null"],"additionalProperties":false,"required":["fps","end","tracks"],"properties":{"fps":{"type":"integer","minimum":1,"maximum":120},"end":{"type":"integer","minimum":2,"maximum":10000},"tracks":tracks,"strips":{"type":"array","maxItems":16,"items":strip},"poses":{"type":"array","maxItems":32,"items":pose},"constraints":{"type":"array","maxItems":16,"items":constraint},"layers":{"type":"array","maxItems":8,"items":layer}}})
                }
                "bones" => {
                    json!({"type":"array","minItems":1,"maxItems":64,"items":{"type":"object","required":["name","head_m","tail_m"],"additionalProperties":false,"properties":{"name":s,"parent":{"type":["integer","null"],"minimum":0,"maximum":63},"head_m":vec,"tail_m":vec}}})
                }
                "bone" => json!({"type":"integer","minimum":0,"maximum":63}),
                "length" => json!({"type":"integer","minimum":1,"maximum":16}),
                "smooth" => json!({"type":"integer","minimum":0,"maximum":4}),
                "weight" | "strength" => json!({"type":"number","minimum":0,"maximum":1}),
                "vertices" => {
                    json!({"type":"array","minItems":1,"maxItems":8192,"uniqueItems":true,"items":int})
                }
                "target_m" | "pole_m" => vec.clone(),
                "op" => json!({"enum":[op],"type":"string"}),
                "position_m" | "pivot_m" | "rotation_deg" | "size_m" | "scale" => vec.clone(),
                "parent" | "material" => json!({"type":["string","null"]}),
                "index" | "remove" | "layer" | "to_index" => int.clone(),
                "erase" | "visible" => json!({"type":"boolean"}),
                "action" => json!({"enum":["add","select","set","move","delete","flatten"]}),
                "blend" => json!({"enum":["normal","multiply","screen"]}),
                "reproject" => {
                    json!({"type":"boolean","description":"Explicitly replace custom UVs with generated coordinates."})
                }
                "paths" => {
                    json!({"type":"array","minItems":1,"maxItems":256,"description":"One stroke with separate UV paths. Lower-left origin. At most 2048 total points.","items":{"type":"array","minItems":1,"maxItems":2048,"items":{"type":"array","minItems":2,"maxItems":2,"items":{"type":"number","minimum":0,"maximum":1}}}})
                }
                "hardness" | "opacity" => json!({"type":"number","minimum":0,"maximum":1}),
                "replace" => json!({"type":"boolean"}),
                "max_distance_m" => json!({"type":"number","exclusiveMinimum":0,"maximum":100000}),
                "resolution" => json!({"enum":[128,256,512,1024]}),
                "radius_px" => json!({"type":"number","minimum":1,"maximum":96}),
                "clip_islands" => json!({"type":"boolean"}),
                "steps" => {
                    json!({"type":"array","maxItems":64,"description":"Append or splice native polygon edits. Sculpt requires brush, points_m in local metres, radius_m and strength. Set detail_m for dynamic topology. Grab requires delta_m. Brush mask protects vertices. Use retopology with target_faces, quad_remesh with edge_m, optimize_mesh before unwrap. Use multires with level, apply_multires, mask with action, voxel_remesh with voxel_m or decimate with ratio. Zero-based face and vertex IDs from vela_inspect cage_start. Unwrap makes one UV island per polygon, with optional padding and replace_uv. Loop_cut uses directed edge [a,b], factor and cuts. Knife uses face, from and to directed edges and two factors. Snap uses vertices and step_m with optional axis and delta_m. Boolean cutters use target-local box or cylinder.","items":{"type":"object","required":["op"],"additionalProperties":false,"properties":{
                     "target_faces":{"type":"integer","minimum":24,"maximum":16000},"edge_m":{"type":"number","minimum":0.00001,"maximum":100000},"padding":{"type":"number","minimum":0.005,"maximum":0.24},"replace_uv":{"type":"boolean"},"clear":{"type":"boolean"},"edges":{"type":"array","maxItems":16384,"items":{"type":"array","minItems":2,"maxItems":2,"items":int}},"faces":{"type":"array","maxItems":16384,"items":int},"corners":{"type":"array","maxItems":16384,"items":{"type":"array","minItems":2,"maxItems":2,"items":int}},"degrees":{"type":"number"},"offset":{"type":"array","minItems":2,"maxItems":2,"items":{"type":"number"}},"scale_uv":{"type":"array","minItems":2,"maxItems":2,"items":{"type":"number"}},"action":{"enum":["clear","invert","fill","blur"]},"level":{"type":"integer","minimum":0,"maximum":4},"voxel_m":{"type":"number","minimum":0.00001,"maximum":100000},"smoothing":{"type":"integer","minimum":0,"maximum":4},"ratio":{"type":"number","minimum":0.1,"maximum":0.99},"brush":{"enum":["mask","draw","clay","inflate","smooth","pinch","crease","flatten","grab","simplify"]},"radius_m":{"type":"number","minimum":0.00001,"maximum":100000},"points_m":{"type":"array","minItems":1,"maxItems":64,"items":vec},"hardness":{"type":"number","minimum":0,"maximum":1},"strength":{"type":"number","exclusiveMinimum":0,"maximum":1},"mirror_x":{"type":"boolean"},"invert":{"type":"boolean"},"detail_m":{"type":["number","null"]},"op":{"enum":["retopology","quad_remesh","optimize_mesh","mask","multires","apply_multires","voxel_remesh","decimate","sculpt","seams","unfold","uv_edit","uv_pack","unwrap","loop_cut","knife","snap","bevel","move","inset","extrude","delete","boolean","optimize","quads","triangulate","transform","subdivide"]},
                     "edge":{"type":"array","items":int,"minItems":2,"maxItems":2},"from":{"type":"array","items":int,"minItems":2,"maxItems":2},"to":{"type":"array","items":int,"minItems":2,"maxItems":2},
                     "cuts":{"type":"integer","minimum":1,"maximum":16},"factors":{"type":"array","minItems":2,"maxItems":2,"items":{"type":"number","minimum":0,"maximum":1}},
                     "step_m":{"type":"number","minimum":0.000001,"maximum":1000000},"axis":{"enum":["x","y","z"]},
                     "width_m":{"type":"number"},"distance_m":{"type":"number"},"factor":{"type":"number"},"face":int,"vertices":{"type":"array","items":int},"delta_m":vec,"rotation_deg":vec,"position_m":vec,"scale":vec,"tolerance_m":{"type":"number"},"levels":{"type":"integer","minimum":1,"maximum":4},
                     "mode":{"enum":["difference","union","intersection"]},"tool":{"type":"object","required":["type"],"additionalProperties":false,"properties":{"type":{"enum":["box","cylinder"]},"size_m":vec,"height_m":{"type":"number"},"radius_m":{"type":"number"},"segments":int,"center_m":vec,"rotation_deg":vec}}
                    }}})
                }
                "uvs" => {
                    json!({"type":"array","maxItems":100000,"items":{"type":"array","items":{"type":"number"},"minItems":2,"maxItems":2}})
                }
                "uv_scale" | "uv_offset" => {
                    json!({"type":"array","minItems":2,"maxItems":2,"items":{"type":"number"}})
                }
                "base_map" | "normal_map" => {
                    json!({"type":["string","null"],"description":"Plain .png name in the trusted output root. Null clears a slot."})
                }
                "normal_strength" => json!({"type":"number","minimum":0,"maximum":4}),
                "transmission" => json!({"type":"number","minimum":0,"maximum":1}),
                "ior" => json!({"type":"number","minimum":1,"maximum":2.5}),
                "pattern" => {
                    json!({"type":"string","enum":["wood","marble","linen","stone","checker","none"]})
                }
                "outline_m" => {
                    json!({"type":"array","minItems":3,"maxItems":128,"items":{"type":"array","minItems":2,"maxItems":2,"items":{"type":"number"}}})
                }
                "wall_m" | "bevel_m" => json!({"type":"number","minimum":0}),
                "mirror_axis" => json!({"type":"string","enum":["none","x","y"]}),
                "count" if matches!(op, "profile" | "set_profile") => {
                    json!({"type":"integer","minimum":1,"maximum":512})
                }
                "step_m" if matches!(op, "array" | "profile" | "set_profile") => vec.clone(),
                "step_m" | "intensity" | "fov_deg" | "radius_m" | "height_m" | "metallic"
                | "roughness" => json!({"type":"number"}),
                "count" | "segments" | "rings" => int.clone(),
                "tags" => strings.clone(),
                "cascade" => json!({"type":"boolean"}),
                "vertices_m" => json!({"type":"array","items":vec}),
                "indices" => json!({"type":"array","items":int}),
                _ => s.clone(),
            }
        }
        let mut req = vec!["op"];
        if !creation(op) && op != "bake_physics" {
            req.push("id")
        }
        match op {
            "box" | "plane" | "resize" => req.push("size_m"),
            "save_pose" | "key_pose" => req.extend(["name", "frame"]),
            "delete_pose" => req.push("name"),
            "retarget" => req.push("source"),
            "set_physics" => req.push("physics"),
            "bake_physics" => req.push("frame"),
            "set_clip" => req.push("clip"),
            "apply_frame" => req.push("frame"),
            "armature" => req.push("bones"),
            "pose_bone" => req.extend(["bone", "rotation_deg"]),
            "ik" => req.extend(["bone", "length", "target_m"]),
            "clear_ik" => req.push("bone"),
            "weight_paint" => req.extend(["bone", "vertices", "weight"]),
            "sphere" => req.push("radius_m"),
            "cylinder" => req.extend(["radius_m", "height_m"]),
            "profile" => req.extend(["outline_m", "height_m"]),
            "paint_layer" => req.push("action"),
            "paint_texture" => req.extend(["color", "paths", "radius_px"]),
            "modify_mesh" => req.push("steps"),
            "mesh" => req.extend(["vertices_m", "indices"]),
            "array" => req.extend(["count", "step_m"]),
            "instance" | "replace_linked" => req.push("source"),
            "align" => req.extend(["target", "axis"]),
            "snap" => req.push("step_m"),
            "parent" => req.push("parent"),
            "tag" => req.push("tags"),
            "rename" => req.push("name"),
            "bind_material" => req.push("material"),
            _ => {}
        }
        variants.push(object(props, &req));
    }

    let mut studio = json!({"project":s,"revision":int,"backend":{"enum":["blender"]},"filename":s,"camera":s,"preset":{"enum":["neutral","daylight","blue_hour","product"]},"width":{"type":"integer","minimum":64,"maximum":4096},"height":{"type":"integer","minimum":64,"maximum":4096},"samples":{"type":"integer","minimum":1,"maximum":512},"denoise":{"type":"boolean"},"timeout_s":{"type":"integer","minimum":1,"maximum":3600}});
    let mut light = json!({"hdri":{"type":"string","description":"builtin or a local Radiance .hdr panorama"},"rotation_deg":{"type":"number","minimum":-360,"maximum":360},"strength":{"type":"number","minimum":0,"maximum":8},"softness":{"type":"number","minimum":0,"maximum":3}});
    let mut cycles = light.clone();
    cycles["bounces"] = json!({"type":"integer","minimum":0,"maximum":6});
    studio["lighting"] = object(cycles, &[]);
    for key in ["ao", "gi", "ssr"] {
        light[key] = json!({"type":"number","minimum":0,"maximum":if key=="ssr"{1}else{2}})
    }
    let mut export = studio.clone();
    export["animated"] = json!({"type":"boolean"});
    export["format"] = json!({"enum":["glb","blend","texture","normal"]});
    export["ids"] = strings.clone();
    studio["format"] = json!({"enum":["png"]});
    studio["crop"] = json!({"type":"array","items":int,"minItems":4,"maxItems":4});
    let specs=[
 ("vela_render","Start an isolated Blender Cycles PNG job for a saved camera ID. Use an unused filename. Optional crop [x,y,width,height] in top-left pixels. Check vela_job before disconnecting.",object(studio,&["project","revision","filename","camera","preset"])),
 ("vela_job","Poll or cancel a Studio job in this session. Check state, frozen revision and report.",object(json!({"job_id":s,"action":{"enum":["status","cancel"]}}),&["job_id","action"])),
 ("vela_status","Read active project, revision, save state, limits and modules. Optional topic operations.",object(json!({"topic":s}),&[])),
 ("vela_project","Use list_recovery to discover local copies, checkpoint to create a verified recovery copy without marking saved. Use save_copy with a new .vela filename, open with an existing .vela file, or new. Pass current project and expected_revision. Never discard unsaved work without user consent.",object(json!({"action":{"enum":["new","open","save_copy","checkpoint","list_recovery"],"type":"string"},"project":s,"expected_revision":int,"filename":s,"discard":{"type":"boolean"}}),&["action","project","expected_revision"])),
 ("vela_inspect","Inspect IDs or filter by exact name, kind or tag. Use next_after as after. World matrices are column-major. Request simulation on one ID with physics_frame 1 to 300. For a world path select one id and fields motion_path with optional path_bone and path_samples. For weights inspect a single id with fields rig and cage_start in pages of 32.",object(json!({"id":s,"ids":strings,"after":s,"limit":{"type":"integer","minimum":1,"maximum":100},"tag":s,"kind":s,"name":s,"fields":strings,"physics_frame":{"type":"integer","minimum":1,"maximum":300},"cage_start":int,"path_samples":{"type":"integer","minimum":2,"maximum":256},"path_bone":int}),&[])),
 ("vela_edit","Atomic batch. Z up, metres, absolute local XYZ, XYZ degrees. Groups or collections use uniform scale. Set ref then $alias. Mesh indices flat triangles, plane size [w,d,1]. Colors #RRGGBB. Array count adds copies. Resize edits linked geometry. Armature binds ordered bones with automatic weights to a single object. Use zero-based bone IDs for pose_bone, weight_paint and ik. Targets and poles in local metres. Use set_physics on primitives or pass null to clear. Standalone bake_physics converts the simulated scene at frame, optionally recording rigid motion. set_clip replaces one node clip or clears with null. apply_frame commits a local sample. save_pose captures keyed base channels, key_pose inserts a pose. retarget copies a clip by bone name or bone_map. Preview removals with dry_run.",object(json!({"project":s,"expected_revision":int,"request_id":s,"dry_run":{"type":"boolean"},"operations":{"type":"array","minItems":1,"maxItems":1024,"items":{"oneOf":variants}}}),&["project","expected_revision","request_id","operations"])),
 ("vela_history","Step backwards or forwards. Successful actions advance revision.",object(json!({"project":s,"expected_revision":int,"request_id":s,"action":{"type":"string","enum":["undo","redo"]}}),&["project","expected_revision","request_id","action"])),
 ("vela_preview","Optional OpenGL worker. open for live edits or snapshot for 960x540 (inline JPEG or PNG, file PNG). Both require project, revision, camera (camera ID, fit, iso, current, front, side, top) and preset. Optional lighting object on studio or dusk enables HDRI, soft shadows, AO, SSR and one bounce. For a simulation snapshot use physics_frame 1 to 300. Optional selected drawable ID, crop [x,y,w,h] from top left or new PNG filename. status and close accept action alone.",object(json!({"action":{"type":"string","enum":["open","snapshot","status","close"]},"project":s,"revision":int,"camera":s,"preset":{"type":"string","enum":["studio","clay","wire","dusk"]},"physics_frame":{"type":"integer","minimum":1,"maximum":300},"lighting":object(light,&[]),"selected":{"type":["string","null"]},"crop":{"type":"array","items":int,"minItems":4,"maxItems":4},"filename":s}),&["action"])),
 ("vela_export","GLB includes sampled animation unless animated=false. Optional ids. Use format texture with one object ID in ids for a base map PNG or normal for a normal map PNG. For an asynchronous editable Blender copy specify format blend, preset, camera ID and .blend filename. No overwrites.",object(export,&["project","revision","filename"]))];
    V::Array(specs.into_iter().map(|(name,description,input_schema)|json!({"name":name,"description":description,"inputSchema":input_schema})).collect())
}
