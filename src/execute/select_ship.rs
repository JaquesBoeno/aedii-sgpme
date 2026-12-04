use crate::models::{DataBase, Nave};
use crate::prompts::prompt;

pub fn run(db: &mut DataBase) {
    println!("\n--- SELECIONAR NAVE ATUAL ---");
    println!(
        "Nave atual: {} [{}] (alcance: {:.2})",
        db.nave.name, db.nave.id, db.nave.alcance_salto
    );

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
        let id = prompt::<usize>("\nDigite o ID da nave (ou 0 para cancelar):");
        if id == 0 {
            return;
        }
        if let Some(nave) = db.starships.get_by_id(id) {
            db.nave = nave.clone();
            println!(
                "Nave selecionada: {} [{}] (alcance: {:.2})",
                db.nave.name, db.nave.id, db.nave.alcance_salto
            );
            return;
        }
        println!("Nave com ID {} não encontrada! Tente novamente.", id);
    }
}
