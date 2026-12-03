use petgraph::graph::{NodeIndex, UnGraph};

use crate::{
    data_structs::HashMap,
    models::{Planeta, Store},
};

pub struct RotaInfo {
    distance: f64,
    capacity: f64,
}

impl RotaInfo {
    pub fn new(distance: f64, capacity: f64) -> Self {
        Self { distance, capacity }
    }
}

pub struct PlanetsNetwork {
    graph: UnGraph<usize, RotaInfo>,
    map: HashMap<usize, NodeIndex<u32>>,
}

impl PlanetsNetwork {
    pub fn from_planets<F>(planets: &Store<Planeta>, mut f: F) -> Self
    where
        F: FnMut(&Planeta, &Planeta) -> Option<RotaInfo>,
    {
        let mut graph = UnGraph::new_undirected();
        let mut map = HashMap::new();

        // Pega todos planetas e ordena por id para ser determinisctio
        let mut lista: Vec<&Planeta> = planets.iter().map(|(_, p)| p).collect();
        lista.sort_by_key(|p| p.id);

        // Cria cada nó no petgraph e salva (planeta.id -> NodeIndex) no map, para recurper depois
        let mut nodes = Vec::with_capacity(lista.len());
        for p in &lista {
            let idx = graph.add_node(p.id);
            map.put(p.id, idx);
            nodes.push(idx);
        }

        // Percorre os nós e adiciona arestas apenas quando f retorna Some(RotaInfo)
        for a in 1..lista.len() {
            for b in 0..a {
                if let Some(rota) = f(lista[a], lista[b]) {
                    assert!(!rota.distance.is_nan() && !rota.capacity.is_nan());
                    graph.add_edge(nodes[a], nodes[b], rota);
                }
            }
        }

        Self { graph, map }
    }
}
