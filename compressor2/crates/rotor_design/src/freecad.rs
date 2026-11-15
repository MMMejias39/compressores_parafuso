use crate::geometry::{area_e_j, Design, Ponto};
use serde_json::{json, Value};
use std::error::Error;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

const HOST: &str = "127.0.0.1:9877";

fn recv_exact(stream: &mut TcpStream, n: usize) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut buf = vec![0u8; n];
    stream.read_exact(&mut buf)?;
    Ok(buf)
}

pub fn mcp_request(payload: Value, timeout: u64) -> Result<Value, Box<dyn Error>> {
    let mut stream = TcpStream::connect_timeout(&HOST.parse()?, Duration::from_secs(5))?;
    stream.set_read_timeout(Some(Duration::from_secs(timeout)))?;
    stream.set_write_timeout(Some(Duration::from_secs(timeout)))?;
    let data = serde_json::to_vec(&payload)?;
    stream.write_all(&(data.len() as u32).to_be_bytes())?;
    stream.write_all(&data)?;
    let cabecalho = recv_exact(&mut stream, 4)?;
    let n = u32::from_be_bytes([cabecalho[0], cabecalho[1], cabecalho[2], cabecalho[3]]) as usize;
    let response = recv_exact(&mut stream, n)?;
    Ok(serde_json::from_slice(&response)?)
}

fn ensure_freecad() -> Result<(), Box<dyn Error>> {
    if mcp_request(json!({"type": "ping"}), 3).is_ok() {
        return Ok(());
    }
    let home = std::env::var("HOME")?;
    let common = format!("{home}/snap/freecad/common/freecad-mcp");
    let io = format!("{common}/io");
    fs::create_dir_all(&io)?;
    let origem = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tools/freecad-mcp/freecad_addon.py")
        .canonicalize()
        .or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../tools/freecad-mcp/freecad_addon.py").canonicalize())?;
    let destino = format!("{common}/freecad_addon.py");
    fs::copy(origem, &destino)?;
    let launch = format!(
        "exec(compile(open({destino:?}).read(), {destino:?}, 'exec'))",
        destino = destino
    );
    let mut proc = std::process::Command::new("/snap/bin/freecad.cmd")
        .arg("-c")
        .arg(launch)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()?;
    for _ in 0..120 {
        if mcp_request(json!({"type": "ping"}), 3).is_ok() {
            return Ok(());
        }
        if let Some(status) = proc.try_wait()? {
            return Err(format!("FreeCAD morreu ao subir o addon: {status}").into());
        }
        thread::sleep(Duration::from_millis(500));
    }
    Err("FreeCAD não respondeu em 60 s".into())
}

fn douglas_peucker(pts: &[Ponto], tol: f64) -> Vec<Ponto> {
    let n = pts.len();
    let mut keep = vec![false; n];
    keep[0] = true;
    keep[n / 2] = true;
    fn rec(i0: usize, i1: usize, pts: &[Ponto], tol: f64, keep: &mut [bool]) {
        let a = pts[i0];
        let b = pts[i1];
        let ab = [b[0] - a[0], b[1] - a[1]];
        let denom = ab[0].hypot(ab[1]);
        if denom < 1e-12 { return; }
        let mut imax = i0;
        let mut dmax: f64 = 0.0;
        for (i, p) in pts.iter().enumerate().take(i1 + 1).skip(i0) {
            let d = ((p[0] - a[0]) * ab[1] - (p[1] - a[1]) * ab[0]).abs() / denom;
            if d > dmax {
                dmax = d;
                imax = i;
            }
        }
        if dmax > tol {
            keep[imax] = true;
            rec(i0, imax, pts, tol, keep);
            rec(imax, i1, pts, tol, keep);
        }
    }
    rec(0, n / 2, pts, tol, &mut keep);
    rec(n / 2, n - 1, pts, tol, &mut keep);
    keep[n - 1] = false;
    pts.iter().zip(keep).filter_map(|(p, k)| k.then_some(*p)).collect()
}

fn numeros(pts: &[Ponto], coluna: usize) -> String {
    format!("{:?}", pts.iter().map(|p| p[coluna]).collect::<Vec<_>>())
}

const TEMPLATE_SOLIDOS: &str = r##"
import math
if FreeCAD.ActiveDocument:
    FreeCAD.closeDocument(FreeCAD.ActiveDocument.Name)
Z = Vector(0,0,1)
P = __PARAMS__

def loft_poligonal(xs, ys, twist):
    amp = [Vector(x, y, 0) for x, y in zip(xs, ys)]; amp.append(amp[0])
    wire = Part.Wire(Part.makePolygon(amp))
    for sec in P["secoes"]:
        wires = []
        for k in range(sec+1):
            w = wire.copy()
            w.rotate(Vector(0,0,0), Z, twist*k/sec)
            w.translate(Vector(0,0, P["L"]*k/sec))
            wires.append(w)
        try:
            corpo = Part.makeLoft(wires, True, True, False)
            print("loft ok sec=%d" % sec)
            return corpo
        except Exception:
            print("loft sec=%d falhou" % sec)
    raise Exception("loft falhou em todas as escadas")

macho = loft_poligonal(__MX__, __MY__, P["twist_macho"])
e0 = Part.makeCylinder(P["eixo_d"]/2, P["eixo_l"], Vector(0,0,-P["eixo_l"]), Z)
e1 = Part.makeCylinder(P["eixo_d"]/2, P["eixo_l"], Vector(0,0,P["L"]), Z)
macho = macho.fuse([e0, e1]).removeSplitter()
print("MACHO ok vol=%.0f" % macho.Volume)

femea = loft_poligonal(__FX__, __FY__, P["twist_femea"])
f0 = Part.makeCylinder(P["eixo_d"]/2, P["eixo_l"], Vector(0,0,-P["eixo_l"]), Z)
f1 = Part.makeCylinder(P["eixo_d"]/2, P["eixo_l"], Vector(0,0,P["L"]), Z)
femea = femea.fuse([f0, f1]).removeSplitter()
femea.translate(Vector(P["C"], 0, 0))
print("FEMEA ok vol=%.0f" % femea.Volume)
print("INTERFERENCIA_3D=%.8f" % macho.common(femea).Volume)

for nome, corpo, area_perfil in (("macho", macho, __AM__), ("femea", femea, __AF__)):
    fios = corpo.slice(Z, P["L"]/2)
    a = sum(Part.Face(w).Area for w in fios)
    print("SECAO %s area=%.3f perfil=%.3f" % (nome, a, area_perfil))

base = __BASE__
pre = __PREFIXO__
def export(obj, nome):
    doc = FreeCAD.newDocument(nome)
    o = Part.show(obj, nome)
    doc.recompute()
    Import.export([o], base + pre + "_" + nome + ".step")
    m = MeshPart.meshFromShape(Shape=obj, LinearDeflection=0.05, AngularDeflection=0.2)
    m.write(base + pre + "_" + nome + ".stl")
    doc.saveAs(base + pre + "_" + nome + ".FCStd")
    FreeCAD.closeDocument(doc.Name)
export(macho, "macho")
export(femea, "femea")
doc = FreeCAD.newDocument("par")
a = Part.show(macho, "RotorMacho"); b = Part.show(femea, "RotorFemea")
doc.recompute()
Import.export([a, b], base + pre + "_par.step")
mp = Mesh.Mesh()
mp.addMesh(MeshPart.meshFromShape(Shape=macho, LinearDeflection=0.05, AngularDeflection=0.2))
mp.addMesh(MeshPart.meshFromShape(Shape=femea, LinearDeflection=0.05, AngularDeflection=0.2))
mp.write(base + pre + "_par.stl")
doc.saveAs(base + pre + "_par.FCStd")
print("EXPORTS_OK")
"##;

pub fn constroi_solidos(d: Design, macho: &[Ponto], femea: &[Ponto], prefixo: &str, saida: &Path) -> Result<(), Box<dyn Error>> {
    ensure_freecad()?;
    let mut sm = douglas_peucker(macho, 0.03);
    if sm.len() > 400 { sm = douglas_peucker(macho, 0.05); }
    let mut sf = douglas_peucker(femea, 0.03);
    if sf.len() > 400 { sf = douglas_peucker(femea, 0.05); }
    println!("simplificação Douglas-Peucker: macho {}→{} pts, fêmea {}→{} pts", macho.len(), sm.len(), femea.len(), sf.len());
    let params = json!({
        "C": d.C, "L": d.L, "twist_macho": d.twist_macho,
        "twist_femea": d.twist_femea(), "eixo_d": 18.0, "eixo_l": 45.0,
        "secoes": [80, 50, 30],
    });
    let home = std::env::var("HOME")?;
    let base = format!("{home}/snap/freecad/common/freecad-mcp/io/");
    let code = TEMPLATE_SOLIDOS
        .replace("__PARAMS__", &params.to_string())
        .replace("__MX__", &numeros(&sm, 0))
        .replace("__MY__", &numeros(&sm, 1))
        .replace("__FX__", &numeros(&sf, 0))
        .replace("__FY__", &numeros(&sf, 1))
        .replace("__AM__", &area_e_j(macho).0.to_string())
        .replace("__AF__", &area_e_j(femea).0.to_string())
        .replace("__BASE__", &format!("{base:?}"))
        .replace("__PREFIXO__", &format!("{prefixo:?}"));
    let response = mcp_request(json!({"type": "exec", "code": code}), 1800)?;
    let stdout = response.get("stdout").and_then(Value::as_str).unwrap_or("");
    let stderr = response.get("stderr").and_then(Value::as_str).unwrap_or("");
    print!("{stdout}");
    eprint!("{stderr}");
    if !response.get("success").and_then(Value::as_bool).unwrap_or(false) {
        return Err("falha na construção no FreeCAD".into());
    }
    for linha in stdout.lines() {
        if let Some(valor) = linha.strip_prefix("INTERFERENCIA_3D=") {
            if valor.parse::<f64>()? > 0.01 {
                return Err("INTERFERÊNCIA 3D — abortando".into());
            }
        }
    }
    fs::create_dir_all(saida)?;
    for ext in ["step", "stl", "FCStd"] {
        for nome in ["macho", "femea", "par"] {
            let arquivo = format!("{prefixo}_{nome}.{ext}");
            let origem = format!("{base}{arquivo}");
            if Path::new(&origem).exists() {
                fs::copy(origem, saida.join(arquivo))?;
            }
        }
    }
    println!("copiado para: {}", saida.display());
    Ok(())
}
