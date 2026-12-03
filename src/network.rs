use petgraph::graph::{NodeIndex, UnGraph};

mod agm;
mod astar;
mod rota_info;

pub use agm::{AgmResultado, ConexaoAgm};
pub use rota_info::RotaInfo;

use crate::{
    data_structs::HashMap,
    models::{Planeta, Store},
};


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

    pub fn grau(&self, planeta_id: usize) -> Option<usize> {
        let &idx = self.map.get(&planeta_id)?;
        Some(self.graph.neighbors(idx).count())
    }

    pub fn distancia_direta(&self, a_id: usize, b_id: usize) -> Option<f64> {
        let &idx_a = self.map.get(&a_id)?;
        let &idx_b = self.map.get(&b_id)?;
        let edge = self.graph.find_edge(idx_a, idx_b)?;
        Some(self.graph[edge].distance)
    }
}

#[cfg(test)]
fn planeta_com_coords(id: usize, name: &str, coords: (f64, f64, f64)) -> Planeta {
    Planeta {
        id,
        name: name.to_string(),
        rotation_period: None,
        orbital_period: None,
        diameter: None,
        climate: Vec::new(),
        gravity: None,
        terrain: Vec::new(),
        surface_water: None,
        population: None,
        resident_ids: Vec::new(),
        film_ids: Vec::new(),
        url: String::new(),
        coords,
    }
}
