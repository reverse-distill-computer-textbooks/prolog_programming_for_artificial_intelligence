# Start here

An independent guide to Ivan Bratko’s *Prolog Programming for Artificial Intelligence*, first edition, Addison-Wesley, 1986, ISBN 0-201-14224-4. The [1986 book scan](https://studylib.net/doc/25863161/prolog---ivan-brakto) and [university catalog record](https://opsv-fit.lib.fit.ac.jp/en/recordID/catalog.bib/BA00562911) identify the edition. The guide follows 16 chapters across two parts; it is not a guide to later editions.

![An OR node selects a sufficient alternative, while an AND node requires every child](../images/reduction.svg)

## How to study

Open the [chapter index](../CHAPTERS.md). Trace substitutions, selected goals, and which alternatives are still available. When switching to heuristic search, write down exactly what a path or subproblem cost means before reasoning about optimality.

## AVL lab

An AVL insertion preserves ordering while correcting height imbalance with **local rotations**. Check the stored heights against heights recomputed by the tests. The goal is to make the invariant concrete, not to emulate Prolog's term representation.

- [Python source](../examples/python/avl.py)
- [Rust source](../examples/rust/avl.rs)

## Reduction lab

An acyclic AND/OR graph expresses alternatives and joint requirements. The lab compares dynamic programming and tree enumeration under a declared cost model. Sharing nodes can save repeated computation; it does not by itself change which costs the model counts.

- [Python source](../examples/python/reduction.py)
- [Rust source](../examples/rust/reduction.rs)
