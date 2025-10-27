use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[path = "modules/mod.rs"]
pub mod modulos;

use serde::{Deserialize, Serialize};

const DATA_FILE: &str = "data.json";

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Tarea {
    pub(crate) id: usize,
    pub(crate) descripcion: String,
    pub(crate) completada: bool,
    pub(crate) created_at: String,
    pub(crate) modified_at: String,
    pub(crate) completed_at: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GestorTareas {
    pub(crate) tareas: HashMap<usize, Tarea>,
    pub(crate) siguiente_id: usize,
}

impl GestorTareas {
    /// Crea un gestor nuevo, intentando cargar desde el archivo JSON si existe.
    pub fn new() -> Self {
        if Path::new(DATA_FILE).exists() {
            match fs::read_to_string(DATA_FILE) {
                Ok(s) => match serde_json::from_str::<GestorTareas>(&s) {
                    Ok(g) => return g,
                    Err(e) => eprintln!("No se pudo parsear {}: {}. Creando gestor vacío.", DATA_FILE, e),
                },
                Err(e) => eprintln!("No se pudo leer {}: {}. Creando gestor vacío.", DATA_FILE, e),
            }
        }

        Self {
            tareas: HashMap::new(),
            siguiente_id: 1,
        }
    }

    /// Guarda el estado actual en el archivo JSON. Retorna true si guardó exitosamente.
    pub fn guardar(&self) -> bool {
        match serde_json::to_string_pretty(self) {
            Ok(json) => match fs::write(DATA_FILE, json) {
                Ok(_) => true,
                Err(e) => {
                    eprintln!("Error al guardar {}: {}", DATA_FILE, e);
                    false
                }
            },
            Err(e) => {
                eprintln!("Error al serializar tareas: {}", e);
                false
            }
        }
    }

    pub fn crear(&mut self, descripcion: &str) -> usize {
        let id = modulos::crear::crear(self, descripcion);
        if !self.guardar() {
            eprintln!("Advertencia: la tarea se creó pero no se pudo guardar en disco.");
        }
        id
    }

    pub fn completar(&mut self, id: usize) -> bool {
        let res = modulos::completar::completar(self, id);
        if res && !self.guardar() {
            eprintln!("Advertencia: la tarea se completó pero no se pudo guardar en disco.");
        }
        res
    }

    pub fn borrar(&mut self, id: usize) -> bool {
        let res = modulos::borrar::borrar(self, id);
        if res && !self.guardar() {
            eprintln!("Advertencia: la tarea se borró pero no se pudo guardar en disco.");
        }
        res
    }

    pub fn modificar(&mut self, id: usize, nueva_descripcion: &str) -> bool {
        let res = modulos::modificar::modificar(self, id, nueva_descripcion);
        if res && !self.guardar() {
            eprintln!("Advertencia: la tarea se modificó pero no se pudo guardar en disco.");
        }
        res
    }
}
