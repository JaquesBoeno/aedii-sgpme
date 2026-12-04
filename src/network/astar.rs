use petgraph::{algo::astar, visit::EdgeFiltered};

use super::PlanetsNetwork;

impl PlanetsNetwork {
    // A* com heurística 0 equivale a Dijkstra
    pub fn menor_caminho(
        &self,
        origem_id: usize,
        destino_id: usize,
        alcance_max: f64,
    ) -> Option<(f64, Vec<usize>)> {
        let &orig = self.map.get(&origem_id)?;
        let &dest = self.map.get(&destino_id)?;

        let g_filtrado = EdgeFiltered::from_fn(&self.graph, |e| e.weight().distance <= alcance_max);

        let (custo, caminho) = astar(
            &g_filtrado,
            orig,
            |n| n == dest,
            |e| e.weight().distance,
            |_| 0.0,
        )?;

        let ids = caminho.into_iter().map(|idx| self.graph[idx]).collect();
        Some((custo, ids))
    }
}
