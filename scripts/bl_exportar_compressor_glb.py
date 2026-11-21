import bpy
import json

PATH = "/home/mejias/Documentos/Projetos/Software/Compressores/figuras_blender/compressores"
bpy.ops.wm.open_mainfile(filepath=f"{PATH}/compressor_estudio.blend")

def rgba(hex_color):
    h = hex_color.lstrip("#")
    values = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    return tuple(v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in values) + (1.0,)

base_colors = {
    "Powder coat — blue grey": "#8799A4",
    "Powder coat — secondary": "#9BA9B0",
    "Atlas accent": "#17698A",
    "Dark graphite": "#20292F",
    "Vent interior": "#10171B",
    "Brushed stainless": "#AEBBC1",
    "Machined fasteners": "#D1D8DB",
    "Rubber": "#15191B",
    "Display glass": "#18333D",
    "Display backlight": "#5FC4D8",
    "Lettering": "#E6ECEE",
    "Safety yellow": "#DAB62B",
    "Status green": "#42D38B",
    "Gauge dial": "#E5E7E2",
    "Studio concrete": "#4A5054",
}
for name, color in base_colors.items():
    mat = bpy.data.materials.get(name)
    if mat is not None:
        if mat.node_tree is not None:
            mat.node_tree.nodes.clear()
        mat.use_nodes = False
        mat.diffuse_color = rgba(color)

bpy.ops.object.select_all(action="DESELECT")
selected = 0
active = None
for collection_name in ("COMPRESSOR", "ACCESSORIES"):
    for obj in bpy.data.collections[collection_name].objects:
        if obj.type in {"MESH", "CURVE", "FONT", "SURFACE"}:
            obj.select_set(True)
            active = obj
            selected += 1
if active is not None:
    bpy.context.view_layer.objects.active = active
window = bpy.context.window_manager.windows[0]
with bpy.context.temp_override(window=window, active_object=active):
    bpy.ops.export_scene.gltf(
        filepath=f"{PATH}/compressor_estudio.glb",
        export_format="GLB",
        use_selection=True,
        export_apply=True,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
        export_yup=True,
    )
print(json.dumps({"glb": f"{PATH}/compressor_estudio.glb", "selected_objects": selected}))
