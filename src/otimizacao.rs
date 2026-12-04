use crate::models::{Nave, Store};

// créditos viram unidades de 1 milhão para a tabela da PD caber na memória
pub const CREDITO_UNIDADE: u64 = 1_000_000;
pub const MAX_ORCAMENTO_UNIDADES: usize = 1_000;
pub const MAX_TRIPULACAO: usize = 600;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidato {
    pub id: usize,
    pub nome: String,
    pub classe: String,
    pub custo: u64,
    pub custo_unidades: usize,
    pub tripulacao: u32,
    pub beneficio: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grupo {
    pub classe: String,
    pub naves: Vec<Candidato>,
}

#[derive(Debug, Clone, Default)]
pub struct Frota {
    grupos: Vec<Grupo>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plano {
    pub itens: Vec<Candidato>,
    pub custo_total: u64,
    pub tripulacao_total: u32,
    pub beneficio_total: u64,
    pub orcamento: u64,
    pub tripulacao_limite: u32,
}

impl Frota {
    pub fn from_store(naves: &Store<Nave>) -> Self {
        let mut ordenadas: Vec<&Nave> = naves.iter().map(|(_, nave)| nave).collect();
        ordenadas.sort_by_key(|nave| nave.id);

        let mut grupos: Vec<Grupo> = Vec::new();
        for nave in ordenadas {
            let Some(custo) = nave.cost_in_credits else {
                continue;
            };
            let Some(tripulacao) = nave.crew else {
                continue;
            };

            let beneficio = nave
                .cargo_capacity
                .unwrap_or(0)
                .saturating_add(nave.passengers.unwrap_or(0) as u64);
            if beneficio == 0 {
                continue;
            }

            let classe = if nave.starship_class.trim().is_empty() {
                "Sem classe".to_string()
            } else {
                nave.starship_class.clone()
            };
            let candidato = Candidato {
                id: nave.id,
                nome: nave.name.clone(),
                classe: classe.clone(),
                custo,
                custo_unidades: custo.div_ceil(CREDITO_UNIDADE) as usize,
                tripulacao,
                beneficio,
            };

            match grupos
                .iter_mut()
                .find(|g| g.classe.eq_ignore_ascii_case(&classe))
            {
                Some(grupo) => grupo.naves.push(candidato),
                None => grupos.push(Grupo {
                    classe,
                    naves: vec![candidato],
                }),
            }
        }

        grupos.sort_by(|a, b| a.classe.cmp(&b.classe));
        for grupo in &mut grupos {
            grupo.naves.sort_by_key(|nave| nave.id);
        }

        Self { grupos }
    }

    pub fn grupos(&self) -> &[Grupo] {
        &self.grupos
    }

    pub fn is_empty(&self) -> bool {
        self.grupos.is_empty()
    }
}
