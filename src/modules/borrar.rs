use crate::tareas::GestorTareas;

pub fn borrar(gestor: &mut GestorTareas, id: usize) -> bool {
    gestor.tareas.remove(&id).is_some()
}
