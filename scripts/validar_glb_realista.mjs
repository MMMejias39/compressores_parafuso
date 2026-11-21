import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';

const root = process.cwd();
const modelos = path.join(root, 'figuras_blender/compressores/modelos');
const contexto = vm.createContext({ console, TextDecoder, TextEncoder });
const fonte = fs.readFileSync(path.join(root, 'compressor2/assets/layout-realista.js'), 'utf8');
vm.runInContext(`${fonte}\nglobalThis.glbRealista = { lerGlb, montarGlbRealista };`, contexto);
const { lerGlb, montarGlbRealista } = contexto.glbRealista;

const componentes = {
  5120: 1,
  5121: 1,
  5122: 2,
  5123: 2,
  5125: 4,
  5126: 4,
};
const elementos = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4, MAT2: 4, MAT3: 9, MAT4: 16 };

function validar(glb, nome) {
  const { documento: doc, binario } = glb;
  const erros = [];
  const erro = mensagem => erros.push(`${nome}: ${mensagem}`);
  const inteiro = valor => Number.isInteger(valor) && valor >= 0;

  for (const [indice, buffer] of (doc.buffers || []).entries()) {
    if (buffer.uri) erro(`buffers[${indice}] usa URI externo, não suportado pela montagem local`);
    if (!inteiro(buffer.byteLength)) erro(`buffers[${indice}].byteLength inválido`);
    if (indice > 0 && !buffer.uri) erro(`buffers[${indice}] não tem URI; o chunk BIN do GLB pertence somente ao buffer 0`);
    if (indice === 0 && buffer.byteLength > binario.length) {
      erro(`buffer 0 declara ${buffer.byteLength} bytes, mas o chunk BIN contém ${binario.length}`);
    }
  }

  for (const [indice, view] of (doc.bufferViews || []).entries()) {
    if (!inteiro(view.buffer) || !doc.buffers?.[view.buffer]) {
      erro(`bufferViews[${indice}].buffer aponta para ${view.buffer}`);
      continue;
    }
    const disponivel = view.buffer === 0 ? binario.length : 0;
    const inicio = view.byteOffset || 0;
    if (!inteiro(inicio) || !inteiro(view.byteLength) || inicio + view.byteLength > disponivel) {
      erro(`bufferViews[${indice}] ocupa [${inicio}, ${inicio + view.byteLength}) fora de ${disponivel} bytes disponíveis no buffer ${view.buffer}`);
    }
  }

  for (const [indice, accessor] of (doc.accessors || []).entries()) {
    if (accessor.bufferView === undefined) {
      if (!accessor.sparse) erro(`accessors[${indice}] não tem bufferView nem dados sparse`);
      continue;
    }
    const view = doc.bufferViews?.[accessor.bufferView];
    if (!view) {
      erro(`accessors[${indice}].bufferView aponta para ${accessor.bufferView}`);
      continue;
    }
    const tamanhoComponente = componentes[accessor.componentType];
    const quantidadeComponentes = elementos[accessor.type];
    if (!tamanhoComponente || !quantidadeComponentes || !inteiro(accessor.count) || accessor.count < 1) {
      erro(`accessors[${indice}] tem componentType/type/count inválidos`);
      continue;
    }
    const tamanhoElemento = tamanhoComponente * quantidadeComponentes;
    const passo = view.byteStride || tamanhoElemento;
    const inicio = accessor.byteOffset || 0;
    const necessario = (accessor.count - 1) * passo + tamanhoElemento;
    if (passo < tamanhoElemento || inicio + necessario > view.byteLength) {
      erro(`accessors[${indice}] (${accessor.type}, count=${accessor.count}) precisa de ${necessario} bytes a partir de ${inicio}, mas bufferViews[${accessor.bufferView}] tem ${view.byteLength}`);
    }
    if (inicio % tamanhoComponente !== 0 || passo % tamanhoComponente !== 0) {
      erro(`accessors[${indice}] tem offset/stride desalinhados para componentType ${accessor.componentType}`);
    }
  }

  for (const [indiceMesh, mesh] of (doc.meshes || []).entries()) {
    for (const [indicePrimitivo, primitive] of mesh.primitives.entries()) {
      for (const [atributo, accessor] of Object.entries(primitive.attributes)) {
        if (!doc.accessors?.[accessor]) erro(`meshes[${indiceMesh}].primitives[${indicePrimitivo}].attributes.${atributo} aponta para accessor ${accessor}`);
      }
      if (primitive.indices !== undefined && !doc.accessors?.[primitive.indices]) erro(`meshes[${indiceMesh}].primitives[${indicePrimitivo}].indices aponta para accessor ${primitive.indices}`);
      if (primitive.material !== undefined && !doc.materials?.[primitive.material]) erro(`meshes[${indiceMesh}].primitives[${indicePrimitivo}].material aponta para material ${primitive.material}`);
    }
  }
  for (const [indice, node] of (doc.nodes || []).entries()) {
    if (node.mesh !== undefined && !doc.meshes?.[node.mesh]) erro(`nodes[${indice}].mesh aponta para ${node.mesh}`);
    for (const filho of node.children || []) {
      if (!doc.nodes?.[filho]) erro(`nodes[${indice}].children aponta para ${filho}`);
    }
  }
  for (const [indice, scene] of (doc.scenes || []).entries()) {
    for (const node of scene.nodes || []) {
      if (!doc.nodes?.[node]) erro(`scenes[${indice}].nodes aponta para ${node}`);
    }
  }
  for (const [indice, texture] of (doc.textures || []).entries()) {
    if (texture.source !== undefined && !doc.images?.[texture.source]) erro(`textures[${indice}].source aponta para ${texture.source}`);
    if (texture.sampler !== undefined && !doc.samplers?.[texture.sampler]) erro(`textures[${indice}].sampler aponta para ${texture.sampler}`);
  }
  for (const [indice, material] of (doc.materials || []).entries()) {
    const visitar = valor => {
      if (Array.isArray(valor)) return valor.forEach(visitar);
      if (!valor || typeof valor !== 'object') return;
      for (const [chave, item] of Object.entries(valor)) {
        if (chave === 'index' && !doc.textures?.[item]) erro(`materials[${indice}] aponta para texture ${item}`);
        else visitar(item);
      }
    };
    visitar(material);
  }
  return erros;
}

const solicitados = process.argv.slice(2).filter(arg => arg !== '--salvar');
const ids = solicitados.length ? solicitados : fs.readdirSync(modelos).filter(arquivo => arquivo.endsWith('.glb')).map(arquivo => path.basename(arquivo, '.glb'));
const entradas = [];
let falhas = 0;
for (const id of ids) {
  const arquivo = path.join(modelos, `${id}.glb`);
  const bytes = fs.readFileSync(arquivo);
  const glb = lerGlb(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength));
  const erros = validar(glb, id);
  if (erros.length) {
    falhas += erros.length;
    console.error(erros.slice(0, 10).join('\n'));
  }
  entradas.push({ nome: id, posicao: [entradas.length * 3, 0, 0], rotacao: [0, 0, 0, 1], escala: [1, 1, 1], glb });
}

const bytes = montarGlbRealista(entradas);
const combinado = lerGlb(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength));
const errosCombinado = validar(combinado, 'cena combinada');
falhas += errosCombinado.length;
console.log(`${ids.length} GLBs de origem · ${combinado.documento.nodes.length} nodes · ${combinado.documento.accessors.length} accessors · ${bytes.length} bytes`);
if (errosCombinado.length) console.error(errosCombinado.slice(0, 20).join('\n'));
if (process.argv.includes('--salvar')) {
  const destino = path.join(root, 'compressor2/target/layout-realista-validacao.glb');
  fs.mkdirSync(path.dirname(destino), { recursive: true });
  fs.writeFileSync(destino, bytes);
  console.log(`Cena salva em ${path.relative(root, destino)}`);
}
if (falhas) {
  console.error(`FALHA: ${falhas} referências ou intervalos inválidos (${errosCombinado.length} na cena combinada).`);
  process.exit(1);
}
console.log('OK: buffers, accessors, meshes, nodes, materiais e texturas válidos.');
