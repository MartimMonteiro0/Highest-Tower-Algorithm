# Highest-Tower-Algorithm

![Rust](https://img.shields.io/badge/Rust-Edition%202024-orange.svg)
![Time Complexity](https://img.shields.io/badge/Time-O(n%20log%20n)-blue.svg)
![Space Complexity](https://img.shields.io/badge/Space-%CE%98(n)-brightgreen.svg)
![Course](https://img.shields.io/badge/IST-ASA%202026%2F2027-lightgrey.svg)

An iterative, $O(n \log n)$ Rust solver for the **3D Highest Tower (Box Stacking)** problem, developed for the **Analysis and Synthesis of Algorithms (ASA)** course at Instituto Superior Técnico (2026/2027).

Instead of the classical $\mathcal{O}(n^2)$ dynamic programming formulation, this implementation normalizes block bases, orders candidate orientations to linearize one base dimension, and queries prefix maximums over compressed widths using a **Max Fenwick Tree (Binary Indexed Tree)**—solving instances with $1{,}000{,}000$ block types in **0.56 s** and **82 MB** of RAM.

---

## Table of Contents

- [Problem Overview](#problem-overview)
- [Algorithmic Approach & Complexity](#algorithmic-approach--complexity)
- [Repository Structure](#repository-structure)
- [Getting Started](#getting-started)
- [Input & Output Specification](#input--output-specification)
- [Examples](#examples)
- [Experimental Evaluation](#experimental-evaluation)
- [Authors](#authors)

---

## Problem Overview

Given $n$ types of rectangular cuboid blocks, the objective is to determine the **maximum achievable height** of a vertical tower and output a valid sequence of stacked blocks (with their chosen orientations) from **base to top**.

### Rules & Constraints

1. **Unlimited Supply:** Any number of copies of each of the $n$ block types may be used.
2. **90-Degree 3D Rotations:** Each block can be rotated along any axis in $90^\circ$ increments, allowing any of its faces to act as the supporting base.
3. **Strict Stability Condition:** A block may only be placed directly on top of another block if **both** base dimensions of the upper block are strictly smaller than those of the supporting block beneath it:

$$L_{\text{top}} < L_{\text{base}} \quad \text{and} \quad C_{\text{top}} < C_{\text{base}}$$

---

## Algorithmic Approach & Complexity

### Base Normalization & Orientation Reduction

For any block type with sorted side lengths $x \le y \le z$, there are at most **three distinct useful orientations**—one for each dimension selected as the height $a$—with the remaining two dimensions forming a normalized base $l \le c$:

$$(l, c, a) \in \{ (x, y, z),\; (x, z, y),\; (y, z, x) \}$$

Because every base satisfies $l \le c$, an orientation $(l, c)$ fits strictly on top of $(l', c')$ if and only if $l < l'$ and $c < c'$, removing the need to consider in-plane base rotations later. Whenever multiple orientations share the exact same $(l, c)$ base, only the one with the largest height $a$ needs to be retained.

### Dynamic Programming & Fenwick Tree

The problem reduces to finding a **maximum-weight chain** in a 2D partial order over $N \le 3n$ orientations:

1. **Sorting:** All generated orientations are sorted by increasing length $c$, breaking ties by decreasing width $l$ (and decreasing height $a$ to simplify base deduplication).
2. **Recurrence:** Let $H(i)$ denote the height of the tallest tower whose bottom-most block is orientation $i$:

$$H(i) = a_i + \max\Big(\{0\} \cup \{\,H(j) : j < i,\; l_j < l_i\,\}\Big)$$

   Sorting by $c \uparrow$ guarantees that every orientation capable of resting above $i$ is evaluated before $i$, while tie-breaking by $l \downarrow$ ensures two orientations with equal $c$ can never stack on top of one another.
3. **Logarithmic Prefix Queries:** Widths $l$ are coordinate-compressed so a **Max Fenwick Tree** storing `(height, index)` pairs can answer prefix-maximum queries over $l_j < l_i$ and point updates in $\mathcal{O}(\log n)$ time.
4. **Tower Reconstruction:** For each orientation $i$, a predecessor/successor index (`vetor_bases`) records the block immediately above it, enabling linear base-to-top reconstruction without recursion.

### Complexity Breakdown

Let $N \le 3n$ be the number of orientations produced from the $n$ input block types:

| Phase | Operations | Complexity |
| :--- | :--- | :---: |
| **Input & Orientation Generation** | Single pass sorting 3 dimensions per block type and emitting $\le 3$ orientations | $\Theta(n)$ |
| **Sorting & Deduplication** | Unstable sort by $(c \uparrow, l \downarrow, a \downarrow)$ followed by linear duplicate removal | $\mathcal{O}(n \log n)$ |
| **Width Coordinate Compression** | Copy, sort, and deduplicate base widths $l$ | $\mathcal{O}(n \log n)$ |
| **Dynamic Programming** | Binary search for compressed $l_i$, prefix-max query, and Fenwick update per item | $\mathcal{O}(n \log n)$ |
| **Tower Reconstruction** | Follow stored indices across the $m \le N$ blocks in the optimal tower | $\Theta(m) = \mathcal{O}(n)$ |
| **Overall Complexity** | **Time / Space** | **$\mathcal{O}(n \log n)$ time, $\Theta(n)$ space** |

---

## Repository Structure

```text
Highest-Tower-Algorithm/
├── assets/
│   └── runtime_benchmark.png   # Execution time vs. n log2 n benchmark plot
├── src/
│   ├── main.rs                 # Final O(n log n) Fenwick Tree DP solver
│   └── first.rs                # Initial exploratory prototype
├── Cargo.toml                  # Rust package manifest (Edition 2024)
├── gerador.cpp                 # Random test-instance generator
├── relatorio.pdf               # Full technical report (in Portuguese)
└── README.md
```

---

## Getting Started

### Prerequisites

- **Rust toolchain** supporting **Edition 2024** (tested with `rustc 1.100.0`)
- **C++ compiler** (`g++`) if you want to compile the test generator (`gerador.cpp`)

### Building

Clone the repository and build the solver in release mode:

```bash
git clone https://github.com/MartimMonteiro0/Highest-Tower-Algorithm.git
cd Highest-Tower-Algorithm
cargo build --release
```

### Generating Test Cases & Running

1. Compile the C++ test generator (`gerador.cpp`) with `-O2`:

   ```bash
   g++ -O2 gerador.cpp -o gerador
   ```

2. Generate a test file (`teste.in`):

   ```bash
   ./gerador <num_blocks> <max_dimension> > teste.in
   # Example:
   ./gerador 100000 100000 > teste.in
   ```

3. Run the compiled solver on `teste.in` (reads from `stdin` and writes to `stdout`):

   ```bash
   ./target/release/ASA-Projeto < teste.in
   ```

---

## Input & Output Specification

### Input (`stdin`)

- First line: a positive integer $n$, the number of available block types.
- Next $n$ lines: three space-separated positive integers representing the dimensions of each block type:

```text
<width> <length> <height>
```

### Output (`stdout`)

- First line: two space-separated integers `h m`, where:
  - $h$: maximum total tower height;
  - $m$: number of blocks used in the tower.
- Next $m$ lines: the dimensions of each block in the chosen orientation, ordered **from base to top**:

```text
<width> <length> <height>
```

*(Note: When multiple optimal configurations share the same maximum height, any valid sequence is accepted.)*

---

## Examples

### Example 1 — Reusing a single block type across distinct rotations

**Input**

```text
1
5 10 20
```

**Output**

```text
25 2
10 20 5
5 10 20
```

### Example 2 — Optimal stacking across multiple block types

**Input**

```text
2
2 2 2
1 3 3
```

**Output**

```text
3 2
3 3 1
2 2 2
```

*(An alternative valid optimal output of height $3$ is using `(1, 3, 3)` alone: `3 1` followed by `1 3 3`.)*

---

## Experimental Evaluation

Benchmarks from [relatorio.pdf](relatorio.pdf) were executed on **Ubuntu 25.10** (Linux 6.17) with an **Intel Core i7-13620H** processor and **30 GB RAM**, compiled with `rustc 1.100.0` (`--edition 2024 -C opt-level=3`).

Ten instances were generated via `./gerador n 100000 42` for $n \in [100\text{k}, 1000\text{k}]$ in steps of $100\text{k}$ (ensuring maximum tower heights fit in signed 32-bit integers). Reported times correspond to the **median of 5 independent runs** after warmup (including full `stdin`/`stdout` I/O), and peak resident memory was measured using `/usr/bin/time`.

| Instance ($n$) | 100k | 200k | 300k | 400k | 500k | 600k | 700k | 800k | 900k | 1000k |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **Time (s)** | 0.05 | 0.11 | 0.16 | 0.22 | 0.27 | 0.33 | 0.40 | 0.44 | 0.48 | 0.56 |
| **Memory (MB)** | 10 | 18 | 26 | 34 | 42 | 50 | 58 | 66 | 74 | 82 |

![Experimental Scaling Benchmark](assets/runtime_benchmark.png)

- **Time Complexity Confirmation:** Plotting measured execution time directly against $n \log_2 n$ yields a tight linear fit ($R^2 = 0.998$), confirming the $\mathcal{O}(n \log n)$ theoretical bound.
- **Space Complexity Confirmation:** Peak resident memory grows linearly at approximately **80 bytes per input block type**, confirming $\Theta(n)$ space usage.

---

## Authors

Developed by:

- **Martim Monteiro** ([@MartimMonteiro0](https://github.com/MartimMonteiro0))
- **David Jerónimo** ([@davidsilvajeronimo](https://github.com/davidsilvajeronimo))
