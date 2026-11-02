#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
render_par_rotores.py — Render Blender (headless) do par de rotores acoplado.

Uso:
    blender -b --python render_par_rotores.py -- \
        --stl /caminho/par_rotores_par.stl --saida /caminho/prefixo

Gera <saida>_render_iso.png e <saida>_render_lado.png (EEVEE, 1280x900).
O STL do par (macho+fêmea fundidos) é produzido por gerar_par_rotores.py.
"""
import bpy
import math
import os
import sys
from mathutils import Vector


def parse_args():
    argv = sys.argv
    argv = argv[argv.index("--") + 1:] if "--" in argv else []
    stl, saida = None, None
    for i, a in enumerate(argv):
        if a == "--stl":
            stl = argv[i + 1]
        elif a == "--saida":
            saida = argv[i + 1]
    if not stl or not saida:
        sys.exit("uso: blender -b --python render_par_rotores.py -- "
                 "--stl par.stl --saida prefixo")
    return stl, saida


def main():
    stl, saida = parse_args()
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.wm.stl_import(filepath=stl)
    par = bpy.context.selected_objects[0]
    par.name = "ParRotores"
    par.scale = (0.01, 0.01, 0.01)   # mm -> m
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)

    mat = bpy.data.materials.new("Aco")
    princ = next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    princ.inputs["Base Color"].default_value = (0.48, 0.52, 0.58, 1)
    princ.inputs["Metallic"].default_value = 0.85
    princ.inputs["Roughness"].default_value = 0.38
    par.data.materials.append(mat)

    bb = [par.matrix_world @ Vector(c) for c in par.bound_box]
    zmin = min(v.z for v in bb); zmax = max(v.z for v in bb)
    zmid = (zmin + zmax) / 2
    xmin = min(v.x for v in bb); xmax = max(v.x for v in bb)
    xmid = (xmin + xmax) / 2
    larg = xmax - xmin

    bpy.ops.mesh.primitive_plane_add(size=larg * 4, location=(xmid, 0, zmin - 0.005))
    chao = bpy.context.object
    mch = bpy.data.materials.new("Chao")
    pch = next(n for n in mch.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    pch.inputs["Base Color"].default_value = (0.7, 0.7, 0.72, 1)
    pch.inputs["Roughness"].default_value = 0.95
    chao.data.materials.append(mch)

    tgt = Vector((xmid, 0, zmid))

    def luz(nome, loc, energy, size, cor):
        o = bpy.data.objects.new(nome, bpy.data.lights.new(nome, "AREA"))
        o.data.energy = energy
        o.data.shape = "DISK"; o.data.size = size; o.data.color = cor
        o.location = loc
        o.rotation_euler = (tgt - o.location).to_track_quat("-Z", "Y").to_euler()
        bpy.context.collection.objects.link(o)

    luz("Key",  (xmid + 3.0, -2.5, zmid + 2.0), 1400, 3.5, (1.0, 0.95, 0.9))
    luz("Fill", (xmid - 3.0, -1.0, zmid + 0.8), 600, 3.5, (0.85, 0.9, 1.0))
    luz("Rim",  (xmid + 0.5, 3.0, zmid + 1.5), 1500, 2.5, (1.0, 1.0, 1.0))

    w = bpy.data.worlds.new("Mundo")
    w.use_nodes = True
    bg = next(n for n in w.node_tree.nodes if n.type == "BACKGROUND")
    bg.inputs[0].default_value = (0.55, 0.57, 0.62, 1)
    bg.inputs[1].default_value = 0.5
    bpy.context.scene.world = w

    sc = bpy.context.scene
    try:
        sc.render.engine = "BLENDER_EEVEE"
    except Exception:
        sc.render.engine = "BLENDER_EEVEE_NEXT"
    sc.render.resolution_x = 1280
    sc.render.resolution_y = 900
    sc.render.resolution_percentage = 100
    sc.render.image_settings.file_format = "PNG"

    def render(pos, nome):
        cam = bpy.data.objects.new("Cam", bpy.data.cameras.new("Cam"))
        cam.location = pos
        cam.rotation_euler = (tgt - cam.location).to_track_quat("-Z", "Y").to_euler()
        cam.data.lens = 58
        sc.camera = cam
        bpy.context.collection.objects.link(cam)
        sc.render.filepath = f"{saida}_render_{nome}.png"
        bpy.ops.render.render(write_still=True)
        print("render", nome, "ok")

    d = max(larg * 2.1, 4.6)
    render((xmid + d * 0.85, -d * 0.85, zmid + d * 0.45), "iso")
    render((xmid + d * 1.15, 0.0, zmid + d * 0.10), "lado")


main()
