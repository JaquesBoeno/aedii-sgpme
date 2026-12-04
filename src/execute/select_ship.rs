use strum::{EnumIter, EnumMessage};

use crate::models::{DataBase, Nave};
use crate::prompts::{choice_prompt, prompt};

#[derive(Debug, Clone, Copy, EnumIter, EnumMessage)]
enum AcaoFrota {
    #[strum(message = "Adicionar nave por ID")]
    Adicionar,

    #[strum(message = "Remover nave da frota")]
    Remover,

    #[strum(message = "Limpar frota")]
    Limpar,

    #[strum(message = "Voltar")]
    Voltar,
}

pub fn run(db: &mut DataBase) {
    println!("\n--- SELECIONAR FROTA ---");

    loop {
        mostrar_frota(db);

        match choice_prompt::<AcaoFrota>("O que deseja fazer?") {
            AcaoFrota::Adicionar => adicionar(db),
            AcaoFrota::Remover => remover(db),
            AcaoFrota::Limpar => db.frota.clear(),
            AcaoFrota::Voltar => break,
        }
    }
}

fn mostrar_frota(db: &DataBase) {
    if db.frota.is_empty() {
        println!("Frota vazia (alcance: 0.00).");
        return;
    }

    println!(
        "Frota atual ({} nave(s), alcance máximo: {:.2}):",
        db.frota.len(),
        db.alcance_frota()
    );
    for nave in &db.frota {
        println!(
            "  [{}] {} | alcance: {:.2}",
            nave.id, nave.name, nave.alcance_salto
        );
    }
}

fn adicionar(db: &mut DataBase) {
    let mut naves: Vec<(usize, &Nave)> =
        db.starships.iter().map(|(id, nave)| (*id, nave)).collect();
    naves.sort_by_key(|(id, _)| *id);

    if naves.is_empty() {
        println!("Nenhuma nave carregada na base de dados.");
        return;
    }

    println!("\nNaves disponíveis:");
    for (id, nave) in &naves {
        let rating = nave
            .hyperdrive_rating
            .map_or_else(|| "N/A".to_string(), |r| format!("{r:.1}"));
        println!(
            "  [{:>2}] {:<30} | Hyperdrive: {:<4} | Alcance: {:.2}",
            id, nave.name, rating, nave.alcance_salto
        );
    }

    loop {
        let id = prompt::<usize>("\nDigite o ID da nave para adicionar (ou 0 para voltar):");
        if id == 0 {
            break;
        }
        match db.starships.get_by_id(id) {
            Some(nave) => {
                adicionar_nave(&mut db.frota, nave.clone());
                println!(
                    "Nave adicionada: {} [{}] (alcance: {:.2})",
                    nave.name, nave.id, nave.alcance_salto
                );
                mostrar_frota(db);
            }
            None => println!("Nave com ID {} não encontrada! Tente novamente.", id),
        }
    }
}

fn remover(db: &mut DataBase) {
    if db.frota.is_empty() {
        println!("A frota está vazia.");
        return;
    }

    let id = prompt::<usize>("\nDigite o ID da nave para remover (ou 0 para voltar):");
    if id == 0 {
        return;
    }

    if remover_nave(&mut db.frota, id) {
        println!("Nave [{}] removida da frota.", id);
    } else {
        println!("Nave [{}] não está na frota.", id);
    }
}

fn adicionar_nave(frota: &mut Vec<Nave>, nave: Nave) {
    if !frota.iter().any(|n| n.id == nave.id) {
        frota.push(nave);
    }
}

fn remover_nave(frota: &mut Vec<Nave>, id: usize) -> bool {
    match frota.iter().position(|n| n.id == id) {
        Some(pos) => {
            frota.remove(pos);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nave(id: usize) -> Nave {
        Nave {
            id,
            name: format!("nave {id}"),
            ..Nave::default()
        }
    }

    #[test]
    fn adiciona_sem_duplicar() {
        let mut frota = Vec::new();
        adicionar_nave(&mut frota, nave(1));
        adicionar_nave(&mut frota, nave(1));
        assert_eq!(frota.len(), 1);
    }

    #[test]
    fn remove_nave_existente() {
        let mut frota = vec![nave(1), nave(2)];
        assert!(remover_nave(&mut frota, 1));
        assert_eq!(frota.len(), 1);
        assert_eq!(frota[0].id, 2);
        assert!(!remover_nave(&mut frota, 99));
    }
}
