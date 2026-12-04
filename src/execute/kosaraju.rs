use crate::models::DataBase;
use crate::network::{analisar_scc, rede_direcionada_planetas};

fn nome_planeta(db: &DataBase, id: usize) -> String {
    db.planets
        .get_by_id(id)
        .map_or_else(|| format!("Planeta {id}"), |p| p.name.clone())
}

pub fn run(db: &DataBase) {
    println!("\n--- GRUPOS FORTEMENTE CONECTADOS (KOSARAJU) ---");

    if db.planets.is_empty() {
        println!("Nenhum planeta carregado na base de dados.");
        return;
    }

    let grafo = rede_direcionada_planetas(&db.planets, db.alcance_frota());
    let res = analisar_scc(&grafo);

    println!(
        "Frota: {} nave(s) (alcance: {:.2}) | Planetas: {} | Grupos: {}",
        db.frota.len(),
        db.alcance_frota(),
        res.total_vertices,
        res.grupos.len()
    );

    if res.grupos.len() == 1 && res.total_vertices > 0 {
        println!("Todos os planetas pertencem ao mesmo grupo fortemente conectado.");
    }

    println!("\nGrupos:");
    for grupo in &res.grupos {
        let nomes: Vec<String> = grupo
            .planeta_ids
            .iter()
            .map(|&id| format!("{} [{}]", nome_planeta(db, id), id))
            .collect();
        println!("  Grupo {}: {}", grupo.id + 1, nomes.join(", "));
    }

    if res.relacoes.is_empty() {
        println!("\nNenhuma ligação direcionada entre grupos distintos.");
    } else {
        println!("\nRelações entre grupos:");
        for (orig, dest) in &res.relacoes {
            println!("  Grupo {} -> Grupo {}", orig + 1, dest + 1);
        }
    }

    println!("-----------------------------------------------\n");
}
