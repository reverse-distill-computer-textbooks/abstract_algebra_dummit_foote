//! Check conjugacy in groups of regular-polygon symmetries.
use std::collections::BTreeSet;
type Label = (i32, i32);

fn action(n: i32, (k, s): Label) -> Vec<usize> {
    (0..n).map(|x| (k + s*x).rem_euclid(n) as usize).collect()
}

fn conjugate(n: i32, (k, s): Label, (j, t): Label) -> Label {
    ((s*j + (1 - t)*k).rem_euclid(n), t)
}

fn main() {
    let mut count = 0;
    let mut example = String::new();
    for n in 3..=32 {
        let labels: Vec<_> = (0..n).flat_map(|k| [(k, 1), (k, -1)]).collect();
        let perms: Vec<_> = labels.iter().map(|&g| action(n, g)).collect();
        assert_eq!(perms.iter().collect::<BTreeSet<_>>().len(), labels.len());
        let mut classes = BTreeSet::new();
        for (hi, &h) in labels.iter().enumerate() {
            let mut orbit = BTreeSet::new();
            let mut fixes = 0;
            for (&g, p) in labels.iter().zip(&perms) {
                let mut inverse = vec![0; p.len()];
                for (i, &x) in p.iter().enumerate() {
                    inverse[x] = i;
                }
                let result = conjugate(n, g, h);
                let oracle: Vec<_> = inverse.iter().map(|&i| p[perms[hi][i]]).collect();
                assert_eq!(action(n, result), oracle);
                orbit.insert(result);
                fixes += usize::from(result == h);
                count += 1;
            }
            assert_eq!(orbit.len()*fixes, labels.len());
            classes.insert(orbit);
        }
        let coverage: BTreeSet<_> = classes.iter().flatten().copied().collect();
        assert_eq!(coverage, labels.iter().copied().collect());
        assert_eq!(classes.iter().map(BTreeSet::len).sum::<usize>(), labels.len());
        if n == 6 {
            let mut sizes: Vec<_> = classes.iter().map(BTreeSet::len).collect();
            sizes.sort_unstable();
            example = sizes.iter().map(ToString::to_string).collect::<Vec<_>>().join(",");
        }
    }
    println!("conjugations={count} hexagon_class_sizes={example}");
}
