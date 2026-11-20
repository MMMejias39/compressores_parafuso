import bpy
import json

PATH = "/home/mejias/Documentos/Projetos/Software/Compressores/figuras_blender/compressores"
bpy.ops.wm.open_mainfile(filepath=f"{PATH}/compressor_estudio.blend")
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
