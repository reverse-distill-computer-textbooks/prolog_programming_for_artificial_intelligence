# Review practice

The 1986 contents list a selected-solutions section after Chapter 16, not a lettered appendix. This companion supplies original practice and explanations rather than reproducing those solutions.

1. A puzzle node has two alternatives: complete tasks A and B, or complete C. If the model uses additive cost and A, B, C cost 2, 3, 6, which route wins? **A and B**, totaling 5. With shared setup costs, those totals need not be additive.
2. A rule engine derives an alert along two paths that use the same sensor. Can you treat them as independent confirmations? **No.** Preserve evidence dependencies before combining confidence.
3. A player chooses between two trees. One is explored fully; the other is pruned using valid alpha-beta bounds. Can the pruned tree still contain a high-scoring leaf? **Yes.** Min may be able to choose a different child, so that leaf cannot change Max's choice.
