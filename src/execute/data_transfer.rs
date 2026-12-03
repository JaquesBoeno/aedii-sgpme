use crate::models::{DataBase, Planeta};
use crate::network::PlanetsNetwork;
use crate::prompts::prompt;

fn nome_planeta(db: &DataBase, id: usize) -> &str {
    db.planets
        .get_by_id(id)
        .map_or("Desconhecido", |p| p.name.as_str())
}

pub fn run(db: &DataBase, net: &PlanetsNetwork) {
    println!("\n--- TRANSFERÊNCIA DE DADOS: REDE REWELLNET ---");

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
        println!("  [{:>2}] {}", id, planeta.name);
    }

    let (origem_id, origem) = ler_planeta(db, "\nDigite o ID do planeta transmissor:");
    let (destino_id, destino) = ler_planeta(db, "Digite o ID do planeta receptor:");

    if origem_id == destino_id {
        println!("\nOrigem e destino devem ser planetas diferentes.");
        println!("----------------------------------------------\n");
        return;
    }

    match net.fluxo_maximo(origem_id, destino_id) {
        None => println!("\nNão foi possível calcular o fluxo entre os planetas informados."),
        Some(res) => {
            println!("\n--- RESULTADO DA TRANSMISSÃO ---");
            println!("Origem:  {} [{}]", origem.name, res.origem_id);
            println!("Destino: {} [{}]", destino.name, res.destino_id);
            println!("Fluxo máximo transferível: {:.2}", res.fluxo_maximo);

            if res.top_conexoes.is_empty() {
                println!("Nenhuma conexão ativa encontrada entre os dois planetas.");
            } else {
                println!("\nTop {} conexões mais relevantes:", res.top_conexoes.len());
                for (i, c) in res.top_conexoes.iter().enumerate() {
                    println!(
                        "  [{:>2}] {} [{}] -> {} [{}] | Fluxo: {:.2} / {:.2}",
                        i + 1,
                        nome_planeta(db, c.origem_id),
                        c.origem_id,
                        nome_planeta(db, c.destino_id),
                        c.destino_id,
                        c.fluxo,
                        c.capacidade
                    );
                }
            }

            if !res.gargalos.is_empty() {
                println!("\nGargalos saturados ({}):", res.gargalos.len());
                for g in &res.gargalos {
                    println!(
                        "  - {} [{}] -> {} [{}] (capacidade {:.2})",
                        nome_planeta(db, g.origem_id),
                        g.origem_id,
                        nome_planeta(db, g.destino_id),
                        g.destino_id,
                        g.capacidade
                    );
                }
            }
        }
    }

    println!("----------------------------------------------\n");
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
