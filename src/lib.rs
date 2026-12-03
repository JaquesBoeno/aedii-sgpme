pub mod data_structs {
    pub mod btree;
    pub mod graph;
    pub mod hashmap;
    pub mod trie;

    pub use btree::BTree;
    pub use graph::Graph;
    pub use hashmap::HashMap;
    pub use trie::Trie;
}
pub mod execute;
pub mod hash_loader;
pub mod missao;
pub mod models;
pub mod network;
pub mod prompts;
pub mod rest_client;
