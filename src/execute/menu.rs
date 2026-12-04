use super::actions::Actions;
use super::{
    connections, data_transfer, dp, greedy, kosaraju, list, min_fuel, network_analysis, query,
    route_planning, search, select_ship, task_management,
};
use crate::models::DataBase;
use crate::network::PlanetsNetwork;
use crate::prompts::choice_prompt;

pub fn menu(db: &mut DataBase, network: &PlanetsNetwork) {
    loop {
        println!(
            "\nFrota atual: {} nave(s) | Alcance máximo de salto: {:.2}",
            db.frota.len(),
            db.alcance_frota()
        );

        match choice_prompt::<Actions>("Qual operação você deseja realizar?") {
            Actions::Query => query::run(db),
            Actions::Search => search::run(db),
            Actions::List => list::run(db),
            Actions::MinFuel => min_fuel::run(db),
            Actions::AlgGuloso => greedy::run(db),
            Actions::OtimizarFrota => dp::run(db),
            Actions::TaskMan => task_management::run(),
            Actions::SelectShip => select_ship::run(db),
            Actions::RoutePlan => route_planning::run(db, network),
            Actions::Connections => connections::run(db, network),
            Actions::DataTransfer => data_transfer::run(db, network),
            Actions::NetworkAnalysis => network_analysis::run(db, network),
            Actions::Kosaraju => kosaraju::run(db),
            Actions::Exit => break,
        }
    }
}
