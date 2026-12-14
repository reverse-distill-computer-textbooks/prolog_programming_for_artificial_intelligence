//! AVL set insertion, with ownership-preserving rotations.
type Tree = Option<Box<Node>>;
struct Node { k: i32, l: Tree, r: Tree, h: i32 }
fn h(t: &Tree) -> i32 { t.as_ref().map_or(0, |n| n.h) }
fn make(k: i32, l: Tree, r: Tree) -> Box<Node> {
    Box::new(Node { k, h: 1+h(&l).max(h(&r)), l, r })
}
fn left(t: Box<Node>) -> Box<Node> {
    let r = t.r.unwrap();
    make(r.k, Some(make(t.k, t.l, r.l)), r.r)
}
fn right(t: Box<Node>) -> Box<Node> {
    let l = t.l.unwrap();
    make(l.k, l.l, Some(make(t.k, l.r, t.r)))
}
fn insert(t: Tree, x: i32) -> Box<Node> {
    let Some(t) = t else { return make(x, None, None); };
    let Node { k, mut l, mut r, .. } = *t;
    if x < k { l = Some(insert(l, x)); }
    if x > k { r = Some(insert(r, x)); }
    if h(&l) > h(&r)+1 {
        let n = l.as_ref().unwrap();
        if h(&n.l) < h(&n.r) { l = l.map(left); }
        return right(make(k,l,r));
    }
    if h(&r) > h(&l)+1 {
        let n = r.as_ref().unwrap();
        if h(&n.l) > h(&n.r) { r = r.map(right); }
        return left(make(k,l,r));
    }
    make(k,l,r)
}
fn main() {
    let t = [3,1,2].into_iter().fold(None, |t,x| Some(insert(t,x))).unwrap();
    println!("root={} height={}",t.k,t.h);
}
#[test]
fn exhaustive() {
    fn audit(t: &Tree, out: &mut Vec<i32>) -> i32 {
        let Some(n) = t else { return 0; };
        let p = audit(&n.l,out);
        out.push(n.k);
        let q = audit(&n.r,out);
        assert!((p-q).abs()<=1 && n.h==1+p.max(q));
        n.h
    }
    fn perm(a: &mut [i32], i: usize) {
        if i == a.len() {
            let mut t = None;
            let mut seen = std::collections::BTreeSet::new();
            for &x in a.iter().chain(&a[..1]) {
                t = Some(insert(t,x));
                seen.insert(x);
                let mut out = Vec::new();
                audit(&t,&mut out);
                assert!(out.into_iter().eq(seen.iter().copied()));
            }
        } else {
            for j in i..a.len() { a.swap(i,j); perm(a,i+1); a.swap(i,j); }
        }
    }
    perm(&mut [0,1,2,3,4,5],0);
}
