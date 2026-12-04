use petgraph::algo::ford_fulkerson;
use petgraph::graph::DiGraph;
use petgraph::visit::EdgeRef;

use super::PlanetsNetwork;

pub struct ConexaoFluxo {
    pub origem_id: usize,
    pub destino_id: usize,
    pub fluxo: f64,
    pub capacidade: f64,
}

pub struct FluxoResultado {
    pub origem_id: usize,
    pub destino_id: usize,
    pub fluxo_maximo: f64,
    pub top_conexoes: Vec<ConexaoFluxo>,
    pub gargalos: Vec<ConexaoFluxo>,
}

impl PlanetsNetwork {
    pub fn fluxo_maximo(&self, origem_id: usize, destino_id: usize) -> Option<FluxoResultado> {
        let &orig = self.map.get(&origem_id)?;
        let &dest = self.map.get(&destino_id)?;

        if origem_id == destino_id {
            return None;
        }

        // Converte o grafo não direcionado em direcionado com arestas nos dois sentidos
        let mut digraph = DiGraph::<usize, f64>::with_capacity(
            self.graph.node_count(),
            self.graph.edge_count() * 2,
        );
        let nodes: Vec<_> = self
            .graph
            .node_weights()
            .map(|&id| digraph.add_node(id))
            .collect();

        for edge in self.graph.edge_references() {
            let u = nodes[edge.source().index()];
            let v = nodes[edge.target().index()];
            let cap = edge.weight().capacity;
            digraph.add_edge(u, v, cap);
            digraph.add_edge(v, u, cap);
        }

        let (fluxo_maximo, edge_flows) =
            ford_fulkerson(&digraph, nodes[orig.index()], nodes[dest.index()]);

        let mut ativas: Vec<ConexaoFluxo> = digraph
            .edge_references()
            .filter_map(|e| {
                let fluxo = edge_flows[e.id().index()];
                if fluxo > 0.0 {
                    Some(ConexaoFluxo {
                        origem_id: digraph[e.source()],
                        destino_id: digraph[e.target()],
                        fluxo,
                        capacidade: *e.weight(),
                    })
                } else {
                    None
                }
            })
            .collect();

        ativas.sort_by(|a, b| b.fluxo.total_cmp(&a.fluxo));

        let mut gargalos: Vec<ConexaoFluxo> = ativas
            .iter()
            .filter(|c| (c.fluxo - c.capacidade).abs() < 1e-6)
            .map(|c| ConexaoFluxo {
                origem_id: c.origem_id,
                destino_id: c.destino_id,
                fluxo: c.fluxo,
                capacidade: c.capacidade,
            })
            .collect();

        gargalos.sort_by(|a, b| a.capacidade.total_cmp(&b.capacidade));
        gargalos.truncate(10);

        ativas.truncate(10);

        Some(FluxoResultado {
            origem_id,
            destino_id,
            fluxo_maximo,
            top_conexoes: ativas,
            gargalos,
        })
    }
}
