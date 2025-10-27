use crate::tareas::{GestorTareas, Tarea};

pub fn listar(gestor: &GestorTareas) -> Vec<&Tarea> {
    let mut lista: Vec<&Tarea> = gestor.tareas.values().collect();
    lista.sort_by_key(|t| t.id);
    lista
}

pub fn imprimir(gestor: &GestorTareas) {
    let lista = listar(gestor);
    for tarea in lista {
        println!(
            "{}: {} [{}] - creado: {}",
            tarea.id,
            tarea.descripcion,
            if tarea.completada { "X" } else { " " },
            tarea.created_at
        );
    }
}
