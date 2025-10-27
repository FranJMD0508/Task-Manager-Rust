use crate::tareas::GestorTareas;
use chrono::prelude::*;

pub fn completar(gestor: &mut GestorTareas, id: usize) -> bool {
    if let Some(t) = gestor.tareas.get_mut(&id) {
        t.completada = true;
        t.completed_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        true
    } else {
        false
    }
}
