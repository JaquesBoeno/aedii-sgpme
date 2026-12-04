# SGPME — Plano da Parte 2 (acompanhamento local)

> Arquivo **não versionado** (local-only). Serve para orientar o desenvolvimento;
> não deve ser commitado. Consolidar as decisões finais no `README.md`/relatório.

## 1. Contexto e objetivo

Dar continuidade ao SGPME (Star Wars / SWAPI, Rust) entregue na Parte 1,
evoluindo-o para uma plataforma que apoie o planejamento de missões com
múltiplas decisões, restrições e relações entre os elementos.

**Estado atual (Parte 1):** aquisição paralela de 5 recursos da SWAPI
(`hash_loader.rs`, `tokio::try_join!`), Hash Map própria
(`data_structs/hashmap.rs`), operações de consulta/busca/listagem, combustível
mínimo e algoritmo guloso (`missao.rs`). Tudo integrado ao menu
(`execute/menu.rs`).

**Lacunas para a Parte 2:** `trie.rs` e `btree.rs` têm só os *traits*
(`PrefixSearch`, `RangeIndex`); `graph.rs` está vazio; não há programação
dinâmica, módulo de redes, funcionalidade adicional nem testes.

## 2. Proposta da funcionalidade adicional — Opção B (A*)

### 2.1 Escolha

Implementar **busca orientada por estimativas (A\*)** para o planejamento de
percurso entre dois planetas, reaproveitando o grafo e o modelo de custo do
módulo de redes (Seção 5).

**Justificativa da escolha:**
- É a opção que mais naturalmente **estende** a Seção 5.1 (deslocamento /
  caminho mínimo). O A\* é o mesmo problema, com uma heurística que orienta a
  busca.
- Reaproveita 100% do grafo (nós = planetas, arestas = rotas) e da fila de
  prioridade usados no caminho mínimo, mantendo coesão entre os módulos.
- Ilustra de forma pedagógica a diferença entre busca informada (A\*) e
  não-informada (Dijkstra), com custo e percurso comparáveis nos testes.

### 2.2 Modelagem do problema

- **Nós:** planetas do banco (`Store<Planeta>`), identificados por `id`.
- **Arestas (rotas/hiperlanes):** planetas que **co-aparecem em pelo menos um
  filme** (`film_ids` em comum) — decisão de modelagem que transforma os dados
  reais da SWAPI em uma rede de deslocamento, sem inventar coordenadas.
- **Custo da aresta `u→v`:** `w(u,v) = C + |orbital_period(u) − orbital_period(v)|`,
  onde `C` é um custo base fixo por salto. Reaproveita o *mesmo* campo
  (`orbital_period`) já usado como proxy de combustível no guloso, garantindo
  consistência temática. *(a validar os valores de C)*
- **Sem aresta / dados desconhecidos:** planetas com `orbital_period = None`
  são excluídos do grafo ou tratados como inatingíveis.

### 2.3 Heurística

**Proposta:** `h(n) = |orbital_period(n) − orbital_period(destino)| + C`.

- **Admissibilidade/consistência:** como `|op(n)−op(t)|` satisfaz a desigualdade
  triangular em ℝ e todo caminho tem ao menos uma aresta (cada aresta soma
  `C`), `h(n)` nunca superestima o custo real até o destino → A\* devolve o
  caminho ótimo.
- **Significado:** o "combustível mínimo teórico" restante, ignorando os saltos
  intermediários obrigatórios.

### 2.4 Critérios de demonstração

- Apresentar percurso (sequência de planetas) e custo acumulado.
- Comparar A\* vs. Dijkstra no mesmo cenário (mesmo caminho, menos nós
  expandidos).
- Tratar origem/destino sem rota ("não existe percurso").

## 3. Estratégia de implementação

### 3.1 Estruturas de dados (fechar as 3 exigidas)

1. **Hash Map** — já implementada. Manter.
2. **Trie** — implementar `PrefixSearch` e trocar o `Store::prefix_search`
   (hoje varredura linear) para usar a Trie.
3. **B-Tree** — implementar `RangeIndex` e trocar o `Store::interval_search`
   (hoje varredura + `sort`) para usar a B-Tree.

Respeitar os *traits* já declarados em `trie.rs`/`btree.rs`; alterá-los somente
com justificativa documentada.

### 3.2 Programação dinâmica (Seção 4)

Formular um problema de otimização com restrição de recursos (ex.: mochila
0/1 multi-restrição — combustível + orçamento/capacidade), resolvido por DP
(tabela), integrado ao menu. A formulação, a complexidade e as limitações
entram na documentação.

### 3.3 Módulo de redes (Seção 5) — preencher `graph.rs`

Implementar grafo (lista de adjacência) + as operações exigidas:
- **5.1** caminho mínimo (Dijkstra) — base para o A\*;
- **5.2** ordenação topológica (dependências de atividades);
- **5.3** árvore geradora mínima (conexões);
- **5.4** fluxo máximo (capacidades);
- **5.5** análise de ciclos / estrutura;
- **5.6** apresentação integrada dos resultados.

### 3.4 Funcionalidade adicional (A*) — ver Seção 2

Implementar A\* sobre o mesmo grafo, integrar ao menu e aos testes.

### 3.5 Ordem de trabalho (dependências)

1. Trie e B-Tree (desbloqueiam integração das buscas).
2. Grafo + Dijkstra (base do módulo de redes e do A*).
3. A* (funcionalidade adicional).
4. Programação dinâmica.
5. Demais operações de rede (5.2–5.5).
6. Testes e documentação.

## 4. Riscos e decisões em aberto

- Valor do custo base `C` e escolha exata do critério de aresta (filme em comum
  vs. outra relação) — **validar com o grupo**.
- SWAPI não fornece coordenadas → a heurística depende do modelo de custo
  derivado; documentar que é uma escolha justificada, não um dado da API.
- Planetas com `orbital_period` desconhecido precisam de tratamento explícito
  (excluir ou marcar como inatingível).

## 5. Prazo

Entrega até **04/12/2026 às 10h** (código + relatório + testes + instruções).
