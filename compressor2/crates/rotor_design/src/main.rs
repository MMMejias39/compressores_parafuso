use rotor_design::freecad::constroi_solidos;
use rotor_design::geometry::{envelope_femea, perfil_macho_demonstrador, verifica_2d, Design};
use rotor_design::optimizer::{escrever_csv, escrever_json, otimizar};
use std::error::Error;
use std::fmt::Write as FmtWrite;
use std::fs;
use std::path::{Path, PathBuf};

struct Args {
    amostras: usize,
    semente: u64,
    prefixo: String,
    saida: PathBuf,
    solidos: bool,
    sem_figura: bool,
    design_json: Option<PathBuf>,
}

fn parse_args() -> Args {
    let mut a = Args {
        amostras: 48,
        semente: 19,
        prefixo: "par_otimizado_rs".to_string(),
        saida: PathBuf::from("."),
        solidos: false,
        sem_figura: false,
        design_json: None,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--amostras" => a.amostras = it.next().expect("valor de --amostras").parse().unwrap(),
            "--semente" => a.semente = it.next().expect("valor de --semente").parse().unwrap(),
            "--prefixo" => a.prefixo = it.next().expect("valor de --prefixo"),
            "--saida" => a.saida = it.next().expect("valor de --saida").into(),
            "--solidos" => a.solidos = true,
            "--sem-figura" => a.sem_figura = true,
            "--design-json" => a.design_json = Some(it.next().expect("valor de --design-json").into()),
            "-h" | "--help" => {
                println!("rotor_design [--amostras N] [--semente N] [--prefixo NOME] [--saida DIR] [--design-json ARQUIVO] [--solidos] [--sem-figura]");
                std::process::exit(0);
            }
            outro => panic!("argumento desconhecido: {outro}"),
        }
    }
    a
}

fn poligono_svg(pts: &[[f64; 2]], cor: &str, dx: f64) -> String {
    let dados = pts.iter().step_by(20)
        .map(|p| format!("{:.3},{:.3}", p[0] + dx, -p[1]))
        .collect::<Vec<_>>()
        .join(" ");
    format!(r##"<polygon points="{dados}" fill="{cor}" fill-opacity="0.93" stroke="white" stroke-width="0.7"/>"##)
}

fn gerar_svg(d: Design, macho: &[[f64; 2]], femea: &[[f64; 2]], caminho: &Path) -> Result<(), Box<dyn Error>> {
    let mut s = String::new();
    writeln!(s, r##"<svg xmlns="http://www.w3.org/2000/svg" width="1900" height="1280" viewBox="-75 -90 250 180">"##)?;
    writeln!(s, r##"<rect x="-75" y="-90" width="250" height="180" fill="white"/>"##)?;
    writeln!(s, r##"<text x="50" y="-78" text-anchor="middle" font-family="sans-serif" font-size="5">Par {}:{} — seção transversal z=0 (fêmea por envelope conjugado)</text>"##, d.N1, d.n2())?;
    for (cx, r) in [(0.0, d.r1e), (0.0, d.r1i), (d.C, d.ponta_femea_max()), (d.C, d.C - d.r1e - d.folga)] {
        writeln!(s, r##"<circle cx="{cx}" cy="0" r="{r}" fill="none" stroke="#8a8f98" stroke-width="0.35" stroke-dasharray="2,1.5"/>"##)?;
    }
    writeln!(s, "{}", poligono_svg(macho, "#1f3b57", 0.0))?;
    writeln!(s, "{}", poligono_svg(femea, "#2b6cb0", d.C))?;
    writeln!(s, r##"<text x="50" y="82" text-anchor="middle" font-family="sans-serif" font-size="4">C = {} mm | twist {}°/{}° | folga {} mm</text>"##, d.C, d.twist_macho, -d.twist_femea(), d.folga)?;
    writeln!(s, "</svg>")?;
    fs::write(caminho, s)?;
    Ok(())
}

fn exportar_figuras(prefixo: &str, saida: &Path, d: Design, macho: &[[f64; 2]], femea: &[[f64; 2]]) -> Result<(), Box<dyn Error>> {
    let svg = saida.join(format!("{prefixo}_corte.svg"));
    gerar_svg(d, macho, femea, &svg)?;
    for formato in ["pdf", "png"] {
        let destino = saida.join(format!("{prefixo}_corte.{formato}"));
        let mut cmd = std::process::Command::new("inkscape");
        cmd.arg(&svg).arg(format!("--export-filename={}", destino.display()));
        if formato == "png" { cmd.arg("--export-dpi=200"); }
        let status = cmd.status()?;
        if !status.success() {
            return Err(format!("Inkscape falhou ao gerar {formato}").into());
        }
    }
    println!("corte: {prefixo}_corte.svg/.pdf/.png");
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = parse_args();
    fs::create_dir_all(&args.saida)?;
    let (baseline, melhor, avaliacoes) = if let Some(path) = &args.design_json {
        let valor: serde_json::Value = serde_json::from_str(&fs::read_to_string(path)?)?;
        let design: Design = serde_json::from_value(valor["melhor"]["design"].clone())?;
        let baseline = rotor_design::avaliar(Design::default(), 1080, 2048, None);
        let melhor = rotor_design::avaliar(design, 1080, 2048, Some(&baseline));
        (baseline, melhor.clone(), vec![melhor])
    } else {
        otimizar(args.amostras, args.semente, 1080, 2048).map_err(|e| -> Box<dyn Error> { e.into() })?
    };
    let a = &melhor;
    println!("baseline: área livre={:.1} mm², J F/M={:.2}, largura mín.={:.1} mm",
        baseline.area_livre, baseline.j_femea / baseline.j_macho, baseline.largura_min_femea);
    println!("melhor:   área livre={:.1} mm² ({:+.2}%), J F/M={:.2}, largura mín.={:.1} mm",
        a.area_livre, 100.0 * (a.area_livre / baseline.area_livre - 1.0),
        a.j_femea / a.j_macho, a.largura_min_femea);
    println!("design: {}", serde_json::to_string(&a.design)?);
    println!("2D: penetração={:.4} mm, folga mín.={:.2} mm; {}/{} válidos",
        a.penetracao, a.folga_min,
        avaliacoes.iter().filter(|x| x.valido).count(), avaliacoes.len());
    escrever_csv(&args.saida.join(format!("{}_avaliacoes.csv", args.prefixo)), &avaliacoes)?;
    escrever_json(&args.saida.join(format!("{}_metricas.json", args.prefixo)), &baseline, &melhor)?;
    let d = a.design;
    let macho = perfil_macho_demonstrador(d);
    let femea = envelope_femea(d, &macho, 4096, 3240);
    let femea_plot: Vec<[f64; 2]> = femea.iter().map(|p| [p[0] + d.C, p[1]]).collect();
    let (pen, folga) = verifica_2d(&macho, &femea_plot);
    if pen > 0.01 {
        return Err("INTERFERÊNCIA 2D na verificação final".into());
    }
    println!("verificação final: penetração={pen:.4} mm, folga mín.={folga:.2} mm");
    if !args.sem_figura {
        exportar_figuras(&args.prefixo, &args.saida, d, &macho, &femea)?;
    }
    if args.solidos {
        constroi_solidos(d, &macho, &femea, &args.prefixo, &args.saida)?;
    }
    println!("OK");
    Ok(())
}
