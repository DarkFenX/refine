/// Get all the different ways to arrange values.
///
/// Unlike permutations from itertools, takes equal values into account: swapping them does not make
/// another permutation. Returns nothing if there are more permutations than the limit allows.
pub(crate) fn get_permutations<T>(vals: &[T], limit: usize) -> Option<Vec<Vec<T>>>
where
    T: Copy + PartialEq,
{
    let mut permutations = Vec::new();
    let mut permutation = Vec::with_capacity(vals.len());
    fill_permutations(&mut permutations, &mut permutation, &mut vals.to_vec(), limit)?;
    Some(permutations)
}

fn fill_permutations<T>(
    permutations: &mut Vec<Vec<T>>,
    permutation: &mut Vec<T>,
    rest: &mut Vec<T>,
    limit: usize,
) -> Option<()>
where
    T: Copy + PartialEq,
{
    if rest.is_empty() {
        if permutations.len() >= limit {
            return None;
        }
        permutations.push(permutation.clone());
        return Some(());
    }
    for i in 0..rest.len() {
        if rest[..i].contains(&rest[i]) {
            continue;
        }
        let val = rest.remove(i);
        permutation.push(val);
        fill_permutations(permutations, permutation, rest, limit)?;
        permutation.pop();
        rest.insert(i, val);
    }
    Some(())
}
