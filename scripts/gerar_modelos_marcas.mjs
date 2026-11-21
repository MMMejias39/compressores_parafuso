import fs from 'node:fs';
import { spawn, spawnSync } from 'node:child_process';

const root = process.cwd();
const out = `${root}/figuras_blender/compressores/modelos`;
fs.mkdirSync(out, { recursive: true });

class BlenderMcp {
  constructor() {
    this.child = spawn(`${root}/.tools/mcp/venvs/blender-ahuja/bin/mcp-for-blender`, [], {
      env: { ...process.env, BLENDER_HOST: 'localhost', BLENDER_PORT: '9876', BLENDER_MCP_SAFE_MODE: '1', DISABLE_TELEMETRY: 'true' },
    });
    this.buffer = '';
    this.pending = new Map();
    this.next = 1;
    this.child.stdout.on('data', data => {
      this.buffer += data.toString();
      while (true) {
        const end = this.buffer.indexOf('\n');
        if (end < 0) break;
        const line = this.buffer.slice(0, end);
        this.buffer = this.buffer.slice(end + 1);
        if (!line.trim()) continue;
        try {
          const message = JSON.parse(line);
          if (message.id && this.pending.has(message.id)) {
            const { resolve, reject } = this.pending.get(message.id);
            this.pending.delete(message.id);
            if (message.error) reject(new Error(JSON.stringify(message.error)));
            else resolve(message.result);
          }
        } catch {}
      }
    });
  }
  call(method, params = {}, timeout = 300000) {
    return new Promise((resolve, reject) => {
      const id = this.next++;
      this.pending.set(id, { resolve, reject });
      this.child.stdin.write(JSON.stringify({ jsonrpc: '2.0', id, method, params }) + '\n');
      setTimeout(() => reject(new Error(`Timeout ${method}`)), timeout).unref();
    });
  }
  async initialize() {
    await this.call('initialize', { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'biblioteca-industrial', version: '1.0' } });
    this.child.stdin.write(JSON.stringify({ jsonrpc: '2.0', method: 'notifications/initialized', params: {} }) + '\n');
  }
  async execute(code, prompt) {
    const result = await this.call('tools/call', { name: 'execute_blender_code', arguments: { code, user_prompt: prompt } });
    const text = result?.structuredContent?.result || result?.content?.[0]?.text || '';
    if (result?.isError || String(text).includes('Error executing code') || String(text).includes('Rejected by safe mode')) {
      throw new Error(String(text));
    }
    console.log(String(text).slice(-800));
  }
  close() { this.child.kill(); }
}

function exportCurrent() {
  return `
bpy.ops.object.select_all(action="DESELECT")
active = None
for obj in bpy.context.scene.objects:
    if obj.type in {"MESH", "CURVE", "FONT", "SURFACE"}:
        obj.select_set(True)
        active = obj
if active is not None:
    bpy.context.view_layer.objects.active = active
window = bpy.context.window_manager.windows[0]
with bpy.context.temp_override(window=window, active_object=active):
    bpy.ops.export_scene.gltf(filepath=OUTPUT, export_format="GLB", use_selection=True, export_apply=True, export_texcoords=True, export_normals=True, export_materials="EXPORT", export_yup=True)
print(json.dumps({"glb": OUTPUT}))
`;
}

function patch(file, overrides = {}) {
  const result = spawnSync('node', ['scripts/patch_glb_materials.mjs', file, JSON.stringify(overrides)], { cwd: root, encoding: 'utf8' });
  if (result.status !== 0) throw new Error(result.stderr || result.stdout);
  console.log(result.stdout.trim());
}

const template = fs.readFileSync('scripts/bl_compressor_estudio.py', 'utf8').split('scene.render.engine = "CYCLES"')[0];
const exportTemplate = fs.readFileSync('scripts/bl_exportar_compressor_glb.py', 'utf8');
const solicitados = new Set(process.argv.slice(2));
const brands = [
  { id: 'atlas', manufacturer: 'ATLAS COPCO', model: 'ZT 75 VSD', dims: [2.88, 1.45, 2.184], body: '#8799A4', panel: '#9BA9B0', accent: '#17698A' },
  { id: 'kaeser', manufacturer: 'KAESER', model: 'CSG 75 A T', dims: [2.58, 1.53, 2.125], body: '#A3A59F', panel: '#B8BAB1', accent: '#B89A24' },
  { id: 'ingersoll', manufacturer: 'INGERSOLL RAND', model: 'NIRVANA SH75', dims: [2.248, 1.372, 1.914], body: '#8B9296', panel: '#A2AAAE', accent: '#C06D2D' },
  { id: 'gardner', manufacturer: 'GARDNER DENVER', model: 'ULTIMA U75', dims: [2.044, 1.394, 1.992], body: '#7E968A', panel: '#98A99E', accent: '#287054' },
  { id: 'denair', manufacturer: 'DENAIR', model: 'DWW-75', dims: [2.30, 1.60, 1.79], body: '#8799A4', panel: '#9BA9B0', accent: '#B22222' },
  { id: 'kaishan', manufacturer: 'KAISHAN', model: 'KROF-75', dims: [2.47, 1.50, 2.20], body: '#7C99A6', panel: '#9BA9B0', accent: '#1F4E79' },
  { id: 'hanbell', manufacturer: 'HANBELL', model: 'AY-75A-D', dims: [2.50, 1.60, 2.05], body: '#7A9E87', panel: '#A0B0A3', accent: '#287054' },
  { id: 'elgi', manufacturer: 'ELGI', model: 'OF 75', dims: [2.20, 1.25, 2.00], body: '#9BA4AB', panel: '#ADB5BA', accent: '#D06A1F' },
  { id: 'hitachi', manufacturer: 'HITACHI', model: 'DSP-75VAT5N2', dims: [2.25, 1.30, 1.80], body: '#8799A4', panel: '#9BA9B0', accent: '#1D5C9E' },
  { id: 'compair', manufacturer: 'COMPAIR', model: 'D110', dims: [2.597, 1.744, 2.001], body: '#7C8C98', panel: '#9BA9B0', accent: '#164E8C' },
  { id: 'boge', manufacturer: 'BOGE', model: 'SO 101-2 W', dims: [2.73, 1.314, 2.00], body: '#8A9EA6', panel: '#A2ADB2', accent: '#2E6E8E' },
  { id: 'schulz', manufacturer: 'SCHULZ', model: 'SRP 4050E FLEX', dims: [1.90, 1.14, 1.875], body: '#6E9BC5', panel: '#93AFC8', accent: '#F2B500' },
].filter(brand => solicitados.size === 0 || solicitados.has(brand.id));

const mcp = new BlenderMcp();
await mcp.initialize();
for (const brand of brands) {
  const blend = `${out}/${brand.id}.blend`;
  const glb = `${out}/${brand.id}.glb`;
  let scene = template
    .replace('L, W, H = 2.88, 1.45, 2.184', `L, W, H = ${brand.dims.join(', ')}`)
    .replace('text("Manufacturer", "ATLAS COPCO"', `text("Manufacturer", "${brand.manufacturer}"`)
    .replace('text("Model", "ZT 75 VSD"', `text("Model", "${brand.model}"`)
    .replaceAll('#8799A4', brand.body)
    .replaceAll('#9BA9B0', brand.panel)
    .replaceAll('#17698A', brand.accent);
  scene += `\nbpy.ops.wm.save_as_mainfile(filepath=${JSON.stringify(blend)})\nprint("MARCA_PRONTA", ${JSON.stringify(brand.id)})\n`;
  await mcp.execute(scene, `Construir compressor ${brand.manufacturer}`);
  let exporter = exportTemplate
    .replace(/PATH = "[^"]+"/, `PATH = ${JSON.stringify(out)}`)
    .replace('compressor_estudio.blend', `${brand.id}.blend`)
    .replace('("COMPRESSOR", "ACCESSORIES")', '("COMPRESSOR",)')
    .replaceAll('compressor_estudio.glb', `${brand.id}.glb`);
  await mcp.execute(exporter, `Exportar ${brand.id}.glb`);
  patch(glb, {
    'Powder coat — blue grey': [brand.body, 0.42, 0.34],
    'Powder coat — secondary': [brand.panel, 0.35, 0.38],
    'Atlas accent': [brand.accent, 0.35, 0.30],
  });
}

const accessories = [
  { id: 'vaso_pulmao', origin: [-3.05, 0.30, 0], filter: 'name.startswith("Receiver") or name.startswith("Gauge") or name.startswith("Inspection")' },
  { id: 'torre_psa', origin: [2.48, 0.28, 0], filter: 'name.startswith("PSA") and obj.location.x < 2.75' },
  { id: 'filtro', origin: [3.65, 0.20, 0], filter: 'name.startswith("Filter") and obj.location.x < 3.80' },
];
for (const accessory of accessories) {
  if (solicitados.size && !solicitados.has(accessory.id)) continue;
  const code = `
import bpy, json
from mathutils import Vector
OUTPUT = ${JSON.stringify(`${out}/${accessory.id}.glb`)}
bpy.ops.wm.open_mainfile(filepath=${JSON.stringify(`${out}/atlas.blend`)})
bpy.ops.object.select_all(action="DESELECT")
active = None
for obj in bpy.context.scene.objects:
    name = obj.name
    if obj.type in {"MESH", "CURVE", "FONT", "SURFACE"} and (${accessory.filter}):
        obj.select_set(True)
        obj.location -= Vector(${JSON.stringify(accessory.origin)})
        active = obj
if active is not None:
    bpy.context.view_layer.objects.active = active
window = bpy.context.window_manager.windows[0]
with bpy.context.temp_override(window=window, active_object=active):
    bpy.ops.export_scene.gltf(filepath=OUTPUT, export_format="GLB", use_selection=True, export_apply=True, export_texcoords=True, export_normals=True, export_materials="EXPORT", export_yup=True)
print(json.dumps({"glb": OUTPUT}))
`;
  await mcp.execute(code, `Exportar ${accessory.id}.glb`);
  patch(`${out}/${accessory.id}.glb`);
}

function dryerScene(type) {
  return `
import bpy, math, json
from mathutils import Vector
OUTPUT = ${JSON.stringify(`${out}/${type}.glb`)}
bpy.ops.object.select_all(action="SELECT")
bpy.ops.object.delete(use_global=False)
for collection in list(bpy.data.collections):
    bpy.data.collections.remove(collection)
def rgba(h):
    values=[int(h[i:i+2],16)/255 for i in (1,3,5)]
    return tuple(v/12.92 if v<=0.04045 else ((v+0.055)/1.055)**2.4 for v in values)+(1.0,)
def mat(name, color, metallic, roughness):
    m=bpy.data.materials.new(name)
    m.use_nodes=True
    m.node_tree.nodes.clear()
    bsdf=m.node_tree.nodes.new("ShaderNodeBsdfPrincipled")
    output=m.node_tree.nodes.new("ShaderNodeOutputMaterial")
    output.is_active_output=True
    m.node_tree.links.new(bsdf.outputs["BSDF"],output.inputs["Surface"])
    bsdf.inputs["Base Color"].default_value=rgba(color)
    bsdf.inputs["Metallic"].default_value=metallic
    bsdf.inputs["Roughness"].default_value=roughness
    return m
body=mat("Powder coat — secondary","#9BA9B0",0.35,0.38)
dark=mat("Dark graphite","#20292F",0.55,0.32)
chrome=mat("Machined fasteners","#D1D8DB",0.96,0.19)
screen=mat("Display backlight","#5FC4D8",0.05,0.25)
def box(name,dims,loc,material,bevel=0.008):
    bpy.ops.mesh.primitive_cube_add(size=1,location=loc)
    o=bpy.context.object
    o.name=name
    o.scale=dims
    o.data.materials.append(material)
    bpy.ops.object.transform_apply(location=False,rotation=False,scale=True)
    mod=o.modifiers.new("Radii","BEVEL")
    mod.width=bevel
    mod.segments=3
    return o
def cyl(name,radius,depth,loc,material,rotation=(0,0,0)):
    bpy.ops.mesh.primitive_cylinder_add(vertices=48,radius=radius,depth=depth,location=loc,rotation=rotation)
    o=bpy.context.object
    o.name=name
    o.data.materials.append(material)
    return o
box("Skid",(1.30,0.90,0.12),(0,0,0.06),dark)
box("Dryer body",(1.22,0.82,1.40),(0,0,0.80),body,0.025)
box("Controller frame",(0.25,0.035,0.18),(0.27,-0.423,1.04),dark)
box("Controller display",(0.19,0.012,0.10),(0.27,-0.445,1.06),screen,0.003)
for i in range(12):
    box("Dryer louvre",(0.022,0.66,0.018),(0.615,0,0.45+i*0.055),body,0.002)
if ${JSON.stringify(type)} == "secadora_refrigeracao":
    cyl("Condenser well",0.27,0.025,(-0.22,0,1.52),dark)
    for i in range(6):
        a=i*math.pi/3
        box("Condenser blade",(0.20,0.05,0.008),(-0.22+0.10*math.cos(a),0.10*math.sin(a),1.535),dark,0.004)
else:
    cyl("Drum service cover",0.31,0.045,(-0.18,-0.438,0.79),chrome,(math.pi/2,0,0))
    for i in range(8):
        a=i*math.pi/4
        cyl("Cover bolt",0.009,0.010,(-0.18+0.255*math.cos(a),-0.466,0.79+0.255*math.sin(a)),chrome,(math.pi/2,0,0))
${exportCurrent()}
`;
}

for (const type of ['secadora_refrigeracao', 'secadora_tambor']) {
  if (solicitados.size && !solicitados.has(type)) continue;
  await mcp.execute(dryerScene(type), `Construir ${type}.glb`);
  patch(`${out}/${type}.glb`);
}
mcp.close();
console.log(`Biblioteca pronta: ${brands.length + accessories.length + 2} arquivos GLB em ${out}`);
