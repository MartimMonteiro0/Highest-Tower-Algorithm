# Projeto ASA: Construção da Torre Mais Alta

Projeto desenvolvido no âmbito da unidade curricular de **Análise e Síntese de Algoritmos (ASA)** — Instituto Superior Técnico (2026/2027).

---

## 1. Descrição do Problema

O objetivo do projeto é determinar a **altura máxima** de uma torre que é possível construir a partir de $n$ tipos de blocos paralelepipédicos fornecidos, bem como listar a sequência de blocos utilizados (da base ao topo) e as respetivas orientações.

### Regras e Restrições:
1. **Disponibilidade Ilimitada:** Cada fornecedor consegue produzir qualquer quantidade de cada um dos $n$ tipos de blocos.
2. **Rotação Tridimensional:** Cada bloco pode ser orientado em qualquer direção (em incrementos de $90^\circ$). Isto significa que qualquer uma das suas faces pode ser selecionada como base.
3. **Condição de Estabilidade:** Em cima de um determinado bloco só pode ser colocado outro bloco cujas **duas dimensões da base sejam estritamente inferiores** às da base do bloco inferior que o suporta:
   $$L_{\text{topo}} < L_{\text{base}} \quad \text{e} \quad C_{\text{topo}} < C_{\text{base}}$$

---

## 2. Formato de Entrada (Input)

O programa lê os dados a partir do *standard input*:
* Uma linha com um inteiro positivo $n$, correspondente ao número de tipos de blocos.
* $n$ linhas subsequentes, cada uma contendo $3$ inteiros positivos separados por um espaço, correspondentes às dimensões de cada tipo de bloco:
  ```text
  <largura> <comprimento> <altura>
  ```

---

## 3. Formato de Saída (Output)

O programa escreve para o *standard output*:
* Uma linha contendo dois inteiros separados por um espaço:
  * $h$: altura total máxima atingida pela torre.
  * $m$: número total de blocos utilizados na torre.
* $m$ linhas subsequentes com as dimensões dos blocos utilizados, listados ordenadamente **da base até ao topo**:
  ```text
  <largura> <comprimento> <altura>
  ```

*(Nota: Para problemas com múltiplas soluções ótimas, basta produzir uma das configurações válidas).*

---

## 4. Exemplos

### Exemplo 1
Reaproveitamento do mesmo tipo de bloco com rotações distintas:

* **Input:**
  ```text
  1
  5 10 20
  ```

* **Output:**
  ```text
  25 2
  10 20 5
  5 10 20
  ```

---

### Exemplo 2
Escolha ótima entre blocos e orientações:

* **Input:**
  ```text
  2
  2 2 2
  1 3 3
  ```

* **Output:**
  ```text
  3 1
  1 3 3
  ```