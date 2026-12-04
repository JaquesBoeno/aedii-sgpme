use crate::models::{DataBase, Planeta};
use crate::network::PlanetsNetwork;
use crate::prompts::prompt;

pub fn run(db: &DataBase, net: &PlanetsNetwork) {
    println!("\n--- PLANEJAMENTO DE DESLOCAMENTOS (MENOR CAMINHO) ---");

    let mut planetas: Vec<(usize, &Planeta)> = db
        .planets
        .iter()
        .map(|(id, planeta)| (*id, planeta))
        .collect();
    planetas.sort_by_key(|(id, _)| *id);

    if planetas.is_empty() {
        println!("Nenhum planeta carregado na base de dados.");
        return;
    }

    println!("Planetas disponíveis na rede:");
    for (id, planeta) in &planetas {
        let rotas = net
            .grau_com_alcance(*id, db.nave.alcance_salto)
            .unwrap_or(0);
        if rotas == 0 {
            println!("  [{:>2}] {:<22} (isolado)", id, planeta.name);
        } else {
            println!("  [{:>2}] {:<22} ({} rotas)", id, planeta.name, rotas);
        }
    }

    let (origem_id, origem) = ler_planeta(db, "\nDigite o ID do planeta de origem:");
    let (destino_id, destino) = ler_planeta(db, "Digite o ID do planeta de destino:");

    let nome_planeta = |id| db.planets.get_by_id(id).map_or("?", |p| p.name.as_str());

    match net.menor_caminho(origem_id, destino_id, db.nave.alcance_salto) {
        None => {
            println!(
                "\nNão existe percurso viável entre {} [{}] e {} [{}] na rede atual.",
                origem.name, origem_id, destino.name, destino_id
            );
        }
        Some((custo_total, rota)) => {
            println!("\n--- ROTA ENCONTRADA ---");
            println!("Origem:  {} [{}]", origem.name, origem_id);
            println!("Destino: {} [{}]", destino.name, destino_id);
            println!("Saltos:  {}", rota.len().saturating_sub(1));

            for (i, par) in rota.windows(2).enumerate() {
                let (a_id, b_id) = (par[0], par[1]);
                let trecho = net.distancia_direta(a_id, b_id).unwrap_or(0.0);
                println!(
                    "  {}. {} [{}] -> {} [{}] (custo do trecho: {:.2})",
                    i + 1,
                    nome_planeta(a_id),
                    a_id,
                    nome_planeta(b_id),
                    b_id,
                    trecho
                );
            }

            println!("Custo total acumulado: {:.2}", custo_total);
        }
    }

    println!("-------------------------------------------------------\n");
}

fn ler_planeta<'a>(db: &'a DataBase, mensagem: &str) -> (usize, &'a Planeta) {
    loop {
        let id = prompt::<usize>(mensagem);
        if let Some(planeta) = db.planets.get_by_id(id) {
            return (id, planeta);
        }
        println!("Planeta com ID {} não encontrado! Tente novamente.", id);
    }
}
