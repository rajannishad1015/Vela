"""Vela 0.17 fixed one-way adapter. The private working directory contains one validated generation."""
import base64, json, math, os, time
from pathlib import Path
import bpy, bmesh
from mathutils import Vector, Quaternion

start = time.monotonic()
if bpy.app.version < (4, 3, 0):
    raise RuntimeError("Blender 4.3 or newer required")
root = Path(__file__).resolve().parent
doc = json.loads((root / 'scene.json').read_bytes())
cfg = doc['settings']
nodes, geo = doc['nodes'], doc['geometry']
preset = cfg['preset']
product = preset == 'product'
dusk = preset == 'blue_hour'
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.name = 'Vela • ' + str(doc['revision'])
scene['vela_project'] = doc['project']
scene['vela_revision'] = str(doc['revision'])
scene['vela_settings'] = json.dumps(cfg, sort_keys=True)
scene.unit_settings.system = 'METRIC'
scene.unit_settings.scale_length = 1
scene.render.engine = 'CYCLES'
scene.cycles.device = 'CPU'
scene.cycles.samples = cfg['samples']
scene.cycles.use_denoising = cfg['denoise']
scene.cycles.seed = 41
scene.cycles.max_bounces = 7
scene.cycles.diffuse_bounces = 3
scene.cycles.glossy_bounces = 3
scene.cycles.transmission_bounces = 6
scene.cycles.sample_clamp_indirect = 4
scene.cycles.use_adaptive_sampling = True
scene.cycles.adaptive_threshold = 0.018
scene.render.resolution_x = W = cfg['width']
scene.render.resolution_y = H = cfg['height']
scene.render.resolution_percentage = 100
scene.render.image_settings.file_format = 'PNG'
scene.render.image_settings.color_mode = 'RGB'
scene.render.image_settings.color_depth = '8'
scene.render.filepath = '//Vela-frame.png'
scene.render.use_overwrite = False
scene.view_settings.view_transform = 'AgX'
scene.view_settings.look = 'AgX - Medium High Contrast'
scene.view_settings.exposure = 0
if cfg.get('crop'):
    x, y, w, h = cfg['crop']
    r = scene.render
    r.use_border = r.use_crop_to_border = True
    # Tiny subpixel offset avoids rounding down non-binary fractions.
    r.border_min_x = (x+.001)/W
    r.border_max_x = min(1,(x+w+.001)/W)
    r.border_min_y = (H-y-h+.001)/H
    r.border_max_y = min(1,(H-y+.001)/H)

def collection(name):
    c = bpy.data.collections.new(name)
    scene.collection.children.link(c)
    return c

model = collection('Vela • Model')
studio = collection('Vela • Lighting')
def linear(rgb):
    return tuple(v/12.92 if v <= .04045 else ((v+.055)/1.055)**2.4 for v in (i/255 for i in rgb))

def map_surface(key, m, surface, bs, col):
    nt = m.node_tree
    m['vela_pattern'] = surface['pattern']
    if surface['transmission'] > 0:
        bs.inputs['Metallic'].default_value = 0
        bs.inputs['Transmission Weight'].default_value = surface['transmission']
        bs.inputs['IOR'].default_value = surface['ior']
    if not (surface['base_map'] or surface['normal_map']):
        return
    uv = nt.nodes.new('ShaderNodeTexCoord')
    uv.location = (-1350,50)
    transform = nt.nodes.new('ShaderNodeMapping')
    transform.location = (-1130,50)
    transform.inputs['Scale'].default_value = (*surface['uv_scale'],1)
    transform.inputs['Location'].default_value = (*surface['uv_offset'],0)
    nt.links.new(uv.outputs['UV'],transform.inputs['Vector'])
    for role in ['base_map','normal_map']:
        data = surface[role]
        if not data: continue
        # Never use an imported filename to choose a worker path.
        path = root / ('map-'+key+'-'+role+'.png')
        with path.open('xb') as out:
            out.write(base64.b64decode(data['png'],validate=True))
        image = bpy.data.images.load(str(path),check_existing=False)
        image.name = 'n'+key+' '+role
        image.colorspace_settings.name = 'Non-Color' if role=='normal_map' else 'sRGB'
        image.pack()
        image.filepath = '//'+path.name
        tex = nt.nodes.new('ShaderNodeTexImage')
        tex.image = image
        tex.extension = 'REPEAT'
        tex.location = (-830,300 if role=='base_map' else -100)
        nt.links.new(transform.outputs[0],tex.inputs['Vector'])
        if role=='normal_map':
            normal = nt.nodes.new('ShaderNodeNormalMap')
            normal.location = (-445,-110)
            normal.inputs['Strength'].default_value = surface['normal_strength']
            nt.links.new(tex.outputs['Color'],normal.inputs['Color'])
            nt.links.new(normal.outputs['Normal'],bs.inputs['Normal'])
        else:
            mix = nt.nodes.new('ShaderNodeMixRGB')
            mix.blend_type = 'MULTIPLY'
            mix.location = (-445,300)
            mix.inputs[0].default_value = 1
            mix.inputs[1].default_value = col
            nt.links.new(tex.outputs['Color'],mix.inputs[2])
            nt.links.new(mix.outputs[0],bs.inputs['Base Color'])

def material(key, n):
    m = bpy.data.materials.new(n['name'])
    m.use_nodes = True
    m['vela_id'] = 'n'+key
    m['vela_tags'] = json.dumps(n['tags'])
    m.use_fake_user = True
    col = (*linear(n['rgb']), 1)
    m.diffuse_color = col
    nt = m.node_tree
    bs = nt.nodes.get('Principled BSDF')
    bs.inputs['Base Color'].default_value = col
    bs.inputs['Metallic'].default_value = n['metallic']
    bs.inputs['Roughness'].default_value = n['roughness']
    tags = set(n['tags'])
    if n.get('surface'):
        map_surface(key,m,n['surface'],bs,col)
        if 'emissive' in tags:
            bs.inputs['Emission Color'].default_value = col
            bs.inputs['Emission Strength'].default_value = 5.5
        return m
    if 'glass' in tags:
        bs.inputs['Base Color'].default_value = (.93,.973,1,1)
        bs.inputs['Transmission Weight'].default_value = 1
        bs.inputs['Metallic'].default_value = 0
        bs.inputs['Roughness'].default_value = .035
        bs.inputs['IOR'].default_value = 1.47
    if 'emissive' in tags or 'opal' in tags:
        bs.inputs['Emission Color'].default_value = col
        bs.inputs['Emission Strength'].default_value = (3.0 if 'opal' in tags else 5.5)
    if 'opal' in tags:
        bs.inputs['Subsurface Weight'].default_value = .3
        bs.inputs['Transmission Weight'].default_value = .32
    if 'brushed' in tags:
        bs.inputs['Anisotropic'].default_value = .45
    if 'fabric' in tags:
        bs.inputs['Sheen Weight'].default_value = .34
    if 'water' in tags:
        bs.inputs['Roughness'].default_value = .065
        bs.inputs['Metallic'].default_value = .68
    for tag,scale,strength,depth in [('water',2,.22,.046),('fabric',340,.28,.0015),
                                    ('wood',17,.18,.002),('stone',35,.14,.003),
                                    ('plaster',75,.13,.002),('brushed',460,.09,.0005)]:
        if tag not in tags: continue
        tex = nt.nodes.new('ShaderNodeTexCoord')
        tex.location = (-1150,70)
        mapping = nt.nodes.new('ShaderNodeMapping')
        mapping.location = (-940,60)
        mapping.inputs['Scale'].default_value = {'wood':(1,14,1),'water':(1,4,1),'brushed':(1,1,12)}.get(tag,(1,1,1))
        nt.links.new(tex.outputs['Object'],mapping.inputs['Vector'])
        noise = nt.nodes.new('ShaderNodeTexNoise')
        noise.location = (-700,70)
        noise.inputs['Scale'].default_value = scale
        noise.inputs['Detail'].default_value = 3
        nt.links.new(mapping.outputs[0],noise.inputs['Vector'])
        bump = nt.nodes.new('ShaderNodeBump')
        bump.location = (-390,-210)
        bump.inputs['Strength'].default_value = strength
        bump.inputs['Distance'].default_value = depth
        nt.links.new(noise.outputs['Fac'],bump.inputs['Height'])
        nt.links.new(bump.outputs[0],bs.inputs['Normal'])
        if tag in ('stone','fabric','wood'):
            ramp = nt.nodes.new('ShaderNodeValToRGB')
            ramp.location = (-410,140)
            for el,factor in zip(ramp.color_ramp.elements, (.42,1.32) if tag=='wood' else (.74,1.14)):
                el.color = (*[v*factor for v in col[:3]],1)
            nt.links.new(noise.outputs['Fac'],ramp.inputs[0])
            nt.links.new(ramp.outputs[0],bs.inputs['Base Color'])
        break
    return m

def geometry(key,g):
    mesh = bpy.data.meshes.new('g'+key+' • '+g['kind'])
    mesh['vela_resource'] = 'g'+key
    k = g['kind']
    source = doc['mapped'].get(key,g)
    if k == 'mesh' or key in doc['mapped']:
        idx = source['indices']
        mesh.from_pydata(doc.get('rigs',{}).get(key,{}).get('rest',source['vertices']), [], list(zip(idx[::3],idx[1::3],idx[2::3])))
    else:
        bm = bmesh.new()
        bm.loops.layers.uv.new()
        if k == 'box':
            bmesh.ops.create_cube(bm,size=1,calc_uvs=True)
        elif k == 'plane':
            bmesh.ops.create_grid(bm,x_segments=1,y_segments=1,size=.5,calc_uvs=True)
        elif k == 'sphere':
            bmesh.ops.create_uvsphere(bm,u_segments=g['segments'],v_segments=g['rings'],radius=.5,calc_uvs=True)
        elif k == 'cylinder':
            bmesh.ops.create_cone(bm,cap_ends=True,cap_tris=False,segments=g['segments'],radius1=.5,radius2=.5,depth=1,calc_uvs=True)
        bmesh.ops.scale(bm,vec=Vector(g['size']),verts=list(bm.verts))
        bm.to_mesh(mesh)
        bm.free()
    if k in ('mesh','sphere','cylinder'):
        for f in mesh.polygons:
            f.use_smooth = k!='cylinder' or abs(f.normal.z)<.9
    if source.get('uvs'):
        uv = mesh.uv_layers.new(name='Vela UV')
        for loop in mesh.loops:
            uv.data[loop.index].uv = source['uvs'][loop.vertex_index]
    if g.get('profile'):
        mesh['vela_profile'] = json.dumps(g['profile'],separators=(',',':'))
        uv = mesh.uv_layers.new(name='Profile UV')
        for face in mesh.polygons:
            face.use_smooth = False
            x,y,z = map(abs,face.normal)
            axes = (0,1) if z>=max(x,y) else (1,2) if x>=y else (0,2)
            for i in face.loop_indices:
                p = mesh.vertices[mesh.loops[i].vertex_index].co
                uv.data[i].uv = (p[axes[0]],p[axes[1]])
    mesh.update()
    return mesh

meshes = {key:geometry(key,g) for key,g in geo.items()}
mats = {key:material(key,n) for key,n in nodes.items() if n['kind']=='material'}
objects = {}
for key,n in nodes.items():
    k = n['kind']
    if k == 'material': continue
    data = None
    if k == 'camera':
        data = bpy.data.cameras.new(n['name'])
        data.sensor_fit = 'VERTICAL'
        data.sensor_height = 24
        data.lens = 12/math.tan(math.radians(n['fov'])/2)
        data.clip_start = .001
        data.clip_end = 10000
    elif k == 'light':
        data = bpy.data.lights.new(n['name'],'POINT')
        data.energy = n['intensity'] * (.12 if product else .24)
        data.color = linear(n['rgb'])
        data.shadow_soft_size = .025 if product else .45
    elif n['gid'] is not None:
        data = meshes[str(n['gid'])]
    o = bpy.data.objects.new(n['name'],data)
    model.objects.link(o)
    objects[key] = o
    if k == "light":
        o.visible_transmission = False
        o.visible_glossy = False
    o['vela_id'] = 'n'+key
    o['vela_name'] = n['name']
    o['vela_tags'] = json.dumps(n['tags'])
    o['vela_pivot_m'] = n['pivot']
    x,y,z,w = n['rot']
    q = Quaternion((w,x,y,z))
    o.rotation_mode = 'QUATERNION'
    o.rotation_quaternion = q
    o.scale = n['scale']
    p = Vector(n['pivot'])
    o.location = Vector(n['pos']) + p - q @ (p * Vector(n['scale']))
    if o.type == 'MESH':
        mat = mats[str(n['mat'])] if n['mat'] is not None else material(key,n)
        if not data.materials: data.materials.append(mat)
        o.material_slots[0].link = 'OBJECT'
        o.material_slots[0].material = mat
        if 'glass' in json.loads(mat['vela_tags']) and 'vela_pattern' not in mat:o.visible_shadow=False
        if k in ('box','cylinder') and preset!='neutral':
            smallest = min(geo[str(n['gid'])]['size'])
            bevel = o.modifiers.new('Edge radius','BEVEL')
            bevel.width = min(.0012 if product else .012,smallest*.12)
            bevel.segments = 3
            bevel.harden_normals = True
            if 'cushion' in n['tags']:
                bevel.width = smallest*.32
                bevel.segments = 6
for key,o in objects.items():
    parent = nodes[key]['parent']
    if parent is not None: o.parent = objects[str(parent)]
# Create editable rest bones, skin groups and a solved FK pose. Local bone
# axes in Blender vary with roll, so convert each delta into its rest frame.
def armature(o,rig):
    data=bpy.data.armatures.new(o.name+' Armature')
    arm=bpy.data.objects.new(data.name,data)
    model.objects.link(arm)
    arm.parent=o.parent
    arm.matrix_basis=o.matrix_basis.copy()
    arm.show_in_front=True
    bpy.context.view_layer.objects.active=arm
    arm.select_set(True)
    bpy.ops.object.mode_set(mode='EDIT')
    names=[]
    for i,b in enumerate(rig['bones']):
        bone=data.edit_bones.new(b['name'])
        names.append(bone.name)
        bone.head=b['head_m']
        bone.tail=b['tail_m']
        if b['parent'] is not None:
            bone.parent=data.edit_bones[names[b['parent']]]
            if (bone.parent.tail-bone.head).length<1e-7:bone.use_connect=True
    bpy.ops.object.mode_set(mode='OBJECT')
    arm.select_set(False)
    groups=[o.vertex_groups.new(name=n) for n in names]
    buckets={}
    for i,w in enumerate(rig['weights']):
        for k,a in zip(w['joints'],w['weights']):
            if a:buckets.setdefault((k,a),[]).append(i)
    for (k,a),ids in buckets.items():groups[k].add(ids,a/255.,'REPLACE')
    solved=[]
    for i,(b,j) in enumerate(zip(rig['bones'],rig['posed'])):
        x,y,z,w=j['rotation']
        r=Quaternion((w,x,y,z))
        solved.append(r)
        delta=r if b['parent'] is None else solved[b['parent']].inverted() @ r
        pb=arm.pose.bones[names[i]]
        basis=pb.bone.matrix_local.to_quaternion()
        pb.rotation_mode='QUATERNION'
        pb.rotation_quaternion=basis.inverted() @ delta @ basis
    mod=o.modifiers.new('Vela skin','ARMATURE')
    mod.object=arm

for key,o in objects.items():
    skin=doc.get('rigs',{}).get(str(nodes[key]['gid']))
    if skin:armature(o,skin)

scene.camera = objects[cfg['camera'][1:]]
bpy.context.view_layer.update()

def area(name,pos,aim,power,size,color,height=None):
    light = bpy.data.lights.new(name,'AREA')
    light.energy = power
    light.shape = 'RECTANGLE'
    light.size = size
    light.size_y = height or size
    light.color = color
    obj = bpy.data.objects.new(name,light)
    studio.objects.link(obj)
    obj.location = pos
    obj.rotation_euler = (Vector(aim)-Vector(pos)).to_track_quat('-Z','Y').to_euler()

scene.world = world = bpy.data.worlds.new('Vela • '+preset)
world.use_nodes = True
nt = world.node_tree
bg = nt.nodes.get('Background')
bg.inputs[0].default_value = (.74,.78,.88,1)
bg.inputs[1].default_value = .32 if product else .9
if product:
    area('Key',(-.75,-.87,1.34),(0,0,.2),28,.62,(1,.83,.68),.93)
    area('Rim',(.7,.86,1.1),(0,0,.2),24,.53,(1,.9,.77),.82)
    area('Fill',(.98,-.45,.64),(0,0,.2),5,.28,(.75,.83,1),.87)
elif dusk:
    bg.inputs[1].default_value = .65
    tex = nt.nodes.new('ShaderNodeTexCoord')
    sep = nt.nodes.new('ShaderNodeSeparateXYZ')
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    tex.location=(-900,0)
    sep.location=(-680,0)
    ramp.location=(-480,0)
    flip = nt.nodes.new('ShaderNodeMath')
    flip.operation = 'MULTIPLY'
    flip.inputs[1].default_value = -1
    flip.location = (-680,-180)
    nt.links.new(tex.outputs['Normal'],sep.inputs[0])
    nt.links.new(sep.outputs['Z'],flip.inputs[0])
    nt.links.new(flip.outputs[0],ramp.inputs[0])
    ramp.color_ramp.elements[0].color = (.81,.74,1.,1)
    ramp.color_ramp.elements[1].color = (.078,.14,.43,1)
    ramp.color_ramp.elements[1].position = .60
    nt.links.new(ramp.outputs[0],bg.inputs[0])
    area('Sky',(-5,-7,10),(0,1,3),720,10,(.44,.59,1))
    area('Evening rim',(10,-4,6),(2,1,3),400,5,(.55,.66,1))
elif preset=='daylight':
    sun=bpy.data.lights.new('Sun','SUN')
    sun.angle=math.radians(8)
    sun.energy=2
    o=bpy.data.objects.new('Sun',sun)
    studio.objects.link(o)
    o.rotation_euler=(.57,-.42,-.18)
look=cfg.get('lighting')
if look:
    # Fixed path contains validated, canonical RGBE bytes in this private job.
    sky=bpy.data.images.load(str(root/'sky.hdr'),check_existing=False)
    sky.name='Vela environment'
    sky.pack()
    sky.filepath='//sky.hdr'
    tex=nt.nodes.new('ShaderNodeTexEnvironment')
    tex.image=sky
    tex.location=(-435,350)
    uv=nt.nodes.new('ShaderNodeTexCoord')
    uv.location=(-965,350)
    turn=nt.nodes.new('ShaderNodeMapping')
    turn.location=(-725,350)
    turn.inputs['Rotation'].default_value[2]=math.radians(look['rotation_deg'])
    nt.links.new(uv.outputs['Generated'],turn.inputs['Vector'])
    nt.links.new(turn.outputs['Vector'],tex.inputs['Vector'])
    nt.links.new(tex.outputs[0],bg.inputs[0])
    bg.inputs[1].default_value=look['strength']*(.72 if dusk else 1)
    scene.cycles.diffuse_bounces=look['bounces']
    scene.cycles.max_bounces=max(7,look['bounces']+4)
    for light in bpy.data.lights:
        if light.type=='SUN':light.angle=math.radians(8)*look['softness']
        elif light.type=='AREA':
            light.size=max(.005,light.size*look['softness'])
            light.size_y=max(.005,light.size_y*look['softness'])
        elif light.type=='POINT':light.shadow_soft_size=.18*look['softness']
    scene['vela_lighting']=json.dumps(look)
scene['vela_adapter']='0.8.0' 
scene.render.use_file_extension=True
converted = time.monotonic()
if cfg['format']=='blend':
    bpy.ops.wm.save_as_mainfile(filepath=str(root/'result.blend'),compress=False,check_existing=False)
else:
    scene.render.filepath = str(root/'result.png')
    bpy.ops.render.render(write_still=True)
report = dict(adapter='0.17.0',blender=bpy.app.version_string,objects=len(objects),linked_meshes=len(meshes),
              lighting=look,packed_maps=sum(1 for img in bpy.data.images if img.packed_file and img.name!='Vela environment'),materials=len(mats),camera=cfg['camera'],preset=preset,exposure=0,seed=41,
              conversion_ms=round((converted-start)*1000,2),output_ms=round((time.monotonic()-converted)*1000,2),
              losses=(['Armatures use the solved pose. IK constraints stay in the .vela project.'] if doc.get('rigs') else [])+['One-way copy. Vela pivots are baked into local translation and stored as metadata.',
                      'Profile modifiers are baked with recipe metadata. Primitive UVs are rebuilt. Free meshes use smooth shading.',
                      'Light energy and preset materials are approximations. No undo history is transferred.'])
(root/'report.json').write_text(json.dumps(report), encoding='utf8')
