# SGPME — Sistema de Gerenciamento e Planejamento de Missões

**Entrega 2 — Algoritmos e Estruturas de Dados II**

**Integrantes:** Eduardo Rewell Martins e Jaques Vagner Soares Boeno Junior

**Fonte de dados:** SWAPI (`https://swapi.dev/api`)

**Data:** dezembro de 2026

---

## Arquitetura e evolução do sistema

O sistema usa a SWAPI, uma API pública, somente leitura e sem autenticação. Os dados têm relações úteis entre pessoas, planetas, espécies, veículos e naves, o que permite exercitar consultas, indexação e planejamento com dados reais. A escolha veio da Parte 1 e foi mantida.

**Endpoints utilizados**

| Endpoint | Entidade | Uso |
|---|---|---|
| `/api/people/` | Pessoa | Consulta, busca e listagem por altura |
| `/api/planets/` | Planeta | Consulta, busca, listagem, combustível, rede e PD |
| `/api/species/` | Espécie | Consulta, busca e listagem por altura média |
| `/api/vehicles/` | Veículo | Consulta, busca e listagem por comprimento |
| `/api/starships/` | Nave | Consulta, busca, listagem, seleção e PD |

Uma requisição de exemplo:

```http
GET https://swapi.dev/api/people/1/
```

A resposta traz os campos da entidade e URLs relacionadas. As listagens são paginadas e o cliente segue o campo `next` até o fim. O ID é extraído da URL de cada entidade.

**Módulos e responsabilidades**

- Aquisição: cliente HTTP, paginação e carga paralela dos cinco recursos.
- Modelos: entidades de domínio e conversão dos dados da API.
- Estruturas: tabela hash, Trie, Árvore B e o `Store` que integra as três.
- Rede: grafo de planetas, rotas, AGM, fluxo, análise e Kosaraju.
- Otimização: modelo da frota e programação dinâmica.
- Execução: menu, entradas e saídas no terminal.

**Mudanças e decisões**

- Implementação própria da Trie e da Árvore B.
- Integração das três estruturas no `Store`.
- Correção da consistência dos índices na reinserção.
- Módulo de redes e planejamento.
- A* como funcionalidade adicional e Kosaraju como ferramenta extra.
- PD para montar a frota com orçamento e tripulação.
- Menu único e testes determinísticos.

As três estruturas expõem inserção, busca exata e consulta por prefixo ou intervalo. O `Store` combina os índices por ID, por nome e por campo numérico, sem expor detalhes internos. As buscas devolvem referências, evitando cópias desnecessárias.

Consultar por ID, buscar por prefixo, listar por intervalo, calcular combustível mínimo e executar o guloso continuam disponíveis. As novas funções reutilizam a mesma base de dados e o grafo de planetas.

## Estruturas de dados

A tabela hash usa encadeamento separado e rehash quando o fator de carga passa de 0,8. A Trie organiza os caracteres em nós com filhos ordenados e permite busca por prefixo. A Árvore B mantém chaves e valores ordenados, divide nós cheios na inserção e permite consulta por intervalo.

| Estrutura | Operações | Custo |
|---|---|---|
| Tabela hash | inserção, consulta, remoção | O(1) médio |
| Trie | inserção, busca, prefixo | O(L) a O(L log D) |
| Árvore B | inserção, busca, intervalo | O(log n) a O(log n + k) |

O `Store` reúne os três índices: ID, nome e campo numérico. A inserção mantém os índices consistentes, inclusive na reinserção de um mesmo elemento. As consultas por prefixo e por intervalo resolvem os IDs na estrutura principal.

A suíte cobre inserção, busca, substituição, prefixo, intervalo, reinserção e o uso conjunto das três estruturas.

## Otimização de recursos com programação dinâmica

A frota é escolhida a partir das naves da SWAPI. Cada nave tem custo, tripulação, carga e passageiros; o benefício é a soma da carga com os passageiros. As naves são agrupadas por classe. A solução respeita quatro restrições:

- no máximo uma nave por classe;
- orçamento em créditos;
- tripulação disponível;
- benefício total máximo.

Créditos são discretizados em milhões para manter a tabela viável. Naves sem custo, tripulação ou benefício são descartadas.

A formulação é uma mochila 0/1 de múltipla escolha: no máximo uma nave por classe, com duas dimensões de recurso (orçamento e tripulação). A PD preenche uma tabela por grupo, orçamento e tripulação. Para cada grupo, escolhe não usar nenhuma nave ou usar uma nave que caiba nos limites. Ao final, reconstrói o plano com as naves escolhidas e mostra custo, tripulação, benefício e sobras. O menu oferece cenários prontos e limites personalizados.

O tempo cresce com o número de grupos, o orçamento, a tripulação e as naves por grupo. O espaço é proporcional à tabela de decisões. Os testes cobrem um caso em que o guloso por razão perde o ótimo, a exclusividade por classe, a ausência de solução e a comparação com força bruta.

Limitações: arredondamento dos créditos, descarte de dados ausentes, limites da tabela e ausência de persistência do plano.

## Redes e planejamento

Os planetas são os vértices de um grafo completo e não direcionado. Cada aresta tem uma distância derivada das coordenadas dos planetas e uma capacidade de transporte. O alcance da frota filtra as arestas viáveis: vale o maior alcance entre as naves selecionadas. O custo é a distância; a capacidade cai com a distância; as dependências de tarefas formam um grafo direcionado.

**Funcionalidades**

- Menor caminho entre dois planetas, com custo e rota.
- Ordenação topológica de atividades e detecção de ciclos.
- Árvore geradora mínima para conectar bases.
- Fluxo máximo entre pontos, com gargalos.
- Análise de ciclos e grau médio da rede.
- Kosaraju para grupos fortemente conectados, como ferramenta extra.

As operações de caminho usam fila de prioridade; a ordenação topológica é linear; a AGM é O(E log V); o fluxo depende do valor máximo; a análise de ciclos é praticamente linear. Os testes de rede cobrem caminho existente, origem igual ao destino, ausência de rota e IDs inválidos.

## Funcionalidade adicional

A opção escolhida foi a **Opção B — A\***. O problema é encontrar um percurso de custo mínimo entre dois planetas, usando uma estimativa para orientar a busca. Os nós são planetas, as arestas são conexões da malha e o custo é a distância; a busca considera apenas arestas dentro do alcance da nave.

A implementação usa A* com heurística zero. O menu permite informar origem e destino e mostra a rota, o custo por trecho e o custo total. Sem caminho, o sistema informa que não existe percurso viável. A heurística zero preserva a otimalidade mas não reduz a busca, então o comportamento é o de Dijkstra. O Kosaraju também está disponível como ferramenta extra de análise, sem substituir a opção B.

## Integração

O menu permite consultar uma entidade por ID, buscar por prefixo, listar por intervalo e executar a otimização da frota com cenários de orçamento e tripulação. A seleção de frota permite montar a frota atual naves por naves, e o resultado ótimo da PD pode ser aplicado como a frota ativa para as operações de rede.

Limitações: rede completa com muitas arestas, A* com heurística zero, fluxo com capacidades reais, PD discretizada e sem persistência do plano. Extensões: heurística admissível, algoritmos de fluxo com garantia polinomial, mais recursos na PD e cache local da SWAPI.

## Execução

**Dependências**

- Rust estável com edition 2024.
- Cargo.
- Bibliotecas declaradas no `Cargo.toml`, incluindo `tokio`, `serde`, `reqwest`, `strum` e `petgraph`.
- Acesso à internet para consultar a SWAPI na execução normal.

**Configuração**

Não há chave de API, variável de ambiente ou arquivo de configuração. A URL da SWAPI é fixa e os dados ficam em memória durante a execução.

**Procedimento**

1. Clone o repositório e entre na pasta do projeto.
2. Compile com `cargo build` ou `cargo build --release`.
3. Execute com `cargo run` ou `cargo run --release`.
4. Aguarde a mensagem de dados carregados.
5. Escolha uma opção do menu e siga as instruções na tela.
6. Para encerrar, escolha a opção de saída.

Se a SWAPI estiver indisponível, o programa informa o erro e encerra o carregamento. Os testes continuam funcionando offline.

## Testes

```bash
cargo test --offline
cargo clippy --tests --offline -- -D warnings
cargo fmt --check
```

Resultado esperado: **20 testes aprovados**, sem falhas. Os testes ficam dentro dos módulos, são determinísticos, não fazem requisições HTTP e constroem os dados em memória.

| Grupo | Cobertura |
|---|---|
| Estruturas | inserção, busca, substituição, prefixo, intervalo, reinserção e uso conjunto |
| Otimização | ótimo global, exclusividade por classe, ausência de solução e comparação com força bruta |
| Tarefas | leitura e validação das dependências |
| Rede | caminho existente, origem igual ao destino, ausência de rota e IDs inválidos |

## Análise amortizada

A tabela hash dobra a capacidade quando o fator de carga passa de 0,8. O custo de uma inserção isolada pode ser alto durante o rehash, mas o custo total de uma sequência de inserções é linear. Dividindo esse total pelo número de inserções, o custo amortizado de cada inserção é constante. A consulta e a remoção têm custo médio constante; o pior caso é linear por causa de colisões.

## Referências

- SWAPI — Star Wars API. `https://swapi.dev/api`.
- Documentação do Rust. `https://doc.rust-lang.org`.
- Documentação do petgraph. `https://docs.rs/petgraph`.
- CORMEN, T. H.; LEISERSON, C. E.; RIVEST, R. L.; STEIN, C. **Algoritmos: teoria e prática**. 3. ed. Elsevier, 2012.
