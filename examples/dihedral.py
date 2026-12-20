"""Check conjugacy in groups of regular-polygon symmetries."""
def action(n, g):
    k, s = g
    return tuple((k + s*x) % n for x in range(n))

def conjugate(n, g, h):
    k, s = g
    j, t = h
    return ((s*j + (1-t)*k) % n, t)

def compose(p, q):
    return tuple(p[x] for x in q)

def check():
    count = 0
    for n in range(3, 33):
        labels = [(k, s) for k in range(n) for s in (1, -1)]
        perms = {g: action(n, g) for g in labels}
        assert len(set(perms.values())) == 2*n
        classes = set()
        for h in labels:
            orbit = set()
            fixes = 0
            for g, p in perms.items():
                inverse = tuple(p.index(x) for x in range(n))
                result = conjugate(n, g, h)
                assert perms[result] == compose(compose(p, perms[h]), inverse)
                orbit.add(result)
                fixes += result == h
                count += 1
            assert len(orbit)*fixes == 2*n
            classes.add(frozenset(orbit))
        assert set.union(*(set(c) for c in classes)) == set(labels)
        assert sum(map(len, classes)) == 2*n
        if n == 6:
            example = ",".join(map(str, sorted(map(len, classes))))
    print(f"conjugations={count} hexagon_class_sizes={example}")

if __name__ == "__main__":
    check()
