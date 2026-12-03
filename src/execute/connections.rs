use crate::models::DataBase;
use crate::network::PlanetsNetwork;

fn nome_planeta(db: &DataBase, id: usize) -> &str {
    db.planets
        .get_by_id(id)
        .map_or("Desconhecido", |p| p.name.as_str())
}

pub fn run(db: &DataBase, net: &PlanetsNetwork) {
    println!("\n--- PLANEJAMENTO DE CONEXÕES: REDE REWELLNET ---");

    let res = net.agm();
    if res.total_planetas == 0 {
        println!("Nenhum planeta carregado na base de dados.");
        return;
    }

    println!(
        "Planetas na base: {} | Balizas instaladas: {}",
        res.total_planetas,
        res.conexoes.len()
    );
    println!("Custo total de implantação: {:.2}", res.custo_total);

    if res.custo_malha_completa > 0.0 {
        let economia = (1.0 - res.custo_total / res.custo_malha_completa) * 100.0;
        println!(
            "Economia em relação à malha completa: {:.1}% (custo bruto: {:.2})",
            economia, res.custo_malha_completa
        );
    }

    if res.componentes > 1 {
        println!(
            "Aviso: a galáxia ficou dividida em {} setores desconexos.",
            res.componentes
        );
    }

    if !res.isolados.is_empty() {
        let nomes: Vec<&str> = res
            .isolados
            .iter()
            .map(|&id| nome_planeta(db, id))
            .collect();
        println!("Planetas fora de alcance: {}", nomes.join(", "));
    }

    if res.conexoes.is_empty() {
        println!("Nenhuma rota disponível dentro do alcance configurado.");
        return;
    }

    println!("\nLigações selecionadas:");
    for (i, c) in res.conexoes.iter().enumerate() {
        println!(
            "  [{:>2}] {} [{}] <---> {} [{}] | Custo: {:.2}",
            i + 1,
            nome_planeta(db, c.origem_id),
            c.origem_id,
            nome_planeta(db, c.destino_id),
            c.destino_id,
            c.distancia
        );
    }
    println!("----------------------------------------------\n");
}
