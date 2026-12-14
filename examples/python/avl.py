"""AVL set insertion; all keys are distinct positions in sorted order."""
import itertools
import sys

def h(t):
    return t[3] if t else 0

def node(k, l, r):
    return (k, l, r, 1 + max(h(l), h(r)))

def left(t):
    k, a, (j, b, c, _), _ = t
    return node(j, node(k, a, b), c)

def right(t):
    k, (j, a, b, _), c, _ = t
    return node(j, a, node(k, b, c))

def insert(t, x):
    if t is None:
        return node(x, None, None)
    k, l, r, _ = t
    if x == k:
        return t
    if x < k:
        l = insert(l, x)
    else:
        r = insert(r, x)
    if h(l) > h(r) + 1:
        if h(l[1]) < h(l[2]):
            l = left(l)
        return right(node(k, l, r))
    if h(r) > h(l) + 1:
        if h(r[1]) > h(r[2]):
            r = right(r)
        return left(node(k, l, r))
    return node(k, l, r)

def audit(t):
    if not t:
        return [], 0
    k, l, r, height = t
    a, p = audit(l)
    b, q = audit(r)
    assert abs(p - q) <= 1 and height == 1 + max(p, q)
    return a + [k] + b, height

if __name__ == "__main__":
    if "--test" in sys.argv:
        for order in itertools.permutations(range(6)):
            t, seen = None, set()
            for x in (*order, order[0]):
                t = insert(t, x)
                seen.add(x)
                assert audit(t)[0] == sorted(seen)
        print("720 insertion orders passed")
    else:
        t = None
        for x in [3, 1, 2]:
            t = insert(t, x)
        print(f"root={t[0]} height={h(t)}")
