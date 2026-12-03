use std::num::ParseIntError;
use std::str::FromStr;

use petgraph::algo::toposort;
use petgraph::graph::{DiGraph, NodeIndex};

use strum::{EnumIter, EnumMessage};

use crate::prompts;

#[derive(Debug, Clone, Copy, EnumIter, EnumMessage)]
enum Yn {
    #[strum(message = "Não")]
    No,

    #[strum(message = "Sim")]
    Yes,
}

#[derive(Debug)]
pub struct Task {
    pub id: usize,
    pub name: String,
    pub deps: Vec<usize>,
}

/// Lista de IDs separados por espaço e/ou vírgula (vazio = nenhum), sem repetições.
#[derive(Debug)]
struct DepIds(Vec<usize>);

impl FromStr for DepIds {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut ids = Vec::new();
        for part in s
            .split(|c: char| c.is_whitespace() || c == ',')
            .filter(|part| !part.is_empty())
        {
            let id = part.parse::<usize>()?;
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        Ok(DepIds(ids))
    }
}

fn resolver_ordem(tasks: &[Task]) -> Result<Vec<&Task>, String> {
    let mut graph = DiGraph::<&Task, ()>::with_capacity(tasks.len(), 0);

    // 1) Adiciona todos os nós (o índice no Vec corresponde ao task.id)
    let nodes: Vec<NodeIndex> = tasks.iter().map(|task| graph.add_node(task)).collect();

    // 2) Adiciona arestas: dependência -> tarefa
    for task in tasks {
        let to = nodes[task.id];
        for &dep_id in &task.deps {
            let Some(&from) = nodes.get(dep_id) else {
                return Err(format!(
                    "Tarefa [{}] '{}' depende do ID {dep_id}, que não existe.",
                    task.id, task.name
                ));
            };
            graph.add_edge(from, to, ());
        }
    }

    // 3) Ordenação topológica (retorna Err se houver ciclo)
    match toposort(&graph, None) {
        Ok(order) => Ok(order.into_iter().map(|idx| graph[idx]).collect()),
        Err(cycle) => {
            let task = graph[cycle.node_id()];
            Err(format!(
                "Dependência cíclica detectada envolvendo a tarefa [{}] '{}'.",
                task.id, task.name
            ))
        }
    }
}

pub fn run() {
    let tasks_vec = io();
    if tasks_vec.is_empty() {
        println!("Nenhuma tarefa cadastrada.");
        return;
    }

    let ordem = resolver_ordem(&tasks_vec);
    match ordem {
        Ok(tasks_sort) => {
            for t in tasks_sort {
                print!("{} -> ", t.name);
            }
        }
        Err(e) => eprint!("{e}"),
    }
}

fn io() -> Vec<Task> {
    let mut tasks_vec: Vec<Task> = Vec::new();

    loop {
        let msg = if tasks_vec.is_empty() {
            "Deseja adicionar uma tarefa?"
        } else {
            "Deseja adicionar mais uma tarefa?"
        };

        match prompts::choice_prompt::<Yn>(msg) {
            Yn::No => break,
            Yn::Yes => {
                let id = tasks_vec.len();
                println!("Cadastrando tarefa (ID {id}):");

                let name = loop {
                    let input = prompts::prompt::<String>("Digite o nome da tarefa:");
                    if input.is_empty() {
                        println!("O nome da tarefa não pode ser vazio. Tente novamente.");
                        continue;
                    }
                    break input;
                };

                if !tasks_vec.is_empty() {
                    println!("Tarefas já cadastradas:");
                    for task in &tasks_vec {
                        println!("  [{}] {}", task.id, task.name);
                    }
                }

                let deps = loop {
                    let DepIds(deps) = prompts::prompt::<DepIds>(
                        "Digite os IDs das tarefas das quais ela depende (separados por espaço ou vírgula, ou deixe em branco se não houver):",
                    );
                    if deps.contains(&id) {
                        println!(
                            "Uma tarefa não pode depender de si mesma (ID {id}). Tente novamente."
                        );
                        continue;
                    }
                    break deps;
                };

                println!("Tarefa [{id}] '{name}' adicionada.\n");
                tasks_vec.push(Task { id, name, deps });
            }
        }
    }

    tasks_vec
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> Result<Vec<usize>, ParseIntError> {
        s.parse::<DepIds>().map(|d| d.0)
    }

    #[test]
    fn vazio() {
        assert_eq!(parse("").unwrap(), Vec::<usize>::new());
        assert_eq!(parse("   ").unwrap(), Vec::<usize>::new());
    }

    #[test]
    fn separadores() {
        assert_eq!(parse("0 1 2").unwrap(), vec![0, 1, 2]);
        assert_eq!(parse("0,1,2").unwrap(), vec![0, 1, 2]);
        assert_eq!(parse("0, 1  2,").unwrap(), vec![0, 1, 2]);
    }

    #[test]
    fn duplicados() {
        assert_eq!(parse("1 2 1 0 2").unwrap(), vec![1, 2, 0]);
    }

    #[test]
    fn invalidos() {
        assert!(parse("1 abc 2").is_err());
        assert!(parse("-1").is_err());
    }
}
