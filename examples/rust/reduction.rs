//! Topologically ordered AND/OR cost model.
//! Pay per child occurrence, even for a shared child. None means unsolvable.
//! Inputs use valid earlier child indices and small costs that fit in u64.
type Choice<'a> = (u64, &'a [usize]);
fn best(graph: &[&[Choice<'_>]]) -> Vec<Option<u64>> {
    let mut costs: Vec<Option<u64>> = Vec::new();
    for choices in graph {
        let m = choices.iter().filter_map(|(base, children)| {
            children.iter().try_fold(*base, |sum,&k| Some(sum+costs[k]?))
        }).min();
        costs.push(m);
    }
    costs
}
fn main() {
    println!("cost={}",best(&[&[(3,&[])], &[(0,&[0,0]),(8,&[])]])[1].unwrap());
}
#[test]
fn exhaustive() {
    fn enumerate(g: &[&[Choice<'_>]], root: usize) -> Vec<u64> {
        let mut out = Vec::new();
        for &(base,children) in g[root] {
            let mut sums = vec![base];
            for &child in children {
                let sub = enumerate(g, child);
                sums = sums.iter().flat_map(|x| sub.iter().map(move |y| x+y)).collect();
            }
            out.extend(sums);
        }
        out
    }
    let pool: [&[Choice<'_>];4] = [&[],&[(1,&[])],&[(4,&[]),(0,&[0,0])],&[(2,&[0])]];
    let last: &[Choice<'_>] = &[(0,&[1,2]),(7,&[])];
    for &a in &pool[..2] { for b in pool { for c in pool {
        let g = [a,b,c,last];
        assert!(best(&g).into_iter().eq((0..4).map(|r|enumerate(&g,r).into_iter().min())));
    }}}
}
