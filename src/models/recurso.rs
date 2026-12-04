use serde::de::DeserializeOwned;

// a api segue um padrão de url; a struct só precisa do caminho
pub trait Recurso: DeserializeOwned {
    const CAMINHO: &'static str;
}

pub trait Entity {
    fn name(&self) -> &str;
    fn id(&self) -> usize;
}
