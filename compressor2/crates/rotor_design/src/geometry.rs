use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

pub type Ponto = [f64; 2];

#[allow(non_snake_case)]
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Design {
    #[serde(default = "default_c")]
    pub C: f64,
    #[serde(default = "default_n1")]
    pub N1: usize,
    #[serde(default = "default_r1e")]
    pub r1e: f64,
    #[serde(default = "default_r1i")]
    pub r1i: f64,
    #[serde(default = "default_land")]
    pub land_deg: f64,
    #[serde(default = "default_esq")]
    pub raiz_deg_esq: f64,
    #[serde(default = "default_dir")]
    pub raiz_deg_dir: f64,
    #[serde(default = "default_filete")]
    pub r_filete: f64,
    #[serde(default = "default_folga")]
    pub folga: f64,
    #[serde(default = "default_twist")]
    pub twist_macho: f64,
    #[serde(default = "default_l")]
    pub L: f64,
}

const fn default_c() -> f64 { 100.0 }
const fn default_n1() -> usize { 4 }
const fn default_r1e() -> f64 { 63.5 }
const fn default_r1i() -> f64 { 36.5 }
const fn default_land() -> f64 { 3.5 }
const fn default_esq() -> f64 { 12.0 }
const fn default_dir() -> f64 { 8.0 }
const fn default_filete() -> f64 { 4.0 }
const fn default_folga() -> f64 { 1.5 }
const fn default_twist() -> f64 { 300.0 }
const fn default_l() -> f64 { 160.0 }

impl Default for Design {
    fn default() -> Self {
        Self {
            C: default_c(), N1: default_n1(), r1e: default_r1e(), r1i: default_r1i(),
            land_deg: default_land(), raiz_deg_esq: default_esq(),
            raiz_deg_dir: default_dir(), r_filete: default_filete(),
            folga: default_folga(), twist_macho: default_twist(), L: default_l(),
        }
    }
}

impl Design {
    pub fn n2(self) -> usize { self.N1 + 2 }
    pub fn twist_femea(self) -> f64 { -self.twist_macho * self.N1 as f64 / self.n2() as f64 }
    pub fn ponta_femea_max(self) -> f64 { self.C - self.r1i - self.folga }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Avaliacao {
    pub design: Design,
    pub area_macho: f64,
    pub area_femea: f64,
    pub area_livre: f64,
    pub j_macho: f64,
    pub j_femea: f64,
    pub largura_min_femea: f64,
    pub penetracao: f64,
    pub folga_min: f64,
    pub valido: bool,
    pub motivo: String,
}

fn polar(r: f64, deg: f64) -> Ponto {
    [r * deg.to_radians().cos(), r * deg.to_radians().sin()]
}

fn raio_flanco(t: Ponto, r: Ponto, ang: f64) -> f64 {
    let a = ang.to_radians();
    let num = t[0] * r[1] - t[1] * r[0];
    let den = (r[1] - t[1]) * a.cos() - (r[0] - t[0]) * a.sin();
    num / den
}

pub fn perfil_macho_demonstrador(d: Design) -> Vec<Ponto> {
    let pitch = 360.0 / d.N1 as f64;
    let n = 360 * 40;
    let td = polar(d.r1e, d.land_deg);
    let rd = polar(d.r1i, d.raiz_deg_dir);
    let te = polar(d.r1e, -d.land_deg);
    let re = polar(d.r1i, -d.raiz_deg_esq);
    let mut r = vec![d.r1i; n];
    for i in 0..n {
        let alfa = 360.0 * i as f64 / n as f64;
        let dd = alfa % pitch;
        let dc = dd.min(pitch - dd);
        if dc <= d.land_deg {
            r[i] = d.r1e;
        } else if dd > d.land_deg && dd <= d.raiz_deg_dir {
            r[i] = raio_flanco(td, rd, dd);
        } else if dd >= pitch - d.raiz_deg_esq && dd < pitch - d.land_deg {
            r[i] = raio_flanco(te, re, dd - pitch);
        }
    }
    let larg = (d.r_filete / d.r1e).to_degrees();
    let janela = ((n as f64 * larg / 360.0) as usize * 2 + 1).max(3);
    let meio = janela / 2;
    let kernel: Vec<f64> = (0..janela)
        .map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / (janela - 1) as f64).cos())
        .collect();
    let soma: f64 = kernel.iter().sum();
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let alfa = 360.0 * i as f64 / n as f64;
        let mut rs = 0.0;
        for (k, peso) in kernel.iter().enumerate() {
            let idx = (i + k + n - meio) % n;
            rs += r[idx] * peso;
        }
        rs /= soma;
        out.push([rs * alfa.to_radians().cos(), rs * alfa.to_radians().sin()]);
    }
    out
}

pub fn envelope_femea(d: Design, macho: &[Ponto], n_psi: usize, n_phi: usize) -> Vec<Ponto> {
    let periodo = 2.0 * PI * d.n2() as f64 / d.N1 as f64;
    let mut ra = vec![f64::INFINITY; n_psi];
    for ip in 0..n_phi {
        let phi = periodo * ip as f64 / n_phi as f64;
        let (sp, cp) = phi.sin_cos();
        let th = phi * d.N1 as f64 / d.n2() as f64;
        let (st, ct) = th.sin_cos();
        for p in macho {
            let wx = cp * p[0] - sp * p[1] - d.C;
            let wy = sp * p[0] + cp * p[1];
            let qx = ct * wx - st * wy;
            let qy = st * wx + ct * wy;
            let psi = qy.atan2(qx) + PI;
            let idx = ((psi / (2.0 * PI) * n_psi as f64) as usize).min(n_psi - 1);
            ra[idx] = ra[idx].min(qx.hypot(qy));
        }
    }
    (0..n_psi)
        .map(|i| {
            let psi = (i as f64 + 0.5) * 2.0 * PI / n_psi as f64;
            let r = (d.ponta_femea_max().min(ra[i] - d.folga - 0.15)).max(0.0);
            [r * psi.cos(), r * psi.sin()]
        })
        .collect()
}

pub fn area_e_j(pts: &[Ponto]) -> (f64, f64) {
    let mut area2 = 0.0;
    let mut jx = 0.0;
    let mut jy = 0.0;
    for i in 0..pts.len() {
        let p = pts[i];
        let q = pts[(i + 1) % pts.len()];
        let cruz = p[0] * q[1] - q[0] * p[1];
        area2 += cruz;
        jy += cruz * (p[1].powi(2) + p[1] * q[1] + q[1].powi(2));
        jx += cruz * (p[0].powi(2) + p[0] * q[0] + q[0].powi(2));
    }
    (0.5 * area2.abs(), (jx.abs() + jy.abs()) / 12.0)
}

pub fn area_uniao_circulos(r1: f64, r2: f64, distancia: f64) -> f64 {
    if distancia >= r1 + r2 {
        return PI * (r1 * r1 + r2 * r2);
    }
    if distancia <= (r1 - r2).abs() {
        return PI * r1.max(r2).powi(2);
    }
    let a1 = ((distancia.powi(2) + r1.powi(2) - r2.powi(2)) / (2.0 * distancia * r1)).acos();
    let a2 = ((distancia.powi(2) + r2.powi(2) - r1.powi(2)) / (2.0 * distancia * r2)).acos();
    let lentilha = r1.powi(2) * (a1 - (2.0 * a1).sin() / 2.0)
        + r2.powi(2) * (a2 - (2.0 * a2).sin() / 2.0);
    PI * (r1 * r1 + r2 * r2) - lentilha
}

pub fn largura_minima_lobulo(pts: &[Ponto], n_lobos: usize) -> f64 {
    let mut v: Vec<(f64, f64)> = pts.iter().map(|p| (p[1].atan2(p[0]), p[0].hypot(p[1]))).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let rmin = v.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let rmax = v.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
    let passo = 2.0 * PI / n_lobos as f64;
    let centro = PI / 2.0;
    let setor: Vec<(f64, f64)> = v.into_iter()
        .filter(|p| p.0 > centro - passo / 2.0 && p.0 < centro + passo / 2.0)
        .collect();
    let mut menor = f64::INFINITY;
    for i in 0..6 {
        let rn = rmin + 2.0 + (rmax - 0.5 - (rmin + 2.0)) * i as f64 / 5.0;
        let ang: Vec<f64> = setor.iter().filter(|p| p.1 >= rn).map(|p| p.0).collect();
        if ang.len() > 1 {
            let first = ang.first().unwrap();
            let last = ang.last().unwrap();
            menor = menor.min((last - first) * rn);
        }
    }
    if menor.is_finite() { menor } else { 0.0 }
}

fn dentro_poligono(p: Ponto, poly: &[Ponto]) -> bool {
    let mut dentro = false;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        if (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
        {
            dentro = !dentro;
        }
    }
    dentro
}

pub fn verifica_2d(macho: &[Ponto], femea: &[Ponto]) -> (f64, f64) {
    let mut penetracao: f64 = 0.0;
    let mut folga = f64::INFINITY;
    for p in macho {
        let dist = femea
            .iter()
            .map(|q| (p[0] - q[0]).hypot(p[1] - q[1]))
            .fold(f64::INFINITY, f64::min);
        if dentro_poligono(*p, femea) {
            penetracao = penetracao.max(dist);
        }
        folga = folga.min(dist);
    }
    (penetracao, folga)
}

pub fn avaliar(d: Design, n_phi: usize, n_psi: usize, baseline: Option<&Avaliacao>) -> Avaliacao {
    let macho = perfil_macho_demonstrador(d);
    let femea = envelope_femea(d, &macho, n_psi, n_phi);
    let femea_plot: Vec<Ponto> = femea.iter().map(|p| [p[0] + d.C, p[1]]).collect();
    let (penetracao, folga_min) = verifica_2d(&macho, &femea_plot);
    let (am, jm) = area_e_j(&macho);
    let (af, jf) = area_e_j(&femea);
    let area_livre = area_uniao_circulos(d.r1e, d.ponta_femea_max(), d.C) - am - af;
    let largura = largura_minima_lobulo(&femea, d.n2());
    let mut motivos = Vec::new();
    if penetracao > 0.01 { motivos.push("penetracao"); }
    if folga_min < 0.20 { motivos.push("folga_minima"); }
    if area_livre <= 0.0 { motivos.push("area_livre"); }
    if jf / jm < 1.5 { motivos.push("rigidez"); }
    if largura < 12.0 { motivos.push("lobulo_femea"); }
    if let Some(base) = baseline {
        if jf / jm < base.j_femea / base.j_macho * 0.95 { motivos.push("rigidez_abaixo_baseline"); }
        if largura < base.largura_min_femea * 0.90 { motivos.push("largura_abaixo_baseline"); }
    }
    Avaliacao {
        design: d, area_macho: am, area_femea: af, area_livre,
        j_macho: jm, j_femea: jf, largura_min_femea: largura,
        penetracao, folga_min, valido: motivos.is_empty(), motivo: motivos.join(","),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area_uniao_disjoint_e_nested() {
        assert!((area_uniao_circulos(2.0, 3.0, 10.0) - PI * 13.0).abs() < 1e-9);
        assert!((area_uniao_circulos(2.0, 3.0, 1.0) - PI * 9.0).abs() < 1e-9);
    }

    #[test]
    fn area_uniao_overlap() {
        let area = area_uniao_circulos(1.0, 1.0, 1.0);
        let esperado = 2.0 * PI - 2.0 * (PI / 3.0 - 3.0_f64.sqrt() / 4.0);
        assert!((area - esperado).abs() < 1e-9);
    }

    #[test]
    fn area_j_circulo_aproximado() {
        let pts: Vec<Ponto> = (0..2000).map(|i| {
            let a = 2.0 * PI * i as f64 / 2000.0;
            [a.cos(), a.sin()]
        }).collect();
        let (area, j) = area_e_j(&pts);
        assert!((area - PI).abs() / PI < 1e-5);
        assert!((j - PI / 2.0).abs() / (PI / 2.0) < 1e-5);
    }

    #[test]
    fn baseline_valido() {
        let a = avaliar(Design::default(), 360, 1024, None);
        assert!(a.valido, "{}", a.motivo);
        assert!(a.penetracao <= 0.01);
        assert!(a.area_livre > 0.0);
        assert!(a.largura_min_femea > 12.0);
    }
}
