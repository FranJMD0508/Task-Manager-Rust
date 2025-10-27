use crate::tareas::GestorTareas;
use chrono::prelude::*;

pub fn modificar(gestor: &mut GestorTareas, id: usize, nueva: &str) -> bool {
    if let Some(t) = gestor.tareas.get_mut(&id) {
        t.descripcion = nueva.to_string();
        t.modified_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        true
    } else {
        false
    }
}
