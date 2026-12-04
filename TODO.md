# SGPME — To-do da Parte 2 (acompanhamento local)

> Arquivo **não versionado** (local-only). Marcar `[x]` ao concluir.

## 1. Estruturas de dados

- [x] Implementar Trie (`data_structs/trie.rs`, trait `PrefixSearch`)
- [x] Implementar B-Tree (`data_structs/btree.rs`, trait `RangeIndex`)
- [x] Integrar Trie no `Store::prefix_search` (substituir varredura linear)
- [x] Integrar B-Tree no `Store::interval_search` (substituir `sort`)

## 2. Módulo de redes (`data_structs/graph.rs`)

- [ ] Modelar grafo (lista de adjacência) — nós = planetas, arestas = rotas
- [ ] Definir modelo de custo de aresta (`C + |Δ orbital_period|`) — validar C
- [ ] 5.1 Caminho mínimo (Dijkstra)
- [ ] 5.2 Ordenação topológica (dependências de atividades)
- [ ] 5.3 Árvore geradora mínima (conexões)
- [ ] 5.4 Fluxo máximo (capacidades)
- [ ] 5.5 Análise de ciclos / estrutura da rede
- [ ] 5.6 Integração e apresentação dos resultados no menu

## 3. Funcionalidade adicional — Opção B (A*)

- [ ] Definir heurística admissível/consistente (`h(n) = |Δ orbital_period| + C`)
- [ ] Implementar A* reutilizando grafo + fila de prioridade
- [ ] Comparar A* vs. Dijkstra (percurso + nós expandidos)
- [ ] Tratar origem/destino sem rota ("não existe percurso")
- [ ] Integrar ao menu (`execute/actions.rs` + `menu.rs`)

## 4. Otimização de recursos — Programação dinâmica (Seção 4)

- [ ] Formular problema (ex.: mochila 0/1 multi-restrição)
- [ ] Implementar DP com tabela
- [ ] Integrar ao menu
- [ ] Documentar formulação, complexidade e limitações

## 5. Testes

- [x] Adotar framework de testes de propriedade (`proptest`) para casos aleatórios
- [ ] Casos usuais
- [ ] Casos-limite (dados `unknown`/`None`, rede desconexa, ciclos)
- [ ] Situações sem solução viável
- [ ] Diferentes tamanhos/configurações de entrada
- [ ] Evidenciar que as 3 estruturas e os algoritmos são de fato usados

## 6. Documentação

- [ ] Atualizar `README.md` (instruções de execução + funcionalidades)
- [ ] Relatório consolidado (Partes 1 e 2) com decisões e complexidades
- [ ] Registrar a escolha da Opção B na documentação

## 7. Entrega

- [ ] Compilar e passar `cargo test` (exit 0)
- [ ] Revisão em dois eixos (Spec Match + Standards)
- [ ] Commit final até **04/12/2026 às 10h**
