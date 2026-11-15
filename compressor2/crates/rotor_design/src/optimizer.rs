use crate::geometry::{avaliar, Avaliacao, Design};
use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use std::error::Error;
use std::fs;
use std::path::Path;

pub fn amostrar(n: usize, semente: u64) -> Vec<Design> {
    let mut rng = StdRng::seed_from_u64(semente);
    let limites = [(2.0, 6.0), (9.0, 18.0), (5.0, 14.0), (2.0, 7.0)];
    let mut amostras = vec![Design::default(); n];
    for (coluna, &(minimo, maximo)) in limites.iter().enumerate() {
        let mut estratos: Vec<usize> = (0..n).collect();
        estratos.shuffle(&mut rng);
        for (linha, estrato) in estratos.into_iter().enumerate() {
            let u = (estrato as f64 + rng.gen::<f64>()) / n as f64;
            let valor = minimo + (maximo - minimo) * u;
            match coluna {
                0 => amostras[linha].land_deg = valor,
                1 => amostras[linha].raiz_deg_esq = valor,
                2 => amostras[linha].raiz_deg_dir = valor,
                3 => amostras[linha].r_filete = valor,
                _ => unreachable!(),
            }
        }
    }
    amostras
}

pub fn otimizar(n: usize, semente: u64, n_phi: usize, n_psi: usize) -> Result<(Avaliacao, Avaliacao, Vec<Avaliacao>), String> {
    let baseline = avaliar(Design::default(), n_phi, n_psi, None);
    let mut avaliacoes = vec![baseline.clone()];
    avaliacoes.extend(amostrar(n, semente).into_iter().map(|d| avaliar(d, n_phi, n_psi, Some(&baseline))));
    let melhor = avaliacoes
        .iter()
        .filter(|a| a.valido)
        .max_by(|a, b| a.area_livre.total_cmp(&b.area_livre))
        .cloned()
        .ok_or_else(|| "nenhum candidato satisfaz as restrições".to_string())?;
    Ok((baseline, melhor, avaliacoes))
}

pub fn escrever_csv(path: &Path, avaliacoes: &[Avaliacao]) -> Result<(), Box<dyn Error>> {
    let mut w = csv::Writer::from_path(path)?;
    w.write_record([
        "C", "N1", "r1e", "r1i", "land_deg", "raiz_deg_esq", "raiz_deg_dir",
        "r_filete", "folga", "twist_macho", "L", "area_macho", "area_femea",
        "area_livre", "j_macho", "j_femea", "largura_min_femea", "penetracao",
        "folga_min", "valido", "motivo",
    ])?;
    for a in avaliacoes {
        let d = a.design;
        w.write_record([
            d.C.to_string(), d.N1.to_string(), d.r1e.to_string(), d.r1i.to_string(),
            d.land_deg.to_string(), d.raiz_deg_esq.to_string(), d.raiz_deg_dir.to_string(),
            d.r_filete.to_string(), d.folga.to_string(), d.twist_macho.to_string(),
            d.L.to_string(), a.area_macho.to_string(), a.area_femea.to_string(),
            a.area_livre.to_string(), a.j_macho.to_string(), a.j_femea.to_string(),
            a.largura_min_femea.to_string(), a.penetracao.to_string(),
            a.folga_min.to_string(), a.valido.to_string(), a.motivo.clone(),
        ])?;
    }
    w.flush()?;
    Ok(())
}

pub fn escrever_json(path: &Path, baseline: &Avaliacao, melhor: &Avaliacao) -> Result<(), Box<dyn Error>> {
    let valor = serde_json::json!({"baseline": baseline, "melhor": melhor});
    fs::write(path, serde_json::to_string_pretty(&valor)? + "\n")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amostragem_tem_um_ponto_por_estrato_em_cada_dimensao() {
        let amostras = amostrar(8, 19);
        let limites = [(2.0, 6.0), (9.0, 18.0), (5.0, 14.0), (2.0, 7.0)];
        for (coluna, &(minimo, maximo)) in limites.iter().enumerate() {
            let mut estratos: Vec<usize> = amostras.iter().map(|d| {
                let valor = match coluna {
                    0 => d.land_deg,
                    1 => d.raiz_deg_esq,
                    2 => d.raiz_deg_dir,
                    3 => d.r_filete,
                    _ => unreachable!(),
                };
                ((valor - minimo) / (maximo - minimo) * 8.0).floor() as usize
            }).collect();
            estratos.sort_unstable();
            assert_eq!(estratos, (0..8).collect::<Vec<_>>());
        }
    }

    #[test]
    fn amostragem_deterministica_e_finita() {
        let a = amostrar(4, 19);
        let b = amostrar(4, 19);
        assert_eq!(a.len(), 4);
        for (x, y) in a.iter().zip(b.iter()) {
            assert_eq!(x.land_deg, y.land_deg);
            assert!(x.land_deg >= 2.0 && x.land_deg <= 6.0);
            assert!(x.raiz_deg_esq >= 9.0 && x.raiz_deg_esq <= 18.0);
            assert!(x.raiz_deg_dir >= 5.0 && x.raiz_deg_dir <= 14.0);
            assert!(x.r_filete >= 2.0 && x.r_filete <= 7.0);
        }
    }
}
