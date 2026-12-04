use petgraph::graph::{NodeIndex, UnGraph};

mod agm;
mod analysis;
mod astar;
mod kosaraju;
mod max_flow;
mod rota_info;

pub use agm::{AgmResultado, ConexaoAgm};
pub use analysis::AnaliseRede;
pub use kosaraju::{KosarajuResultado, SccGrupo, analisar_scc, rede_direcionada_planetas};
pub use max_flow::{ConexaoFluxo, FluxoResultado};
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
        F: FnMut(&Planeta, &Planeta) -> RotaInfo,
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

        // Percorre os nós e adiciona arestas entre todos os pares de planetas
        for a in 1..lista.len() {
            for b in 0..a {
                let rota = f(lista[a], lista[b]);
                assert!(!rota.distance.is_nan() && !rota.capacity.is_nan());
                graph.add_edge(nodes[a], nodes[b], rota);
            }
        }

        Self { graph, map }
    }

    pub fn grau(&self, planeta_id: usize) -> Option<usize> {
        let &idx = self.map.get(&planeta_id)?;
        Some(self.graph.neighbors(idx).count())
    }

    pub fn grau_com_alcance(&self, planeta_id: usize, alcance_max: f64) -> Option<usize> {
        let &idx = self.map.get(&planeta_id)?;
        let count = self
            .graph
            .edges(idx)
            .filter(|e| e.weight().distance <= alcance_max)
            .count();
        Some(count)
    }

    pub fn distancia_direta(&self, a_id: usize, b_id: usize) -> Option<f64> {
        let &idx_a = self.map.get(&a_id)?;
        let &idx_b = self.map.get(&b_id)?;
        let edge = self.graph.find_edge(idx_a, idx_b)?;
        Some(self.graph[edge].distance)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    fn rede_teste() -> PlanetsNetwork {
        let mut store = Store::new();
        // Linha: A(0,0,0) --100-- B(100,0,0) --100-- C(200,0,0); D(1000,0,0) isolado
        store.insert(1, planeta_com_coords(1, "A", (0.0, 0.0, 0.0)));
        store.insert(2, planeta_com_coords(2, "B", (100.0, 0.0, 0.0)));
        store.insert(3, planeta_com_coords(3, "C", (200.0, 0.0, 0.0)));
        store.insert(4, planeta_com_coords(4, "D", (1000.0, 0.0, 0.0)));

        PlanetsNetwork::from_planets(&store, |p1, p2| RotaInfo {
            distance: p1.distancia_3d(p2),
            capacity: 100.0,
        })
    }

    #[test]
    fn menor_caminho_com_escala() {
        let net = rede_teste();
        let (custo, rota) = net
            .menor_caminho(1, 3, 150.0)
            .expect("deveria existir rota A -> B -> C");
        assert!((custo - 200.0).abs() < 1e-9);
        assert_eq!(rota, vec![1, 2, 3]);
    }

    #[test]
    fn menor_caminho_mesmo_planeta() {
        let net = rede_teste();
        let (custo, rota) = net
            .menor_caminho(1, 1, 150.0)
            .expect("origem == destino é válido");
        assert!((custo - 0.0).abs() < 1e-9);
        assert_eq!(rota, vec![1]);
    }

    #[test]
    fn menor_caminho_sem_solucao_e_id_invalido() {
        let net = rede_teste();
        assert!(net.menor_caminho(1, 4, 150.0).is_none());
        assert!(net.menor_caminho(1, 999, 150.0).is_none());
        assert_eq!(net.grau_com_alcance(4, 150.0), Some(0));
        assert_eq!(net.grau_com_alcance(2, 150.0), Some(2));
    }
}
