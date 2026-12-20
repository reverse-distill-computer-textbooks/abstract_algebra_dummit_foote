# Polygon symmetry lab

A rotation or reflection of an n-gon sends vertex x to k + s*x modulo n, where s is +1 or −1. The compact conjugation formula follows by substituting the inverse action into the composition g h g⁻¹. The independent oracle instead builds the full vertex permutations, inverts the permutation for g, and composes arrays.

The conjugation orbit of h is its conjugacy class; its stabilizer is the centralizer of h. The checks enforce orbit size times centralizer size equals 2n, and confirm that the distinct classes partition all 2n symmetries. The hexagon has two singleton classes, two of size two, and two of size three. This is an exhaustive test for the selected n = 3 through 32, not a proof for all n.

From the repository root:

```sh
python3 examples/dihedral.py
rustc --edition=2021 -D warnings examples/dihedral.rs -o /tmp/dihedral
/tmp/dihedral
```

The expected line is `conjugations=45740 hexagon_class_sizes=1,1,2,2,3,3`.
