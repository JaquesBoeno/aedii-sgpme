use strum::{EnumIter, EnumMessage};

#[derive(Debug, Clone, Copy, EnumIter, EnumMessage)]
pub enum Actions {
    #[strum(message = "Consultar (Por Id)   ")]
    Query,

    #[strum(message = "Buscar (Por Campo)   ")]
    Search,

    #[strum(message = "Listar (Por Criterio)")]
    List,

    #[strum(message = "Combustível Mínimo   ")]
    MinFuel,

    #[strum(message = "Algoritmo Guloso     ")]
    AlgGuloso,

    #[strum(message = "Otimizar Frota (PD)  ")]
    OtimizarFrota,

    #[strum(message = "Organizar Atividades/Tarefas")]
    TaskMan,

    #[strum(message = "Selecionar Nave Atual")]
    SelectShip,

    #[strum(message = "Planejar Deslocamento")]
    RoutePlan,

    #[strum(message = "Planejar Conexões (Rede Espacial)")]
    Connections,

    #[strum(message = "MaxFlow Dados (Rede Espacial)")]
    DataTransfer,

    #[strum(message = "Analisar Rede Espacial")]
    NetworkAnalysis,

    #[strum(message = "Grupos Conectados (Kosaraju)")]
    Kosaraju,

    #[strum(message = "Sair")]
    Exit,
}
