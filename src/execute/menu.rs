use super::actions::Actions;
use super::{connections, greedy, list, min_fuel, query, route_planning, search, task_management};
use crate::models::DataBase;
use crate::network::PlanetsNetwork;
use crate::prompts::choice_prompt;

pub fn menu(db: &DataBase, network: &PlanetsNetwork) {
    loop {
        println!();

        match choice_prompt::<Actions>("Qual operação você deseja realizar?") {
            Actions::Query => query::run(db),
            Actions::Search => search::run(db),
            Actions::List => list::run(db),
            Actions::MinFuel => min_fuel::run(db),
            Actions::AlgGuloso => greedy::run(db),
            Actions::TaskMan => task_management::run(),
            Actions::RoutePlan => route_planning::run(db, network),
            Actions::Connections => connections::run(db, network),
            Actions::Exit => break,
        }
    }
}
