const DEPTH:usize=32;
// The host reference uses the separate SDK host hashing implementation, not
// the circuit's Poseidon routine. All leaves are invented test commitments.
struct Tree { levels: [Vec<Hash>; DEPTH+1] }
impl Tree {
    fn new()->Self {Self{levels:core::array::from_fn(|_|Vec::new())}}
    fn count(&self)->usize {self.levels[0].len()}
    fn node(&self,level:usize,index:usize)->Hash {
        self.levels[level].get(index).copied().unwrap_or(Poseidon::zero_bytes()[level])
    }
    fn root(&self)->Field {from_bytes(&self.node(DEPTH,0)).unwrap()}
    fn append(&mut self,leaf:Field)->usize {
        let h=to_bytes(&leaf);assert_ne!(h,[0;32]);assert!(!self.levels[0].contains(&h));
        let index=self.count();assert!(index<1usize<<DEPTH);self.levels[0].push(h);
        let mut i=index;
        for level in 0..DEPTH {
            let parent=i/2;
            let l=self.node(level,parent*2);let r=self.node(level,parent*2+1);
            let h=Poseidon::hashv(&[&l[..],&r[..]]).unwrap();
            let layer=&mut self.levels[level+1];
            if parent==layer.len(){layer.push(h);}else{assert!(parent<layer.len());layer[parent]=h;}
            i=parent;
        }
        index
    }
    fn path(&self,index:Option<usize>,anchor:Field)->(Field,[Field;DEPTH]) {
        match index {
            None=>{assert_eq!(anchor,f(0));(f(0),[f(0);DEPTH])},
            Some(mut i)=>{
                assert!(i<self.count());assert_ne!(anchor,f(0));
                assert_eq!(to_bytes(&anchor),self.node(0,i));
                let position=f(u64::try_from(i).unwrap());
                let p=core::array::from_fn(|level|{
                    let sibling=from_bytes(&self.node(level,i^1)).unwrap();i>>=1;sibling
                });
                assert_eq!(i,0);(position,p)
            }
        }
    }
}
