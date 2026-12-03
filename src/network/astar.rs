use petgraph::algo::astar;

use super::PlanetsNetwork;

impl PlanetsNetwork {
    // A* com heurística 0 equivale a Dijkstra
    pub fn menor_caminho(&self, origem_id: usize, destino_id: usize) -> Option<(f64, Vec<usize>)> {
        let &orig = self.map.get(&origem_id)?;
        let &dest = self.map.get(&destino_id)?;

        let (custo, caminho) = astar(
            &self.graph,
            orig,
            |n| n == dest,
            |e| e.weight().distance,
            |_| 0.0,
        )?;

        let ids = caminho.into_iter().map(|idx| self.graph[idx]).collect();
        Some((custo, ids))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{RotaInfo, planeta_com_coords};
    use super::*;
    use crate::models::Store;

    fn rede_teste() -> PlanetsNetwork {
        let mut store = Store::new();
        // Linha: A(0,0,0) --100-- B(100,0,0) --100-- C(200,0,0); D(1000,0,0) isolado
        store.insert(1, planeta_com_coords(1, "A", (0.0, 0.0, 0.0)));
        store.insert(2, planeta_com_coords(2, "B", (100.0, 0.0, 0.0)));
        store.insert(3, planeta_com_coords(3, "C", (200.0, 0.0, 0.0)));
        store.insert(4, planeta_com_coords(4, "D", (1000.0, 0.0, 0.0)));

        PlanetsNetwork::from_planets(&store, |p1, p2| {
            let d = p1.distancia_3d(p2);
            (d <= 150.0).then_some(RotaInfo {
                distance: d,
                capacity: 100.0,
            })
        })
    }

    #[test]
    fn menor_caminho_com_escala() {
        let net = rede_teste();
        let (custo, rota) = net
            .menor_caminho(1, 3)
            .expect("deveria existir rota A -> B -> C");
        assert!((custo - 200.0).abs() < 1e-9);
        assert_eq!(rota, vec![1, 2, 3]);
    }

    #[test]
    fn menor_caminho_mesmo_planeta() {
        let net = rede_teste();
        let (custo, rota) = net.menor_caminho(1, 1).expect("origem == destino é válido");
        assert!((custo - 0.0).abs() < 1e-9);
        assert_eq!(rota, vec![1]);
    }

    #[test]
    fn menor_caminho_sem_solucao_e_id_invalido() {
        let net = rede_teste();
        assert!(net.menor_caminho(1, 4).is_none());
        assert!(net.menor_caminho(1, 999).is_none());
        assert_eq!(net.grau(4), Some(0));
        assert_eq!(net.grau(2), Some(2));
    }
}
