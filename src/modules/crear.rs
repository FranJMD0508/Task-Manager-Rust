use crate::tareas::{GestorTareas, Tarea};
use chrono::prelude::*;

pub fn crear(gestor: &mut GestorTareas, descripcion: &str) -> usize {
    let id = gestor.siguiente_id;
    let tarea = Tarea {
        id,
        descripcion: descripcion.to_string(),
        completada: false,
        created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        modified_at: String::new(),
        completed_at: String::new(),
    };
    gestor.tareas.insert(id, tarea);
    gestor.siguiente_id += 1;
    id
}
