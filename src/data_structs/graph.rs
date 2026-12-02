pub struct Graph {
    relations: Box<[f64]>,
    n_node: usize,
}

pub struct Edges<'a> {
    graph: &'a Graph,
    current: usize,
}

pub struct EdgesOf<'a> {
    graph: &'a Graph,
    node: usize,
    current: usize,
}

impl Graph {
    pub fn from_fn<F>(n: usize, mut f: F) -> Self
    where
        F: FnMut(usize, usize) -> f64,
    {
        // n.saturating_sub faz com que se n = 0 então n - 1 = 0;
        // n * (n - 1) / 2 é a quantidade de arestas em um grafo não direcionado onde não
        // guardamos A -> A, isso vem diretamnte de algumas manipulações algebricas simples.

        let total = n.saturating_sub(1) * n / 2;

        let mut edges_vec = Vec::with_capacity(total);

        for a in 1..n {
            for b in 0..a {
                let val = f(b, a);

                assert!(!val.is_nan(), "peso da aresta não pode ser NaN");

                edges_vec.push(val);
            }
        }

        Self {
            relations: edges_vec.into_boxed_slice(),
            n_node: n,
        }
    }

    pub fn get(&self, a: usize, b: usize) -> f64 {
        assert!(a < self.n_node && b < self.n_node, "vértice inválido");

        if a == b {
            return 0f64;
        }

        self.relations[calc_index(a, b)]
    }

    pub fn len(&self) -> usize {
        self.n_node
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn edges(&self) -> Edges<'_> {
        Edges {
            graph: self,
            current: 0,
        }
    }

    pub fn edges_of(&self, a: usize) -> EdgesOf<'_> {
        assert!(a < self.n_node, "vértice invalido");

        EdgesOf {
            graph: self,
            node: a,
            current: 0,
        }
    }
}

impl Iterator for Edges<'_> {
    type Item = (usize, usize, f64);

    fn next(&mut self) -> Option<Self::Item> {
        let c = self.current;

        if c < self.graph.relations.len() {
            let (a, b) = idx2nodes(self.current);
            self.current += 1;
            Some((a, b, self.graph.relations[c]))
        } else {
            None
        }
    }
}

impl Iterator for EdgesOf<'_> {
    type Item = (usize, f64);

    fn next(&mut self) -> Option<Self::Item> {
        while self.current == self.node {
            self.current += 1;
        }

        let b = self.current;

        if b < self.graph.n_node {
            self.current += 1;
            Some((b, self.graph.relations[calc_index(self.node, b)]))
        } else {
            None
        }
    }
}

fn calc_index(a: usize, b: usize) -> usize {
    let (l, c) = if a > b { (a, b) } else { (b, a) };

    l * (l - 1) / 2 + c
}

fn idx2nodes(idx: usize) -> (usize, usize) {
    let l = (1 + (1 + 8 * idx).isqrt()) / 2;
    let c = idx - l * (l - 1) / 2;
    (l, c)
}
