use petgraph::algo::kosaraju_scc;
use petgraph::graph::DiGraph;
use petgraph::visit::EdgeRef;

use crate::models::{Planeta, Store};

pub struct SccGrupo {
    pub id: usize,
    pub planeta_ids: Vec<usize>,
}

pub struct KosarajuResultado {
    pub total_vertices: usize,
    pub grupos: Vec<SccGrupo>,
    pub relacoes: Vec<(usize, usize)>,
}

pub fn rede_direcionada_planetas(
    planets: &Store<Planeta>,
    alcance_salto: f64,
) -> DiGraph<usize, ()> {
    let mut lista: Vec<&Planeta> = planets.iter().map(|(_, p)| p).collect();
    lista.sort_by_key(|p| p.id);

    let mut grafo = DiGraph::with_capacity(lista.len(), 0);
    let nodes: Vec<_> = lista.iter().map(|p| grafo.add_node(p.id)).collect();

    for i in 0..lista.len() {
        // gravidade maior reduz o alcance efetivo de saída do planeta, para ter uma "aleatoriedade"
        // sobre A->B talvez não ter B->A, se não fica sem graça o grafo
        let gravidade = lista[i].gravity.unwrap_or(1.0).max(0.1);
        let alcance_efetivo = alcance_salto / gravidade;

        for j in 0..lista.len() {
            if i != j && lista[i].distancia_3d(lista[j]) <= alcance_efetivo {
                grafo.add_edge(nodes[i], nodes[j], ());
            }
        }
    }

    grafo
}

pub fn analisar_scc(grafo: &DiGraph<usize, ()>) -> KosarajuResultado {
    let mut comps = kosaraju_scc(grafo);
    for comp in &mut comps {
        comp.sort_by_key(|&idx| grafo[idx]);
    }
    comps.sort_by_key(|comp| comp.first().map_or(0, |&idx| grafo[idx]));

    let mut grupo_por_no = vec![0usize; grafo.node_count()];
    let grupos: Vec<SccGrupo> = comps
        .into_iter()
        .enumerate()
        .map(|(grupo_id, comp)| {
            let mut planeta_ids = Vec::with_capacity(comp.len());
            for idx in comp {
                grupo_por_no[idx.index()] = grupo_id;
                planeta_ids.push(grafo[idx]);
            }
            SccGrupo {
                id: grupo_id,
                planeta_ids,
            }
        })
        .collect();

    let mut relacoes = Vec::new();
    for edge in grafo.edge_references() {
        let orig = grupo_por_no[edge.source().index()];
        let dest = grupo_por_no[edge.target().index()];
        if orig != dest {
            relacoes.push((orig, dest));
        }
    }
    relacoes.sort_unstable();
    relacoes.dedup();

    KosarajuResultado {
        total_vertices: grafo.node_count(),
        grupos,
        relacoes,
    }
}
