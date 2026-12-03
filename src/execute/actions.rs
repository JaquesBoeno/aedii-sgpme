use strum::{EnumIter, EnumMessage};

#[derive(Debug, Clone, Copy, EnumIter, EnumMessage)]
pub enum Actions {
    #[strum(message = "Consultar (Por Id)")]
    Query,

    #[strum(message = "Buscar (Por Campo)")]
    Search,

    #[strum(message = "Listar (Por Criterio)")]
    List,

    #[strum(message = "Combustível Mínimo (Até um Planeta)")]
    MinFuel,

    #[strum(message = "Algoritmo Guloso")]
    AlgGuloso,

    #[strum(message = "Organizar Atividades/Tarefas")]
    TaskMan,

    #[strum(message = "Planejar Deslocamento (Menor Caminho)")]
    RoutePlan,

    #[strum(message = "Planejar Conexões (Rede HoloNet)")]
    Connections,

    #[strum(message = "Sair")]
    Exit,
}
