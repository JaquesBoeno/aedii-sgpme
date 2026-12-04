use petgraph::unionfind::UnionFind;
use petgraph::visit::EdgeRef;

use super::PlanetsNetwork;

pub struct AnaliseRede {
    pub ciclos: usize,
    pub grau_medio: f64,
}

impl PlanetsNetwork {
    pub fn analisar_rede(&self, alcance_max: f64) -> AnaliseRede {
        let total = self.graph.node_count();
        if total == 0 {
            return AnaliseRede {
                ciclos: 0,
                grau_medio: 0.0,
            };
        }

        let mut uf = UnionFind::new(total);
        let mut arestas_viaveis = 0usize;
        let mut ciclos = 0usize;

        for edge in self.graph.edge_references() {
            if edge.weight().distance <= alcance_max {
                arestas_viaveis += 1;
                // retorna false se já existia uma conexão entre os vertices, então a nova conexão
                // forma um ciclo
                if !uf.union(edge.source().index(), edge.target().index()) {
                    ciclos += 1;
                }
            }
        }

        let grau_medio = (2.0 * arestas_viaveis as f64) / total as f64;

        AnaliseRede { ciclos, grau_medio }
    }
}
