use crate::models::DataBase;
use crate::network::PlanetsNetwork;

pub fn run(db: &DataBase, net: &PlanetsNetwork) {
    let res = net.analisar_rede(db.nave.alcance_salto);

    println!("\n--- ANÁLISE DA REDE ---");
    println!(
        "Nave: {} (alcance máximo: {:.2})",
        db.nave.name, db.nave.alcance_salto
    );
    println!("Ciclos independentes: {}", res.ciclos);
    println!("Grau médio: {:.2}", res.grau_medio);
    println!("-----------------------\n");
}
