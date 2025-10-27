mod tareas;

use std::io;
use tareas::GestorTareas;

fn main() {
    let mut gestor = GestorTareas::new();

    loop {
        println!("Introduce un comando:");

        let mut entrada_usuario = String::new();

        io::stdin()
            .read_line(&mut entrada_usuario)
            .expect("Fallo al leer la línea");

        let comando = entrada_usuario.trim();
        match comando {
            "/exit" => {
                println!("Saliendo del programa...");
                break;
            }
            "/crear-tarea" => {
                println!("Introduce la descripción de la tarea:");
                let mut descripcion = String::new();
                io::stdin().read_line(&mut descripcion).expect("Fallo al leer la línea");
                gestor.crear(descripcion.trim());
                println!();
                tareas::modulos::listar::imprimir(&gestor);

            }
            "/modificar-tarea" => {
                println!("Introduce el id de la tarea a modificar:");
                let mut id_str = String::new();
                io::stdin().read_line(&mut id_str).expect("Fallo al leer la línea");
                if let Ok(id) = id_str.trim().parse::<usize>() {
                    println!("Introduce la nueva descripción:");
                    let mut nueva = String::new();
                    io::stdin().read_line(&mut nueva).expect("Fallo al leer la línea");
                    if gestor.modificar(id, nueva.trim()) {
                        println!("Tarea modificada.");
                    } else {
                        println!("No existe tarea con id {}.", id);
                    }
                } else {
                    println!("Id inválido.");
                }
            }
            "/completar-tarea" => {
                println!("Introduce el id de la tarea a completar:");
                let mut id_str = String::new();
                io::stdin().read_line(&mut id_str).expect("Fallo al leer la línea");
                if let Ok(id) = id_str.trim().parse::<usize>() {
                    if gestor.completar(id) {
                        println!("Tarea completada.");
                    } else {
                        println!("No existe tarea con id {}.", id);
                    }
                } else {
                    println!("Id inválido.");
                }
            }
            "/borrar-tarea" => {
                println!("Introduce el id de la tarea a borrar:");
                let mut id_str = String::new();
                io::stdin().read_line(&mut id_str).expect("Fallo al leer la línea");
                if let Ok(id) = id_str.trim().parse::<usize>() {
                    if gestor.borrar(id) {
                        println!("Tarea borrada.");
                    } else {
                        println!("No existe tarea con id {}.", id);
                    }
                } else {
                    println!("Id inválido.");
                }
            }
            "/listar-tareas" => {
                println!("Lista de tareas:");
                tareas::modulos::listar::imprimir(&gestor);
            }
            _ => println!("Comando no reconocido."),
        }
    }
}
