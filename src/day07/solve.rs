use std::collections::HashMap;

use num_rational::BigRational as Q;
use num_traits::{ToPrimitive, Zero};

use super::{Location::*, LocationEntry, coords::Coord};

/// Solves all clues together, eliminating every name except the target.
pub fn solve(entries: &[LocationEntry], target: &str) -> Option<Coord> {
    let q = |n: i64| Q::from_integer(n.into());
    let mut rows: Vec<(HashMap<&str, Q>, Q, Q)> = Vec::new();
    let mut uses: HashMap<&str, usize> = HashMap::new();

    for e in entries {
        let t = e.target.as_str();
        let (terms, x, y) = match &e.entry {
            Located { location } => (vec![(t, 1)], location.0, location.1),
            Delta { source, difference } => (
                vec![(t, 1), (source.as_str(), -1)],
                difference.0,
                difference.1,
            ),
            Between { a, b } => (vec![(t, 2), (a.as_str(), -1), (b.as_str(), -1)], 0, 0),
            ReflectAround { .. } => continue, // same equation as its Between
        };
        let mut row = HashMap::new();
        for (name, k) in terms {
            *row.entry(name).or_insert_with(Q::zero) += q(k);
            *uses.entry(name).or_insert(0) += 1;
        }
        row.retain(|_, k| !k.is_zero());
        rows.push((row, q(x), q(y)));
    }

    let mut names: Vec<&str> = uses.keys().copied().filter(|n| *n != target).collect();
    names.sort_by_key(|n| (uses[n], *n));

    for name in names {
        let Some(p) = (0..rows.len())
            .filter(|&i| rows[i].0.contains_key(name))
            .min_by_key(|&i| rows[i].0.len())
        else {
            continue;
        };
        let (pivot, px, py) = rows.swap_remove(p);
        for row in rows.iter_mut() {
            let Some(k) = row.0.get(name) else { continue };
            let f = k / &pivot[name];
            for (&u, c) in &pivot {
                let value = row.0.entry(u).or_insert_with(Q::zero);
                *value -= &f * c;
                if value.is_zero() {
                    row.0.remove(u);
                }
            }
            row.1 -= &f * &px;
            row.2 -= &f * &py;
        }
        rows.retain(|r| !r.0.is_empty());
    }

    let (row, x, y) = rows.iter().find(|r| r.0.contains_key(target))?;
    let (x, y) = (x / &row[target], y / &row[target]);
    if !x.is_integer() || !y.is_integer() {
        return None;
    }
    Some(Coord(x.to_integer().to_i64()?, y.to_integer().to_i64()?))
}
