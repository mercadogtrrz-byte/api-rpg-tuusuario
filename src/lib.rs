use axum::{Router, routing::get};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Personaje {
    pub id: u32,
    pub nombre: String,
    pub nivel: u32,
    pub vida: u32,
    pub ataque: u32,
    pub defensa: u32,
}
impl Personaje {
    pub fn es_valido(&self) -> bool {
        !self.nombre.trim().is_empty()
            && self.nivel > 0
            && self.vida > 0
    }
}
async fn salud() -> &'static str {
    "ok"
}

pub fn crear_app() -> Router {
    Router::new().route("/salud", get(salud))
}