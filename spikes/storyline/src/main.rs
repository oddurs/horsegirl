//! Storyline layout methods, measured on the stories of this repository.
//!
//! Run from `spikes/storyline`: `cargo run --release`. It prints one table of
//! measurements and writes `pictures/<story>-<method>.svg` and `.txt`.

use std::fmt::Write as _;
use std::fs;
use std::time::Instant;

use horsegirl_core::mermaid;
use horsegirl_core::model::lower;
use horsegirl_core::syntax::parse;
use horsegirl_core::text::{self, Style};

/// The gap between the two lines of a step, and between any other two lines.
const G_IN: f64 = 10.0;
const G_OUT: f64 = 30.0;

#[derive(Clone)]
struct Story {
    name: String,
    lines: Vec<String>,
    /// (from, to, label), as line indices.
    steps: Vec<(usize, usize, String)>,
}

type Order = Vec<usize>;

fn stories(name: &str, source: &str) -> Vec<Story> {
    let model = lower(&parse(source).tree);
    let mut out = Vec::new();
    for (si, story) in model.stories.iter().enumerate() {
        let mut lines: Vec<usize> = Vec::new();
        let mut steps = Vec::new();
        let index = |t: usize, lines: &mut Vec<usize>| {
            if let Some(i) = lines.iter().position(|&x| x == t) {
                i
            } else {
                lines.push(t);
                lines.len() - 1
            }
        };
        for step in &story.steps {
            let link = &model.links[step.link];
            let a = index(link.from, &mut lines);
            let b = index(link.to, &mut lines);
            steps.push((a, b, step.label.clone().unwrap_or_default()));
        }
        if steps.is_empty() {
            continue;
        }
        out.push(Story {
            name: if model.stories.len() > 1 {
                format!("{name}.{si}")
            } else {
                name.to_string()
            },
            lines: lines
                .iter()
                .map(|&t| model.things[t].name.clone())
                .collect(),
            steps,
        });
    }
    out
}

fn positions(o: &Order) -> Vec<usize> {
    let mut p = vec![0; o.len()];
    for (i, &l) in o.iter().enumerate() {
        p[l] = i;
    }
    p
}

fn inversions(a: &Order, b: &Order) -> usize {
    let pb = positions(b);
    let mut n = 0;
    for i in 0..a.len() {
        for j in i + 1..a.len() {
            if pb[a[i]] > pb[a[j]] {
                n += 1;
            }
        }
    }
    n
}

fn adjacent(o: &Order, a: usize, b: usize) -> bool {
    let p = positions(o);
    p[a].abs_diff(p[b]) == 1
}

/// Moves `m` next to `s`, on the side of `s` that faces `m`.
fn move_next_to(o: &Order, m: usize, s: usize) -> Order {
    let p = positions(o);
    let mut v: Order = o.iter().copied().filter(|&x| x != m).collect();
    let ps = v.iter().position(|&x| x == s).unwrap();
    if p[m] < p[s] {
        v.insert(ps, m);
    } else {
        v.insert(ps + 1, m);
    }
    v
}

// ---------- method: fixed tracks (the concept page) ----------

fn fixed_y(st: &Story) -> Vec<Vec<f64>> {
    let n = st.lines.len();
    let home: Vec<f64> = (0..n).map(|i| i as f64 * G_OUT).collect();
    std::iter::once(home)
        .chain(st.steps.iter().map(|&(a, b, _)| {
            let mut y: Vec<f64> = (0..n).map(|i| i as f64 * G_OUT).collect();
            if a != b {
                let mid = (y[a] + y[b]) / 2.0;
                let (top, bot) = if a < b { (a, b) } else { (b, a) };
                y[top] = mid - G_IN / 2.0;
                y[bot] = mid + G_IN / 2.0;
            }
            y
        }))
        .collect()
}

// ---------- method: greedy ----------

fn greedy_step(cur: &Order, a: usize, b: usize, look: &[(usize, usize, String)]) -> Order {
    if a == b || adjacent(cur, a, b) {
        return cur.clone();
    }
    let move_b = move_next_to(cur, b, a);
    let move_a = move_next_to(cur, a, b);
    // Both moves pass the same lines. The next steps break the tie.
    let cost = |o: &Order| -> usize {
        let mut o = o.clone();
        let mut c = 0;
        for &(x, y, _) in look.iter().take(3) {
            if x != y && !adjacent(&o, x, y) {
                let p = positions(&o);
                c += p[x].abs_diff(p[y]) - 1;
                o = move_next_to(&o, y, x);
            }
        }
        c
    };
    if cost(&move_a) < cost(&move_b) {
        move_a
    } else {
        move_b
    }
}

fn greedy(st: &Story) -> Vec<Order> {
    let mut cur: Order = (0..st.lines.len()).collect();
    let mut out = Vec::new();
    for k in 0..st.steps.len() {
        let (a, b, _) = st.steps[k];
        cur = greedy_step(&cur, a, b, &st.steps[k + 1..]);
        out.push(cur.clone());
    }
    out
}

fn local(orders: &[Order], k: usize, cand: &Order) -> usize {
    let mut c = 0;
    if k > 0 {
        c += inversions(&orders[k - 1], cand);
    }
    if k + 1 < orders.len() {
        c += inversions(cand, &orders[k + 1]);
    }
    c
}

/// The units of a slot: the two lines of the step as one block, the rest alone.
fn units(o: &Order, a: usize, b: usize) -> Vec<Vec<usize>> {
    let mut u: Vec<Vec<usize>> = Vec::new();
    for &l in o {
        if a != b && (l == a || l == b) {
            if let Some(last) = u.last_mut()
                && (last.contains(&a) || last.contains(&b))
            {
                last.push(l);
                continue;
            }
        }
        u.push(vec![l]);
    }
    u
}

// ---------- method: barycentre sweeps ----------

fn barycentre(st: &Story, mut orders: Vec<Order>) -> Vec<Order> {
    let t = orders.len();
    for _round in 0..30 {
        let mut changed = false;
        let sweep: Vec<usize> = (0..t).chain((0..t).rev()).collect();
        for &k in &sweep {
            let (a, b, _) = st.steps[k];
            let cur = &orders[k];
            let pc = positions(cur);
            let mut key = vec![0.0; cur.len()];
            for (l, kv) in key.iter_mut().enumerate() {
                let mut s = 0.0;
                let mut n = 0.0;
                if k > 0 {
                    s += positions(&orders[k - 1])[l] as f64;
                    n += 1.0;
                }
                if k + 1 < t {
                    s += positions(&orders[k + 1])[l] as f64;
                    n += 1.0;
                }
                *kv = if n > 0.0 { s / n } else { pc[l] as f64 };
            }
            let mut us = units(cur, a, b);
            for u in &mut us {
                u.sort_by(|x, y| key[*x].total_cmp(&key[*y]).then(pc[*x].cmp(&pc[*y])));
            }
            let ukey = |u: &Vec<usize>| u.iter().map(|&l| key[l]).sum::<f64>() / u.len() as f64;
            us.sort_by(|x, y| ukey(x).total_cmp(&ukey(y)).then(pc[x[0]].cmp(&pc[y[0]])));
            let cand: Order = us.concat();
            if local(&orders, k, &cand) < local(&orders, k, cur) {
                orders[k] = cand;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    orders
}

// ---------- method: sifting ----------

fn sifting(st: &Story, mut orders: Vec<Order>) -> Vec<Order> {
    let t = orders.len();
    for _round in 0..50 {
        let mut changed = false;
        for k in 0..t {
            let (a, b, _) = st.steps[k];
            let mut lines: Vec<usize> = (0..st.lines.len()).collect();
            if a != b {
                lines.retain(|&l| l != b);
            }
            for l in lines {
                let cur = orders[k].clone();
                let us = units(&cur, a, b);
                let ui = us.iter().position(|u| u.contains(&l)).unwrap();
                let rest: Vec<Vec<usize>> = us
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != ui)
                    .map(|(_, u)| u.clone())
                    .collect();
                let mut forms = vec![us[ui].clone()];
                if us[ui].len() == 2 {
                    forms.push(vec![us[ui][1], us[ui][0]]);
                }
                let mut best = cur.clone();
                let mut best_cost = local(&orders, k, &cur);
                for at in 0..=rest.len() {
                    for f in &forms {
                        let mut v = rest.clone();
                        v.insert(at, f.clone());
                        let cand: Order = v.concat();
                        let c = local(&orders, k, &cand);
                        if c < best_cost {
                            best_cost = c;
                            best = cand;
                        }
                    }
                }
                if best != cur {
                    orders[k] = best;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    orders
}

// ---------- method: beam search over moves of the two lines of a step ----------

/// The orders a slot can take from `o`, each with the crossings it costs:
/// the lines of the step move as one block to any place, in either
/// orientation. Every other line keeps its place relative to the others, so
/// a move crosses the lines that `a` and `b` pass, plus one when the two
/// swap.
fn moves(o: &Order, a: usize, b: usize) -> Vec<(Order, usize)> {
    if a == b {
        return vec![(o.clone(), 0)];
    }
    let rest: Order = o.iter().copied().filter(|&x| x != a && x != b).collect();
    let p = positions(o);
    let ra = o[..p[a]].iter().filter(|&&x| x != b).count();
    let rb = o[..p[b]].iter().filter(|&&x| x != a).count();
    let mut out = Vec::new();
    for at in 0..=rest.len() {
        for (top, bot) in [(a, b), (b, a)] {
            let mut v = rest.clone();
            v.insert(at, bot);
            v.insert(at, top);
            let cost = ra.abs_diff(at) + rb.abs_diff(at) + usize::from(p[top] > p[bot]);
            debug_assert_eq!(cost, inversions(o, &v));
            out.push((v, cost));
        }
    }
    out
}

fn beam_from(st: &Story, start: &Order, width: usize) -> (usize, Vec<Order>) {
    use std::collections::BTreeMap;
    let (a, b, _) = st.steps[0];
    // Each state: its order, its cost and the index of its parent.
    let mut layers: Vec<Vec<(Order, usize, usize)>> = Vec::new();
    let mut first: BTreeMap<Order, usize> = BTreeMap::new();
    for (o, _) in moves(start, a, b) {
        first.entry(o).or_insert(0);
    }
    layers.push(first.into_iter().map(|(o, c)| (o, c, 0)).collect());
    for k in 1..st.steps.len() {
        let (a, b, _) = st.steps[k];
        let mut next: BTreeMap<Order, (usize, usize)> = BTreeMap::new();
        for (pi, (o, c, _)) in layers[k - 1].iter().enumerate() {
            for (m, mc) in moves(o, a, b) {
                let cost = c + mc;
                let e = next.entry(m).or_insert((usize::MAX, 0));
                if cost < e.0 {
                    *e = (cost, pi);
                }
            }
        }
        let mut v: Vec<(Order, usize, usize)> =
            next.into_iter().map(|(o, (c, p))| (o, c, p)).collect();
        // BTreeMap order breaks ties, so the cut is deterministic.
        v.sort_by_key(|s| s.1);
        v.truncate(width);
        layers.push(v);
    }
    let last = layers.last().unwrap();
    let mut idx = (0..last.len()).min_by_key(|&i| (last[i].1, i)).unwrap();
    let cost = last[idx].1;
    let mut out = Vec::new();
    for k in (0..layers.len()).rev() {
        out.push(layers[k][idx].0.clone());
        idx = layers[k][idx].2;
    }
    out.reverse();
    (cost, out)
}

/// Beam search from several start orders; keeps the cheapest.
/// `again` reruns from the last order of the best result that many times.
fn beam_with(st: &Story, width: usize, mut starts: Vec<Order>, again: usize) -> Vec<Order> {
    let mut best: Option<(usize, Vec<Order>)> = None;
    let mut tried: Vec<Order> = Vec::new();
    for _ in 0..=again {
        for s in &starts {
            if tried.contains(s) {
                continue;
            }
            tried.push(s.clone());
            let r = beam_from(st, s, width);
            if best.as_ref().is_none_or(|b| r.0 < b.0) {
                best = Some(r);
            }
        }
        let b = best.as_ref().unwrap();
        starts = vec![b.1.last().unwrap().clone(), b.1[b.1.len() / 2].clone()];
    }
    best.unwrap().1
}

fn beam(st: &Story, width: usize) -> Vec<Order> {
    let mut starts: Vec<Order> = vec![(0..st.lines.len()).collect()];
    for o in greedy(st) {
        if !starts.contains(&o) {
            starts.push(o);
        }
    }
    beam_with(st, width, starts, 0)
}

/// The same search as `beam_from`, with each order a fixed array, so a move
/// allocates nothing.
type Key = [u8; 16];

/// The most lines that `Key` holds. `chosen` falls back to greedy above it.
const KEY_LINES: usize = 16;

/// How many moves the beams have evaluated, for the work bound.
static MOVES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn beam_fast_from(st: &Story, start: &Order, width: usize) -> (usize, Vec<Order>) {
    use std::collections::BTreeMap;
    let n = st.lines.len();
    let key = |o: &[u8]| {
        let mut k = [u8::MAX; 16];
        k[..o.len()].copy_from_slice(o);
        k
    };
    let fast_moves = |o: &Key, a: u8, b: u8, out: &mut Vec<(Key, usize)>| {
        out.clear();
        if a == b {
            out.push((*o, 0));
            MOVES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            return;
        }
        let pa = o[..n].iter().position(|&x| x == a).unwrap();
        let pb = o[..n].iter().position(|&x| x == b).unwrap();
        let mut rest = [u8::MAX; 16];
        let mut m = 0;
        for &x in &o[..n] {
            if x != a && x != b {
                rest[m] = x;
                m += 1;
            }
        }
        let ra = if pa < pb { pa } else { pa - 1 };
        let rb = if pb < pa { pb } else { pb - 1 };
        for at in 0..=m {
            for (top, bot, flip) in [(a, b, pa > pb), (b, a, pb > pa)] {
                let mut v = [u8::MAX; 16];
                v[..at].copy_from_slice(&rest[..at]);
                v[at] = top;
                v[at + 1] = bot;
                v[at + 2..m + 2].copy_from_slice(&rest[at..m]);
                out.push((v, ra.abs_diff(at) + rb.abs_diff(at) + usize::from(flip)));
            }
        }
        MOVES.fetch_add(out.len(), std::sync::atomic::Ordering::Relaxed);
    };
    let start: Vec<u8> = start.iter().map(|&x| x as u8).collect();
    let (a, b, _) = st.steps[0];
    let mut buf = Vec::new();
    fast_moves(&key(&start), a as u8, b as u8, &mut buf);
    let mut first: BTreeMap<Key, usize> = BTreeMap::new();
    for (o, _) in &buf {
        first.entry(*o).or_insert(0);
    }
    let mut layers: Vec<Vec<(Key, usize, usize)>> =
        vec![first.into_iter().map(|(o, c)| (o, c, 0)).collect()];
    for k in 1..st.steps.len() {
        let (a, b, _) = st.steps[k];
        let mut next: BTreeMap<Key, (usize, usize)> = BTreeMap::new();
        for (pi, (o, c, _)) in layers[k - 1].iter().enumerate() {
            fast_moves(o, a as u8, b as u8, &mut buf);
            for (m, mc) in &buf {
                let cost = c + mc;
                let e = next.entry(*m).or_insert((usize::MAX, 0));
                if cost < e.0 {
                    *e = (cost, pi);
                }
            }
        }
        let mut v: Vec<(Key, usize, usize)> =
            next.into_iter().map(|(o, (c, p))| (o, c, p)).collect();
        v.sort_by_key(|s| s.1);
        v.truncate(width);
        layers.push(v);
    }
    let last = layers.last().unwrap();
    let mut idx = (0..last.len()).min_by_key(|&i| (last[i].1, i)).unwrap();
    let cost = last[idx].1;
    let mut out = Vec::new();
    for k in (0..layers.len()).rev() {
        out.push(layers[k][idx].0[..n].iter().map(|&x| x as usize).collect());
        idx = layers[k][idx].2;
    }
    out.reverse();
    (cost, out)
}

/// The method this spike chooses: greedy, then a beam from the order of the
/// first mention and from the last order of greedy, then two more beams from
/// the last and the middle order of the best so far. The cheapest wins, and
/// greedy wins a tie.
fn chosen(st: &Story, width: usize) -> Vec<Order> {
    let g = greedy(st);
    if st.lines.len() > KEY_LINES {
        return g;
    }
    let mut best = (crossings(&g), g);
    let mut starts: Vec<Order> = vec![
        (0..st.lines.len()).collect(),
        best.1.last().unwrap().clone(),
    ];
    let mut tried: Vec<Order> = Vec::new();
    for _ in 0..2 {
        for s in &starts {
            if tried.contains(s) {
                continue;
            }
            tried.push(s.clone());
            let r = beam_fast_from(st, s, width);
            if r.0 < best.0 {
                best = r;
            }
        }
        starts = vec![
            best.1.last().unwrap().clone(),
            best.1[best.1.len() / 2].clone(),
        ];
    }
    best.1
}

fn crossings(orders: &[Order]) -> usize {
    orders.windows(2).map(|w| inversions(&w[0], &w[1])).sum()
}

// ---------- method: exact, for at most 8 lines ----------

fn exact(st: &Story) -> Option<Vec<Order>> {
    let n = st.lines.len();
    if n > 8 {
        return None;
    }
    let mut perms: Vec<Order> = Vec::new();
    let mut p: Order = (0..n).collect();
    loop {
        perms.push(p.clone());
        // Next permutation in lexicographic order.
        let Some(i) = (0..n.saturating_sub(1)).rev().find(|&i| p[i] < p[i + 1]) else {
            break;
        };
        let j = (i + 1..n).rev().find(|&j| p[j] > p[i]).unwrap();
        p.swap(i, j);
        p[i + 1..].reverse();
    }
    let mask = |o: &Order| -> u64 {
        let ps = positions(o);
        let mut m = 0u64;
        let mut bit = 0;
        for i in 0..n {
            for j in i + 1..n {
                if ps[i] < ps[j] {
                    m |= 1 << bit;
                }
                bit += 1;
            }
        }
        m
    };
    let masks: Vec<u64> = perms.iter().map(mask).collect();
    let allowed = |k: usize| -> Vec<usize> {
        let (a, b, _) = st.steps[k];
        (0..perms.len())
            .filter(|&s| a == b || adjacent(&perms[s], a, b))
            .collect()
    };
    let mut states = allowed(0);
    let mut cost = vec![0u32; states.len()];
    let mut back: Vec<Vec<usize>> = Vec::new();
    for k in 1..st.steps.len() {
        let next = allowed(k);
        let mut nc = vec![u32::MAX; next.len()];
        let mut nb = vec![0usize; next.len()];
        for (ci, &s) in next.iter().enumerate() {
            for (pi, &q) in states.iter().enumerate() {
                let c = cost[pi] + (masks[s] ^ masks[q]).count_ones();
                if c < nc[ci] {
                    nc[ci] = c;
                    nb[ci] = pi;
                }
            }
        }
        back.push(nb);
        states = next;
        cost = nc;
    }
    // Rebuild the slots from the cheapest end.
    let mut idx = (0..cost.len()).min_by_key(|&i| (cost[i], i)).unwrap();
    let mut chosen = vec![states[idx]];
    let mut st_k = states;
    for k in (1..st.steps.len()).rev() {
        idx = back[k - 1][idx];
        let prev = allowed(k - 1);
        chosen.push(prev[idx]);
        st_k = prev;
    }
    let _ = st_k;
    chosen.reverse();
    Some(chosen.into_iter().map(|s| perms[s].clone()).collect())
}

// ---------- y: one column at a time ----------

/// Puts the lines of one slot in `order` as near `target` as the gaps allow,
/// with the two lines of the step exactly `G_IN` apart. Weighted L2 isotonic
/// regression by pool-adjacent-violators.
fn column(order: &Order, a: usize, b: usize, target: &[f64]) -> Vec<f64> {
    let n = order.len();
    let mut off = vec![0.0; n];
    for j in 1..n {
        let pair = a != b
            && ((order[j - 1] == a && order[j] == b) || (order[j - 1] == b && order[j] == a));
        off[j] = off[j - 1] + if pair { G_IN } else { G_OUT };
    }
    // Items: (sum of weighted targets, weight, members).
    let mut items: Vec<(f64, f64, Vec<usize>)> = Vec::new();
    let mut j = 0;
    while j < n {
        let pair_next = a != b
            && j + 1 < n
            && ((order[j] == a && order[j + 1] == b) || (order[j] == b && order[j + 1] == a));
        if pair_next {
            let s = target[order[j]] - off[j] + target[order[j + 1]] - off[j + 1];
            items.push((s, 2.0, vec![j, j + 1]));
            j += 2;
        } else {
            items.push((target[order[j]] - off[j], 1.0, vec![j]));
            j += 1;
        }
    }
    let mut stack: Vec<(f64, f64, Vec<usize>)> = Vec::new();
    for it in items {
        stack.push(it);
        while stack.len() > 1 {
            let l = stack.len();
            if stack[l - 2].0 / stack[l - 2].1 > stack[l - 1].0 / stack[l - 1].1 {
                let top = stack.pop().unwrap();
                let under = stack.last_mut().unwrap();
                under.0 += top.0;
                under.1 += top.1;
                under.2.extend(top.2);
            } else {
                break;
            }
        }
    }
    let mut y = vec![0.0; n];
    for (s, w, members) in stack {
        for j in members {
            y[order[j]] = s / w + off[j];
        }
    }
    y
}

/// As `column`, with the sum of absolute moves (L1): a block of lines takes
/// the lower median of its targets, so most lines keep their y.
fn column_l1(order: &Order, a: usize, b: usize, target: &[f64]) -> Vec<f64> {
    let n = order.len();
    let mut off = vec![0.0; n];
    for j in 1..n {
        let pair = a != b
            && ((order[j - 1] == a && order[j] == b) || (order[j - 1] == b && order[j] == a));
        off[j] = off[j - 1] + if pair { G_IN } else { G_OUT };
    }
    let mut stack: Vec<(Vec<f64>, Vec<usize>)> = Vec::new();
    let med = |v: &Vec<f64>| {
        let mut s = v.clone();
        s.sort_by(f64::total_cmp);
        s[(s.len() - 1) / 2]
    };
    let mut j = 0;
    while j < n {
        let pair_next = a != b
            && j + 1 < n
            && ((order[j] == a && order[j + 1] == b) || (order[j] == b && order[j + 1] == a));
        let item = if pair_next {
            j += 2;
            (
                vec![
                    target[order[j - 2]] - off[j - 2],
                    target[order[j - 1]] - off[j - 1],
                ],
                vec![j - 2, j - 1],
            )
        } else {
            j += 1;
            (vec![target[order[j - 1]] - off[j - 1]], vec![j - 1])
        };
        stack.push(item);
        while stack.len() > 1 {
            let l = stack.len();
            if med(&stack[l - 2].0) > med(&stack[l - 1].0) {
                let top = stack.pop().unwrap();
                let under = stack.last_mut().unwrap();
                under.0.extend(top.0);
                under.1.extend(top.1);
            } else {
                break;
            }
        }
    }
    let mut y = vec![0.0; n];
    for (ts, members) in stack {
        let m = med(&ts);
        for j in members {
            y[order[j]] = m + off[j];
        }
    }
    y
}

/// Each slot keeps the y of the slot before as far as the gaps allow.
fn y_forward(st: &Story, orders: &[Order]) -> Vec<Vec<f64>> {
    y_forward_with(st, orders, column)
}

fn y_l1(st: &Story, orders: &[Order]) -> Vec<Vec<f64>> {
    y_forward_with(st, orders, column_l1)
}

/// The heights of one slot packed from 0: each gap `G_OUT`, the pair `G_IN`.
fn packed(order: &Order, a: usize, b: usize) -> Vec<f64> {
    let mut y = vec![0.0; order.len()];
    let mut acc = 0.0;
    for j in 0..order.len() {
        if j > 0 {
            let pair = a != b
                && ((order[j - 1] == a && order[j] == b) || (order[j - 1] == b && order[j] == a));
            acc += if pair { G_IN } else { G_OUT };
        }
        y[order[j]] = acc;
    }
    y
}

/// As `y_l1`, but the target of each line is its height in the slot before,
/// clamped to at most `slack` from its packed height in this slot. Each block
/// median then lies in [-slack, slack], so every line stays within `slack` of
/// its packed height, and the picture is at most packed + 2 x slack high.
fn y_home(st: &Story, orders: &[Order], slack: f64) -> Vec<Vec<f64>> {
    let mut ys: Vec<Vec<f64>> = vec![packed(&orders[0], 0, 0)];
    for (k, o) in orders.iter().enumerate() {
        let (a, b, _) = st.steps[k];
        let home = packed(o, a, b);
        let target: Vec<f64> = (0..o.len())
            .map(|l| ys[k][l].clamp(home[l] - slack, home[l] + slack))
            .collect();
        ys.push(column_l1(o, a, b, &target));
    }
    ys
}

fn y_forward_with(
    st: &Story,
    orders: &[Order],
    col: fn(&Order, usize, usize, &[f64]) -> Vec<f64>,
) -> Vec<Vec<f64>> {
    // A rest column before the first step: the order of step 1, every gap
    // G_OUT. The names of the lines sit there.
    let mut rest = vec![0.0; orders[0].len()];
    for (j, &l) in orders[0].iter().enumerate() {
        rest[l] = j as f64 * G_OUT;
    }
    let mut ys: Vec<Vec<f64>> = vec![rest];
    for (k, o) in orders.iter().enumerate() {
        let (a, b, _) = st.steps[k];
        let y = col(o, a, b, &ys[k]);
        ys.push(y);
    }
    ys
}

/// Block coordinate descent on the sum of squared slopes: each slot moves to
/// the mean of its two neighbours as far as the gaps allow.
fn y_relax(st: &Story, orders: &[Order]) -> Vec<Vec<f64>> {
    let mut ys = y_forward(st, orders);
    let t = orders.len();
    for _ in 0..200 {
        for k in (1..=t).chain((1..=t).rev()) {
            let (a, b, _) = st.steps[k - 1];
            let n = orders[k - 1].len();
            let target: Vec<f64> = (0..n)
                .map(|l| {
                    if k < t {
                        (ys[k - 1][l] + ys[k + 1][l]) / 2.0
                    } else {
                        ys[k - 1][l]
                    }
                })
                .collect();
            ys[k] = column(&orders[k - 1], a, b, &target);
        }
    }
    ys
}

fn normalise(mut ys: Vec<Vec<f64>>) -> Vec<Vec<f64>> {
    let min = ys.iter().flatten().copied().fold(f64::INFINITY, f64::min);
    for y in ys.iter_mut().flatten() {
        *y = ((*y - min) * 100.0).round() / 100.0;
    }
    ys
}

// ---------- measurements ----------

#[derive(Default, Clone, Copy)]
struct Measure {
    crossings: usize,
    wiggles: usize,
    distance: f64,
    height: f64,
    overlaps: usize,
    labels: usize,
}

fn measure(st: &Story, ys: &[Vec<f64>]) -> Measure {
    let n = st.lines.len();
    let mut m = Measure::default();
    for k in 0..ys.len() {
        let (a, b, _) = if k == 0 {
            (0, 0, String::new())
        } else {
            st.steps[k - 1].clone()
        };
        for i in 0..n {
            for j in i + 1..n {
                let is_pair = a != b && ((i == a && j == b) || (i == b && j == a));
                if !is_pair && (ys[k][i] - ys[k][j]).abs() < G_IN {
                    m.overlaps += 1;
                }
                if k + 1 < ys.len() {
                    let d0 = ys[k][i] - ys[k][j];
                    let d1 = ys[k + 1][i] - ys[k + 1][j];
                    if d0 * d1 < 0.0 {
                        m.crossings += 1;
                    }
                }
            }
            if k + 1 < ys.len() {
                let d = (ys[k][i] - ys[k + 1][i]).abs();
                if d > 0.5 {
                    m.wiggles += 1;
                    m.distance += d / G_OUT;
                }
            }
        }
    }
    let max = ys
        .iter()
        .flatten()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max);
    let min = ys.iter().flatten().copied().fold(f64::INFINITY, f64::min);
    m.height = max - min;
    m.labels = collisions(&geometry(st, ys));
    m
}

// ---------- pictures ----------

fn numbered(k: usize, label: &str) -> String {
    if label.is_empty() {
        format!("{}", k + 1)
    } else {
        format!("{}. {label}", k + 1)
    }
}

struct Geometry {
    width: f64,
    height: f64,
    /// The points of each line, left to right.
    lines: Vec<Vec<(f64, f64)>>,
    /// The box of each step label: x, y, width, height.
    labels: Vec<(f64, f64, f64, f64)>,
    xs: Vec<f64>,
    half: Vec<f64>,
    left: f64,
    top: f64,
}

const STYLE: Style = Style { size: 14.0 };
/// The width of the slope between two flat runs.
const SLOPE: f64 = 36.0;

/// Each step is a flat run as wide as its label; a line changes height only
/// on the slopes between runs. A label sits over the upper line of its pair.
fn geometry(st: &Story, ys: &[Vec<f64>]) -> Geometry {
    let names = st
        .lines
        .iter()
        .map(|n| text::measure(n, STYLE).width)
        .fold(0.0, f64::max);
    let left = names + 24.0;
    let top = 40.0;
    let mut xs = Vec::new();
    let mut half = Vec::new();
    let mut labels = Vec::new();
    for (k, (a, b, label)) in st.steps.iter().enumerate() {
        let size = text::measure(&numbered(k, label), STYLE);
        let h = (size.width / 2.0 + 4.0).max(12.0);
        let x = if k == 0 {
            left + 8.0 + SLOPE + h
        } else {
            xs[k - 1] + half[k - 1] + SLOPE + h
        };
        xs.push(x);
        half.push(h);
        let upper = ys[k + 1][*a].min(ys[k + 1][*b]);
        labels.push((
            x - size.width / 2.0,
            top + upper - 4.0 - size.height,
            size.width,
            size.height,
        ));
    }
    let lines = (0..st.lines.len())
        .map(|l| {
            let mut pts = vec![(left, top + ys[0][l]), (left + 8.0, top + ys[0][l])];
            for k in 0..xs.len() {
                pts.push((xs[k] - half[k], top + ys[k + 1][l]));
                pts.push((xs[k] + half[k], top + ys[k + 1][l]));
            }
            pts
        })
        .collect();
    let last = xs.len() - 1;
    let height = top + ys.iter().flatten().copied().fold(0.0, f64::max) + 30.0;
    Geometry {
        width: xs[last] + half[last] + 16.0,
        height,
        lines,
        labels,
        xs,
        half,
        left,
        top,
    }
}

/// Whether the segment from `p` to `q` enters the box, by Liang-Barsky.
fn hits(p: (f64, f64), q: (f64, f64), r: (f64, f64, f64, f64)) -> bool {
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    let mut t0: f64 = 0.0;
    let mut t1: f64 = 1.0;
    for (pp, qq) in [
        (-dx, p.0 - r.0),
        (dx, r.0 + r.2 - p.0),
        (-dy, p.1 - r.1),
        (dy, r.1 + r.3 - p.1),
    ] {
        if pp == 0.0 {
            if qq < 0.0 {
                return false;
            }
        } else {
            let t = qq / pp;
            if pp < 0.0 {
                t0 = t0.max(t);
            } else {
                t1 = t1.min(t);
            }
        }
    }
    t0 < t1
}

/// Labels that a line runs through, and pairs of labels that overlap.
fn collisions(g: &Geometry) -> usize {
    let mut n = 0;
    for r in &g.labels {
        for line in &g.lines {
            if line.windows(2).any(|w| hits(w[0], w[1], *r)) {
                n += 1;
            }
        }
    }
    for (i, a) in g.labels.iter().enumerate() {
        for b in &g.labels[i + 1..] {
            if a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3 {
                n += 1;
            }
        }
    }
    n
}

fn svg(st: &Story, ys: &[Vec<f64>]) -> String {
    let g = geometry(st, ys);
    let colours = [
        "#c2185b", "#1565c0", "#2e7d32", "#ef6c00", "#6a1b9a", "#00838f", "#5d4037", "#ad1457",
        "#283593", "#558b2f", "#d84315", "#37474f",
    ];
    let mut s = String::new();
    let _ = writeln!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" font-family="sans-serif" font-size="14"><rect width="100%" height="100%" fill="#fff"/>"##,
        w = g.width,
        h = g.height
    );
    for (k, &(a, b, ref label)) in st.steps.iter().enumerate() {
        let (y0, y1) = (
            ys[k + 1][a].min(ys[k + 1][b]),
            ys[k + 1][a].max(ys[k + 1][b]),
        );
        let _ = writeln!(
            s,
            r##"<rect x="{}" y="{}" width="{}" height="{}" rx="6" fill="#f2f2f2" stroke="#bbb"/>"##,
            g.xs[k] - g.half[k],
            g.top + y0 - 6.0,
            2.0 * g.half[k],
            y1 - y0 + 12.0
        );
        let r = g.labels[k];
        let _ = writeln!(
            s,
            r##"<text x="{}" y="{}" text-anchor="middle" fill="#333">{}</text>"##,
            g.xs[k],
            r.1 + r.3 - 4.0,
            esc(&numbered(k, label))
        );
    }
    for (l, pts) in g.lines.iter().enumerate() {
        let c = colours[l % colours.len()];
        let d: Vec<String> = pts
            .iter()
            .enumerate()
            .map(|(i, p)| format!("{}{} {}", if i == 0 { 'M' } else { 'L' }, p.0, p.1))
            .collect();
        let _ = writeln!(
            s,
            r##"<path d="{}" fill="none" stroke="{c}" stroke-width="2.5" stroke-linejoin="round"/>"##,
            d.join(" ")
        );
        let _ = writeln!(
            s,
            r##"<text x="{}" y="{}" text-anchor="end" fill="{c}">{}</text>"##,
            g.left - 6.0,
            pts[0].1 + 5.0,
            esc(&st.lines[l])
        );
    }
    s.push_str("</svg>\n");
    s
}

fn esc(t: &str) -> String {
    t.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The picture in box-drawing characters: a row for each `G_IN` of height,
/// a run of three cells for each step, and a slope between runs where a line
/// that moves turns down or up. The run of the two lines of a step is heavy.
fn text_picture(st: &Story, ys: &[Vec<f64>]) -> String {
    const L: u8 = 1;
    const R: u8 = 2;
    const U: u8 = 4;
    const D: u8 = 8;
    const HEAVY: u8 = 16;
    let row = |y: f64| (y / G_IN).round() as usize;
    let rows = row(ys.iter().flatten().copied().fold(0.0, f64::max)) + 1;
    let name_w = st
        .lines
        .iter()
        .map(|n| n.chars().count())
        .max()
        .unwrap_or(0)
        + 1;
    let run = 3;
    // The x of each run and the slope before it.
    let mut slope_x = Vec::new();
    let mut run_x = Vec::new();
    let mut x = name_w + 1;
    for k in 0..st.steps.len() {
        let movers = (0..st.lines.len())
            .filter(|&l| row(ys[k][l]) != row(ys[k + 1][l]))
            .count();
        slope_x.push(x);
        x += movers.max(1) + 1;
        run_x.push(x);
        x += run;
    }
    let width = x;
    let mut g = vec![vec![0u8; width]; rows];
    let hline = |g: &mut Vec<Vec<u8>>, r: usize, x0: usize, x1: usize, heavy: bool| {
        for c in x0..=x1 {
            if c > x0 {
                g[r][c] |= L;
            }
            if c < x1 {
                g[r][c] |= R;
            }
            if heavy {
                g[r][c] |= HEAVY;
            }
        }
    };
    for k in 0..st.steps.len() {
        let (a, b, _) = st.steps[k];
        // Movers turn in an order that adds no crossing of its own.
        let mut down: Vec<usize> = (0..st.lines.len())
            .filter(|&l| row(ys[k + 1][l]) > row(ys[k][l]))
            .collect();
        down.sort_by_key(|&l| std::cmp::Reverse(row(ys[k][l])));
        let mut up: Vec<usize> = (0..st.lines.len())
            .filter(|&l| row(ys[k + 1][l]) < row(ys[k][l]))
            .collect();
        up.sort_by_key(|&l| row(ys[k][l]));
        let turn: Vec<usize> = down.into_iter().chain(up).collect();
        let x0 = if k == 0 {
            name_w
        } else {
            run_x[k - 1] + run - 1
        };
        for l in 0..st.lines.len() {
            let (r0, r1) = (row(ys[k][l]), row(ys[k + 1][l]));
            let xr = run_x[k];
            let pair = a != b && (l == a || l == b) || l == a;
            if r0 == r1 {
                hline(&mut g, r0, x0, xr, false);
            } else {
                let xm = slope_x[k] + 1 + turn.iter().position(|&m| m == l).unwrap();
                hline(&mut g, r0, x0, xm, false);
                let (lo, hi) = (r0.min(r1), r0.max(r1));
                for (r, cells) in g.iter_mut().enumerate().take(hi + 1).skip(lo) {
                    if r > lo {
                        cells[xm] |= U;
                    }
                    if r < hi {
                        cells[xm] |= D;
                    }
                }
                hline(&mut g, r1, xm, xr, false);
            }
            hline(&mut g, r1, xr, xr + run - 1, pair && a != b);
        }
    }
    let glyph = |f: u8| -> char {
        let heavy = f & HEAVY != 0;
        match f & 15 {
            0 => ' ',
            x if x == L | R || x == L || x == R => {
                if heavy {
                    '━'
                } else {
                    '─'
                }
            }
            x if x == U | D => '│',
            x if x == L | R | U | D => '┼',
            x if x == R | D => '╭',
            x if x == L | D => '╮',
            x if x == R | U => '╰',
            x if x == L | U => '╯',
            x if x == L | R | D => '┬',
            x if x == L | R | U => '┴',
            x if x == U | D | R => '├',
            x if x == U | D | L => '┤',
            _ => '?',
        }
    };
    let mut out = String::new();
    let mut head = vec![' '; width];
    for (k, &x) in run_x.iter().enumerate() {
        for (i, c) in format!("{}", k + 1).chars().enumerate() {
            if x + i < width {
                head[x + i] = c;
            }
        }
    }
    out.push_str(head.iter().collect::<String>().trim_end());
    out.push('\n');
    for (r, cells) in g.iter().enumerate() {
        let name = (0..st.lines.len())
            .find(|&l| row(ys[0][l]) == r)
            .map_or(String::new(), |l| st.lines[l].clone());
        let line: String = cells.iter().map(|&f| glyph(f)).collect();
        let full = format!(
            "{name:>w$}{}",
            &line.chars().skip(name_w).collect::<String>(),
            w = name_w
        );
        out.push_str(full.trim_end());
        out.push('\n');
    }
    for (k, (_, _, label)) in st.steps.iter().enumerate() {
        let _ = writeln!(out, "{}", numbered(k, label));
    }
    out
}

// ---------- synthetic stories ----------

fn synthetic(seed: u64, n: usize, t: usize, calls: bool) -> Story {
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut rnd = |m: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % m as u64) as usize
    };
    let mut steps = Vec::new();
    let mut stack: Vec<(usize, usize)> = Vec::new();
    let mut at = 0;
    while steps.len() < t {
        if calls && !stack.is_empty() && rnd(3) == 0 {
            let (a, b) = stack.pop().unwrap();
            steps.push((b, a, "reply".into()));
            at = a;
            continue;
        }
        let a = if calls { at } else { rnd(n) };
        let mut b = rnd(n);
        if b == a {
            b = (b + 1) % n;
        }
        steps.push((a, b, "call".into()));
        if calls {
            stack.push((a, b));
            at = b;
        }
    }
    // Lines in the order of first appearance, as a real story gives.
    let mut map: Vec<Option<usize>> = vec![None; n];
    let mut next = 0;
    let mut out = Vec::new();
    for (a, b, l) in steps {
        for v in [a, b] {
            if map[v].is_none() {
                map[v] = Some(next);
                next += 1;
            }
        }
        out.push((map[a].unwrap(), map[b].unwrap(), l));
    }
    Story {
        name: format!("{}-{seed}", if calls { "calls" } else { "random" }),
        lines: (0..next).map(|i| format!("T{i}")).collect(),
        steps: out,
    }
}

// ---------- main ----------

type Method = fn(&Story) -> Option<Vec<Vec<f64>>>;

fn first(st: &Story) -> Vec<Order> {
    vec![(0..st.lines.len()).collect()]
}

fn methods() -> Vec<(&'static str, Method)> {
    vec![
        ("fixed", |st| Some(fixed_y(st))),
        ("greedy/L2", |st| Some(y_forward(st, &greedy(st)))),
        ("greedy/L1", |st| Some(y_l1(st, &greedy(st)))),
        ("sift/L1", |st| {
            Some(y_l1(st, &sifting(st, barycentre(st, greedy(st)))))
        }),
        ("beam32x2/L1", |st| {
            Some(y_l1(st, &beam_with(st, 32, first(st), 2)))
        }),
        ("chosen8/L1", |st| Some(y_l1(st, &chosen(st, 8)))),
        ("chosen16/L1", |st| Some(y_l1(st, &chosen(st, 16)))),
        ("chosen16/home0", |st| {
            Some(y_home(st, &chosen(st, 16), 0.0))
        }),
        ("chosen16/home30", |st| {
            Some(y_home(st, &chosen(st, 16), 30.0))
        }),
        ("chosen16/home60", |st| {
            Some(y_home(st, &chosen(st, 16), 60.0))
        }),
        ("chosen32/L1", |st| Some(y_l1(st, &chosen(st, 32)))),
        ("chosen32/L2", |st| Some(y_forward(st, &chosen(st, 32)))),
        ("chosen32/relax", |st| Some(y_relax(st, &chosen(st, 32)))),
        ("chosen128/L1", |st| Some(y_l1(st, &chosen(st, 128)))),
        ("beam500all/L1", |st| {
            (st.lines.len() <= 8).then(|| y_l1(st, &beam(st, 500)))
        }),
        ("exact/L1", |st| exact(st).map(|o| y_l1(st, &o))),
    ]
}

fn main() {
    let root = "../..";
    let mut all: Vec<Story> = Vec::new();
    for (name, path) in [
        ("checkout", "examples/checkout.horse"),
        ("login", "crates/horsegirl-core/tests/stories/sign-in.horse"),
        ("fan", "crates/horsegirl-core/tests/stories/fan.horse"),
    ] {
        let src = fs::read_to_string(format!("{root}/{path}")).unwrap();
        all.extend(stories(name, &src));
    }
    let mut seq: Vec<String> = fs::read_dir(format!("{root}/corpus/sequence"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".mmd"))
        .collect();
    seq.sort();
    for f in seq {
        let src = fs::read_to_string(format!("{root}/corpus/sequence/{f}")).unwrap();
        let stem = f.trim_end_matches(".mmd");
        let c = mermaid::convert(&src, stem).unwrap();
        all.extend(stories(&format!("seq{stem}"), &c.text));
    }
    let real = all.len();
    for seed in 1..=10 {
        all.push(synthetic(seed, 12, 40, false));
        all.push(synthetic(seed, 12, 40, true));
    }
    let only: Option<String> = std::env::args().nth(1);
    if only.as_deref() == Some("--held") {
        held();
        return;
    }
    if only.as_deref() == Some("--height") {
        height();
        return;
    }
    if only.as_deref() == Some("--work") {
        work(&all[real..]);
        return;
    }
    if only.as_deref() == Some("--dump") {
        let want = std::env::args().nth(2).unwrap();
        let st = all.iter().find(|s| s.name == want).unwrap();
        for (k, y) in y_l1(st, &chosen(st, 32)).iter().enumerate() {
            println!("{k}\t{y:?}");
        }
        return;
    }
    if only.as_deref() == Some("--widths") {
        println!("width\treal crossings\tsynthetic crossings\tsynthetic median micros");
        for width in [4, 8, 12, 16, 24, 32] {
            let mut c = [0usize; 2];
            let mut t: Vec<f64> = Vec::new();
            for (i, st) in all.iter().enumerate() {
                let t0 = Instant::now();
                let o = chosen(st, width);
                if i >= real {
                    t.push(t0.elapsed().as_secs_f64() * 1e6);
                }
                c[usize::from(i >= real)] += crossings(&o);
            }
            t.sort_by(f64::total_cmp);
            println!("{width}\t{}\t{}\t{:.0}", c[0], c[1], t[t.len() / 2]);
        }
        return;
    }
    if only.as_deref() == Some("--time") {
        // The fast beam and the plain beam must agree, then time `chosen`.
        for st in &all {
            let start: Order = (0..st.lines.len()).collect();
            assert_eq!(
                beam_fast_from(st, &start, 32),
                beam_from(st, &start, 32),
                "{}",
                st.name
            );
        }
        println!("story\tthings\tsteps\twidth\tmedian micros\tmax micros");
        for st in all
            .iter()
            .filter(|s| s.lines.len() == 12 || s.name == "checkout" || s.name == "login")
        {
            for width in [16] {
                let mut t: Vec<f64> = (0..31)
                    .map(|_| {
                        let t0 = Instant::now();
                        std::hint::black_box(y_home(st, &chosen(st, width), 30.0));
                        t0.elapsed().as_secs_f64() * 1e6
                    })
                    .collect();
                t.sort_by(f64::total_cmp);
                println!(
                    "{}\t{}\t{}\t{width}\t{:.0}\t{:.0}",
                    st.name,
                    st.lines.len(),
                    st.steps.len(),
                    t[15],
                    t[30]
                );
            }
        }
        return;
    }
    fs::create_dir_all("pictures").unwrap();
    println!(
        "story\tthings\tsteps\tmethod\tcrossings\twiggles\tdistance\theight\toverlaps\tlabels\tmicros\tsame"
    );
    let mut sums: Vec<(String, bool, Measure, f64, usize)> = Vec::new();
    for (si, st) in all.iter().enumerate() {
        if let Some(o) = &only
            && !st.name.starts_with(o.as_str())
        {
            continue;
        }
        for (mname, f) in methods() {
            let t0 = Instant::now();
            let Some(ys) = f(st) else { continue };
            let mut el = t0.elapsed().as_secs_f64();
            // The slow methods run once; the others run three more times.
            if !mname.starts_with("exact") && !mname.starts_with("beam500") {
                let t1 = Instant::now();
                for _ in 0..3 {
                    std::hint::black_box(f(st));
                }
                el = t1.elapsed().as_secs_f64() / 3.0;
            }
            let ys = normalise(ys);
            let again = normalise(f(st).unwrap());
            let same = format!("{ys:?}") == format!("{again:?}");
            let m = measure(st, &ys);
            println!(
                "{}\t{}\t{}\t{mname}\t{}\t{}\t{:.1}\t{:.0}\t{}\t{}\t{:.0}\t{same}",
                st.name,
                st.lines.len(),
                st.steps.len(),
                m.crossings,
                m.wiggles,
                m.distance,
                m.height,
                m.overlaps,
                m.labels,
                el * 1e6
            );
            sums.push((mname.to_string(), si < real, m, el, st.lines.len()));
            if si < real {
                fs::write(
                    format!("pictures/{}-{}.svg", st.name, mname.replace('/', "-")),
                    svg(st, &ys),
                )
                .unwrap();
                fs::write(
                    format!("pictures/{}-{}.txt", st.name, mname.replace('/', "-")),
                    text_picture(st, &ys),
                )
                .unwrap();
            }
        }
    }
    println!();
    println!("set\tmethod\tstories\tcrossings\twiggles\tdistance\toverlaps\tlabels\tmax micros");
    for set in [true, false] {
        for (mname, _) in methods() {
            let rows: Vec<_> = sums.iter().filter(|r| r.0 == mname && r.1 == set).collect();
            if rows.is_empty() {
                continue;
            }
            let c: usize = rows.iter().map(|r| r.2.crossings).sum();
            let w: usize = rows.iter().map(|r| r.2.wiggles).sum();
            let d: f64 = rows.iter().map(|r| r.2.distance).sum();
            let o: usize = rows.iter().map(|r| r.2.overlaps).sum();
            let lb: usize = rows.iter().map(|r| r.2.labels).sum();
            let t = rows.iter().map(|r| r.3).fold(0.0, f64::max);
            println!(
                "{}\t{mname}\t{}\t{c}\t{w}\t{d:.1}\t{o}\t{lb}\t{:.0}",
                if set { "real" } else { "synthetic" },
                rows.len(),
                t * 1e6
            );
        }
    }
}

// ---------- held-out checks ----------

/// Crossings on stories the method was not chosen on: seeds 101 to 130, at
/// sizes other than 12 x 40 as well.
fn held() {
    let widths = [4usize, 8, 16, 32, 64];
    let names: Vec<String> = widths.iter().map(|w| format!("w{w}")).collect();
    println!(
        "size\tkind\tstories\tgreedy\tsift\t{}\texact\tw16 above greedy\tw16 equal exact\tw16 above w8",
        names.join("\t")
    );
    for &(n, t) in &[
        (5usize, 15usize),
        (6, 20),
        (7, 30),
        (12, 40),
        (16, 60),
        (10, 100),
    ] {
        for calls in [false, true] {
            let (mut g, mut sf, mut ex, mut exn) = (0, 0, 0, 0);
            let mut ws = vec![0usize; widths.len()];
            let (mut worse, mut eq, mut above8) = (0, 0, 0);
            for seed in 101..=130u64 {
                let st = synthetic(seed, n, t, calls);
                let gc = crossings(&greedy(&st));
                g += gc;
                sf += crossings(&sifting(&st, barycentre(&st, greedy(&st))));
                let mut c = vec![0; widths.len()];
                for (i, &w) in widths.iter().enumerate() {
                    c[i] = crossings(&chosen(&st, w));
                    ws[i] += c[i];
                }
                worse += usize::from(c[2] > gc);
                above8 += usize::from(c[2] > c[1]);
                if n <= 7
                    && let Some(o) = exact(&st)
                {
                    let e = crossings(&o);
                    assert!(e <= c[2]);
                    ex += e;
                    exn += 1;
                    eq += usize::from(e == c[2]);
                }
            }
            let ws: Vec<String> = ws.iter().map(ToString::to_string).collect();
            println!(
                "{n}x{t}\t{}\t30\t{g}\t{sf}\t{}\t{}\t{worse}\t{}\t{above8}",
                if calls { "calls" } else { "random" },
                ws.join("\t"),
                if exn > 0 { ex.to_string() } else { "-".into() },
                if exn > 0 {
                    format!("{eq}/{exn}")
                } else {
                    "-".into()
                },
            );
        }
    }
}

/// The height of the picture against the packed height, (lines - 1) x
/// `G_OUT`, for each height phase, on seeds 101 to 130.
fn height() {
    type Phase = fn(&Story, &[Order]) -> Vec<Vec<f64>>;
    let phases: [(&str, Phase); 4] = [
        ("L1", y_l1),
        ("home0", |st, o| y_home(st, o, 0.0)),
        ("home30", |st, o| y_home(st, o, 30.0)),
        ("home60", |st, o| y_home(st, o, 60.0)),
    ];
    println!("size\tkind\tphase\tmax height / packed\twiggles\tdistance");
    for &(n, t) in &[
        (12usize, 40usize),
        (16, 60),
        (12, 200),
        (12, 1000),
        (6, 300),
    ] {
        for calls in [false, true] {
            let stories: Vec<(Story, Vec<Order>)> = (101..=130u64)
                .map(|seed| {
                    let st = synthetic(seed, n, t, calls);
                    let o = chosen(&st, 16);
                    (st, o)
                })
                .collect();
            for (name, phase) in phases {
                let (mut ratio, mut w, mut d) = (0.0f64, 0, 0.0);
                for (st, o) in &stories {
                    let ys = normalise(phase(st, o));
                    let m = measure(st, &ys);
                    ratio = ratio.max(m.height / ((st.lines.len() - 1) as f64 * G_OUT));
                    w += m.wiggles;
                    d += m.distance;
                }
                println!(
                    "{n}x{t}\t{}\t{name}\t{ratio:.2}\t{w}\t{d:.1}",
                    if calls { "calls" } else { "random" }
                );
            }
        }
    }
}

/// The moves that `chosen` at width 16 evaluates, against the bound
/// 4 x 2(n - 1) x (2(n - 1) + 16 (T - 1)): four beams, a first slot of at most
/// 2(n - 1) orders that is never cut, then at most 16 orders a slot.
fn work(synthetic_stories: &[Story]) {
    use std::sync::atomic::Ordering;
    let mut held: Vec<Story> = (101..=130u64)
        .flat_map(|s| [synthetic(s, 12, 40, false), synthetic(s, 12, 40, true)])
        .collect();
    held.extend(synthetic_stories.iter().cloned());
    let (mut most, mut bound) = (0, 0);
    for st in &held {
        MOVES.store(0, Ordering::Relaxed);
        let _ = chosen(st, 16);
        let m = MOVES.load(Ordering::Relaxed);
        let side = 2 * (st.lines.len() - 1);
        let b = 4 * side * (side + 16 * (st.steps.len() - 1));
        assert!(m <= b, "{}: {m} > {b}", st.name);
        most = most.max(m);
        bound = bound.max(b);
    }
    println!("stories\tmost moves\tbound");
    println!("{}\t{most}\t{bound}", held.len());
}
