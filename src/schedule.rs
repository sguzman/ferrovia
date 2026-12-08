use crate::adapters::Tool;

// A seeded permutation followed by rotations balances ordinal positions over
// every complete group of five blocks. Each block uses fresh per-tool stores.
pub fn order(seed: u64, block: usize) -> [Tool; 5] {
    let mut tools = Tool::ALL;
    let mut x = seed;
    for i in (1..tools.len()).rev() {
        x = x.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = x;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^= z >> 31;
        tools.swap(i, (z % (i as u64 + 1)) as usize);
    }
    tools.rotate_left(block % 5);
    tools
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn balanced_positions() {
        for position in 0..5 {
            let mut ids: Vec<_> = (0..5).map(|b| order(42, b)[position].id()).collect();
            ids.sort_unstable();
            assert_eq!(ids, ["T01", "T02", "T03", "T04", "T05"]);
        }
        assert_eq!(order(42, 1), order(42, 1));
    }
}
