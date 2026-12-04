use crate::models::DataBase;
use crate::network::PlanetsNetwork;

pub fn run(db: &DataBase, net: &PlanetsNetwork) {
    let res = net.analisar_rede(db.alcance_frota());

    println!("\n--- ANÁLISE DA REDE ---");
    println!(
        "Frota: {} nave(s) (alcance máximo: {:.2})",
        db.frota.len(),
        db.alcance_frota()
    );
    println!("Ciclos independentes: {}", res.ciclos);
    println!("Grau médio: {:.2}", res.grau_medio);
    println!("-----------------------\n");
}
