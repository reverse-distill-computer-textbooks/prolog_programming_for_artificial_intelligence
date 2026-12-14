"""Bottom-up AND/OR costs. All dependencies point to earlier nodes.
Each alternative pays its base cost and the cost of EACH child occurrence.
Sharing saves computation, not cost. No alternatives means unsolvable;
an alternative with no children is a terminal solution.
"""
import itertools
import sys

def best(graph):
    costs = []
    for choices in graph:
        candidates = []
        for base, children in choices:
            sub = [costs[k] for k in children]
            if all(x is not None for x in sub):
                candidates.append(base + sum(sub))
        costs.append(min(candidates, default=None))
    return costs

def enumerate_costs(graph, root):
    for base, children in graph[root]:
        for xs in itertools.product(*(enumerate_costs(graph, k) for k in children)):
            yield base + sum(xs)

if __name__ == "__main__":
    if "--test" in sys.argv:
        pool = [[], [(1,())], [(4,()), (0,(0,0))], [(2,(0,))]]
        for a,b,c in itertools.product(pool[:2],pool,pool):
            graph = [a,b,c,[(0,(1,2)), (7,())]]
            assert best(graph) == [min(enumerate_costs(graph,r),default=None) for r in range(4)]
        print("32 graphs checked at all four roots")
    else:
        print(f"cost={best([[(3,())], [(0,(0,0)), (8,())]])[-1]}")
