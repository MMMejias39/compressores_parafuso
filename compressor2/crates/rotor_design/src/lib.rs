//! Geometria, otimização e exportação de rotores de compressores de parafuso.

pub mod freecad;
pub mod geometry;
pub mod optimizer;

pub use geometry::{avaliar, Avaliacao, Design};
pub use optimizer::otimizar;
