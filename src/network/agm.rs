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

#[cfg(test)]
mod tests {
    use super::super::{RotaInfo, planeta_com_coords};
    use super::*;
    use crate::models::Store;

    #[test]
    fn agm_escolhe_menores_arestas_e_detecta_isolado() {
        let mut store = Store::new();
        // Triângulo A(0,0,0), B(30,0,0), C(0,40,0) com lados 30, 40, 50 + D(500,0,0) isolado
        store.insert(1, planeta_com_coords(1, "A", (0.0, 0.0, 0.0)));
        store.insert(2, planeta_com_coords(2, "B", (30.0, 0.0, 0.0)));
        store.insert(3, planeta_com_coords(3, "C", (0.0, 40.0, 0.0)));
        store.insert(4, planeta_com_coords(4, "D", (500.0, 0.0, 0.0)));

        let net = PlanetsNetwork::from_planets(&store, |p1, p2| {
            let d = p1.distancia_3d(p2);
            (d <= 100.0).then_some(RotaInfo {
                distance: d,
                capacity: 100.0,
            })
        });

        let res = net.agm();
        assert_eq!(res.total_planetas, 4);
        assert_eq!(res.componentes, 2);
        assert_eq!(res.conexoes.len(), 2);
        assert!((res.custo_total - 70.0).abs() < 1e-9);
        assert!((res.custo_malha_completa - 120.0).abs() < 1e-9);
        assert_eq!(res.isolados, vec![4]);
    }
}
