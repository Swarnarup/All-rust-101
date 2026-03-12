use std::collections::HashMap;

fn main() {
    let mut mp = HashMap::<i32, i32>::new();
    for i in 0..=10 {
        mp.entry(i).or_insert(&i+100);
    }
    dbg!(mp);
}
