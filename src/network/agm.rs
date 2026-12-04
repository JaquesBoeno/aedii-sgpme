use petgraph::algo::{connected_components, min_spanning_tree};
use petgraph::data::Element;
use petgraph::graph::NodeIndex;

use super::PlanetsNetwork;

pub struct ConexaoAgm {
    pub origem_id: usize,
    pub destino_id: usize,
    pub distancia: f64,
}

pub struct AgmResultado {
    pub total_planetas: usize,
    pub componentes: usize,
    pub custo_total: f64,
    pub custo_malha_completa: f64,
    pub conexoes: Vec<ConexaoAgm>,
    pub isolados: Vec<usize>,
}

impl PlanetsNetwork {
    pub fn agm(&self) -> AgmResultado {
        let custo_malha_completa: f64 = self.graph.edge_weights().map(|r| r.distance).sum();

        let mut custo_total = 0.0;
        let mut conexoes = Vec::new();

        for elem in min_spanning_tree(&self.graph) {
            if let Element::Edge {
                source,
                target,
                weight,
            } = elem
            {
                custo_total += weight.distance;
                conexoes.push(ConexaoAgm {
                    origem_id: self.graph[NodeIndex::new(source)],
                    destino_id: self.graph[NodeIndex::new(target)],
                    distancia: weight.distance,
                });
            }
        }

        let isolados = self
            .graph
            .node_indices()
            .filter(|&idx| self.graph.neighbors(idx).count() == 0)
            .map(|idx| self.graph[idx])
            .collect();

        AgmResultado {
            total_planetas: self.graph.node_count(),
            componentes: connected_components(&self.graph),
            custo_total,
            custo_malha_completa,
            conexoes,
            isolados,
        }
    }
}
