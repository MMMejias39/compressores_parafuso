import fs from 'node:fs';
import path from 'node:path';

const root = process.cwd();
const saida = path.join(root, 'compressor2/target/validacao-realista');
fs.mkdirSync(saida, { recursive: true });
const alvo = (await (await fetch('http://127.0.0.1:9224/json')).json()).find(item => item.type === 'page');
if (!alvo) throw new Error('Nenhuma página disponível no Chrome de validação.');

class Cdp {
  constructor(url) {
    this.ws = new WebSocket(url);
    this.proximo = 1;
    this.pendentes = new Map();
    this.excecoes = [];
    this.httpErros = [];
    this.consoleErros = [];
    this.ws.addEventListener('message', event => {
      const mensagem = JSON.parse(event.data);
      if (mensagem.id) {
        const pendente = this.pendentes.get(mensagem.id);
        if (!pendente) return;
        this.pendentes.delete(mensagem.id);
        clearTimeout(pendente.timer);
        if (mensagem.error) pendente.reject(new Error(JSON.stringify(mensagem.error)));
        else pendente.resolve(mensagem.result);
        return;
      }
      if (mensagem.method === 'Runtime.exceptionThrown') {
        this.excecoes.push(mensagem.params.exceptionDetails.exception?.description || mensagem.params.exceptionDetails.text);
      }
      if (mensagem.method === 'Runtime.consoleAPICalled' && mensagem.params.type === 'error') {
        this.consoleErros.push(mensagem.params.args.map(arg => arg.value || arg.description || '').join(' '));
      }
      if (mensagem.method === 'Network.responseReceived' && mensagem.params.response.status >= 400) {
        this.httpErros.push(`${mensagem.params.response.status} ${mensagem.params.response.url}`);
      }
    });
  }
  async abrir() {
    await new Promise((resolve, reject) => {
      this.ws.addEventListener('open', resolve, { once: true });
      this.ws.addEventListener('error', reject, { once: true });
    });
    await Promise.all([
      this.chamar('Page.enable'),
      this.chamar('Runtime.enable'),
      this.chamar('Network.enable'),
      this.chamar('Emulation.setDeviceMetricsOverride', { width: 1600, height: 1200, deviceScaleFactor: 1, mobile: false }),
    ]);
  }
  chamar(method, params = {}) {
    return new Promise((resolve, reject) => {
      const id = this.proximo++;
      const timer = setTimeout(() => {
        this.pendentes.delete(id);
        reject(new Error(`Timeout em ${method}`));
      }, 120000);
      this.pendentes.set(id, { resolve, reject, timer });
      this.ws.send(JSON.stringify({ id, method, params }));
    });
  }
  async avaliar(expression) {
    const resultado = await this.chamar('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
    if (resultado.exceptionDetails) throw new Error(resultado.exceptionDetails.exception?.description || resultado.exceptionDetails.text);
    return resultado.result.value;
  }
  async esperar(expression, descricao, timeout = 90000) {
    const inicio = Date.now();
    while (Date.now() - inicio < timeout) {
      if (await this.avaliar(expression)) return;
      await new Promise(resolve => setTimeout(resolve, 250));
    }
    const status = await this.avaliar(`document.getElementById('layout-realista-status')?.textContent || ''`).catch(() => '');
    throw new Error(`Timeout aguardando ${descricao}. Status: ${status}`);
  }
  async capturar(nome) {
    await this.avaliar(`document.getElementById('layout-modelo-realista').scrollIntoView({block:'center'})`);
    await new Promise(resolve => setTimeout(resolve, 500));
    const retangulo = await this.avaliar(`(() => { const r = document.getElementById('layout-modelo-realista').getBoundingClientRect(); return {x:r.x,y:r.y,width:r.width,height:r.height}; })()`);
    const imagem = await this.chamar('Page.captureScreenshot', {
      format: 'png',
      captureBeyondViewport: true,
      clip: { ...retangulo, scale: 1 },
    });
    fs.writeFileSync(path.join(saida, `${nome}.png`), Buffer.from(imagem.data, 'base64'));
  }
  fechar() { this.ws.close(); }
}

const cdp = new Cdp(alvo.webSocketDebuggerUrl);
const marcas = ['Atlas', 'Kaeser', 'Ingersoll', 'Gardner', 'Denair', 'Kaishan', 'Hanbell', 'ELGi', 'Hitachi', 'CompAir', 'Boge', 'Schulz'];
const resultados = { individuais: [], acessorios: [] };
try {
  await cdp.abrir();
  await cdp.chamar('Page.navigate', { url: 'http://127.0.0.1:8080/' });
  await cdp.esperar(`document.readyState === 'complete' && typeof setTab === 'function' && typeof montarGlbRealista === 'function' && !!customElements.get('model-viewer')`, 'aplicativo e model-viewer');
  await cdp.avaliar(`setTab('layout')`);
  await cdp.esperar(`typeof catalogoModelosComerciais !== 'undefined' && catalogoModelosComerciais.length >= 22`, 'catálogo internacional');

  for (const marca of marcas) {
    const modelo = await cdp.avaliar(`(() => {
      const modelo = catalogoModelosComerciais.find(item => item.fabricante.includes(${JSON.stringify(marca)}));
      if (!modelo) throw new Error('Modelo não encontrado: ${marca}');
      layoutUnidades = [{ indice: 0, modelo, setpoint: modelo.pressao_nominal_bar, x: 0, y: 0, rotacao: 0,
        comprimento: modelo.dimensoes_m.comprimento, largura: modelo.dimensoes_m.largura, altura: modelo.dimensoes_m.altura }];
      layoutVasos = [];
      setModoVisualizacao3d('realista');
      desenharLayout();
      return { fabricante: modelo.fabricante, modelo: modelo.modelo, arquivo: equipamentosRealistas()[0]?.arquivo };
    })()`);
    await cdp.esperar(`document.getElementById('layout-realista-status').textContent === '1 equipamento · cena realista da composição atual.' && document.getElementById('layout-modelo-realista').loaded`, marca);
    const glb = await cdp.avaliar(`(async () => {
      const viewer = document.getElementById('layout-modelo-realista');
      const bytes = await (await fetch(viewer.src)).arrayBuffer();
      return { bytes: bytes.byteLength, assinatura: new DataView(bytes).getUint32(0, true), visivel: !viewer.classList.contains('hidden') };
    })()`);
    if (glb.assinatura !== 0x46546c67 || !glb.visivel || glb.bytes < 1000) throw new Error(`GLB não utilizável para ${marca}`);
    resultados.individuais.push({ ...modelo, ...glb });
    if (marca === 'Atlas') await cdp.capturar('atlas');
    console.log(`OK ${modelo.fabricante} ${modelo.modelo}: ${glb.bytes} bytes`);
  }

  const cena = await cdp.avaliar(`(() => {
    document.getElementById('secadoras-tecnologia').value = 'psa';
    atualizarConfiguracaoUtilidades();
    document.getElementById('editor-unidades').replaceChildren();
    const marcas = ${JSON.stringify(marcas)};
    for (const marca of marcas) {
      const modelo = catalogoModelosComerciais.find(item => item.fabricante.includes(marca));
      adicionarUnidadeEditor(modelo.id, 1, modelo.pressao_nominal_bar);
    }
    reconstruirLayout();
    setModoVisualizacao3d('realista');
    const itens = equipamentosRealistas();
    return { compressores: layoutUnidades.length, acessorios: layoutVasos.length, total: itens.length, nomes: itens.map(item => item.nome) };
  })()`);
  if (cena.compressores !== 12 || !marcas.every(marca => cena.nomes.includes(marca === 'Atlas' ? 'atlas' : marca === 'Kaeser' ? 'kaeser' : marca === 'Ingersoll' ? 'ingersoll' : marca === 'Gardner' ? 'gardner' : marca.toLowerCase()))) {
    throw new Error(`A frota não contém todas as marcas: ${JSON.stringify(cena)}`);
  }
  await cdp.esperar(`document.getElementById('layout-realista-status').textContent === '${cena.total} equipamentos · cena realista da composição atual.' && document.getElementById('layout-modelo-realista').loaded`, 'frota completa');
  resultados.frota = cena;
  await cdp.capturar('frota-completa');
  console.log(`OK frota: ${cena.compressores} compressores + ${cena.acessorios} acessórios`);

  const antesOrbita = await cdp.avaliar(`document.getElementById('layout-modelo-realista').getCameraOrbit().theta`);
  const retangulo = await cdp.avaliar(`(() => { const r = document.getElementById('layout-modelo-realista').getBoundingClientRect(); return {x:r.x,y:r.y,width:r.width,height:r.height}; })()`);
  const x = retangulo.x + retangulo.width / 2;
  const y = retangulo.y + retangulo.height / 2;
  await cdp.chamar('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', buttons: 1, clickCount: 1 });
  await cdp.chamar('Input.dispatchMouseEvent', { type: 'mouseMoved', x: x + 180, y: y + 20, button: 'left', buttons: 1 });
  await cdp.chamar('Input.dispatchMouseEvent', { type: 'mouseReleased', x: x + 180, y: y + 20, button: 'left', buttons: 0, clickCount: 1 });
  await new Promise(resolve => setTimeout(resolve, 400));
  const depoisOrbita = await cdp.avaliar(`document.getElementById('layout-modelo-realista').getCameraOrbit().theta`);
  if (Math.abs(depoisOrbita - antesOrbita) < 0.01) throw new Error('A rotação da câmera não respondeu ao arrasto.');
  resultados.rotacaoCamera = { antes: antesOrbita, depois: depoisOrbita };

  for (const [tecnologia, nome] of [['tambor_rotativo', 'secadora_tambor'], ['refrigeracao', 'secadora_refrigeracao'], ['psa', 'torre_psa']]) {
    const anterior = await cdp.avaliar(`document.getElementById('layout-modelo-realista').src`);
    await cdp.avaliar(`(() => {
      document.getElementById('secadoras-tecnologia').value = '${tecnologia}';
      atualizarConfiguracaoUtilidades();
      reconstruirLayout();
    })()`);
    await cdp.esperar(`document.getElementById('layout-modelo-realista').src !== ${JSON.stringify(anterior)} && document.getElementById('layout-realista-status').textContent.endsWith('cena realista da composição atual.')`, tecnologia);
    const presente = await cdp.avaliar(`equipamentosRealistas().some(item => item.nome === '${nome}')`);
    if (!presente) throw new Error(`Acessório ausente: ${nome}`);
    resultados.acessorios.push(nome);
  }

  const edicao = await cdp.avaliar(`(() => {
    const anterior = equipamentosRealistas()[0].posicao[0];
    selecionarEquipamentoLayout('unidade', 0);
    atualizarCoordenadaSelecionada('x', layoutUnidades[0].x + 0.5);
    atualizarCoordenadaSelecionada('rotacao', 90);
    return { anterior, esperado: layoutUnidades[0].x + dimensoesUnidade(layoutUnidades[0]).comprimento / 2, src: document.getElementById('layout-modelo-realista').src };
  })()`);
  await cdp.esperar(`document.getElementById('layout-modelo-realista').src !== ${JSON.stringify(edicao.src)} && document.getElementById('layout-realista-status').textContent.endsWith('cena realista da composição atual.')`, 'edição da posição');
  const depoisEdicao = await cdp.avaliar(`({ posicao: equipamentosRealistas()[0].posicao, rotacao: equipamentosRealistas()[0].rotacao })`);
  if (Math.abs(depoisEdicao.posicao[0] - edicao.esperado) > 1e-6 || Math.abs(depoisEdicao.rotacao[1] + Math.sin(Math.PI / 4)) > 1e-6) {
    throw new Error(`A cena não acompanhou a edição: ${JSON.stringify(depoisEdicao)}`);
  }
  resultados.edicao = depoisEdicao;

  await cdp.avaliar(`setModoVisualizacao3d('esquematico')`);
  const esquematico = await cdp.avaliar(`({canvas: !document.getElementById('layout-3d').classList.contains('hidden'), realista: document.getElementById('layout-modelo-realista').classList.contains('hidden')})`);
  if (!esquematico.canvas || !esquematico.realista) throw new Error('Alternância para o modo esquemático falhou.');
  resultados.esquematico = esquematico;

  const locais = cdp.httpErros.filter(erro => erro.includes('127.0.0.1:8080'));
  resultados.erros = { excecoes: cdp.excecoes, http: cdp.httpErros, console: cdp.consoleErros };
  fs.writeFileSync(path.join(saida, 'resultado.json'), JSON.stringify(resultados, null, 2));
  console.log(JSON.stringify(resultados.erros, null, 2));
  if (cdp.excecoes.length || locais.length || cdp.consoleErros.length) throw new Error('Há exceções, erros de console ou respostas locais HTTP 400+; veja resultado.json.');
  console.log(`OK: validação concluída. Evidências em ${path.relative(root, saida)}`);
} catch (erro) {
  await cdp.capturar('erro').catch(() => {});
  console.error(erro.stack || erro);
  console.error(JSON.stringify({ excecoes: cdp.excecoes, http: cdp.httpErros, console: cdp.consoleErros }, null, 2));
  process.exitCode = 1;
} finally {
  cdp.fechar();
}
