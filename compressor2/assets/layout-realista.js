const realistaArquivos = {
  Atlas: '/renders/modelos/atlas.glb',
  Kaeser: '/renders/modelos/kaeser.glb',
  Ingersoll: '/renders/modelos/ingersoll.glb',
  Gardner: '/renders/modelos/gardner.glb',
  Denair: '/renders/modelos/denair.glb',
  Kaishan: '/renders/modelos/kaishan.glb',
  Hanbell: '/renders/modelos/hanbell.glb',
  ELGi: '/renders/modelos/elgi.glb',
  Hitachi: '/renders/modelos/hitachi.glb',
  CompAir: '/renders/modelos/compair.glb',
  Boge: '/renders/modelos/boge.glb',
  Schulz: '/renders/modelos/schulz.glb',
  vaso_pulmao: '/renders/modelos/vaso_pulmao.glb',
  torre_psa: '/renders/modelos/torre_psa.glb',
  filtro: '/renders/modelos/filtro.glb',
  secadora_tambor: '/renders/modelos/secadora_tambor.glb',
  secadora_refrigeracao: '/renders/modelos/secadora_refrigeracao.glb',
};

const realistaDimensoes = {
  Atlas: [2.88, 1.45, 2.184],
  Kaeser: [2.58, 1.53, 2.125],
  Ingersoll: [2.248, 1.372, 1.914],
  Gardner: [2.044, 1.394, 1.992],
  Denair: [2.30, 1.60, 1.79],
  Kaishan: [2.47, 1.50, 2.20],
  Hanbell: [2.50, 1.60, 2.05],
  ELGi: [2.20, 1.25, 2.00],
  Hitachi: [2.25, 1.30, 1.80],
  CompAir: [2.597, 1.744, 2.001],
  Boge: [2.73, 1.314, 2.00],
  Schulz: [1.90, 1.14, 1.875],
  vaso_pulmao: [1.20, 1.20, 2.40],
  torre_psa: [0.30, 0.30, 2.80],
  filtro: [0.21, 0.128, 0.961],
  secadora_tambor: [1.30, 0.90, 1.55],
  secadora_refrigeracao: [1.30, 0.90, 1.55],
};

let realistaCache = new Map();
let realistaUrl = null;
let realistaAtivo = false;
let realistaTimer = null;
let realistaGeracao = 0;

function lerGlb(buffer) {
  const view = new DataView(buffer);
  if (view.getUint32(0, true) !== 0x46546c67 || view.getUint32(4, true) !== 2) {
    throw new Error('GLB inválido ou incompatível.');
  }
  let documento = null;
  let binario = null;
  let offset = 12;
  while (offset < buffer.byteLength) {
    const tamanho = view.getUint32(offset, true);
    const tipo = view.getUint32(offset + 4, true);
    const conteudo = new Uint8Array(buffer, offset + 8, tamanho);
    if (tipo === 0x4e4f534a) documento = JSON.parse(new TextDecoder().decode(conteudo));
    if (tipo === 0x004e4942) binario = new Uint8Array(conteudo);
    offset += 8 + tamanho;
  }
  if (!documento || !binario) throw new Error('GLB sem JSON ou buffer binário.');
  return { documento, binario };
}

function clonar(valor) {
  return valor === undefined ? undefined : JSON.parse(JSON.stringify(valor));
}

function mapTexturas(valor, deslocamento) {
  if (Array.isArray(valor)) return valor.map(item => mapTexturas(item, deslocamento));
  if (valor && typeof valor === 'object') {
    const resultado = {};
    for (const [chave, item] of Object.entries(valor)) {
      resultado[chave] = chave === 'index' && Number.isInteger(item) ? item + deslocamento : mapTexturas(item, deslocamento);
    }
    return resultado;
  }
  return valor;
}

function montarGlbRealista(entradas) {
  const out = {
    asset: { version: '2.0', generator: 'Layout paramétrico do Compressor2' },
    scene: 0,
    scenes: [{ name: 'Frota industrial', nodes: [] }],
    nodes: [],
    meshes: [],
    materials: [],
    accessors: [],
    bufferViews: [],
    buffers: [],
    textures: [],
    images: [],
    samplers: [],
    cameras: [],
    skins: [],
    animations: [],
    extensionsUsed: [],
    extensionsRequired: [],
  };
  const binarios = [];
  let deslocamentoBinario = 0;

  for (const entrada of entradas) {
    const original = entrada.glb.documento;
    const doc = clonar(original);
    const offset = {};
    for (const chave of ['nodes', 'meshes', 'materials', 'accessors', 'bufferViews', 'textures', 'images', 'samplers', 'cameras', 'skins', 'animations']) {
      offset[chave] = out[chave].length;
    }

    const accessors = (doc.accessors || []).map(accessor => {
      const item = clonar(accessor);
      if (item.bufferView !== undefined) item.bufferView += offset.bufferViews;
      if (item.sparse) {
        item.sparse.indices.bufferView += offset.bufferViews;
        item.sparse.values.bufferView += offset.bufferViews;
      }
      return item;
    });
    const bufferViews = (doc.bufferViews || []).map(view => ({
      ...view,
      buffer: 0,
      byteOffset: (view.byteOffset || 0) + deslocamentoBinario,
    }));
    const materials = (doc.materials || []).map(material => mapTexturas(material, offset.textures));
    const textures = (doc.textures || []).map(texture => ({
      ...texture,
      source: texture.source === undefined ? undefined : texture.source + offset.images,
      sampler: texture.sampler === undefined ? undefined : texture.sampler + offset.samplers,
    }));
    const images = (doc.images || []).map(image => ({
      ...image,
      bufferView: image.bufferView === undefined ? undefined : image.bufferView + offset.bufferViews,
    }));
    const meshes = (doc.meshes || []).map(mesh => ({
      ...mesh,
      primitives: mesh.primitives.map(primitive => ({
        ...primitive,
        attributes: Object.fromEntries(Object.entries(primitive.attributes).map(([nome, accessor]) => [nome, accessor + offset.accessors])),
        indices: primitive.indices === undefined ? undefined : primitive.indices + offset.accessors,
        material: primitive.material === undefined ? undefined : primitive.material + offset.materials,
        targets: primitive.targets?.map(target => Object.fromEntries(Object.entries(target).map(([nome, accessor]) => [nome, accessor + offset.accessors]))),
      })),
    }));
    const nodes = (doc.nodes || []).map(node => {
      const item = { ...node };
      if (item.children) item.children = item.children.map(child => child + offset.nodes);
      if (item.mesh !== undefined) item.mesh += offset.meshes;
      if (item.skin !== undefined) item.skin += offset.skins;
      if (item.camera !== undefined) item.camera += offset.cameras;
      if (item.extensions?.KHR_lights_punctual) item.extensions.KHR_lights_punctual.light += offset.lights;
      return item;
    });
    const skins = (doc.skins || []).map(skin => ({
      ...skin,
      joints: skin.joints.map(node => node + offset.nodes),
      inverseBindMatrices: skin.inverseBindMatrices === undefined ? undefined : skin.inverseBindMatrices + offset.accessors,
      skeleton: skin.skeleton === undefined ? undefined : skin.skeleton + offset.nodes,
    }));
    const animations = (doc.animations || []).map(animation => ({
      ...animation,
      samplers: animation.samplers.map(sampler => ({
        ...sampler,
        input: sampler.input + offset.accessors,
        output: sampler.output + offset.accessors,
      })),
      channels: animation.channels.map(channel => ({
        ...channel,
        target: { ...channel.target, node: channel.target.node === undefined ? undefined : channel.target.node + offset.nodes },
      })),
    }));

    out.accessors.push(...accessors);
    out.bufferViews.push(...bufferViews);
    out.materials.push(...materials);
    out.textures.push(...textures);
    out.images.push(...images);
    out.meshes.push(...meshes);
    out.nodes.push(...nodes);
    out.skins.push(...skins);
    out.animations.push(...animations);
    out.samplers.push(...(doc.samplers || []));
    out.cameras.push(...(doc.cameras || []));
    const bytes = new Uint8Array(Math.ceil(entrada.glb.binario.length / 4) * 4);
    bytes.set(entrada.glb.binario);
    binarios.push(bytes);
    deslocamentoBinario += bytes.length;

    const roots = doc.scenes?.[doc.scene || 0]?.nodes || [];
    const wrapper = {
      name: entrada.nome,
      children: roots.map(node => node + offset.nodes),
      translation: entrada.posicao,
      rotation: entrada.rotacao,
      scale: entrada.escala,
    };
    const indice = out.nodes.length;
    out.nodes.push(wrapper);
    out.scenes[0].nodes.push(indice);
    out.extensionsUsed = [...new Set([...out.extensionsUsed, ...(doc.extensionsUsed || [])])];
    out.extensionsRequired = [...new Set([...out.extensionsRequired, ...(doc.extensionsRequired || [])])];
  }

  out.buffers = [{ byteLength: deslocamentoBinario }];

  if (!out.textures.length) delete out.textures;
  if (!out.images.length) delete out.images;
  if (!out.samplers.length) delete out.samplers;
  if (!out.cameras.length) delete out.cameras;
  if (!out.skins.length) delete out.skins;
  if (!out.animations.length) delete out.animations;
  if (!out.extensionsUsed.length) delete out.extensionsUsed;
  if (!out.extensionsRequired.length) delete out.extensionsRequired;

  let json = new TextEncoder().encode(JSON.stringify(out));
  const jsonPadding = new Uint8Array(json.length + ((4 - json.length % 4) % 4));
  jsonPadding.fill(0x20);
  jsonPadding.set(json);
  json = jsonPadding;
  const jsonHeader = new Uint8Array(8);
  const jsonView = new DataView(jsonHeader.buffer);
  jsonView.setUint32(0, json.length, true);
  jsonView.setUint32(4, 0x4e4f534a, true);
  const binario = new Uint8Array(deslocamentoBinario);
  const binarioHeader = new Uint8Array(8);
  const binarioView = new DataView(binarioHeader.buffer);
  binarioView.setUint32(0, deslocamentoBinario, true);
  binarioView.setUint32(4, 0x004e4942, true);
  let binarioOffset = 0;
  for (const parte of binarios) {
    binario.set(parte, binarioOffset);
    binarioOffset += parte.length;
  }
  const tamanho = 12 + jsonHeader.length + json.length + binarioHeader.length + binario.length;
  const resultado = new Uint8Array(tamanho);
  const header = new DataView(resultado.buffer);
  header.setUint32(0, 0x46546c67, true);
  header.setUint32(4, 2, true);
  header.setUint32(8, tamanho, true);
  let destino = 12;
  for (const parte of [jsonHeader, new Uint8Array(json.buffer, json.byteOffset, json.byteLength), binarioHeader, binario]) {
    resultado.set(parte, destino);
    destino += parte.length;
  }
  return resultado;
}

function realistaItem(arquivo, dimensoes, base, posicao, rotacao = 0) {
  const angulo = rotacao * Math.PI / 180;
  return {
    arquivo,
    nome: arquivo.split('/').pop().replace('.glb', ''),
    posicao,
    rotacao: [0, -Math.sin(angulo / 2), 0, Math.cos(angulo / 2)],
    escala: [dimensoes[0] / base[0], dimensoes[2] / base[2], dimensoes[1] / base[1]],
  };
}

function equipamentosRealistas() {
  const itens = [];
  layoutUnidades.forEach(unidade => {
    const fabricante = Object.keys(realistaDimensoes).find(nome => unidade.modelo.fabricante.includes(nome));
    if (!fabricante || !realistaArquivos[fabricante]) return;
    const dim = dimensoesUnidade(unidade);
    itens.push(realistaItem(
      realistaArquivos[fabricante],
      [unidade.comprimento, unidade.largura, unidade.altura],
      realistaDimensoes[fabricante],
      [unidade.x + dim.comprimento / 2, 0, -(unidade.y + dim.largura / 2)],
      unidade.rotacao,
    ));
  });
  layoutVasos.forEach(vaso => {
    const dim = dimensoesVasoLayout(vaso);
    const tipo = vaso.tipo.startsWith('filtro_') ? 'filtro' : vaso.tipo;
    const arquivo = realistaArquivos[tipo];
    if (!arquivo) return;
    const dimensoes = [dim.comprimento, dim.largura, vaso.altura_m];
    itens.push(realistaItem(
      arquivo,
      dimensoes,
      realistaDimensoes[tipo],
      [vaso.x + dim.comprimento / 2, 0, -(vaso.y + dim.largura / 2)],
    ));
  });
  return itens;
}

async function gerarVisualizacaoRealista() {
  const viewer = document.getElementById('layout-modelo-realista');
  const status = document.getElementById('layout-realista-status');
  const geracao = ++realistaGeracao;
  try {
    const itens = equipamentosRealistas();
    if (!itens.length) {
      status.textContent = 'Adicione compressores ou acessórios para montar a cena realista.';
      return;
    }
    status.textContent = `Montando ${itens.length} equipamentos...`;
    const arquivos = [...new Set(itens.map(item => item.arquivo))];
    const respostas = await Promise.all(arquivos.map(async arquivo => {
      if (!realistaCache.has(arquivo)) {
        const response = await fetch(arquivo);
        if (!response.ok) throw new Error(`Falha ao carregar ${arquivo}: HTTP ${response.status}`);
        realistaCache.set(arquivo, await response.arrayBuffer());
      }
      return [arquivo, realistaCache.get(arquivo)];
    }));
    const cache = new Map(respostas);
    const entradas = itens.map(item => ({ ...item, glb: lerGlb(cache.get(item.arquivo)) }));
    const bytes = montarGlbRealista(entradas);
    if (geracao !== realistaGeracao) return;
    if (realistaUrl) URL.revokeObjectURL(realistaUrl);
    realistaUrl = URL.createObjectURL(new Blob([bytes], { type: 'model/gltf-binary' }));
    const aoCarregar = () => {
      viewer.removeEventListener('error', aoFalhar);
      if (geracao === realistaGeracao) status.textContent = `${itens.length} ${itens.length === 1 ? 'equipamento' : 'equipamentos'} · cena realista da composição atual.`;
    };
    const aoFalhar = event => {
      viewer.removeEventListener('load', aoCarregar);
      if (geracao === realistaGeracao) status.textContent = `Falha ao renderizar a cena realista: ${event.detail?.type || 'formato ou WebGL indisponível'}.`;
    };
    viewer.addEventListener('load', aoCarregar, { once: true });
    viewer.addEventListener('error', aoFalhar, { once: true });
    viewer.src = realistaUrl;
    const download = document.getElementById('layout-download-glb');
    if (download) download.href = realistaUrl;
    status.textContent = `${itens.length} equipamentos · carregando a cena...`;
  } catch (error) {
    status.textContent = `Falha na cena realista: ${error.message}`;
  }
}

function setModoVisualizacao3d(modo) {
  realistaAtivo = modo === 'realista';
  document.getElementById('layout-3d').classList.toggle('hidden', realistaAtivo);
  document.getElementById('layout-modelo-realista').classList.toggle('hidden', !realistaAtivo);
  document.getElementById('btn-3d-esquematico').classList.toggle('bg-cyan-700', !realistaAtivo);
  document.getElementById('btn-3d-esquematico').classList.toggle('bg-slate-700', realistaAtivo);
  document.getElementById('btn-3d-realista').classList.toggle('bg-cyan-700', realistaAtivo);
  document.getElementById('btn-3d-realista').classList.toggle('bg-slate-700', !realistaAtivo);
  document.getElementById('layout-realista-controles').classList.toggle('hidden', !realistaAtivo);
  if (realistaAtivo) gerarVisualizacaoRealista();
}

function atualizarVisualizacaoRealista() {
  if (!realistaAtivo) return;
  clearTimeout(realistaTimer);
  realistaTimer = setTimeout(gerarVisualizacaoRealista, 250);
}
