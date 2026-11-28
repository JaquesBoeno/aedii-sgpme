// retorna &V pra não precisar clonar valor na busca
pub trait PrefixSearch<V> {
    fn put(&mut self, key: &str, value: V) -> Option<V>;

    fn search(&self, key: &str) -> Option<&V>;

    fn prefix_search(&self, prefix: &str) -> Vec<(String, &V)>;
}

#[derive(Debug)]
struct Node<V> {
    // filhos ordenados por caractere; a ordem garante a saída lexicográfica
    children: Vec<(char, Node<V>)>,
    value: Option<V>,
}

impl<V> Default for Node<V> {
    fn default() -> Self {
        Self {
            children: Vec::new(),
            value: None,
        }
    }
}

impl<V> Node<V> {
    fn child(&self, ch: char) -> Option<&Node<V>> {
        self.children
            .binary_search_by_key(&ch, |(c, _)| *c)
            .ok()
            .map(|i| &self.children[i].1)
    }

    fn child_or_insert(&mut self, ch: char) -> &mut Node<V> {
        match self.children.binary_search_by_key(&ch, |(c, _)| *c) {
            Ok(i) => &mut self.children[i].1,
            Err(i) => {
                self.children.insert(i, (ch, Node::default()));
                &mut self.children[i].1
            }
        }
    }
}

#[derive(Debug)]
pub struct Trie<V> {
    root: Node<V>,
    len: usize,
}

impl<V> Default for Trie<V> {
    fn default() -> Self {
        Self {
            root: Node::default(),
            len: 0,
        }
    }
}

impl<V> Trie<V> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn node(&self, key: &str) -> Option<&Node<V>> {
        let mut current = &self.root;
        for ch in key.chars() {
            current = current.child(ch)?;
        }
        Some(current)
    }
}

impl<V> PrefixSearch<V> for Trie<V> {
    fn put(&mut self, key: &str, value: V) -> Option<V> {
        let mut current = &mut self.root;
        for ch in key.chars() {
            current = current.child_or_insert(ch);
        }

        let old = current.value.replace(value);
        if old.is_none() {
            self.len += 1;
        }
        old
    }

    fn search(&self, key: &str) -> Option<&V> {
        self.node(key).and_then(|n| n.value.as_ref())
    }

    fn prefix_search(&self, prefix: &str) -> Vec<(String, &V)> {
        let Some(start) = self.node(prefix) else {
            return Vec::new();
        };

        let mut result = Vec::new();
        let mut buffer = String::with_capacity(prefix.len() + 4);
        buffer.push_str(prefix);

        collect(start, &mut buffer, &mut result);

        result
    }
}

// desce a subárvore montando as chaves no buffer
fn collect<'a, V>(node: &'a Node<V>, buffer: &mut String, out: &mut Vec<(String, &'a V)>) {
    if let Some(value) = &node.value {
        out.push((buffer.clone(), value));
    }
    for (ch, child) in &node.children {
        buffer.push(*ch);
        collect(child, buffer, out);
        buffer.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insere_busca_e_prefixo() {
        let mut t = Trie::new();
        t.put("tatooine", 1);
        t.put("tatoo", 2);
        t.put("tat", 3);
        t.put("alderaan", 4);

        assert_eq!(t.search("tatooine"), Some(&1));
        assert_eq!(t.search("tatoo"), Some(&2));
        assert_eq!(t.search("tato"), None);
        assert_eq!(t.put("tat", 5), Some(3));
        assert_eq!(t.search("tat"), Some(&5));

        let encontrados = t.prefix_search("tat");
        let chaves: Vec<&str> = encontrados
            .iter()
            .map(|(chave, _)| chave.as_str())
            .collect();
        assert_eq!(chaves, vec!["tat", "tatoo", "tatooine"]);
        assert_eq!(t.prefix_search("").len(), 4);
        assert!(t.prefix_search("zz").is_empty());
    }
}
