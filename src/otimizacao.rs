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

impl Plano {
    pub fn naves(&self, naves: &Store<Nave>) -> Vec<Nave> {
        self.itens
            .iter()
            .filter_map(|item| naves.get_by_id(item.id).cloned())
            .collect()
    }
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

    // mochila 0/1 de múltipla escolha: no máx. uma nave por classe, com orçamento e tripulação
    pub fn planejar(&self, orcamento: u64, tripulacao: u32) -> Option<Plano> {
        let orcamento_unidades = (orcamento / CREDITO_UNIDADE) as usize;
        let tripulacao_limite = tripulacao as usize;

        if orcamento_unidades > MAX_ORCAMENTO_UNIDADES || tripulacao_limite > MAX_TRIPULACAO {
            return None;
        }

        let grupos: Vec<&Grupo> = self
            .grupos
            .iter()
            .filter(|grupo| {
                grupo.naves.iter().any(|nave| {
                    nave.custo_unidades <= orcamento_unidades
                        && nave.tripulacao as usize <= tripulacao_limite
                        && nave.beneficio > 0
                })
            })
            .collect();

        if grupos.is_empty() {
            return None;
        }

        let largura = tripulacao_limite + 1;
        let tamanho = (orcamento_unidades + 1) * largura;
        let indice = |b: usize, c: usize| b * largura + c;

        let mut anterior = vec![0u64; tamanho];
        let mut escolha = vec![u32::MAX; (grupos.len() + 1) * tamanho];

        for (g, grupo) in grupos.iter().enumerate() {
            let mut atual = vec![0u64; tamanho];
            let base = (g + 1) * tamanho;

            for b in 0..=orcamento_unidades {
                for c in 0..=tripulacao_limite {
                    let mut melhor = anterior[indice(b, c)];
                    let mut melhor_item = u32::MAX;

                    for (i, nave) in grupo.naves.iter().enumerate() {
                        if nave.custo_unidades <= b && nave.tripulacao as usize <= c {
                            let valor = anterior
                                [indice(b - nave.custo_unidades, c - nave.tripulacao as usize)]
                            .saturating_add(nave.beneficio);
                            if valor > melhor {
                                melhor = valor;
                                melhor_item = i as u32;
                            }
                        }
                    }

                    atual[indice(b, c)] = melhor;
                    escolha[base + indice(b, c)] = melhor_item;
                }
            }

            anterior = atual;
        }

        let beneficio_total = anterior[indice(orcamento_unidades, tripulacao_limite)];
        if beneficio_total == 0 {
            return None;
        }

        let mut itens = Vec::new();
        let (mut b, mut c) = (orcamento_unidades, tripulacao_limite);

        for g in (1..=grupos.len()).rev() {
            let item = escolha[g * tamanho + indice(b, c)];
            if item == u32::MAX {
                continue;
            }

            let nave = grupos[g - 1].naves[item as usize].clone();
            b -= nave.custo_unidades;
            c -= nave.tripulacao as usize;
            itens.push(nave);
        }

        if itens.is_empty() {
            return None;
        }
        itens.reverse();

        Some(Plano {
            custo_total: itens.iter().map(|nave| nave.custo).sum(),
            tripulacao_total: itens
                .iter()
                .fold(0u32, |total, nave| total.saturating_add(nave.tripulacao)),
            beneficio_total: itens.iter().map(|nave| nave.beneficio).sum(),
            itens,
            orcamento,
            tripulacao_limite: tripulacao,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cand(id: usize, classe: &str, unidades: u64, tripulacao: u32, beneficio: u64) -> Candidato {
        Candidato {
            id,
            nome: format!("nave {id}"),
            classe: classe.to_string(),
            custo: unidades * CREDITO_UNIDADE,
            custo_unidades: unidades as usize,
            tripulacao,
            beneficio,
        }
    }

    fn frota(grupos: Vec<Grupo>) -> Frota {
        Frota { grupos }
    }

    #[test]
    fn otimo_global_ignora_guloso() {
        let frota = frota(vec![
            Grupo {
                classe: "A".to_string(),
                naves: vec![cand(1, "A", 6, 1, 30)],
            },
            Grupo {
                classe: "B".to_string(),
                naves: vec![cand(2, "B", 5, 1, 20)],
            },
            Grupo {
                classe: "C".to_string(),
                naves: vec![cand(3, "C", 5, 1, 20)],
            },
        ]);

        let plano = frota.planejar(10 * CREDITO_UNIDADE, 10).unwrap();

        assert_eq!(plano.beneficio_total, 40);
        assert_eq!(plano.custo_total, 10 * CREDITO_UNIDADE);
        assert_eq!(plano.tripulacao_total, 2);
        assert_eq!(plano.itens.len(), 2);
    }

    #[test]
    fn respeita_classe_e_caixa() {
        let mut store = Store::new();
        store.insert(
            1,
            Nave {
                id: 1,
                name: "A".to_string(),
                starship_class: "Starfighter".to_string(),
                cost_in_credits: Some(5 * CREDITO_UNIDADE),
                crew: Some(1),
                cargo_capacity: Some(10),
                ..Nave::default()
            },
        );
        store.insert(
            2,
            Nave {
                id: 2,
                name: "B".to_string(),
                starship_class: "starfighter".to_string(),
                cost_in_credits: Some(6 * CREDITO_UNIDADE),
                crew: Some(1),
                cargo_capacity: Some(20),
                ..Nave::default()
            },
        );

        let frota = Frota::from_store(&store);
        assert_eq!(frota.grupos().len(), 1);

        let plano = frota.planejar(20 * CREDITO_UNIDADE, 2).unwrap();
        assert_eq!(plano.itens.len(), 1);
        assert_eq!(plano.beneficio_total, 20);
    }

    #[test]
    fn sem_solucao() {
        let frota = frota(vec![Grupo {
            classe: "A".to_string(),
            naves: vec![cand(1, "A", 5, 1, 10)],
        }]);

        assert!(frota.planejar(CREDITO_UNIDADE, 10).is_none());
        assert!(frota.planejar(10 * CREDITO_UNIDADE, 0).is_none());
        assert!(frota.planejar(0, 10).is_none());
    }

    fn bruto(grupos: &[Vec<(usize, usize, u64)>], g: usize, b: usize, c: usize) -> u64 {
        if g == grupos.len() {
            return 0;
        }

        let mut melhor = bruto(grupos, g + 1, b, c);
        for &(custo, tripulacao, beneficio) in &grupos[g] {
            if custo <= b && tripulacao <= c {
                melhor = melhor.max(beneficio + bruto(grupos, g + 1, b - custo, c - tripulacao));
            }
        }
        melhor
    }

    #[test]
    fn concorda_com_forca_bruta() {
        let mut grupos = Vec::new();
        let mut dados = Vec::new();

        for g in 0..8 {
            let mut naves = Vec::new();
            let mut valores = Vec::new();
            for i in 0..3 {
                let custo = 1 + (g * 3 + i) % 7;
                let tripulacao = 1 + (g * 5 + i) % 5;
                let beneficio = 5 + (g * 7 + i * 3) % 20;
                naves.push(cand(
                    g * 3 + i + 1,
                    &format!("classe {g}"),
                    custo as u64,
                    tripulacao as u32,
                    beneficio as u64,
                ));
                valores.push((custo, tripulacao, beneficio as u64));
            }
            grupos.push(Grupo {
                classe: format!("classe {g}"),
                naves,
            });
            dados.push(valores);
        }

        let frota = frota(grupos);
        let esperado = bruto(&dados, 0, 30, 12);
        let plano = frota.planejar(30 * CREDITO_UNIDADE, 12).unwrap();

        assert_eq!(plano.beneficio_total, esperado);
    }

    #[test]
    fn plano_resolve_naves_por_id() {
        let mut store = Store::new();
        store.insert(
            1,
            Nave {
                id: 1,
                name: "A".to_string(),
                ..Nave::default()
            },
        );
        store.insert(
            2,
            Nave {
                id: 2,
                name: "B".to_string(),
                ..Nave::default()
            },
        );

        let plano = Plano {
            itens: vec![cand(1, "A", 1, 1, 10), cand(2, "B", 1, 1, 10)],
            custo_total: 2 * CREDITO_UNIDADE,
            tripulacao_total: 2,
            beneficio_total: 20,
            orcamento: 10 * CREDITO_UNIDADE,
            tripulacao_limite: 10,
        };

        let naves = plano.naves(&store);
        assert_eq!(naves.len(), 2);
        assert_eq!(naves[0].id, 1);
        assert_eq!(naves[1].id, 2);
    }
}
