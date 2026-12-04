use crate::{
    hash_loader::load_all_data,
    models::DataBase,
    network::{PlanetsNetwork, RotaInfo},
};

mod actions;
mod connections;
mod data_transfer;
mod dp;
mod element_kind;
mod greedy;
mod kosaraju;
mod list;
mod menu;
mod min_fuel;
mod network_analysis;
mod query;
mod route_planning;
mod search;
mod select_ship;
mod task_management;

pub async fn run() {
    println!("Iniciando sistema... Carregando base de dados...");

    let mut db = DataBase::new();

    if let Err(e) = load_all_data(&mut db).await {
        println!("Erro crítico ao carregar dados da API: {}", e);
        return;
    }

    let network = PlanetsNetwork::from_planets(&db.planets, |p1, p2| {
        let d = p1.distancia_3d(p2);
        RotaInfo {
            distance: d,
            capacity: 1000.0 / (1.0 + d * 0.67),
        }
    });

    println!("\nDados carregados com sucesso! Iniciando menu...\n");

    menu::menu(&mut db, &network);
}
