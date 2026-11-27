use axum::{Router, routing::get};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Personaje {
    pub id: u32,
    pub nombre: String,
    pub nivel: u32,
    pub vida: u32,
    pub ataque: u32,
    pub defensa: u32,
}

pub type AlmacenPersonajes = Arc<Mutex<HashMap<u32, Personaje>>>;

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
    let personajes: AlmacenPersonajes = Arc::new(Mutex::new(HashMap::new()));

    Router::new()
        .route("/salud", get(salud))
        .with_state(personajes)
}

#[cfg(test)]
mod pruebas_personajes {
    use super::*;

    #[test]
    fn personaje_valido() {
        let personaje = Personaje {
            id: 1,
            nombre: String::from("Guerrero"),
            nivel: 1,
            vida: 100,
            ataque: 20,
            defensa: 10,
        };

        assert!(personaje.es_valido());
    }

    #[test]
    fn personaje_sin_nombre_es_invalido() {
        let personaje = Personaje {
            id: 2,
            nombre: String::from(""),
            nivel: 1,
            vida: 100,
            ataque: 20,
            defensa: 10,
        };

        assert!(!personaje.es_valido());
    }

    #[test]
    fn personaje_sin_nivel_es_invalido() {
        let personaje = Personaje {
            id: 3,
            nombre: String::from("Mago"),
            nivel: 0,
            vida: 100,
            ataque: 15,
            defensa: 5,
        };

        assert!(!personaje.es_valido());
    }

    #[test]
    fn personaje_sin_vida_es_invalido() {
        let personaje = Personaje {
            id: 4,
            nombre: String::from("Arquero"),
            nivel: 1,
            vida: 0,
            ataque: 18,
            defensa: 7,
        };

        assert!(!personaje.es_valido());
    }
}