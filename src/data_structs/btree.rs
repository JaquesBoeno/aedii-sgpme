use std::cmp::Ordering;

// retorna referência pra não precisar clonar valor nas buscas
pub trait RangeIndex<K: Ord, V> {
    fn put(&mut self, key: K, value: V) -> Option<V>;

    fn search(&self, key: &K) -> Option<&V>;

    fn interval_search(&self, min: &K, max: &K) -> Vec<(&K, &V)>;
}

#[derive(Debug)]
struct Node<K: Ord, V> {
    keys: Vec<K>,
    values: Vec<V>,
    children: Vec<Box<Node<K, V>>>,
    leaf: bool,
}

impl<K: Ord, V> Node<K, V> {
    fn new(leaf: bool) -> Self {
        Self {
            keys: Vec::new(),
            values: Vec::new(),
            children: Vec::new(),
            leaf,
        }
    }
}

// B-Tree com grau mínimo t (padrão t = 2, até 3 chaves por nó)
#[derive(Debug)]
pub struct BTree<K: Ord, V> {
    root: Option<Box<Node<K, V>>>,
    t: usize,
    len: usize,
}

impl<K: Ord, V> BTree<K, V> {
    pub fn new() -> Self {
        Self::with_t(2)
    }

    pub fn with_t(t: usize) -> Self {
        assert!(t >= 2, "grau mínimo da B-Tree deve ser >= 2");
        Self {
            root: None,
            t,
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }
}

impl<K: Ord, V> RangeIndex<K, V> for BTree<K, V> {
    fn put(&mut self, key: K, value: V) -> Option<V> {
        if self.root.is_none() {
            let mut n = Node::new(true);
            n.keys.push(key);
            n.values.push(value);
            self.root = Some(Box::new(n));
            self.len = 1;
            return None;
        }

        if self.root.as_ref().unwrap().keys.len() == 2 * self.t - 1 {
            self.split_root();
        }

        let old = insert_nonfull(self.root.as_mut().unwrap(), self.t, key, value);
        if old.is_none() {
            self.len += 1;
        }
        old
    }

    fn search(&self, key: &K) -> Option<&V> {
        let mut node = self.root.as_deref()?;
        loop {
            match node.keys.binary_search(key) {
                Ok(i) => return Some(&node.values[i]),
                Err(i) => {
                    if node.leaf {
                        return None;
                    }
                    node = node.children[i].as_ref();
                }
            }
        }
    }

    fn interval_search(&self, min: &K, max: &K) -> Vec<(&K, &V)> {
        if min > max {
            return Vec::new();
        }
        let mut out = Vec::new();
        if let Some(root) = self.root.as_deref() {
            collect_range(root, min, max, &mut out);
        }
        out
    }
}

impl<K: Ord, V> BTree<K, V> {
    // raiz cheia: divide e aumenta a altura em 1
    fn split_root(&mut self) {
        let mut y = self.root.take().unwrap();
        let y_is_leaf = y.leaf;

        let median_key = y.keys.remove(self.t - 1);
        let median_val = y.values.remove(self.t - 1);

        let mut z = Box::new(Node::new(y_is_leaf));
        z.keys = y.keys.split_off(self.t - 1);
        z.values = y.values.split_off(self.t - 1);
        if !y_is_leaf {
            z.children = y.children.split_off(self.t);
        }

        let mut new_root = Node::new(false);
        new_root.keys.push(median_key);
        new_root.values.push(median_val);
        new_root.children.push(y);
        new_root.children.push(z);

        self.root = Some(Box::new(new_root));
    }
}

// divide o filho cheio e sobe a mediana pro pai
fn split_child<K: Ord, V>(parent: &mut Node<K, V>, i: usize, t: usize) {
    let mut y = std::mem::replace(&mut parent.children[i], Box::new(Node::new(true)));
    let mut z = Box::new(Node::new(y.leaf));

    let median_key = y.keys.remove(t - 1);
    let median_val = y.values.remove(t - 1);

    z.keys = y.keys.split_off(t - 1);
    z.values = y.values.split_off(t - 1);
    if !y.leaf {
        z.children = y.children.split_off(t);
    }

    parent.keys.insert(i, median_key);
    parent.values.insert(i, median_val);
    parent.children[i] = y;
    parent.children.insert(i + 1, z);
}

// desce assumindo que o nó atual não tá cheio
fn insert_nonfull<K: Ord, V>(node: &mut Node<K, V>, t: usize, key: K, value: V) -> Option<V> {
    let i = node.keys.partition_point(|k| k < &key);

    if node.leaf {
        if i < node.keys.len() && node.keys[i] == key {
            return Some(std::mem::replace(&mut node.values[i], value));
        }
        node.keys.insert(i, key);
        node.values.insert(i, value);
        return None;
    }

    // chave já pode estar nesse nó interno
    if i < node.keys.len() && node.keys[i] == key {
        return Some(std::mem::replace(&mut node.values[i], value));
    }

    if node.children[i].keys.len() == 2 * t - 1 {
        split_child(node, i, t);
        match key.cmp(&node.keys[i]) {
            Ordering::Equal => Some(std::mem::replace(&mut node.values[i], value)),
            Ordering::Greater => insert_nonfull(node.children[i + 1].as_mut(), t, key, value),
            Ordering::Less => insert_nonfull(node.children[i].as_mut(), t, key, value),
        }
    } else {
        insert_nonfull(node.children[i].as_mut(), t, key, value)
    }
}

fn collect_range<'a, K: Ord, V>(
    node: &'a Node<K, V>,
    min: &K,
    max: &K,
    out: &mut Vec<(&'a K, &'a V)>,
) {
    if node.leaf {
        for j in 0..node.keys.len() {
            if node.keys[j] < *min {
                continue;
            }
            if node.keys[j] > *max {
                break;
            }
            out.push((&node.keys[j], &node.values[j]));
        }
        return;
    }

    for j in 0..node.keys.len() {
        // se passou de max, ainda pode ter chave válida no filho da esquerda
        if node.keys[j] > *max {
            collect_range(node.children[j].as_ref(), min, max, out);
            return;
        }

        collect_range(node.children[j].as_ref(), min, max, out);
        if node.keys[j] >= *min {
            out.push((&node.keys[j], &node.values[j]));
        }
    }
    collect_range(node.children[node.keys.len()].as_ref(), min, max, out);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insere_e_busca() {
        let mut b = BTree::new();
        b.put(1, "a");
        b.put(2, "b");
        assert_eq!(b.search(&1), Some(&"a"));
        assert_eq!(b.search(&3), None);
    }

    #[test]
    fn substitui_valor_existente() {
        let mut b = BTree::new();
        b.put(1, "a");
        assert_eq!(b.put(1, "z"), Some("a"));
        assert_eq!(b.search(&1), Some(&"z"));
        assert_eq!(b.len(), 1);
    }

    #[test]
    fn intervalo_basico() {
        let mut b = BTree::new();
        for i in 0..10 {
            b.put(i, i * 10);
        }
        let res = b.interval_search(&3, &7);
        let keys: Vec<i32> = res.iter().map(|(k, _)| **k).collect();
        assert_eq!(keys, vec![3, 4, 5, 6, 7]);
    }

    #[test]
    fn intervalo_sem_resultado() {
        let mut b = BTree::new();
        b.put(1, "a");
        assert!(b.interval_search(&5, &10).is_empty());
    }

    #[test]
    fn intervalo_invertido_vazio() {
        let mut b = BTree::new();
        b.put(1, "a");
        assert!(b.interval_search(&10, &1).is_empty());
    }

    #[test]
    fn limites_inclusivos() {
        let mut b = BTree::new();
        for i in 5..=10 {
            b.put(i, i);
        }
        let res = b.interval_search(&5, &10);
        assert_eq!(res.len(), 6);
        assert_eq!(res.first().unwrap().0, &5);
        assert_eq!(res.last().unwrap().0, &10);
    }

    #[test]
    fn muitas_insercoes_forcam_splits() {
        let mut b = BTree::new(); // t = 2
        for i in 0..1000 {
            b.put(i, i * 2);
        }
        assert_eq!(b.len(), 1000);
        for i in 0..1000 {
            assert_eq!(b.search(&i), Some(&(i * 2)));
        }
        let res = b.interval_search(&100, &199);
        assert_eq!(res.len(), 100);
        assert_eq!(res.first().unwrap().0, &100);
        assert_eq!(res.last().unwrap().0, &199);
    }

    #[test]
    fn grau_minimo_maior() {
        let mut b = BTree::with_t(4);
        for i in 0..500 {
            b.put(i, format!("v{i}"));
        }
        assert_eq!(b.len(), 500);
        assert_eq!(b.search(&250), Some(&"v250".to_string()));
    }

    #[test]
    fn arvore_vazia() {
        let b: BTree<i32, i32> = BTree::new();
        assert!(b.is_empty());
        assert_eq!(b.search(&1), None);
        assert!(b.interval_search(&0, &100).is_empty());
    }
}
