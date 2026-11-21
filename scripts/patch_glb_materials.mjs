import fs from 'node:fs';

const path = process.argv[2];
if (!path) throw new Error('Uso: node scripts/patch_glb_materials.mjs <arquivo.glb>');

const overrides = process.argv[3] ? JSON.parse(process.argv[3]) : {};
const definitions = {
  'Powder coat — blue grey': ['#8799A4', 0.42, 0.34],
  'Powder coat — secondary': ['#9BA9B0', 0.35, 0.38],
  'Atlas accent': ['#17698A', 0.35, 0.30],
  'Dark graphite': ['#20292F', 0.55, 0.32],
  'Vent interior': ['#10171B', 0.15, 0.50],
  'Brushed stainless': ['#AEBBC1', 0.88, 0.27],
  'Machined fasteners': ['#D1D8DB', 0.96, 0.19],
  'Rubber': ['#15191B', 0.0, 0.72],
  'Display glass': ['#18333D', 0.25, 0.17],
  'Display backlight': ['#5FC4D8', 0.05, 0.25],
  'Lettering': ['#E6ECEE', 0.15, 0.42],
  'Safety yellow': ['#DAB62B', 0.08, 0.43],
  'Status green': ['#42D38B', 0.05, 0.25],
  'Gauge dial': ['#E5E7E2', 0.0, 0.55],
  'Studio concrete': ['#4A5054', 0.05, 0.76],
};
Object.assign(definitions, overrides);

function rgba(hex) {
  const values = [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16) / 255);
  return values.map(v => v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4).concat(1.0);
}

const input = fs.readFileSync(path);
const jsonLength = input.readUInt32LE(12);
const document = JSON.parse(input.subarray(20, 20 + jsonLength).toString('utf8'));
const remainder = input.subarray(20 + jsonLength);
for (const material of document.materials) {
  const definition = definitions[material.name];
  if (!definition) continue;
  const [hex, metallic, roughness] = definition;
  material.pbrMetallicRoughness = {
    ...material.pbrMetallicRoughness,
    baseColorFactor: rgba(hex),
    metallicFactor: metallic,
    roughnessFactor: roughness,
  };
  if (material.name === 'Display backlight' || material.name === 'Status green') {
    material.emissiveFactor = rgba(hex).slice(0, 3);
    material.extensions = {
      ...material.extensions,
      KHR_materials_emissive_strength: { emissiveStrength: material.name === 'Status green' ? 1.2 : 0.7 },
    };
  }
}
let json = Buffer.from(JSON.stringify(document), 'utf8');
const padding = (4 - json.length % 4) % 4;
json = Buffer.concat([json, Buffer.alloc(padding, 0x20)]);
const header = Buffer.alloc(8);
header.writeUInt32LE(json.length, 0);
header.writeUInt32LE(0x4e4f534a, 4);
const output = Buffer.concat([input.subarray(0, 12), header, json, remainder]);
output.writeUInt32LE(output.length, 8);
fs.writeFileSync(path, output);
console.log(JSON.stringify({ glb: path, materials: document.materials.length }));
