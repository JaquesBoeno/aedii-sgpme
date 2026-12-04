use strum::{EnumIter, EnumMessage};

use crate::models::DataBase;
use crate::otimizacao::{CREDITO_UNIDADE, Frota, MAX_ORCAMENTO_UNIDADES, MAX_TRIPULACAO};
use crate::prompts::{choice_prompt, prompt};

#[derive(Debug, Clone, Copy, EnumIter, EnumMessage)]
enum Cenario {
    #[strum(message = "Pequeno (200 mi / 100)")]
    Pequeno,

    #[strum(message = "Médio (500 mi / 300)")]
    Medio,

    #[strum(message = "Grande (1 bi / 600)")]
    Grande,

    #[strum(message = "Personalizado")]
    Personalizado,
}

#[derive(Debug, Clone, Copy, EnumIter, EnumMessage)]
enum Confirmar {
    #[strum(message = "Sim")]
    Sim,

    #[strum(message = "Não")]
    Nao,
}

pub fn run(db: &mut DataBase) {
    println!("\n--- PLANEJAMENTO DE FROTA (PROGRAMAÇÃO DINÂMICA) ---");

    let frota = Frota::from_store(&db.starships);
    if frota.is_empty() {
        println!("Nenhuma nave com custo, tripulação e capacidade utilizáveis.");
        return;
    }

    println!(
        "Naves consideradas: {} classes, {} candidatas",
        frota.grupos().len(),
        frota.grupos().iter().map(|g| g.naves.len()).sum::<usize>()
    );

    let cenario = choice_prompt::<Cenario>("Escolha o cenário de recursos:");
    let (orcamento, tripulacao) = match cenario {
        Cenario::Pequeno => (200 * CREDITO_UNIDADE, 100),
        Cenario::Medio => (500 * CREDITO_UNIDADE, 300),
        Cenario::Grande => (CREDITO_UNIDADE * 1_000, 600),
        Cenario::Personalizado => ler_limites(),
    };

    match frota.planejar(orcamento, tripulacao) {
        None => {
            println!("\nNenhuma combinação viável para esses limites.");
        }
        Some(plano) => {
            let unidades: usize = plano.itens.iter().map(|nave| nave.custo_unidades).sum();

            println!("\n--- PLANO DA FROTA ---");
            println!(
                "Orçamento: {} créditos ({} unidades de 1 mi)",
                plano.orcamento,
                plano.orcamento / CREDITO_UNIDADE
            );
            println!("Tripulação disponível: {}", plano.tripulacao_limite);
            println!(
                "Benefício total (carga + passageiros): {}",
                plano.beneficio_total
            );
            println!(
                "Custo total: {} créditos ({} unidades)",
                plano.custo_total, unidades
            );
            println!("Tripulação usada: {}", plano.tripulacao_total);
            println!(
                "Sobra de orçamento: {} créditos",
                plano.orcamento.saturating_sub(plano.custo_total)
            );
            println!(
                "Sobra de tripulação: {}",
                plano
                    .tripulacao_limite
                    .saturating_sub(plano.tripulacao_total)
            );

            println!("\nNaves escolhidas:");
            for (i, nave) in plano.itens.iter().enumerate() {
                println!(
                    "  [{}] {} | classe: {} | custo: {} | tripulação: {} | benefício: {}",
                    i + 1,
                    nave.nome,
                    nave.classe,
                    nave.custo,
                    nave.tripulacao,
                    nave.beneficio
                );
            }

            match choice_prompt::<Confirmar>("Aplicar esta frota como frota atual?") {
                Confirmar::Sim => {
                    db.frota = plano.naves(&db.starships);
                    println!(
                        "Frota atual atualizada: {} nave(s), alcance máximo: {:.2}.",
                        db.frota.len(),
                        db.alcance_frota()
                    );
                }
                Confirmar::Nao => {}
            }
        }
    }

    println!("-------------------------------------------------------\n");
}

fn ler_limites() -> (u64, u32) {
    let orcamento = loop {
        let milhoes = prompt::<u64>(&format!(
            "Orçamento em milhões de créditos (1 a {MAX_ORCAMENTO_UNIDADES}):"
        ));
        if milhoes >= 1 && milhoes as usize <= MAX_ORCAMENTO_UNIDADES {
            break milhoes * CREDITO_UNIDADE;
        }
        println!("Valor fora do intervalo permitido. Tente novamente.");
    };

    let tripulacao = loop {
        let valor = prompt::<u32>(&format!("Tripulação máxima (1 a {MAX_TRIPULACAO}):"));
        if valor >= 1 && valor as usize <= MAX_TRIPULACAO {
            break valor;
        }
        println!("Valor fora do intervalo permitido. Tente novamente.");
    };

    (orcamento, tripulacao)
}
