# SGPME — Sistema de Gerenciamento e Planejamento de Missões

**Entrega 2 — Algoritmos e Estruturas de Dados II**

**Integrantes:** Eduardo Rewell Martins e Jaques Vagner Soares Boeno Junior

**Universo temático:** Star Wars, com dados da SWAPI (`https://swapi.dev/api`)

**Prazo de entrega:** 04/12/2026, às 10:00

---

## Sumário

1. [9.1 Arquitetura e evolução do sistema](#91-arquitetura-e-evolução-do-sistema)
2. [9.2 Estruturas de dados](#92-estruturas-de-dados)
3. [9.3 Otimização de recursos com programação dinâmica](#93-otimização-de-recursos-com-programação-dinâmica)
4. [9.4 Redes e planejamento](#94-redes-e-planejamento)
5. [9.5 Funcionalidade adicional — Opção B (A*)](#95-funcionalidade-adicional--opção-b-a)
6. [9.6 Integração e testes](#96-integração-e-testes)
7. [10.1 Análise amortizada](#101-análise-amortizada)
8. [Referências](#referências)

---

## 9.1 Arquitetura e evolução do sistema

### 9.1.1 API escolhida e justificativa

O sistema usa a **SWAPI** (Star Wars API), uma API pública, somente leitura e sem autenticação. A escolha veio da Parte 1: o universo temático já estava definido, os dados têm relações úteis (planetas, pessoas, naves, espécies e veículos) e a API permite exercitar consultas, indexação e planejamento sem inventar dados.

A SWAPI devolve coleções paginadas e entidades identificadas por URL. O sistema lê o campo `url` para extrair o ID numérico e usa esse ID como chave canônica no `Store`. Dados ausentes ou não numéricos (`unknown`, `n/a`, `none`, vazio) são convertidos para `None`, e não para zero, para não contaminar cálculos de intervalo, custo ou benefício.

### 9.1.2 Endpoints utilizados

| Endpoint | Entidade | Uso no sistema |
|---|---|---|
| `/api/people/` | Pessoa | Consulta por ID, busca por nome e listagem por altura |
| `/api/planets/` | Planeta | Consulta, busca, listagem por diâmetro, combustível, rede e PD |
| `/api/species/` | Espécie | Consulta, busca e listagem por altura média |
| `/api/vehicles/` | Veículo | Consulta, busca e listagem por comprimento |
| `/api/starships/` | Nave | Consulta, busca, listagem por comprimento, seleção de nave e PD da frota |

O carregamento é feito em paralelo com `tokio::try_join!`, o que reduz o tempo total de aquisição. Cada recurso é lido página a página, seguindo o campo `next` até ele ser `null`.

### 9.1.3 Exemplos de requisições

Requisição de uma pessoa:

```http
GET https://swapi.dev/api/people/1/
```

Resposta resumida:

```json
{
  "name": "Luke Skywalker",
  "height": "172",
  "mass": "77",
  "birth_year": "19BBY",
  "homeworld": "https://swapi.dev/api/planets/1/",
  "films": ["https://swapi.dev/api/films/1/", "..."],
  "starships": ["https://swapi.dev/api/starships/12/", "..."],
  "url": "https://swapi.dev/api/people/1/"
}
```

Requisição paginada de planetas:

```http
GET https://swapi.dev/api/planets/?page=1
```

A resposta contém `count`, `next`, `previous` e `results`. O cliente segue `next` até o fim. A busca textual da API também é suportada (`?search=`), mas o sistema prioriza os índices locais construídos no `Store` para não depender de rede durante as consultas.

### 9.1.4 Módulos e responsabilidades

| Módulo | Responsabilidade |
|---|---|
| `src/main.rs` | Ponto de entrada; inicia o runtime assíncrono e chama `execute::run` |
| `src/rest_client.rs` | Cliente HTTP, paginação, busca por ID, busca textual e tratamento de erros de rede |
| `src/hash_loader.rs` | Carregamento paralelo dos cinco endpoints e inserção no `DataBase` |
| `src/models/` | Entidades de domínio (`Pessoa`, `Planeta`, `Especie`, `Veiculo`, `Nave`) e conversão da API |
| `src/models.rs` | `Entity`, `Store`, `DataBase`, `OrdF64` e funções de parsing |
| `src/data_structs/hashmap.rs` | Tabela hash própria com encadeamento separado e rehash |
| `src/data_structs/trie.rs` | Trie própria para busca por prefixo |
| `src/data_structs/btree.rs` | Árvore B própria para busca por intervalo |
| `src/network.rs` e `src/network/` | Grafo de planetas, rotas, AGM, fluxo, análise, A* e Kosaraju |
| `src/missao.rs` | Algoritmo guloso da Parte 1 e cálculo de combustível |
| `src/otimizacao.rs` | Modelo da frota e programação dinâmica da Seção 4 |
| `src/execute/` | Menu, prompts e integração das funcionalidades no terminal |
| `src/prompts.rs` | Leitura e validação de entrada do usuário |

### 9.1.5 Alterações desde a Parte 1

A Parte 1 entregou a aquisição da SWAPI, a tabela hash própria, consultas por ID, busca por prefixo, listagem por intervalo, combustível mínimo e o algoritmo guloso. Na Parte 2 foram acrescentados:

- implementação própria da **Trie** e da **Árvore B**, com as interfaces `PrefixSearch` e `RangeIndex`;
- integração das três estruturas no `Store`, com índice por ID, por nome e por intervalo;
- correção da reinserção de IDs na B-Tree, evitando duplicatas e dados obsoletos;
- módulo de redes com menor caminho, ordenação topológica, AGM, fluxo máximo e análise;
- funcionalidade adicional **A\*** (Opção B) para planejamento de percurso;
- **programação dinâmica** para montar a frota de missão com orçamento e tripulação;
- menu único, mantendo as funcionalidades antigas e acrescentando as novas;
- testes determinísticos, sem dependência de rede.

### 9.1.6 Interfaces das estruturas e decisões de projeto

As interfaces foram mantidas próximas das projetadas na Parte 1, com uma alteração justificada: as buscas devolvem referências (`&V`), e não valores possuídos. Isso evita exigir `Clone` dos valores e permite que o `Store` devolva `Vec<&T>` sem mover os objetos.

```rust
pub trait PrefixSearch<V> {
    fn put(&mut self, key: &str, value: V) -> Option<V>;
    fn search(&self, key: &str) -> Option<&V>;
    fn prefix_search(&self, prefix: &str) -> Vec<(String, &V)>;
}

pub trait RangeIndex<K: Ord, V> {
    fn put(&mut self, key: K, value: V) -> Option<V>;
    fn search(&self, key: &K) -> Option<&V>;
    fn interval_search(&self, min: &K, max: &K) -> Vec<(&K, &V)>;
}
```

O `Store` é a fachada que esconde os detalhes internos:

```rust
pub struct Store<T> {
    map: HashMap<usize, T>,
    names: Trie<usize>,
    ranges: BTree<OrdF64, Vec<usize>>,
    range_key: Option<fn(&T) -> Option<f64>>,
}
```

O índice por ID usa a tabela hash; o índice por nome usa a Trie; o índice por grandeza usa a B-Tree. O `Store` não expõe os campos internos e permite que a aplicação use as três estruturas por operações públicas.

### 9.1.7 Relação entre funcionalidades antigas e novas

As funcionalidades da Parte 1 continuam operacionais: consultar por ID (HashMap), buscar por prefixo (Trie), listar por intervalo (B-Tree), calcular combustível mínimo (HashMap + modelo de planeta) e executar o guloso. As novas funcionalidades reaproveitam a mesma base:

- o planejamento de rede usa os planetas carregados no `Store`;
- o A* e o Kosaraju usam o grafo de planetas;
- a PD usa as naves carregadas no `Store` e o mesmo modelo de custo/benefício;
- o menu único mantém a continuidade exigida pelo enunciado.

---

## 9.2 Estruturas de dados

### 9.2.1 Tabela Hash

A tabela hash é implementada em `src/data_structs/hashmap.rs` com **encadeamento separado**. Ela é a estrutura da Parte 1 e foi mantida como estava; a Trie e a Árvore B foram implementadas nesta etapa. Cada balde é uma `LinkedList<Slot<K, V>>`; o índice é calculado por `DefaultHasher` e módulo pelo número de baldes. A capacidade inicial é 16.

Operações:

- `put(key, value)`: procura a chave no balde; se existir, troca o valor e devolve o antigo; se não existir, insere no fim e incrementa `len`. Depois, se `load_factor() >= 0.8`, chama `rehash`.
- `get(key)`: calcula o balde e percorre a lista.
- `remove(key)`: remove o slot e ajusta `len` e o contador de colisões.
- `rehash()`: dobra a capacidade e reinsere todos os slots.
- `iter()`: percorre os baldes e as listas em ordem de balde.
- `collisions_qtt()` e `load_factor()`: métricas de qualidade.

Complexidades:

| Operação | Caso médio | Pior caso |
|---|---|---|
| `put` | O(1) amortizado | O(n) |
| `get` | O(1) | O(n) |
| `remove` | O(1) | O(n) |
| `rehash` | O(n) | O(n) |
| `iter` | O(n + capacidade) | O(n + capacidade) |

A análise amortizada do `put` está na Seção 10.1.

### 9.2.2 Trie

A Trie é implementada em `src/data_structs/trie.rs`. Cada nó guarda:

```rust
struct Node<V> {
    children: Vec<(char, Node<V>)>,
    value: Option<V>,
}
```

Os filhos ficam em um `Vec` ordenado por caractere. A busca do filho é binária (`binary_search_by_key`), e a inserção no meio do `Vec` preserva a ordem lexicográfica. Não há `BTreeMap` nem outra estrutura de biblioteca no núcleo da Trie.

Operações:

- `put(key, value)`: desce caractere por caractere, cria os nós necessários e substitui o valor no nó final. Devolve o valor antigo, se existir.
- `search(key)`: desce até o nó e devolve o valor; se o nó existir mas não tiver valor, a chave não foi inserida.
- `prefix_search(prefix)`: desce até o nó do prefixo e coleta a subárvore em ordem, reconstruindo as chaves completas no buffer.

Complexidades, com `L` = comprimento da chave e `D` = grau do nó:

| Operação | Tempo | Espaço |
|---|---|---|
| `put` | O(L · log D) | O(L) novos nós |
| `search` | O(L · log D) | O(1) |
| `prefix_search` | O(L · log D + S) | O(S) |
| Memória total | — | O(total de caracteres) |

O teste `insere_busca_e_prefixo` cobre inserção, busca exata, substituição, prefixo em ordem, prefixo vazio e prefixo inexistente.

### 9.2.3 Árvore B

A Árvore B é implementada em `src/data_structs/btree.rs` com grau mínimo configurável (`t = 2` por padrão). Cada nó guarda chaves e valores em vetores paralelos e filhos em `Vec<Node>`. A raiz é `Option<Box<Node>>`; o `Box` é necessário apenas para a indireção da raiz recursiva. Os filhos não usam `Box`, pois `Vec` já fornece a indireção.

Operações:

- `put(key, value)`: trata a raiz vazia, divide a raiz quando ela está cheia e desce por `insert_nonfull`.
- `split_root()`: sobe a mediana e cria uma nova raiz; a altura aumenta em 1.
- `split_child(parent, i, t)`: divide um filho cheio e sobe a mediana para o pai.
- `insert_nonfull(node, t, key, value)`: insere na folha ou divide o filho antes de descer.
- `search(key)`: busca binária no nó e desce para o filho correto.
- `interval_search(min, max)`: percorre a árvore em ordem e coleta as chaves no intervalo fechado, sem `sort` posterior.

Complexidades, com `n` chaves e grau mínimo `t`:

| Operação | Tempo | Espaço |
|---|---|---|
| `put` | O(t · log_t n) | O(n) |
| `search` | O(t · log_t n) | O(1) |
| `interval_search` | O(log_t n + k) | O(k) |
| Memória total | — | O(n) |

O teste `insere_busca_e_intervalo` cobre 50 inserções (forçando splits), busca, substituição, intervalo inclusivo, intervalo invertido e intervalo sem resultado.

### 9.2.4 Integração no Store

O `Store<T>` integra as três estruturas e mantém os índices sincronizados:

- `map: HashMap<usize, T>` — consulta por ID;
- `names: Trie<usize>` — consulta por prefixo de nome;
- `ranges: BTree<OrdF64, Vec<usize>>` — consulta por intervalo de um campo numérico.

O campo numérico é configurado por `with_range_key`, o que permite usar altura para pessoas, diâmetro para planetas, altura média para espécies e comprimento para veículos/naves.

A inserção (`Store::insert`) faz:

1. lê o valor antigo do ID na HashMap, se existir;
2. remove o ID do balde antigo da B-Tree;
3. adiciona o ID ao novo balde, sem duplicar;
4. atualiza a Trie com o nome em minúsculas;
5. atualiza a HashMap.

A SWAPI pode ser recarregada; sem a remoção do balde antigo, o mesmo ID poderia aparecer duas vezes no intervalo e continuar em um intervalo obsoleto quando o valor mudasse.

A busca por prefixo normaliza a caixa (`to_lowercase`) e resolve os IDs da Trie na HashMap. A busca por intervalo percorre os baldes da B-Tree e resolve cada ID na HashMap, preservando a ordem crescente.

O teste `prefixo_e_intervalo` cobre as duas buscas; `insert_nao_duplica_e_move` cobre a reinserção e a migração de intervalo; `store_usa_as_tres_estruturas` evidencia o uso das três estruturas no mesmo fluxo.

### 9.2.5 Quadro de complexidades

| Estrutura / operação | Tempo | Espaço |
|---|---|---|
| HashMap `put/get/remove` | O(1) médio, O(n) pior | O(n) |
| HashMap `rehash` | O(n) | O(n) |
| Trie `put/search` | O(L · log D) | O(total de caracteres) |
| Trie `prefix_search` | O(L · log D + S) | O(S) |
| B-Tree `put/search` | O(t · log_t n) | O(n) |
| B-Tree `interval_search` | O(log_t n + k) | O(k) |
| `Store::insert` | O(L · log D + t · log_t n) | O(1) adicional |
| `Store::prefix_search` | O(L · log D + S) | O(S) |
| `Store::interval_search` | O(log_t n + k) | O(k) |

### 9.2.6 Testes das estruturas

Os testes das estruturas e da integração são:

- `data_structs::trie::tests::insere_busca_e_prefixo`
- `data_structs::btree::tests::insere_busca_e_intervalo`
- `models::tests::prefixo_e_intervalo`
- `models::tests::insert_nao_duplica_e_move`
- `models::tests::store_usa_as_tres_estruturas`

Eles cobrem o fluxo principal e as bordas reais, sem suítes excessivas.

---

## 9.3 Otimização de recursos com programação dinâmica

### 9.3.1 Formulação do problema

A agência precisa escolher uma **frota de missão** a partir das naves da SWAPI. Cada nave tem custo em créditos (`cost_in_credits`), tripulação (`crew`), capacidade de carga (`cargo_capacity`) e passageiros (`passengers`). O benefício de uma nave é:

```text
benefício = cargo_capacity + passengers
```

O problema é uma **mochila de múltipla escolha com duas dimensões**:

- **Alternativas:** naves agrupadas por `starship_class`.
- **Recursos:** orçamento `B` (em créditos) e tripulação `C`.
- **Benefício:** carga + passageiros.
- **Restrição combinatória:** no máximo uma nave por classe.
- **Objetivo:** maximizar o benefício total sem ultrapassar `B` nem `C`.

Formalmente, para cada grupo `g` e cada nave `i` do grupo, seja `x[g,i] ∈ {0,1}`. O modelo é:

```text
maximizar   Σ_g Σ_i v[g,i] · x[g,i]
sujeito a   Σ_i x[g,i] ≤ 1                    para todo grupo g
            Σ_g Σ_i c[g,i] · x[g,i] ≤ B
            Σ_g Σ_i t[g,i] · x[g,i] ≤ C
            x[g,i] ∈ {0,1}
```

A restrição `Σ_i x[g,i] ≤ 1` é o que torna o problema combinatório e impede a solução gulosa por razão. O guloso pode escolher uma nave de alta razão e perder a combinação ótima de duas naves menores.

### 9.3.2 Discretização

Créditos podem chegar a bilhões, o que tornaria a tabela inviável. O sistema discretiza o orçamento em unidades de **1 milhão de créditos**:

```text
custo_unidades = ceil(custo_em_créditos / 1_000_000)
```

O arredondamento é para cima, para que a soma das unidades nunca subestime o custo real. A tripulação é usada como inteiro. Os limites de segurança são 1.000 unidades de orçamento e 600 tripulantes. Naves sem custo, sem tripulação ou sem benefício são descartadas.

### 9.3.3 Solução implementada

A tabela é preenchida grupo a grupo. Para cada grupo `g`, orçamento `b` e tripulação `c`:

```text
dp[g][b][c] = max(
    dp[g-1][b][c],                                  // não escolhe nenhuma nave do grupo
    max_i (v[i] + dp[g-1][b - c_i][c - t_i])        // escolhe a nave i, se couber
)
```

A implementação usa uma tabela de escolhas (`choice[g][b][c]`) para reconstruir o plano. A reconstrução volta do último grupo para o primeiro, lê a escolha registrada, desconta custo e tripulação e monta a lista de naves. O resultado contém:

- naves escolhidas (ID, nome, classe, custo, tripulação, benefício);
- custo total, tripulação total e benefício total;
- orçamento e tripulação disponíveis;
- sobras de orçamento e tripulação.

### 9.3.4 Complexidade

Com `G` grupos, `B` unidades de orçamento, `C` tripulantes e `k` naves por grupo:

- **Tempo:** O(G · B · C · k)
- **Espaço:** O(G · B · C) para a tabela de escolhas + O(B · C) para a tabela corrente

Os limites `MAX_ORCAMENTO_UNIDADES = 1.000` e `MAX_TRIPULACAO = 600` mantêm a tabela dentro de um tamanho controlado.

### 9.3.5 Resultados

Em uma execução de referência com os cinco endpoints reais, o sistema carregou 82 pessoas, 60 planetas, 37 espécies, 39 veículos e 36 naves. No cenário Pequeno (200 milhões de créditos e 100 tripulantes), a PD escolheu 9 naves, com:

- benefício total: 2.910.634;
- custo total: 58.918.699 créditos;
- tripulação usada: 32;
- sobra de orçamento: 141.081.301 créditos;
- sobra de tripulação: 68.

O teste `otimo_global_ignora_guloso` usa um caso em que o guloso por razão escolhe a nave de custo 6 e valor 30, enquanto a PD escolhe as duas naves de custo 5 e valor 20, total 40. O teste `respeita_classe_e_caixa` mostra que `Starfighter` e `starfighter` caem no mesmo grupo e que a PD escolhe no máximo uma nave da classe. O teste `concorda_com_forca_bruta` compara a PD com uma enumeração exaustiva de 8 grupos e 3 opções por grupo.

### 9.3.6 Limitações

- O orçamento é discretizado em 1 milhão de créditos; valores menores são arredondados para cima.
- Naves com custo, tripulação ou benefício ausentes são descartadas.
- A tabela tem limites de 1.000 unidades de orçamento e 600 tripulantes.
- Empates são resolvidos pela ordem dos grupos e das naves.
- O plano não é persistido entre execuções.
- O `Store` indexa nomes por inserção; uma troca de nome no mesmo ID deixaria o alias antigo na Trie. Os dados da SWAPI são carregados uma vez, então isso não afeta o fluxo atual.

---

## 9.4 Redes e planejamento

### 9.4.1 Modelagem dos elementos e das relações

A rede é construída em `src/network.rs`. Os vértices são os planetas carregados no `Store`; o grafo é completo e não direcionado (`petgraph::graph::UnGraph<usize, RotaInfo>`). Cada aresta guarda `RotaInfo { distance, capacity }`.

A distância é derivada das coordenadas 3D calculadas a partir dos campos da SWAPI:

```text
x = orbital_period (ou 67) + id · 3
y = rotation_period (ou 53,6) · 10 + gravity (ou 1) · 50
z = diameter (ou 80,4) / 50 + surface_water (ou 0)
distância = sqrt(dx² + dy² + dz²)
```

Essas coordenadas não são dados geográficos reais; são uma incorporação determinística que permite construir uma malha consistente a partir dos campos disponíveis. A capacidade é:

```text
capacidade = 1000 / (1 + 0,67 · distância)
```

O grafo é construído com os planetas ordenados por ID, para que a rede seja determinística. Um `HashMap<usize, NodeIndex>` mapeia o ID do planeta para o nó do petgraph.

### 9.4.2 Custos, capacidades e dependências

- **Custo de deslocamento:** distância 3D entre planetas.
- **Capacidade:** função decrescente da distância, usada no fluxo máximo.
- **Dependências:** as atividades da missão são modeladas em um grafo direcionado separado (`DiGraph`), com arestas `dependência -> tarefa`.
- **Alcance da nave:** o campo `alcance_salto` da nave atual (`Nave::alcance_salto`) filtra as arestas viáveis no menor caminho e na análise. O valor é derivado do `hyperdrive_rating` (`106,7 / rating`, com fallback `10,67`).

### 9.4.3 5.1 Planejamento de deslocamentos

A operação `menor_caminho(origem, destino, alcance_max)` usa `petgraph::algo::astar` com uma máscara `EdgeFiltered` que remove arestas acima do alcance. A função devolve o custo acumulado e a sequência de IDs dos planetas. Se origem e destino não existirem, ou se não houver caminho, devolve `None`.

A busca usa heurística zero; na prática, é Dijkstra. A complexidade é O((V + E) log V) com fila de prioridade; como o grafo é completo, E = V(V−1)/2. O resultado é ótimo para pesos não negativos.

### 9.4.4 5.2 Organização de atividades

O gerenciamento de tarefas (`src/execute/task_management.rs`) monta um `DiGraph<&Task, ()>` em que uma aresta `A -> B` significa que `A` deve preceder `B`. A ordenação é feita com `petgraph::algo::toposort`. Se o grafo tiver ciclo, `toposort` devolve `Err(cycle)` e o sistema informa a tarefa envolvida.

A complexidade é O(V + E). O sistema valida dependências inexistentes e impede que uma tarefa dependa de si mesma na entrada.

### 9.4.5 5.3 Planejamento de conexões

A operação `agm()` usa `petgraph::algo::min_spanning_tree` para selecionar as conexões de menor custo e `connected_components` para verificar a conectividade. O resultado contém:

- total de planetas;
- número de componentes;
- custo total da AGM;
- custo da malha completa (soma de todas as arestas);
- conexões selecionadas (`origem`, `destino`, `distância`);
- planetas isolados.

A complexidade é O(E log V) para a AGM e O(V + E) para a verificação de componentes.

### 9.4.6 5.4 Transferência de recursos e comunicação

A operação `fluxo_maximo(origem, destino)` converte o grafo não direcionado em um `DiGraph` com duas arestas por conexão (uma em cada sentido), usando a capacidade como peso. Em seguida, usa `petgraph::algo::ford_fulkerson`. O resultado apresenta:

- fluxo máximo total;
- até 10 conexões com fluxo positivo, ordenadas por fluxo;
- gargalos, isto é, arestas com fluxo igual à capacidade (tolerância de 1e−6).

A complexidade do Ford-Fulkerson é O(E · f), onde `f` é o valor do fluxo máximo. Como as capacidades são `f64`, a implementação depende do comportamento numérico do algoritmo; uma alternativa seria Edmonds-Karp, com O(V · E²). O sistema trata `origem == destino` como inválido e devolve `None` para IDs inexistentes.

### 9.4.7 5.5 Análise das relações

A operação `analisar_rede(alcance_max)` percorre as arestas viáveis e usa `UnionFind` para detectar ciclos: quando `union` retorna `false`, a aresta fecha um ciclo. Também calcula o grau médio:

```text
grau_médio = 2 · arestas_viáveis / V
```

A complexidade é O(E · α(V)) para a união e O(E) para a varredura. O resultado é exibido no menu com o número de ciclos independentes e o grau médio, ajudando a identificar hubs e trechos densos da malha.

O módulo também oferece Kosaraju para componentes fortemente conectados. Ele constrói um grafo direcionado em que a gravidade do planeta reduz o alcance efetivo de saída, evitando uma malha totalmente simétrica, e lista os grupos e as relações entre eles. A funcionalidade aparece no menu como “Grupos Conectados (Kosaraju)”.

### 9.4.8 Complexidades do módulo

| Operação | Tempo | Espaço |
|---|---|---|
| Menor caminho / A* | O((V + E) log V) | O(V) |
| Kosaraju | O(V + E) | O(V + E) |
| Ordenação topológica | O(V + E) | O(V + E) |
| AGM | O(E log V) | O(V + E) |
| Fluxo máximo | O(E · f) | O(V + E) |
| Análise de ciclos | O(E · α(V)) | O(V) |

### 9.4.9 Resultados dos testes

Os testes de rede (`src/network.rs`) verificam:

- menor caminho em uma linha A–B–C, com custo 200 e rota `[1, 2, 3]`;
- origem igual ao destino, com custo 0 e rota `[1]`;
- ausência de caminho e ID inválido;
- grau com alcance para planeta isolado e para planeta com duas rotas.

Eles são determinísticos e não dependem da SWAPI.

---

## 9.5 Funcionalidade adicional — Opção B (A*)

### 9.5.1 Opção selecionada

A funcionalidade adicional escolhida foi a **Opção B — busca orientada por estimativas (A\*)**. Ela se integra ao planejamento de percurso da Seção 5.1 e permite comparar a busca informada com o menor caminho.

O repositório também inclui **Kosaraju** como ferramenta extra de análise de grupos fortemente conectados, disponível no menu como “Grupos Conectados (Kosaraju)”. Ela não substitui a opção B; está descrita na Seção 9.4.7.

### 9.5.2 Descrição do problema

Dado um planeta de origem e um destino, o sistema deve encontrar um percurso viável que minimize o custo total, usando uma estimativa para orientar a busca. O resultado deve apresentar o percurso e o custo, além de discutir as condições para que a estimativa seja adequada.

### 9.5.3 Decisões de modelagem

- **Nós:** planetas do `Store`, identificados por ID.
- **Arestas:** conexões da malha de planetas, com distância e capacidade.
- **Custo:** distância 3D entre planetas.
- **Filtro:** arestas acima do `alcance_salto` da nave atual são removidas.
- **Heurística:** a implementação atual usa `h(n) = 0`. A malha é construída por distância 3D e não há, no código atual, uma estimativa admissível derivada dela. Zero é admissível e preserva a otimalidade, mas não reduz o espaço de busca; na prática, o comportamento é o de Dijkstra.

### 9.5.4 Solução implementada

A operação `menor_caminho` usa `petgraph::algo::astar` com `EdgeFiltered` para o alcance. O algoritmo devolve o custo e o caminho. A integração no menu é feita pela ação `Planejar Deslocamento`, que mostra os planetas disponíveis, o grau com alcance, a rota escolhida e o custo acumulado.

### 9.5.5 Complexidade

Com `V` vértices e `E` arestas, a busca é O((V + E) log V) no pior caso. Como o grafo é completo, E = O(V²). A memória é O(V) para distâncias e predecessores.

### 9.5.6 Limitações

- A heurística é zero; a busca não usa informação adicional para podar o espaço.
- A malha é completa; o número de arestas cresce quadraticamente com o número de planetas.
- As coordenadas são uma incorporação determinística dos campos da SWAPI, não dados geográficos reais.
- O A* atual não compara explicitamente o número de nós expandidos com o Dijkstra; a comparação é conceitual.

Uma extensão natural é definir uma heurística admissível a partir de `orbital_period` ou das coordenadas e comparar o número de nós expandidos com a busca não informada.

### 9.5.7 Exemplo de execução

No menu, a ação `Planejar Deslocamento` lista os planetas e o número de rotas dentro do alcance da nave. O usuário informa origem e destino; o sistema mostra cada trecho, o custo do trecho e o custo total. Se não houver percurso, exibe uma mensagem clara.

---

## 9.6 Integração e testes

### 9.6.1 Compilação e execução

Requisitos: Rust estável (edition 2024) e acesso à SWAPI para carregar os dados.

```bash
cargo build
cargo run
```

O programa carrega os cinco endpoints em paralelo, preenche o `Store` e abre o menu. As funcionalidades da Parte 1 e da Parte 2 estão no mesmo menu:

```text
[0] Consultar (Por Id)
[1] Buscar (Por Campo)
[2] Listar (Por Criterio)
[3] Combustível Mínimo
[4] Algoritmo Guloso
[5] Otimizar Frota (PD)
[6] Organizar Atividades/Tarefas
[7] Selecionar Nave Atual
[8] Planejar Deslocamento
[9] Planejar Conexões (RewellNet)
[10] MaxFlow Dados (RewellNet)
[11] Analisar Rede Espacial
[12] Grupos Conectados (Kosaraju)
[13] Sair
```

### 9.6.2 Exemplos de utilização

Consultar uma pessoa por ID:

```text
[0] Consultar (Por Id)
[0] Pessoa
172
```

Buscar por prefixo:

```text
[1] Buscar (Por Campo)
[1] Planeta
tat
Tatooine (clima: arid, população: 200000)
```

Listar por intervalo:

```text
[2] Listar (Por Criterio)
[1] Planeta
10000
11000
Tatooine (clima: arid, população: 200000) | 10465
```

Otimizar a frota:

```text
[5] Otimizar Frota (PD)
[0] Pequeno (200 mi / 100)
```

O resultado mostra as naves escolhidas, o custo, a tripulação, o benefício e as sobras.

### 9.6.3 Casos de teste e resultados

Comandos:

```bash
cargo test --offline
cargo clippy --tests --offline -- -D warnings
cargo fmt --check
```

Resultado no estado final: **16 testes aprovados**, sendo 9 do bloco de estruturas/PD e 7 do bloco de rede/tarefas do colega. Os testes são determinísticos e não fazem requisições HTTP. Os dados são construídos em memória; não há arquivos auxiliares de teste.

| Grupo | Testes | O que cobre |
|---|---|---|
| Trie | `insere_busca_e_prefixo` | Inserção, busca, substituição, prefixo em ordem, prefixo vazio e inexistente |
| B-Tree | `insere_busca_e_intervalo` | 50 inserções com splits, busca, substituição, intervalo inclusivo e invertido |
| Store | `prefixo_e_intervalo`, `insert_nao_duplica_e_move`, `store_usa_as_tres_estruturas` | Integração das três estruturas, duplicidade e migração de intervalo |
| PD | `otimo_global_ignora_guloso`, `respeita_classe_e_caixa`, `sem_solucao`, `concorda_com_forca_bruta` | Ótimo global, exclusividade/caixa, ausência de solução e consistência com força bruta |
| Tarefas | `vazio`, `separadores`, `duplicados`, `invalidos` | Parsing das dependências |
| Rede | `menor_caminho_com_escala`, `menor_caminho_mesmo_planeta`, `menor_caminho_sem_solucao_e_id_invalido` | Caminho, origem igual ao destino, ausência de rota e ID inválido |

### 9.6.4 Limitações conhecidas e extensões

Limitações:

- A rede é completa, com O(V²) arestas; para muitas centenas de planetas, a construção e o fluxo ficam caros.
- O A* usa heurística zero.
- O fluxo máximo usa Ford-Fulkerson com capacidades `f64`; não há garantia de terminação polinomial independente dos valores.
- A PD discretiza créditos em 1 milhão e tem limites de tabela.
- O `Store` não remove nomes antigos da Trie em caso de troca de nome do mesmo ID.
- O plano da frota não é persistido.

Extensões:

- heurística admissível para o A* e comparação de nós expandidos;
- Edmonds-Karp ou Dinic para fluxo máximo com garantia polinomial;
- mais recursos na PD (tempo, combustível) e persistência de planos;
- remoção de nomes antigos na Trie;
- carregamento incremental e cache local da SWAPI.

---

## 10.1 Análise amortizada

### 10.1.1 Rehash

A tabela hash começa com 16 baldes e dobra a capacidade quando `load_factor() >= 0,8`, isto é, quando `len / capacidade >= 0,8`. O `rehash` cria uma nova lista de baldes com o dobro da capacidade e reinsere todos os slots.

O custo de uma inserção isolada é O(1) no caso médio, mas uma inserção que dispara `rehash` custa O(n). A análise amortizada mostra que o custo médio por inserção continua O(1).

### 10.1.2 Método agregado

Considere uma sequência de `n` inserções a partir de uma tabela vazia. Os rehashes ocorrem quando o número de elementos atinge aproximadamente 0,8 · 16, 0,8 · 32, 0,8 · 64, e assim por diante. O trabalho de rehash é proporcional ao número de elementos existentes:

```text
T(n) ≤ n + 16 + 32 + 64 + ... + 2^k
     ≤ n + 2 · 2^k
     = O(n)
```

Como o custo total de `n` inserções é O(n), o custo amortizado por inserção é O(1). O fator 0,8 não muda a ordem; ele apenas antecipa o crescimento e mantém o fator de carga abaixo de 1.

### 10.1.3 Método do potencial

Uma função de potencial usual é:

```text
Φ = 2 · len − capacidade, quando len ≥ capacidade / 2
Φ = 0, caso contrário
```

Após uma inserção sem rehash, `len` aumenta em 1 e `Φ` aumenta em 2; o custo amortizado é O(1). Após um rehash, a capacidade dobra e `Φ` cai, pagando o custo O(n) da reinserção. Assim, o custo amortizado de cada `put` é O(1), mesmo que uma operação individual possa custar O(n).

### 10.1.4 Quadro resumo de complexidades

| Estrutura / operação | Tempo | Espaço | Observação |
|---|---|---|---|
| HashMap `put` | O(1) amortizado | O(n) | Rehash dobra a capacidade com fator 0,8 |
| HashMap `get` | O(1) médio | O(1) | Pior caso O(n) por colisões |
| Trie `put/search` | O(L · log D) | O(total de caracteres) | Filhos em `Vec` ordenado |
| Trie `prefix_search` | O(L · log D + S) | O(S) | Saída lexicográfica |
| B-Tree `put/search` | O(t · log_t n) | O(n) | Grau mínimo `t = 2` |
| B-Tree `interval_search` | O(log_t n + k) | O(k) | Sem `sort` posterior |
| Store `insert` | O(L · log D + t · log_t n) | O(1) adicional | Mantém os três índices |
| PD da frota | O(G · B · C · k) | O(G · B · C) | Mochila 2D de múltipla escolha |
| Menor caminho / A* | O((V + E) log V) | O(V) | Heurística zero |
| AGM | O(E log V) | O(V + E) | `min_spanning_tree` |
| Fluxo máximo | O(E · f) | O(V + E) | Ford-Fulkerson |

---

## Referências

- SWAPI — Star Wars API. Disponível em `https://swapi.dev/api`. Acesso em dezembro de 2026.
- Documentação do Rust e da biblioteca padrão. Disponível em `https://doc.rust-lang.org`.
- Documentação do `petgraph`. Disponível em `https://docs.rs/petgraph`.
- CORMEN, T. H.; LEISERSON, C. E.; RIVEST, R. L.; STEIN, C. **Algoritmos: teoria e prática**. 3. ed. Rio de Janeiro: Elsevier, 2012.
