use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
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
    #[serde(default)]
    pub inventario: Vec<Objeto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Objeto {
    pub id: u32,
    pub nombre: String,
    pub descripcion: String,
    pub cantidad: u32,
}

pub type AlmacenPersonajes = Arc<Mutex<HashMap<u32, Personaje>>>;

impl Personaje {
    pub fn es_valido(&self) -> bool {
        !self.nombre.trim().is_empty() && self.nivel > 0 && self.vida > 0
    }
}
async fn salud() -> &'static str {
    "ok"
}

async fn crear_personaje(
    State(personajes): State<AlmacenPersonajes>,
    Json(personaje): Json<Personaje>,
) -> Result<(StatusCode, Json<Personaje>), StatusCode> {
    if !personaje.es_valido() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let mut almacen = match personajes.lock() {
        Ok(almacen) => almacen,
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
    };

    if almacen.contains_key(&personaje.id) {
        return Err(StatusCode::CONFLICT);
    }

    almacen.insert(personaje.id, personaje.clone());

    Ok((StatusCode::CREATED, Json(personaje)))
}

async fn listar_personajes(
    State(personajes): State<AlmacenPersonajes>,
) -> Result<Json<Vec<Personaje>>, StatusCode> {
    let almacen = match personajes.lock() {
        Ok(almacen) => almacen,
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
    };

    let lista: Vec<Personaje> = almacen.values().cloned().collect();

    Ok(Json(lista))
}

async fn obtener_personaje(
    State(personajes): State<AlmacenPersonajes>,
    axum::extract::Path(id): axum::extract::Path<u32>,
) -> Result<Json<Personaje>, StatusCode> {
    let almacen = match personajes.lock() {
        Ok(almacen) => almacen,
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
    };

    match almacen.get(&id) {
        Some(personaje) => Ok(Json(personaje.clone())),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn consultar_estado(
    State(personajes): State<AlmacenPersonajes>,
    axum::extract::Path(id): axum::extract::Path<u32>,
) -> Result<Json<Personaje>, StatusCode> {
    let almacen = match personajes.lock() {
        Ok(almacen) => almacen,
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
    };

    match almacen.get(&id) {
        Some(personaje) => Ok(Json(personaje.clone())),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn agregar_objeto(
    State(personajes): State<AlmacenPersonajes>,
    axum::extract::Path(id): axum::extract::Path<u32>,
    Json(objeto): Json<Objeto>,
) -> Result<(StatusCode, Json<Objeto>), StatusCode> {
    if objeto.nombre.trim().is_empty() || objeto.cantidad == 0 {
        return Err(StatusCode::BAD_REQUEST);
    }

    let mut almacen = match personajes.lock() {
        Ok(almacen) => almacen,
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
    };

    let personaje = match almacen.get_mut(&id) {
        Some(personaje) => personaje,
        None => return Err(StatusCode::NOT_FOUND),
    };

    if personaje.inventario.iter().any(|o| o.id == objeto.id) {
        return Err(StatusCode::CONFLICT);
    }

    personaje.inventario.push(objeto.clone());

    Ok((StatusCode::CREATED, Json(objeto)))
}

async fn combatir(
    State(personajes): State<AlmacenPersonajes>,
    axum::extract::Path((atacante_id, objetivo_id)): axum::extract::Path<(u32, u32)>,
) -> Result<Json<Personaje>, StatusCode> {
    if atacante_id == objetivo_id {
        return Err(StatusCode::BAD_REQUEST);
    }

    let mut almacen = match personajes.lock() {
        Ok(almacen) => almacen,
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
    };

    let ataque = match almacen.get(&atacante_id) {
        Some(personaje) => personaje.ataque,
        None => return Err(StatusCode::NOT_FOUND),
    };

    let objetivo = match almacen.get_mut(&objetivo_id) {
        Some(personaje) => personaje,
        None => return Err(StatusCode::NOT_FOUND),
    };

    let danio = ataque.saturating_sub(objetivo.defensa).max(1);
    objetivo.vida = objetivo.vida.saturating_sub(danio);

    Ok(Json(objetivo.clone()))
}

pub fn crear_app() -> Router {
    let personajes: AlmacenPersonajes = Arc::new(Mutex::new(HashMap::new()));

    Router::new()
        .route("/salud", get(salud))
        .route("/personajes", post(crear_personaje))
        .route("/personajes", get(listar_personajes))
        .route("/personajes/{id}", get(obtener_personaje))
        .route("/personajes/{id}/inventario", post(agregar_objeto))
        .route("/combate/{atacante_id}/{objetivo_id}", post(combatir))
        .route("/personajes/{id}/estado", get(consultar_estado))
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
            inventario: Vec::new(),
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
            inventario: Vec::new(),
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
            inventario: Vec::new(),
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
            inventario: Vec::new(),
        };

        assert!(!personaje.es_valido());
    }

    #[test]
    fn nombre_con_espacios_es_invalido() {
        let personaje = Personaje {
            id: 5,
            nombre: String::from("   "),
            nivel: 1,
            vida: 100,
            ataque: 20,
            defensa: 10,
            inventario: Vec::new(),
        };

        assert!(!personaje.es_valido());
    }

    #[test]
    fn personaje_con_nivel_alto_es_valido() {
        let personaje = Personaje {
            id: 6,
            nombre: String::from("Caballero"),
            nivel: 100,
            vida: 500,
            ataque: 80,
            defensa: 50,
            inventario: Vec::new(),
        };

        assert!(personaje.es_valido());
    }

    #[test]
    fn personaje_con_un_punto_de_vida_es_valido() {
        let personaje = Personaje {
            id: 7,
            nombre: String::from("Arquero"),
            nivel: 1,
            vida: 1,
            ataque: 20,
            defensa: 5,
            inventario: Vec::new(),
        };

        assert!(personaje.es_valido());
    }

    #[test]
    fn objeto_se_puede_crear() {
        let objeto = Objeto {
            id: 1,
            nombre: String::from("Pocion"),
            descripcion: String::from("Recupera vida"),
            cantidad: 3,
        };

        assert_eq!(objeto.cantidad, 3);
        assert_eq!(objeto.nombre, "Pocion");
    }

    #[test]
    fn inventario_inicia_vacio() {
        let personaje = Personaje {
            id: 8,
            nombre: String::from("Mago"),
            nivel: 1,
            vida: 100,
            ataque: 25,
            defensa: 5,
            inventario: Vec::new(),
        };

        assert!(personaje.inventario.is_empty());
    }

    #[test]
    fn personaje_con_ataque_cero_es_valido() {
        let personaje = Personaje {
            id: 10,
            nombre: "Mago".to_string(),
            nivel: 1,
            vida: 50,
            ataque: 0,
            defensa: 10,
            inventario: Vec::new(),
        };

        assert!(personaje.es_valido());
    }

    #[test]
    fn personaje_con_defensa_cero_es_valido() {
        let personaje = Personaje {
            id: 11,
            nombre: "Arquero".to_string(),
            nivel: 2,
            vida: 80,
            ataque: 15,
            defensa: 0,
            inventario: Vec::new(),
        };

        assert!(personaje.es_valido());
    }

    #[test]
    fn personaje_con_espacios_alrededor_del_nombre_es_valido() {
        let personaje = Personaje {
            id: 12,
            nombre: " Guerrero ".to_string(),
            nivel: 1,
            vida: 100,
            ataque: 20,
            defensa: 10,
            inventario: Vec::new(),
        };

        assert!(personaje.es_valido());
    }

    #[test]
    fn objeto_con_cantidad_mayor_a_uno_se_crea() {
        let objeto = Objeto {
            id: 2,
            nombre: "Pocion".to_string(),
            descripcion: "Recupera vida".to_string(),
            cantidad: 5,
        };

        assert_eq!(objeto.cantidad, 5);
    }

    #[test]
    fn inventario_puede_contener_varios_objetos() {
        let objetos = vec![
            Objeto {
                id: 1,
                nombre: "Espada".to_string(),
                descripcion: "Arma".to_string(),
                cantidad: 1,
            },
            Objeto {
                id: 2,
                nombre: "Pocion".to_string(),
                descripcion: "Recupera vida".to_string(),
                cantidad: 3,
            },
        ];

        assert_eq!(objetos.len(), 2);
    }

    #[test]
    fn personaje_con_inventario_conserva_sus_objetos() {
        let personaje = Personaje {
            id: 13,
            nombre: "Caballero".to_string(),
            nivel: 3,
            vida: 120,
            ataque: 25,
            defensa: 15,
            inventario: vec![Objeto {
                id: 1,
                nombre: "Escudo".to_string(),
                descripcion: "Proteccion".to_string(),
                cantidad: 1,
            }],
        };

        assert_eq!(personaje.inventario.len(), 1);
        assert_eq!(personaje.inventario[0].nombre, "Escudo");
    }
}
