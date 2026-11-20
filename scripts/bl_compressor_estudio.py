import bpy
import math
import json
from mathutils import Vector

OUT = "/home/mejias/Documentos/Projetos/Software/Compressores/figuras_blender/compressores"
L, W, H = 2.88, 1.45, 2.184
BASE = 0.16

bpy.ops.object.select_all(action="SELECT")
bpy.ops.object.delete(use_global=False)
for datablocks in (bpy.data.meshes, bpy.data.cameras, bpy.data.lights):
    for item in list(datablocks):
        if item.users == 0:
            datablocks.remove(item)
for mat in list(bpy.data.materials):
    bpy.data.materials.remove(mat)
for collection in list(bpy.data.collections):
    bpy.data.collections.remove(collection)

scene = bpy.context.scene
for name in ["COMPRESSOR", "ACCESSORIES", "STUDIO"]:
    collection = bpy.data.collections.new(name)
    scene.collection.children.link(collection)
collections = {name: bpy.data.collections[name] for name in ["COMPRESSOR", "ACCESSORIES", "STUDIO"]}
current_collection = collections["COMPRESSOR"]

def move_to_collection(obj, collection=None):
    target = collection or current_collection
    for source in list(obj.users_collection):
        source.objects.unlink(obj)
    target.objects.link(obj)
    return obj

def rgba(hex_color):
    h = hex_color.lstrip("#")
    values = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    return tuple(v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in values) + (1.0,)

def material(name, color, metallic=0.0, roughness=0.4, noise=0.0, bump=0.0):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nodes = mat.node_tree.nodes
    nodes.clear()
    links = mat.node_tree.links
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    output = nodes.new("ShaderNodeOutputMaterial")
    output.is_active_output = True
    links.new(bsdf.outputs["BSDF"], output.inputs["Surface"])
    base = rgba(color)
    bsdf.inputs["Base Color"].default_value = base
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = roughness
    if noise:
        tex = nodes.new("ShaderNodeTexNoise")
        tex.inputs["Scale"].default_value = noise
        ramp = nodes.new("ShaderNodeValToRGB")
        ramp.color_ramp.elements[0].position = 0.2
        ramp.color_ramp.elements[0].color = tuple(c * 0.72 for c in base[:3]) + (1.0,)
        ramp.color_ramp.elements[1].position = 0.8
        ramp.color_ramp.elements[1].color = tuple(min(1.0, c * 1.18) for c in base[:3]) + (1.0,)
        links.new(tex.outputs["Fac"], ramp.inputs["Fac"])
        links.new(ramp.outputs["Color"], bsdf.inputs["Base Color"])
        if bump:
            relief = nodes.new("ShaderNodeBump")
            relief.inputs["Strength"].default_value = 0.18
            relief.inputs["Distance"].default_value = bump
            links.new(tex.outputs["Fac"], relief.inputs["Height"])
            links.new(relief.outputs["Normal"], bsdf.inputs["Normal"])
    return mat

def emission(name, color, strength):
    mat = material(name, color, metallic=0.05, roughness=0.25)
    nodes = mat.node_tree.nodes
    bsdf = next(node for node in nodes if node.type == "BSDF_PRINCIPLED")
    bsdf.inputs["Emission Color"].default_value = rgba(color)
    bsdf.inputs["Emission Strength"].default_value = strength
    return mat

M = {
    "body": material("Powder coat — blue grey", "#8799A4", metallic=0.42, roughness=0.34, noise=145, bump=0.0007),
    "panel": material("Powder coat — secondary", "#9BA9B0", metallic=0.35, roughness=0.38, noise=160, bump=0.0005),
    "accent": material("Atlas accent", "#17698A", metallic=0.35, roughness=0.3),
    "dark": material("Dark graphite", "#20292F", metallic=0.55, roughness=0.32),
    "vent": material("Vent interior", "#10171B", metallic=0.15, roughness=0.5),
    "steel": material("Brushed stainless", "#AEBBC1", metallic=0.88, roughness=0.27, noise=210, bump=0.00035),
    "chrome": material("Machined fasteners", "#D1D8DB", metallic=0.96, roughness=0.19),
    "rubber": material("Rubber", "#15191B", metallic=0.0, roughness=0.72, noise=95, bump=0.0008),
    "glass": material("Display glass", "#18333D", metallic=0.25, roughness=0.17),
    "screen": emission("Display backlight", "#5FC4D8", 0.7),
    "label": material("Lettering", "#E6ECEE", metallic=0.15, roughness=0.42),
    "yellow": material("Safety yellow", "#DAB62B", metallic=0.08, roughness=0.43),
    "green": emission("Status green", "#42D38B", 1.2),
    "dial": material("Gauge dial", "#E5E7E2", metallic=0.0, roughness=0.55),
    "floor": material("Studio concrete", "#4A5054", metallic=0.05, roughness=0.76, noise=5.5, bump=0.012),
}

def finish(obj, mat, bevel=0.0, smooth=False):
    if mat:
        obj.data.materials.append(mat)
    if bevel:
        bpy.context.view_layer.objects.active = obj
        bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
        mod = obj.modifiers.new("Edge radii", "BEVEL")
        mod.width = bevel
        mod.segments = 3
        mod.harden_normals = True
        normal = obj.modifiers.new("Weighted normals", "WEIGHTED_NORMAL")
        normal.keep_sharp = True
    if smooth and obj.type == "MESH":
        for polygon in obj.data.polygons:
            polygon.use_smooth = len(polygon.vertices) == 4
    return move_to_collection(obj)

def box(name, dims, loc, mat, bevel=0.006, rotation=(0, 0, 0)):
    bpy.ops.mesh.primitive_cube_add(size=1, location=loc, rotation=rotation)
    obj = bpy.context.object
    obj.name = name
    obj.scale = tuple(dims)
    return finish(obj, mat, bevel)

def cylinder(name, radius, depth, loc, mat, rotation=(0, 0, 0), vertices=64, bevel=0.002):
    bpy.ops.mesh.primitive_cylinder_add(vertices=vertices, radius=radius, depth=depth, location=loc, rotation=rotation)
    obj = bpy.context.object
    obj.name = name
    return finish(obj, mat, bevel, smooth=True)

def sphere(name, radius, loc, scale, mat):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=64, ring_count=32, radius=radius, location=loc)
    obj = bpy.context.object
    obj.name = name
    obj.scale = scale
    for polygon in obj.data.polygons:
        polygon.use_smooth = True
    return finish(obj, mat)

def torus(name, major, minor, loc, mat, rotation=(0, 0, 0)):
    bpy.ops.mesh.primitive_torus_add(major_radius=major, minor_radius=minor, major_segments=72, minor_segments=12, location=loc, rotation=rotation)
    obj = bpy.context.object
    obj.name = name
    for polygon in obj.data.polygons:
        polygon.use_smooth = True
    return finish(obj, mat)

def tube(name, start, end, radius, mat):
    a, b = Vector(start), Vector(end)
    direction = b - a
    obj = cylinder(name, radius, direction.length, (a + b) / 2, mat, bevel=0.001)
    obj.rotation_euler = direction.to_track_quat("Z", "Y").to_euler()
    return obj

def text(name, body, size, loc, mat, rotation=(math.pi / 2, 0, 0), extrude=0.0007):
    bpy.ops.object.text_add(location=loc, rotation=rotation)
    obj = bpy.context.object
    obj.name = name
    obj.data.body = body
    obj.data.align_x = "CENTER"
    obj.data.size = size
    obj.data.extrude = extrude
    obj.data.bevel_depth = 0.0002
    return finish(obj, mat)

def front_bolt(name, x, z, y=-W / 2 + 0.004):
    return cylinder(name, 0.009, 0.007, (x, y, z), M["chrome"], rotation=(math.pi / 2, 0, 0), vertices=6, bevel=0.0008)

box("Skid", (L, W, BASE), (0, 0, BASE / 2), M["dark"], bevel=0.018)
for x in (-0.86, 0.86):
    box("Forklift recess", (0.38, 0.018, 0.075), (x, -W / 2 + 0.008, 0.073), M["vent"], bevel=0.006)
for x in (-1.18, 1.18):
    for y in (-0.52, 0.52):
        box("Vibration isolator", (0.20, 0.20, 0.045), (x, y, 0.024), M["rubber"], bevel=0.009)
box("Canopy", (L - 0.035, W - 0.035, H - BASE - 0.025), (0, 0, BASE + (H - BASE - 0.025) / 2), M["body"], bevel=0.026)
box("Roof cap", (L - 0.012, W - 0.012, 0.055), (0, 0, H - 0.0275), M["panel"], bevel=0.016)

for index, (cx, width) in enumerate([(-0.95, 0.88), (0.0, 0.88), (0.95, 0.88)]):
    y = -W / 2 + 0.011
    box(f"Door {index + 1}", (width, 0.018, 1.55), (cx, y, 1.05), M["panel"], bevel=0.009)
    for z in (0.36, 1.68):
        cylinder("Door hinge", 0.013, 0.11, (cx - width / 2 + 0.035, y - 0.004, z), M["dark"], vertices=32)
    for dx in (-width / 2 + 0.055, width / 2 - 0.055):
        for z in (0.31, 0.87, 1.76):
            front_bolt("Door fastener", cx + dx, z)
    hx = cx + width / 2 - 0.12
    for z in (0.94, 1.08):
        box("Handle stand-off", (0.035, 0.014, 0.025), (hx, y - 0.004, z), M["dark"], bevel=0.003)
    box("Door handle", (0.028, 0.018, 0.19), (hx, y - 0.011, 1.01), M["rubber"], bevel=0.008)

text("Manufacturer", "ATLAS COPCO", 0.105, (-0.90, -W / 2 + 0.0005, 1.84), M["accent"])
text("Model", "ZT 75 VSD", 0.068, (-0.90, -W / 2 + 0.0005, 1.71), M["accent"])
box("Warning plaque", (0.10, 0.008, 0.075), (-1.22, -W / 2 + 0.003, 1.40), M["yellow"], bevel=0.004)
text("Warning mark", "!", 0.055, (-1.22, -W / 2 - 0.001, 1.385), M["dark"])

cx = 0.96
box("Controller frame", (0.34, 0.035, 0.27), (cx, -W / 2 + 0.003, 1.47), M["dark"], bevel=0.014)
box("Controller glass", (0.275, 0.014, 0.17), (cx, -W / 2 - 0.018, 1.49), M["glass"], bevel=0.006)
box("Controller screen", (0.225, 0.007, 0.105), (cx, -W / 2 - 0.026, 1.51), M["screen"], bevel=0.003)
for index in range(4):
    cylinder("Controller key", 0.012, 0.008, (cx - 0.095 + index * 0.064, -W / 2 - 0.022, 1.37), M["label"], rotation=(math.pi / 2, 0, 0), vertices=32)
cylinder("Status lamp", 0.009, 0.008, (cx + 0.13, -W / 2 - 0.020, 1.62), M["green"], rotation=(math.pi / 2, 0, 0), vertices=32)

box("Side ventilation recess", (0.024, 0.98, 0.82), (L / 2 - 0.012, 0.12, 1.18), M["vent"], bevel=0.008)
for i in range(19):
    z = 0.80 + i * 0.041
    box("Ventilation louvre", (0.026, 0.91, 0.018), (L / 2 - 0.003, 0.12, z), M["body"], bevel=0.003)
for y in (-0.34, 0.58):
    for z in (0.75, 1.62):
        cylinder("Vent panel screw", 0.008, 0.008, (L / 2 + 0.003, y, z), M["chrome"], rotation=(0, math.pi / 2, 0), vertices=6, bevel=0.0007)

for fan_x in (-0.70, 0.70):
    cylinder("Fan well", 0.35, 0.028, (fan_x, 0, H - 0.036), M["vent"], vertices=80)
    torus("Fan guard ring", 0.345, 0.012, (fan_x, 0, H - 0.012), M["chrome"])
    cylinder("Fan hub", 0.065, 0.025, (fan_x, 0, H - 0.014), M["dark"], vertices=48)
    for i in range(8):
        angle = i * math.pi / 4
        x = fan_x + 0.145 * math.cos(angle)
        y = 0.145 * math.sin(angle)
        box("Fan blade", (0.24, 0.065, 0.010), (x, y, H - 0.015), M["dark"], bevel=0.009, rotation=(0, 0, angle + 0.45))
    for i in range(4):
        angle = math.pi / 4 + i * math.pi / 2
        x = fan_x + 0.29 * math.cos(angle)
        y = 0.29 * math.sin(angle)
        cylinder("Fan guard fixing", 0.007, 0.008, (x, y, H - 0.004), M["chrome"], vertices=6, bevel=0.0006)

for x in (-1.24, 1.24):
    for y in (-0.52, 0.52):
        torus("Lifting eye", 0.027, 0.007, (x, y, H - 0.008), M["dark"], rotation=(math.pi / 2, 0, 0))

current_collection = collections["ACCESSORIES"]
vx, vy = -3.05, 0.30
cylinder("Receiver shell", 0.60, 1.90, (vx, vy, 1.25), M["steel"], vertices=96)
sphere("Receiver top head", 0.60, (vx, vy, 2.20), (1, 1, 1 / 3), M["steel"])
sphere("Receiver bottom head", 0.60, (vx, vy, 0.30), (1, 1, 1 / 3), M["steel"])
for z in (0.30, 2.20):
    torus("Receiver weld seam", 0.601, 0.005, (vx, vy, z), M["chrome"])
for angle in (math.pi / 4, 3 * math.pi / 4, 5 * math.pi / 4, 7 * math.pi / 4):
    x = vx + 0.43 * math.cos(angle)
    y = vy + 0.43 * math.sin(angle)
    box("Receiver support", (0.085, 0.085, 0.28), (x, y, 0.14), M["dark"], bevel=0.008)
cylinder("Receiver top neck", 0.055, 0.10, (vx, vy, 2.35), M["chrome"], vertices=48)
cylinder("Receiver flange", 0.095, 0.025, (vx, vy, 2.32), M["chrome"], vertices=48)
cylinder("Gauge body", 0.075, 0.045, (vx, vy - 0.62, 1.58), M["dark"], rotation=(math.pi / 2, 0, 0), vertices=48)
cylinder("Gauge face", 0.064, 0.008, (vx, vy - 0.647, 1.58), M["dial"], rotation=(math.pi / 2, 0, 0), vertices=48)
tube("Gauge needle", (vx, vy - 0.653, 1.58), (vx + 0.035, vy - 0.653, 1.61), 0.003, M["dark"])
cylinder("Inspection cover", 0.14, 0.045, (vx, vy - 0.60, 0.72), M["steel"], rotation=(math.pi / 2, 0, 0), vertices=64)
for i in range(8):
    a = i * math.pi / 4
    cylinder("Inspection bolt", 0.010, 0.010, (vx + 0.115 * math.cos(a), vy - 0.63, 0.72 + 0.115 * math.sin(a)), M["chrome"], rotation=(math.pi / 2, 0, 0), vertices=6, bevel=0.0007)
text("Receiver label", "AR COMPRIMIDO", 0.09, (vx, vy - 0.606, 1.14), M["accent"])

psa_x = 2.75
for index, x in enumerate((psa_x - 0.27, psa_x + 0.27)):
    cylinder("PSA shell", 0.15, 2.42, (x, 0.28, 1.44), M["steel"], vertices=64)
    sphere("PSA top head", 0.15, (x, 0.28, 2.65), (1, 1, 0.55), M["steel"])
    sphere("PSA bottom head", 0.15, (x, 0.28, 0.23), (1, 1, 0.55), M["steel"])
    for z in (0.23, 2.65):
        torus("PSA seam", 0.151, 0.004, (x, 0.28, z), M["chrome"])
    for angle in (0, math.pi):
        box("PSA foot", (0.07, 0.07, 0.20), (x + 0.09 * math.cos(angle), 0.28, 0.10), M["dark"], bevel=0.005)
    cylinder("PSA valve neck", 0.028, 0.09, (x, 0.28, 2.72), M["chrome"], vertices=32)
    cylinder("PSA valve", 0.047, 0.045, (x, 0.28, 2.68), M["dark"], vertices=32)
    text("PSA tower label", "A" if index == 0 else "B", 0.075, (x, 0.126, 1.55), M["accent"])
for z in (0.38, 2.48):
    tube("PSA manifold", (psa_x - 0.27, 0.28, z), (psa_x + 0.27, 0.28, z), 0.026, M["steel"])
tube("PSA outlet", (psa_x, 0.28, 2.48), (psa_x, -0.20, 2.48), 0.026, M["steel"])
box("PSA control box", (0.28, 0.14, 0.34), (psa_x, -0.03, 1.18), M["dark"], bevel=0.016)
box("PSA control display", (0.20, 0.012, 0.12), (psa_x, -0.107, 1.23), M["screen"], bevel=0.005)

for index, x in enumerate((3.65, 4.02)):
    cylinder("Filter bowl", 0.065, 0.64, (x, 0.20, 0.43), M["steel"], vertices=48)
    sphere("Filter bottom", 0.065, (x, 0.20, 0.11), (1, 1, 0.45), M["steel"])
    torus("Filter bowl clamp", 0.068, 0.008, (x, 0.20, 0.73), M["dark"])
    box("Filter head", (0.19, 0.13, 0.20), (x, 0.20, 0.83), M["dark"], bevel=0.012)
    tube("Filter port", (x - 0.11, 0.20, 0.88), (x + 0.11, 0.20, 0.88), 0.025, M["chrome"])
    text("Filter label", "PRE" if index == 0 else "POS", 0.038, (x, 0.128, 0.84), M["label"])

current_collection = collections["STUDIO"]
box("Studio floor", (30, 30, 0.08), (0, 0, -0.055), M["floor"], bevel=0.0)
world = scene.world or bpy.data.worlds.new("Studio world")
scene.world = world
world.use_nodes = True
background = world.node_tree.nodes.get("Background")
background.inputs["Color"].default_value = (0.18, 0.18, 0.18, 1)
background.inputs["Strength"].default_value = 0.45

def area(name, loc, target, energy, size, color):
    bpy.ops.object.light_add(type="AREA", location=loc)
    light = bpy.context.object
    light.name = name
    light.data.energy = energy
    light.data.shape = "DISK"
    light.data.size = size
    light.data.color = color
    light.rotation_euler = (Vector(target) - light.location).to_track_quat("-Z", "Y").to_euler()
    return move_to_collection(light, collections["STUDIO"])

area("Key — warm softbox", (1.5, -5.0, 7.0), (0, 0, 1), 960, 5.0, (1.0, 0.88, 0.76))
area("Fill — neutral softbox", (-5.0, -1.5, 4.0), (-0.5, 0, 1), 600, 4.5, (0.86, 0.93, 1.0))
area("Rim — cool softbox", (3.0, 4.0, 6.0), (0.5, 0, 1.2), 1080, 4.0, (0.76, 0.87, 1.0))

bpy.ops.object.camera_add(location=(7.7, -11.8, 6.2))
cam = bpy.context.object
cam.name = "Camera — full set"
cam.data.lens = 48
cam.rotation_euler = (Vector((0.35, 0.0, 1.12)) - cam.location).to_track_quat("-Z", "Y").to_euler()
move_to_collection(cam, collections["STUDIO"])
scene.camera = cam
scene.render.engine = "CYCLES"
scene.cycles.device = "CPU"
scene.cycles.samples = 256
scene.cycles.use_denoising = True
scene.render.threads_mode = "FIXED"
scene.render.threads = 6
scene.render.resolution_x = 1920
scene.render.resolution_y = 1080
scene.render.resolution_percentage = 100
scene.render.image_settings.file_format = "PNG"
scene.render.image_settings.color_mode = "RGB"
scene.render.film_transparent = False
scene.view_settings.view_transform = "AgX"
scene.view_settings.look = "AgX - Medium High Contrast"
scene.render.filepath = f"{OUT}/conjunto_compressor_acessorios.png"
scene["representation"] = "Ilustração paramétrica; envelopes documentados; não é réplica OEM nem desenho de fabricação."
scene["compressor_envelope_m"] = [L, W, H]
scene["receiver_envelope_m"] = [1.20, 1.20, 2.40]
scene["psa_tower_envelope_m"] = [0.30, 0.30, 2.80]
bpy.ops.wm.save_as_mainfile(filepath=f"{OUT}/compressor_estudio.blend")
bpy.ops.render.render(write_still=True)
image = bpy.data.images.load(scene.render.filepath, check_existing=False)
pixels = image.pixels[:]
lumas = [(0.2126 * pixels[i] + 0.7152 * pixels[i + 1] + 0.0722 * pixels[i + 2]) * 255 for i in range(0, len(pixels) - 2, 1600)]
report = {
    "objects": len(bpy.data.objects),
    "mesh_objects": sum(obj.type == "MESH" for obj in bpy.data.objects),
    "materials": len(bpy.data.materials),
    "lights": sum(obj.type == "LIGHT" for obj in bpy.data.objects),
    "render_engine": scene.render.engine,
    "samples": scene.cycles.samples,
    "resolution": [scene.render.resolution_x, scene.render.resolution_y],
    "luma_mean": sum(lumas) / len(lumas),
    "render": scene.render.filepath,
    "canopy_dimensions_m": list(bpy.data.objects["Canopy"].dimensions),
}
assert abs(bpy.data.objects["Canopy"].dimensions.x - (L - 0.035)) < 1e-4
assert abs(bpy.data.objects["Canopy"].dimensions.y - (W - 0.035)) < 1e-4
assert abs(bpy.data.objects["Skid"].dimensions.x - L) < 1e-4
assert abs(bpy.data.objects["Skid"].dimensions.y - W) < 1e-4
print(json.dumps(report))
bpy.data.collections["ACCESSORIES"].hide_render = True
scene.camera.location = (4.2, -6.0, 3.3)
scene.camera.rotation_euler = (Vector((0, 0, 1.08)) - scene.camera.location).to_track_quat("-Z", "Y").to_euler()
scene.camera.data.lens = 55
scene.render.resolution_x = 1920
scene.render.resolution_y = 1080
scene.render.filepath = f"{OUT}/compressor_zt75_vsd.png"
bpy.ops.render.render(write_still=True)
image = bpy.data.images.load(scene.render.filepath, check_existing=False)
pixels = image.pixels[:]
lumas = [(0.2126 * pixels[i] + 0.7152 * pixels[i + 1] + 0.0722 * pixels[i + 2]) * 255 for i in range(0, len(pixels) - 2, 1600)]
print(json.dumps({"closeup_luma_mean": sum(lumas) / len(lumas), "closeup_render": scene.render.filepath}))
bpy.data.collections["COMPRESSOR"].hide_render = True
bpy.data.collections["ACCESSORIES"].hide_render = False
scene.camera.location = (7.4, -10.5, 5.5)
scene.camera.rotation_euler = (Vector((0.35, 0.0, 1.15)) - scene.camera.location).to_track_quat("-Z", "Y").to_euler()
scene.camera.data.lens = 48
scene.render.filepath = f"{OUT}/acessorios.png"
bpy.ops.render.render(write_still=True)
image = bpy.data.images.load(scene.render.filepath, check_existing=False)
pixels = image.pixels[:]
lumas = [(0.2126 * pixels[i] + 0.7152 * pixels[i + 1] + 0.0722 * pixels[i + 2]) * 255 for i in range(0, len(pixels) - 2, 1600)]
print(json.dumps({"accessories_luma_mean": sum(lumas) / len(lumas), "accessories_render": scene.render.filepath}))
bpy.ops.wm.open_mainfile(filepath=f"{OUT}/compressor_estudio.blend")
