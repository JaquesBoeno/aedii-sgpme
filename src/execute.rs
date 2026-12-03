use crate::{
    hash_loader::load_all_data,
    models::DataBase,
    network::{PlanetsNetwork, RotaInfo},
};

mod actions;
mod connections;
mod element_kind;
mod greedy;
mod list;
mod menu;
mod min_fuel;
mod query;
mod route_planning;
mod search;
mod task_management;

const RAIO_SALTO_MAXIMO: f64 = 342.67;

pub async fn run() {
    println!("Iniciando sistema... Carregando base de dados...");

    let mut db = DataBase::new();

    if let Err(e) = load_all_data(&mut db).await {
        println!("Erro crítico ao carregar dados da API: {}", e);
        return;
    }

    let network = PlanetsNetwork::from_planets(&db.planets, |p1, p2| {
        let d = p1.distancia_3d(p2);
        (d <= RAIO_SALTO_MAXIMO).then_some(RotaInfo {
            distance: d,
            capacity: 1000.0 / (1.0 + d * 0.67),
        })
    });

    println!("\nDados carregados com sucesso! Iniciando menu...\n");

    menu::menu(&db, &network);
}
