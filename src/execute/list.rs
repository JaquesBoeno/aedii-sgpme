use super::element_kind::ElementKinda;
use crate::models::{DataBase, Store};
use crate::prompts::{choice_prompt, prompt};
use std::fmt::Display;

pub fn run(db: &DataBase) {
    let kinda =
        choice_prompt::<ElementKinda>("Que tipo de elemento você deseja listar por intervalo?");

    match kinda {
        ElementKinda::People => {
            println!("Campo: altura (height)");
            listar(&db.people)
        }
        ElementKinda::Planets => {
            println!("Campo: diâmetro (diameter)");
            listar(&db.planets)
        }
        ElementKinda::Species => {
            println!("Campo: altura média (average_height)");
            listar(&db.species)
        }
        ElementKinda::Vehicles => {
            println!("Campo: comprimento (length)");
            listar(&db.vehicles)
        }
        ElementKinda::Starships => {
            println!("Campo: comprimento (length)");
            listar(&db.starships)
        }
    }
}

fn listar<T: Display>(store: &Store<T>) {
    let min = prompt::<f64>("Qual valor minimo?");
    let max = prompt::<f64>("Qual valor maximo?");

    if min > max {
        println!("O valor mínimo não pode ser maior que o máximo.");
        return;
    }

    let encontrados = store.interval_search(min, max);

    if encontrados.is_empty() {
        println!("Nenhum elemento encontrado nesse intervalo.");
        return;
    }

    for el in encontrados {
        if let Some(valor) = store.range_value(el) {
            println!("{el} | {valor}");
        }
    }
}
